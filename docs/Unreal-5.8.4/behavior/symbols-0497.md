# Записи 496001–497000

[По модулям](README.md) · [Предыдущий том](symbols-0496.md) · [Следующий том](symbols-0498.md)

<a id="sym-496001"></a>

## FMetaHumanCharacterIdentity::FState::GetGlobalScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1125 · function

```
bool FMetaHumanCharacterIdentity::FState::GetGlobalScale(float & scale) const
```

Границы Ctags · строки 1125–1129

```
1127 Вызывает check(Impl->MHCState)
1128 Возвращает Impl->MHCState->GetGlobalScale(scale)
```

<a id="sym-496002"></a>

## FMetaHumanCharacterIdentity::FState::SetVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1131 · function

```
void FMetaHumanCharacterIdentity::FState::SetVariant(const FString & InVariantName,TConstArrayView<float> InVariantWeights)
```

Границы Ctags · строки 1131–1138

```
1133 Вызывает check(Impl->MHCState)
1134 Объявляет — std::shared_ptr<TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State> NewMHCState = Impl->MHCState->Clone();
1135 Вызывает ensure(NewMHCState->SetVariant(TCHAR_TO_UTF8(*InVariantName), InVariantWeights.GetData()))
1136 Записывает в Impl->MHCState значение NewMHCState
1137 Вызывает Impl->CachedEvaluatedState.Reset()
```

<a id="sym-496003"></a>

## FMetaHumanCharacterIdentity::FState::SetExpressionActivations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1140 · function

```
void FMetaHumanCharacterIdentity::FState::SetExpressionActivations(TMap<FString,float> & InExpressionActivations)
```

Границы Ctags · строки 1140–1152

```
1142 Вызывает check(Impl->MHCState)
1143 Объявляет — std::shared_ptr<TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State> NewMHCState = Impl->MHCState->Clone();
1144 Объявляет — std::map<std::string, float> ExpressionActivations;
1145 Перебор — for (const TPair<FString, float>& ExpressionActivation : InExpressionActivations)
1147   Записывает в ExpressionActivations[TCHAR_TO_UTF8(*ExpressionActivation.Key)] значение ExpressionActivation.Value
1149 Вызывает ensure(NewMHCState->SetExpressionActivations(ExpressionActivations))
1150 Записывает в Impl->MHCState значение NewMHCState
1151 Вызывает Impl->CachedEvaluatedState.Reset()
```

<a id="sym-496004"></a>

## FMetaHumanCharacterIdentity::FState::GetVariantsCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1155 · function

```
int32 FMetaHumanCharacterIdentity::FState::GetVariantsCount(const FString & InVariantName) const
```

Границы Ctags · строки 1155–1159

```
1157 Вызывает check(Impl->MHCAPI)
1158 Возвращает Impl->MHCAPI->GetVariantNames(TCHAR_TO_UTF8(*InVariantName)).size()
```

<a id="sym-496005"></a>

## FMetaHumanCharacterIdentity::FState::GetNumHighFrequencyVariants

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1162 · function

```
int32 FMetaHumanCharacterIdentity::FState::GetNumHighFrequencyVariants() const
```

Границы Ctags · строки 1162–1166

```
1164 Вызывает check(Impl->MHCAPI)
1165 Возвращает static_cast<int32>(Impl->MHCAPI->NumHFVariants())
```

<a id="sym-496006"></a>

## FMetaHumanCharacterIdentity::FState::SetHighFrequencyVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1168 · function

```
void FMetaHumanCharacterIdentity::FState::SetHighFrequencyVariant(int32 InHighFrequencyVariant)
```

Границы Ctags · строки 1168–1175

```
1170 Вызывает check(Impl->MHCState)
1171 Объявляет — std::shared_ptr<TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State> NewMHCState = Impl->MHCState->Clone();
1172 Вызывает ensure(NewMHCState->SetHFVariant(static_cast<int>(InHighFrequencyVariant)))
1173 Записывает в Impl->MHCState значение NewMHCState
1174 Вызывает Impl->CachedEvaluatedState.Reset()
```

<a id="sym-496007"></a>

## FMetaHumanCharacterIdentity::FState::GetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1177 · function

```
float FMetaHumanCharacterIdentity::FState::GetFaceScale() const
```

Границы Ctags · строки 1177–1183

```
1179 Вызывает check(Impl->MHCState)
1180 Объявляет — float Scale = 1.0f;
1181 Вызывает ensure(Impl->MHCState->GetFaceScale(Scale))
1182 Возвращает Scale
```

<a id="sym-496008"></a>

## FMetaHumanCharacterIdentity::FState::SetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1185 · function

```
void FMetaHumanCharacterIdentity::FState::SetFaceScale(float InFaceScale)
```

Границы Ctags · строки 1185–1192

```
1187 Вызывает check(Impl->MHCState)
1188 Объявляет — std::shared_ptr<TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State> NewMHCState = Impl->MHCState->Clone();
1189 Вызывает ensure(NewMHCState->SetFaceScale(InFaceScale))
1190 Записывает в Impl->MHCState значение NewMHCState
1191 Вызывает Impl->CachedEvaluatedState.Reset()
```

<a id="sym-496009"></a>

## FMetaHumanCharacterIdentity::FState::SetFromBodyVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1194 · function

```
void FMetaHumanCharacterIdentity::FState::SetFromBodyVertexDeltaScale(float InFromBodyVertexDeltaScale)
```

Границы Ctags · строки 1194–1201

```
1196 Вызывает check(Impl->MHCState)
1197 Объявляет — std::shared_ptr<TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State> NewMHCState = Impl->MHCState->Clone();
1198 Вызывает NewMHCState->SetM2MHDeltaScale(InFromBodyVertexDeltaScale)
1199 Записывает в Impl->MHCState значение NewMHCState
1200 Вызывает Impl->CachedEvaluatedState.Reset()
```

<a id="sym-496010"></a>

## FMetaHumanCharacterIdentity::FState::ClearFromBodyVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1203 · function

```
void FMetaHumanCharacterIdentity::FState::ClearFromBodyVertexDeltas()
```

Границы Ctags · строки 1203–1210

```
1205 Вызывает check(Impl->MHCState)
1206 Объявляет — std::shared_ptr<TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State> NewMHCState = Impl->MHCState->Clone();
1207 Вызывает NewMHCState->ResetM2MHDelta()
1208 Записывает в Impl->MHCState значение NewMHCState
1209 Вызывает Impl->CachedEvaluatedState.Reset()
```

<a id="sym-496011"></a>

## FMetaHumanCharacterIdentity::FState::GetFromBodyVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1212 · function

```
float FMetaHumanCharacterIdentity::FState::GetFromBodyVertexDeltaScale() const
```

Границы Ctags · строки 1212–1216

```
1214 Вызывает check(Impl->MHCState)
1215 Возвращает Impl->MHCState->GetM2MHDeltaScale()
```

<a id="sym-496012"></a>

## FMetaHumanCharacterIdentity::FState::GetHighFrequencyVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1218 · function

```
int32 FMetaHumanCharacterIdentity::FState::GetHighFrequencyVariant() const
```

Границы Ctags · строки 1218–1222

```
1220 Вызывает check(Impl->MHCState)
1221 Возвращает Impl->MHCState->GetHFVariant()
```

<a id="sym-496013"></a>

## FMetaHumanCharacterIdentity::FState::GetInternalSerializationVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1224 · function

```
int32 FMetaHumanCharacterIdentity::FState::GetInternalSerializationVersion() const
```

Границы Ctags · строки 1224–1228

```
1226 Вызывает check(Impl->MHCState)
1227 Возвращает Impl->MHCState->GetSerializationVersion()
```

<a id="sym-496014"></a>

## FMetaHumanCharacterIdentity::FState::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1230 · function

```
TSharedRef<IDNAReader> FMetaHumanCharacterIdentity::FState::StateToDna(TNotNull<dna::Reader * > InDnaReader) const
```

Границы Ctags · строки 1230–1245

```
1232 Вызывает check(Impl->MHCState)
1234 Объявляет — pma::ScopedPtr<dna::MemoryStream> OutputStream = pma::makeScoped<dna::MemoryStream>();
1235 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DnaWriter = pma::makeScoped<dna::BinaryStreamWriter>(OutputStream.get());
1236 Вызывает DnaWriter.get()->setFrom(InDnaReader)
1238 Вызывает Impl->MHCAPI->StateToDna(*(Impl->MHCState), DnaWriter.get())
1239 Вызывает DnaWriter->write()
1241 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> StateDnaReader = pma::makeScoped<dna::BinaryStreamReader>(OutputStream.get());
1242 Вызывает StateDnaReader->read()
1244 Возвращает MakeShared<FLegacyDNAReader<dna::BinaryStreamReader>>(StateDnaReader.release(), FDNAConfig::Legacy())
```

<a id="sym-496015"></a>

## FMetaHumanCharacterIdentity::FState::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCharacterIdentity.cpp, строка 1247 · function

```
TSharedRef<class IDNAReader> FMetaHumanCharacterIdentity::FState::StateToDna(class UDNAAsset * InFaceDNA) const
```

Границы Ctags · строки 1247–1259

```
1249 Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream = pma::makeScoped<dna::MemoryStream>();
1250 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DnaWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get());
1252 Вызывает DnaWriter->setFrom(InFaceDNA->GetDNAReader()->Unwrap(), dna::DataLayer::All)
1253 Вызывает DnaWriter->write()
1255 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> BinaryDnaReader = pma::makeScoped<dna::BinaryStreamReader>(MemoryStream.get());
1256 Вызывает BinaryDnaReader->read()
1258 Возвращает StateToDna(BinaryDnaReader.get())
```

<a id="sym-496016"></a>

## UE::Wrappers::FMetaHumanConformer::FMetaHumanConformer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 33 · function

```
UE::Wrappers::FMetaHumanConformer::FMetaHumanConformer()
```

AST · строки 33–36

```
35 Записывает в Impl значение MakePimpl<Private>()
```

<a id="sym-496017"></a>

## UE::Wrappers::FMetaHumanConformer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 38 · function

```
bool UE::Wrappers::FMetaHumanConformer::Init(const FString & InTemplateDescriptionJson,const FString & InIdentityModelJson,const FString & InFittingConfigurationJson)
```

AST · строки 38–47

```
40 Объявляет — bool bInit = Impl->CreationAPI.Init(TCHAR_TO_ANSI(*InTemplateDescriptionJson), TCHAR_TO_ANSI(*InIdentityModelJson));
41 Если (!bInit)
43   Возвращает false
46 Возвращает Impl->CreationAPI.LoadFittingConfigurations(TCHAR_TO_ANSI(*InFittingConfigurationJson))
```

<a id="sym-496018"></a>

## UE::Wrappers::FMetaHumanConformer::SetDepthInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 49 · function

```
bool UE::Wrappers::FMetaHumanConformer::SetDepthInputData(const TMap<FString,const FFrameTrackingContourData * > & InLandmarksDataPerCamera,const TMap<FString,const float * > & InDepthMaps)
```

AST · строки 49–101

```
52 Объявляет — const FScopeLock ScopeLock(&AccessMutex);
53 Объявляет — std::map<std::string, const unsigned char*> ImageDataMap;
54 Объявляет — std::map<std::string, const std::map<std::string, TITAN_API_NAMESPACE::FaceTrackingLandmarkData>> LandmarkMap;
55 Объявляет — std::map<std::string, const float*> DepthMapDataMap;
56 Обновляет Impl->NumInputs операцией += с InDepthMaps.Num()
59 Если (Impl->FrontalCameraName.IsEmpty())
61   Если (!InLandmarksDataPerCamera.IsEmpty())
63     Записывает в Impl->FrontalCameraName значение InLandmarksDataPerCamera.CreateConstIterator()->Key
65   Иначе
67     Возвращает false
71 Перебор — for (const TPair<FString, const float*>& DpthForCamera : InDepthMaps)
73   Записывает в DepthMapDataMap[TCHAR_TO_ANSI(*DpthForCamera.Key)] значение DpthForCamera.Value
76 Перебор — for (const TPair<FString, const FFrameTrackingContourData*>& LandmarksForCamera : InLandmarksDataPerCamera)
78   Объявляет — std::map<std::string, TITAN_API_NAMESPACE::FaceTrackingLandmarkData> LandmarkMapForCamera;
80   Перебор — for (const TPair<FString, FTrackingContour>& Landmarks : LandmarksForCamera.Value->TrackingContours)
82     Если (Landmarks.Value.State.bActive)
84       Объявляет — std::vector<float> ComponentValues;
85       Вызывает ComponentValues.reserve(Landmarks.Value.DensePoints.Num() * 2)
87       Перебор — for (const FVector2D& Point : Landmarks.Value.DensePoints)
89         Вызывает ComponentValues.push_back(Point.X)
90         Вызывает ComponentValues.push_back(Point.Y)
93       Записывает в LandmarkMapForCamera[TCHAR_TO_ANSI(*Landmarks.Key)] значение TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create(ComponentValues.data(), nullptr, Landmarks.Value.DensePoints.Num(), 2)
97   Вызывает LandmarkMap.emplace(std::make_pair(TCHAR_TO_ANSI(*LandmarksForCamera.Key), LandmarkMapForCamera))
100 Возвращает Impl->CreationAPI.SetDepthInputData(LandmarkMap, DepthMapDataMap)
```

<a id="sym-496019"></a>

## UE::Wrappers::FMetaHumanConformer::SetScanInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 103 · function

```
bool UE::Wrappers::FMetaHumanConformer::SetScanInputData(const TSortedMap<FString,const FFrameTrackingContourData * > & InLandmarks2DData,const TSortedMap<FString,const FTrackingContour3D * > & InLandmarks3DData,const TArray<int32_t> & InTrianlges,const TArray<float> & InVertices,bool & bOutInvalidMeshTopology)
```

AST · строки 103–172

```
107 Объявляет — const FScopeLock ScopeLock(&AccessMutex);
108 Объявляет — std::map<std::string, const std::map<std::string, TITAN_API_NAMESPACE::FaceTrackingLandmarkData>> Landmark2DMap{};
109 Записывает в Impl->NumInputs значение 1
111 Если (Impl->FrontalCameraName.IsEmpty())
113   Если (!InLandmarks2DData.IsEmpty())
115     Записывает в Impl->FrontalCameraName значение InLandmarks2DData.CreateConstIterator()->Key
117   Иначе
117     Если (!InLandmarks3DData.IsEmpty())
119       Записывает в Impl->FrontalCameraName значение InLandmarks3DData.CreateConstIterator()->Key
121     Иначе
123       Возвращает false
127 Перебор — for (const TPair<FString, const FFrameTrackingContourData*>& LandmarksForCamera : InLandmarks2DData)
129   Объявляет — std::map<std::string, TITAN_API_NAMESPACE::FaceTrackingLandmarkData> LandmarkMapForCamera;
131   Перебор — for (const TPair<FString, FTrackingContour>& Landmarks : LandmarksForCamera.Value->TrackingContours)
133     Если (Landmarks.Value.State.bActive)
135       Объявляет — std::vector<float> ComponentValues;
136       Вызывает ComponentValues.reserve(Landmarks.Value.DensePoints.Num() * 2)
138       Перебор — for (const FVector2D& Point : Landmarks.Value.DensePoints)
140         Вызывает ComponentValues.push_back(Point.X)
141         Вызывает ComponentValues.push_back(Point.Y)
144       Записывает в LandmarkMapForCamera[TCHAR_TO_ANSI(*Landmarks.Key)] значение TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create(ComponentValues.data(), nullptr, Landmarks.Value.DensePoints.Num(),2)
148   Вызывает Landmark2DMap.emplace(std::make_pair(TCHAR_TO_ANSI(*LandmarksForCamera.Key), LandmarkMapForCamera))
151 Объявляет — std::map<std::string, const TITAN_API_NAMESPACE::FaceTrackingLandmarkData> Landmark3DMap{};
153 Перебор — for (const TPair<FString, const FTrackingContour3D*>& Landmarks : InLandmarks3DData)
156   Объявляет — std::vector<float> ComponentValues;
157   Вызывает ComponentValues.reserve(Landmarks.Value->DensePoints.Num() * 3)
159   Перебор — for (const FVector3d& Point : Landmarks.Value->DensePoints)
161     Вызывает ComponentValues.push_back(Point.X)
162     Вызывает ComponentValues.push_back(Point.Y)
163     Вызывает ComponentValues.push_back(Point.Z)
166   Вызывает Landmark3DMap.emplace(std::make_pair(TCHAR_TO_ANSI(*Landmarks.Key), TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create(ComponentValues.data(), nullptr, Landmarks.Value->DensePoints.Num(), 3)))
170 Объявляет — TITAN_API_NAMESPACE::MeshInputData MeshInputData{ InTrianlges.Num() / 3,InTrianlges.GetData(), InVertices.Num() / 3, InVertices.GetData()};
171 Возвращает Impl->CreationAPI.SetScanInputData(Landmark3DMap, Landmark2DMap, MeshInputData, bOutInvalidMeshTopology)
```

<a id="sym-496020"></a>

## UE::Wrappers::FMetaHumanConformer::SetCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 174 · function

```
bool UE::Wrappers::FMetaHumanConformer::SetCameras(const TArray<FCameraCalibration> & InCalibrations)
```

AST · строки 174–207

```
176 Объявляет — std::map<std::string, TITAN_API_NAMESPACE::OpenCVCamera> Cameras;
178 Перебор — for (const FCameraCalibration& Calibration : InCalibrations)
180   Объявляет — TITAN_API_NAMESPACE::OpenCVCamera Camera;
181   Записывает в Camera.width значение Calibration.ImageSize.X
182   Записывает в Camera.height значение Calibration.ImageSize.Y
183   Записывает в Camera.fx значение Calibration.FocalLength.X
184   Записывает в Camera.fy значение Calibration.FocalLength.Y
185   Записывает в Camera.cx значение Calibration.PrincipalPoint.X
186   Записывает в Camera.cy значение Calibration.PrincipalPoint.Y
187   Записывает в Camera.k1 значение Calibration.K1
188   Записывает в Camera.k2 значение Calibration.K2
189   Записывает в Camera.k3 значение Calibration.K3
190   Записывает в Camera.p1 значение Calibration.P1
191   Записывает в Camera.p2 значение Calibration.P2
194   Цикл — for (int32 Row = 0; Row < 4; Row++)
196     Цикл — for (int32 Col = 0; Col < 4; Col++)
198       Записывает в Camera.Extrinsics[Row * 4 + Col] значение Calibration.Transform.M[Row][Col]
202   Вызывает check(Cameras.find(TCHAR_TO_ANSI(*Calibration.CameraId)) == Cameras.end())
203   Записывает в Cameras[TCHAR_TO_ANSI(*Calibration.CameraId)] значение Camera
206 Возвращает Impl->CreationAPI.SetCameras(Cameras)
```

<a id="sym-496021"></a>

## UE::Wrappers::FMetaHumanConformer::FitIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 211 · function

```
EIdentityErrorCode UE::Wrappers::FMetaHumanConformer::FitIdentity(TArray<float> & OutVerticesFace,TArray<float> & OutVerticesLeftEye,TArray<float> & OutVerticesRightEye,TArray<float> & OutStackedToScanTransforms,TArray<float> & OutStackedToScanScales,bool bInFitEyes,const FString & InDebuggingDataFolder)
```

AST · строки 211–317

```
213 Если (!InDebuggingDataFolder.IsEmpty())
215   Вызывает Impl->CreationAPI.SaveDebuggingData(TCHAR_TO_ANSI(*InDebuggingDataFolder))
218 Если (OutVerticesFace.Num() != NumElementsFace)
220   Вызывает OutVerticesFace.SetNum(NumElementsFace)
223 Если (OutStackedToScanTransforms.Num() != Impl->NumInputs * 16)
225   Вызывает OutStackedToScanTransforms.SetNum(Impl->NumInputs * 16)
228 Если (OutStackedToScanScales.Num() != Impl->NumInputs)
230   Вызывает OutStackedToScanScales.SetNum(Impl->NumInputs)
233 Объявляет — const int32 NumNonRigidFitIterations = 5;
237 Объявляет — bool bResult = Impl->CreationAPI.FitRigid(OutVerticesFace.GetData(), OutStackedToScanTransforms.GetData(), OutStackedToScanScales.GetData(), 10, /*autoMode=*/true);
238 Объявляет — EIdentityErrorCode Result = EIdentityErrorCode::None;
240 Если (bResult)
242   Записывает в bResult значение Impl->CreationAPI.FitNonRigid(OutVerticesFace.GetData(), OutStackedToScanTransforms.GetData(), OutStackedToScanScales.GetData(), 10, /*autoMode=*/true)
245 Вызывает Impl->CreationAPI.SetAutoMultiViewLandmarkMasking(true)
246 Если (bResult)
248   Записывает в bResult значение Impl->CreationAPI.FitNonRigid(OutVerticesFace.GetData(), OutStackedToScanTransforms.GetData(), OutStackedToScanScales.GetData(), NumNonRigidFitIterations, /*autoMode=*/false)
252 Если (bInFitEyes)
254   Если (OutVerticesLeftEye.Num() != NumElementsEye)
256     Вызывает OutVerticesLeftEye.SetNum(NumElementsEye)
258   Если (OutVerticesRightEye.Num() != NumElementsEye)
260     Вызывает OutVerticesRightEye.SetNum(NumElementsEye)
263   Объявляет — const int32 NumFitEyesIterations = 10;
265   Если (bResult)
267     Записывает в bResult значение Impl->CreationAPI.FitEyes(OutVerticesLeftEye.GetData(), OutVerticesRightEye.GetData(), true, NumFitEyesIterations)
270   Если (bResult)
272     Записывает в bResult значение Impl->CreationAPI.CalculateAndUpdateScanMask(TCHAR_TO_ANSI(*Impl->FrontalCameraName), TITAN_API_NAMESPACE::ScanMaskType::EYE_FITTING)
275   Если (bResult)
278     Записывает в bResult значение Impl->CreationAPI.FitEyes(OutVerticesLeftEye.GetData(), OutVerticesRightEye.GetData(), true, NumFitEyesIterations, true, TCHAR_TO_ANSI(*InDebuggingDataFolder))
283   Если (bResult)
285     Записывает в bResult значение Impl->CreationAPI.CalculateAndUpdateScanMask(TCHAR_TO_ANSI(*Impl->FrontalCameraName), TITAN_API_NAMESPACE::ScanMaskType::GLOBAL)
289   Если (bResult)
291     Записывает в bResult значение Impl->CreationAPI.FitPerVertex(OutVerticesFace.GetData(), OutStackedToScanTransforms.GetData(), OutStackedToScanScales.GetData(), 15, TCHAR_TO_ANSI(*InDebuggingDataFolder))
294   Если (!bResult)
296     Записывает в Result значение EIdentityErrorCode::FitEyesFailed
299 Иначе
302   Если (bResult)
304     Записывает в bResult значение Impl->CreationAPI.FitPerVertex(OutVerticesFace.GetData(), OutStackedToScanTransforms.GetData(), OutStackedToScanScales.GetData(), 3, TCHAR_TO_ANSI(*InDebuggingDataFolder))
307   Записывает в OutVerticesLeftEye значение {}
308   Записывает в OutVerticesRightEye значение {}
310   Если (!bResult)
312     Записывает в Result значение EIdentityErrorCode::SolveFailed
316 Возвращает Result
```

<a id="sym-496022"></a>

## UE::Wrappers::FMetaHumanConformer::UpdateTeethSource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 319 · function

```
bool UE::Wrappers::FMetaHumanConformer::UpdateTeethSource(const TArray<uint8> & InDNA)
```

AST · строки 319–333

```
321 Объявляет — pma::ScopedPtr<dna::MemoryStream> InStream = pma::makeScoped<dna::MemoryStream>();
322 Вызывает InStream->write((const char*)InDNA.GetData(), (InDNA.Num() * sizeof(uint8)) / sizeof(char))
324 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> Reader = pma::makeScoped<dna::BinaryStreamReader>(InStream.get());
325 Вызывает Reader->read()
326 Объявляет — dna::BinaryStreamReader* InputDna = Reader.get();
328 Объявляет — std::vector<dna::Position> TeethVerticesFromDna;
329 Цикл — for (uint32_t Vertex = 0; Vertex < InputDna->getVertexPositionCount(1); ++Vertex)
330   Вызывает TeethVerticesFromDna.push_back(InputDna->getVertexPosition(1, Vertex))
332 Возвращает Impl->CreationAPI.UpdateTeethSource((const float*)TeethVerticesFromDna.data())
```

<a id="sym-496023"></a>

## UE::Wrappers::FMetaHumanConformer::CalcTeethDepthDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 335 · function

```
bool UE::Wrappers::FMetaHumanConformer::CalcTeethDepthDelta(float InDeltaDistanceFromCamera,float & OutDx,float & OutDy,float & OutDz)
```

Возвращает результат Impl->CreationAPI.CalcTeethDepthDelta с аргументами InDeltaDistanceFromCamera, OutDx, OutDy, OutDz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает Impl->CreationAPI.CalcTeethDepthDelta(InDeltaDistanceFromCamera, OutDx, OutDy, OutDz)
```

<a id="sym-496024"></a>

## UE::Wrappers::FMetaHumanConformer::FitTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 341 · function

```
bool UE::Wrappers::FMetaHumanConformer::FitTeeth(TArray<float> & OutVerticesTeeth,const FString & InDebuggingDataFolder)
```

AST · строки 341–354

```
343 Если (!InDebuggingDataFolder.IsEmpty())
345   Вызывает Impl->CreationAPI.SaveDebuggingData(TCHAR_TO_ANSI(*InDebuggingDataFolder))
348 Если (OutVerticesTeeth.Num() != NumElementsTeeth)
350   Вызывает OutVerticesTeeth.SetNum(NumElementsTeeth)
353 Возвращает Impl->CreationAPI.FitTeeth(OutVerticesTeeth.GetData(), 3, TCHAR_TO_ANSI(*InDebuggingDataFolder))
```

<a id="sym-496025"></a>

## UE::Wrappers::FMetaHumanConformer::UpdateRigWithTeethMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 356 · function

```
bool UE::Wrappers::FMetaHumanConformer::UpdateRigWithTeethMeshVertices(const TArray<uint8> & InDNA,const TArray<float> & InVertices,TArray<uint8> & OutDNA)
```

AST · строки 356–390

```
358 Объявляет — pma::ScopedPtr<dna::MemoryStream> InStream = pma::makeScoped<dna::MemoryStream>();
359 Вызывает InStream->write((const char*)InDNA.GetData(), (InDNA.Num() * sizeof(uint8)) / sizeof(char))
361 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> Reader = pma::makeScoped<dna::BinaryStreamReader>(InStream.get());
362 Вызывает Reader->read()
364 Объявляет — pma::ScopedPtr<dna::MemoryStream> OutStream = pma::makeScoped<trio::MemoryStream>();
365 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> Writer = pma::makeScoped<dna::BinaryStreamWriter>(OutStream.get());
366 Вызывает Writer->setFrom(Reader.get())
368 Объявляет — const int32_t NumVertices = NumElementsFace / 3;
369 Объявляет — std::vector<float> MaskData(NumVertices);
370 Объявляет — bool bIsOK = Impl->CreationAPI.GetFittingMask(MaskData.data(), TITAN_API_NAMESPACE::FittingMaskType::MOUTH_SOCKET);
372 Если (bIsOK)
374   Записывает в bIsOK значение Impl->RefinementAPI.SetRefinementMask(NumVertices, MaskData.data(), TITAN_API_NAMESPACE::RefinementMaskType::MOUTH_SOCKET)
376   Если (bIsOK)
378     Записывает в bIsOK значение Impl->RefinementAPI.UpdateRigWithTeethMeshVertices(Reader.get(), InVertices.GetData(), Writer.get())
380     Если (bIsOK)
382       Вызывает Writer->write()
383       Вызывает OutDNA.SetNumUninitialized((OutStream->size() * sizeof(char)) / sizeof(uint8))
384       Вызывает OutStream->read((char*)OutDNA.GetData(), OutStream->size())
389 Возвращает bIsOK
```

<a id="sym-496026"></a>

## UE::Wrappers::FMetaHumanConformer::ResetInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 392 · function

```
bool UE::Wrappers::FMetaHumanConformer::ResetInputData()
```

AST · строки 392–397

```
394 Записывает в Impl->NumInputs значение 0
396 Возвращает Impl->CreationAPI.ResetInputData()
```

<a id="sym-496027"></a>

## UE::Wrappers::FMetaHumanConformer::GenerateBrowMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 399 · function

```
bool UE::Wrappers::FMetaHumanConformer::GenerateBrowMeshLandmarks(const FString & InCameraName,TArray<uint8> & OutJsonStream,float & OutFractionLandmarksInBrowRegion,bool bInConcatenate) const
```

AST · строки 399–416

```
401 Объявляет — std::string JsonString;
402 Записывает в OutFractionLandmarksInBrowRegion значение 1.0f
403 Объявляет — bool bIsOK = Impl->CreationAPI.GenerateBrowMeshLandmarks(TCHAR_TO_UTF8(*InCameraName), JsonString, OutFractionLandmarksInBrowRegion, bInConcatenate);
405 Если (bIsOK)
407   Вызывает OutJsonStream.SetNum(JsonString.length())
408   Вызывает memcpy(OutJsonStream.GetData(), JsonString.c_str(), JsonString.length())
410 Иначе
412   Вызывает OutJsonStream.Reset()
415 Возвращает bIsOK
```

<a id="sym-496028"></a>

## UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 418 · function

```
bool UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig(const FString & InConfigurationJson,UDNAAsset * InDNAAsset)
```

AST · строки 418–426

```
420 Если (!InDNAAsset)
422   Возвращает false
425 Возвращает CheckPcaModelFromDnaRigConfig(InConfigurationJson, InDNAAsset->GetDNAReader())
```

<a id="sym-496029"></a>

## UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 428 · function

```
bool UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig(const FString & InConfigurationJson,TSharedPtr<IDNAReader> InDNAReader)
```

AST · строки 428–438

```
430 Объявляет — TArray<uint8> DNA = DNAToBuffer(InDNAReader);
432 Объявляет — pma::ScopedPtr<dna::MemoryStream> InStream = pma::makeScoped<dna::MemoryStream>();
433 Вызывает InStream->write((const char*)DNA.GetData(), (DNA.Num() * sizeof(uint8)) / sizeof(char))
434 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> Reader = pma::makeScoped<dna::BinaryStreamReader>(InStream.get());
435 Вызывает Reader->read()
437 Возвращает (TITAN_API_NAMESPACE::ActorCreationAPI::CheckPcaModelFromDnaRigConfig(TCHAR_TO_UTF8(*InConfigurationJson), Reader.get()))
```

<a id="sym-496030"></a>

## UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 440 · function

```
bool UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(const FString & InConfigurationJson,const TArray<uint8> & InDNABuffer,TArray<uint8> & OutPCARigMemoryBuffer,const FString & InDebuggingDataFolder)
```

AST · строки 440–463

```
442 Объявляет — pma::ScopedPtr<dna::MemoryStream> InStream = pma::makeScoped<dna::MemoryStream>();
443 Вызывает InStream->write((const char*)InDNABuffer.GetData(), (InDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
444 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> Reader = pma::makeScoped<dna::BinaryStreamReader>(InStream.get());
445 Вызывает Reader->read()
447 Объявляет — pma::ScopedPtr<dna::MemoryStream> OutStream = pma::makeScoped<trio::MemoryStream>();
448 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> Writer = pma::makeScoped<dna::BinaryStreamWriter>(OutStream.get());
451 Если (TITAN_API_NAMESPACE::ActorCreationAPI::CalculatePcaModelFromDnaRig(TCHAR_TO_UTF8(*InConfigurationJson), Reader.get(), Writer.get(), TCHAR_TO_ANSI(*InDebuggingDataFolder)))
453   Вызывает Writer->write()
454   Вызывает OutPCARigMemoryBuffer.SetNumUninitialized((OutStream->size() * sizeof(char)) / sizeof(uint8))
455   Вызывает OutStream->read((char*)OutPCARigMemoryBuffer.GetData(), OutStream->size())
456   Возвращает true
458 Иначе
460   Возвращает false
```

<a id="sym-496031"></a>

## UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 465 · function

```
bool UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(const FString & InConfigurationJson,const FString & InDNAFilename,TArray<uint8> & OutPCARigMemoryBuffer)
```

AST · строки 465–486

```
467 Объявляет — std::string DNAFilename = std::string(TCHAR_TO_UTF8(*InDNAFilename));
468 Объявляет — pma::ScopedPtr<dna::FileStream> ReaderStream = pma::makeScoped<dna::FileStream>(DNAFilename.c_str(), dna::FileStream::AccessMode::Read, dna::FileStream::OpenMode::Binary);
469 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> Reader = pma::makeScoped<dna::BinaryStreamReader>(ReaderStream.get());
470 Вызывает Reader->read()
472 Объявляет — pma::ScopedPtr<dna::MemoryStream> WriterStream = pma::makeScoped<trio::MemoryStream>();
473 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> Writer = pma::makeScoped<dna::BinaryStreamWriter>(WriterStream.get());
475 Если (TITAN_API_NAMESPACE::ActorCreationAPI::CalculatePcaModelFromDnaRig(TCHAR_TO_UTF8(*InConfigurationJson), Reader.get(), Writer.get()))
477   Вызывает Writer->write()
478   Вызывает OutPCARigMemoryBuffer.SetNumUninitialized((WriterStream->size() * sizeof(char)) / sizeof(uint8))
479   Вызывает WriterStream->read((char*)OutPCARigMemoryBuffer.GetData(), WriterStream->size())
480   Возвращает true
482 Иначе
484   Возвращает false
```

<a id="sym-496032"></a>

## UE::Wrappers::FMetaHumanConformer::FitRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 488 · function

```
bool UE::Wrappers::FMetaHumanConformer::FitRigid(TArray<float> & OutVerticesFace,TArray<float> & OutStackedToScanTranform,TArray<float> & OutStackedToScanScale,int32 InIterations)
```

AST · строки 488–506

```
490 Если (OutVerticesFace.Num() != NumElementsFace)
492   Вызывает OutVerticesFace.SetNum(NumElementsFace)
495 Если (OutStackedToScanTranform.Num() != Impl->NumInputs * 16)
497   Вызывает OutStackedToScanTranform.SetNum(Impl->NumInputs * 16)
500 Если (OutStackedToScanScale.Num() != Impl->NumInputs)
502   Вызывает OutStackedToScanScale.SetNum(Impl->NumInputs)
505 Возвращает Impl->CreationAPI.FitRigid(OutVerticesFace.GetData(), OutStackedToScanTranform.GetData(), OutStackedToScanScale.GetData(), InIterations)
```

<a id="sym-496033"></a>

## UE::Wrappers::FMetaHumanConformer::FitPcaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 508 · function

```
bool UE::Wrappers::FMetaHumanConformer::FitPcaRig(const TArray<uint8> & InPcaRig,const TArray<uint8> & InNeutralDNABuffer,TArray<float> & OutVerticesFace,TArray<float> & OutStackedToScanTranform,TArray<float> & OutStackedToScanScale,const FString & InDebuggingDataFolder)
```

AST · строки 508–552

```
512 Объявляет — TArray<float> NeutralFaceVertices;
513 Объявляет — pma::ScopedPtr<dna::MemoryStream> InStream = pma::makeScoped<dna::MemoryStream>();
514 Вызывает InStream->write((const char*)InNeutralDNABuffer.GetData(), (InNeutralDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
516 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> Reader = pma::makeScoped<dna::BinaryStreamReader>(InStream.get());
517 Вызывает Reader->read()
518 Объявляет — dna::BinaryStreamReader* InputDna = Reader.get();
520 Вызывает NeutralFaceVertices.SetNumUninitialized(NumElementsFace)
521 Объявляет — std::vector<dna::Position> TeethVerticesFromDna;
522 Цикл — for (uint32_t Vertex = 0; Vertex < InputDna->getVertexPositionCount(0); ++Vertex)
523   Объявляет — dna::Position CurVertex = InputDna->getVertexPosition(0, Vertex);
524   Записывает в NeutralFaceVertices[Vertex * 3] значение CurVertex.x
525   Записывает в NeutralFaceVertices[Vertex * 3 + 1] значение CurVertex.y
526   Записывает в NeutralFaceVertices[Vertex * 3 + 2] значение CurVertex.z
530 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAStream = pma::makeScoped<dna::MemoryStream>();
531 Вызывает DNAStream->write((const char*)InPcaRig.GetData(), (InPcaRig.Num() * sizeof(uint8)) / sizeof(char))
533 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DNAReader = pma::makeScoped<dna::BinaryStreamReader>(DNAStream.get());
534 Вызывает DNAReader->read()
536 Если (OutVerticesFace.Num() != NumElementsFace)
538   Вызывает OutVerticesFace.SetNum(NumElementsFace)
541 Если (OutStackedToScanTranform.Num() != Impl->NumInputs * 16)
543   Вызывает OutStackedToScanTranform.SetNum(Impl->NumInputs * 16)
546 Если (OutStackedToScanScale.Num() != Impl->NumInputs)
548   Вызывает OutStackedToScanScale.SetNum(Impl->NumInputs)
551 Возвращает Impl->CreationAPI.FitPcaRig(DNAReader.get(), OutVerticesFace.GetData(), OutStackedToScanTranform.GetData(), OutStackedToScanScale.GetData(), NeutralFaceVertices.GetData(), 3, TCHAR_TO_ANSI(*InDebuggingDataFolder))
```

<a id="sym-496034"></a>

## UE::Wrappers::FMetaHumanConformer::SetModelRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 554 · function

```
bool UE::Wrappers::FMetaHumanConformer::SetModelRegularization(float InValue)
```

AST · строки 554–559

```
556 Вызывает Impl->CreationAPI.SetModelRegularization(InValue)
558 Возвращает true
```

<a id="sym-496035"></a>

## UE::Wrappers::FMetaHumanConformer::ApplyDeltaDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 562 · function

```
bool UE::Wrappers::FMetaHumanConformer::ApplyDeltaDNA(const TArray<uint8> & InRawDNABuffer,const TArray<uint8> & InRawDeltaDNABuffer,TArray<uint8> & OutRawCombinedUnscaledDNABuffer) const
```

AST · строки 562–589

```
564 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAStream = pma::makeScoped<dna::MemoryStream>();
565 Вызывает DNAStream->write((const char*)InRawDNABuffer.GetData(), (InRawDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
566 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DNAReader = pma::makeScoped<dna::BinaryStreamReader>(DNAStream.get());
567 Вызывает DNAReader->read()
569 Объявляет — pma::ScopedPtr<dna::MemoryStream> DeltaDNAStream = pma::makeScoped<dna::MemoryStream>();
570 Вызывает DeltaDNAStream->write((const char*)InRawDeltaDNABuffer.GetData(), (InRawDeltaDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
571 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DeltaDNAReader = pma::makeScoped<dna::BinaryStreamReader>(DeltaDNAStream.get());
572 Вызывает DeltaDNAReader->read()
574 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAOutStream = pma::makeScoped<dna::MemoryStream>();
575 Объявляет — pma::AlignedMemoryResource MemResOut;
576 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(DNAOutStream.get(), &MemResOut);
578 Если (Impl->RefinementAPI.ApplyDNA(DNAReader.get(), DeltaDNAReader.get(), DNAWriter.get()))
580   Вызывает DNAWriter->write()
581   Вызывает OutRawCombinedUnscaledDNABuffer.SetNumUninitialized((DNAOutStream->size() * sizeof(char)) / sizeof(uint8))
582   Вызывает DNAOutStream->read((char*)OutRawCombinedUnscaledDNABuffer.GetData(), DNAOutStream->size())
583   Возвращает true
585 Иначе
587   Возвращает false
```

<a id="sym-496036"></a>

## UE::Wrappers::FMetaHumanConformer::ApplyScaleToDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 592 · function

```
bool UE::Wrappers::FMetaHumanConformer::ApplyScaleToDNA(const TArray<uint8> & InRawDNABuffer,float InScale,const FVector & InScalingPivot,TArray<uint8> & OutRawScaledDNABuffer) const
```

AST · строки 592–617

```
594 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAStream = pma::makeScoped<dna::MemoryStream>();
595 Вызывает DNAStream->write((const char*)InRawDNABuffer.GetData(), (InRawDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
596 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DNAReader = pma::makeScoped<dna::BinaryStreamReader>(DNAStream.get());
597 Вызывает DNAReader->read()
599 Объявляет — float Pivot[3] = { InScalingPivot.X, InScalingPivot.Y, InScalingPivot.Z };
601 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAOutStream = pma::makeScoped<dna::MemoryStream>();
602 Объявляет — pma::AlignedMemoryResource MemResOut;
603 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(DNAOutStream.get(), &MemResOut);
604 Вызывает DNAWriter->setFrom(DNAReader.get())
606 Если (Impl->RefinementAPI.ScaleRig(DNAReader.get(), InScale, &Pivot[0], DNAWriter.get()))
608   Вызывает DNAWriter->write()
609   Вызывает OutRawScaledDNABuffer.SetNumUninitialized((DNAOutStream->size() * sizeof(char)) / sizeof(uint8))
610   Вызывает DNAOutStream->read((char*)OutRawScaledDNABuffer.GetData(), DNAOutStream->size())
611   Возвращает true
613 Иначе
615   Возвращает false
```

<a id="sym-496037"></a>

## UE::Wrappers::FMetaHumanConformer::TransformRigOrigin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 619 · function

```
bool UE::Wrappers::FMetaHumanConformer::TransformRigOrigin(const TArray<uint8> & InRawDNABuffer,const FMatrix44f & InTransformMatrix,TArray<uint8> & OutTransformedDNABuffer) const
```

AST · строки 619–640

```
621 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAStream = pma::makeScoped<dna::MemoryStream>();
622 Вызывает DNAStream->write((const char*)InRawDNABuffer.GetData(), (InRawDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
623 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DNAReader = pma::makeScoped<dna::BinaryStreamReader>(DNAStream.get());
624 Вызывает DNAReader->read()
626 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAOutStream = pma::makeScoped<dna::MemoryStream>();
627 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(DNAOutStream.get());
629 Если (Impl->RefinementAPI.TransformRigOrigin(DNAReader.get(), &InTransformMatrix.M[0][0], DNAWriter.get()))
631   Вызывает DNAWriter->write()
632   Вызывает OutTransformedDNABuffer.SetNumUninitialized((DNAOutStream->size() * sizeof(char)) / sizeof(uint8))
633   Вызывает DNAOutStream->read((char*)OutTransformedDNABuffer.GetData(), DNAOutStream->size())
634   Возвращает true
636 Иначе
638   Возвращает false
```

<a id="sym-496038"></a>

## UE::Wrappers::FMetaHumanConformer::CheckControlsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 642 · function

```
bool UE::Wrappers::FMetaHumanConformer::CheckControlsConfig(const FString & InControlsConfigJson) const
```

AST · строки 642–645

```
644 Возвращает Impl->RefinementAPI.CheckControlsConfig(TCHAR_TO_ANSI(*InControlsConfigJson))
```

<a id="sym-496039"></a>

## UE::Wrappers::FMetaHumanConformer::RefineTeethPlacement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 647 · function

```
bool UE::Wrappers::FMetaHumanConformer::RefineTeethPlacement(const FString & InControlsConfigJson,const TArray<uint8> & InRawDNAPlusDeltaDNABuffer,const TArray<uint8> & InRawDNABuffer,TArray<uint8> & OutRawRefinedDNAPlusDeltaDNABuffer) const
```

AST · строки 647–689

```
649 Объявляет — const int32_t NumVertices = NumElementsFace / 3;
650 Объявляет — std::vector<float> TeethRefinementMask(NumVertices);
651 Объявляет — bool bIsOK = Impl->CreationAPI.GetFittingMask(TeethRefinementMask.data(), TITAN_API_NAMESPACE::FittingMaskType::TEETH_HEAD_COLLISION_INTERFACE);
652 Если (!bIsOK)
654   Возвращает false
657 Записывает в bIsOK значение Impl->RefinementAPI.SetRefinementMask(NumVertices, TeethRefinementMask.data(), TITAN_API_NAMESPACE::RefinementMaskType::TEETH_PLACEMENT)
658 Если (!bIsOK)
660   Возвращает false
663 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAPlusDeltaDNAStream = pma::makeScoped<dna::MemoryStream>();
664 Вызывает DNAPlusDeltaDNAStream->write((const char*)InRawDNAPlusDeltaDNABuffer.GetData(), (InRawDNAPlusDeltaDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
665 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DNAPlusDeltaDNAReader = pma::makeScoped<dna::BinaryStreamReader>(DNAPlusDeltaDNAStream.get());
666 Вызывает DNAPlusDeltaDNAReader->read()
668 Объявляет — pma::ScopedPtr<dna::MemoryStream> DNAStream = pma::makeScoped<dna::MemoryStream>();
669 Вызывает DNAStream->write((const char*)InRawDNABuffer.GetData(), (InRawDNABuffer.Num() * sizeof(uint8)) / sizeof(char))
670 Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> DNAReader = pma::makeScoped<dna::BinaryStreamReader>(DNAStream.get());
671 Вызывает DNAReader->read()
673 Объявляет — pma::ScopedPtr<dna::MemoryStream> OutRawRefinedDNAPlusDeltaDNABufferStream = pma::makeScoped<trio::MemoryStream>();
674 Объявляет — pma::AlignedMemoryResource MemResOut;
675 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> Writer = pma::makeScoped<dna::BinaryStreamWriter>(OutRawRefinedDNAPlusDeltaDNABufferStream.get(), &MemResOut);
676 Вызывает Writer->setFrom(DNAPlusDeltaDNAReader.get())
678 Если (Impl->RefinementAPI.RefineTeethPlacement(DNAPlusDeltaDNAReader.get(), DNAReader.get(), TCHAR_TO_ANSI(*InControlsConfigJson), Writer.get()))
680   Вызывает Writer->write()
681   Вызывает OutRawRefinedDNAPlusDeltaDNABuffer.SetNumUninitialized((OutRawRefinedDNAPlusDeltaDNABufferStream->size() * sizeof(char)) / sizeof(uint8))
682   Вызывает OutRawRefinedDNAPlusDeltaDNABufferStream->read((char*)OutRawRefinedDNAPlusDeltaDNABuffer.GetData(), OutRawRefinedDNAPlusDeltaDNABufferStream->size())
683   Возвращает true
685 Иначе
687   Возвращает false
```

<a id="sym-496040"></a>

## UE::Wrappers::FMetaHumanConformer::DNAToBuffer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 692 · function

```
TArray<uint8> UE::Wrappers::FMetaHumanConformer::DNAToBuffer(UDNAAsset * InDNAAsset)
```

AST · строки 692–700

```
694 Если (!InDNAAsset)
696   Возвращает TArray<uint8>()
699 Возвращает DNAToBuffer(InDNAAsset->GetDNAReader())
```

<a id="sym-496041"></a>

## UE::Wrappers::FMetaHumanConformer::DNAToBuffer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanConformer.cpp, строка 702 · function

```
TArray<uint8> UE::Wrappers::FMetaHumanConformer::DNAToBuffer(TSharedPtr<IDNAReader> InDNAReader)
```

AST · строки 702–722

```
704 Объявляет — TArray<uint8> Buffer;
706 Если (!InDNAReader)
708   Возвращает Buffer
712 Объявляет — pma::ScopedPtr<dna::MemoryStream> Stream = pma::makeScoped<trio::MemoryStream>();
713 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> Writer = pma::makeScoped<dna::BinaryStreamWriter>(Stream.get());
715 Вызывает Writer->setFrom(InDNAReader->Unwrap())
716 Вызывает Writer->write()
718 Вызывает Buffer.SetNumUninitialized((Stream->size() * sizeof(char)) / sizeof(uint8))
719 Вызывает Stream->read((char*)Buffer.GetData(), Stream->size())
721 Возвращает Buffer
```

<a id="sym-496042"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechLib.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(Autorigger,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

Комментарий исходника

```
don't display verbose log messages from the core tech
```

<a id="sym-496043"></a>

## AutoriggerLogFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechLib.cpp, строка 18 · function

```
void AutoriggerLogFunction(TITAN_NAMESPACE::LogLevel logLevel,const char * format,...)
```

AST · строки 18–48

```
20 Объявляет — using namespace TITAN_NAMESPACE;
22 Ветка препроцессора — #if !NO_LOGGING
23   Вызывает va_list(Args)
24   Вызывает va_start(Args, format)
25   Объявляет — char Buffer[1024];
26   Ветка препроцессора — #ifdef _MSC_VER
27     Вызывает vsnprintf_s(Buffer, sizeof(Buffer), _TRUNCATE, format, Args)
28     Ветка препроцессора — #else
29       Вызывает vsnprintf(Buffer, sizeof(Buffer), format, Args)
31   Вызывает va_end(Args)
33   Объявляет — FString MessageW(Buffer);
35   Выбор ветви — switch (logLevel)
37     Ветка LogLevel::DEBUG
37       Выходит из ближайшего цикла или switch — break;
38     Ветка LogLevel::INFO
38       Выходит из ближайшего цикла или switch — break;
39     Ветка LogLevel::ERR
39       Вызывает UE_LOGF(Autorigger, Error, "%ls", *MessageW)
39       Выходит из ближайшего цикла или switch — break;
40     Ветка LogLevel::FATAL
40       Вызывает UE_LOGF(Autorigger, Error, "%ls", *MessageW)
40       Выходит из ближайшего цикла или switch — break;
41     Ветка LogLevel::CRITICAL
41       Вызывает UE_LOGF(Autorigger, Error, "%ls", *MessageW)
41       Выходит из ближайшего цикла или switch — break;
42     Ветка LogLevel::WARNING
42       Вызывает UE_LOGF(Autorigger, Warning, "%ls", *MessageW)
42       Выходит из ближайшего цикла или switch — break;
43     Ветка LogLevel::VERBOSE
43       Выходит из ближайшего цикла или switch — break;
44     Ветка default
44       Вызывает UE_LOGF(Autorigger, Error, "%ls", *MessageW)
```

<a id="sym-496044"></a>

## FMetaHumanCoreTechLib::StartupModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechLib.cpp, строка 53 · function

```
void FMetaHumanCoreTechLib::StartupModule()
```

AST · строки 53–57

```
55 Записывает в MemoryResource значение MakeUnique<FMemoryResource>()
56 Записывает в TITAN_NAMESPACE::GetIntegrationParams() значение { TITAN_NAMESPACE::Logger(AutoriggerLogFunction), MemoryResource.Get() }
```

<a id="sym-496045"></a>

## FMetaHumanCoreTechLib::ShutdownModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechLib.cpp, строка 59 · function

```
void FMetaHumanCoreTechLib::ShutdownModule()
```

Передаёт управление MemoryResource.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает MemoryResource.Reset()
```

<a id="sym-496046"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechLibGlobals.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanCoreTechLib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-496047"></a>

## FMetaHumanCoreTechLibVersion::GetMetaHumanCoreTechLibVersionString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechLibVersion.cpp, строка 13 · function

```
FString FMetaHumanCoreTechLibVersion::GetMetaHumanCoreTechLibVersionString()
```

Возвращает результат TitanLibVersionAsEngineVersion.ToString с аргументами EVersionComponent::Patch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TitanLibVersionAsEngineVersion.ToString(EVersionComponent::Patch)
```

<a id="sym-496048"></a>

## UE::MetaHuman::GetClosestUVIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechMeshUtils.cpp, строка 13 · function

```
TArray<TPair<int32,float>> UE::MetaHuman::GetClosestUVIndices(const TArray<FVector2f> & InMeshUVs,const TArray<FVector2f> & InInputUVs)
```

AST · строки 13–32

```
15 Объявляет — TArray<TPair<int32, float>> CorrespondingIndices;
17 Объявляет — const Eigen::Map<const Eigen::Matrix<float, 2, -1>> MeshUVsEigen((const float*)InMeshUVs.GetData(), 2, InMeshUVs.Num());
18 Объявляет — const Eigen::Map<const Eigen::Matrix<float, 2, -1>> InputUVsEigen((const float*)InInputUVs.GetData(), 2, InInputUVs.Num());
20 Объявляет — TITAN_NAMESPACE::KdTree<float, TITAN_NAMESPACE::NoCompatibility<float>, 2> MeshUVsKdTree(MeshUVsEigen.transpose());
23 Объявляет — const float SqrtMaxDist = FMath::Sqrt(TNumericLimits<float>::Max());
25 Цикл — for (int Index = 0; Index < InputUVsEigen.cols(); ++Index)
27   Объявляет — Eigen::Vector2f InputUV = InputUVsEigen.col(Index).transpose();
28   Объявляет — std::pair<int64_t, float> Result = MeshUVsKdTree.getClosestPoint(InputUV, SqrtMaxDist);
29   Вызывает CorrespondingIndices.Emplace(static_cast<int32>(Result.first), Result.second)
31 Возвращает CorrespondingIndices
```

<a id="sym-496049"></a>

## UE::MetaHuman::GetNeighbouringVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechMeshUtils.cpp, строка 34 · function

```
TMap<int32,TArray<int32>> UE::MetaHuman::GetNeighbouringVertices(const TSharedPtr<IDNAReader> & InDNAReader,int32 InDNAMeshIndex,const TArray<int32> & InVertexIds)
```

AST · строки 34–67

```
36 Объявляет — TMap<int32, TArray<int32>> NeighbouringVertices;
38 Объявляет — TITAN_NAMESPACE::RigGeometry<float> RigGeometry;
39 Вызывает RigGeometry.Init(InDNAReader->Unwrap())
41 Если (!RigGeometry.IsValid(InDNAMeshIndex))
43   Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Warning, "DNA mesh index is not valid for DNA reader")
44   Возвращает {}
47 Объявляет — const TITAN_NAMESPACE::Mesh<float>& Mesh = RigGeometry.GetMesh(InDNAMeshIndex);
48 Объявляет — std::vector<std::vector<int>> MeshVertexNeighbours;
49 Вызывает MeshVertexNeighbours.resize(Mesh.NumVertices())
50 Перебор — for (const std::pair<int, int>& Edge : Mesh.GetEdges({}))
52   Вызывает MeshVertexNeighbours[Edge.first].push_back(Edge.second)
53   Вызывает MeshVertexNeighbours[Edge.second].push_back(Edge.first)
56 Перебор — for (int32 VertexId : InVertexIds)
58   Объявляет — TArray<int32> MeshNeighbours;
59   Если (VertexId >= 0 && VertexId < MeshVertexNeighbours.size())
61     Вызывает MeshNeighbours.Append(MeshVertexNeighbours[VertexId].data(), MeshVertexNeighbours[VertexId].size())
63   Вызывает NeighbouringVertices.Add(VertexId, MoveTemp(MeshNeighbours))
66 Возвращает NeighbouringVertices
```

<a id="sym-496050"></a>

## UE::MetaHuman::GetJointWorldTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanCoreTechMeshUtils.cpp, строка 69 · function

```
TArray<FVector3f> UE::MetaHuman::GetJointWorldTranslations(const TSharedPtr<IDNAReader> & InDNAReader)
```

AST · строки 69–96

```
71 Объявляет — TArray<FVector3f> JointTranslations;
72 Вызывает JointTranslations.SetNumUninitialized(InDNAReader->GetJointCount())
74 Объявляет — const int32 NumMeshes = InDNAReader->GetMeshCount();
75 Объявляет — const int32 NumLODs = InDNAReader->GetLODCount();
76 Если (NumMeshes == 0)
78   Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Warning, "GetJointWorldTranslations: DNA reader has no meshes, returning empty joint translations")
79   Возвращает {}
81 Если (NumLODs != NumMeshes)
83   Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Warning, "GetJointWorldTranslations: DNA reader LOD count (%d) does not match mesh count (%d), returning empty joint translations", NumLODs, NumMeshes)
84   Возвращает {}
87 Объявляет — TITAN_NAMESPACE::BodyGeometry<float> Geometry;
88 Вызывает Geometry.Init(InDNAReader->Unwrap())
89 Цикл — for (uint16 ji = 0; ji < InDNAReader->GetJointCount(); ++ji)
91   Объявляет — Eigen::Vector3f joint = Geometry.GetBindMatrices()[ji].translation();
93   Записывает в JointTranslations[ji] значение {static_cast<float>(joint.x()), static_cast<float>(joint.z()), static_cast<float>(joint.y())}
95 Возвращает JointTranslations
```

<a id="sym-496051"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::FMetaHumanEvaluateRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 18 · function

```
UE::Wrappers::FMetaHumanEvaluateRig::FMetaHumanEvaluateRig()
```

AST · строки 18–21

```
20 Записывает в Impl значение MakePimpl<Private>()
```

<a id="sym-496052"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 23 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA(UDNA * InDNA)
```

AST · строки 23–27

```
26 Возвращает Impl->API.LoadDNA(InDNA->GetDNAReader()->Unwrap())
```

<a id="sym-496053"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 29 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA(UDNAAsset * InDNAAsset)
```

AST · строки 29–34

```
32 Объявляет — dna::FReader Reader(InDNAAsset);
33 Возвращает Impl->API.LoadDNA(&Reader)
```

<a id="sym-496054"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::IsRigDNASet

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 36 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::IsRigDNASet() const
```

Возвращает результат Impl->API.IsRigDNASet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Impl->API.IsRigDNASet()
```

<a id="sym-496055"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 41 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::EvaluateRawControls(const TMap<FString,float> & InControls,const TArray<int> & InMeshIndices,int32 InLod,TArray<TArray<FVector>> & OutMeshVertices) const
```

AST · строки 41–84

```
43 Объявляет — std::map<std::string, float> Controls;
44 Перебор — for (const TPair<FString, float>& Pair : InControls)
47   Объявляет — FString RenamedControlName = Pair.Key.Replace(TEXT("CTRL_expressions_"), TEXT("CTRL_expressions."));
48   Вызывает Controls.emplace( std::string(TCHAR_TO_UTF8(*RenamedControlName)), Pair.Value )
54 Объявляет — std::vector<int> MeshIndices;
55 Вызывает MeshIndices.reserve(InMeshIndices.Num())
57 Перебор — for (int32 Index : InMeshIndices)
59   Вызывает MeshIndices.push_back(static_cast<int>(Index))
62 Объявляет — std::vector<Eigen::Matrix<float, 3, -1>> MeshVertices;
63 Объявляет — bool bSuccess = Impl->API.EvaluateRawControls(Controls, MeshIndices, static_cast<int>(InLod), MeshVertices);
65 Если (bSuccess)
67   Вызывает OutMeshVertices.SetNum(MeshVertices.size())
69   Цикл — for (int32 I = 0; I < MeshVertices.size(); ++I)
71     Объявляет — const Eigen::Matrix<float, 3, -1>& CurMeshVertices = MeshVertices[static_cast<unsigned>(I)];
72     Объявляет — int32 NumCols = CurMeshVertices.cols();
73     Объявляет — TArray<FVector>& CurMeshVerticesUE = OutMeshVertices[I];
74     Вызывает CurMeshVerticesUE.SetNumUninitialized(NumCols)
76     Цикл — for (int32 Col = 0; Col < NumCols; ++Col)
78       Записывает в CurMeshVerticesUE[Col] значение FVector{ CurMeshVertices(2, Col), CurMeshVertices(0, Col), -CurMeshVertices (1, Col)}
83 Возвращает bSuccess
```

<a id="sym-496056"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetNumMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 87 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::GetNumMeshes(int32 & OutNumMeshes) const
```

AST · строки 87–97

```
89 Объявляет — int NumMeshes;
90 Объявляет — bool bSuccess = Impl->API.GetNumMeshes(NumMeshes);
91 Если (bSuccess)
93   Записывает в OutNumMeshes значение static_cast<int32>(NumMeshes)
96 Возвращает bSuccess
```

<a id="sym-496057"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 100 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::GetMeshIndex(const FString & InMeshName,int32 & OutMeshIndex) const
```

AST · строки 100–111

```
102 Объявляет — int MeshIndex;
103 Объявляет — std::string MeshName(TCHAR_TO_UTF8(*InMeshName));
104 Объявляет — bool bSuccess = Impl->API.GetMeshIndex(MeshName, MeshIndex);
105 Если (bSuccess)
107   Записывает в OutMeshIndex значение static_cast<int32>(MeshIndex)
110 Возвращает bSuccess
```

<a id="sym-496058"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetNumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 113 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::GetNumLODs(int32 & OutNumLods) const
```

AST · строки 113–123

```
115 Объявляет — int NumLods;
116 Объявляет — bool bSuccess = Impl->API.GetNumLODs(NumLods);
117 Если (bSuccess)
119   Записывает в OutNumLods значение static_cast<int32>(NumLods)
122 Возвращает bSuccess
```

<a id="sym-496059"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 126 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::GetRawControlNames(TArray<FString> & OutRawControlNames) const
```

AST · строки 126–141

```
128 Объявляет — std::vector<std::string> RawControlNames;
129 Объявляет — bool bSuccess = Impl->API.GetRawControlNames(RawControlNames);
130 Если (bSuccess)
132   Вызывает OutRawControlNames.SetNum(RawControlNames.size())
134   Цикл — for (int32 I = 0; I < OutRawControlNames.Num(); ++I)
136     Записывает в OutRawControlNames[I] значение FString(UTF8_TO_TCHAR(RawControlNames[static_cast<unsigned>(I)].c_str()))
140 Возвращает bSuccess
```

<a id="sym-496060"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanEvaluateRig.cpp, строка 144 · function

```
bool UE::Wrappers::FMetaHumanEvaluateRig::GetMeshNames(TArray<FString> & OutMeshNames) const
```

AST · строки 144–160

```
146 Объявляет — std::vector<std::string> MeshNames;
147 Объявляет — bool bSuccess = Impl->API.GetMeshNames(MeshNames);
149 Если (bSuccess)
151   Вызывает OutMeshNames.SetNum(MeshNames.size())
153   Цикл — for (int32 I = 0; I < OutMeshNames.Num(); ++I)
155     Записывает в OutMeshNames[I] значение FString(UTF8_TO_TCHAR(MeshNames[static_cast<unsigned>(I)].c_str()))
159 Возвращает bSuccess
```

<a id="sym-496061"></a>

## FTextureSynthesisModelDataProvider::~FTextureSynthesisModelDataProvider

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 22 · function

```
FTextureSynthesisModelDataProvider::~FTextureSynthesisModelDataProvider()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-496062"></a>

## FTextureSynthesisModelDataProvider::GetParamsFilename

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 26 · function

```
FString FTextureSynthesisModelDataProvider::GetParamsFilename()
```

AST · строки 26–29

```
28 Возвращает FString(TEXT("ts_params.json"))
```

<a id="sym-496063"></a>

## FTextureSynthesisModelDataProvider::IsFolderValidForLoading

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 31 · function

```
bool FTextureSynthesisModelDataProvider::IsFolderValidForLoading(const FString & InTextureSynthesisFolderPath)
```

AST · строки 31–36

```
34 Возвращает FPaths::DirectoryExists(InTextureSynthesisFolderPath) && FPaths::FileExists(InTextureSynthesisFolderPath / GetParamsFilename())
```

<a id="sym-496064"></a>

## FTextureSynthesisModelDataProvider::ToTitanModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 38 · function

```
TITAN_NAMESPACE::ts::Model_Data FTextureSynthesisModelDataProvider::ToTitanModelData(FMetaHumanTextureSynthesizerModelData::FModelDataContainer & InModelDataMap)
```

AST · строки 38–46

```
40 Возвращает TITAN_NAMESPACE::ts::Model_Data( InModelDataMap.NumRows, InModelDataMap.NumColumns, 1, InModelDataMap.WordSize, InModelDataMap.DataBuffer.GetData())
```

<a id="sym-496065"></a>

## FTextureSynthesisModelDataProvider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 48 · function

```
TITAN_NAMESPACE::ts::Model_Data FTextureSynthesisModelDataProvider::load(TITAN_NAMESPACE::ts::TextureType type,TITAN_NAMESPACE::ts::Frequency frequency,int map_id,int HF_id)
```

AST · строки 48–77

```
50 Выбор ветви — switch (type)
51   Ветка TITAN_NAMESPACE::ts::TextureType::ALBEDO
53     Если (frequency == TITAN_NAMESPACE::ts::Frequency::HF)
55       Вызывает check(!ModelData.AlbedoHFMaps[map_id].DataBuffer.IsEmpty())
56       Возвращает ToTitanModelData(ModelData.AlbedoHFMaps[map_id]).row_view_as_image(HF_id, ModelData.HFResolution)
58     Иначе
60       Вызывает check(!ModelData.AlbedoLFMaps[map_id].DataBuffer.IsEmpty())
61       Возвращает ToTitanModelData(ModelData.AlbedoLFMaps[map_id]).row_view_as_image(HF_id, ModelData.LFResolution)
64   Ветка TITAN_NAMESPACE::ts::TextureType::NORMAL
65     Вызывает check(!ModelData.NormalHFMaps[map_id].DataBuffer.IsEmpty())
66     Вызывает check(frequency == TITAN_NAMESPACE::ts::Frequency::HF)
67     Возвращает ToTitanModelData(ModelData.NormalHFMaps[map_id]).row_view_as_image(HF_id, ModelData.HFResolution)
68   Ветка TITAN_NAMESPACE::ts::TextureType::CAVITY
69     Вызывает check(frequency == TITAN_NAMESPACE::ts::Frequency::HF)
70     Возвращает ToTitanModelData(ModelData.CavityHFMap).row_view_as_image(HF_id, ModelData.HFResolution)
71   Ветка default
72     Выходит из ближайшего цикла или switch — break;
76 Возвращает TITAN_NAMESPACE::ts::Model_Data{}
```

<a id="sym-496066"></a>

## FTextureSynthesisModelDataProvider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 79 · function

```
TITAN_NAMESPACE::ts::Model_Data FTextureSynthesisModelDataProvider::load(TITAN_NAMESPACE::ts::TextureType texture_type)
```

Возвращает результат ToTitanModelData с аргументами ModelData.SynthesisModelData[TITAN_NAMESPACE::ts::Data_Type::LF_model]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает ToTitanModelData(ModelData.SynthesisModelData[TITAN_NAMESPACE::ts::Data_Type::LF_model])
```

<a id="sym-496067"></a>

## FTextureSynthesisModelDataProvider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 84 · function

```
TITAN_NAMESPACE::ts::Model_Data FTextureSynthesisModelDataProvider::load(TITAN_NAMESPACE::ts::Data_Type type)
```

Возвращает результат ToTitanModelData с аргументами ModelData.SynthesisModelData[type]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает ToTitanModelData(ModelData.SynthesisModelData[type])
```

<a id="sym-496068"></a>

## FMetaHumanFaceTextureSynthesizer::FMetaHumanFaceTextureSynthesizer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 101 · function

```
FMetaHumanFaceTextureSynthesizer::FMetaHumanFaceTextureSynthesizer()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-496069"></a>

## FMetaHumanFaceTextureSynthesizer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 105 · function

```
bool FMetaHumanFaceTextureSynthesizer::Init(const FString & InTextureSynthesisFolderPath,int32 InNumThreads)
```

AST · строки 105–146

```
107 Если (IsValid())
109   Вызывает Clear()
111 Записывает в Impl значение MakePimpl<FImpl>()
114 Если (!FTextureSynthesisModelDataProvider::IsFolderValidForLoading(InTextureSynthesisFolderPath))
116   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Warning, "Texture synthesis data directory {TextureSynthesisFolderPath} does not contain valid data", InTextureSynthesisFolderPath)
117   Возвращает false
121 Вызывает Impl->ModelDataProvider.ModelData.Load(InTextureSynthesisFolderPath)
124 Записывает в Impl->TextureModel значение MakeShared<TITAN_NAMESPACE::ts::TextureModel>()
125 Если (!Impl->TextureModel->Load(TCHAR_TO_UTF8(*(InTextureSynthesisFolderPath / FTextureSynthesisModelDataProvider::GetParamsFilename())), Impl->ModelDataProvider))
127   Возвращает false
131 Вызывает Impl->ModelDataProvider.ModelData.SynthesisModelData.Reset()
134 Объявляет — TITAN_NAMESPACE::ts::TextureModelParams TSModelParams = Impl->TextureModel->Parameters();
135 Записывает в Impl->MaxHighFrequencyIndex значение TSModelParams.n_HF_index
138 Если (InNumThreads > 0)
140   Записывает в Impl->TextureSynthesisThreadPool значение MakeShared<TITAN_NAMESPACE::TaskThreadPool>(InNumThreads)
143 Вызывает Impl->FaceTextureAttributeMap.Init(InTextureSynthesisFolderPath, Impl->MaxHighFrequencyIndex)
145 Возвращает true
```

<a id="sym-496070"></a>

## FMetaHumanFaceTextureSynthesizer::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 148 · function

```
bool FMetaHumanFaceTextureSynthesizer::IsValid() const
```

AST · строки 148–151

```
150 Возвращает Impl.IsValid() && Impl->TextureModel && Impl->TextureModel->IsValid()
```

<a id="sym-496071"></a>

## FMetaHumanFaceTextureSynthesizer::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 153 · function

```
void FMetaHumanFaceTextureSynthesizer::Clear()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–157

```
156 Вызывает Impl.Reset()
```

<a id="sym-496072"></a>

## FMetaHumanFaceTextureSynthesizer::GetMaxHighFrequencyIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 159 · function

```
int32 FMetaHumanFaceTextureSynthesizer::GetMaxHighFrequencyIndex() const
```

AST · строки 159–168

```
161 Если (!IsValid())
163   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
164   Возвращает 0
167 Возвращает Impl->MaxHighFrequencyIndex
```

<a id="sym-496073"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureSizeX

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 170 · function

```
int32 FMetaHumanFaceTextureSynthesizer::GetTextureSizeX() const
```

AST · строки 170–179

```
172 Если (!IsValid())
174   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
175   Возвращает 0
178 Возвращает Impl->ModelDataProvider.ModelData.HFResolution
```

<a id="sym-496074"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureSizeY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 181 · function

```
int32 FMetaHumanFaceTextureSynthesizer::GetTextureSizeY() const
```

AST · строки 181–190

```
183 Если (!IsValid())
185   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
186   Возвращает 0
189 Возвращает Impl->ModelDataProvider.ModelData.HFResolution
```

<a id="sym-496075"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 192 · function

```
ERawImageFormat::Type FMetaHumanFaceTextureSynthesizer::GetTextureFormat() const
```

AST · строки 192–197

```
196 Возвращает ERawImageFormat::BGRA8
```

<a id="sym-496076"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureColorSpace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 199 · function

```
EGammaSpace FMetaHumanFaceTextureSynthesizer::GetTextureColorSpace() const
```

AST · строки 199–204

```
203 Возвращает EGammaSpace::sRGB
```

<a id="sym-496077"></a>

## FMetaHumanFaceTextureSynthesizer::GetSupportedAlbedoMapTypes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 206 · function

```
TArray<FMetaHumanFaceTextureSynthesizer::EMapType> FMetaHumanFaceTextureSynthesizer::GetSupportedAlbedoMapTypes() const
```

AST · строки 206–225

```
208 Если (!IsValid())
210   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
211   Возвращает {}
214 Объявляет — TArray<FMetaHumanFaceTextureSynthesizer::EMapType> OutMapTypes;
215 Цикл — for (int32 i = 0; i < 4; ++i)
217   Если (!Impl->ModelDataProvider.ModelData.AlbedoHFMaps[i].DataBuffer.IsEmpty())
219     Вызывает OutMapTypes.Add(static_cast<FMetaHumanFaceTextureSynthesizer::EMapType>(i))
224 Возвращает OutMapTypes
```

<a id="sym-496078"></a>

## FMetaHumanFaceTextureSynthesizer::GetSupportedNormalMapTypes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 227 · function

```
TArray<FMetaHumanFaceTextureSynthesizer::EMapType> FMetaHumanFaceTextureSynthesizer::GetSupportedNormalMapTypes() const
```

AST · строки 227–246

```
229 Если (!IsValid())
231   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
232   Возвращает {}
235 Объявляет — TArray<FMetaHumanFaceTextureSynthesizer::EMapType> OutMapTypes;
236 Цикл — for (int32 i = 0; i < 4; ++i)
238   Если (!Impl->ModelDataProvider.ModelData.NormalHFMaps[i].DataBuffer.IsEmpty())
240     Вызывает OutMapTypes.Add(static_cast<FMetaHumanFaceTextureSynthesizer::EMapType>(i))
245 Возвращает OutMapTypes
```

<a id="sym-496079"></a>

## FMetaHumanFaceTextureSynthesizer::GetSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 248 · function

```
FLinearColor FMetaHumanFaceTextureSynthesizer::GetSkinTone(const FVector2f & InUV) const
```

AST · строки 248–260

```
250 Если (!IsValid())
252   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
253   Возвращает {}
256 Объявляет — using namespace TITAN_NAMESPACE::ts;
257 Объявляет — const TextureModel::Vector2 V = Impl->TextureModel->VuiToV(TextureModel::Vector2(InUV.X, InUV.Y));
258 Объявляет — const TextureModel::Vector3 SkinTone = Impl->TextureModel->SkinTone(V);
259 Возвращает FLinearColor(SkinTone[0], SkinTone[1], SkinTone[2])
```

<a id="sym-496080"></a>

## FMetaHumanFaceTextureSynthesizer::ProjectSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 262 · function

```
FVector2f FMetaHumanFaceTextureSynthesizer::ProjectSkinTone(const FLinearColor & InSkinTone,const int HFIndex) const
```

AST · строки 262–273

```
264 Если (!IsValid())
266   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
267   Возвращает {}
270 Объявляет — using namespace TITAN_NAMESPACE::ts;
271 Объявляет — const TextureModel::Vector2 VuiProj = Impl->TextureModel->ProjectMigrationSkinTone(TextureModel::Vector3{ InSkinTone.R, InSkinTone.G, InSkinTone.B }, HFIndex, Impl->ModelDataProvider);
272 Возвращает FVector2f{ VuiProj(0), VuiProj(1) }
```

<a id="sym-496081"></a>

## FMetaHumanFaceTextureSynthesizer::GetBodyAlbedoGain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 275 · function

```
FVector3f FMetaHumanFaceTextureSynthesizer::GetBodyAlbedoGain(const FVector2f & InUV) const
```

AST · строки 275–286

```
277 Если (!IsValid())
279   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
280   Возвращает {}
283 Объявляет — using namespace TITAN_NAMESPACE::ts;
284 Объявляет — const TextureModel::Vector3 Gain = Impl->TextureModel->BodyAlbedoGain(TextureModel::Vector2(InUV.X, InUV.Y));
285 Возвращает FVector3f(Gain[0], Gain[1], Gain[2])
```

<a id="sym-496082"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 288 · function

```
bool FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedo(const FTextureSynthesisParams & InTextureSynthesisParams,FImageView OutAlbedoImage) const
```

AST · строки 288–320

```
290 Если (!IsValid())
292   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
293   Возвращает false
297 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::Vector2 vui(InTextureSynthesisParams.SkinUVFromUI.X, InTextureSynthesisParams.SkinUVFromUI.Y);
298 Объявляет — const int HF_chr_index = InTextureSynthesisParams.HighFrequencyIndex;
299 Объявляет — const int map_id = static_cast<int>(InTextureSynthesisParams.MapType);
300 Вызывает check(HF_chr_index < Impl->MaxHighFrequencyIndex)
301 Вызывает check(map_id < 4)
304 Вызывает check(OutAlbedoImage.GetImageSizeBytes() == 4 * GetTextureSizeX() * GetTextureSizeY())
305 Объявляет — Eigen::Vector4<uint8_t>* ImageRawData = reinterpret_cast<Eigen::Vector4<uint8_t>*>(OutAlbedoImage.RawData);
307 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::SynthesizeParams SynthesizeParams{ .texture_type = TITAN_NAMESPACE::ts::TextureType::ALBEDO, .v_ui = vui, .HF_index = HF_chr_index, .map_id = map_id, .resolution = GetTextureSizeX() };
314 Если (!Impl->TextureModel->SynthesizeAlbedo(ImageRawData, SynthesizeParams, Impl->ModelDataProvider, Impl->TextureSynthesisThreadPool.IsValid() ? Impl->TextureSynthesisThreadPool.Get() : nullptr))
316   Возвращает false
319 Возвращает true
```

<a id="sym-496083"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 322 · function

```
bool FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF(const FTextureSynthesisParams & InTextureSynthesisParams,const TStaticArray<TArray<uint8>,4> & InHFMaps,FImageView OutAlbedoImage) const
```

AST · строки 322–403

```
324 Если (!IsValid())
326   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
327   Возвращает false
330 Если (InHFMaps[0].IsEmpty())
332   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Cannot synthesize textures without neutral HF Map")
333   Возвращает false
338 Операция — struct FOverrideHFDataProvider : public TITAN_NAMESPACE::ts::IModel_Data_Provider { FOverrideHFDataProvider(int32 InHFOverrideIndex, int32 InHFMapId, const TStaticArray<TArray<uint8>, 4>& InHFMaps, TITAN_NAMESPACE::ts::IModel_Data_Provider& InRefDataProvider) : HFResolution(static_cast<int32>(FMath::Sqrt(InHFMaps[0].Num() / 3.0f))), HFOverrideIndex(InHFOverrideIndex), HFMapId(InHFMapId), HFMaps(InHFMaps), RefDataProvider(InRefDataProvider) { } const int32 HFResolution; const int32 HFOverrideIndex; const int32 HFMapId; const TStaticArray<TArray<uint8>, 4>& HFMaps; TITAN_NAMESPACE::ts::IModel_Data_Provider& RefDataProvider; virtual TITAN_NAMESPACE::ts::Model_Data load(TITAN_NAMESPACE::ts::TextureType type, TITAN_NAMESPACE::ts::Frequency frequency, int map_id, int HF_id) override { if (frequency == TITAN_NAMESPACE::ts::Frequency::HF && HF_id == HFOverrideIndex /*&& map_id == HFMapId*/) { return TITAN_NAMESPACE::ts::Model_Data(HFResolution, HFResolution, 3, 1, const_cast<uint8*>(HFMaps[map_id].GetData())); } return RefDataProvider.load(type, frequency, map_id, HF_id); } virtual TITAN_NAMESPACE::ts::Model_Data load(TITAN_NAMESPACE::ts::TextureType texture_type) override { return RefDataProvider.load(texture_type); } virtual TITAN_NAMESPACE::ts::Model_Data load(TITAN_NAMESPACE::ts::Data_Type type) override { return RefDataProvider.load(type); } }
377 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::Vector2 vui(InTextureSynthesisParams.SkinUVFromUI.X, InTextureSynthesisParams.SkinUVFromUI.Y);
378 Объявляет — const int HF_chr_index = InTextureSynthesisParams.HighFrequencyIndex;
379 Объявляет — const int map_id = static_cast<int>(InTextureSynthesisParams.MapType);
380 Вызывает check(HF_chr_index < Impl->MaxHighFrequencyIndex)
381 Вызывает check(map_id < 4)
383 Объявляет — FOverrideHFDataProvider OverrideModelData(InTextureSynthesisParams.HighFrequencyIndex, map_id, InHFMaps, Impl->ModelDataProvider);
386 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::SynthesizeParams SynthesizeParams{ .texture_type = TITAN_NAMESPACE::ts::TextureType::ALBEDO, .v_ui = vui, .HF_index = HF_chr_index, .map_id = map_id, .animated_delta = map_id > 0, // Treat animated maps as delta, TODO: make this a setting in the MetaHumanFaceTextureSynthesizer .resolution = OverrideModelData.HFResolution };
395 Вызывает check(OutAlbedoImage.GetImageSizeBytes() == 4 * SynthesizeParams.resolution * SynthesizeParams.resolution)
396 Объявляет — Eigen::Vector4<uint8_t>* ImageRawData = reinterpret_cast<Eigen::Vector4<uint8_t>*>(OutAlbedoImage.RawData);
397 Если (!Impl->TextureModel->GetTexture(ImageRawData, SynthesizeParams, OverrideModelData, Impl->TextureSynthesisThreadPool.IsValid() ? Impl->TextureSynthesisThreadPool.Get() : nullptr))
399   Возвращает false
402 Возвращает true
```

<a id="sym-496084"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::FOverrideHFDataProvider

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 340 · function

```
FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::FOverrideHFDataProvider(int32 InHFOverrideIndex,int32 InHFMapId,const TStaticArray<TArray<uint8>,4> & InHFMaps,TITAN_NAMESPACE::ts::IModel_Data_Provider & InRefDataProvider)
```

AST · строки 340–347

```
340 Инициализирует — : HFResolution(static_cast<int32>(FMath::Sqrt(InHFMaps[0].Num() / 3.0f))), HFOverrideIndex(InHFOverrideIndex), HFMapId(InHFMapId), HFMaps(InHFMaps), RefDataProvider(InRefDataProvider)
346 Пустое тело функции.
```

<a id="sym-496085"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 355 · function

```
TITAN_NAMESPACE::ts::Model_Data FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::load(TITAN_NAMESPACE::ts::TextureType type,TITAN_NAMESPACE::ts::Frequency frequency,int map_id,int HF_id)
```

AST · строки 355–363

```
357 Если (frequency == TITAN_NAMESPACE::ts::Frequency::HF && HF_id == HFOverrideIndex /*&& map_id == HFMapId*/)
359   Возвращает TITAN_NAMESPACE::ts::Model_Data(HFResolution, HFResolution, 3, 1, const_cast<uint8*>(HFMaps[map_id].GetData()))
362 Возвращает RefDataProvider.load(type, frequency, map_id, HF_id)
```

<a id="sym-496086"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 365 · function

```
TITAN_NAMESPACE::ts::Model_Data FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::load(TITAN_NAMESPACE::ts::TextureType texture_type)
```

Возвращает результат RefDataProvider.load с аргументами texture_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает RefDataProvider.load(texture_type)
```

<a id="sym-496087"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 370 · function

```
TITAN_NAMESPACE::ts::Model_Data FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF::FOverrideHFDataProvider::load(TITAN_NAMESPACE::ts::Data_Type type)
```

Возвращает результат RefDataProvider.load с аргументами type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает RefDataProvider.load(type)
```

<a id="sym-496088"></a>

## FMetaHumanFaceTextureSynthesizer::SelectNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 405 · function

```
bool FMetaHumanFaceTextureSynthesizer::SelectNormal(const FTextureSynthesisParams & InTextureSynthesisParams,FImageView OutNormalImage) const
```

AST · строки 405–436

```
407 Если (!IsValid())
409   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
410   Возвращает false
414 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::Vector2 vui(InTextureSynthesisParams.SkinUVFromUI.X, InTextureSynthesisParams.SkinUVFromUI.Y);
415 Объявляет — const int HF_chr_index = InTextureSynthesisParams.HighFrequencyIndex;
416 Объявляет — const int map_id = static_cast<int>(InTextureSynthesisParams.MapType);
417 Вызывает check(HF_chr_index < Impl->MaxHighFrequencyIndex)
418 Вызывает check(map_id < 4)
420 Вызывает check(OutNormalImage.GetImageSizeBytes() == 4 * GetTextureSizeX() * GetTextureSizeY())
421 Объявляет — Eigen::Vector4<uint8_t>* ImageRawData = reinterpret_cast<Eigen::Vector4<uint8_t>*>(OutNormalImage.RawData);
423 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::SynthesizeParams SynthesizeParams{ .texture_type = TITAN_NAMESPACE::ts::TextureType::NORMAL, //.v_ui = vui, // skin tone is not used for selecting the normal .HF_index = HF_chr_index, .map_id = map_id, .resolution = GetTextureSizeX() };
430 Если (!Impl->TextureModel->DirectSelection(ImageRawData, SynthesizeParams, Impl->ModelDataProvider, Impl->TextureSynthesisThreadPool.IsValid() ? Impl->TextureSynthesisThreadPool.Get() : nullptr))
432   Возвращает false
435 Возвращает true
```

<a id="sym-496089"></a>

## FMetaHumanFaceTextureSynthesizer::SelectCavity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 438 · function

```
bool FMetaHumanFaceTextureSynthesizer::SelectCavity(int32 HighFrequencyIndex,FImageView OutCavityImage) const
```

AST · строки 438–461

```
440 Если (!IsValid())
442   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Texture Synthesis has not been initialized")
443   Возвращает false
446 Вызывает check(OutCavityImage.GetImageSizeBytes() == 4 * GetTextureSizeX() * GetTextureSizeY())
447 Объявляет — Eigen::Vector4<uint8_t>* ImageRawData = reinterpret_cast<Eigen::Vector4<uint8_t>*>(OutCavityImage.RawData);
449 Объявляет — const TITAN_NAMESPACE::ts::TextureModel::SynthesizeParams SynthesizeParams{ .texture_type = TITAN_NAMESPACE::ts::TextureType::CAVITY, .HF_index = HighFrequencyIndex, .map_id = 0, .resolution = GetTextureSizeX() };
455 Если (!Impl->TextureModel->DirectSelection(ImageRawData, SynthesizeParams, Impl->ModelDataProvider, Impl->TextureSynthesisThreadPool.IsValid() ? Impl->TextureSynthesisThreadPool.Get() : nullptr))
457   Возвращает false
460 Возвращает true
```

<a id="sym-496090"></a>

## FMetaHumanFaceTextureAttributeMap::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 463 · function

```
bool FMetaHumanFaceTextureAttributeMap::Init(const FString & InTextureSynthesisFolderPath,int32 NumTextures)
```

AST · строки 463–563

```
465 Вызывает AttributeNames.Reset()
466 Вызывает AttributeValueNames.Reset()
467 Вызывает AttributeValues.Reset()
468 Вызывает AllIndices.Reset()
469 Цикл — for (int32 Idx = 0; Idx < NumTextures; ++Idx)
471   Вызывает AllIndices.Push(Idx)
474 Объявляет — FString JsonString;
475 Объявляет — FString JsonFilePath = InTextureSynthesisFolderPath / FString("texture_attributes.json");
476 Если (FFileHelper::LoadFileToString(JsonString, *JsonFilePath))
478   Объявляет — TSharedPtr<FJsonObject> JsonObject;
479   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
480   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
482     Объявляет — const TArray<TSharedPtr<FJsonValue>>* AttributeOrderJsonArray;
483     Если (!JsonObject->TryGetArrayField(TEXT("order"), AttributeOrderJsonArray))
485       Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Attribute order is missing.")
486       Возвращает false
488     Объявляет — const TSharedPtr<FJsonObject>* AttributesJson;
489     Если (!JsonObject->TryGetObjectField(TEXT("attributes"), AttributesJson))
491       Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Attributes are missing from json file.")
492       Возвращает false
494     Цикл — for (int32 Idx = 0; Idx < AttributeOrderJsonArray->Num(); ++Idx)
496       Объявляет — FString AttributeName;
497       Если (!(*AttributeOrderJsonArray)[Idx]->TryGetString(AttributeName))
499         Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Expected attribute names.")
500         Возвращает false
502       Вызывает AttributeNames.Push(AttributeName)
503       Вызывает AttributeValueNames.Push(TArray<FString>())
504       Вызывает AttributeValues.Push(TArray<int32>())
506       Объявляет — const TSharedPtr<FJsonObject>* AttributeJson;
507       Если (!(*AttributesJson)->TryGetObjectField(AttributeName, AttributeJson))
509         Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Attribute order is missing.")
510         Возвращает false
512       Объявляет — const TArray<TSharedPtr<FJsonValue>>* AttributeValueNamesJsonArray;
513       Если (!(*AttributeJson)->TryGetArrayField(TEXT("names"), AttributeValueNamesJsonArray))
515         Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Expected attribute value names.")
516         Возвращает false
518       Цикл — for (int32 NameIdx = 0; NameIdx < AttributeValueNamesJsonArray->Num(); ++NameIdx)
520         Объявляет — FString AttributeValueName;
521         Если (!(*AttributeValueNamesJsonArray)[NameIdx]->TryGetString(AttributeValueName))
523           Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Expected attribute value name.")
524           Возвращает false
526         Вызывает AttributeValueNames.Last().Push(AttributeValueName)
528       Объявляет — const TArray<TSharedPtr<FJsonValue>>* AttributeValuesJsonArray;
529       Если (!(*AttributeJson)->TryGetArrayField(TEXT("values"), AttributeValuesJsonArray))
531         Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Expected attribute values.")
532         Возвращает false
534       Если (AttributeValuesJsonArray->Num() != NumTextures)
536         Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Invalid number of attribute values: %d, expected %d.", AttributeValuesJsonArray->Num(), NumTextures)
537         Возвращает false
539       Цикл — for (int32 ValueIdx = 0; ValueIdx < AttributeValuesJsonArray->Num(); ++ValueIdx)
541         Объявляет — int32 Value;
542         Если (!(*AttributeValuesJsonArray)[ValueIdx]->TryGetNumber(Value))
544           Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Expected attribute value.")
545           Возвращает false
547         Если (Value < 0 || Value >= AttributeValueNames.Last().Num())
549           Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Invalid attribute value: %d not in range [0, %d) for %ls", Value, AttributeValueNames.Last().Num(), *AttributeNames.Last())
550           Возвращает false
552         Вызывает AttributeValues.Last().Push(Value)
556   Иначе
558     Вызывает UE_LOGF(LogMetaHumanCoreTechLib, Error, "Cannot parse json file %ls", *JsonFilePath)
559     Возвращает false
562 Возвращает true
```

<a id="sym-496091"></a>

## FMetaHumanFaceTextureAttributeMap::GetAttributeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 565 · function

```
const FString & FMetaHumanFaceTextureAttributeMap::GetAttributeName(int32 Idx) const
```

Границы Ctags · строки 565–569

```
567 Вызывает check(Idx >= 0 && Idx < AttributeValues.Num())
568 Возвращает AttributeNames[Idx]
```

<a id="sym-496092"></a>

## FMetaHumanFaceTextureAttributeMap::GetAttributeValueNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 571 · function

```
const TArray<FString> & FMetaHumanFaceTextureAttributeMap::GetAttributeValueNames(int32 Idx) const
```

Границы Ctags · строки 571–575

```
573 Вызывает check(Idx >= 0 && Idx < AttributeValues.Num())
574 Возвращает AttributeValueNames[Idx]
```

<a id="sym-496093"></a>

## FMetaHumanFaceTextureAttributeMap::GetAttributeValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 577 · function

```
const TArray<int32> & FMetaHumanFaceTextureAttributeMap::GetAttributeValues(int32 Idx) const
```

Границы Ctags · строки 577–581

```
579 Вызывает check(Idx >= 0 && Idx < AttributeValues.Num())
580 Возвращает AttributeValues[Idx]
```

<a id="sym-496094"></a>

## FMetaHumanFaceTextureAttributeMap::Filter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 583 · function

```
TArray<int32> FMetaHumanFaceTextureAttributeMap::Filter(int32 AttributeIndex,int32 AttributeValue,const TArray<int32> & InIndices) const
```

AST · строки 583–596

```
585 Вызывает check(AttributeIndex >= 0 && AttributeIndex < AttributeNames.Num())
586 Вызывает check(AttributeValue >= 0 && AttributeValue < AttributeValueNames[AttributeIndex].Num())
587 Объявляет — TArray<int32> Indices;
588 Цикл — for (int32 Idx = 0; Idx < InIndices.Num(); ++Idx)
590   Если (AttributeValues[AttributeIndex][InIndices[Idx]] == AttributeValue)
592     Вызывает Indices.Push(InIndices[Idx])
595 Возвращает Indices
```

<a id="sym-496095"></a>

## FMetaHumanFaceTextureSynthesizer::GetFaceTextureAttributeMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 598 · function

```
const FMetaHumanFaceTextureAttributeMap & FMetaHumanFaceTextureSynthesizer::GetFaceTextureAttributeMap() const
```

Границы Ctags · строки 598–601

```
600 Возвращает Impl->FaceTextureAttributeMap
```

<a id="sym-496096"></a>

## FMetaHumanFilteredFaceTextureIndices::FMetaHumanFilteredFaceTextureIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 603 · function

```
FMetaHumanFilteredFaceTextureIndices::FMetaHumanFilteredFaceTextureIndices(const FMetaHumanFaceTextureAttributeMap & FaceTextureAttributeMap,const TArray<int32> & AttributeValues)
```

AST · строки 603–616

```
605 Вызывает check(AttributeValues.Num() == FaceTextureAttributeMap.NumAttributes())
607 Записывает в Indices значение FaceTextureAttributeMap.GetAllIndices()
608 Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeValues.Num(); ++AttributeIdx)
610   Объявляет — int32 AttributeValue = AttributeValues[AttributeIdx];
611   Если (AttributeValue >= 0)
613     Записывает в Indices значение FaceTextureAttributeMap.Filter(AttributeIdx, AttributeValue, Indices)
```

<a id="sym-496097"></a>

## FMetaHumanFilteredFaceTextureIndices::ConvertTextureIndexToFilterIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 618 · function

```
int32 FMetaHumanFilteredFaceTextureIndices::ConvertTextureIndexToFilterIndex(int32 TextureIndex) const
```

AST · строки 618–628

```
620 Цикл — for (int32 FilterIndex = 0; FilterIndex < Num(); ++FilterIndex)
622   Если (Indices[FilterIndex] == TextureIndex)
624     Возвращает FilterIndex
627 Возвращает -1
```

<a id="sym-496098"></a>

## FMetaHumanFilteredFaceTextureIndices::ConvertFilterIndexToTextureIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanFaceTextureSynthesizer.cpp, строка 630 · function

```
int32 FMetaHumanFilteredFaceTextureIndices::ConvertFilterIndexToTextureIndex(int32 FilterIndex) const
```

AST · строки 630–637

```
632 Если (FilterIndex >= 0 && FilterIndex < Num())
634   Возвращает Indices[FilterIndex]
636 Возвращает -1
```

<a id="sym-496099"></a>

## FMetaHumanPluginResourceLoader::Exists

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.cpp, строка 13 · function

```
bool FMetaHumanPluginResourceLoader::Exists(const char * InPathUtf8) const
```

AST · строки 13–17

```
15 Объявляет — const FString Path = StringCast<TCHAR>(InPathUtf8).Get();
16 Возвращает IFileManager::Get().FileExists(*Path)
```

<a id="sym-496100"></a>

## FMetaHumanPluginResourceLoader::ReadAllText

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.cpp, строка 19 · function

```
bool FMetaHumanPluginResourceLoader::ReadAllText(const char * InPathUtf8,char * & OutData,std::size_t & OutSize) const
```

AST · строки 19–42

```
21 Записывает в OutData значение nullptr
22 Записывает в OutSize значение 0
23 Объявляет — FString Text;
24 Если (!FFileHelper::LoadFileToString(Text, *FString(StringCast<TCHAR>(InPathUtf8))))
26   Возвращает false
29 Объявляет — const auto Conv = StringCast<UTF8CHAR>(*Text);
30 Объявляет — const int32 Num = Conv.Length();
32 Объявляет — char* Buf = static_cast<char*>(FMemory::Malloc(static_cast<SIZE_T>(Num)));
33 Если (!Buf)
35   Возвращает false
38 Вызывает FMemory::Memcpy(Buf, Conv.Get(), Num)
39 Записывает в OutData значение Buf
40 Записывает в OutSize значение static_cast<std::size_t>(Num)
41 Возвращает true
```

<a id="sym-496101"></a>

## FMetaHumanPluginResourceLoader::ReadAllBytes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.cpp, строка 44 · function

```
bool FMetaHumanPluginResourceLoader::ReadAllBytes(const char * InPathUtf8,void * & OutData,std::size_t & OutSize) const
```

AST · строки 44–64

```
46 Записывает в OutData значение nullptr
47 Записывает в OutSize значение 0
48 Объявляет — TArray<uint8> Bytes;
49 Если (!FFileHelper::LoadFileToArray(Bytes, *FString(StringCast<TCHAR>(InPathUtf8))))
51   Возвращает false
54 Объявляет — void* Buf = FMemory::Malloc(Bytes.Num());
55 Если (!Buf)
57   Возвращает false
60 Вызывает FMemory::Memcpy(Buf, Bytes.GetData(), Bytes.Num())
61 Записывает в OutData значение Buf
62 Записывает в OutSize значение static_cast<std::size_t>(Bytes.Num())
63 Возвращает true
```

<a id="sym-496102"></a>

## FMetaHumanPluginResourceLoader::ResolveDataLoadingPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.cpp, строка 67 · function

```
bool FMetaHumanPluginResourceLoader::ResolveDataLoadingPath(const char * InBasePathUtf8,const std::size_t & InBaseSize,const char * InAppendPathUtf8,std::size_t & InAppendSize,char * & OutPathUtf8,std::size_t & OutSize) const
```

AST · строки 67–122

```
70 Если ((!InBasePathUtf8 && InBaseSize != 0) || (!InAppendPathUtf8 && InAppendSize != 0))
72   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Unable to resolve data loading path. Input data is invalid")
73   Возвращает false
76 Объявляет — FString ResolvedPath;
77 Объявляет — const FString BasePath = StringCast<TCHAR>(InBasePathUtf8).Get();
78 Объявляет — FString AppendPath = StringCast<TCHAR>(InAppendPathUtf8).Get();
80 Если (InBaseSize == 0 && InAppendSize == 0)
82   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Unable to resolve data loading path as input data was empty")
84 Иначе
84   Если (InAppendSize == 0)
86     Записывает в ResolvedPath значение BasePath
88   Иначе
88     Если (InBaseSize == 0)
90       Если (!Exists(InAppendPathUtf8))
92         Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Invalid data path for creator API: {0}", InAppendPathUtf8)
93         Возвращает false
96       Записывает в ResolvedPath значение AppendPath
99 Если (FPaths::IsRelative(BasePath) && !FPaths::IsDrive(AppendPath))
101   Вызывает FPaths::CollapseRelativeDirectories(AppendPath)
102   Записывает в ResolvedPath значение FPaths::Combine(BasePath, AppendPath)
105 Записывает в ResolvedPath значение GetResolvedMetaHumanPluginContentPath(ResolvedPath)
108 Если (ResolvedPath.IsEmpty())
110   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Unable to resolve a file path for {0} and {1}", BasePath, AppendPath)
111   Возвращает false
114 Объявляет — const auto Utf8Str = StringCast<UTF8CHAR>(*ResolvedPath);
115 Объявляет — const int32 Num = Utf8Str.Length();
117 Записывает в OutSize значение static_cast<std::size_t>(Num)
118 Записывает в OutPathUtf8 значение static_cast<char*>(FMemory::Malloc(OutSize))
119 Вызывает FMemory::Memcpy(OutPathUtf8, Utf8Str.Get(), Num)
121 Возвращает true
```

<a id="sym-496103"></a>

## FMetaHumanPluginResourceLoader::GetResolvedMetaHumanPluginContentPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.cpp, строка 124 · function

```
FString FMetaHumanPluginResourceLoader::GetResolvedMetaHumanPluginContentPath(const FString & InPath) const
```

AST · строки 124–152

```
126 Объявляет — const FString Anchor = TEXT("/Plugins/MetaHuman/");
127 Объявляет — FString ResolvedPath;
128 Объявляет — FString Path = InPath;
129 Вызывает FPaths::NormalizeFilename(Path)
131 Объявляет — const int32 AnchorIdx = Path.Find(Anchor);
132 Если (AnchorIdx != INDEX_NONE)
134   Объявляет — FString PluginName, AfterPlugin;
136   Объявляет — const int32 AfterAnchor = AnchorIdx + Anchor.Len();
137   Объявляет — const FString After = Path.Mid(AfterAnchor);
138   Если (After.Split(TEXT("/"), &PluginName, &AfterPlugin))
140     Объявляет — const FString ContentPrefix = TEXT("Content/");
141     Объявляет — const FString Remainder = AfterPlugin.Mid(ContentPrefix.Len());
143     Если (const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
145       Объявляет — const FString ContentDir = Plugin->GetContentDir();
146       Записывает в ResolvedPath значение FPaths::Combine(ContentDir, Remainder)
151 Возвращает ResolvedPath
```

<a id="sym-496104"></a>

## FMetaHumanPluginResourceLoader::Free

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.cpp, строка 154 · function

```
void FMetaHumanPluginResourceLoader::Free(const void * InPtr) const
```

AST · строки 154–157

```
156 Вызывает FMemory::Free(const_cast<void*>(InPtr))
```

<a id="sym-496105"></a>

## FMetaHumanPluginResourceLoader::~FMetaHumanPluginResourceLoader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 15 · prototype

```
FMetaHumanPluginResourceLoader::~FMetaHumanPluginResourceLoader()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-496106"></a>

## FMetaHumanPluginResourceLoader::Exists

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 17 · prototype

```
bool FMetaHumanPluginResourceLoader::Exists(const char * InPathUtf8) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496099)

<a id="sym-496107"></a>

## FMetaHumanPluginResourceLoader::ReadAllText

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 18 · prototype

```
bool FMetaHumanPluginResourceLoader::ReadAllText(const char * InPathUtf8,char * & OutData,std::size_t & OutSize) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496100)

<a id="sym-496108"></a>

## FMetaHumanPluginResourceLoader::ReadAllBytes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 19 · prototype

```
bool FMetaHumanPluginResourceLoader::ReadAllBytes(const char * InPathUtf8,void * & OutData,std::size_t & OutSize) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496101)

<a id="sym-496109"></a>

## FMetaHumanPluginResourceLoader::Free

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 20 · prototype

```
void FMetaHumanPluginResourceLoader::Free(const void * InPtr) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496104)

<a id="sym-496110"></a>

## FMetaHumanPluginResourceLoader::ResolveDataLoadingPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 21 · prototype

```
bool FMetaHumanPluginResourceLoader::ResolveDataLoadingPath(const char * InBasePathUtf8,const std::size_t & InBaseSize,const char * InAppendPathUtf8,std::size_t & InAppendSize,char * & OutPathUtf8,std::size_t & OutSize) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496102)

<a id="sym-496111"></a>

## FMetaHumanPluginResourceLoader::GetResolvedMetaHumanPluginContentPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanPluginResourceLoader.h, строка 25 · prototype

```
FString FMetaHumanPluginResourceLoader::GetResolvedMetaHumanPluginContentPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496103)

<a id="sym-496112"></a>

## UE::MetaHuman::LoadFromNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 22 · function

```
FMetaHumanTextureSynthesizerModelData::FModelDataContainer UE::MetaHuman::LoadFromNPY(const FString & ModelDataPath,int64 DataTypeSize)
```

AST с фрагментами · строки 22–103

```
24 Объявляет — FMetaHumanTextureSynthesizerModelData::FModelDataContainer ResultModelData;
26 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
27 Если (IFileHandle* FileHandle = PlatformFile.OpenRead(*ModelDataPath))
29   Операция — ON_SCOPE_EXIT { delete FileHandle; }
35   Объявляет — CARBON_NPY_NAMESPACE::NPYHeader header;
37   Объявляет — char preHeader[10];
38   Если (!FileHandle->Read(reinterpret_cast<uint8*>(preHeader), 10))
40     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Failed to read NumPy preheader")
41     Возвращает ResultModelData
44   Объявляет — const char* magicString = "\x93NUMPY";
45   Записывает в preHeader[9] значение '\0'
46   Если (FCStringAnsi::Strncmp(preHeader, magicString, 6) != 0)
48     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Not a NumPy file")
49     Возвращает ResultModelData
51   Если ((preHeader[6] != '\x01') || (preHeader[7] != '\x00'))
53     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Unsupported NPY version")
54     Возвращает ResultModelData
57   Объявляет — int headerLen = (unsigned char)preHeader[8] + ((unsigned char)preHeader[9] << 8);
58   Если ((headerLen + 10) % 64 != 0)
61     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Warning, "Unaligned NPY header: {headerLen}", headerLen)
64   Объявляет — std::vector<char> htxt(headerLen);
65   Если (!FileHandle->Read(reinterpret_cast<uint8*>(htxt.data()), headerLen))
67     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Failed to read NumPy header")
68     Возвращает ResultModelData
71   Вызывает CARBON_NPY_NAMESPACE::LoadNPYRawHeader(htxt, header)
74   Если (header.m_shape.size() > 2)
76     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Only 1D and 2D arrays are supported.")
77     Возвращает ResultModelData
80   Объявляет — int n_rows = static_cast<int>(header.m_shape[0]);
81   Объявляет — int n_cols = 1;
82   Если (header.m_shape.size() == 2)
84     Записывает в n_cols значение static_cast<int>(header.m_shape[1])
87   Если (DataTypeSize != header.DataTypeSize())
89     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Mismatching type.")
90     Возвращает ResultModelData
94   Записывает в ResultModelData значение FMetaHumanTextureSynthesizerModelData::FModelDataContainer(n_rows, n_cols, static_cast<int32>(DataTypeSize))
96   Если (!FileHandle->Read(ResultModelData.DataBuffer.GetData(), ResultModelData.DataBuffer.Num()))
98     Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Warning, "Failed to read data from numpy file.")
102 Возвращает ResultModelData
```

<a id="sym-496113"></a>

## UE::MetaHuman::LoadModelMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 105 · function

```
void UE::MetaHuman::LoadModelMap(const FString & InModelDataFolderPath,TITAN_NAMESPACE::ts::TextureType texture_type,TITAN_NAMESPACE::ts::Frequency frequency,int map_id,FMetaHumanTextureSynthesizerModelData::FModelDataContainer & OutBufferedModelData)
```

AST · строки 105–127

```
111 Объявляет — const FString ModelDataPath = InModelDataFolderPath + FString::Printf(TEXT("/%s_%s_%i.npy"), UTF8_TO_TCHAR(TITAN_NAMESPACE::ts::TextureModelParams::TextureTypeToStr(texture_type)), UTF8_TO_TCHAR(TITAN_NAMESPACE::ts::TextureModelParams::FrequencyToStr(frequency)), map_id);
116 Если (FPaths::FileExists(ModelDataPath))
118   Если (frequency == TITAN_NAMESPACE::ts::Frequency::LF)
120     Записывает в OutBufferedModelData значение LoadFromNPY(ModelDataPath, sizeof(uint16))
122   Иначе
124     Записывает в OutBufferedModelData значение LoadFromNPY(ModelDataPath, sizeof(uint8))
```

<a id="sym-496114"></a>

## UE::MetaHuman::GetResolutionFromModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 129 · function

```
int32 UE::MetaHuman::GetResolutionFromModelData(const FMetaHumanTextureSynthesizerModelData::FModelDataContainer & InModelData)
```

AST · строки 129–141

```
132 Если (!InModelData.DataBuffer.IsEmpty())
134   Объявляет — const int32 NumValues = InModelData.NumColumns;
135   Возвращает static_cast<int32>(FMath::Sqrt(NumValues / 3.0f))
138 Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Empty model data for resolution")
140 Возвращает 0
```

<a id="sym-496115"></a>

## FMetaHumanTextureSynthesizerModelData::FModelDataContainer::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 146 · function

```
void FMetaHumanTextureSynthesizerModelData::FModelDataContainer::Serialize(FArchive & InAr)
```

Границы Ctags · строки 146–170

```
148 Операция — InAr << NumRows
149 Операция — InAr << NumColumns
150 Операция — InAr << WordSize
152 Объявляет — int32 UncompressedBufferSize = 0;
153 Если (InAr.IsLoading())
156   Операция — InAr << UncompressedBufferSize
157   Вызывает DataBuffer.SetNumUninitialized(UncompressedBufferSize)
159 Иначе
162   Записывает в UncompressedBufferSize значение DataBuffer.Num()
163   Операция — InAr << UncompressedBufferSize
166 Если (UncompressedBufferSize > 0)
168   Вызывает InAr.SerializeCompressedNew(DataBuffer.GetData(), DataBuffer.Num(), NAME_Oodle, NAME_Oodle, COMPRESS_BiasMemory)
```

<a id="sym-496116"></a>

## FMetaHumanTextureSynthesizerModelData::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 172 · function

```
void FMetaHumanTextureSynthesizerModelData::Load(const FString & InModelDataFolderPath,const FString & InCompressedFileName)
```

AST · строки 172–198

```
174 Объявляет — const FString CompressedFilePath = InModelDataFolderPath / InCompressedFileName;
177 Если (FPaths::FileExists(CompressedFilePath))
179   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Display, "Loading texture synthesis model data from file {CompressedFilePath}", CompressedFilePath)
181   Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileReader(*CompressedFilePath));
182   Если (FileAr)
184     Вызывает Serialize(*FileAr)
187 Иначе
190   Вызывает LoadMapsFromFolder(InModelDataFolderPath)
193 Если (IsValidForSynthesis())
195   Записывает в HFResolution значение UE::MetaHuman::GetResolutionFromModelData(AlbedoHFMaps[0])
196   Записывает в LFResolution значение UE::MetaHuman::GetResolutionFromModelData(AlbedoLFMaps[0])
```

<a id="sym-496117"></a>

## FMetaHumanTextureSynthesizerModelData::LoadMapsFromFolder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 200 · function

```
void FMetaHumanTextureSynthesizerModelData::LoadMapsFromFolder(const FString & InModelDataFolderPath,bool bLoadHFAnimatedMaps)
```

AST · строки 200–233

```
204 Объявляет — const int32 MaxHFMapIndex = bLoadHFAnimatedMaps ? 4 : 1;
207 Цикл — for (int32 i = 0; i < MaxHFMapIndex; ++i)
209   Вызывает UE::MetaHuman::LoadModelMap(InModelDataFolderPath, TITAN_NAMESPACE::ts::TextureType::ALBEDO, TITAN_NAMESPACE::ts::Frequency::HF, i, AlbedoHFMaps[i])
210   Вызывает UE::MetaHuman::LoadModelMap(InModelDataFolderPath, TITAN_NAMESPACE::ts::TextureType::NORMAL, TITAN_NAMESPACE::ts::Frequency::HF, i, NormalHFMaps[i])
213 Цикл — for (int32 i = 0; i < 4; ++i)
215   Вызывает UE::MetaHuman::LoadModelMap(InModelDataFolderPath, TITAN_NAMESPACE::ts::TextureType::ALBEDO, TITAN_NAMESPACE::ts::Frequency::LF, i, AlbedoLFMaps[i])
218 Вызывает UE::MetaHuman::LoadModelMap(InModelDataFolderPath, TITAN_NAMESPACE::ts::TextureType::CAVITY, TITAN_NAMESPACE::ts::Frequency::HF, 0, CavityHFMap)
220 Вызывает SynthesisModelData.Reset()
224 Объявляет — const FString FullModelPath = InModelDataFolderPath + TEXT("/") + UTF8_TO_TCHAR(TITAN_NAMESPACE::ts::TextureModelParams::TextureTypeToStr(TITAN_NAMESPACE::ts::TextureType::ALBEDO)) + TEXT("_LF_model.npy");
225 Вызывает SynthesisModelData.Add(TITAN_NAMESPACE::ts::Data_Type::LF_model, UE::MetaHuman::LoadFromNPY(FullModelPath, sizeof(float)))
228 Вызывает SynthesisModelData.Add(TITAN_NAMESPACE::ts::Data_Type::pca_mu, UE::MetaHuman::LoadFromNPY(InModelDataFolderPath + TEXT("/skin_tones_pca_mu.npy"), sizeof(float)))
229 Вызывает SynthesisModelData.Add(TITAN_NAMESPACE::ts::Data_Type::pca_S, UE::MetaHuman::LoadFromNPY(InModelDataFolderPath + TEXT("/skin_tones_pca_S.npy"), sizeof(float)))
230 Вызывает SynthesisModelData.Add(TITAN_NAMESPACE::ts::Data_Type::pca_T, UE::MetaHuman::LoadFromNPY(InModelDataFolderPath + TEXT("/skin_tones_pca_T.npy"), sizeof(float)))
231 Вызывает SynthesisModelData.Add(TITAN_NAMESPACE::ts::Data_Type::v1_ranges, UE::MetaHuman::LoadFromNPY(InModelDataFolderPath + TEXT("/v1_ranges.npy"), sizeof(float)))
232 Вызывает SynthesisModelData.Add(TITAN_NAMESPACE::ts::Data_Type::yellow_mask, UE::MetaHuman::LoadFromNPY(InModelDataFolderPath + TEXT("/yellow_mask.npy"), sizeof(float)))
```

<a id="sym-496118"></a>

## FMetaHumanTextureSynthesizerModelData::IsValidForSynthesis

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 235 · function

```
bool FMetaHumanTextureSynthesizerModelData::IsValidForSynthesis() const
```

AST · строки 235–250

```
238 Цикл — for (int32 i = 0; i < 4; ++i)
240   Если (AlbedoLFMaps[i].DataBuffer.IsEmpty())
242     Возвращает false
247 Возвращает !AlbedoHFMaps[0].DataBuffer.IsEmpty() && !NormalHFMaps[0].DataBuffer.IsEmpty() && !CavityHFMap.DataBuffer.IsEmpty()
```

<a id="sym-496119"></a>

## FMetaHumanTextureSynthesizerModelData::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.cpp, строка 252 · function

```
void FMetaHumanTextureSynthesizerModelData::Serialize(FArchive & InAr)
```

AST · строки 252–271

```
254 Объявляет — static constexpr int32 DataTypeIndexCount = static_cast<int32>(TITAN_NAMESPACE::ts::Data_Type::Count);
255 Цикл — for (int32 DataTypeIndex = 0; DataTypeIndex < DataTypeIndexCount; ++DataTypeIndex)
257   Объявляет — FModelDataContainer& ModelDataMap = SynthesisModelData.FindOrAdd(static_cast<TITAN_NAMESPACE::ts::Data_Type>(DataTypeIndex));
259   Операция — InAr << DataTypeIndex
260   Вызывает ModelDataMap.Serialize(InAr)
263 Цикл — for (int32 i = 0; i < 4; ++i)
265   Вызывает AlbedoHFMaps[i].Serialize(InAr)
266   Вызывает AlbedoLFMaps[i].Serialize(InAr)
267   Вызывает NormalHFMaps[i].Serialize(InAr)
270 Вызывает CavityHFMap.Serialize(InAr)
```

<a id="sym-496120"></a>

## FMetaHumanTextureSynthesizerModelData::FModelDataContainer::FModelDataContainer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 20 · function

```
FMetaHumanTextureSynthesizerModelData::FModelDataContainer::FModelDataContainer()
```

AST · строки 20–25

```
20 Инициализирует — : NumRows(0), NumColumns(0), WordSize(0)
24 Пустое тело функции.
```

<a id="sym-496121"></a>

## FMetaHumanTextureSynthesizerModelData::FModelDataContainer::FModelDataContainer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 27 · function

```
FMetaHumanTextureSynthesizerModelData::FModelDataContainer::FModelDataContainer(int32 InNumRows,int32 InNumColumns,int32 InWordSize)
```

AST · строки 27–33

```
27 Инициализирует — : NumRows(InNumRows), NumColumns(InNumColumns), WordSize(InWordSize)
32 Вызывает DataBuffer.SetNum(NumRows * NumColumns * InWordSize)
```

<a id="sym-496122"></a>

## FMetaHumanTextureSynthesizerModelData::FModelDataContainer::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 44 · prototype

```
void FMetaHumanTextureSynthesizerModelData::FModelDataContainer::Serialize(FArchive & InAr)
```

[Разбор связанной реализации](symbols-0497.md#sym-496115)

Комментарий исходника

```
Serialize the data into an archive
DataBuffer will be compressed, empty buffers are handled gracefully
```

<a id="sym-496123"></a>

## FMetaHumanTextureSynthesizerModelData::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 70 · prototype

```
void FMetaHumanTextureSynthesizerModelData::Load(const FString & InModelDataFolderPath,const FString & InCompressedFileName=TEXT ("compressed.ar"))
```

[Разбор связанной реализации](symbols-0497.md#sym-496116)

Комментарий исходника

```
Load the model data from the input folder
First checks if there is a compressed file with the data in the folder, tries to load the raw loose files
if no archive is available
```

<a id="sym-496124"></a>

## FMetaHumanTextureSynthesizerModelData::LoadMapsFromFolder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 77 · prototype

```
void FMetaHumanTextureSynthesizerModelData::LoadMapsFromFolder(const FString & InModelDataFolderPath,bool bLoadHFAnimatedMaps=true)
```

[Разбор связанной реализации](symbols-0497.md#sym-496117)

Комментарий исходника

```
Load the model data from the loose files in the input folder
@param InModelDataFolderPath, folder with the npy files storing the model data for the texture synthesis model
@param bLoadAnimatedMaps, set to false to not load the HF animated map from the data
```

<a id="sym-496125"></a>

## FMetaHumanTextureSynthesizerModelData::IsValidForSynthesis

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 82 · prototype

```
bool FMetaHumanTextureSynthesizerModelData::IsValidForSynthesis() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496118)

Комментарий исходника

```
Returns true if the loaded model data can be used to do synthesis
```

<a id="sym-496126"></a>

## FMetaHumanTextureSynthesizerModelData::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/MetaHumanTextureSynthesisModelData.h, строка 87 · prototype

```
void FMetaHumanTextureSynthesizerModelData::Serialize(FArchive & InAr)
```

[Разбор связанной реализации](symbols-0497.md#sym-496119)

Комментарий исходника

```
Serialize to an archive, all internal data containers will be compressed
```

<a id="sym-496127"></a>

## USerializeTextureSynthesisModelDataCommandlet::Main

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/SerializeTextureSynthesisModelDataCommandlet.cpp, строка 14 · function

```
int32 USerializeTextureSynthesisModelDataCommandlet::Main(const FString & Params)
```

AST · строки 14–64

```
16 Объявляет — FString ModelDataFolderPath;
17 Вызывает FParse::Value(*Params, TEXT("FolderPath="), ModelDataFolderPath)
18 Если (!FPaths::DirectoryExists(ModelDataFolderPath))
20   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Input folder does not exist {ModelDataFolderPath}", ModelDataFolderPath)
21   Возвращает -1
24 Объявляет — FString ArchiveFileName;
25 Если (!FParse::Value(*Params, TEXT("ArchiveFileName="), ArchiveFileName))
27   Записывает в ArchiveFileName значение TEXT("compressed.ar")
30 Объявляет — bool bLoadHFAnimatedMaps;
31 Если (!FParse::Bool(*Params, TEXT("LoadHFMaps="), bLoadHFAnimatedMaps))
33   Записывает в bLoadHFAnimatedMaps значение false
36 Объявляет — FMetaHumanTextureSynthesizerModelData ModelData;
37 Вызывает ModelData.LoadMapsFromFolder(ModelDataFolderPath, bLoadHFAnimatedMaps)
39 Если (!ModelData.IsValidForSynthesis())
41   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Model data not valid for synthesis")
42   Возвращает -1
45 Объявляет — const FString ArchiveFilePath = ModelDataFolderPath / ArchiveFileName;
46 Если (FPaths::FileExists(ArchiveFilePath))
48   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "File {ArchiveFilePath} for writing already exists", ArchiveFilePath)
49   Возвращает -1
52 Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileWriter(*ArchiveFilePath));
53 Если (FileAr)
55   Вызывает ModelData.Serialize(*FileAr)
56   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Display, "Written model data archive to {ArchiveFilePath}", ArchiveFilePath)
58 Иначе
60   Вызывает UE_LOGFMT(LogMetaHumanCoreTechLib, Error, "Cannot open file {ArchiveFilePath} for writing", ArchiveFilePath)
63 Возвращает 0
```

<a id="sym-496128"></a>

## USerializeTextureSynthesisModelDataCommandlet::Main

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/SerializeTextureSynthesisModelDataCommandlet.h, строка 19 · prototype

```
int32 USerializeTextureSynthesisModelDataCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0497.md#sym-496127)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-496129"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::SetupDefaultLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 78 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::Private::SetupDefaultLandmarkAndCurveWeights()
```

AST · строки 78–97

```
80 Перебор — for (const auto& [meshName, meshSpecificLandmarks] : meshLandmarks)
82   Перебор — for (const auto& [name, _] : meshSpecificLandmarks.LandmarksBarycentricCoordinates())
84     Если (landmarkAndCurveWeights.find(name) == landmarkAndCurveWeights.end())
86       Записывает в landmarkAndCurveWeights[name] значение 1.0f
89   Перебор — for (const auto& [name, _] : meshSpecificLandmarks.MeshCurvesBarycentricCoordinates())
91     Если (landmarkAndCurveWeights.find(name) == landmarkAndCurveWeights.end())
93       Записывает в landmarkAndCurveWeights[name] значение 1.0f
```

<a id="sym-496130"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::UpdateIndividualLandmarkWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 99 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::Private::UpdateIndividualLandmarkWeights(const std::vector<std::vector<std::pair<LandmarkInstance<float,2>,Camera<float>>>> & landmarks)
```

AST · строки 99–120

```
101 Если (multiViewLandmarkMasking && (landmarks.size() > 0))
103   Объявляет — const auto weightsPerInstance = MaskLandmarksToAvoidAmbiguity(landmarkAndCurveWeights, landmarks);
104   Вызывает faceFitting->SetPerInstanceUserDefinedLandmarkAndCurveWeights(weightsPerInstance)
106   Если (teethFitting)
108     Вызывает teethFitting->SetPerInstanceUserDefinedLandmarkAndCurveWeights(weightsPerInstance)
111 Иначе
113   Вызывает faceFitting->SetGlobalUserDefinedLandmarkAndCurveWeights(landmarkAndCurveWeights)
115   Если (teethFitting)
117     Вызывает teethFitting->SetGlobalUserDefinedLandmarkAndCurveWeights(landmarkAndCurveWeights)
```

<a id="sym-496131"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::UpdateCurrentVerticesState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 122 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::Private::UpdateCurrentVerticesState()
```

AST · строки 122–140

```
124 Объявляет — const Eigen::Matrix3Xf vertices = faceFitting->CurrentDeformedVertices();
125 Если (identityModelType == IdentityModelType::COMBINED)
127   Объявляет — const auto splitedVertices = geoutils::SplitVertices(vertices, std::vector<int> { faceTopology.NumVertices(), teethTopology.NumVertices(), eyeTopology.NumVertices(), eyeTopology.NumVertices() });
131   Записывает в currentFaceVertices значение splitedVertices[0]
132   Записывает в currentTeethVertices значение splitedVertices[1]
133   Записывает в currentEyeLeftVertices значение splitedVertices[2]
134   Записывает в currentEyeRightVertices значение splitedVertices[3]
136 Иначе
138   Записывает в currentFaceVertices значение vertices
```

<a id="sym-496132"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::CalculateRigToTargetDataScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 143 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::Private::CalculateRigToTargetDataScale()
```

AST · строки 143–165

```
145 Объявляет — std::vector<float> estimatedToRigScale(frameData.size());
146 Объявляет — std::vector<MultiCameraSetup<float>> camerasPerFrame(frameData.size());
149 Вызывает fittingInitializer->SetTargetMeshes(CollectMeshes(frameData, std::vector<float> {}).second)
152 Вызывает fittingInitializer->SetTargetLandmarks(Collect2DLandmarks(frameData, cameras))
156 Объявляет — std::vector<Affine<float, 3, 3>> rigToScanTransform(frameData.size());
159 Если (!fittingInitializer->InitializeFace(rigToScanTransform, currentToScanScales, faceFitting->CurrentMeshLandmarks(), /*withScale=*/true))
161   Возвращает false
164 Возвращает true
```

<a id="sym-496133"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::TargetDataToRigScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 168 · function

```
std::vector<float> TITAN_API_NAMESPACE::ActorCreationAPI::Private::TargetDataToRigScale()
```

AST · строки 168–178

```
170 Объявляет — std::vector<float> scanToRigScales(currentToScanScales.size());
171 Цикл — for (int frameNum = 0; frameNum < int(frameData.size()); ++frameNum)
173   Объявляет — float scanToRigScale = 1.0f / currentToScanScales[frameNum];
174   Записывает в scanToRigScales[frameNum] значение scanToRigScale
177 Возвращает scanToRigScales
```

<a id="sym-496134"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::CollectFittingData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 181 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::Private::CollectFittingData()
```

AST · строки 181–256

```
183 Если (!fittingDataCollected)
185   Объявляет — const auto landmarks3d = Collect3DLandmarks(frameData);
186   Вызывает faceFitting->SetTarget3DLandmarks(landmarks3d)
187   Вызывает rigLogicFitting->SetTarget3DLandmarks(landmarks3d)
188   Вызывает teethFitting->SetTarget3DLandmarks(landmarks3d)
189   Вызывает leftEyeFitting->SetTarget3DLandmarks(landmarks3d)
190   Вызывает rightEyeFitting->SetTarget3DLandmarks(landmarks3d)
191   Если (dataType == InputDataType::DEPTHS)
193     Объявляет — const auto landmarks2d = Collect2DLandmarks(frameData, cameras);
194     Объявляет — const auto [weights, depths] = CollectDepthmapsAsMeshes(frameData);
195     Вызывает faceFitting->SetTarget2DLandmarks(landmarks2d)
196     Вызывает faceFitting->SetTargetMeshes(depths, weights)
197     Вызывает rigLogicFitting->SetTarget2DLandmarks(landmarks2d)
198     Вызывает rigLogicFitting->SetTargetMeshes(depths, weights)
199     Вызывает teethFitting->SetTarget2DLandmarks(landmarks2d)
200     Вызывает teethFitting->SetTargetMeshes(depths, weights)
201     Вызывает leftEyeFitting->SetTarget2DLandmarks(landmarks2d)
202     Вызывает leftEyeFitting->SetTargetMeshes(depths, weights)
203     Вызывает rightEyeFitting->SetTarget2DLandmarks(landmarks2d)
204     Вызывает rightEyeFitting->SetTargetMeshes(depths, weights)
205     Вызывает pcaRigFitting->SetTarget2DLandmarks(landmarks2d)
206     Вызывает pcaRigFitting->SetTargetMeshes(depths, weights)
207     Вызывает browLandmarksGenerator->SetLandmarks(landmarks2d[0][0])
208     Вызывает fittingInitializer->SetTargetLandmarks(landmarks2d)
209     Вызывает fittingInitializer->SetTargetMeshes(depths)
210     Вызывает UpdateIndividualLandmarkWeights(landmarks2d)
212   Иначе
212     Если (dataType == InputDataType::SCAN)
215       Если (!globalScaleCalculated)
218         Записывает в globalScaleCalculated значение true
219         Если (!CalculateRigToTargetDataScale())
221           Возвращает false
224       Объявляет — const auto scanToRigScalesPerFrame = TargetDataToRigScale();
225       Объявляет — std::vector<MultiCameraSetup<float>> camerasPerFrame = ScaledCamerasPerFrame(cameras, scanToRigScalesPerFrame);
227       Объявляет — const auto [weights, meshes] = CollectMeshes(frameData, scanToRigScalesPerFrame);
228       Объявляет — const auto landmarks2d = Collect2DLandmarks(frameData, camerasPerFrame);
229       Вызывает faceFitting->SetTarget2DLandmarks(landmarks2d)
230       Вызывает faceFitting->SetTargetMeshes(meshes, weights)
231       Вызывает rigLogicFitting->SetTarget2DLandmarks(landmarks2d)
232       Вызывает rigLogicFitting->SetTargetMeshes(meshes, weights)
233       Вызывает teethFitting->SetTarget2DLandmarks(landmarks2d)
234       Вызывает teethFitting->SetTargetMeshes(meshes, weights)
235       Вызывает leftEyeFitting->SetTarget2DLandmarks(landmarks2d)
236       Вызывает leftEyeFitting->SetTargetMeshes(meshes, weights)
237       Вызывает rightEyeFitting->SetTarget2DLandmarks(landmarks2d)
238       Вызывает rightEyeFitting->SetTargetMeshes(meshes, weights)
239       Вызывает pcaRigFitting->SetTarget2DLandmarks(landmarks2d)
240       Вызывает pcaRigFitting->SetTargetMeshes(meshes, weights)
241       Вызывает browLandmarksGenerator->SetLandmarks(landmarks2d[0][0])
244       Вызывает fittingInitializer->SetTargetLandmarks(landmarks2d)
245       Вызывает fittingInitializer->SetTargetMeshes(meshes)
247       Вызывает UpdateIndividualLandmarkWeights(landmarks2d)
249     Иначе
251       Возвращает false
254 Записывает в fittingDataCollected значение true
255 Возвращает true
```

<a id="sym-496135"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Private::SetData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 258 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::Private::SetData(const TemplateDescription & templateDescription,const TITAN_NAMESPACE::JsonElement & identityModelJson)
```

AST · строки 258–386

```
260 Записывает в faceTopology значение templateDescription.Topology()
261 Вызывает faceTopology.Triangulate()
262 Записывает в teethTopology значение templateDescription.GetAssetTopology("teeth")
263 Вызывает teethTopology.Triangulate()
264 Записывает в eyeTopology значение templateDescription.GetAssetTopology("eye")
265 Вызывает eyeTopology.Triangulate()
266 Записывает в meshLandmarks["head"] значение templateDescription.GetMeshLandmarks()
267 Записывает в meshLandmarks["teeth"] значение templateDescription.GetTeethMeshLandmarks()
268 Записывает в meshLandmarks["eye_left"] значение templateDescription.GetEyeLeftMeshLandmarks()
269 Записывает в meshLandmarks["eye_right"] значение templateDescription.GetEyeRightMeshLandmarks()
271 Записывает в browLandmarksGenerator значение pma::UniqueInstance<BrowLandmarksGenerator<float>>::with(MEM_RESOURCE).create()
272 Вызывает browLandmarksGenerator->Init(templateDescription)
274 Записывает в masks[FittingMaskType::RIGID] значение templateDescription.GetVertexWeights("nonrigid_mask")
275 Записывает в masks[FittingMaskType::NONRIGID] значение templateDescription.GetVertexWeights("nonrigid_mask")
276 Записывает в masks[FittingMaskType::FINE] значение templateDescription.GetVertexWeights("fine_mask")
277 Записывает в masks[FittingMaskType::TEETH] значение templateDescription.GetAssetVertexWeights("teeth", "nonrigid_mask")
278 Записывает в masks[FittingMaskType::TEETH_HEAD_COLLISION_INTERFACE] значение templateDescription.GetAssetVertexWeights("teeth", "head_collision_interface")
279 Записывает в masks[FittingMaskType::EYE] значение templateDescription.GetAssetVertexWeights("eye", "nonrigid_mask")
280 Записывает в masks[FittingMaskType::EYE_INTERFACE_LEFT] значение templateDescription.GetVertexWeights("eyeball_interface_left")
281 Записывает в masks[FittingMaskType::EYE_INTERFACE_RIGHT] значение templateDescription.GetVertexWeights("eyeball_interface_right")
282 Записывает в masks[FittingMaskType::MOUTH_SOCKET] значение templateDescription.GetVertexWeights("mouth_socket")
283 Если (templateDescription.HasVertexWeights("smile_stab"))
285   Записывает в masks[FittingMaskType::STABILIZATION] значение templateDescription.GetVertexWeights("smile_stab")
287 Иначе
289   Объявляет — VertexWeights<float> w(Eigen::VectorXf::Zero(faceTopology.NumVertices()));
290   Записывает в masks[FittingMaskType::STABILIZATION] значение w
294 Записывает в faceFitting значение pma::UniqueInstance<FaceFitting<float>>::with(MEM_RESOURCE).create()
296 Вызывает faceFitting->LoadModel(TITAN_NAMESPACE::Base64Decode(identityModelJson["pca_identity_model"].String()))
299 Если (faceFitting->CurrentDeformedVertices().cols() != faceTopology.NumVertices())
301   Записывает в identityModelType значение IdentityModelType::COMBINED
303   Объявляет — const auto [_, combinedMesh] = geoutils::CombineMeshes<float>(std::vector<Mesh<float>> { faceTopology, teethTopology, eyeTopology, eyeTopology });
304   Вызывает faceFitting->SetTopology(combinedMesh)
306   Объявляет — std::vector<FittingMaskType> maskIdsToSkip = { FittingMaskType::EYE, FittingMaskType::TEETH };
307   Перебор — for (auto [id, currentWeights] : masks)
309     Если (std::find(maskIdsToSkip.begin(), maskIdsToSkip.end(), id) != maskIdsToSkip.end())
311       Переходит к следующей итерации — continue;
313     Объявляет — Eigen::VectorXf currWeightsVector = currentWeights.Weights();
314     Объявляет — Eigen::VectorXf newWeightsVector = Eigen::VectorXf::Zero(combinedMesh.NumVertices());
315     Записывает в newWeightsVector.head(currWeightsVector.size()) значение currWeightsVector
317     Объявляет — VertexWeights<float> newWeights(newWeightsVector);
318     Записывает в masks[id] значение newWeights
321 Иначе
323   Записывает в identityModelType значение IdentityModelType::FACE
324   Вызывает faceFitting->SetTopology(faceTopology)
327 Вызывает UpdateCurrentVerticesState()
328 Вызывает faceFitting->SetInnerLipInterfaceVertices(templateDescription.GetVertexWeights("lip_collision_upper"), templateDescription.GetVertexWeights("lip_collision_lower"))
330 Вызывает faceFitting->SetMeshLandmarks(meshLandmarks["head"])
331 Вызывает faceFitting->SetEyeballMesh(eyeTopology)
332 Вызывает faceFitting->SetEyeConstraintVertexWeights(masks[FittingMaskType::EYE_INTERFACE_LEFT], masks[FittingMaskType::EYE_INTERFACE_RIGHT])
335 Вызывает faceFitting->ModelRegistrationConfiguration()["minimumDistanceThreshold"].Set(10.f)
336 Вызывает faceFitting->FineRegistrationConfiguration()["minimumDistanceThreshold"].Set(10.f)
337 Вызывает faceFitting->FineRegistrationConfiguration()["vertexOffsetRegularization"].Set(0.01f)
338 Вызывает faceFitting->FineRegistrationConfiguration()["vertexLaplacian"].Set(1.0f)
339 Вызывает faceFitting->FineRegistrationConfiguration()["collisionWeight"].Set(0.1f)
341 Записывает в teethFitting значение pma::UniqueInstance<IdentityModelFitting<float>>::with(MEM_RESOURCE).create()
342 Вызывает teethFitting->SetSourceMesh(teethTopology)
343 Вызывает teethFitting->LoadModel(TITAN_NAMESPACE::Base64Decode(identityModelJson["assets_identity_models"]["teeth"].String()))
344 Вызывает teethFitting->SetMeshLandmarks(meshLandmarks["teeth"])
345 Вызывает teethFitting->ModelRegistrationConfiguration()["optimizeScale"].Set(false)
347 Записывает в leftEyeFitting значение pma::UniqueInstance<IdentityModelFitting<float>>::with(MEM_RESOURCE).create()
348 Вызывает leftEyeFitting->SetSourceMesh(eyeTopology)
349 Вызывает leftEyeFitting->LoadModel(TITAN_NAMESPACE::Base64Decode(identityModelJson["assets_identity_models"]["eye_left"].String()))
350 Вызывает leftEyeFitting->SetMeshLandmarks(meshLandmarks["eye_left"])
351 Вызывает leftEyeFitting->ModelRegistrationConfiguration()["optimizeScale"].Set(false)
352 Вызывает leftEyeFitting->ModelRegistrationConfiguration()["geometryWeight"].Set(20.f)
354 Записывает в rightEyeFitting значение pma::UniqueInstance<IdentityModelFitting<float>>::with(MEM_RESOURCE).create()
355 Вызывает rightEyeFitting->SetSourceMesh(eyeTopology)
356 Вызывает rightEyeFitting->LoadModel(TITAN_NAMESPACE::Base64Decode(identityModelJson["assets_identity_models"]["eye_right"].String()))
357 Вызывает rightEyeFitting->SetMeshLandmarks(meshLandmarks["eye_right"])
358 Вызывает rightEyeFitting->ModelRegistrationConfiguration()["optimizeScale"].Set(false)
359 Вызывает rightEyeFitting->ModelRegistrationConfiguration()["geometryWeight"].Set(20.f)
361 Записывает в rigLogicFitting значение pma::UniqueInstance<RigLogicFitting<float>>::with(MEM_RESOURCE).create()
362 Вызывает rigLogicFitting->SetMeshLandmarks(meshLandmarks["head"])
364 Записывает в pcaRigFitting значение pma::UniqueInstance<PcaRigFitting<float>>::with(MEM_RESOURCE).create()
365 Вызывает pcaRigFitting->SetMeshLandmarks(meshLandmarks["head"], meshLandmarks["teeth"], meshLandmarks["eye_left"], meshLandmarks["eye_right"])
369 Вызывает pcaRigFitting->SetTopology(faceTopology)
371 Записывает в fittingInitializer значение pma::UniqueInstance<FittingInitializer<float>>::with(MEM_RESOURCE).create()
373 Вызывает SetupDefaultLandmarkAndCurveWeights()
375 Если (meshLandmarks["head"].HasLandmark("pt_frankfurt_fr") && meshLandmarks["head"].HasLandmark("pt_frankfurt_rr") && meshLandmarks["head"].HasLandmark("pt_frankfurt_fl") && meshLandmarks["head"].HasLandmark("pt_frankfurt_rl"))
379   Объявляет — const BarycentricCoordinates<float> fr = meshLandmarks["head"].LandmarksBarycentricCoordinates().find("pt_frankfurt_fr")->second;
380   Объявляет — const BarycentricCoordinates<float> rr = meshLandmarks["head"].LandmarksBarycentricCoordinates().find("pt_frankfurt_rr")->second;
381   Объявляет — const BarycentricCoordinates<float> fl = meshLandmarks["head"].LandmarksBarycentricCoordinates().find("pt_frankfurt_fl")->second;
382   Объявляет — const BarycentricCoordinates<float> rl = meshLandmarks["head"].LandmarksBarycentricCoordinates().find("pt_frankfurt_rl")->second;
384   Записывает в referenceAligner значение pma::UniqueInstance<ReferenceAligner>::with(MEM_RESOURCE).create(faceTopology, fr, rr, fl, rl)
```

<a id="sym-496136"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 390 · function

```
TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI()
```

AST · строки 390–392

```
391 Инициализирует — : m(new Private())
392 Пустое тело функции.
```

<a id="sym-496137"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::~ActorCreationAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 394 · function

```
TITAN_API_NAMESPACE::ActorCreationAPI::~ActorCreationAPI()
```

AST · строки 394–397

```
396 Операция — delete m
```

<a id="sym-496138"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 400 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::Init(const char * InTemplateDescriptionJson,const char * InIdentityModelJson)
```

AST · строки 400–427

```
402 Защищённый блок — try
404   Операция — TITAN_RESET_ERROR
405   Вызывает TITAN_CHECK_OR_RETURN(InTemplateDescriptionJson, false, "template description json is not valid")
406   Вызывает TITAN_CHECK_OR_RETURN(InIdentityModelJson, false, "identity model json is not valid")
408   Объявляет — TemplateDescription templateDescription;
410   Вызывает TITAN_CHECK_OR_RETURN(templateDescription.Load(InTemplateDescriptionJson), false, "failed to load template description")
414   Вызывает TITAN_CHECK_OR_RETURN(InIdentityModelJson, false, "identity model json must be set")
418   Объявляет — TITAN_NAMESPACE::JsonElement json = TITAN_NAMESPACE::ReadJson(InIdentityModelJson);
419   Вызывает m->SetData(templateDescription, json)
421   Возвращает true
423   Обработчик исключения — catch (const std::exception& e)
425     Вызывает TITAN_HANDLE_EXCEPTION("failure to initialize: {}", e.what())
```

<a id="sym-496139"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 429 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::Init(const std::string & InConfigurationDirectory)
```

AST · строки 429–449

```
431 Защищённый блок — try
433   Операция — TITAN_RESET_ERROR
435   Объявляет — TemplateDescription templateDescription;
437   Вызывает TITAN_CHECK_OR_RETURN(templateDescription.Load(InConfigurationDirectory + "/template_description.json"), false, "failed to load template description")
441   Вызывает m->SetData(templateDescription, TITAN_NAMESPACE::FlattenJson(InConfigurationDirectory + "/dna_database_description.json"))
443   Возвращает true
445   Обработчик исключения — catch (const std::exception& e)
447     Вызывает TITAN_HANDLE_EXCEPTION("failure to initialize: {}", e.what())
```

<a id="sym-496140"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 451 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetNumThreads(int numThreads)
```

AST · строки 451–463

```
453 Защищённый блок — try
455   Операция — TITAN_RESET_ERROR
456   Вызывает m->globalThreadPool->SetNumThreads(numThreads)
457   Возвращает true
459   Обработчик исключения — catch (const std::exception& e)
461     Вызывает TITAN_HANDLE_EXCEPTION("failed to set num threads {}", e.what())
```

<a id="sym-496141"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SaveDebuggingData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 465 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SaveDebuggingData(const std::string & InDebugDataDirectory)
```

AST · строки 465–610

```
467 Защищённый блок — try
469   Операция — TITAN_RESET_ERROR
470   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
471   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
472   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
473   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
476   Если (m->dataType == InputDataType::SCAN)
480     Вызывает TITAN_CHECK_OR_RETURN(m->frameData.size() == 1, false, "expecting one frame")
482     Перебор — for (const auto& camera : m->cameras.GetCameras())
484       Объявляет — LandmarkSequence<float> landmarks;
485       Объявляет — std::map<int, std::shared_ptr<const LandmarkInstance<float, 2>>> landmarkInstances;
487       Объявляет — const auto& landmarksPerCamera = m->frameData[0]->LandmarksPerCamera();
488       Если (landmarksPerCamera.find(camera.first) != landmarksPerCamera.end())
490         Объявляет — const auto& cameraLandmarks = landmarksPerCamera.at(camera.first);
491         Объявляет — std::shared_ptr<LandmarkInstance<float, 2>> curPtr = std::make_shared<LandmarkInstance<float, 2>>();
492         Записывает в *curPtr значение *cameraLandmarks
493         Вызывает curPtr->SetFrameNumber(0)
494         Записывает в landmarkInstances[0] значение curPtr
498       Если (!landmarkInstances.empty())
500         Вызывает landmarks.SetLandmarkInstances(landmarkInstances)
501         Объявляет — std::filesystem::path landmarksJsonPath(InDebugDataDirectory);
502         Обновляет landmarksJsonPath операцией /= с std::string("identity_creation_landmarks_" + camera.first + ".json")
503         Вызывает landmarks.Save(landmarksJsonPath.string())
507   Иначе
507     Если (m->dataType == InputDataType::DEPTHS)
513       Объявляет — LandmarkSequence<float> landmarks;
514       Объявляет — std::string cameraName;
515       Объявляет — bool bFirstFrame = true;
516       Объявляет — std::map<int, std::shared_ptr<const LandmarkInstance<float, 2>>> landmarkInstances;
517       Объявляет — int frameNumberCounter = 0;
518       Перебор — for (const auto& frame : m->frameData)
520         Объявляет — const auto& landmarksPerCamera = frame->LandmarksPerCamera();
521         Вызывает TITAN_CHECK_OR_RETURN(landmarksPerCamera.size() == 1, false, "expecting one camera only per frame")
522         Если (bFirstFrame)
524           Записывает в bFirstFrame значение false
525           Записывает в cameraName значение landmarksPerCamera.begin()->first
527         Если (landmarksPerCamera.begin()->first != cameraName)
529           Вызывает LOG_INFO("Warning: expecting camera name to be the same for each depth frame; assuming the first camera should be used for all frames.")
531         Объявляет — const auto& cameraLandmarks = landmarksPerCamera.begin()->second;
532         Объявляет — std::shared_ptr<LandmarkInstance<float, 2>> curPtr = std::make_shared<LandmarkInstance<float, 2>>();
533         Записывает в *curPtr значение *cameraLandmarks
534         Вызывает curPtr->SetFrameNumber(frameNumberCounter)
535         Записывает в landmarkInstances[frameNumberCounter] значение curPtr
537         Объявляет — const auto& camera = m->cameras.GetCameras().at(cameraName);
538         Цикл — for (int i = 0; i < curPtr->NumLandmarks(); ++i)
540           Объявляет — const Eigen::Vector2f pix = camera.Distort(curPtr->Points().col(i));
541           Вызывает curPtr->SetLandmark(i, pix, curPtr->Confidence()[i])
543         Записывает в landmarkInstances[frameNumberCounter] значение curPtr
544         Операция — frameNumberCounter++
547       Вызывает landmarks.SetLandmarkInstances(landmarkInstances)
548       Объявляет — std::filesystem::path landmarksJsonPath(InDebugDataDirectory);
549       Обновляет landmarksJsonPath операцией /= с std::string("identity_creation_landmarks_" + cameraName + ".json")
550       Вызывает landmarks.Save(landmarksJsonPath.string())
554   Объявляет — std::filesystem::path camerasJsonPath(InDebugDataDirectory);
555   Обновляет camerasJsonPath операцией /= с "identity_creation_calib.json"
556   Вызывает TITAN_CHECK_OR_RETURN(WriteMetaShapeCamerasToJsonFile(camerasJsonPath.generic_string(), m->cameras.GetCamerasAsVector()), false, "failed to save cameras")
562   Объявляет — ObjFileWriter<float> writer;
563   Если (m->dataType == InputDataType::SCAN)
565     Объявляет — std::filesystem::path scanObjPath = InDebugDataDirectory;
566     Обновляет scanObjPath операцией /= с "scan.obj"
568     Если (!m->frameData.empty())
570       Объявляет — const auto& frame = m->frameData.front();
571       Объявляет — const auto& scan = frame->Scan();
572       Вызывает writer.writeObj(*scan.mesh, scanObjPath.string())
575   Иначе
575     Если (m->dataType == InputDataType::DEPTHS)
577       Объявляет — const auto [weights, depths] = CollectDepthmapsAsMeshes(m->frameData);
578       Объявляет — std::vector<std::string> cameraNames;
579       Перебор — for (auto& frame : m->frameData)
581         Перебор — for (const auto& [cameraName, depthAsMeshData] : frame->DepthmapsAsMeshes())
583           Вызывает cameraNames.emplace_back(cameraName)
586       Объявляет — unsigned counter = 0;
587       Объявляет — std::filesystem::path depthObjFolder(InDebugDataDirectory);
588       Обновляет depthObjFolder операцией /= с "depth"
589       Если (!std::filesystem::exists(depthObjFolder))
591         Вызывает std::filesystem::create_directory(depthObjFolder)
593       Перебор — for (const auto& mesh : depths)
595         Объявляет — char buffer[80];
596         Вызывает snprintf(buffer, sizeof(buffer), "%06d.obj", static_cast<int>(counter))
597         Объявляет — std::filesystem::path depthObjPath = depthObjFolder / buffer;
598         Вызывает writer.writeObj(*mesh, depthObjPath.string())
599         Операция — counter++
603   Возвращает true
605   Обработчик исключения — catch (const std::exception& e)
607     Вызывает TITAN_HANDLE_EXCEPTION("failure to save debugging data: {}", e.what())
```

<a id="sym-496142"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 612 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetCameras(const std::map<std::string,OpenCVCamera> & InCameras)
```

AST · строки 612–637

```
614 Защищённый блок — try
616   Операция — TITAN_RESET_ERROR
617   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
618   Вызывает TITAN_CHECK_OR_RETURN(m->rigLogicFitting, false, "riglogic fitting has not been initialized")
620   Объявляет — std::vector<MetaShapeCamera<float>> metaCameras;
621   Перебор — for (const auto& [cameraName, opencvCamera] : InCameras)
623     Вызывает metaCameras.emplace_back(OpenCVCamera2MetaShapeCamera<float>(cameraName.c_str(), opencvCamera))
625   Объявляет — MultiCameraSetup<float> cameraSetup;
626   Вызывает cameraSetup.Init(metaCameras)
628   Записывает в m->cameras значение cameraSetup
630   Возвращает true
632   Обработчик исключения — catch (const std::exception& e)
634     Вызывает TITAN_HANDLE_EXCEPTION("failure to set cameras: {}", e.what())
```

<a id="sym-496143"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetDepthInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 639 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetDepthInputData(const std::map<std::string,const std::map<std::string,FaceTrackingLandmarkData>> & InLandmarksDataPerCamera,const std::map<std::string,const float * > & InDepthMaps)
```

AST · строки 639–696

```
642 Защищённый блок — try
644   Операция — TITAN_RESET_ERROR
645   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
646   Вызывает TITAN_CHECK_OR_RETURN(m->rigLogicFitting, false, "riglogic fitting has not been initialized")
647   Если (!m->frameData.empty())
649     Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS, false, "data buffer already contains non-depth frames")
651   Иначе
653     Записывает в m->dataType значение InputDataType::DEPTHS
656   Объявляет — const MultiCameraSetup<float>& cameraSetup = m->cameras;
658   Объявляет — std::map<std::string, std::shared_ptr<const LandmarkInstance<float, 2>>> landmarksPerCamera;
659   Объявляет — std::map<std::string, GeometryData> depthPerCamera;
662   Перебор — for (const auto& [cameraName, perCameraLandmarkData] : InLandmarksDataPerCamera)
664     Вызывает TITAN_CHECK_OR_RETURN(cameraSetup.HasCamera(cameraName), false, "no camera {}", cameraName)
665     Записывает в landmarksPerCamera[cameraName] значение CreateLandmarkInstanceForCamera(perCameraLandmarkData, std::map<std::string, std::vector<std::string>>{}, cameraSetup.GetCamera( cameraName))
671   Перебор — for (const auto& [cameraName, depthMap] : InDepthMaps)
673     Объявляет — const auto camera = cameraSetup.GetCamera(cameraName);
674     Объявляет — const auto depthAsMesh = geoutils::ConstructMeshFromDepthStream<float>(camera, depthMap, /*distThresh=*/80.0f);
675     Объявляет — bool bInvalidMeshTopology = true;
676     Объявляет — const auto vertexWeights = geoutils::CalculateMaskBasedOnMeshTopology<float>(depthAsMesh, bInvalidMeshTopology);
677     Вызывает TITAN_CHECK_OR_RETURN(!bInvalidMeshTopology, false, "All vertices on the input mesh marked as invalid.Please check input mesh topology.")
678     Объявляет — pma::PolyAllocator<Mesh<float>> geometryDataPolyAllocator { MEM_RESOURCE };
680     Записывает в depthPerCamera[cameraName] значение { std::allocate_shared<Mesh<float>>(geometryDataPolyAllocator, depthAsMesh), vertexWeights }
682   Объявляет — pma::PolyAllocator<FrameInputData> framePolyAllocator{ MEM_RESOURCE };
684   Вызывает m->frameData.push_back(std::allocate_shared<FrameInputData>(framePolyAllocator, landmarksPerCamera, depthPerCamera))
685   Вызывает m->currentToScanTransforms.resize(/*numOfInputFrames=*/m->frameData.size())
686   Вызывает m->currentToScanScales.resize(/*numOfInputFrames=*/m->frameData.size())
687   Вызывает std::fill(m->currentToScanTransforms.begin(), m->currentToScanTransforms.end(), Affine<float, 3, 3>{})
688   Вызывает std::fill(m->currentToScanScales.begin(), m->currentToScanScales.end(), 1.0f)
689   Возвращает true
691   Обработчик исключения — catch (const std::exception& e)
693     Вызывает TITAN_HANDLE_EXCEPTION("failure to Set input data: {}", e.what())
```

<a id="sym-496144"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetScanInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 698 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetScanInputData(const std::map<std::string,const FaceTrackingLandmarkData> & In3dLandmarksData,const std::map<std::string,const std::map<std::string,FaceTrackingLandmarkData>> & In2dLandmarksData,const MeshInputData & InScanData,bool & bOutInvalidMeshTopology)
```

AST · строки 698–752

```
704 Защищённый блок — try
706   Операция — TITAN_RESET_ERROR
707   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
708   Вызывает TITAN_CHECK_OR_RETURN(m->rigLogicFitting, false, "riglogic fitting has not been initialized")
709   Если (!m->frameData.empty())
711     Вызывает LOG_WARNING("data stream is not empty. Cleared to store scan data.")
712     Вызывает TITAN_CHECK_OR_RETURN(ResetInputData(), false, "failed to reset input data.")
715   Записывает в bOutInvalidMeshTopology значение false
717   Объявляет — auto landmarksIn3D = Create3dLandmarkInstance(In3dLandmarksData, std::map<std::string, std::vector<std::string>>{});
719   Объявляет — const auto& [numTriangles, triangles, numVertices, vertices] = InScanData;
720   Объявляет — const auto scanMesh = geoutils::ConstructMeshFromMeshStream<float>(numTriangles, triangles, numVertices, vertices);
721   Объявляет — const auto vertexWeights = geoutils::CalculateMaskBasedOnMeshTopology<float>(scanMesh, bOutInvalidMeshTopology);
723   Объявляет — pma::PolyAllocator<Mesh<float>> geometryDataPolyAllocator { MEM_RESOURCE };
724   Объявляет — GeometryData scanData = { std::allocate_shared<Mesh<float>>(geometryDataPolyAllocator, scanMesh), vertexWeights };
726   Объявляет — std::map<std::string, std::shared_ptr<const LandmarkInstance<float, 2>>> landmarksPerCamera;
727   Объявляет — const MultiCameraSetup<float>& cameraSetup = m->cameras;
730   Перебор — for (const auto& [cameraName, perCameraLandmarkData] : In2dLandmarksData)
732     Вызывает TITAN_CHECK_OR_RETURN(cameraSetup.HasCamera(cameraName), false, "no camera {}", cameraName)
733     Записывает в landmarksPerCamera[cameraName] значение CreateLandmarkInstanceForCamera(perCameraLandmarkData, std::map<std::string, std::vector<std::string>>{}, cameraSetup.GetCamera(cameraName))
738   Объявляет — pma::PolyAllocator<FrameInputData> framePolyAllocator{ MEM_RESOURCE };
739   Вызывает m->frameData.push_back(std::allocate_shared<FrameInputData>(framePolyAllocator, landmarksPerCamera, landmarksIn3D, scanData))
740   Записывает в m->dataType значение InputDataType::SCAN
741   Вызывает m->currentToScanTransforms.resize(/*numOfInputFrames=*/m->frameData.size())
742   Вызывает m->currentToScanScales.resize(/*numOfInputFrames=*/m->frameData.size())
743   Вызывает std::fill(m->currentToScanTransforms.begin(), m->currentToScanTransforms.end(), Affine<float, 3, 3>{})
744   Вызывает std::fill(m->currentToScanScales.begin(), m->currentToScanScales.end(), 1.0f)
746   Возвращает true
748   Обработчик исключения — catch (const std::exception& e)
750     Вызывает TITAN_HANDLE_EXCEPTION("failure to Set input data: {}", e.what())
```

<a id="sym-496145"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CalculateAndUpdateScanMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 754 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CalculateAndUpdateScanMask(const std::string & InCameraName,ScanMaskType InScanMaskType)
```

AST · строки 754–894

```
756 Защищённый блок — try
758   Операция — TITAN_RESET_ERROR
759   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
760   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
762   Если (InScanMaskType == m->scanMaskType)
764     Возвращает true
766   Иначе
768     Записывает в m->scanMaskType значение InScanMaskType
769     Записывает в m->fittingDataCollected значение false
770     Если (InScanMaskType == ScanMaskType::GLOBAL)
772       Перебор — for (auto frame : m->frameData)
774         Объявляет — bool bInvalidMeshTopology = true;
775         Если (m->dataType == InputDataType::SCAN)
777           Объявляет — const auto currentScan = frame->Scan().mesh;
778           Объявляет — const auto newWeights = geoutils::CalculateMaskBasedOnMeshTopology(*currentScan, bInvalidMeshTopology);
779           Вызывает frame->UpdateScanMask(newWeights)
781         Иначе
783           Объявляет — const auto currentDepthsPerCamera = frame->DepthmapsAsMeshes();
784           Объявляет — std::map<std::string, Eigen::VectorXf> newWeightsPerCamera;
785           Перебор — for (const auto& [cameraName, geometryData] : currentDepthsPerCamera)
787             Записывает в newWeightsPerCamera[cameraName] значение geoutils::CalculateMaskBasedOnMeshTopology(*geometryData.mesh, bInvalidMeshTopology)
789           Вызывает frame->UpdateDepthmapsMask(newWeightsPerCamera)
791         Вызывает TITAN_CHECK_OR_RETURN(!bInvalidMeshTopology, false, "All vertices on the input mesh marked as invalid.Please check input mesh topology.")
794     Иначе
794       Если (InScanMaskType == ScanMaskType::EYE_FITTING)
796         Объявляет — const std::string eyelidLowerLeftName = "crv_eyelid_lower_l";
797         Объявляет — const std::string eyelidUpperLeftName = "crv_eyelid_upper_l";
798         Объявляет — const std::string eyelidLowerRightName = "crv_eyelid_lower_r";
799         Объявляет — const std::string eyelifUpperRightName = "crv_eyelid_upper_r";
800         Объявляет — const std::string irisLeftName = "crv_iris_l";
801         Объявляет — const std::string irisRightName = "crv_iris_r";
803         Перебор — for (auto frame : m->frameData)
805           Объявляет — const auto landmarksForCamera = Extract2DLandmarksForCamera(frame, m->cameras, InCameraName).first;
806           Объявляет — const auto landmarkConfig = landmarksForCamera.GetLandmarkConfiguration();
807           Объявляет — const auto camera = Extract2DLandmarksForCamera(frame, m->cameras, InCameraName).second;
808           Вызывает TITAN_CHECK_OR_RETURN(landmarkConfig->HasCurve(eyelidLowerLeftName), false, "landmarks missing {}", eyelidLowerLeftName)
809           Вызывает TITAN_CHECK_OR_RETURN(landmarkConfig->HasCurve(eyelidUpperLeftName), false, "landmarks missing {}", eyelidUpperLeftName)
810           Вызывает TITAN_CHECK_OR_RETURN(landmarkConfig->HasCurve(eyelidLowerRightName), false, "landmarks missing {}", eyelidLowerRightName)
811           Вызывает TITAN_CHECK_OR_RETURN(landmarkConfig->HasCurve(eyelifUpperRightName), false, "landmarks missing {}", eyelifUpperRightName)
812           Вызывает TITAN_CHECK_OR_RETURN(landmarkConfig->HasCurve(irisLeftName), false, "landmarks missing {}", irisLeftName)
813           Вызывает TITAN_CHECK_OR_RETURN(landmarkConfig->HasCurve(irisRightName), false, "landmarks missing {}", irisRightName)
815           Объявляет — const Eigen::Matrix<float, 2, -1> crvLeftLower = landmarksForCamera.Points(landmarkConfig->IndicesForCurve(eyelidLowerLeftName));
816           Объявляет — const Eigen::Matrix<float, 2, -1> crvLeftUpper = landmarksForCamera.Points(landmarkConfig->IndicesForCurve(eyelidUpperLeftName));
818           Объявляет — const Eigen::Matrix<float, 2, -1> crvRightLower = landmarksForCamera.Points(landmarkConfig->IndicesForCurve(eyelidLowerRightName));
819           Объявляет — const Eigen::Matrix<float, 2, -1> crvRightUpper = landmarksForCamera.Points(landmarkConfig->IndicesForCurve(eyelifUpperRightName));
821           Объявляет — const Eigen::Matrix<float, 2, -1> irisLeft = landmarksForCamera.Points(landmarkConfig->IndicesForCurve(irisLeftName));
822           Объявляет — const Eigen::Matrix<float, 2, -1> irisRight = landmarksForCamera.Points(landmarkConfig->IndicesForCurve(irisRightName));
824           Если (m->dataType == InputDataType::SCAN)
826             Объявляет — const auto currentScan = frame->Scan();
827             Объявляет — Eigen::VectorXf newWeights = Eigen::VectorXf::Zero(currentScan.weights.size());
828             Объявляет — bool leftSuccess = EyeFittingHelper<float>::UpdateScanMaskBasedOnLandmarks(crvRightLower, crvRightUpper, irisRight, camera, currentScan.mesh, newWeights);
834             Объявляет — bool rightSuccess = EyeFittingHelper<float>::UpdateScanMaskBasedOnLandmarks(crvLeftLower, crvLeftUpper, irisLeft, camera, currentScan.mesh, newWeights);
840             Если (leftSuccess && rightSuccess)
842               Вызывает frame->UpdateScanMask(newWeights)
844             Иначе
846               Вызывает LOG_WARNING("Eye mask not calculated, using default.")
849           Иначе
851             Объявляет — const auto currentDepthsPerCamera = frame->DepthmapsAsMeshes();
852             Объявляет — std::map<std::string, Eigen::VectorXf> newWeightsPerCamera;
853             Перебор — for (const auto& [cameraName, geometryData] : currentDepthsPerCamera)
855               Объявляет — Eigen::VectorXf newWeights = geometryData.weights;
856               Если (cameraName == InCameraName)
858                 Вызывает newWeights.setZero()
859                 Объявляет — bool leftSuccess = EyeFittingHelper<float>::UpdateScanMaskBasedOnLandmarks(crvRightLower, crvRightUpper, irisRight, camera, geometryData.mesh, newWeights);
865                 Объявляет — bool rightSuccess = EyeFittingHelper<float>::UpdateScanMaskBasedOnLandmarks(crvLeftLower, crvLeftUpper, irisLeft, camera, geometryData.mesh, newWeights);
871                 Если (!leftSuccess || !rightSuccess)
873                   Записывает в newWeights значение geometryData.weights
874                   Вызывает LOG_WARNING("Eye mask not calculated, using default.")
877               Записывает в newWeightsPerCamera[cameraName] значение newWeights
879             Вызывает frame->UpdateDepthmapsMask(newWeightsPerCamera)
883       Иначе
885         Возвращает false
888   Возвращает true
890   Обработчик исключения — catch (const std::exception& e)
892     Вызывает TITAN_HANDLE_EXCEPTION("failure to set/calculate scan mask: {}", e.what())
```

<a id="sym-496146"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::ResetInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 896 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::ResetInputData()
```

AST · строки 896–910

```
898 Защищённый блок — try
900   Операция — TITAN_RESET_ERROR
901   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
902   Вызывает m->frameData.clear()
903   Записывает в m->dataType значение InputDataType::NONE
904   Возвращает true
906   Обработчик исключения — catch (const std::exception& e)
908     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset input data: {}", e.what())
```

<a id="sym-496147"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 912 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitRigid(float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t numIters,const bool InAutoMode)
```

AST · строки 912–974

```
918 Защищённый блок — try
920   Операция — TITAN_RESET_ERROR
921   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
922   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
923   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
924   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
928   Объявляет — std::vector<float> localScaleVar(m->frameData.size());
929   Объявляет — bool initSuccess = m->fittingInitializer->InitializeFace(m->currentToScanTransforms, localScaleVar, m->faceFitting->CurrentMeshLandmarks(), /*withScale=*/false);
933   Вызывает TITAN_CHECK_OR_RETURN(initSuccess, false, "failed to initialize rigid fit")
936   Если (InAutoMode)
938     Вызывает m->faceFitting->RigidRegistrationConfiguration()["useDistanceThreshold"].Set(false)
939     Записывает в m->currentToScanTransforms значение m->faceFitting->RegisterRigid(m->currentToScanTransforms, m->masks[FittingMaskType::RIGID], /*iter=*/10)
941     Вызывает m->faceFitting->RigidRegistrationConfiguration()["useDistanceThreshold"].Set(true)
942     Записывает в m->currentToScanTransforms значение m->faceFitting->RegisterRigid(m->currentToScanTransforms, m->masks[FittingMaskType::RIGID], /*iter=*/10)
945   Иначе
947     Записывает в m->currentToScanTransforms значение m->faceFitting->RegisterRigid(m->currentToScanTransforms, m->masks[FittingMaskType::RIGID], /*iter=*/numIters)
950   Вызывает m->UpdateCurrentVerticesState()
952   Вызывает memcpy(OutStackedToScanTransforms, m->currentToScanTransforms.data(), int32_t(m->frameData.size()) * int32_t(16) * sizeof(float))
958   Вызывает memcpy(OutStackedToScanScales, m->currentToScanScales.data(), int32_t(m->frameData.size()) * sizeof(float))
963   Вызывает memcpy(OutVertexPositions, m->currentFaceVertices.data(), int32_t(m->currentFaceVertices.cols() * m->currentFaceVertices.rows()) * sizeof(float))
968   Возвращает true
970   Обработчик исключения — catch (const std::exception& e)
972     Вызывает TITAN_HANDLE_EXCEPTION("failure to rigid align: {}", e.what())
```

<a id="sym-496148"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitNonRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 976 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitNonRigid(float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t numIters,const bool autoMode)
```

AST · строки 976–1036

```
982 Защищённый блок — try
984   Операция — TITAN_RESET_ERROR
985   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
986   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
987   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
988   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
992   Если (autoMode)
994     Перебор — for (float modelRegularization : { 10.0f, 1.0f, 0.1f })
996       Вызывает m->faceFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(modelRegularization)
997       Записывает в m->currentToScanTransforms значение m->faceFitting->RegisterNonRigid(m->currentToScanTransforms, m->masks[FittingMaskType::NONRIGID], /*iter=*/5)
1001   Иначе
1003     Записывает в m->currentToScanTransforms значение m->faceFitting->RegisterNonRigid(m->currentToScanTransforms, m->masks[FittingMaskType::NONRIGID], /*iter=*/numIters)
1006   Вызывает m->UpdateCurrentVerticesState()
1009   Если (m->identityModelType == IdentityModelType::COMBINED)
1011     Вызывает m->faceFitting->SetupEyeballConstraint(m->currentEyeLeftVertices, m->currentEyeRightVertices)
1014   Вызывает memcpy(OutStackedToScanTransforms, m->currentToScanTransforms.data(), int32_t(m->frameData.size()) * int32_t(16) * sizeof(float))
1020   Вызывает memcpy(OutStackedToScanScales, m->currentToScanScales.data(), int32_t(m->frameData.size()) * sizeof(float))
1025   Вызывает memcpy(OutVertexPositions, m->currentFaceVertices.data(), int32_t(m->currentFaceVertices.cols() * m->currentFaceVertices.rows()) * sizeof(float))
1030   Возвращает true
1032   Обработчик исключения — catch (const std::exception& e)
1034     Вызывает TITAN_HANDLE_EXCEPTION("failure to non-rigid align: {}", e.what())
```

<a id="sym-496149"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1038 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitPerVertex(float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t numIters,const std::string & InDebugDataDirectory)
```

AST · строки 1038–1091

```
1044 Защищённый блок — try
1046   Операция — TITAN_RESET_ERROR
1047   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1048   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
1049   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1050   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1054   Записывает в m->currentToScanTransforms значение m->faceFitting->RegisterFine(m->currentToScanTransforms, m->masks[FittingMaskType::FINE], /*iter=*/numIters)
1057   Вызывает m->UpdateCurrentVerticesState()
1059   Вызывает memcpy(OutStackedToScanTransforms, m->currentToScanTransforms.data(), int32_t(m->frameData.size()) * int32_t(16) * sizeof(float))
1065   Вызывает memcpy(OutStackedToScanScales, m->currentToScanScales.data(), int32_t(m->frameData.size()) * sizeof(float))
1070   Вызывает memcpy(OutVertexPositions, m->currentFaceVertices.data(), int32_t(m->currentFaceVertices.cols() * m->currentFaceVertices.rows()) * sizeof(float))
1076   Если (!InDebugDataDirectory.empty())
1078     Объявляет — ObjFileWriter<float> writer;
1079     Объявляет — std::filesystem::path headMeshObjPath = InDebugDataDirectory;
1080     Обновляет headMeshObjPath операцией /= с "face_conformed.obj"
1081     Вызывает m->faceTopology.SetVertices(m->currentFaceVertices)
1082     Вызывает writer.writeObj(m->faceTopology, headMeshObjPath.string())
1085   Возвращает true
1087   Обработчик исключения — catch (const std::exception& e)
1089     Вызывает TITAN_HANDLE_EXCEPTION("failure to per-vertex align: {}", e.what())
```

<a id="sym-496150"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1093 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitRigLogic(dna::Reader * InDnaStream,float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t numIters)
```

AST · строки 1093–1142

```
1099 Защищённый блок — try
1101   Операция — TITAN_RESET_ERROR
1102   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
1103   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1104   Вызывает TITAN_CHECK_OR_RETURN(m->rigLogicFitting, false, "riglogic fitting has not been initialized")
1105   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
1106   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1107   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1110   Вызывает m->rigLogicFitting->LoadRig(InDnaStream)
1113   Записывает в m->currentToScanTransforms значение m->rigLogicFitting->RegisterRigLogic(m->currentToScanTransforms, m->masks[FittingMaskType::NONRIGID], /*iter=*/numIters)
1115   Записывает в m->currentFaceVertices значение m->rigLogicFitting->CurrentVertices(/*meshId=*/0)
1116   Записывает в m->currentTeethVertices значение m->rigLogicFitting->CurrentVertices(/*meshId=*/1)
1117   Записывает в m->currentEyeLeftVertices значение m->rigLogicFitting->CurrentVertices(/*meshId=*/3)
1118   Записывает в m->currentEyeRightVertices значение m->rigLogicFitting->CurrentVertices(/*meshId=*/4)
1120   Вызывает memcpy(OutStackedToScanTransforms, m->currentToScanTransforms.data(), int32_t(m->frameData.size()) * int32_t(16) * sizeof(float))
1126   Вызывает memcpy(OutStackedToScanScales, m->currentToScanScales.data(), int32_t(m->frameData.size()) * sizeof(float))
1131   Вызывает memcpy(OutVertexPositions, m->currentFaceVertices.data(), int32_t(m->currentFaceVertices.cols() * m->currentFaceVertices.rows()) * sizeof(float))
1136   Возвращает true
1138   Обработчик исключения — catch (const std::exception& e)
1140     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit rig logic: {}", e.what())
```

<a id="sym-496151"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitPcaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1144 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitPcaRig(dna::Reader * InDnaStream,float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,const float * OptionalInNeutralVertexPositions,int32_t numIters,const std::string & InDebugDataDirectory)
```

AST с фрагментами · строки 1144–1251

```
1152 Защищённый блок — try
1154   Операция — TITAN_RESET_ERROR
1155   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
1156   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1157   Вызывает TITAN_CHECK_OR_RETURN(m->pcaRigFitting, false, "pca rig fitting has not been initialized")
1158   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
1159   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1160   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1163   Вызывает m->pcaRigFitting->LoadRig(InDnaStream)
1166   Записывает в m->currentToScanTransforms значение m->pcaRigFitting->RegisterPcaRig(m->currentToScanTransforms, m->masks[FittingMaskType::NONRIGID], VertexWeights<float>(), /*iter=*/numIters)
1168   Объявляет — auto neutralVertices = m->currentFaceVertices;
1170   Если (OptionalInNeutralVertexPositions)
1172     Записывает в neutralVertices значение Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)OptionalInNeutralVertexPositions, 3, m->faceTopology.NumVertices()) .template cast<float>()
1178     Объявляет — std::vector<int> pointsToInclude = m->masks[FittingMaskType::STABILIZATION].NonzeroVertices();
1179     Объявляет — const auto exprVertices = m->pcaRigFitting->CurrentVertices(/*meshId=*/0);
1181     Объявляет — Eigen::Matrix3Xf src = Eigen::Matrix3Xf::Zero(3, pointsToInclude.size());
1182     Объявляет — Eigen::Matrix3Xf tgt = Eigen::Matrix3Xf::Zero(3, pointsToInclude.size());
1184     Цикл — for (size_t i = 0; i < pointsToInclude.size(); ++i)
1186       Записывает в tgt.col(i) значение neutralVertices.col(pointsToInclude[i])
1187       Записывает в src.col(i) значение exprVertices.col(pointsToInclude[i])
1190     Объявляет — const auto affRes = Procrustes<float, 3>::AlignRigid(src, tgt);
1191     Цикл — for (size_t i = 0; i < m->currentToScanTransforms.size(); ++i)
1193       Записывает в m->currentToScanTransforms[i] значение m->currentToScanTransforms[i] * affRes.Inverse()
1197     Вызывает m->pcaRigFitting->PcaRigFittingRegistrationConfiguration()["optimizePose"].Set(false)
1198     Записывает в m->currentToScanTransforms значение m->pcaRigFitting->RegisterPcaRig(m->currentToScanTransforms, m->masks[FittingMaskType::NONRIGID], VertexWeights<float>(), /*iter=*/numIters)
1202   Записывает в m->currentFaceVertices значение m->pcaRigFitting->CurrentVertices(/*meshId=*/0)
1203   Записывает в m->currentTeethVertices значение m->pcaRigFitting->CurrentVertices(/*meshId=*/1)
1204   Записывает в m->currentEyeLeftVertices значение m->pcaRigFitting->CurrentVertices(/*meshId=*/2)
1205   Записывает в m->currentEyeRightVertices значение m->pcaRigFitting->CurrentVertices(/*meshId=*/3)
1208   Вызывает memcpy(OutStackedToScanTransforms, m->currentToScanTransforms.data(), int32_t(m->frameData.size()) * int32_t(16) * sizeof(float))
1212   Вызывает memcpy(OutStackedToScanScales, m->currentToScanScales.data(), int32_t(m->frameData.size()) * sizeof(float))
1216   Вызывает memcpy(OutVertexPositions, m->currentFaceVertices.data(), int32_t(m->currentFaceVertices.cols() * m->currentFaceVertices.rows()) * sizeof(float))
1221   Если (!InDebugDataDirectory.empty())
1223     Объявляет — std::filesystem::path headMeshFittedObjPath = InDebugDataDirectory;
1224     Обновляет headMeshFittedObjPath операцией /= с "face_fitted.obj"
1225     Вызывает m->faceTopology.SetVertices(m->currentFaceVertices)
1226     Объявляет — ObjFileWriter<float> writer;
1227     Вызывает writer.writeObj(m->faceTopology, headMeshFittedObjPath.string())
1229     Объявляет — std::filesystem::path headMeshNeutralObjPath = InDebugDataDirectory;
1230     Обновляет headMeshNeutralObjPath операцией /= с "face_neutral.obj"
1231     Вызывает m->faceTopology.SetVertices(neutralVertices)
1232     Вызывает writer.writeObj(m->faceTopology, headMeshNeutralObjPath.string())
1234     Объявляет — std::filesystem::path pcaRigPath(InDebugDataDirectory);
1235     Обновляет pcaRigPath операцией /= с "pca_rig.dna"
1236     Объявляет — pma::ScopedPtr<dna::FileStream> outputStream = pma::makeScoped<dna::FileStream>(pcaRigPath.string().c_str(), dna::FileStream::AccessMode::Write, dna::FileStream::OpenMode::Binary);
1239     Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> pcaRigWriter = pma::makeScoped<dna::BinaryStreamWriter>(outputStream.get());
1240     Вызывает m->pcaRigFitting->SaveRig(pcaRigWriter.operator->())
1241     Вызывает pcaRigWriter->write()
1245   Возвращает true
1247   Обработчик исключения — catch (const std::exception& e)
1249     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit rig logic: {}", e.what())
```

<a id="sym-496152"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CheckPcaModelFromDnaRigConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1253 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CheckPcaModelFromDnaRigConfig(const char * InConfigurationFileOrJson,dna::Reader * InDnaStream)
```

AST · строки 1253–1274

```
1255 Защищённый блок — try
1257   Операция — TITAN_RESET_ERROR
1258   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
1259   Вызывает TITAN_CHECK_OR_RETURN(InConfigurationFileOrJson, false, "config file not valid")
1260   Объявляет — pma::PolyAllocator<rt::PCARigCreator> polyAllocator{ MEM_RESOURCE };
1262   Объявляет — std::shared_ptr<Rig<float>> dnaRig = std::allocate_shared<Rig<float>>(polyAllocator);
1263   Вызывает dnaRig->LoadRig(InDnaStream)
1264   Объявляет — std::shared_ptr<rt::PCARigCreator> pcaRigCreator = std::allocate_shared<rt::PCARigCreator>(polyAllocator, dnaRig);
1266   Вызывает TITAN_CHECK_OR_RETURN(pcaRigCreator->LoadConfig(InConfigurationFileOrJson), false, "failed to load pca to dna configuration")
1268   Возвращает true
1270   Обработчик исключения — catch (const std::exception& e)
1272     Вызывает TITAN_HANDLE_EXCEPTION("PCA model from DNA rig config is not valid: {}", e.what())
```

<a id="sym-496153"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CalculatePcaModelFromDnaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1277 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CalculatePcaModelFromDnaRig(const char * InConfigurationFileOrJson,dna::Reader * InDnaStream,dna::Writer * OutDnaStream,const std::string & InDebugDataDirectory)
```

AST · строки 1277–1313

```
1282 Защищённый блок — try
1284   Операция — TITAN_RESET_ERROR
1285   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
1286   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
1287   Вызывает TITAN_CHECK_OR_RETURN(InConfigurationFileOrJson, false, "config file not valid")
1288   Объявляет — pma::PolyAllocator<rt::PCARigCreator> polyAllocator { MEM_RESOURCE };
1290   Объявляет — std::shared_ptr<Rig<float>> dnaRig = std::allocate_shared<Rig<float>>(polyAllocator);
1291   Вызывает dnaRig->LoadRig(InDnaStream)
1292   Объявляет — std::shared_ptr<rt::PCARigCreator> pcaRigCreator = std::allocate_shared<rt::PCARigCreator>(polyAllocator, dnaRig);
1294   Вызывает TITAN_CHECK_OR_RETURN(pcaRigCreator->LoadConfig(InConfigurationFileOrJson), false, "failed to load pca to dna configuration")
1295   Вызывает TITAN_CHECK_OR_RETURN(pcaRigCreator->Create(), false, "failed to create pca from dna")
1297   Вызывает pcaRigCreator->GetPCARig().SaveAsDNA(OutDnaStream)
1299   Если (!InDebugDataDirectory.empty())
1302     Объявляет — std::filesystem::path pcaRigPath(InDebugDataDirectory);
1303     Обновляет pcaRigPath операцией /= с "pca_rig.dna"
1304     Вызывает pcaRigCreator->GetPCARig().SaveAsDNA(pcaRigPath.string())
1307   Возвращает true
1309   Обработчик исключения — catch (const std::exception& e)
1311     Вызывает TITAN_HANDLE_EXCEPTION("failure to create pca dna: {}", e.what())
```

<a id="sym-496154"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::UpdateTeethSource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1315 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::UpdateTeethSource(const float * InVertexPositions)
```

AST · строки 1315–1341

```
1317 Защищённый блок — try
1319   Операция — TITAN_RESET_ERROR
1320   Вызывает TITAN_CHECK_OR_RETURN(m->teethFitting, false, "teeth fitting has not been initialized")
1321   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1322   Вызывает TITAN_CHECK_OR_RETURN(m->cameras.GetCameras().size() >= 1, false, "at least one camera have to be set")
1323   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1325   Объявляет — Eigen::Matrix3Xf verticesMap = Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InVertexPositions, 3, m->teethTopology.NumVertices()) .template cast<float>();
1331   Вызывает m->teethTopology.SetVertices(verticesMap)
1332   Вызывает m->teethTopology.CalculateVertexNormals()
1333   Вызывает m->teethFitting->SetSourceMesh(m->teethTopology)
1335   Возвращает true
1337   Обработчик исключения — catch (const std::exception& e)
1339     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit teeth: {}", e.what())
```

<a id="sym-496155"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::UpdateHeadSource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1343 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::UpdateHeadSource(const float * InVertexPositions)
```

AST · строки 1343–1369

```
1345 Защищённый блок — try
1347   Операция — TITAN_RESET_ERROR
1348   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1349   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1350   Вызывает TITAN_CHECK_OR_RETURN(m->cameras.GetCameras().size() >= 1, false, "at least one camera have to be set")
1351   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1353   Объявляет — Eigen::Matrix3Xf verticesMap = Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InVertexPositions, 3, m->faceTopology.NumVertices()).template cast<float>();
1358   Вызывает m->faceTopology.SetVertices(verticesMap)
1359   Вызывает m->faceTopology.CalculateVertexNormals()
1360   Вызывает m->faceFitting->SetSourceMesh(m->faceTopology)
1361   Вызывает m->UpdateCurrentVerticesState()
1363   Возвращает true
1365   Обработчик исключения — catch (const std::exception& e)
1367     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit face: {}", e.what())
```

<a id="sym-496156"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CalcTeethDepthDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1371 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CalcTeethDepthDelta(float InDeltaDistanceFromCamera,float & OutDx,float & OutDy,float & OutDz)
```

AST · строки 1371–1403

```
1373 Защищённый блок — try
1375   Операция — TITAN_RESET_ERROR
1376   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1377   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1378   Вызывает TITAN_CHECK_OR_RETURN(m->cameras.GetCameras().size() >= 1, false, "at least one camera have to be set")
1379   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1381   Вызывает TITAN_CHECK_OR_RETURN(m->currentTeethVertices.cols() == m->teethTopology.NumVertices(), false, "teeth fitting has not been performed")
1384   Объявляет — Eigen::Vector3f teethMeanWorld = m->currentToScanScales[0] * m->currentToScanTransforms[0].Transform(m->teethMean);
1385   Объявляет — Eigen::Vector3f cameraRayDeltaWorld = teethMeanWorld - m->cameras.GetCameras().begin()->second.Origin();
1386   Вызывает cameraRayDeltaWorld.normalize()
1387   Обновляет cameraRayDeltaWorld операцией *= с InDeltaDistanceFromCamera
1388   Объявляет — Eigen::Vector3f teethMeanPlusDeltaWorld = teethMeanWorld + cameraRayDeltaWorld;
1391   Объявляет — Eigen::Vector3f teethMeanPlusDeltaHead = m->currentToScanTransforms[0].Inverse().Transform(teethMeanPlusDeltaWorld / m->currentToScanScales[0]);
1392   Объявляет — Eigen::Vector3f teethDeltaHead = teethMeanPlusDeltaHead - m->teethMean;
1393   Записывает в OutDx значение teethDeltaHead.x()
1394   Записывает в OutDy значение teethDeltaHead.y()
1395   Записывает в OutDz значение teethDeltaHead.z()
1397   Возвращает true
1399   Обработчик исключения — catch (const std::exception& e)
1401     Вызывает TITAN_HANDLE_EXCEPTION("failure to calculate teeth depth delta: {}", e.what())
```

<a id="sym-496157"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1405 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitTeeth(float * OutVertexPositions,int32_t numIters,const std::string & InDebugDataDirectory)
```

AST · строки 1405–1471

```
1407 Защищённый блок — try
1409   Операция — TITAN_RESET_ERROR
1410   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1411   Вызывает TITAN_CHECK_OR_RETURN(m->teethFitting, false, "teeth fitting has not been initialized")
1412   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1413   Вызывает TITAN_CHECK_OR_RETURN(m->cameras.GetCameras().size() >= 1, false, "at least one camera have to be set")
1414   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1416   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
1418   Объявляет — std::vector<VertexWeights<float>> teethVertexWeights(m->currentToScanTransforms.size(), m->masks[FittingMaskType::TEETH]);
1420   Если (!m->teethFittingInitialized)
1422     Вызывает m->fittingInitializer->SetToScanTransforms(m->currentToScanTransforms)
1423     Объявляет — bool initTeethSuccess = m->fittingInitializer->InitializeTeeth(m->teethToHead, m->teethFitting->CurrentMeshLandmarks(), /*frame=*/0);
1426     Вызывает TITAN_CHECK_OR_RETURN(initTeethSuccess, false, "failed to initialize teeth fitting")
1427     Записывает в m->teethFittingInitialized значение true
1432   Записывает в m->teethToHead значение m->teethFitting->RegisterNonRigidAsset(m->currentToScanTransforms, m->teethToHead, teethVertexWeights, numIters)
1438   Записывает в m->currentTeethVertices значение m->teethToHead.Transform(m->teethFitting->CurrentDeformedVertices())
1441   Записывает в m->teethMean значение Eigen::Vector3f::Zero()
1443   Цикл — for (int i = 0; i < m->teethTopology.NumVertices(); i++)
1445     Обновляет m->teethMean операцией += с m->currentTeethVertices.col(i)
1447   Обновляет m->teethMean операцией /= с static_cast<float>(m->teethTopology.NumVertices())
1450   Вызывает memcpy(OutVertexPositions, m->currentTeethVertices.data(), int32_t(m->currentTeethVertices.cols() * m->currentTeethVertices.rows()) * sizeof(float))
1456   Если (!InDebugDataDirectory.empty())
1458     Объявляет — std::filesystem::path teethMeshObjPath = InDebugDataDirectory;
1459     Обновляет teethMeshObjPath операцией /= с "teeth_conformed.obj"
1460     Вызывает m->teethTopology.SetVertices(m->currentTeethVertices)
1461     Объявляет — ObjFileWriter<float> writer;
1462     Вызывает writer.writeObj(m->teethTopology, teethMeshObjPath.string())
1465   Возвращает true
1467   Обработчик исключения — catch (const std::exception& e)
1469     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit teeth: {}", e.what())
```

<a id="sym-496158"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitEyes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1473 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitEyes(float * OutLeftEyeVertexPositions,float * OutRightEyeVertexPositions,bool InSetInterfaceForFaceFitting,int32_t InNumIters,const bool InAutoMode,const std::string & InDebugDataDirectory)
```

AST · строки 1473–1582

```
1480 Защищённый блок — try
1482   Операция — TITAN_RESET_ERROR
1483   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1484   Вызывает TITAN_CHECK_OR_RETURN(m->leftEyeFitting, false, "eyes fitting has not been initialized")
1485   Вызывает TITAN_CHECK_OR_RETURN(m->rightEyeFitting, false, "eyes fitting has not been initialized")
1486   Вызывает TITAN_CHECK_OR_RETURN(!m->frameData.empty(), false, "frame data is empty")
1487   Вызывает TITAN_CHECK_OR_RETURN(m->cameras.GetCameras().size() >= 1, false, "at least one camera have to be set")
1488   Вызывает TITAN_CHECK_OR_RETURN(m->dataType == InputDataType::DEPTHS || m->dataType == InputDataType::SCAN, false, "no input data set")
1490   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
1492   Объявляет — const int firstFrame = 0;
1494   Объявляет — std::vector<VertexWeights<float>> eyeVertexWeights(m->currentToScanTransforms.size(), m->masks[FittingMaskType::EYE]);
1495   Объявляет — std::vector<Affine<float, 3, 3>> leftEye2Scan(m->currentToScanTransforms.size());
1496   Объявляет — std::vector<Affine<float, 3, 3>> rightEye2Scan(m->currentToScanTransforms.size());
1498   Если (!m->eyeFittingInitialized)
1500     Вызывает m->fittingInitializer->SetToScanTransforms(m->currentToScanTransforms)
1501     Объявляет — bool initEyesSuccess = m->fittingInitializer->InitializeEyes(m->eyeLeftToHead, m->eyeRightToHead, m->leftEyeFitting->CurrentMeshCurves(), m->rightEyeFitting->CurrentMeshCurves(), /*frame=*/0);
1506     Вызывает TITAN_CHECK_OR_RETURN(initEyesSuccess, false, "failed to initialize eyes fitting")
1507     Записывает в m->eyeFittingInitialized значение true
1510   Цикл — for (int i = 0; i < int(m->currentToScanTransforms.size()); ++i)
1512     Записывает в leftEye2Scan[i] значение m->currentToScanTransforms[i] * m->eyeLeftToHead
1513     Записывает в rightEye2Scan[i] значение m->currentToScanTransforms[i] * m->eyeRightToHead
1517   Если (InAutoMode)
1519     Перебор — for (float modelRegularization : { 10.0f, 1.0f, 0.1f })
1521       Вызывает m->leftEyeFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(modelRegularization)
1522       Вызывает m->rightEyeFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(modelRegularization)
1523       Записывает в leftEye2Scan значение m->leftEyeFitting->RegisterNonRigid(leftEye2Scan, eyeVertexWeights, InNumIters)
1526       Записывает в rightEye2Scan значение m->rightEyeFitting->RegisterNonRigid(rightEye2Scan, eyeVertexWeights, InNumIters)
1531   Иначе
1533     Записывает в leftEye2Scan значение m->leftEyeFitting->RegisterNonRigid(leftEye2Scan, eyeVertexWeights, InNumIters)
1536     Записывает в rightEye2Scan значение m->rightEyeFitting->RegisterNonRigid(rightEye2Scan, eyeVertexWeights, InNumIters)
1542   Записывает в m->eyeLeftToHead значение m->currentToScanTransforms[firstFrame].Inverse() * leftEye2Scan[firstFrame]
1543   Записывает в m->eyeRightToHead значение m->currentToScanTransforms[firstFrame].Inverse() * rightEye2Scan[firstFrame]
1544   Записывает в m->currentEyeLeftVertices значение m->eyeLeftToHead.Transform(m->leftEyeFitting->CurrentDeformedVertices())
1545   Записывает в m->currentEyeRightVertices значение m->eyeRightToHead.Transform(m->rightEyeFitting->CurrentDeformedVertices())
1547   Если (InSetInterfaceForFaceFitting)
1549     Вызывает m->faceFitting->SetupEyeballConstraint(m->currentEyeLeftVertices, m->currentEyeRightVertices)
1552   Вызывает memcpy(OutLeftEyeVertexPositions, m->currentEyeLeftVertices.data(), int32_t(m->currentEyeLeftVertices.cols() * m->currentEyeLeftVertices.rows()) * sizeof(float))
1557   Вызывает memcpy(OutRightEyeVertexPositions, m->currentEyeRightVertices.data(), int32_t(m->currentEyeRightVertices.cols() * m->currentEyeRightVertices.rows()) * sizeof(float))
1562   Если (!InDebugDataDirectory.empty())
1564     Объявляет — std::filesystem::path eyeMeshObjPath = InDebugDataDirectory;
1565     Обновляет eyeMeshObjPath операцией /= с "left_eye_conformed.obj"
1566     Вызывает m->eyeTopology.SetVertices(m->currentEyeLeftVertices)
1567     Объявляет — ObjFileWriter<float> writer;
1568     Вызывает writer.writeObj(m->eyeTopology, eyeMeshObjPath.string())
1569     Записывает в eyeMeshObjPath значение InDebugDataDirectory
1570     Обновляет eyeMeshObjPath операцией /= с "right_eye_conformed.obj"
1571     Вызывает m->eyeTopology.SetVertices(m->currentEyeRightVertices)
1572     Вызывает writer.writeObj(m->eyeTopology, eyeMeshObjPath.string())
1576   Возвращает true
1578   Обработчик исключения — catch (const std::exception& e)
1580     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit eyes: {}", e.what())
```

<a id="sym-496159"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetIdentityModelType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1584 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetIdentityModelType(IdentityModelType & identityType)
```

AST · строки 1584–1599

```
1586 Защищённый блок — try
1588   Операция — TITAN_RESET_ERROR
1589   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1591   Записывает в m->identityModelType значение identityType
1593   Возвращает true
1595   Обработчик исключения — catch (const std::exception& e)
1597     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit eyes: {}", e.what())
```

<a id="sym-496160"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1601 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingState(float * OutStackedToScanTransforms,float * OutStackedToScanScales,float * OutFaceMeshVertices,float * OutTeethMeshVertices,float * OutLeftEyeMeshVertices,float * OutRightEyeMeshVertices)
```

AST · строки 1601–1649

```
1608 Защищённый блок — try
1610   Операция — TITAN_RESET_ERROR
1611   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1612   Вызывает TITAN_CHECK_OR_RETURN(m->leftEyeFitting, false, "eyes fitting has not been initialized")
1613   Вызывает TITAN_CHECK_OR_RETURN(m->rightEyeFitting, false, "eyes fitting has not been initialized")
1614   Вызывает TITAN_CHECK_OR_RETURN(m->currentFaceVertices.size() > 0, false, "no state set for head vertices")
1615   Вызывает TITAN_CHECK_OR_RETURN(m->currentTeethVertices.size() > 0, false, "no state set for teeth vertices")
1616   Вызывает TITAN_CHECK_OR_RETURN(m->currentEyeLeftVertices.size() > 0, false, "no state set for eye left vertices")
1617   Вызывает TITAN_CHECK_OR_RETURN(m->currentEyeRightVertices.size() > 0, false, "no state set for eye right vertices")
1619   Вызывает memcpy(OutStackedToScanTransforms, m->currentToScanTransforms.data(), int32_t(m->frameData.size()) * int32_t(16) * sizeof(float))
1623   Вызывает memcpy(OutStackedToScanScales, m->currentToScanScales.data(), int32_t(m->frameData.size()) * sizeof(float))
1627   Вызывает memcpy(OutFaceMeshVertices, m->currentFaceVertices.data(), int32_t(m->currentFaceVertices.cols() * m->currentFaceVertices.rows()) * sizeof(float))
1631   Вызывает memcpy(OutTeethMeshVertices, m->currentTeethVertices.data(), int32_t(m->currentTeethVertices.cols() * m->currentTeethVertices.rows()) * sizeof(float))
1635   Вызывает memcpy(OutLeftEyeMeshVertices, m->currentEyeLeftVertices.data(), int32_t(m->currentEyeLeftVertices.cols() * m->currentEyeLeftVertices.rows()) * sizeof(float))
1639   Вызывает memcpy(OutRightEyeMeshVertices, m->currentEyeRightVertices.data(), int32_t(m->currentEyeRightVertices.cols() * m->currentEyeRightVertices.rows()) * sizeof(float))
1643   Возвращает true
1645   Обработчик исключения — catch (const std::exception& e)
1647     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit eyes: {}", e.what())
```

<a id="sym-496161"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GenerateBrowMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1651 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GenerateBrowMeshLandmarks(const std::string & InCameraName,std::string & OutJsonStream,float & OutFractionLandmarksInBrowRegion,bool concatenate) const
```

AST · строки 1651–1684

```
1653 Защищённый блок — try
1655   Операция — TITAN_RESET_ERROR
1656   Вызывает TITAN_CHECK_OR_RETURN(m->CollectFittingData(), false, "face fitting data has not been collected")
1657   Вызывает m->browLandmarksGenerator->SetLandmarks(Extract2DLandmarksForCamera(m->frameData[0], m->cameras, InCameraName))
1659   Вызывает OutJsonStream.clear()
1661   Объявляет — const auto headMeshLandmarks = m->browLandmarksGenerator->Generate(m->faceFitting->CurrentDeformedVertices(), m->currentToScanTransforms[0], m->currentToScanScales[0], OutFractionLandmarksInBrowRegion, concatenate);
1667   Объявляет — std::string localStream = "{}";
1668   Записывает в localStream значение headMeshLandmarks.SerializeJson(localStream, "head_lod0_mesh")
1669   Если (concatenate)
1671     Записывает в localStream значение m->meshLandmarks["teeth"].SerializeJson(localStream, "teeth_lod0_mesh")
1672     Записывает в localStream значение m->meshLandmarks["eye_left"].SerializeJson(localStream, "eyeLeft_lod0_mesh")
1673     Записывает в localStream значение m->meshLandmarks["eye_right"].SerializeJson(localStream, "eyeRight_lod0_mesh")
1676   Записывает в OutJsonStream значение localStream
1678   Возвращает true
1680   Обработчик исключения — catch (const std::exception& e)
1682     Вызывает TITAN_HANDLE_EXCEPTION("failure to generate brow landmarks: {}", e.what())
```

<a id="sym-496162"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::LoadFittingConfigurations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1686 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::LoadFittingConfigurations(const std::string & InJsonString)
```

AST · строки 1686–1761

```
1688 Защищённый блок — try
1690   Операция — TITAN_RESET_ERROR
1691   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1692   Вызывает TITAN_CHECK_OR_RETURN(m->teethFitting, false, "teeth fitting has not been initialized")
1693   Вызывает TITAN_CHECK_OR_RETURN(m->leftEyeFitting, false, "left eye fitting has not been initialized")
1694   Вызывает TITAN_CHECK_OR_RETURN(m->rightEyeFitting, false, "right eye fitting has not been initialized")
1695   Вызывает TITAN_CHECK_OR_RETURN(m->rigLogicFitting, false, "riglogic fitting has not been initialized")
1696   Вызывает TITAN_CHECK_OR_RETURN(m->pcaRigFitting, false, "pca rig fitting has not been initialized")
1698   Объявляет — TITAN_NAMESPACE::JsonElement jsonConfig = TITAN_NAMESPACE::ReadJson(InJsonString);
1699   Объявляет — std::vector<Configuration*> allConfigs = { &m->faceFitting->ModelRegistrationConfiguration(), &m->faceFitting->FineRegistrationConfiguration(), &m->faceFitting->RigidRegistrationConfiguration(), &m->rigLogicFitting->RigLogicRegistrationConfiguration(), &m->teethFitting->RigidRegistrationConfiguration(), &m->teethFitting->ModelRegistrationConfiguration(), &m->teethFitting->FineRegistrationConfiguration(), &m->leftEyeFitting->RigidRegistrationConfiguration(), &m->leftEyeFitting->ModelRegistrationConfiguration(), &m->leftEyeFitting->FineRegistrationConfiguration(), &m->rightEyeFitting->RigidRegistrationConfiguration(), &m->rightEyeFitting->ModelRegistrationConfiguration(), &m->rightEyeFitting->FineRegistrationConfiguration(), &m->pcaRigFitting->PcaRigFittingRegistrationConfiguration() };
1715   Если (jsonConfig.Contains("landmark and curve weights"))
1717     Записывает в m->landmarkAndCurveWeights значение jsonConfig["landmark and curve weights"].Get<std::map<std::string, float>>()
1718     Вызывает m->faceFitting->SetGlobalUserDefinedLandmarkAndCurveWeights(m->landmarkAndCurveWeights)
1720   Иначе
1722     Вызывает LOG_WARNING("configuration is missing the landmark and curve weights")
1725   Если (jsonConfig.Contains("face fitting configuration"))
1727     Цикл — for (size_t i = 0; i < allConfigs.size(); ++i)
1729       Объявляет — std::vector<std::string> unspecifiedKeys;
1730       Объявляет — std::vector<std::string> unknownKeys;
1732       Если (jsonConfig["face fitting configuration"].Contains(allConfigs[i]->Name()))
1734         Вызывает allConfigs[i]->FromJson(jsonConfig["face fitting configuration"][allConfigs[i]->Name()], unspecifiedKeys, unknownKeys)
1735         Перебор — for (const std::string& key : unspecifiedKeys)
1737           Вызывает LOG_WARNING("config is not specifying {}", key)
1739         Перебор — for (const std::string& key : unknownKeys)
1741           Вызывает LOG_WARNING("config contains unknown key {}", key)
1744       Иначе
1746         Вызывает LOG_WARNING("Face fitting configuration does not contain {}", allConfigs[i]->Name())
1750   Иначе
1752     Вызывает LOG_WARNING("configuration {} is missing the optimization parameters", InJsonString)
1755   Возвращает true
1757   Обработчик исключения — catch (const std::exception& e)
1759     Вызывает TITAN_HANDLE_EXCEPTION("failure to generate brow landmarks: {}", e.what())
```

<a id="sym-496163"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SaveFittingConfigurations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1763 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SaveFittingConfigurations(std::string & OutJsonString) const
```

AST · строки 1763–1802

```
1765 Защищённый блок — try
1767   Операция — TITAN_RESET_ERROR
1768   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1769   Вызывает TITAN_CHECK_OR_RETURN(m->teethFitting, false, "teeth fitting has not been initialized")
1770   Вызывает TITAN_CHECK_OR_RETURN(m->leftEyeFitting, false, "left eye fitting has not been initialized")
1771   Вызывает TITAN_CHECK_OR_RETURN(m->rightEyeFitting, false, "right eye fitting has not been initialized")
1772   Вызывает TITAN_CHECK_OR_RETURN(m->rigLogicFitting, false, "riglogic fitting has not been initialized")
1773   Вызывает TITAN_CHECK_OR_RETURN(m->pcaRigFitting, false, "pca rig fitting has not been initialized")
1775   Объявляет — std::vector<Configuration*> allConfigs = { &m->faceFitting->ModelRegistrationConfiguration(), &m->faceFitting->FineRegistrationConfiguration(), &m->faceFitting->RigidRegistrationConfiguration(), &m->rigLogicFitting->RigLogicRegistrationConfiguration(), &m->teethFitting->RigidRegistrationConfiguration(), &m->teethFitting->ModelRegistrationConfiguration(), &m->teethFitting->FineRegistrationConfiguration(), &m->pcaRigFitting->PcaRigFittingRegistrationConfiguration() };
1785   Объявляет — TITAN_NAMESPACE::JsonElement globalConfigs(TITAN_NAMESPACE::JsonElement::JsonType::Object);
1786   Объявляет — TITAN_NAMESPACE::JsonElement solverConfigs(TITAN_NAMESPACE::JsonElement::JsonType::Object);
1788   Вызывает globalConfigs.Insert("landmark and curve weights", TITAN_NAMESPACE::JsonElement(m->landmarkAndCurveWeights))
1789   Цикл — for (size_t i = 0; i < allConfigs.size(); ++i)
1791     Вызывает solverConfigs.Insert(allConfigs[i]->Name(), allConfigs[i]->ToJson())
1793   Вызывает globalConfigs.Insert("face fitting configuration", std::move(solverConfigs))
1794   Записывает в OutJsonString значение TITAN_NAMESPACE::WriteJson(globalConfigs, 1)
1796   Возвращает true
1798   Обработчик исключения — catch (const std::exception& e)
1800     Вызывает TITAN_HANDLE_EXCEPTION("failure to generate brow landmarks: {}", e.what())
```

<a id="sym-496164"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetModelRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1805 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetModelRegularization() const
```

AST · строки 1805–1808

```
1807 Возвращает m->faceFitting->ModelRegistrationConfiguration()["modelRegularization"].template Value<float>()
```

<a id="sym-496165"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexOffsetRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1810 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexOffsetRegularization() const
```

AST · строки 1810–1813

```
1812 Возвращает m->faceFitting->FineRegistrationConfiguration()["vertexOffsetRegularization"].template Value<float>()
```

<a id="sym-496166"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexLaplacianRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1815 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexLaplacianRegularization() const
```

AST · строки 1815–1818

```
1817 Возвращает m->faceFitting->FineRegistrationConfiguration()["vertexLaplacian"].template Value<float>()
```

<a id="sym-496167"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1820 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetMinimumDistanceThreshold() const
```

AST · строки 1820–1823

```
1822 Возвращает m->faceFitting->ModelRegistrationConfiguration()["minimumDistanceThreshold"].template Value<float>()
```

<a id="sym-496168"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetUseMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1825 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetUseMinimumDistanceThreshold() const
```

AST · строки 1825–1828

```
1827 Возвращает m->faceFitting->ModelRegistrationConfiguration()["useDistanceThreshold"].template Value<bool>()
```

<a id="sym-496169"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetAutoMultiViewLandmarkMasking

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1830 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetAutoMultiViewLandmarkMasking() const
```

AST · строки 1830–1833

```
1832 Возвращает m->multiViewLandmarkMasking
```

<a id="sym-496170"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1835 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetLandmarksWeight() const
```

AST · строки 1835–1838

```
1837 Возвращает m->faceFitting->ModelRegistrationConfiguration()["landmarksWeight"].template Value<float>()
```

<a id="sym-496171"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1840 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsLandmarksWeight() const
```

AST · строки 1840–1843

```
1842 Возвращает m->faceFitting->ModelRegistrationConfiguration()["innerLipWeight"].template Value<float>()
```

<a id="sym-496172"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsCollisionWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1845 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsCollisionWeight() const
```

AST · строки 1845–1848

```
1847 Возвращает m->faceFitting->FineRegistrationConfiguration()["collisionWeight"].template Value<float>()
```

<a id="sym-496173"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetRigLogicL1RegularizationWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1850 · function

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetRigLogicL1RegularizationWeight() const
```

AST · строки 1850–1853

```
1852 Возвращает m->rigLogicFitting->RigLogicRegistrationConfiguration()["l1regularization"].template Value<float>()
```

<a id="sym-496174"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetModelRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1856 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetModelRegularization(float regularization)
```

AST · строки 1856–1862

```
1858 Вызывает m->faceFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(regularization)
1859 Вызывает m->teethFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(regularization)
1860 Вызывает m->leftEyeFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(regularization)
1861 Вызывает m->rightEyeFitting->ModelRegistrationConfiguration()["modelRegularization"].Set(regularization)
```

<a id="sym-496175"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexOffsetRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1864 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexOffsetRegularization(float regularization)
```

AST · строки 1864–1868

```
1866 Вызывает m->faceFitting->FineRegistrationConfiguration()["vertexOffsetRegularization"].Set(regularization)
1867 Вызывает m->teethFitting->FineRegistrationConfiguration()["vertexOffsetRegularization"].Set(regularization)
```

<a id="sym-496176"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexLaplacianRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1870 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexLaplacianRegularization(float regularization)
```

AST · строки 1870–1874

```
1872 Вызывает m->faceFitting->FineRegistrationConfiguration()["vertexLaplacian"].Set(regularization)
1873 Вызывает m->teethFitting->FineRegistrationConfiguration()["vertexLaplacian"].Set(regularization)
```

<a id="sym-496177"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1876 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetMinimumDistanceThreshold(float threshold)
```

AST · строки 1876–1892

```
1878 Вызывает m->faceFitting->ModelRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1879 Вызывает m->faceFitting->FineRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1880 Вызывает m->faceFitting->RigidRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1881 Вызывает m->rigLogicFitting->RigLogicRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1882 Вызывает m->pcaRigFitting->PcaRigFittingRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1883 Вызывает m->teethFitting->ModelRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1884 Вызывает m->teethFitting->RigidRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1885 Вызывает m->teethFitting->FineRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1886 Вызывает m->leftEyeFitting->ModelRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1887 Вызывает m->leftEyeFitting->RigidRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1888 Вызывает m->leftEyeFitting->FineRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1889 Вызывает m->rightEyeFitting->ModelRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1890 Вызывает m->rightEyeFitting->RigidRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
1891 Вызывает m->rightEyeFitting->FineRegistrationConfiguration()["minimumDistanceThreshold"].Set(threshold)
```

<a id="sym-496178"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetUseMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1894 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetUseMinimumDistanceThreshold(bool useThreshold)
```

AST · строки 1894–1910

```
1896 Вызывает m->faceFitting->ModelRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1897 Вызывает m->faceFitting->FineRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1898 Вызывает m->faceFitting->RigidRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1899 Вызывает m->rigLogicFitting->RigLogicRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1900 Вызывает m->pcaRigFitting->PcaRigFittingRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1901 Вызывает m->teethFitting->ModelRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1902 Вызывает m->teethFitting->RigidRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1903 Вызывает m->teethFitting->FineRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1904 Вызывает m->leftEyeFitting->ModelRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1905 Вызывает m->leftEyeFitting->RigidRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1906 Вызывает m->leftEyeFitting->FineRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1907 Вызывает m->rightEyeFitting->ModelRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1908 Вызывает m->rightEyeFitting->RigidRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
1909 Вызывает m->rightEyeFitting->FineRegistrationConfiguration()["useDistanceThreshold"].Set(useThreshold)
```

<a id="sym-496179"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetAutoMultiViewLandmarkMasking

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1912 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetAutoMultiViewLandmarkMasking(bool useMultiViewLandmarkMasking)
```

AST · строки 1912–1916

```
1914 Записывает в m->multiViewLandmarkMasking значение useMultiViewLandmarkMasking
1915 Записывает в m->fittingDataCollected значение false
```

<a id="sym-496180"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1918 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetLandmarksWeight(float weight)
```

AST · строки 1918–1934

```
1920 Вызывает m->faceFitting->ModelRegistrationConfiguration()["landmarksWeight"].Set(weight)
1921 Вызывает m->faceFitting->FineRegistrationConfiguration()["landmarksWeight"].Set(weight)
1922 Вызывает m->faceFitting->RigidRegistrationConfiguration()["landmarksWeight"].Set(weight)
1923 Вызывает m->rigLogicFitting->RigLogicRegistrationConfiguration()["landmarksWeight"].Set(weight)
1924 Вызывает m->pcaRigFitting->PcaRigFittingRegistrationConfiguration()["landmarksWeight"].Set(weight)
1925 Вызывает m->teethFitting->ModelRegistrationConfiguration()["landmarksWeight"].Set(weight)
1926 Вызывает m->teethFitting->RigidRegistrationConfiguration()["landmarksWeight"].Set(weight)
1927 Вызывает m->teethFitting->FineRegistrationConfiguration()["landmarksWeight"].Set(weight)
1928 Вызывает m->leftEyeFitting->ModelRegistrationConfiguration()["landmarksWeight"].Set(weight)
1929 Вызывает m->leftEyeFitting->RigidRegistrationConfiguration()["landmarksWeight"].Set(weight)
1930 Вызывает m->leftEyeFitting->FineRegistrationConfiguration()["landmarksWeight"].Set(weight)
1931 Вызывает m->rightEyeFitting->ModelRegistrationConfiguration()["landmarksWeight"].Set(weight)
1932 Вызывает m->rightEyeFitting->RigidRegistrationConfiguration()["landmarksWeight"].Set(weight)
1933 Вызывает m->rightEyeFitting->FineRegistrationConfiguration()["landmarksWeight"].Set(weight)
```

<a id="sym-496181"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1936 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsLandmarksWeight(float weight)
```

AST · строки 1936–1943

```
1938 Вызывает m->faceFitting->ModelRegistrationConfiguration()["innerLipWeight"].Set(weight)
1939 Вызывает m->faceFitting->FineRegistrationConfiguration()["innerLipWeight"].Set(weight)
1940 Вызывает m->faceFitting->RigidRegistrationConfiguration()["innerLipWeight"].Set(weight)
1941 Вызывает m->rigLogicFitting->RigLogicRegistrationConfiguration()["innerLipWeight"].Set(weight)
1942 Вызывает m->pcaRigFitting->PcaRigFittingRegistrationConfiguration()["innerLipWeight"].Set(weight)
```

<a id="sym-496182"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsCollisionWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1945 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsCollisionWeight(float weight)
```

AST · строки 1945–1945

```
1945 Вызывает m->faceFitting->FineRegistrationConfiguration()["collisionWeight"].Set(weight)
```

<a id="sym-496183"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetRigLogicL1RegularizationWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1947 · function

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetRigLogicL1RegularizationWeight(float weight)
```

AST · строки 1947–1949

```
1948 Вызывает m->rigLogicFitting->RigLogicRegistrationConfiguration()["l1regularization"].Set(weight)
```

<a id="sym-496184"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1951 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingMask(float * OutVertexWeights,FittingMaskType InMaskType) const
```

AST · строки 1951–1972

```
1953 Защищённый блок — try
1955   Операция — TITAN_RESET_ERROR
1956   Вызывает TITAN_CHECK_OR_RETURN(!m->masks.empty(), false, "frame data is empty")
1959   Объявляет — const auto& weights = m->masks[InMaskType].Weights();
1961   Вызывает memcpy(OutVertexWeights, weights.data(), int32_t(weights.cols() * weights.rows()) * sizeof(float))
1966   Возвращает true
1968   Обработчик исключения — catch (const std::exception& e)
1970     Вызывает TITAN_HANDLE_EXCEPTION("failure to get mask: {}", e.what())
```

<a id="sym-496185"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetFittingMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.cpp, строка 1974 · function

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetFittingMask(float * InVertexWeights,FittingMaskType InMaskType)
```

AST · строки 1974–2004

```
1976 Защищённый блок — try
1978   Операция — TITAN_RESET_ERROR
1979   Вызывает TITAN_CHECK_OR_RETURN(m->faceFitting, false, "face fitting has not been initialized")
1980   Вызывает TITAN_CHECK_OR_RETURN(m->teethFitting, false, "teeth fitting has not been initialized")
1982   Объявляет — int32_t numVertices = (int32_t)m->faceFitting->CurrentDeformedVertices().cols();
1983   Если (InMaskType == FittingMaskType::TEETH)
1985     Записывает в numVertices значение (int32_t)m->teethFitting->CurrentDeformedVertices().cols()
1987   Если (InMaskType == FittingMaskType::EYE)
1989     Записывает в numVertices значение (int32_t)m->leftEyeFitting->CurrentDeformedVertices().cols()
1992   Объявляет — Eigen::VectorXf weightsMap = Eigen::Map<const Eigen::VectorXf>( (const float*)InVertexWeights, numVertices).template cast<float>();
1996   Записывает в m->masks[InMaskType] значение VertexWeights<float>(weightsMap)
1998   Возвращает true
2000   Обработчик исключения — catch (const std::exception& e)
2002     Вызывает TITAN_HANDLE_EXCEPTION("failure to set mask: {}", e.what())
```

<a id="sym-496186"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 57 · prototype

```
TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496136)

<a id="sym-496187"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::~ActorCreationAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 58 · prototype

```
TITAN_API_NAMESPACE::ActorCreationAPI::~ActorCreationAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496137)

<a id="sym-496188"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 59 · prototype

```
TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI(ActorCreationAPI &&)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496189"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 60 · prototype

```
TITAN_API_NAMESPACE::ActorCreationAPI::ActorCreationAPI(const ActorCreationAPI &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496190"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 61 · prototype

```
ActorCreationAPI & TITAN_API_NAMESPACE::ActorCreationAPI::operator =(ActorCreationAPI &&)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496191"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 62 · prototype

```
ActorCreationAPI & TITAN_API_NAMESPACE::ActorCreationAPI::operator =(const ActorCreationAPI &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496192"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 71 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::Init(const std::string & InConfigurationDirectory)
```

[Разбор связанной реализации](symbols-0497.md#sym-496139)

Комментарий исходника

```
Initialize actor creation.
Note this way of initializing the API is now deprecated.

@param[in] InConfigurationDirectory  Directory containing a template_description.json and a dna_description.json file.
@returns True if initialization is successful, False otherwise.
```

<a id="sym-496193"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 80 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::Init(const char * InTemplateDescriptionJson,const char * InIdentityModelJson)
```

[Разбор связанной реализации](symbols-0497.md#sym-496138)

Комментарий исходника

```
Initialize actor creation.
@param[in] InTemplateDescriptionJson  the flattened template description json
@param[in] InIdentityModelJson        the flattened identity model json
@returns True if initialization is successful, False otherwise.
```

<a id="sym-496194"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 85 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0497.md#sym-496140)

Комментарий исходника

```
Set the number of processing threads for the API. Recreates the global thread pool with the specified number of threads
```

<a id="sym-496195"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetDepthInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 95 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetDepthInputData(const std::map<std::string,const std::map<std::string,FaceTrackingLandmarkData>> & InLandmarksDataPerCamera,const std::map<std::string,const float * > & InDepthMaps)
```

[Разбор связанной реализации](symbols-0497.md#sym-496143)

Комментарий исходника

```
Set the depth input data for one frame.
@param[in] InLandmarksDataPerCamera  The distorted landmarks for each camera.
@param[in] InDepthMaps Depthmap data per (depthmap) camera.
@returns True if setting the data was successful.

@warning Fails if scan data was set before.
```

<a id="sym-496196"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetScanInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 108 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetScanInputData(const std::map<std::string,const FaceTrackingLandmarkData> & In3dLandmarksData,const std::map<std::string,const std::map<std::string,FaceTrackingLandmarkData>> & In2dLandmarksData,const MeshInputData & InScanData,bool & bOutInvalidMeshTopology)
```

[Разбор связанной реализации](symbols-0497.md#sym-496144)

Комментарий исходника

```
Set the scan input data.
@param[in] In3dLandmarksData  Landmarks in 3D.
@param[in] In2dLandmarksData  The distorted landmarks per camera view.
@param[in] InScanData  Input scan data with triangles stored as numTriangles x 3 and vertices as numVertices x 3 in column major format.
@param[out] bOutInvalidMeshTopology Set to false if the mesh has a valid topology, true if all vertices on the input mesh are invalid eg due to all disconnected triangles
@returns True if setting the data was successful.

@warning Fails if depthmap data was set before.
```

<a id="sym-496197"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 120 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetCameras(const std::map<std::string,OpenCVCamera> & InCameras)
```

[Разбор связанной реализации](symbols-0497.md#sym-496142)

Комментарий исходника

```
Set up the cameras for fitting.
@param[in] InCameras  Input cameras for landmarks and depth projection.
@returns True if successful, false upon any error.
```

<a id="sym-496198"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CalculateAndUpdateScanMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 130 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CalculateAndUpdateScanMask(const std::string & InCameraName,ScanMaskType InScanMaskType)
```

[Разбор связанной реализации](symbols-0497.md#sym-496145)

Комментарий исходника

```
Set the scan mask type. Method enables specific scan mask creation for eyes fitting or global mesh mask (masking out invalid input points).
Note that when generating eyes fitting mask, landmarks are needed for calculation. This means that the landmarks
from the camera with label *InCameraName* will be used.
@param[in] InCameraName  Input camera name. Note that this camera must already be set through *SetCameras*.
@param[in] InScanMaskType  Input scan mask type. Currently supports specific eye mask and global mask.
@returns True if successful, false upon any error.
```

<a id="sym-496199"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetModelRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 136 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetModelRegularization() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496164)

Комментарий исходника

```
Get regularization for non-rigid fitting.
@returns regularization multiplier for non-rigid fitting.
```

<a id="sym-496200"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetModelRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 142 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetModelRegularization(float regularization)
```

[Разбор связанной реализации](symbols-0497.md#sym-496174)

Комментарий исходника

```
Set regularization for non-rigid fitting.
@param[in] regularization multiplier
```

<a id="sym-496201"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexOffsetRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 148 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexOffsetRegularization() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496165)

Комментарий исходника

```
Get offset regularization for per-vertex fitting.
@returns regularization multiplier for per-vertex fitting.
```

<a id="sym-496202"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexOffsetRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 154 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexOffsetRegularization(float regularization)
```

[Разбор связанной реализации](symbols-0497.md#sym-496175)

Комментарий исходника

```
Set regularization for per-vertex fitting.
@param[in] regularization multiplier
```

<a id="sym-496203"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexLaplacianRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 160 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetPerVertexLaplacianRegularization() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496166)

Комментарий исходника

```
Get Laplacian regularization for per-vertex fitting.
@returns regularization multiplier for per-vertex fitting.
```

<a id="sym-496204"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexLaplacianRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 166 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetPerVertexLaplacianRegularization(float regularization)
```

[Разбор связанной реализации](symbols-0497.md#sym-496176)

Комментарий исходника

```
Set Laplacian regularization for per-vertex fitting.
@param[in] regularization multiplier
```

<a id="sym-496205"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 172 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetMinimumDistanceThreshold() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496167)

Комментарий исходника

```
Get ICP minimum distance threshold (used for all types of fitting).
@returns threshold value.
```

<a id="sym-496206"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 178 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetMinimumDistanceThreshold(float threshold)
```

[Разбор связанной реализации](symbols-0497.md#sym-496177)

Комментарий исходника

```
Set ICP minimum distance threshold (used for all types of fitting).
@param[in] threshold value
```

<a id="sym-496207"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetUseMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 184 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetUseMinimumDistanceThreshold() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496168)

Комментарий исходника

```
Get the switch option to use / not to use ICP distance threshold.
@returns if true, distance threshold will be used in fitting.
```

<a id="sym-496208"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetUseMinimumDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 190 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetUseMinimumDistanceThreshold(bool useIcpDistanceThreshold)
```

[Разбор связанной реализации](symbols-0497.md#sym-496178)

Комментарий исходника

```
Set the switch option to use / not to use ICP distance threshold.
@param[in] if true, distance treshold will be used to reduce search
```

<a id="sym-496209"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 196 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetLandmarksWeight() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496170)

Комментарий исходника

```
Get landmarks weight (used for all types of fitting).
@returns landmarks weight multiplier for all types of fitting.
```

<a id="sym-496210"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 202 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetLandmarksWeight(float weight)
```

[Разбор связанной реализации](symbols-0497.md#sym-496180)

Комментарий исходника

```
Set landmarks weight (used for all types of fitting).
@param[in] weight value
```

<a id="sym-496211"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetAutoMultiViewLandmarkMasking

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 208 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetAutoMultiViewLandmarkMasking() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496169)

Комментарий исходника

```
Get is the multi-view landmark masking enabled
@returns is multi-view landmark masking enabled
```

<a id="sym-496212"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetAutoMultiViewLandmarkMasking

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 214 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetAutoMultiViewLandmarkMasking(bool useLandmarkMask)
```

[Разбор связанной реализации](symbols-0497.md#sym-496179)

Комментарий исходника

```
Set option to use auto multi-view landmark masking
@param[in] bool value
```

<a id="sym-496213"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 220 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsLandmarksWeight() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496171)

Комментарий исходника

```
Get landmarks weight for inner lips (used for all types of fitting).
@returns landmarks weight multiplier for all types of fitting.
```

<a id="sym-496214"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsLandmarksWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 226 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsLandmarksWeight(float weight)
```

[Разбор связанной реализации](symbols-0497.md#sym-496181)

Комментарий исходника

```
Set landmarks weight (used for all types of fitting).
@param[in] weight value
```

<a id="sym-496215"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsCollisionWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 232 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetInnerLipsCollisionWeight() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496172)

Комментарий исходника

```
Get collision weight for inner lips (used for all types of fitting).
@returns collision weight multiplier for all types of fitting.
```

<a id="sym-496216"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsCollisionWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 238 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetInnerLipsCollisionWeight(float weight)
```

[Разбор связанной реализации](symbols-0497.md#sym-496182)

Комментарий исходника

```
Set collision weight (used for all types of fitting).
@param[in] collision weight value
```

<a id="sym-496217"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetRigLogicL1RegularizationWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 244 · prototype

```
float TITAN_API_NAMESPACE::ActorCreationAPI::GetRigLogicL1RegularizationWeight() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496173)

Комментарий исходника

```
Get regularization weight for rig logic fit.
@returns regularization weight multiplier for rig logic.
```

<a id="sym-496218"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetRigLogicL1RegularizationWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 250 · prototype

```
void TITAN_API_NAMESPACE::ActorCreationAPI::SetRigLogicL1RegularizationWeight(float weight)
```

[Разбор связанной реализации](symbols-0497.md#sym-496183)

Комментарий исходника

```
Set regularization weight for rig logic.
@param[in] regularization weight value
```

<a id="sym-496219"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 258 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingMask(float * OutVertexWeights,FittingMaskType InMaskType) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496184)

Комментарий исходника

```
Get vertex weights for mask type.
@param[out] InVertexWeights weight values
@param[in] InMaskType mask type
@returns True if was successful.
```

<a id="sym-496220"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SetFittingMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 266 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SetFittingMask(float * InVertexWeights,FittingMaskType InMaskType)
```

[Разбор связанной реализации](symbols-0497.md#sym-496185)

Комментарий исходника

```
Set vertex weights for mask type.
@param[in] InVertexWeights weight values
@param[in] InMaskType mask type
@returns True if was successful.
```

<a id="sym-496221"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 278 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitRigid(float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t InNumIters=3,const bool InAutoMode=true)
```

[Разбор связанной реализации](symbols-0497.md#sym-496147)

Комментарий исходника

```
Fit identity given input data.
@param[out] OutVertexPositions  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the
transformation.
@param[in] InNumIters  Number of iterations of the optimization.
@param[in] InAutoMode  Enable auto mode where optimization will have iterations with decreasing regularization (InNumIters then have no effect).
@returns True if fitting was successful.
```

<a id="sym-496222"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SaveDebuggingData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 292 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SaveDebuggingData(const std::string & InDebugDataDirectory)
```

[Разбор связанной реализации](symbols-0497.md#sym-496141)

Комментарий исходника

```
Save debugging data. Saves the debugging data for Actor Creation. This method will save cameras (as .json), 2D landmarks (as .json) and a mesh for each
depthmap or scan (as an .obj mesh) into the specified folder.
Requires all data to have been set using SetCameras, SetScanInputData or SetDepthInputData before calling. Saving this data should allow a
researcher to replicate bugs found in UE. Currently does not support saving of 3D landmarks.
@param[in] InDebugDataDirectory  The folder to save the debug data to.
@returns True if saving the debugging data was successful.
```

<a id="sym-496223"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitNonRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 304 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitNonRigid(float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t InNumIters=3,const bool InAutoMode=true)
```

[Разбор связанной реализации](symbols-0497.md#sym-496148)

Комментарий исходника

```
Fit identity given input data.
@param[out] OutVertexPositions  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the
transformation.
@param[in] InNumIters  Number of iterations of the optimization.
@param[in] InAutoMode  Enable auto mode where optimization will have iterations with decreasing regularization (InNumIters then have no effect).
@returns True if fitting was successful.
```

<a id="sym-496224"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 321 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitPerVertex(float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t InNumIters=3,const std::string & InDebugDataDirectory={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496149)

Комментарий исходника

```
Fit identity given input data.
@param[out] OutVertexPositions  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the
transformation.
@param[in] InNumIters  Number of iterations of the optimization.
@param[in] InDebugDataDirectory  The folder to save the debug data to. If not empty, saves the conformed mesh to the supplied folder as
face_conformed.obj
@returns True if fitting was successful.
```

<a id="sym-496225"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 337 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitRigLogic(dna::Reader * InDnaStream,float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,int32_t InNumIters=3)
```

[Разбор связанной реализации](symbols-0497.md#sym-496150)

Комментарий исходника

```
Fit expression using riglogic given input data.
@param[in] InDnaStream  Input DNA -must be RigLogic rig- to be used as deformable model to fit the expression.
@param[out] OutVertexPositions  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the
transformation.
@param[in] InNumIters  Number of iterations of the optimization.
@returns True if fitting was successful.
```

<a id="sym-496226"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitPcaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 356 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitPcaRig(dna::Reader * InDnaStream,float * OutVertexPositions,float * OutStackedToScanTransforms,float * OutStackedToScanScales,const float * OptionalInNeutralVertexPositions=nullptr,int32_t InNumIters=3,const std::string & InDebugDataDirectory={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496151)

Комментарий исходника

```
Fit expression using PCA rog given input data.
@param[in] InDnaStream  Input DNA -must be PCA rig- to be used as deformable model to fit the expression.
@param[out] OutVertexPositions  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the
transformation.
@param[in] InNumIters  Number of iterations of the optimization.
@param[in] OptionalInNeutralVertexPositions  Optional referent neutral vertices for auto stabilization procedure.
@param[in] InDebugDataDirectory  The folder to save debugging data to for the teeth fitting. If not empty, saves the conformed teeth mesh
to the supplied folder as face_fitted.obj
@returns True if fitting was successful.
```

<a id="sym-496227"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 372 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitTeeth(float * OutVertexPositions,int32_t InNumIters=3,const std::string & InDebugDataDirectory={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496157)

Комментарий исходника

```
Update teeth model and position in the rig given input data.
@param[out] OutVertexPositions  Vertex positions describing updated teeth fitted to the data and in *RIG COORDINATE SPACE*.
@param[in] InNumIters  Number of iterations of the optimization.
@param[in] InDebugDataDirectory  The folder to save debugging data to for the teeth fitting. If not empty, saves the conformed teeth mesh
to the supplied folder as teeth_conformed.obj
@returns True if fitting was successful.
```

<a id="sym-496228"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::UpdateTeethSource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 379 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::UpdateTeethSource(const float * InVertexPositions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496154)

Комментарий исходника

```
Update teeth source mesh model. Important if depth regularization for *FitTeeth* is used since it will use the source mesh as reference.
@param[in] InVertexPositions  Vertex positions describing teeth shape in *RIG COORDINATE SPACE*.
@returns True if fitting was successful.
```

<a id="sym-496229"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::UpdateHeadSource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 386 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::UpdateHeadSource(const float * InVertexPositions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496155)

Комментарий исходника

```
Update head source mesh model. Important for ActorTeethUpdateApp so that dna identity is referenced rather than generic template.
@param[in] InVertexPositions  Vertex positions describing head shape assuming *RIG COORDINATE SPACE* of actor dna.
@returns True if fitting was successful.
```

<a id="sym-496230"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CalcTeethDepthDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 397 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CalcTeethDepthDelta(float InDeltaDistanceFromCamera,float & OutDx,float & OutDy,float & OutDz)
```

[Разбор связанной реализации](symbols-0497.md#sym-496156)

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

<a id="sym-496231"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::FitEyes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 410 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::FitEyes(float * OutLeftEyeVertexPositions,float * OutRightEyeVertexPositions,bool InSetInterfaceForFaceFitting=true,int32_t InNumIters=3,const bool InAutoMode=true,const std::string & InDebugDataDirectory={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496158)

Комментарий исходника

```
Update eye model and position in the rig given input data.
@param[out] OutLeftEyeVertexPositions  Vertex positions describing updated teeth fitted to the data and in *RIG COORDINATE SPACE*.
@param[out] OutRightEyeVertexPositions  Vertex positions describing updated teeth fitted to the data and in *RIG COORDINATE SPACE*.
@param[in] InSetInterfaceForFaceFitting  If true, this method will also set the result of eyes fitting as eye-to-face interface for FitPerVertex.
@param[in] InNumIters  Number of iterations of the optimization.
@param[in] InAutoMode  Enable auto mode where optimization will have iterations with decreasing regularization (InNumIters then have no effect).
@param[in] InDebugDataDirectory  The folder to save debugging data to for the eye fitting. If not empty, saves the conformed left eye and
right eye meshes to the supplied folder as left_eye_conformed.obj and right_eye_conformed.obj
@returns True if fitting was successful.
```

<a id="sym-496232"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 432 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetFittingState(float * OutStackedToScanTransforms,float * OutStackedToScanScales,float * OutFaceMeshVertices,float * OutTeethMeshVertices,float * OutLeftEyeMeshVertices,float * OutRightEyeMeshVertices)
```

[Разбор связанной реализации](symbols-0497.md#sym-496160)

Комментарий исходника

```
Retrieve the fitting state
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the
transformation.
@param[out] OutFaceMeshVertices     Current state of head mesh vertices; vertices are stored as XYZ triples. It's caller responsibility to allocate the
memory to the right size before calling the function.
@param[out] OutTeethMeshVertices    Current state of teeth mesh vertices; vertices are stored as XYZ triples. It's caller responsibility to allocate the
memory to the right size before calling the function.
@param[out] OutLeftEyeMeshVertices  Current state of eye left mesh vertices; vertices are stored as XYZ triples. It's caller responsibility to allocate
the memory to the right size before calling the function.
@param[out] OutRightEyeMeshVertices Current state of eye right mesh vertices; vertices are stored as XYZ triples. It's caller responsibility to allocate
the memory to the right size before calling the function.
@returns True if the state could be retrieved, False if there is no valid fitting state.
```

<a id="sym-496233"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GetIdentityModelType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 444 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GetIdentityModelType(IdentityModelType & OutIdentityModelType)
```

[Разбор связанной реализации](symbols-0497.md#sym-496159)

Комментарий исходника

```
Get identity model type derived from configuration files.
@param[out] identity model type - can be COMBINED or FACE. If combined, identity model also contains teeth and eye vertices.
@returns regularization multiplier for non-rigid fitting.
```

<a id="sym-496234"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CheckPcaModelFromDnaRigConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 452 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CheckPcaModelFromDnaRigConfig(const char * InConfigurationFileOrJson,dna::Reader * InDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496152)

Комментарий исходника

```
Check that the supplied PCA from DNA rig config is valid.
@param[in] InConfigurationFileOrJson  Path to pca from dna configuration file or Json string containing the config.
@param[in] InDnaStream  An example DNA asset to be used with the config.
@returns true if the config is valid, false otherwise
```

<a id="sym-496235"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::CalculatePcaModelFromDnaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 462 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::CalculatePcaModelFromDnaRig(const char * InConfigurationFileOrJson,dna::Reader * InDnaStream,dna::Writer * OutDnaStream,const std::string & InDebugDataDirectory="")
```

[Разбор связанной реализации](symbols-0497.md#sym-496153)

Комментарий исходника

```
Creates a PCA rig out of input DNA RigLogic rig. Rig is stored in dna format.
@param[in] InConfigurationFileOrJson  Path to pca from dna configuration file, or a Json string containing the config
@param[in] InDnaStream  Input DNA stream containing RigLogic rig.
@param[out] OutDnaStream  Output DNA stream containing PCA rig.
@param[in] InDebugDataDirectory If this is not empty, save the calculated pca rig as file pca_rig.dna
@returns True if DNA update was successful.
```

<a id="sym-496236"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::GenerateBrowMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 475 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::GenerateBrowMeshLandmarks(const std::string & InCameraName,std::string & OutJsonStream,float & OutFractionLandmarksInBrowRegion,bool InConcatenate=false) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496161)

Комментарий исходника

```
Projects brow target landmarks to fitted mesh. Outputs brows projected to mesh as mesh landmarks.
@param[in]  InCameraName  Which camera landmarks to use for projection.
@param[out] OutJsonStream  Serialized json containing all mesh landmarks.
@param[out] OutFractionLandmarksInBrowRegion  The fraction of brow landmarks which were inside the brow region.
@param[in]  InConcatenate  Should OutJsonStream contain just projected brow landmarks (false), or to concatenate with all mesh landmarks (true).
@returns True if brow landmarks are generated successfully.
```

<a id="sym-496237"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::LoadFittingConfigurations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 482 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::LoadFittingConfigurations(const std::string & InJsonStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496162)

Комментарий исходника

```
Loads fitting parameters for multiple solvers.
@param[in]  InJsonStream  Serialized solver configuration json
@returns True if loading json was successful.
```

<a id="sym-496238"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::SaveFittingConfigurations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 489 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::SaveFittingConfigurations(std::string & OutJsonStream) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496163)

Комментарий исходника

```
Saves fitting parameters for multiple solvers.
@param[out]  OutJsonStream  Serialized json containing solver configuration information
@returns True if saving json was successful.
```

<a id="sym-496239"></a>

## TITAN_API_NAMESPACE::ActorCreationAPI::ResetInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorCreationAPI.h, строка 492 · prototype

```
bool TITAN_API_NAMESPACE::ActorCreationAPI::ResetInputData()
```

[Разбор связанной реализации](symbols-0497.md#sym-496146)

Комментарий исходника

```
! Resets all input data
```

<a id="sym-496240"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 73 · function

```
TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI()
```

AST · строки 73–75

```
74 Инициализирует — : m(new Private())
75 Пустое тело функции.
```

<a id="sym-496241"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::~ActorRefinementAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 77 · function

```
TITAN_API_NAMESPACE::ActorRefinementAPI::~ActorRefinementAPI()
```

AST · строки 77–80

```
79 Операция — delete m
```

<a id="sym-496242"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithTeethMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 82 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithTeethMeshVertices(dna::Reader * InDnaStream,const float * InTeethMeshVertexPositions,dna::Writer * OutDnaStream)
```

AST · строки 82–157

```
84 Защищённый блок — try
86   Операция — TITAN_RESET_ERROR
87   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
89   Объявляет — const int headMeshDnaId = 0;
90   Объявляет — const int teethMeshDnaId = 1;
91   Объявляет — const std::string headMeshName = (std::string)InDnaStream->getMeshName(headMeshDnaId);
92   Объявляет — const std::string teethMeshName = (std::string)InDnaStream->getMeshName(teethMeshDnaId);
94   Объявляет — const auto drivenJointsIt = m->drivenJoints.find(teethMeshName);
95   Если (drivenJointsIt == m->drivenJoints.end())
97     Вызывает LOG_ERROR("Dna file not supported with defined joint and mesh names.")
98     Возвращает false
101   Объявляет — const auto deltaTransferMeshesIt = m->deltaTransferMeshes.find(teethMeshName);
102   Если (deltaTransferMeshesIt == m->deltaTransferMeshes.end())
104     Вызывает LOG_ERROR("Dna file not supported with defined joint and mesh names.")
105     Возвращает false
107   Объявляет — const auto rigidTransformMeshesIt = m->rigidTransformMeshes.find(teethMeshName);
108   Если (rigidTransformMeshesIt == m->rigidTransformMeshes.end())
110     Вызывает LOG_ERROR("Dna file not supported with defined joint and mesh names.")
111     Возвращает false
113   Объявляет — const auto uvProjectionMeshesIt = m->uvProjectionMeshes.find(teethMeshName);
114   Если (uvProjectionMeshesIt == m->uvProjectionMeshes.end())
116     Вызывает LOG_ERROR("Dna file not supported with defined joint and mesh names.")
117     Возвращает false
120   Объявляет — const std::vector<std::string> drivenJoints = drivenJointsIt->second;
121   Объявляет — const std::vector<std::string> deltaTranferMeshes = deltaTransferMeshesIt->second;
122   Объявляет — const std::vector<std::string> rigidTransformMeshes = rigidTransformMeshesIt->second;
123   Объявляет — const std::vector<std::string> uvProjectionMeshes = uvProjectionMeshesIt->second;
125   Объявляет — Eigen::Matrix3Xf verticesMap = Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InTeethMeshVertexPositions, 3, InDnaStream->getVertexPositionCount(teethMeshDnaId)) .template cast<float>();
131   Объявляет — VertexWeights<float> weights(int(InDnaStream->getVertexPositionCount(headMeshDnaId)), 0.0f);
132   Объявляет — auto it = m->masks.find(RefinementMaskType::MOUTH_SOCKET);
133   Если (it != m->masks.end())
135     Записывает в weights значение m->masks[RefinementMaskType::MOUTH_SOCKET]
138   Вызывает RigMorphModule<float>::UpdateTeeth(InDnaStream, OutDnaStream, verticesMap, teethMeshName, headMeshName, drivenJoints, deltaTranferMeshes, rigidTransformMeshes, uvProjectionMeshes, weights, /*gridSize=*/64)
150   Возвращает true
152   Обработчик исключения — catch (const std::exception& e)
154     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit teeth: {}", e.what())
```

<a id="sym-496243"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::RefineRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 159 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::RefineRig(dna::Reader * InDnaStream,std::map<std::string,const float * > InVertexPositions,dna::Writer * OutDnaStream,std::map<std::string,std::tuple<std::string,std::vector<int>,std::vector<std::vector<float>>>> & OutDeltaTransferCorrespondanceData)
```

AST · строки 159–219

```
165 Защищённый блок — try
167   Операция — TITAN_RESET_ERROR
168   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
169   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
170   Объявляет — std::map<std::string, int> meshNameToIndex;
171   Цикл — for (uint16_t i = 0; i < InDnaStream->getMeshCount(); ++i)
173     Объявляет — const auto meshName = (std::string)InDnaStream->getMeshName(i);
174     Записывает в meshNameToIndex[meshName] значение (int)i
177   Объявляет — std::map<std::string, Eigen::Matrix<float, 3, -1>> targets;
178   Перебор — for (const auto& [key, value] : InVertexPositions)
180     Объявляет — const auto& indexIt = meshNameToIndex.find(key);
181     Вызывает TITAN_CHECK_OR_RETURN(indexIt != meshNameToIndex.end(), false, "input data not valid - target mesh do not exist in dna file")
182     Объявляет — const int meshId = indexIt->second;
183     Записывает в targets[key] значение Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)value, 3, (uint32_t)InDnaStream->getVertexPositionCount(uint16_t(meshId))).template cast<float>()
189   Объявляет — VertexWeights<float> gridDeformWeights(int(InDnaStream->getVertexPositionCount(0)), 1.0f);
190   Объявляет — auto msIt = m->masks.find(RefinementMaskType::MOUTH_SOCKET);
191   Если (msIt != m->masks.end())
193     Объявляет — const auto maskedMouthSocketWeights = m->masks[RefinementMaskType::MOUTH_SOCKET];
194     Записывает в gridDeformWeights значение VertexWeights<float>(Eigen::VectorXf::Ones( maskedMouthSocketWeights.NumVertices()) - maskedMouthSocketWeights.Weights())
198   Вызывает RigMorphModule<float>::Morph(InDnaStream, OutDnaStream, targets, m->drivingMeshes, m->inactiveJoints, m->drivenJoints, m->dependentJoints, m->jointsToOptimize, m->deltaTransferMeshes, m->rigidTransformMeshes, m->uvProjectionMeshes, gridDeformWeights, /*gridSize*/128)
211   Записывает в OutDeltaTransferCorrespondanceData значение RigMorphModule<float>::CollectDeltaTransferCorrespondences(InDnaStream, m->deltaTransferMeshes)
213   Возвращает true
215   Обработчик исключения — catch (const std::exception& e)
217     Вызывает TITAN_HANDLE_EXCEPTION("failure to modify dna: {}", e.what())
```

<a id="sym-496244"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithHeadMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 221 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithHeadMeshVertices(dna::Reader * InDnaStream,const float * InHeadMeshVertexPositions,const float * InTeethMeshVertexPositions,const float * InEyeLeftMeshVertexPositions,const float * InEyeRightMeshVertexPositions,dna::Writer * OutDnaStream)
```

AST · строки 221–289

```
228 Защищённый блок — try
230   Операция — TITAN_RESET_ERROR
231   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
232   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
233   Объявляет — const int headMeshDnaId = 0;
235   Объявляет — std::map<std::string, Eigen::Matrix<float, 3, -1>> targets;
236   Записывает в targets["head_lod0_mesh"] значение Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InHeadMeshVertexPositions, 3, InDnaStream->getVertexPositionCount(0)).template cast<float>()
241   Если (InEyeLeftMeshVertexPositions && InEyeRightMeshVertexPositions)
243     Записывает в targets["eyeLeft_lod0_mesh"] значение Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InEyeLeftMeshVertexPositions, 3, InDnaStream->getVertexPositionCount(3)).template cast<float>()
248     Записывает в targets["eyeRight_lod0_mesh"] значение Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InEyeRightMeshVertexPositions, 3, InDnaStream->getVertexPositionCount(4)).template cast<float>()
253   Если (InTeethMeshVertexPositions)
255     Записывает в targets["teeth_lod0_mesh"] значение Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)InTeethMeshVertexPositions, 3, InDnaStream->getVertexPositionCount(1)).template cast<float>()
261   Объявляет — VertexWeights<float> gridDeformWeights(int(InDnaStream->getVertexPositionCount(headMeshDnaId)), 1.0f);
262   Объявляет — auto msIt = m->masks.find(RefinementMaskType::MOUTH_SOCKET);
263   Если ((msIt != m->masks.end()) && !InTeethMeshVertexPositions)
265     Объявляет — const auto maskedMouthSocketWeights = m->masks[RefinementMaskType::MOUTH_SOCKET];
266     Записывает в gridDeformWeights значение VertexWeights<float>(Eigen::VectorXf::Ones( maskedMouthSocketWeights.NumVertices()) - maskedMouthSocketWeights.Weights())
270   Вызывает RigMorphModule<float>::Morph(InDnaStream, OutDnaStream, targets, m->drivingMeshes, m->inactiveJoints, m->drivenJoints, m->dependentJoints, m->jointsToOptimize, m->deltaTransferMeshes, m->rigidTransformMeshes, m->uvProjectionMeshes, gridDeformWeights, /*gridSize*/128)
283   Возвращает true
285   Обработчик исключения — catch (const std::exception& e)
287     Вызывает TITAN_HANDLE_EXCEPTION("failure to modify dna: {}", e.what())
```

<a id="sym-496245"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::CheckControlsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 291 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::CheckControlsConfig(const char * InControlsConfigJson)
```

AST · строки 291–305

```
293 Защищённый блок — try
295   Операция — TITAN_RESET_ERROR
296   Вызывает TITAN_CHECK_OR_RETURN(InControlsConfigJson, false, "input controls json is not valid")
297   Объявляет — pma::PolyAllocator<TeethAlignment<float>> polyAllocator{ MEM_RESOURCE };
298   Объявляет — std::shared_ptr<TeethAlignment<float>> teethToRigAlignment = std::allocate_shared<TeethAlignment<float>>(polyAllocator);
299   Возвращает teethToRigAlignment->CheckControlsConfig(InControlsConfigJson)
301   Обработчик исключения — catch (const std::exception& e)
303     Вызывает TITAN_HANDLE_EXCEPTION("Controls config is not valid: {}", e.what())
```

<a id="sym-496246"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::RefineTeethPlacement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 307 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::RefineTeethPlacement(dna::Reader * InDnaStream,dna::Reader * InRefDnaStream,const char * InControlsConfigJson,dna::Writer * OutDnaStream)
```

AST · строки 307–340

```
310 Защищённый блок — try
312   Операция — TITAN_RESET_ERROR
313   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
314   Вызывает TITAN_CHECK_OR_RETURN(InRefDnaStream, false, "input referent dna stream not valid")
315   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
316   Вызывает TITAN_CHECK_OR_RETURN(InControlsConfigJson, false, "input controls json is not valid")
317   Объявляет — pma::PolyAllocator<TeethAlignment<float>> polyAllocator { MEM_RESOURCE };
318   Объявляет — const int teethMeshDnaId = 1;
319   Объявляет — VertexWeights<float> teethPlacementVertices(int(InDnaStream->getVertexPositionCount(teethMeshDnaId)), 1.0f);
320   Объявляет — auto msIt = m->masks.find(RefinementMaskType::TEETH_PLACEMENT);
321   Если (msIt != m->masks.end())
323     Записывает в teethPlacementVertices значение m->masks[RefinementMaskType::TEETH_PLACEMENT]
325   Объявляет — std::shared_ptr<TeethAlignment<float>> teethToRigAlignment = std::allocate_shared<TeethAlignment<float>>(polyAllocator);
326   Вызывает teethToRigAlignment->LoadRig(InRefDnaStream, InDnaStream)
327   Вызывает teethToRigAlignment->LoadControlsToEvaluate(InControlsConfigJson)
328   Вызывает teethToRigAlignment->SetInterfaceVertices(teethPlacementVertices)
329   Объявляет — const auto [resultScale, resultTransform] = teethToRigAlignment->Align(Affine<float, 3, 3>());
331   Объявляет — const Eigen::Matrix<float, 3, -1> resultVertices = resultScale * resultTransform.Transform(teethToRigAlignment->CurrentVertices());
332   Вызывает UpdateRigWithTeethMeshVertices(InDnaStream, (float*)resultVertices.data(), OutDnaStream)
334   Возвращает true
336   Обработчик исключения — catch (const std::exception& e)
338     Вызывает TITAN_HANDLE_EXCEPTION("failure to modify dna: {}", e.what())
```

<a id="sym-496247"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::TransformRigOrigin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 342 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::TransformRigOrigin(dna::Reader * InDnaStream,const float * InTransformMatrix,dna::Writer * OutDnaStream)
```

AST · строки 342–365

```
344 Защищённый блок — try
346   Операция — TITAN_RESET_ERROR
347   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
348   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
350   Объявляет — Eigen::Matrix4f transformMap = Eigen::Map<const Eigen::Matrix<float, 4, 4, Eigen::ColMajor>>( (const float*)InTransformMatrix, 4, 4).template cast<float>();
355   Объявляет — Affine<float, 3, 3> rigTransformation;
356   Вызывает rigTransformation.SetMatrix(transformMap)
357   Вызывает RigMorphModule<float>::ApplyRigidTransform(InDnaStream, OutDnaStream, rigTransformation)
359   Возвращает true
361   Обработчик исключения — catch (const std::exception& e)
363     Вызывает TITAN_HANDLE_EXCEPTION("failure to modify dna: {}", e.what())
```

<a id="sym-496248"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 367 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleRig(dna::Reader * InDnaStream,const float InScale,const float * InScalingPivot,dna::Writer * OutDnaStream)
```

AST · строки 367–384

```
369 Защищённый блок — try
371   Операция — TITAN_RESET_ERROR
372   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
373   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
375   Объявляет — Eigen::Vector3f pivotMap = Eigen::Map<const Eigen::Vector3f>((const float*)InScalingPivot, 3).template cast<float>();
376   Вызывает RigMorphModule<float>::ApplyScale(InDnaStream, OutDnaStream, InScale, pivotMap)
378   Возвращает true
380   Обработчик исключения — catch (const std::exception& e)
382     Вызывает TITAN_HANDLE_EXCEPTION("failure to modify dna: {}", e.what())
```

<a id="sym-496249"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleAndTransformRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 386 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleAndTransformRig(dna::Reader * InDnaStream,const float * InTransformMatrix,const float InScale,const float * InScalingPivot,dna::Writer * OutDnaStream)
```

AST · строки 386–416

```
392 Защищённый блок — try
394   Операция — TITAN_RESET_ERROR
395   Вызывает TITAN_CHECK_OR_RETURN(InDnaStream, false, "input dna stream not valid")
396   Вызывает TITAN_CHECK_OR_RETURN(OutDnaStream, false, "output dna stream not valid")
398   Объявляет — Eigen::Vector3f pivotMap = Eigen::Map<const Eigen::Vector3f>((const float*)InScalingPivot, 3).template cast<float>();
399   Объявляет — Eigen::Matrix4f transformMap = Eigen::Map<const Eigen::Matrix<float, 4, 4, Eigen::ColMajor>>( (const float*)InTransformMatrix, 4, 4).template cast<float>();
404   Объявляет — Affine<float, 3, 3> rigTransformation;
405   Вызывает rigTransformation.SetMatrix(transformMap)
407   Вызывает RigMorphModule<float>::ApplyScale(InDnaStream, OutDnaStream, InScale, pivotMap)
408   Вызывает RigMorphModule<float>::ApplyRigidTransform(InDnaStream, OutDnaStream, rigTransformation)
410   Возвращает true
412   Обработчик исключения — catch (const std::exception& e)
414     Вызывает TITAN_HANDLE_EXCEPTION("failure to modify dna: {}", e.what())
```

<a id="sym-496250"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::GetRefinementMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 418 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::GetRefinementMask(float * OutVertexWeights,RefinementMaskType InMaskType) const
```

AST · строки 418–439

```
420 Защищённый блок — try
422   Операция — TITAN_RESET_ERROR
423   Вызывает TITAN_CHECK_OR_RETURN(!m->masks.empty(), false, "frame data is empty")
426   Объявляет — const auto& weights = m->masks[InMaskType].Weights();
428   Вызывает memcpy(OutVertexWeights, weights.data(), int32_t(weights.cols() * weights.rows()) * sizeof(float))
433   Возвращает true
435   Обработчик исключения — catch (const std::exception& e)
437     Вызывает TITAN_HANDLE_EXCEPTION("failure to get mask: {}", e.what())
```

<a id="sym-496251"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetRefinementMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 441 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetRefinementMask(int32_t numVertices,const float * InVertexWeights,RefinementMaskType InMaskType)
```

AST · строки 441–459

```
443 Защищённый блок — try
445   Операция — TITAN_RESET_ERROR
447   Объявляет — Eigen::VectorXf weightsMap = Eigen::Map<const Eigen::VectorXf>( (const float*)InVertexWeights, numVertices).template cast<float>();
451   Записывает в m->masks[InMaskType] значение VertexWeights<float>(weightsMap)
453   Возвращает true
455   Обработчик исключения — catch (const std::exception& e)
457     Вызывает TITAN_HANDLE_EXCEPTION("failure to set mask: {}", e.what())
```

<a id="sym-496252"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ApplyDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 461 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::ApplyDNA(dna::Reader * InDna,dna::Reader * InDeltaDna,dna::Writer * OutFinalDna,const std::vector<float> & InMask)
```

AST · строки 461–473

```
463 Защищённый блок — try
465   Операция — TITAN_RESET_ERROR
466   Вызывает ApplyDNAInternal(InDna, InDeltaDna, OutFinalDna, Operation::Add, InMask)
467   Возвращает true
469   Обработчик исключения — catch (const std::exception& e)
471     Вызывает TITAN_HANDLE_EXCEPTION("failure to apply dna: {}", e.what())
```

<a id="sym-496253"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::GenerateDeltaDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 475 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::GenerateDeltaDNA(dna::Reader * InFromDna,dna::Reader * InToDna,dna::Writer * OutDeltaDna,const std::vector<float> & InMask)
```

AST · строки 475–487

```
477 Защищённый блок — try
479   Операция — TITAN_RESET_ERROR
480   Вызывает ApplyDNAInternal(InFromDna, InToDna, OutDeltaDna, Operation::Substract, InMask)
481   Возвращает true
483   Обработчик исключения — catch (const std::exception& e)
485     Вызывает TITAN_HANDLE_EXCEPTION("failure to generate delta dna: {}", e.what())
```

<a id="sym-496254"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivingMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 489 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivingMeshNames(const std::vector<std::string> & InDrivingMeshNames)
```

AST · строки 489–501

```
491 Защищённый блок — try
493   Операция — TITAN_RESET_ERROR
494   Записывает в m->drivingMeshes значение InDrivingMeshNames
495   Возвращает true
497   Обработчик исключения — catch (const std::exception& e)
499     Вызывает TITAN_HANDLE_EXCEPTION("failure to set driving mesh names: {}", e.what())
```

<a id="sym-496255"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetInactiveJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 503 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetInactiveJointNames(const std::vector<std::string> & InInactiveJointNames)
```

AST · строки 503–515

```
505 Защищённый блок — try
507   Операция — TITAN_RESET_ERROR
508   Записывает в m->inactiveJoints значение InInactiveJointNames
509   Возвращает true
511   Обработчик исключения — catch (const std::exception& e)
513     Вызывает TITAN_HANDLE_EXCEPTION("failure to set driving mesh names: {}", e.what())
```

<a id="sym-496256"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetOptimizationJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 517 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetOptimizationJointNames(const std::vector<std::string> & InOptimizationJointNames)
```

AST · строки 517–529

```
519 Защищённый блок — try
521   Операция — TITAN_RESET_ERROR
522   Записывает в m->jointsToOptimize значение InOptimizationJointNames
523   Возвращает true
525   Обработчик исключения — catch (const std::exception& e)
527     Вызывает TITAN_HANDLE_EXCEPTION("failure to set driving mesh names: {}", e.what())
```

<a id="sym-496257"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetMeshCorrespondance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 531 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetMeshCorrespondance(const std::map<std::string,std::vector<std::string>> & InDrivenMeshNames,RefinementMeshCorrespondenceType InCorrespondanceType)
```

AST · строки 531–556

```
534 Защищённый блок — try
536   Операция — TITAN_RESET_ERROR
537   Если (InCorrespondanceType == RefinementMeshCorrespondenceType::DELTA_TRANSFER)
539     Записывает в m->deltaTransferMeshes значение InDrivenMeshNames
541   Иначе
541     Если (InCorrespondanceType == RefinementMeshCorrespondenceType::RIGID)
543       Записывает в m->rigidTransformMeshes значение InDrivenMeshNames
545     Иначе
547       Записывает в m->uvProjectionMeshes значение InDrivenMeshNames
550   Возвращает true
552   Обработчик исключения — catch (const std::exception& e)
554     Вызывает TITAN_HANDLE_EXCEPTION("failure to set driving mesh names: {}", e.what())
```

<a id="sym-496258"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivenJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 558 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivenJointNames(const std::map<std::string,std::vector<std::string>> & InDrivenJointNames)
```

AST · строки 558–570

```
560 Защищённый блок — try
562   Операция — TITAN_RESET_ERROR
563   Записывает в m->drivenJoints значение InDrivenJointNames
564   Возвращает true
566   Обработчик исключения — catch (const std::exception& e)
568     Вызывает TITAN_HANDLE_EXCEPTION("failure to set driven joint names: {}", e.what())
```

<a id="sym-496259"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetDependentJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.cpp, строка 572 · function

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetDependentJointNames(const std::map<std::string,std::vector<std::string>> & InDependentJointNames)
```

AST · строки 572–584

```
574 Защищённый блок — try
576   Операция — TITAN_RESET_ERROR
577   Записывает в m->dependentJoints значение InDependentJointNames
578   Возвращает true
580   Обработчик исключения — catch (const std::exception& e)
582     Вызывает TITAN_HANDLE_EXCEPTION("failure to set driven joint names: {}", e.what())
```

<a id="sym-496260"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 38 · prototype

```
TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496240)

<a id="sym-496261"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::~ActorRefinementAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 39 · prototype

```
TITAN_API_NAMESPACE::ActorRefinementAPI::~ActorRefinementAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496241)

<a id="sym-496262"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 40 · prototype

```
TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI(ActorRefinementAPI &&)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496263"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 41 · prototype

```
TITAN_API_NAMESPACE::ActorRefinementAPI::ActorRefinementAPI(const ActorRefinementAPI &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496264"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 42 · prototype

```
ActorRefinementAPI & TITAN_API_NAMESPACE::ActorRefinementAPI::operator =(ActorRefinementAPI &&)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496265"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 43 · prototype

```
ActorRefinementAPI & TITAN_API_NAMESPACE::ActorRefinementAPI::operator =(const ActorRefinementAPI &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496266"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::GetRefinementMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 51 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::GetRefinementMask(float * OutVertexWeights,RefinementMaskType InMaskType) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496250)

Комментарий исходника

```
Get vertex weights for mask type.
@param[out] InVertexWeights weight values
@param[in] InMaskType mask type
@returns True if was successful.
```

<a id="sym-496267"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetRefinementMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 60 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetRefinementMask(int32_t NumVertices,const float * InVertexWeights,RefinementMaskType InMaskType)
```

[Разбор связанной реализации](symbols-0497.md#sym-496251)

Комментарий исходника

```
Set vertex weights for mask type.
@param[in] Num of input weights
@param[in] InVertexWeights weight values
@param[in] InMaskType mask type
@returns True if was successful.
```

<a id="sym-496268"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithTeethMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 69 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithTeethMeshVertices(dna::Reader * InDnaStream,const float * InTeethMeshVertexPositions,dna::Writer * OutDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496242)

Комментарий исходника

```
Update teeth model and position in the rig given input data.
@param[in] InDnaStream  Input DNA stream.
@param[in] InTeethMeshVertexPositions  Input target vertex positions - Teeth mesh vertices - as numVertices x 3 in column major order..
@param[out] OutDnaStream  Updated dna stream.
@returns True if fitting and DNA update was successful.
```

<a id="sym-496269"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithHeadMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 78 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::UpdateRigWithHeadMeshVertices(dna::Reader * InDnaStream,const float * InHeadMeshVertexPositions,const float * InTeethMeshVertexPositions,const float * InEyeLeftMeshVertexPositions,const float * InEyeRightMeshVertexPositions,dna::Writer * OutDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496244)

Комментарий исходника

```
Update the joints and mesh assets using target head mesh vertex positions.
@param[in] InDnaStream  Input DNA stream.
@param[in] InHeadMeshVertexPositions  Input target vertex positions - Head mesh vertices - as numVertices x 3 in column major order.
@param[out] OutDnaStream  Updated dna stream.
@returns True if DNA update was successful.
```

<a id="sym-496270"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::RefineRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 93 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::RefineRig(dna::Reader * InDnaStream,std::map<std::string,const float * > InVertexPositions,dna::Writer * OutDnaStream,std::map<std::string,std::tuple<std::string,std::vector<int>,std::vector<std::vector<float>>>> & OutDeltaTransferCorrespondanceData)
```

[Разбор связанной реализации](symbols-0497.md#sym-496243)

Комментарий исходника

```
Update the joints and mesh assets using target vertex positions.
@param[in] InDnaStream  Input DNA stream.
@param[in] InVertexPositions  Input target vertex positions - as numVertices x 3 in column major order.
@param[out] OutDnaStream  Updated dna stream.
@param[out] deltaTransferCorrespondanceData  delta transfer mesh correspondance in neutral.
@returns True if DNA update was successful.
```

<a id="sym-496271"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::CheckControlsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 101 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::CheckControlsConfig(const char * InControlsConfigJson)
```

[Разбор связанной реализации](symbols-0497.md#sym-496245)

Комментарий исходника

```
Check that the supplied json string for the controls config is valid.
@param[in] InControlsConfigJson: the json config defining the set of shapes which help position the teeth without intersecting the mesh
@returns true if controls config json is valid, false otherwise
```

<a id="sym-496272"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::RefineTeethPlacement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 112 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::RefineTeethPlacement(dna::Reader * InDnaStream,dna::Reader * InRefDnaStream,const char * InControlsConfigJson,dna::Writer * OutDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496246)

Комментарий исходника

```
Optimize and update the teeth position in the rig based on the input reference rig.
@param[in] InDnaStream  Input DNA stream.
@param[in] InRefDnaStream  Input referent rig DNA stream.
@param[in] InControlsConfigJson  Contains the Json for the controls config
@param[out] OutDnaStream  Updated dna stream.
@returns True if DNA update was successful.
```

<a id="sym-496273"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::TransformRigOrigin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 124 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::TransformRigOrigin(dna::Reader * InDnaStream,const float * InTransformMatrix,dna::Writer * OutDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496247)

Комментарий исходника

```
Transform the rig with 4x4 transform matrix.
@param[in] InDnaStream  Input DNA stream.
@param[in] InTransformMatrix  Input 4x4 transformation matrix in column major order.
@param[out] OutDnaStream  Updated dna stream.
@returns True if DNA update was successful.
```

<a id="sym-496274"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 134 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleRig(dna::Reader * InDnaStream,const float InScale,const float * InScalingPivot,dna::Writer * OutDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496248)

Комментарий исходника

```
Scale the rig with scale parameter and scaling pivot.
@param[in] InDnaStream  Input DNA stream.
@param[in] InScale  Input scale parameter.
@param[in] InScaingPivot Input 3D vector representing scaling pivot point.
@param[out] OutDnaStream  Updated dna stream.
@returns True if DNA update was successful.
```

<a id="sym-496275"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleAndTransformRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 145 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::ScaleAndTransformRig(dna::Reader * InDnaStream,const float * InTransformMatrix,const float InScale,const float * InScalingPivot,dna::Writer * OutDnaStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496249)

Комментарий исходника

```
Apply transform and scale to the rig with 4x4 transform, scale parameter and scaling pivot.
@param[in] InDnaStream  Input DNA stream.
@param[in] InTransformMatrix  Input 4x4 transformation matrix in column major order.
@param[in] InScale  Input scale parameter.
@param[in] InScaingPivot Input 3D vector representing scaling pivot point.
@param[out] OutDnaStream  Updated dna stream.
@returns True if DNA update was successful.
```

<a id="sym-496276"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::ApplyDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 160 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::ApplyDNA(dna::Reader * InDna,dna::Reader * InDeltaDna,dna::Writer * OutFinalDna,const std::vector<float> & InMask={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496252)

Комментарий исходника

```
Applies delta dna to existing DNA and stores result in InOutDna.
[in] InDna input DNA stream.
[in] InDeltaDna delta dna.
[out] OutFinalDna - final DNA.
[in] InMask optional mask to multiply delta before applying. Default value should be used.

@returns True if operation was successful, False otherwise.
```

<a id="sym-496277"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::GenerateDeltaDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 174 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::GenerateDeltaDNA(dna::Reader * InFromDna,dna::Reader * InToDna,dna::Writer * OutDeltaDna,const std::vector<float> & InMask={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496253)

Комментарий исходника

```
Generates delta dna as InToDna - InFromDna and stores result in OutDeltaDna.
[in] InFromDna input DNA stream - subtrahend.
[in] InToDna input DNA stream - minuend.
[out] OutFinalDna - deltaDNA
[in] InMask optional mask to multiply delta before applying. Default value should be used.

@returns True if operation was successful, False otherwise.
```

<a id="sym-496278"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivingMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 185 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivingMeshNames(const std::vector<std::string> & InDrivingMeshNames)
```

[Разбор связанной реализации](symbols-0497.md#sym-496254)

Комментарий исходника

```
Set the mesh names from the dna file used as main reference for rig refinement.
[in] InDrivingMeshNames input vector of mesh names (corresponding to naming convention in dna file)

@returns True if operation was successful, False otherwise.
```

<a id="sym-496279"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetInactiveJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 193 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetInactiveJointNames(const std::vector<std::string> & InInactiveJointNames)
```

[Разбор связанной реализации](symbols-0497.md#sym-496255)

Комментарий исходника

```
Set the joint names from the dna file which can only be transformed with global rigid transformation.
[in] InInactiveJointNames input vector of joint names (corresponding to naming convention in dna file)

@returns True if operation was successful, False otherwise.
```

<a id="sym-496280"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetMeshCorrespondance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 202 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetMeshCorrespondance(const std::map<std::string,std::vector<std::string>> & InDrivenMeshNames,RefinementMeshCorrespondenceType InCorrespondanceType)
```

[Разбор связанной реализации](symbols-0497.md#sym-496257)

Комментарий исходника

```
Set the relationship between other meshes in the rig with the main reference meshes.
[in] InDrivenMeshNames input map of main mesh names as keys and vector of dependent mesh names (corresponding to naming convention in dna file)
[in] InCorrespondanceType type of the mesh correspondance

@returns True if operation was successful, False otherwise.
```

<a id="sym-496281"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivenJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 210 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetDrivenJointNames(const std::map<std::string,std::vector<std::string>> & InDrivenJointNames)
```

[Разбор связанной реализации](symbols-0497.md#sym-496258)

Комментарий исходника

```
Set the relationship between joints in the rig with the main reference meshes.
[in] InDrivenJointNames input map of main mesh names as keys and vector of joint names (corresponding to naming convention in dna file)

@returns True if operation was successful, False otherwise.
```

<a id="sym-496282"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetOptimizationJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 218 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetOptimizationJointNames(const std::vector<std::string> & OptimizationJointNames)
```

[Разбор связанной реализации](symbols-0497.md#sym-496256)

Комментарий исходника

```
Set the joint names from the dna file which will be placed based on the sphere optimization.
[in] InOptimizationJointNames input vector of joint names (corresponding to naming convention in dna file)

@returns True if operation was successful, False otherwise.
```

<a id="sym-496283"></a>

## TITAN_API_NAMESPACE::ActorRefinementAPI::SetDependentJointNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/ActorRefinementAPI.h, строка 226 · prototype

```
bool TITAN_API_NAMESPACE::ActorRefinementAPI::SetDependentJointNames(const std::map<std::string,std::vector<std::string>> & InDependentJointNames)
```

[Разбор связанной реализации](symbols-0497.md#sym-496259)

Комментарий исходника

```
Set the relationship between joints in the rig with the same position and behavior.
[in] InDependentJointNames input map of main mesh names as keys and vector of joint names (corresponding to naming convention in dna file)

@returns True if operation was successful, False otherwise.
```

<a id="sym-496284"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 23 · function

```
TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI()
```

AST · строки 23–25

```
24 Инициализирует — : m(new Private())
25 Пустое тело функции.
```

<a id="sym-496285"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::~EvaluateRigAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 27 · function

```
TITAN_API_NAMESPACE::EvaluateRigAPI::~EvaluateRigAPI()
```

AST · строки 27–30

```
29 Операция — delete m
```

<a id="sym-496286"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::LoadDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 32 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::LoadDNA(dna::Reader * InDNAStream)
```

AST · строки 32–49

```
34 Защищённый блок — try
36   Операция — TITAN_RESET_ERROR
37   Вызывает TITAN_CHECK_OR_RETURN(InDNAStream, false, "input dna stream not valid")
38   Объявляет — pma::PolyAllocator<TITAN_NAMESPACE::Rig<float>> polyAllocator{ MEM_RESOURCE };
40   Записывает в m->dnaRig значение std::allocate_shared<TITAN_NAMESPACE::Rig<float>>(polyAllocator)
41   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig->LoadRig(InDNAStream), false, "failed to load DNA rig")
43   Возвращает true
45   Обработчик исключения — catch (const std::exception& e)
47     Вызывает TITAN_HANDLE_EXCEPTION("LoadDNA failed with error: {}", e.what())
```

<a id="sym-496287"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::IsRigDNASet

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 52 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::IsRigDNASet() const
```

Результат определяет оператор != для левого операнда m->dnaRig и правого операнда nullptr.

AST · строки 52–55

```
54 Возвращает m->dnaRig != nullptr
```

<a id="sym-496288"></a>

## TITAN_API_NAMESPACE::ToLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 57 · function

```
std::string TITAN_API_NAMESPACE::ToLower(const std::string & s)
```

AST · строки 57–62

```
58 Объявляет — std::string out = s;
59 Вызывает std::transform(out.begin(), out.end(), out.begin(), [](unsigned char c) { return std::tolower(c); })
61 Возвращает out
```

<a id="sym-496289"></a>

## TITAN_API_NAMESPACE::ToLower::__anonc7c801420102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 60 · function

```
TITAN_API_NAMESPACE::ToLower::__anonc7c801420102(unsigned char c)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает std::tolower(c)
```

<a id="sym-496290"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 65 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRawControls(const std::map<std::string,float> & InControls,const std::vector<int> & InMeshIndices,int InLod,std::vector<Eigen::Matrix<float,3,-1>> & OutMeshVertices) const
```

AST · строки 65–116

```
67 Защищённый блок — try
69   Операция — TITAN_RESET_ERROR
70   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig != nullptr, false, "No DNA rig loaded")
71   Вызывает TITAN_CHECK_OR_RETURN(InLod >= 0 && InLod < m->dnaRig->GetRigGeometry()->NumLODs(), false, "Lod is invalid")
73   Объявляет — const auto& RawControlNames = m->dnaRig->GetRawControlNames();
78   Объявляет — std::map<std::string, std::string> LowerControlNamesToInputControlNames;
79   Перебор — for (const auto& [k, v] : InControls)
80     Объявляет — const std::string lowerKey = ToLower(k);
81     Объявляет — auto [it, inserted] = LowerControlNamesToInputControlNames.insert({lowerKey, k});
82     Вызывает TITAN_CHECK_OR_RETURN(inserted, false, "Input controls contain duplicate names differing only by case: '{}' and '{}'", it->second, k)
85   Объявляет — Eigen::VectorX<float> Controls(static_cast<int>(RawControlNames.size()));
86   Объявляет — int NumMeshes = m->dnaRig->GetRigGeometry()->NumMeshes();
88   Цикл — for (unsigned i = 0; i < InMeshIndices.size(); ++i)
90     Вызывает TITAN_CHECK_OR_RETURN(InMeshIndices[i] >= 0 && InMeshIndices[i] < NumMeshes, false, "Input mesh index is invalid")
93   Цикл — for (unsigned i = 0; i < RawControlNames.size(); ++i)
96     Объявляет — const auto LowerRawControlName = ToLower(RawControlNames[i]);
97     Объявляет — auto LowerIt = LowerControlNamesToInputControlNames.find(LowerRawControlName);
99     Если (LowerIt == LowerControlNamesToInputControlNames.end())
101       Вложенное определение — Controls(static_cast<int>(i)) = 0;
103     Иначе
105       Записывает в Controls(static_cast<int>(i)) значение InControls.at(LowerIt->second)
108   Записывает в OutMeshVertices значение m->dnaRig->EvaluateVertices(Controls, InLod, InMeshIndices, TITAN_NAMESPACE::Rig<float>::ControlsType::RawControls)
110   Возвращает true
112   Обработчик исключения — catch (const std::exception& e)
114     Вызывает TITAN_HANDLE_EXCEPTION("EvaluateRawControls failed with error: {}", e.what())
```

<a id="sym-496291"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 119 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumMeshes(int & OutNumMeshes) const
```

AST · строки 119–134

```
121 Защищённый блок — try
123   Операция — TITAN_RESET_ERROR
124   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig != nullptr, false, "No DNA rig loaded")
126   Записывает в OutNumMeshes значение m->dnaRig->GetRigGeometry()->NumMeshes()
128   Возвращает true
130   Обработчик исключения — catch (const std::exception& e)
132     Вызывает TITAN_HANDLE_EXCEPTION("GetNumMeshes failed with error: {}", e.what())
```

<a id="sym-496292"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 136 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumLODs(int & OutNumLODs) const
```

AST · строки 136–151

```
138 Защищённый блок — try
140   Операция — TITAN_RESET_ERROR
141   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig != nullptr, false, "No DNA rig loaded")
143   Записывает в OutNumLODs значение m->dnaRig->GetRigGeometry()->NumLODs()
145   Возвращает true
147   Обработчик исключения — catch (const std::exception& e)
149     Вызывает TITAN_HANDLE_EXCEPTION("GetNumLODs failed with error: {}", e.what())
```

<a id="sym-496293"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 155 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshIndex(const std::string & InMeshName,int & OutMeshIndex) const
```

AST · строки 155–171

```
157 Защищённый блок — try
159   Операция — TITAN_RESET_ERROR
160   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig != nullptr, false, "No DNA rig loaded")
162   Записывает в OutMeshIndex значение m->dnaRig->GetRigGeometry()->GetMeshIndex(InMeshName)
163   Вызывает TITAN_CHECK_OR_RETURN(OutMeshIndex >= 0, false, "Invalid Mesh Name passed")
165   Возвращает true
167   Обработчик исключения — catch (const std::exception& e)
169     Вызывает TITAN_HANDLE_EXCEPTION("GetMeshIndex failed with error: {}", e.what())
```

<a id="sym-496294"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 173 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetRawControlNames(std::vector<std::string> & OutRawControlNames) const
```

AST · строки 173–188

```
175 Защищённый блок — try
177   Операция — TITAN_RESET_ERROR
178   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig != nullptr, false, "No DNA rig loaded")
180   Записывает в OutRawControlNames значение m->dnaRig->GetRawControlNames()
182   Возвращает true
184   Обработчик исключения — catch (const std::exception& e)
186     Вызывает TITAN_HANDLE_EXCEPTION("GetRawControlNames failed with error: {}", e.what())
```

<a id="sym-496295"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.cpp, строка 191 · function

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshNames(std::vector<std::string> & OutMeshNames) const
```

AST · строки 191–210

```
193 Защищённый блок — try
195   Операция — TITAN_RESET_ERROR
196   Вызывает TITAN_CHECK_OR_RETURN(m->dnaRig != nullptr, false, "No DNA rig loaded")
198   Вызывает OutMeshNames.resize(static_cast<unsigned>(m->dnaRig->GetRigGeometry()->NumMeshes()))
199   Цикл — for (size_t i = 0; i < OutMeshNames.size(); ++i)
201     Записывает в OutMeshNames[i] значение m->dnaRig->GetRigGeometry()->GetMeshName(static_cast<int>(i))
204   Возвращает true
206   Обработчик исключения — catch (const std::exception& e)
208     Вызывает TITAN_HANDLE_EXCEPTION("GetMeshNames failed with error: {}", e.what())
```

<a id="sym-496296"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 28 · prototype

```
TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496284)

<a id="sym-496297"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::~EvaluateRigAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 29 · prototype

```
TITAN_API_NAMESPACE::EvaluateRigAPI::~EvaluateRigAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496285)

<a id="sym-496298"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 30 · prototype

```
TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI(EvaluateRigAPI &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496299"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 31 · prototype

```
TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRigAPI(const EvaluateRigAPI &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496300"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 32 · prototype

```
EvaluateRigAPI & TITAN_API_NAMESPACE::EvaluateRigAPI::operator =(EvaluateRigAPI &&)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496301"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 33 · prototype

```
EvaluateRigAPI & TITAN_API_NAMESPACE::EvaluateRigAPI::operator =(const EvaluateRigAPI &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496302"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::LoadDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 41 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::LoadDNA(dna::Reader * InDNAStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496286)

Комментарий исходника

```
Load the DNA file.
@param[in] InDNAStream  DNA input stream.
@returns True if the DNA file could be loaded.
```

<a id="sym-496303"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::IsRigDNASet

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 48 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::IsRigDNASet() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496287)

Комментарий исходника

```
Return whether the rig DNA has been set for the class
@returns true if the rig DNA has been set, false otherwise
```

<a id="sym-496304"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 59 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::EvaluateRawControls(const std::map<std::string,float> & InControls,const std::vector<int> & InMeshIndices,int InLod,std::vector<Eigen::Matrix<float,3,-1>> & OutMeshVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496290)

Комментарий исходника

```
Evaluate the supplied map of raw controls, and return the evaluated mesh vertices for the specified mesh indices. Rig must have been set using LoadDNA.
@param[in] InControls: a map of raw control name to control value. Only valid controls will be set, and any controls not set will be set to 0. Control names should use the control names
used in the DNA rather than those used in the animation sequence ie CTRL_expressions. rather than CTRL_expressions_
@param[in] InMeshIndices: an array of mesh indices for which we want to evaluate the vertices. Mesh Indices must be in the range 0-GetNumMeshes()-1
@param[in] InLod: the lod to evaluate the mesh vertices for
@param[out] OutMeshVertices: an array of array of vector. Each array contains the evaluated vertices for the specified mesh index.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-496305"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 66 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumMeshes(int & OutNumMeshes) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496291)

Комментарий исходника

```
Get the number of meshes for the rig DNA. Rig must have been set using LoadDNA.
@param[out] OutNumMeshes: contains the number of meshes for the rig DNA.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-496306"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 74 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshIndex(const std::string & InMeshName,int & OutMeshIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496293)

Комментарий исходника

```
Get the mesh index for the specified mesh name for the rig DNA. Rig must have been set using LoadDNA.
@param[in] InMeshName: the mesh name. Must be a valid mesh name for the rig.
@param[out] OutMeshIndex: contains the corresponding mesh index for the mesh name.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-496307"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 82 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetNumLODs(int & OutNumLODs) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496292)

Комментарий исходника

```
Get the number of lods for the rig DNA. Rig must have been set using LoadDNA.
@param[out] OutNumLODs: contains the number of lods for the rig DNA.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-496308"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 89 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetRawControlNames(std::vector<std::string> & OutRawControlNames) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496294)

Комментарий исходника

```
Get the raw control names for the rig DNA. Rig must have been set using LoadDNA.
@param[out] OutRawControlNames: contains the control names
@returns true if evaluated successfully, false otherwise
```

<a id="sym-496309"></a>

## TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/EvaluateRigAPI.h, строка 96 · prototype

```
bool TITAN_API_NAMESPACE::EvaluateRigAPI::GetMeshNames(std::vector<std::string> & OutMeshNames) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496295)

Комментарий исходника

```
Get the mesh names for the rig DNA. Rig must have been set using LoadDNA.
@param[out] OutMeshNames: contains the mesh names
@returns true if evaluated successfully, false otherwise
```

<a id="sym-496310"></a>

## TITAN_API_NAMESPACE::ScaledCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 15 · function

```
MultiCameraSetup<float> TITAN_API_NAMESPACE::ScaledCameras(const MultiCameraSetup<float> & cameras,float scale)
```

AST · строки 15–30

```
17 Объявляет — MultiCameraSetup<float> outputCameras;
18 Объявляет — std::vector<MetaShapeCamera<float>> currentCameras = cameras.GetCamerasAsVector();
20 Перебор — for (auto& cam : currentCameras)
23   Объявляет — Affine<float, 3, 3> extrinsics = cam.Extrinsics();
24   Вызывает extrinsics.SetTranslation(extrinsics.Translation() * scale)
25   Вызывает cam.SetExtrinsics(extrinsics)
27 Вызывает outputCameras.Init(currentCameras)
29 Возвращает outputCameras
```

<a id="sym-496311"></a>

## TITAN_API_NAMESPACE::ScaledCamerasPerFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 32 · function

```
std::vector<MultiCameraSetup<float>> TITAN_API_NAMESPACE::ScaledCamerasPerFrame(const MultiCameraSetup<float> & cameras,const std::vector<float> & scales)
```

AST · строки 32–42

```
34 Объявляет — std::vector<MultiCameraSetup<float>> camerasPerFrame(scales.size());
36 Цикл — for (size_t i = 0; i < scales.size(); ++i)
38   Записывает в camerasPerFrame[i] значение ScaledCameras(cameras, scales[i])
41 Возвращает camerasPerFrame
```

<a id="sym-496312"></a>

## TITAN_API_NAMESPACE::CollectMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 44 · function

```
TITAN_API_NAMESPACE::CollectMeshes(const std::vector<std::shared_ptr<FrameInputData>> & frameData,std::vector<float> scale)
```

AST · строки 44–69

```
48 Объявляет — std::vector<Eigen::VectorX<float>> weights;
49 Объявляет — std::vector<std::shared_ptr<const Mesh<float>>> meshes;
51 Цикл — for (size_t frameNum = 0; frameNum < frameData.size(); ++frameNum)
53   Если (scale.size() > 0)
55     Объявляет — std::shared_ptr<Mesh<float>> currentData = std::make_shared<Mesh<float>>(*frameData[frameNum]->Scan().mesh);
56     Вызывает currentData->SetVertices(scale[frameNum] * currentData->Vertices())
57     Вызывает currentData->CalculateVertexNormals()
58     Вызывает meshes.emplace_back(currentData)
60   Иначе
62     Вызывает meshes.emplace_back(frameData[frameNum]->Scan().mesh)
64   Вызывает weights.emplace_back(frameData[frameNum]->Scan().weights)
67 Возвращает std::pair<std::vector<Eigen::VectorX<float>>, std::vector<std::shared_ptr<const Mesh<float>>>>(weights, meshes)
```

<a id="sym-496313"></a>

## TITAN_API_NAMESPACE::CollectDepthmapsAsMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 71 · function

```
TITAN_API_NAMESPACE::CollectDepthmapsAsMeshes(const std::vector<std::shared_ptr<FrameInputData>> & frameData)
```

AST · строки 71–87

```
74 Объявляет — std::vector<Eigen::VectorX<float>> weights;
75 Объявляет — std::vector<std::shared_ptr<const Mesh<float>>> meshes;
76 Перебор — for (auto& frame : frameData)
78   Перебор — for (const auto& [cameraName, depthAsMeshData] : frame->DepthmapsAsMeshes())
80     Вызывает meshes.emplace_back(depthAsMeshData.mesh)
81     Вызывает weights.emplace_back(depthAsMeshData.weights)
85 Возвращает std::pair<std::vector<Eigen::VectorX<float>>, std::vector<std::shared_ptr<const Mesh<float>>>>(weights, meshes)
```

<a id="sym-496314"></a>

## TITAN_API_NAMESPACE::Extract2DLandmarksForCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 89 · function

```
std::pair<LandmarkInstance<float,2>,Camera<float>> TITAN_API_NAMESPACE::Extract2DLandmarksForCamera(const std::shared_ptr<FrameInputData> & frameData,const MultiCameraSetup<float> & cameras,const std::string & cameraName)
```

AST · строки 89–100

```
93 Объявляет — auto it = frameData->LandmarksPerCamera().find(cameraName);
94 Если (it == frameData->LandmarksPerCamera().end())
96   Вызывает CARBON_CRITICAL("No camera {} in frame data", cameraName)
99 Возвращает std::pair<LandmarkInstance<float, 2>, Camera<float>>(*it->second, cameras.GetCamera(cameraName))
```

<a id="sym-496315"></a>

## TITAN_API_NAMESPACE::Collect2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 102 · function

```
std::vector<std::vector<std::pair<LandmarkInstance<float,2>,Camera<float>>>> TITAN_API_NAMESPACE::Collect2DLandmarks(const std::vector<std::shared_ptr<FrameInputData>> & frameData,const MultiCameraSetup<float> & cameras)
```

AST · строки 102–119

```
105 Объявляет — std::vector<std::vector<std::pair<LandmarkInstance<float, 2>, Camera<float>>>> output;
107 Перебор — for (auto& frame : frameData)
109   Объявляет — std::vector<std::pair<LandmarkInstance<float, 2>, Camera<float>>> landmarks;
110   Перебор — for (const auto& [cameraName, landmarkInstance] : frame->LandmarksPerCamera())
112     Вызывает landmarks.emplace_back(std::pair<LandmarkInstance<float, 2>, Camera<float>>(*landmarkInstance, cameras.GetCamera(cameraName)))
115   Вызывает output.emplace_back(landmarks)
118 Возвращает output
```

<a id="sym-496316"></a>

## TITAN_API_NAMESPACE::Collect2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 121 · function

```
std::vector<std::vector<std::pair<LandmarkInstance<float,2>,Camera<float>>>> TITAN_API_NAMESPACE::Collect2DLandmarks(const std::vector<std::shared_ptr<FrameInputData>> & frameData,const std::vector<MultiCameraSetup<float>> & camerasPerFrame)
```

AST · строки 121–141

```
124 Вызывает CARBON_ASSERT(frameData.size() == camerasPerFrame.size(), "inputs size misalignment")
125 Объявляет — std::vector<std::vector<std::pair<LandmarkInstance<float, 2>, Camera<float>>>> output;
127 Цикл — for (int frameNum = 0; frameNum < int(frameData.size()); ++frameNum)
129   Объявляет — MultiCameraSetup<float> cameras = camerasPerFrame[frameNum];
131   Объявляет — std::vector<std::pair<LandmarkInstance<float, 2>, Camera<float>>> landmarks;
132   Перебор — for (const auto& [cameraName, landmarkInstance] : frameData[frameNum]->LandmarksPerCamera())
134     Вызывает landmarks.emplace_back(std::pair<LandmarkInstance<float, 2>, Camera<float>>(*landmarkInstance, cameras.GetCamera(cameraName)))
137   Вызывает output.emplace_back(landmarks)
140 Возвращает output
```

<a id="sym-496317"></a>

## TITAN_API_NAMESPACE::Collect3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.cpp, строка 143 · function

```
std::vector<LandmarkInstance<float,3>> TITAN_API_NAMESPACE::Collect3DLandmarks(const std::vector<std::shared_ptr<FrameInputData>> & frameData)
```

AST · строки 143–157

```
145 Объявляет — std::vector<LandmarkInstance<float, 3>> output;
146 Перебор — for (auto& frame : frameData)
148   Объявляет — auto landmarks = frame->Landmarks3D();
149   Если (!landmarks)
151     Переходит к следующей итерации — continue;
153   Вызывает output.emplace_back(*landmarks)
156 Возвращает output
```

<a id="sym-496318"></a>

## TITAN_API_NAMESPACE::ScaledCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 20 · prototype

```
MultiCameraSetup<float> TITAN_API_NAMESPACE::ScaledCameras(const MultiCameraSetup<float> & cameras,float scale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496310)

<a id="sym-496319"></a>

## TITAN_API_NAMESPACE::ScaledCamerasPerFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 22 · prototype

```
std::vector<MultiCameraSetup<float>> TITAN_API_NAMESPACE::ScaledCamerasPerFrame(const MultiCameraSetup<float> & cameras,const std::vector<float> & scales)
```

[Разбор связанной реализации](symbols-0497.md#sym-496311)

<a id="sym-496320"></a>

## TITAN_API_NAMESPACE::CollectDepthmapsAsMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 24 · prototype

```
TITAN_API_NAMESPACE::CollectDepthmapsAsMeshes(const std::vector<std::shared_ptr<FrameInputData>> & frameData)
```

[Разбор связанной реализации](symbols-0497.md#sym-496313)

<a id="sym-496321"></a>

## TITAN_API_NAMESPACE::CollectMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 27 · prototype

```
TITAN_API_NAMESPACE::CollectMeshes(const std::vector<std::shared_ptr<FrameInputData>> & frameData,std::vector<float> scale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496312)

<a id="sym-496322"></a>

## TITAN_API_NAMESPACE::Extract2DLandmarksForCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 31 · prototype

```
std::pair<LandmarkInstance<float,2>,Camera<float>> TITAN_API_NAMESPACE::Extract2DLandmarksForCamera(const std::shared_ptr<FrameInputData> & frameData,const MultiCameraSetup<float> & cameras,const std::string & cameraName)
```

[Разбор связанной реализации](symbols-0497.md#sym-496314)

<a id="sym-496323"></a>

## TITAN_API_NAMESPACE::Collect2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 35 · prototype

```
std::vector<std::vector<std::pair<LandmarkInstance<float,2>,Camera<float>>>> TITAN_API_NAMESPACE::Collect2DLandmarks(const std::vector<std::shared_ptr<FrameInputData>> & frameData,const MultiCameraSetup<float> & cameras)
```

[Разбор связанной реализации](symbols-0497.md#sym-496315)

<a id="sym-496324"></a>

## TITAN_API_NAMESPACE::Collect2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 38 · prototype

```
std::vector<std::vector<std::pair<LandmarkInstance<float,2>,Camera<float>>>> TITAN_API_NAMESPACE::Collect2DLandmarks(const std::vector<std::shared_ptr<FrameInputData>> & frameData,const std::vector<MultiCameraSetup<float>> & camerasPerFrame)
```

[Разбор связанной реализации](symbols-0497.md#sym-496316)

<a id="sym-496325"></a>

## TITAN_API_NAMESPACE::Collect3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorCreationUtils.h, строка 41 · prototype

```
std::vector<LandmarkInstance<float,3>> TITAN_API_NAMESPACE::Collect3DLandmarks(const std::vector<std::shared_ptr<FrameInputData>> & frameData)
```

[Разбор связанной реализации](symbols-0497.md#sym-496317)

<a id="sym-496326"></a>

## TITAN_API_NAMESPACE::OperationFactory::create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorRefinementUtils.cpp, строка 16 · function

```
OpFunc TITAN_API_NAMESPACE::OperationFactory::create(Operation operation)
```

AST · строки 16–37

```
18 Выбор ветви — switch (operation)
20   Ветка Operation::Add
22     Возвращает [](const dna::Position& a, const dna::Position& b, float weight){ return a + b * weight; }
26   Ветка Operation::Substract
28     Возвращает [](const dna::Position& a, const dna::Position& b, float weight){ return (b - a) * weight; }
32   Ветка default
34     Вызывает CARBON_CRITICAL("Invalid operation.")
```

<a id="sym-496327"></a>

## TITAN_API_NAMESPACE::OperationFactory::create::__anonf8c282050102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorRefinementUtils.cpp, строка 22 · function

```
TITAN_API_NAMESPACE::OperationFactory::create::__anonf8c282050102(const dna::Position& a, const dna::Position& b, float weight)
```

Лямбда AST · строки 22–24

```
22 Захват лямбды — []
23 Возвращает a + b * weight
```

<a id="sym-496328"></a>

## TITAN_API_NAMESPACE::OperationFactory::create::__anonf8c282050202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorRefinementUtils.cpp, строка 28 · function

```
TITAN_API_NAMESPACE::OperationFactory::create::__anonf8c282050202(const dna::Position& a, const dna::Position& b, float weight)
```

Лямбда AST · строки 28–30

```
28 Захват лямбды — []
29 Возвращает (b - a) * weight
```

<a id="sym-496329"></a>

## TITAN_API_NAMESPACE::ApplyDNAInternal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorRefinementUtils.cpp, строка 40 · function

```
void TITAN_API_NAMESPACE::ApplyDNAInternal(dna::Reader * dna1,dna::Reader * dna2,dna::Writer * resultDna,Operation operation,const std::vector<float> & mask)
```

AST · строки 40–125

```
43 Объявляет — std::vector<float> processedMask = mask.size() > 0 ? mask : std::vector<float>(dna1->getVertexPositionCount(0), 1.0f);
44 Если (processedMask.size() != dna1->getVertexPositionCount(0))
46   Вызывает CARBON_CRITICAL("Invalid mask size. Should be the same as number of vertices.")
49 Объявляет — const std::uint16_t dna1MeshCount = dna1->getMeshCount();
50 Объявляет — const std::uint16_t dna2MeshCount = dna2->getMeshCount();
51 Если (dna1MeshCount != dna2MeshCount)
53   Вызывает CARBON_CRITICAL("Different topology - mesh count: {} vs {}", dna1MeshCount, dna2MeshCount)
56 Объявляет — const std::uint16_t dna1JointCount = dna1->getJointCount();
62 Если (operation == Operation::Add)
64   Вызывает resultDna->setFrom(dna1)
66 Иначе
68   Вызывает resultDna->setLODCount(dna1->getLODCount())
69   Цикл — for (std::uint16_t i = 0; i < dna1->getMeshCount(); ++i)
71     Вызывает resultDna->setMeshName(i, dna1->getMeshName(i).c_str())
73   Цикл — for (std::uint16_t i = 0; i < dna1JointCount; ++i)
75     Вызывает resultDna->setJointName(i, dna1->getJointName(i).data())
79 Объявляет — OperationFactory::OpFunc funcToApply = OperationFactory::create(operation);
81 Объявляет — auto UpdateVertices = [&](uint16_t mIdx, const std::vector<float>& locMask) { const std::uint32_t size1 = dna1->getVertexPositionCount(mIdx); const std::uint32_t size2 = dna2->getVertexPositionCount(mIdx); if (size1 != size2) { CARBON_CRITICAL("Different topology - vertex count for mesh {}: {} vs {}", dna1->getMeshName(mIdx).data(), size1, size2); } std::vector<float> maskToUse = mIdx == 0 ? locMask : std::vector<float>(static_cast<std::size_t>(size1), 1.0f); std::vector<dna::Position> result; result.reserve(size1); for (std::uint32_t i = 0; i < size1; ++i) { dna::Position res = funcToApply(dna1->getVertexPosition(mIdx, i), dna2->getVertexPosition(mIdx, i), maskToUse[i]); result.push_back(res); } resultDna->setVertexPositions(mIdx, result.data(), static_cast<std::uint16_t>(size1)); };
100 Цикл — for (uint16_t meshIdx = 0; meshIdx < dna1->getMeshCount(); ++meshIdx)
102   Вызывает UpdateVertices(meshIdx, processedMask)
105 Объявляет — const std::uint16_t jointsCount = dna1->getJointCount();
106 Объявляет — std::vector<dna::Position> translations;
107 Вызывает translations.reserve(jointsCount)
109 Цикл — for (std::uint16_t i = 0; i < jointsCount; ++i)
111   Объявляет — dna::Position res = funcToApply(dna1->getNeutralJointTranslation(i), dna2->getNeutralJointTranslation(i), 1.0f);
112   Вызывает translations.push_back(res)
114 Вызывает resultDna->setNeutralJointTranslations(translations.data(), jointsCount)
116 Объявляет — std::vector<dna::Position> rotations;
117 Вызывает rotations.reserve(jointsCount)
119 Цикл — for (std::uint16_t i = 0; i < jointsCount; ++i)
121   Объявляет — dna::Position res = funcToApply(dna1->getNeutralJointRotation(i), dna2->getNeutralJointRotation(i), 1.0f);
122   Вызывает rotations.push_back(res)
124 Вызывает resultDna->setNeutralJointRotations(rotations.data(), jointsCount)
```

<a id="sym-496330"></a>

## TITAN_API_NAMESPACE::ApplyDNAInternal::__anonf8c282050302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorRefinementUtils.cpp, строка 81 · function

```
TITAN_API_NAMESPACE::ApplyDNAInternal::__anonf8c282050302(uint16_t mIdx, const std::vector<float>& locMask)
```

Лямбда AST · строки 81–98

```
81 Захват лямбды — [&]
82 Объявляет — const std::uint32_t size1 = dna1->getVertexPositionCount(mIdx);
83 Объявляет — const std::uint32_t size2 = dna2->getVertexPositionCount(mIdx);
84 Если (size1 != size2)
86   Вызывает CARBON_CRITICAL("Different topology - vertex count for mesh {}: {} vs {}", dna1->getMeshName(mIdx).data(), size1, size2)
88 Объявляет — std::vector<float> maskToUse = mIdx == 0 ? locMask : std::vector<float>(static_cast<std::size_t>(size1), 1.0f);
89 Объявляет — std::vector<dna::Position> result;
90 Вызывает result.reserve(size1)
92 Цикл — for (std::uint32_t i = 0; i < size1; ++i)
94   Объявляет — dna::Position res = funcToApply(dna1->getVertexPosition(mIdx, i), dna2->getVertexPosition(mIdx, i), maskToUse[i]);
95   Вызывает result.push_back(res)
97 Вызывает resultDna->setVertexPositions(mIdx, result.data(), static_cast<std::uint16_t>(size1))
```

<a id="sym-496331"></a>

## TITAN_API_NAMESPACE::ApplyDNAInternal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ActorRefinementUtils.h, строка 26 · prototype

```
void TITAN_API_NAMESPACE::ApplyDNAInternal(dna::Reader * dna1,dna::Reader * dna2,dna::Writer * resultDna,Operation operation,const std::vector<float> & mask)
```

[Разбор связанной реализации](symbols-0497.md#sym-496329)

<a id="sym-496332"></a>

## TITAN_API_NAMESPACE::FrameInputData::FrameInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 11 · function

```
TITAN_API_NAMESPACE::FrameInputData::FrameInputData(const std::map<std::string,std::shared_ptr<const LandmarkInstance<float,2>>> & landmarks,const std::map<std::string,GeometryData> & depthmapsAsMeshes)
```

AST · строки 11–16

```
14 Инициализирует — : m_perCameraLandmarkData(landmarks), m_depthmapsAsMeshes(depthmapsAsMeshes)
16 Пустое тело функции.
```

<a id="sym-496333"></a>

## TITAN_API_NAMESPACE::FrameInputData::FrameInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 18 · function

```
TITAN_API_NAMESPACE::FrameInputData::FrameInputData(const std::map<std::string,std::shared_ptr<const LandmarkInstance<float,2>>> & landmarks2d,const std::shared_ptr<const LandmarkInstance<float,3>> & landmarks3d,const GeometryData & scan)
```

AST · строки 18–23

```
20 Инициализирует — : m_perCameraLandmarkData(landmarks2d), m_landmark3Ddata(landmarks3d), m_scan(scan)
23 Пустое тело функции.
```

<a id="sym-496334"></a>

## TITAN_API_NAMESPACE::FrameInputData::LandmarksPerCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 25 · function

```
const std::map<std::string,std::shared_ptr<const LandmarkInstance<float,2>>> & TITAN_API_NAMESPACE::FrameInputData::LandmarksPerCamera() const
```

Границы Ctags · строки 25–28

```
27 Возвращает m_perCameraLandmarkData
```

<a id="sym-496335"></a>

## TITAN_API_NAMESPACE::FrameInputData::Landmarks3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 30 · function

```
const std::shared_ptr<const LandmarkInstance<float,3>> & TITAN_API_NAMESPACE::FrameInputData::Landmarks3D() const
```

Границы Ctags · строки 30–33

```
32 Возвращает m_landmark3Ddata
```

<a id="sym-496336"></a>

## TITAN_API_NAMESPACE::FrameInputData::Scan

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 35 · function

```
const GeometryData & TITAN_API_NAMESPACE::FrameInputData::Scan() const
```

Границы Ctags · строки 35–39

```
37 Вызывает CARBON_PRECONDITION(m_scan.mesh, "no scan loaded")
38 Возвращает m_scan
```

<a id="sym-496337"></a>

## TITAN_API_NAMESPACE::FrameInputData::DepthmapsAsMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 41 · function

```
const std::map<std::string,GeometryData> & TITAN_API_NAMESPACE::FrameInputData::DepthmapsAsMeshes() const
```

Границы Ctags · строки 41–45

```
43 Вызывает CARBON_PRECONDITION(!m_depthmapsAsMeshes.empty(), "no depthmaps loaded")
44 Возвращает m_depthmapsAsMeshes
```

<a id="sym-496338"></a>

## TITAN_API_NAMESPACE::FrameInputData::UpdateScanMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 47 · function

```
void TITAN_API_NAMESPACE::FrameInputData::UpdateScanMask(const Eigen::VectorXf & newWeights)
```

AST · строки 47–51

```
49 Вызывает CARBON_PRECONDITION(m_scan.mesh, "no scan loaded")
50 Записывает в m_scan.weights значение newWeights
```

<a id="sym-496339"></a>

## TITAN_API_NAMESPACE::FrameInputData::UpdateDepthmapsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 53 · function

```
void TITAN_API_NAMESPACE::FrameInputData::UpdateDepthmapsMask(const std::map<std::string,Eigen::VectorXf> & vectorOfNewWeights)
```

AST · строки 53–66

```
55 Вызывает CARBON_PRECONDITION(!m_depthmapsAsMeshes.empty(), "no depthmaps loaded")
56 Вызывает CARBON_PRECONDITION(vectorOfNewWeights.size() == m_depthmapsAsMeshes.size(), "input vector size mismatch")
58 Перебор — for (const auto& [cameraName, weights] : vectorOfNewWeights)
60   Если (vectorOfNewWeights.find(cameraName) == vectorOfNewWeights.end())
62     Вызывает CARBON_CRITICAL("failed to update depth masks, no depth data for camera {}", cameraName)
64   Записывает в m_depthmapsAsMeshes[cameraName].weights значение weights
```

<a id="sym-496340"></a>

## TITAN_API_NAMESPACE::FrameInputData::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.cpp, строка 68 · function

```
void TITAN_API_NAMESPACE::FrameInputData::Clear()
```

AST · строки 68–74

```
70 Вызывает m_perCameraLandmarkData.clear()
71 Вызывает m_depthmapsAsMeshes.clear()
72 Вызывает m_landmark3Ddata.reset()
73 Вызывает m_scan.mesh.reset()
```

<a id="sym-496341"></a>

## TITAN_API_NAMESPACE::FrameInputData::FrameInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 32 · prototype

```
TITAN_API_NAMESPACE::FrameInputData::FrameInputData(const std::map<std::string,std::shared_ptr<const LandmarkInstance<float,2>>> & landmarks,const std::map<std::string,GeometryData> & depthmapsData)
```

[Разбор связанной реализации](symbols-0497.md#sym-496332)

<a id="sym-496342"></a>

## TITAN_API_NAMESPACE::FrameInputData::FrameInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 35 · prototype

```
TITAN_API_NAMESPACE::FrameInputData::FrameInputData(const std::map<std::string,std::shared_ptr<const LandmarkInstance<float,2>>> & landmarks2d,const std::shared_ptr<const LandmarkInstance<float,3>> & landmarks3d,const GeometryData & scanData)
```

[Разбор связанной реализации](symbols-0497.md#sym-496333)

<a id="sym-496343"></a>

## TITAN_API_NAMESPACE::FrameInputData::~FrameInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 38 · prototype

```
TITAN_API_NAMESPACE::FrameInputData::~FrameInputData()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-496344"></a>

## TITAN_API_NAMESPACE::FrameInputData::LandmarksPerCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 40 · prototype

```
const std::map<std::string,std::shared_ptr<const LandmarkInstance<float,2>>> & TITAN_API_NAMESPACE::FrameInputData::LandmarksPerCamera() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496334)

<a id="sym-496345"></a>

## TITAN_API_NAMESPACE::FrameInputData::Landmarks3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 42 · prototype

```
const std::shared_ptr<const LandmarkInstance<float,3>> & TITAN_API_NAMESPACE::FrameInputData::Landmarks3D() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496335)

<a id="sym-496346"></a>

## TITAN_API_NAMESPACE::FrameInputData::Scan

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 44 · prototype

```
const GeometryData & TITAN_API_NAMESPACE::FrameInputData::Scan() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496336)

<a id="sym-496347"></a>

## TITAN_API_NAMESPACE::FrameInputData::DepthmapsAsMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 46 · prototype

```
const std::map<std::string,GeometryData> & TITAN_API_NAMESPACE::FrameInputData::DepthmapsAsMeshes() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496337)

<a id="sym-496348"></a>

## TITAN_API_NAMESPACE::FrameInputData::UpdateScanMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 48 · prototype

```
void TITAN_API_NAMESPACE::FrameInputData::UpdateScanMask(const Eigen::VectorXf & newWeights)
```

[Разбор связанной реализации](symbols-0497.md#sym-496338)

<a id="sym-496349"></a>

## TITAN_API_NAMESPACE::FrameInputData::UpdateDepthmapsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 50 · prototype

```
void TITAN_API_NAMESPACE::FrameInputData::UpdateDepthmapsMask(const std::map<std::string,Eigen::VectorXf> & vectorOfNewWeights)
```

[Разбор связанной реализации](symbols-0497.md#sym-496339)

<a id="sym-496350"></a>

## TITAN_API_NAMESPACE::FrameInputData::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/FrameInputData.h, строка 52 · prototype

```
void TITAN_API_NAMESPACE::FrameInputData::Clear()
```

[Разбор связанной реализации](symbols-0497.md#sym-496340)

<a id="sym-496351"></a>

## TITAN_API_NAMESPACE::CreateLandmarkInstanceForCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/LandmarkInstanceUtils.cpp, строка 12 · function

```
std::shared_ptr<const LandmarkInstance<float,2>> TITAN_API_NAMESPACE::CreateLandmarkInstanceForCamera(const std::map<std::string,FaceTrackingLandmarkData> & perCameraLandmarkData,const std::map<std::string,std::vector<std::string>> & curvesToMerge,const MetaShapeCamera<float> & camera)
```

AST · строки 12–83

```
16 Объявляет — std::shared_ptr<LandmarkConfiguration> landmarkConfiguration = std::allocate_shared<LandmarkConfiguration>(pma::PolyAllocator<LandmarkConfiguration>( MEM_RESOURCE));
18 Перебор — for (const auto& [landmarkOrCurveName, faceTrackingLandmarkData] : perCameraLandmarkData)
20   Если (faceTrackingLandmarkData.NumPoints() == 1)
22     Вызывает landmarkConfiguration->AddLandmark(landmarkOrCurveName)
24   Иначе
24     Если (faceTrackingLandmarkData.NumPoints() > 1)
26       Вызывает landmarkConfiguration->AddCurve(landmarkOrCurveName, faceTrackingLandmarkData.NumPoints())
28     Иначе
30       Вызывает CARBON_CRITICAL("at least one point per landmark/curve required")
34 Объявляет — Eigen::Matrix<float, 2, -1> landmarks(2, landmarkConfiguration->NumPoints());
35 Объявляет — Eigen::Vector<float, -1> confidence(landmarkConfiguration->NumPoints());
36 Перебор — for (const auto& [landmarkOrCurveName, faceTrackingLandmarkData] : perCameraLandmarkData)
38   Если (faceTrackingLandmarkData.PointsDimension() != 2)
40     Вызывает CARBON_CRITICAL("input landmark data is not in 2D.")
42   Если (faceTrackingLandmarkData.NumPoints() == 1)
44     Объявляет — const int index = landmarkConfiguration->IndexForLandmark(landmarkOrCurveName);
45     Цикл — for (int d = 0; d < 2; ++d)
47       Записывает в landmarks(d, index) значение faceTrackingLandmarkData.PointsData()[d]
49     Записывает в confidence[index] значение faceTrackingLandmarkData.ConfidenceData()[0]
51   Иначе
53     Объявляет — const std::vector<int>& indices = landmarkConfiguration->IndicesForCurve(landmarkOrCurveName);
54     Цикл — for (int32_t i = 0; i < faceTrackingLandmarkData.NumPoints(); ++i)
56       Объявляет — const int index = indices[i];
57       Цикл — for (int d = 0; d < 2; ++d)
59         Записывает в landmarks(d, index) значение faceTrackingLandmarkData.PointsData()[2 * i + d]
61       Записывает в confidence[index] значение faceTrackingLandmarkData.ConfidenceData()[i]
65 Перебор — for (const auto& [mergedCurve, listOfCurves] : curvesToMerge)
67   Вызывает landmarkConfiguration->MergeCurves(listOfCurves, mergedCurve, landmarks, /*ignoreMissingCurves=*/true)
70 Объявляет — std::shared_ptr<LandmarkInstance<float, 2>> landmarkInstance = std::allocate_shared<LandmarkInstance<float, 2>>(pma::PolyAllocator<LandmarkInstance<float, 2>>( MEM_RESOURCE), landmarks, confidence);
74 Вызывает landmarkInstance->SetLandmarkConfiguration(landmarkConfiguration)
75 Цикл — for (int i = 0; i < landmarkInstance->NumLandmarks(); ++i)
77   Объявляет — const Eigen::Vector2f pix = camera.Undistort(landmarkInstance->Points().col(i));
78   Вызывает landmarkInstance->SetLandmark(i, pix, landmarkInstance->Confidence()[i])
82 Возвращает landmarkInstance
```

<a id="sym-496352"></a>

## TITAN_API_NAMESPACE::Create3dLandmarkInstance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/LandmarkInstanceUtils.cpp, строка 85 · function

```
std::shared_ptr<const LandmarkInstance<float,3>> TITAN_API_NAMESPACE::Create3dLandmarkInstance(const std::map<std::string,const FaceTrackingLandmarkData> & landmarkData,const std::map<std::string,std::vector<std::string>> & curvesToMerge)
```

AST · строки 85–153

```
88 Если (landmarkData.empty())
90   Возвращает std::shared_ptr<const LandmarkInstance<float, 3>>{}
93 Объявляет — std::shared_ptr<LandmarkConfiguration> landmarkConfiguration = std::allocate_shared<LandmarkConfiguration>(pma::PolyAllocator<LandmarkConfiguration>( MEM_RESOURCE));
95 Перебор — for (const auto& [landmarkOrCurveName, faceTrackingLandmarkData] : landmarkData)
97   Если (faceTrackingLandmarkData.NumPoints() == 1)
99     Вызывает landmarkConfiguration->AddLandmark(landmarkOrCurveName)
101   Иначе
101     Если (faceTrackingLandmarkData.NumPoints() > 1)
103       Вызывает landmarkConfiguration->AddCurve(landmarkOrCurveName, faceTrackingLandmarkData.NumPoints())
105     Иначе
107       Вызывает CARBON_CRITICAL("at least one point per landmark/curve required")
111 Объявляет — Eigen::Matrix<float, 3, -1> landmarks(3, landmarkConfiguration->NumPoints());
112 Объявляет — Eigen::Vector<float, -1> confidence(landmarkConfiguration->NumPoints());
113 Перебор — for (const auto& [landmarkOrCurveName, faceTrackingLandmarkData] : landmarkData)
115   Если (faceTrackingLandmarkData.PointsDimension() != 3)
117     Вызывает CARBON_CRITICAL("input landmark data is not in 3D.")
119   Если (faceTrackingLandmarkData.NumPoints() == 1)
121     Объявляет — const int index = landmarkConfiguration->IndexForLandmark(landmarkOrCurveName);
122     Записывает в landmarks(0, index) значение faceTrackingLandmarkData.PointsData()[0]
123     Записывает в landmarks(1, index) значение faceTrackingLandmarkData.PointsData()[1]
124     Записывает в landmarks(2, index) значение faceTrackingLandmarkData.PointsData()[2]
125     Записывает в confidence[index] значение faceTrackingLandmarkData.ConfidenceData()[0]
127   Иначе
129     Объявляет — const std::vector<int>& indices = landmarkConfiguration->IndicesForCurve(landmarkOrCurveName);
130     Цикл — for (int32_t i = 0; i < faceTrackingLandmarkData.NumPoints(); ++i)
132       Объявляет — const int index = indices[i];
133       Записывает в landmarks(0, index) значение faceTrackingLandmarkData.PointsData()[3 * i + 0]
134       Записывает в landmarks(1, index) значение faceTrackingLandmarkData.PointsData()[3 * i + 1]
135       Записывает в landmarks(2, index) значение faceTrackingLandmarkData.PointsData()[3 * i + 2]
136       Записывает в confidence[index] значение faceTrackingLandmarkData.ConfidenceData()[i]
140 Перебор — for (const auto& [mergedCurve, listOfCurves] : curvesToMerge)
142   Вызывает landmarkConfiguration->MergeCurves(listOfCurves, mergedCurve, landmarks, /*ignoreMissingCurves=*/true)
145 Объявляет — std::shared_ptr<LandmarkInstance<float, 3>> landmarkInstance = std::allocate_shared<LandmarkInstance<float, 3>>(pma::PolyAllocator<LandmarkInstance<float, 3>>( MEM_RESOURCE), landmarks, confidence);
150 Вызывает landmarkInstance->SetLandmarkConfiguration(landmarkConfiguration)
152 Возвращает landmarkInstance
```

<a id="sym-496353"></a>

## TITAN_API_NAMESPACE::CreateLandmarkInstanceForCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/LandmarkInstanceUtils.h, строка 16 · prototype

```
std::shared_ptr<const TITAN_NAMESPACE::LandmarkInstance<float,2>> TITAN_API_NAMESPACE::CreateLandmarkInstanceForCamera(const std::map<std::string,FaceTrackingLandmarkData> & perCameraLandmarkData,const std::map<std::string,std::vector<std::string>> & curvesToMerge,const TITAN_NAMESPACE::MetaShapeCamera<float> & camera)
```

Реализация для этой записи пока не установлена.

<a id="sym-496354"></a>

## TITAN_API_NAMESPACE::Create3dLandmarkInstance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/LandmarkInstanceUtils.h, строка 20 · prototype

```
std::shared_ptr<const TITAN_NAMESPACE::LandmarkInstance<float,3>> TITAN_API_NAMESPACE::Create3dLandmarkInstance(const std::map<std::string,const FaceTrackingLandmarkData> & landmarkData,const std::map<std::string,std::vector<std::string>> & curvesToMerge)
```

Реализация для этой записи пока не установлена.

<a id="sym-496355"></a>

## TITAN_API_NAMESPACE::OpenCVCamera2MetaShapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/OpenCVCamera2MetaShapeCamera.h, строка 14 · function

```
TITAN_NAMESPACE::MetaShapeCamera<T> TITAN_API_NAMESPACE::OpenCVCamera2MetaShapeCamera(const char * InCameraName,const OpenCVCameraTemplate<C> & InCameraParameters)
```

AST · строки 14–33

```
16 Объявляет — TITAN_NAMESPACE::MetaShapeCamera<T> camera;
17 Вызывает camera.SetLabel(InCameraName)
18 Вызывает camera.SetWidth(InCameraParameters.width)
19 Вызывает camera.SetHeight(InCameraParameters.height)
20 Объявляет — Eigen::Matrix<T, 3, 3> intrinsics = Eigen::Matrix3<T>::Identity();
21 Записывает в intrinsics(0, 0) значение T(InCameraParameters.fx)
22 Записывает в intrinsics(1, 1) значение T(InCameraParameters.fy)
23 Записывает в intrinsics(0, 2) значение T(InCameraParameters.cx)
24 Записывает в intrinsics(1, 2) значение T(InCameraParameters.cy)
25 Вызывает camera.SetIntrinsics(intrinsics)
26 Объявляет — const Eigen::Matrix4<T> extrinsics = Eigen::Map<const Eigen::Matrix4<C>>(InCameraParameters.Extrinsics).template cast<T>();
27 Вызывает camera.SetExtrinsics(extrinsics)
28 Вызывает camera.SetRadialDistortion(Eigen::Vector4<C>(InCameraParameters.k1, InCameraParameters.k2, InCameraParameters.k3, 0.0).template cast<T>())
30 Вызывает camera.SetTangentialDistortion(Eigen::Vector4<C>(InCameraParameters.p2, InCameraParameters.p1, 0.0, 0.0).template cast<T>())
32 Возвращает camera
```

<a id="sym-496356"></a>

## TITAN_API_NAMESPACE::MetaShape2OpenCVCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/OpenCVCamera2MetaShapeCamera.h, строка 36 · function

```
std::pair<std::string,OpenCVCameraTemplate<C>> TITAN_API_NAMESPACE::MetaShape2OpenCVCamera(const TITAN_NAMESPACE::MetaShapeCamera<T> & InCamera)
```

AST · строки 36–56

```
38 Объявляет — OpenCVCameraTemplate<C> camera;
39 Записывает в camera.fx значение C(InCamera.Intrinsics()(0, 0))
40 Записывает в camera.fy значение C(InCamera.Intrinsics()(1, 1))
41 Записывает в camera.cx значение C(InCamera.Intrinsics()(0, 2))
42 Записывает в camera.cy значение C(InCamera.Intrinsics()(1, 2))
43 Записывает в camera.width значение InCamera.Width()
44 Записывает в camera.height значение InCamera.Height()
45 Записывает в camera.k1 значение C(InCamera.RadialDistortion()[0])
46 Записывает в camera.k2 значение C(InCamera.RadialDistortion()[1])
47 Записывает в camera.k3 значение C(InCamera.RadialDistortion()[2])
50 Записывает в camera.p1 значение C(InCamera.TangentialDistortion()[1])
51 Записывает в camera.p2 значение C(InCamera.TangentialDistortion()[0])
53 Объявляет — Eigen::Map<Eigen::Matrix4<C>> mappedExtrinsics(camera.Extrinsics);
54 Записывает в mappedExtrinsics значение InCamera.Extrinsics().Matrix().template cast<C>()
55 Возвращает std::make_pair(InCamera.Label(), camera)
```

<a id="sym-496357"></a>

## TITAN_API_NAMESPACE::ReferenceAligner::ReferenceAligner

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ReferenceAligner.cpp, строка 11 · function

```
TITAN_API_NAMESPACE::ReferenceAligner::ReferenceAligner(Mesh<float> reference,BarycentricCoordinates<float> fr,BarycentricCoordinates<float> rr,BarycentricCoordinates<float> fl,BarycentricCoordinates<float> rl)
```

AST · строки 11–16

```
15 Инициализирует — : m_reference(reference), m_fr(fr), m_rr(rr), m_fl(fl), m_rl(rl)
16 Пустое тело функции.
```

<a id="sym-496358"></a>

## TITAN_API_NAMESPACE::ReferenceAligner::EstimateScaleAndRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ReferenceAligner.cpp, строка 18 · function

```
std::pair<float,Affine<float,3,3>> TITAN_API_NAMESPACE::ReferenceAligner::EstimateScaleAndRigid(const Eigen::Matrix3Xf & vertices) const
```

AST · строки 18–33

```
20 Объявляет — Eigen::Matrix<float, 3, -1> srcPts(3, 4);
21 Объявляет — Eigen::Matrix<float, 3, -1> targetPts(3, 4);
22 Записывает в targetPts.col(0) значение m_fr.template Evaluate<3>(m_reference.Vertices())
23 Записывает в targetPts.col(1) значение m_rr.template Evaluate<3>(m_reference.Vertices())
24 Записывает в targetPts.col(2) значение m_fl.template Evaluate<3>(m_reference.Vertices())
25 Записывает в targetPts.col(3) значение m_rl.template Evaluate<3>(m_reference.Vertices())
27 Записывает в srcPts.col(0) значение m_fr.template Evaluate<3>(vertices)
28 Записывает в srcPts.col(1) значение m_rr.template Evaluate<3>(vertices)
29 Записывает в srcPts.col(2) значение m_fl.template Evaluate<3>(vertices)
30 Записывает в srcPts.col(3) значение m_rl.template Evaluate<3>(vertices)
32 Возвращает Procrustes<float, 3>::AlignRigidAndScale(srcPts, targetPts)
```

<a id="sym-496359"></a>

## TITAN_API_NAMESPACE::ReferenceAligner::ReferenceAligner

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ReferenceAligner.h, строка 19 · prototype

```
TITAN_API_NAMESPACE::ReferenceAligner::ReferenceAligner(Mesh<float> reference,BarycentricCoordinates<float> fr,BarycentricCoordinates<float> rr,BarycentricCoordinates<float> fl,BarycentricCoordinates<float> rl)
```

[Разбор связанной реализации](symbols-0497.md#sym-496357)

<a id="sym-496360"></a>

## TITAN_API_NAMESPACE::ReferenceAligner::~ReferenceAligner

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ReferenceAligner.h, строка 25 · prototype

```
TITAN_API_NAMESPACE::ReferenceAligner::~ReferenceAligner()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-496361"></a>

## TITAN_API_NAMESPACE::ReferenceAligner::EstimateScaleAndRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/Internals/ReferenceAligner.h, строка 27 · prototype

```
std::pair<float,Affine<float,3,3>> TITAN_API_NAMESPACE::ReferenceAligner::EstimateScaleAndRigid(const Eigen::Matrix3Xf & vertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496358)

<a id="sym-496362"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 21 · function

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData()
```

AST · строки 21–23

```
21 Инициализирует — : m(new FaceTrackingLandmarkData::Private())
23 Пустое тело функции.
```

<a id="sym-496363"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::~FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 25 · function

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::~FaceTrackingLandmarkData()
```

AST · строки 25–28

```
27 Операция — delete m
```

<a id="sym-496364"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 30 · function

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData(const FaceTrackingLandmarkData & other)
```

AST · строки 30–36

```
30 Инициализирует — : m(new FaceTrackingLandmarkData::Private())
33 Записывает в m->PointsData значение other.m->PointsData
34 Записывает в m->ConfidenceData значение other.m->ConfidenceData
35 Записывает в m->Dim значение other.m->Dim
```

<a id="sym-496365"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::swap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 38 · function

```
void TITAN_API_NAMESPACE::FaceTrackingLandmarkData::swap(FaceTrackingLandmarkData & other)
```

Передаёт управление std::swap с аргументами m, other.m. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает std::swap(m, other.m)
```

<a id="sym-496366"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 40 · function

```
FaceTrackingLandmarkData & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =(const FaceTrackingLandmarkData & other)
```

Границы Ctags · строки 40–40

```
40 Возвращает *this = FaceTrackingLandmarkData(other)
```

<a id="sym-496367"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 42 · function

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData(FaceTrackingLandmarkData && other)
```

Передаёт управление swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает swap(other)
```

<a id="sym-496368"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 47 · function

```
FaceTrackingLandmarkData & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =(FaceTrackingLandmarkData && other)
```

Границы Ctags · строки 47–51

```
49 Вызывает swap(other)
50 Возвращает *this
```

<a id="sym-496369"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::ConfidenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 53 · function

```
const std::vector<float> & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::ConfidenceData() const
```

Границы Ctags · строки 53–56

```
55 Возвращает m->ConfidenceData
```

<a id="sym-496370"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 58 · function

```
const std::vector<float> & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsData() const
```

Границы Ctags · строки 58–61

```
60 Возвращает m->PointsData
```

<a id="sym-496371"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::NumPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 63 · function

```
int32_t TITAN_API_NAMESPACE::FaceTrackingLandmarkData::NumPoints() const
```

AST · строки 63–66

```
65 Возвращает int32_t(m->ConfidenceData.size())
```

<a id="sym-496372"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsDimension

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 68 · function

```
int32_t TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsDimension() const
```

Возвращает результат int32_t с аргументами m->Dim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает int32_t(m->Dim)
```

<a id="sym-496373"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.cpp, строка 73 · function

```
FaceTrackingLandmarkData TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create(const float * PointsData,const float * ConfidenceData,int32_t NumPoints,int32_t Dim)
```

AST · строки 73–90

```
75 Объявляет — FaceTrackingLandmarkData Out;
76 Объявляет — const int32_t totalPoints = NumPoints * Dim;
77 Вызывает Out.m->PointsData.resize(totalPoints)
78 Записывает в Out.m->Dim значение Dim
79 Вызывает memcpy(Out.m->PointsData.data(), PointsData, sizeof(float) * totalPoints)
80 Если (ConfidenceData)
82   Вызывает Out.m->ConfidenceData.resize(NumPoints)
83   Вызывает memcpy(Out.m->ConfidenceData.data(), ConfidenceData, sizeof(float) * NumPoints)
85 Иначе
87   Записывает в Out.m->ConfidenceData значение std::vector<float>(NumPoints, 1.0f)
89 Возвращает Out
```

<a id="sym-496374"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 20 · prototype

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData()
```

[Разбор связанной реализации](symbols-0497.md#sym-496362)

<a id="sym-496375"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::~FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 21 · prototype

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::~FaceTrackingLandmarkData()
```

[Разбор связанной реализации](symbols-0497.md#sym-496363)

<a id="sym-496376"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 22 · prototype

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData(const FaceTrackingLandmarkData & other)
```

[Разбор связанной реализации](symbols-0497.md#sym-496364)

<a id="sym-496377"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 23 · prototype

```
FaceTrackingLandmarkData & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =(const FaceTrackingLandmarkData & other)
```

[Разбор связанной реализации](symbols-0497.md#sym-496366)

<a id="sym-496378"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::swap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 24 · prototype

```
void TITAN_API_NAMESPACE::FaceTrackingLandmarkData::swap(FaceTrackingLandmarkData &)
```

[Разбор связанной реализации](symbols-0497.md#sym-496365)

<a id="sym-496379"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 25 · prototype

```
TITAN_API_NAMESPACE::FaceTrackingLandmarkData::FaceTrackingLandmarkData(FaceTrackingLandmarkData &&)
```

[Разбор связанной реализации](symbols-0497.md#sym-496367)

<a id="sym-496380"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 26 · prototype

```
FaceTrackingLandmarkData & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::operator =(FaceTrackingLandmarkData &&)
```

[Разбор связанной реализации](symbols-0497.md#sym-496368)

<a id="sym-496381"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::ConfidenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 28 · prototype

```
const std::vector<float> & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::ConfidenceData() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496369)

<a id="sym-496382"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 29 · prototype

```
const std::vector<float> & TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsData() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496370)

<a id="sym-496383"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::NumPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 31 · prototype

```
int32_t TITAN_API_NAMESPACE::FaceTrackingLandmarkData::NumPoints() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496371)

<a id="sym-496384"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsDimension

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 32 · prototype

```
int32_t TITAN_API_NAMESPACE::FaceTrackingLandmarkData::PointsDimension() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496372)

<a id="sym-496385"></a>

## TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/LandmarkData.h, строка 35 · prototype

```
FaceTrackingLandmarkData TITAN_API_NAMESPACE::FaceTrackingLandmarkData::Create(const float * PointsData,const float * ConfidenceData,int32_t NumPoints,int32_t Dim)
```

[Разбор связанной реализации](symbols-0497.md#sym-496373)

Комментарий исходника

```
! Create FaceTrackingLandmarkData from a float array and optional confidence data.
```

<a id="sym-496386"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::GetSymmetricIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 64 · function

```
std::vector<int> TITAN_API_NAMESPACE::__anoned9be1390111::GetSymmetricIndices(const std::vector<int> & vertexIndices,const std::vector<int> & symmetry)
```

AST · строки 64–95

```
66 Объявляет — std::vector<int> out(vertexIndices.size(), -1);
67 Если (symmetry.size() > 0)
69   Цикл — for (size_t j = 0; j < vertexIndices.size(); ++j)
71     Объявляет — const int vID = vertexIndices[j];
72     Если (vID < 0)
75       Записывает в out[j] значение static_cast<int>(j)
76       Переходит к следующей итерации — continue;
78     Объявляет — const int sym_vID = symmetry[vID];
79     Если (sym_vID == vID)
81       Записывает в out[j] значение (int)j
83     Иначе
85       Объявляет — const int sym_j = GetItemIndex(vertexIndices, sym_vID);
86       Записывает в out[j] значение sym_j
87       Если (sym_j < 0)
89         Вызывает CARBON_CRITICAL("symmetries are defined but landmarks are not symmetric: {} vs {}", vID, sym_vID)
94 Возвращает out
```

<a id="sym-496387"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::DmtLandmarkData::GetSymmetricIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 110 · function

```
int TITAN_API_NAMESPACE::__anoned9be1390111::DmtLandmarkData::GetSymmetricIndex(int idx) const
```

AST · строки 110–113

```
112 Возвращает (idx >= 0 && idx < (int)vertexIndices.size() && symmetries.size() == vertexIndices.size()) ? symmetries[idx] : -1
```

<a id="sym-496388"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::DmtLandmarkData::IsSelfSymmetric

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 115 · function

```
bool TITAN_API_NAMESPACE::__anoned9be1390111::DmtLandmarkData::IsSelfSymmetric(int idx) const
```

AST · строки 115–118

```
117 Возвращает (GetSymmetricIndex(idx) == idx)
```

<a id="sym-496389"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::DmtGizmoData::GetSymmetricIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 127 · function

```
int TITAN_API_NAMESPACE::__anoned9be1390111::DmtGizmoData::GetSymmetricIndex(int idx) const
```

AST · строки 127–130

```
129 Возвращает (idx >= 0 && idx < (int)vertexIndices.size() && symmetries.size() == vertexIndices.size()) ? symmetries[idx] : -1
```

<a id="sym-496390"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::DmtGizmoData::HasSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 132 · function

```
bool TITAN_API_NAMESPACE::__anoned9be1390111::DmtGizmoData::HasSymmetry() const
```

AST · строки 132–132

```
132 Возвращает vertexIndices.size() == symmetries.size()
```

<a id="sym-496391"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::LoadLandmarksAndGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 190 · function

```
bool TITAN_API_NAMESPACE::__anoned9be1390111::LoadLandmarksAndGizmos(const std::string & filename,const RigGeometry<float> & rigGeometry,const PatchBlendModel<float> & patchBlendModel,const std::vector<int> & symmetries,DmtGizmoData & dmtGizmoData,DmtLandmarkData & dmtLandmarkData)
```

AST · строки 190–251

```
197 Если (!FMetaHumanFileResourceLoader::ResourceExists(filename))
199   Вызывает LOG_ERROR("Failed to load mesh landmarks. File not existing on specified path.")
200   Возвращает false
203 Объявляет — const int meshIndex = 0;
204 Объявляет — const std::string meshName = rigGeometry.GetMeshName(meshIndex);
206 Объявляет — auto meshLandmarks = std::make_shared<MeshLandmarks<float>>();
207 Объявляет — auto json = FMetaHumanFileResourceLoader::GetJsonElementForFile(filename);
208 Вызывает meshLandmarks->DeserializeJson(json, rigGeometry.GetMesh(meshName), meshName)
210 Объявляет — const auto landmarkIndicesSet = meshLandmarks->GetAllVertexIndices();
211 Объявляет — const auto landmarksByName = meshLandmarks->LandmarksBarycentricCoordinates();
213 Если (landmarkIndicesSet.size() != landmarksByName.size())
215   Вызывает CARBON_CRITICAL("LoadLandmarks failed. Landmarks for DMT file currently only supports basic landmarks.")
218 Объявляет — const int numRegions = patchBlendModel.NumPatches();
221 Записывает в dmtGizmoData значение DmtGizmoData()
222 Записывает в dmtLandmarkData значение DmtLandmarkData()
224 Записывает в dmtGizmoData.vertexIndices значение std::vector<int>(numRegions, -1)
225 Вызывает dmtLandmarkData.vertexIndices.clear()
227 Перебор — for (auto [name, baryCoord] : landmarksByName)
229   Если (name.find("landmark") != std::string::npos)
231     Вызывает dmtLandmarkData.vertexIndices.push_back(baryCoord.Index(0))
233   Если (name.find("gizmo") != std::string::npos)
235     Цикл — for (int r = 0; r < numRegions; ++r)
237       Объявляет — auto regionName = patchBlendModel.PatchName(r);
238       Объявляет — std::string jsonRegionName = name.substr(6, name.size());
239       Если (jsonRegionName == regionName)
241         Записывает в dmtGizmoData.vertexIndices[r] значение baryCoord.Index(0)
247 Записывает в dmtLandmarkData.symmetries значение GetSymmetricIndices(dmtLandmarkData.vertexIndices, symmetries)
248 Записывает в dmtGizmoData.symmetries значение GetSymmetricIndices(dmtGizmoData.vertexIndices, symmetries)
250 Возвращает true
```

<a id="sym-496392"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 263 · prototype

```
void TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::Init(const RigGeometry<float> & bodyRigGeometry,const RigGeometry<float> & faceRigGeometry,const std::string & faceJointName)
```

[Разбор связанной реализации](symbols-0497.md#sym-496398)

Комментарий исходника

```
Initialize the the face to body skinning object recording the common joints between the body and face rig and creating
the appropriate skinning matrices for the joints as well as all meshes.
@param bodyRigGeometry  Specifies the body joint rig.
@param faceRigGeometry  Specifies the face joint rig as well as the skinning weights for all meshes.
```

<a id="sym-496393"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromBodyJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 266 · prototype

```
Eigen::Matrix<float,3,-1> TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromBodyJoints(Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyJointPositions) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496399)

Комментарий исходника

```
! Extracts the common joints of face and body based on input body joints.
```

<a id="sym-496394"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromFaceJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 268 · prototype

```
Eigen::Matrix<float,3,-1> TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromFaceJoints(Eigen::Ref<const Eigen::Matrix<float,3,-1>> faceJointPositions) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496400)

<a id="sym-496395"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 270 · prototype

```
void TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateJoints(Eigen::Ref<Eigen::Matrix<float,3,-1>> faceJoints,const Eigen::Matrix<float,3,-1> & jointDeltas) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496401)

<a id="sym-496396"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 272 · prototype

```
void TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateVertices(int meshIndex,Eigen::Ref<Eigen::Matrix<float,3,-1>> faceVertices,const Eigen::Matrix<float,3,-1> & jointDeltas) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496402)

<a id="sym-496397"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::MainFaceJointIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 274 · function

```
int TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::MainFaceJointIndex() const
```

AST · строки 274–274

```
274 Возвращает m_faceJointIndex
```

<a id="sym-496398"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 285 · function

```
void TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::Init(const RigGeometry<float> & bodyRigGeometry,const RigGeometry<float> & faceRigGeometry,const std::string & faceJointName)
```

AST · строки 285–345

```
287 Вызывает m_bodyJointIndices.clear()
288 Вызывает m_faceJointIndices.clear()
290 Объявляет — const int numFaceJoints = faceRigGeometry.GetJointRig().NumJoints();
293 Объявляет — std::vector<int> selectionIndices(numFaceJoints, -1);
294 Цикл — for (int jointIndex = 0; jointIndex < numFaceJoints; ++jointIndex)
296   Объявляет — const std::string jointName = faceRigGeometry.GetJointRig().GetJointNames()[jointIndex];
297   Объявляет — const int bodyJointIndex = GetItemIndex(bodyRigGeometry.GetJointRig().GetJointNames(), jointName);
298   Если (bodyJointIndex >= 0)
300     Записывает в selectionIndices[jointIndex] значение (int)m_faceJointIndices.size()
301     Если (jointName == faceJointName)
303       Записывает в m_faceJointIndex значение (int)m_faceJointIndices.size()
305     Вызывает m_faceJointIndices.push_back(jointIndex)
306     Вызывает m_bodyJointIndices.push_back(bodyJointIndex)
311 Объявляет — std::vector<Eigen::Triplet<float>> triplets;
312 Цикл — for (int jointIndex = 0; jointIndex < numFaceJoints; ++jointIndex)
314   Если (selectionIndices[jointIndex] >= 0)
316     Вызывает triplets.push_back(Eigen::Triplet<float>(jointIndex, selectionIndices[jointIndex], 1.0f))
318   Иначе
320     Объявляет — int parentIndex = faceRigGeometry.GetJointRig().GetParentIndex(jointIndex);
321     Цикл с условием — while (parentIndex >= 0)
323       Если (selectionIndices[parentIndex] >= 0)
325         Вызывает triplets.push_back(Eigen::Triplet<float>(jointIndex, selectionIndices[parentIndex], 1.0f))
326         Выходит из ближайшего цикла или switch — break;
328       Записывает в parentIndex значение faceRigGeometry.GetJointRig().GetParentIndex(parentIndex)
330     Если (parentIndex < 0)
332       Вызывает LOG_ERROR("face joint does not have a valid parent joint that has a mapping to the body")
337 Записывает в m_jointOffsetMatrix значение Eigen::SparseMatrix<float>(numFaceJoints, m_faceJointIndices.size())
338 Вызывает m_jointOffsetMatrix.setFromTriplets(triplets.begin(), triplets.end())
340 Вызывает m_jointOffsetSkinningMatrices.clear()
341 Цикл — for (int meshIndex = 0; meshIndex < faceRigGeometry.NumMeshes(); ++meshIndex)
343   Вызывает m_jointOffsetSkinningMatrices.push_back(faceRigGeometry.GetJointRig().GetSkinningWeights(faceRigGeometry.GetMeshName(meshIndex)) * m_jointOffsetMatrix)
```

<a id="sym-496399"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromBodyJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 347 · function

```
Eigen::Matrix<float,3,-1> TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromBodyJoints(Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyJointPositions) const
```

Возвращает результат bodyJointPositions с аргументами Eigen::all, m_bodyJointIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает bodyJointPositions(Eigen::all, m_bodyJointIndices)
```

<a id="sym-496400"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromFaceJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 352 · function

```
Eigen::Matrix<float,3,-1> TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::ExtractCommonJointsFromFaceJoints(Eigen::Ref<const Eigen::Matrix<float,3,-1>> faceJointPositions) const
```

Возвращает результат faceJointPositions с аргументами Eigen::all, m_faceJointIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает faceJointPositions(Eigen::all, m_faceJointIndices)
```

<a id="sym-496401"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 357 · function

```
void TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateJoints(Eigen::Ref<Eigen::Matrix<float,3,-1>> faceJoints,const Eigen::Matrix<float,3,-1> & jointDeltas) const
```

AST · строки 357–368

```
359 Если (jointDeltas.cols() != m_jointOffsetMatrix.cols())
361   Вызывает CARBON_CRITICAL("joint deltas size is invalid")
363 Если (faceJoints.cols() != m_jointOffsetMatrix.rows())
365   Вызывает CARBON_CRITICAL("face joints size is invalid: {} vs {}", faceJoints.cols(), m_jointOffsetMatrix.rows())
367 Обновляет faceJoints операцией += с jointDeltas * m_jointOffsetMatrix.transpose()
```

<a id="sym-496402"></a>

## TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 370 · function

```
void TITAN_API_NAMESPACE::__anoned9be1390111::FaceToBodySkinning::UpdateVertices(int meshIndex,Eigen::Ref<Eigen::Matrix<float,3,-1>> faceVertices,const Eigen::Matrix<float,3,-1> & jointDeltas) const
```

AST · строки 370–381

```
372 Если (jointDeltas.cols() != m_jointOffsetSkinningMatrices[meshIndex].cols())
374   Вызывает CARBON_CRITICAL("joint deltas size is invalid")
376 Если (faceVertices.cols() != m_jointOffsetSkinningMatrices[meshIndex].rows())
378   Вызывает CARBON_CRITICAL("face vertices size is invalid")
380 Обновляет faceVertices операцией += с jointDeltas * m_jointOffsetSkinningMatrices[meshIndex].transpose()
```

<a id="sym-496403"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 459 · prototype

```
const std::shared_ptr<const PatchBlendModel<float>::State> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::State() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496408)

Комментарий исходника

```
! @return current state, either combined or face
```

<a id="sym-496404"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateCombinedState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 462 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateCombinedState()
```

[Разбор связанной реализации](symbols-0497.md#sym-496409)

Комментарий исходника

```
! Update the combined state from face and body state
```

<a id="sym-496405"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateBodyDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 465 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateBodyDeltas()
```

[Разбор связанной реализации](symbols-0497.md#sym-496411)

Комментарий исходника

```
! Update the body delta based on the current scale
```

<a id="sym-496406"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::GetBodyModelVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 468 · prototype

```
Eigen::Matrix<float,3,-1> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::GetBodyModelVertices() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496410)

Комментарий исходника

```
! @return the body model vertices (scaled and transformed to the body position
```

<a id="sym-496407"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 471 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateVertexDeltas(const std::shared_ptr<PatchBlendModel<float>::State> & state,const std::map<int,Eigen::Matrix3Xf> & canonicalMeshVertices)
```

[Разбор связанной реализации](symbols-0497.md#sym-496412)

Комментарий исходника

```
! Update the vertex deltas
```

<a id="sym-496408"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 558 · function

```
const std::shared_ptr<const PatchBlendModel<float>::State> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::State() const
```

Границы Ctags · строки 558–561

```
560 Возвращает faceState
```

<a id="sym-496409"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateCombinedState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 563 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateCombinedState()
```

Границы Ctags · строки 563–614

```
565 Если (bodyState && evaluateBodyState)
567   Объявляет — auto newCombinedState = std::make_shared<PatchBlendModel<float>::State>(*faceState);
568   Если (settings->UseCompatibilityEvaluation())
570     Цикл — for (int regionId = 0; regionId < newCombinedState->NumPatches(); ++regionId)
572       Вызывает newCombinedState->SetPatchScale(regionId, faceState->PatchScale(regionId) * bodyState->PatchScale(regionId))
573       Вызывает newCombinedState->SetPatchPcaWeights(regionId, faceState->PatchPcaWeights(regionId) + bodyState->PatchPcaWeights(regionId))
574       Вызывает newCombinedState->SetPatchTranslation(regionId, faceState->PatchTranslation(regionId) + bodyState->PatchTranslation(regionId) - mhcApi->m->patchBlendModel->PatchCenterOfGravity(regionId))
575       Вызывает newCombinedState->SetPatchRotation(regionId, faceState->PatchRotation(regionId) * bodyState->PatchRotation(regionId))
576       Объявляет — const auto& faceVertexDeltas = faceState->PatchVertexDeltas(regionId);
577       Объявляет — const auto& bodyVertexDeltas = bodyState->PatchVertexDeltas(regionId);
578       Если (faceVertexDeltas.cols() > 0 && bodyVertexDeltas.cols() > 0)
579         Вызывает newCombinedState->SetPatchVertexDeltas(regionId, faceVertexDeltas + bodyVertexDeltas)
580       Иначе
580         Если (faceVertexDeltas.cols() > 0)
581           Вызывает newCombinedState->SetPatchVertexDeltas(regionId, faceVertexDeltas)
582         Иначе
582           Если (bodyVertexDeltas.cols() > 0)
583             Вызывает newCombinedState->SetPatchVertexDeltas(regionId, bodyVertexDeltas)
585   Иначе
586     Объявляет — const Eigen::Matrix3Xf Vertices = mhcApi->m->patchBlendModel->DeformedVertices(*newCombinedState);
587     Объявляет — Eigen::Matrix3Xf vertexDeltas = newCombinedState->EvaluateVertexDeltas(*mhcApi->m->patchBlendModel);
588     Объявляет — const int offset = mhcApi->m->patchBlendModelDataManipulator->NumJoints();
589     Объявляет — const Eigen::Matrix3Xf BodyVertices = mhcApi->m->patchBlendModel->DeformedVertices(*bodyState);
590     Объявляет — auto it = mhcApi->m->masks.find(BodyBlendMaskName);
591     Если (it != mhcApi->m->masks.end())
593       Перебор — for (const auto& [vID, alpha] : it->second.NonzeroVerticesAndWeights())
595         Объявляет — auto FaceVertex = Vertices.col(offset + vID);
596         Объявляет — auto FaceVertexDelta = vertexDeltas.col(offset+vID);
597         Объявляет — auto BodyVertex = BodyVertices.col(offset + vID);
598         Объявляет — auto TargetVertex = alpha * BodyVertex + (1.0f - alpha) * FaceVertex;
599         Записывает в vertexDeltas.col(offset + vID) значение (TargetVertex - FaceVertex + FaceVertexDelta)
602     Вызывает newCombinedState->BakeVertexDeltas(vertexDeltas, *mhcApi->m->patchBlendModel)
604   Записывает в combinedState значение newCombinedState
605   Записывает в combinedScale значение faceScale * bodyScale
607 Иначе
611   Вызывает combinedState.reset()
612   Записывает в combinedScale значение faceScale
```

<a id="sym-496410"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::GetBodyModelVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 616 · function

```
Eigen::Matrix<float,3,-1> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::GetBodyModelVertices() const
```

Границы Ctags · строки 616–643

```
618 Если (bodyJointPositions && bodyState)
621   Объявляет — Eigen::Matrix3Xf vertices = mhcApi->m->patchBlendModel->DeformedVertices(*bodyState);
624   Обновляет vertices операцией *= с combinedScale
627   Объявляет — int numFacesJoints = mhcApi->m->archetypeFaceGeometry ? mhcApi->m->archetypeFaceGeometry->GetJointRig().NumJoints() : 0;
628   Объявляет — Eigen::Matrix3Xf commonFaceJoints = mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromFaceJoints(vertices.leftCols(numFacesJoints));
629   Объявляет — Eigen::Matrix3Xf commonBodyJoints = mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromBodyJoints(*bodyJointPositions);
630   Объявляет — Eigen::Matrix3Xf faceToBodyJointDeltas = commonBodyJoints - commonFaceJoints;
633   Объявляет — const int meshIndex = 0;
634   Объявляет — auto faceRange = mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
635   Вызывает mhcApi->m->faceToBodySkinning->UpdateVertices(meshIndex, vertices.block(0, faceRange.first, 3, faceRange.second - faceRange.first), faceToBodyJointDeltas)
637   Возвращает vertices.block(0, faceRange.first, 3, faceRange.second - faceRange.first)
639 Иначе
641   Возвращает Eigen::Matrix<float, 3, -1>()
```

<a id="sym-496411"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateBodyDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 645 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateBodyDeltas()
```

Границы Ctags · строки 645–660

```
647 Если (bodyJointPositions && bodyFaceVertices && bodyState)
649   Объявляет — Eigen::Matrix<float, 3, -1> bodyModelVertices = GetBodyModelVertices();
652   Объявляет — auto newBodyDeltas = std::make_shared<Eigen::Matrix<float, 3, -1>>(3, bodyFaceVertices->cols());
653   Записывает в *newBodyDeltas значение *bodyFaceVertices - bodyModelVertices
654   Записывает в bodyDeltas значение newBodyDeltas
656 Иначе
658   Вызывает bodyDeltas.reset()
```

<a id="sym-496412"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 662 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Private::UpdateVertexDeltas(const std::shared_ptr<PatchBlendModel<float>::State> & state,const std::map<int,Eigen::Matrix3Xf> & canonicalMeshVertices)
```

Границы Ctags · строки 662–691

```
665 Цикл — for (int id = 0; id < mhcApi->m->patchBlendModel->NumPatches(); ++id)
667   Вызывает state->SetPatchVertexDeltas(id, Eigen::Matrix<float, 3, -1>())
670 Объявляет — const Eigen::Matrix3Xf modelVertices = mhcApi->m->patchBlendModel->DeformedVertices(*state);
671 Объявляет — Eigen::Matrix3Xf vertexDeltas = Eigen::Matrix3Xf::Zero(3, modelVertices.cols());
672 Объявляет — int currentPos = mhcApi->m->patchBlendModelDataManipulator->NumJoints();
673 Цикл — for (int i = 0; i < (int)mhcApi->m->modelMeshIds.size(); ++i)
675   Объявляет — int meshIndex = mhcApi->m->modelMeshIds[i];
676   Объявляет — auto range = mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
677   Объявляет — auto size = range.second - range.first;
678   Объявляет — auto it = canonicalMeshVertices.find(meshIndex);
679   Если (it != canonicalMeshVertices.end())
681     Объявляет — const auto& assetVertices = it->second;
682     Если (size != (int)assetVertices.cols())
684       Вызывает CARBON_CRITICAL("asset vertices size is not correct")
686     Записывает в vertexDeltas.block(0, currentPos, 3, size) значение assetVertices - modelVertices.block(0, currentPos, 3, size)
688   Обновляет currentPos операцией += с size
690 Вызывает state->BakeVertexDeltas(vertexDeltas, *mhcApi->m->patchBlendModel)
```

<a id="sym-496413"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 693 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI()
```

AST · строки 693–696

```
694 Инициализирует — : m(new Private())
695 Пустое тело функции.
```

<a id="sym-496414"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::~MetaHumanCreatorAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 698 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::~MetaHumanCreatorAPI()
```

AST · строки 698–701

```
700 Операция — delete m
```

<a id="sym-496415"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 703 · function

```
std::shared_ptr<MetaHumanCreatorAPI> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi(dna::Reader * InDnaReader,const char * InMhcDataPath,int numThreads,dna::Reader * InBodyDnaReader)
```

AST · строки 703–1268

```
708 Защищённый блок — try
710   Операция — TITAN_RESET_ERROR
711   Вызывает TITAN_CHECK_OR_RETURN(InDnaReader, nullptr, "dna archetype is not valid")
712   Объявляет — dna::BinaryStreamReader* Impl = static_cast<dna::BinaryStreamReader*>(InDnaReader);
713   Вызывает TITAN_CHECK_OR_RETURN(Impl, nullptr, "dna archetype implementation is not valid")
714   Вызывает TITAN_CHECK_OR_RETURN(InMhcDataPath, nullptr, "model path is not valid")
716   Объявляет — const std::string PCAModelDescriptionPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "uemhc_rig_calibration_data.json");
717   Объявляет — const std::string PresetsPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "presets.json");
718   Объявляет — const std::string LandmarksPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "landmarks_config.json");
719   Объявляет — const std::string SymmetryPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "symmetry.json");
720   Объявляет — const std::string MasksPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "masks_face.json");
721   Объявляет — const std::string FaceSurfaceJointsMappingPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "surface_joints_face.json");
722   Объявляет — const std::string BodyJointsMappingPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "surface_joints_body.json");
723   Объявляет — const std::string EyelashesVariantsPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "eyelashes_variants.binary");
724   Объявляет — const std::string TeethVariantsPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "teeth_variants.binary");
725   Объявляет — const std::string SpeciesVariantsPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "species_variants.binary");
726   Объявляет — const std::string HFVariantsPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "hf_variants.binary");
727   Объявляет — const std::string FaceLodGenerationConfigPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "face_lod_generation.binary");
728   Объявляет — const std::string VolumetricJointsConfigPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "volumetric_joints.json");
729   Объявляет — const std::string AssetGenerationConfigPath = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "asset_generation.binary");
730   Объявляет — const std::string inputSkinningWeightsConfigJsonFilename = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "skinningWeightsConfig.json");
731   Объявляет — const std::string boundsConfigFilename = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "bounds_config.json");
732   Объявляет — const std::string faceTrackingLandmarksFilename = FMetaHumanFileResourceLoader::GetResolvedPathForFile(InMhcDataPath, "face_landmarks.json");
734   Объявляет — std::shared_ptr<MetaHumanCreatorAPI> mhcApi(new MetaHumanCreatorAPI);
736   Если (numThreads != 0)
738     Записывает в mhcApi->m->threadPool значение std::make_shared<TaskThreadPool>(numThreads)
741   Записывает в mhcApi->m->patchBlendModel значение std::make_shared<PatchBlendModel<float>>(mhcApi->m->threadPool)
742   Записывает в mhcApi->m->rigCalibrationModelData значение std::make_shared<ModelData>()
743   Записывает в mhcApi->m->lodGenerationData значение nullptr
745   Если (FMetaHumanFileResourceLoader::ResourceExists(PCAModelDescriptionPath))
747     Объявляет — RigCalibrationDatabaseDescription databaseDescriptionLoader;
748     Вызывает databaseDescriptionLoader.Load(PCAModelDescriptionPath)
749     Вызывает mhcApi->m->rigCalibrationModelData->Load(databaseDescriptionLoader, /*loadBlendshapes=*/false)
750     Если (databaseDescriptionLoader.GetModelMeshIds().empty())
752       Вызывает mhcApi->m->modelMeshIds.resize(Impl->getMeshIndicesForLOD(0).size())
753       Вызывает std::iota(mhcApi->m->modelMeshIds.begin(), mhcApi->m->modelMeshIds.end(), 0)
755     Иначе
757       Записывает в mhcApi->m->modelMeshIds значение databaseDescriptionLoader.GetModelMeshIds()
759     Вызывает mhcApi->m->lod0MeshIds.resize(Impl->getMeshIndicesForLOD(0).size())
760     Вызывает std::iota(mhcApi->m->lod0MeshIds.begin(), mhcApi->m->lod0MeshIds.end(), 0)
762   Иначе
764     Объявляет — const std::string neutralName = "Neutral";
765     Объявляет — const std::string neutralModelFilename = (std::filesystem::path(InMhcDataPath) / "geo_and_bindpose.pca").string();
766     Объявляет — std::map<std::string, std::shared_ptr<IdentityBlendModel<float, -1>>> models;
767     Записывает в models[neutralName] значение std::make_shared<IdentityBlendModel<float, -1>>()
768     Вызывает models[neutralName]->LoadModelBinary(neutralModelFilename)
769     Вызывает mhcApi->m->rigCalibrationModelData->Set(models, neutralName, {}, {}, {}, {}, {})
771   Объявляет — const auto& neutralIdentityModel = mhcApi->m->rigCalibrationModelData->GetModel(mhcApi->m->rigCalibrationModelData->GetNeutralName());
772   Вызывает mhcApi->m->patchBlendModel->LoadFromIdentityModel(neutralIdentityModel)
773   Объявляет — std::vector<int> patchModelSymmetries(mhcApi->m->patchBlendModel->NumVertices(), -1);
774   Записывает в mhcApi->m->patchBlendModelDataManipulator значение std::make_shared<PatchBlendModelDataManipulator<float>>(Impl)
776   Объявляет — auto baseVert = mhcApi->m->patchBlendModel->BaseVertices();
778   Объявляет — const auto& meshIds = mhcApi->m->modelMeshIds;
779   Объявляет — int numFaceTeethEyeVerts = 0;
780   Цикл — for (size_t meshIdx = 0; meshIdx < meshIds.size(); ++meshIdx)
782     Объявляет — const auto& curMeshRange = mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIds[meshIdx]);
783     Обновляет numFaceTeethEyeVerts операцией += с curMeshRange.second - curMeshRange.first
785   Объявляет — auto faceMeshRange = mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
786   Объявляет — const size_t numFaceVert = faceMeshRange.second - faceMeshRange.first;
787   Объявляет — std::vector<int> faceIndices(numFaceVert);
788   Вызывает std::iota(faceIndices.begin(), faceIndices.end(), faceMeshRange.first)
789   Объявляет — std::vector<int> faceTeethEyeIndices(numFaceTeethEyeVerts);
790   Вызывает std::iota(faceTeethEyeIndices.begin(), faceTeethEyeIndices.end(), faceMeshRange.first)
791   Записывает в mhcApi->m->facePatchBlendModel значение mhcApi->m->patchBlendModel->Reduce(faceIndices)
792   Записывает в mhcApi->m->faceTeethEyesPatchBlendModel значение mhcApi->m->patchBlendModel->Reduce(faceTeethEyeIndices)
794   Объявляет — const Eigen::Matrix<float, 3, -1> baseVertices = mhcApi->m->patchBlendModel->BaseVertices();
796   Объявляет — auto rigGeometry = std::make_shared<RigGeometry<float>>();
797   Вызывает TITAN_CHECK_OR_RETURN(rigGeometry->Init(Impl, true), nullptr, "cannot load rig geometry")
799   Если (FMetaHumanFileResourceLoader::ResourceExists(inputSkinningWeightsConfigJsonFilename))
801     Объявляет — JsonElement skinningWeightsConfigJson;
802     Защищённый блок — try
804       Записывает в skinningWeightsConfigJson значение FMetaHumanFileResourceLoader::GetJsonElementForFile(inputSkinningWeightsConfigJsonFilename)
806       Обработчик исключения — catch (const std::exception& e)
808         Вызывает CARBON_CRITICAL("Failed to load skinning weights config file: {}, error: {}", inputSkinningWeightsConfigJsonFilename, e.what())
811     Если (skinningWeightsConfigJson.Contains("body_falloff_weights_map") && skinningWeightsConfigJson["body_falloff_weights_map"].IsObject())
813       Объявляет — bool bLoadedMasks = LoadNeckFalloffMasks<float>(skinningWeightsConfigJson["body_falloff_weights_map"], *rigGeometry, mhcApi->m->headVertexSkinningWeightsMasks);
814       Если (!bLoadedMasks)
816         Вызывает CARBON_CRITICAL("Failed to parse neck falloff masks from skinning weight config: {}", inputSkinningWeightsConfigJsonFilename)
819     Иначе
821       Вызывает CARBON_CRITICAL("Failed to find element body_falloff_weights_map in skinning weight config: {}", inputSkinningWeightsConfigJsonFilename)
823     Если (skinningWeightsConfigJson.Contains("neck_seam_snap_config") && skinningWeightsConfigJson["neck_seam_snap_config"].IsObject())
825       Объявляет — NeckSeamSnapConfig<float> snapConfig;
827       Объявляет — bool bLoaded = snapConfig.ReadJson(skinningWeightsConfigJson["neck_seam_snap_config"]);
828       Если (!bLoaded)
830         Вызывает LOG_ERROR("Failed to read neck_seam_snap_config from skinning weight config: {}", inputSkinningWeightsConfigJsonFilename)
834       Если (mhcApi->m->archetypeBodyGeometry)
836         Если (!snapConfig.IsValidForCombinedBodyAndFaceRigs(*mhcApi->m->archetypeBodyGeometry, *rigGeometry))
838           Вызывает CARBON_CRITICAL("neck_seam_snap_config is not valid for supplied body and face rig geometry")
842       Записывает в mhcApi->m->neckBodySnapConfig значение snapConfig.GetLodNeckSeamSnapConfigs()
844     Иначе
846       Вызывает CARBON_CRITICAL("Failed to find element neck_seam_snap_config in skinning weight config: {}", inputSkinningWeightsConfigJsonFilename)
849     Если (skinningWeightsConfigJson.Contains("barycentric_coordinates_for_odd_lods") && skinningWeightsConfigJson["barycentric_coordinates_for_odd_lods"].IsObject())
851       Объявляет — BarycentricCoordinatesForOddLods<float> bcs;
852       Объявляет — bool bLoaded = bcs.ReadJson(skinningWeightsConfigJson["barycentric_coordinates_for_odd_lods"]);
853       Если (!bLoaded)
855         Вызывает LOG_ERROR("Failed to read barycentric_coordinates_for_odd_lods from skinning weight config: {}", inputSkinningWeightsConfigJsonFilename)
858       Записывает в mhcApi->m->barycentricCoordinatesForOddLods значение bcs.GetBarycentricCoordinatesForOddLods()
860     Иначе
862       Вызывает CARBON_CRITICAL("Failed to find element barycentric_coordinates_for_odd_lods in skinning weight config: {}", inputSkinningWeightsConfigJsonFilename)
866   Записывает в mhcApi->m->archetypeFaceGeometry значение rigGeometry
867   Вызывает mhcApi->m->archetypeTriangulatedMeshes.resize(rigGeometry->NumMeshes())
868   Цикл — for (int meshIndex = 0; meshIndex < rigGeometry->NumMeshes(); ++meshIndex)
870     Записывает в mhcApi->m->archetypeTriangulatedMeshes[meshIndex] значение mhcApi->m->archetypeFaceGeometry->GetMesh(meshIndex)
871     Вызывает mhcApi->m->archetypeTriangulatedMeshes[meshIndex].Triangulate()
874   Записывает в mhcApi->m->jointNameToIndex значение rigutils::JointNameToIndexMap(*rigGeometry)
876   Объявляет — const int faceMeshIndex = 0;
877   Объявляет — const std::string faceMeshName = rigGeometry->GetMeshName(faceMeshIndex);
878   Записывает в mhcApi->m->faceArchetypeMesh значение std::make_shared<Mesh<float>>(rigGeometry->GetMesh(faceMeshIndex))
880   Если (FMetaHumanFileResourceLoader::ResourceExists(MasksPath))
882     Объявляет — const JsonElement vertexWeightsJson = FMetaHumanFileResourceLoader::GetJsonElementForFile(MasksPath);
883     Записывает в mhcApi->m->masks значение VertexWeights<float>::LoadAllVertexWeights(vertexWeightsJson, rigGeometry->GetMesh(faceMeshIndex).NumVertices())
886   Объявляет — auto it = mhcApi->m->masks.find(FaceFitMaskName);
887   Если (it == mhcApi->m->masks.end())
889     Записывает в mhcApi->m->masks[FaceFitMaskName] значение VertexWeights<float>(faceMeshRange.second - faceMeshRange.first, 1)
893   Если (FMetaHumanFileResourceLoader::ResourceExists(VolumetricJointsConfigPath) || FMetaHumanFileResourceLoader::ResourceExists(FaceSurfaceJointsMappingPath))
895     Записывает в mhcApi->m->bindPoseJointsCalculation значение std::make_shared<BindPoseJointsCalculation>()
898   Если (FMetaHumanFileResourceLoader::ResourceExists(VolumetricJointsConfigPath))
900     Объявляет — const JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(VolumetricJointsConfigPath);
901     Вызывает mhcApi->m->bindPoseJointsCalculation->LoadVolumetricJointsJson(json)
903   Если (FMetaHumanFileResourceLoader::ResourceExists(FaceSurfaceJointsMappingPath))
905     Объявляет — const JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(FaceSurfaceJointsMappingPath);
906     Вызывает mhcApi->m->bindPoseJointsCalculation->LoadSurfaceJointsMapFromJson(json)
911   Объявляет — auto fastPatchModelFitting = std::make_shared<FastPatchModelFitting<float>>();
912   Вызывает fastPatchModelFitting->Init(mhcApi->m->facePatchBlendModel, mhcApi->m->threadPool)
915   Объявляет — auto it = mhcApi->m->masks.find(BodyFitMaskName);
916   Если (it != mhcApi->m->masks.end())
918     Вызывает fastPatchModelFitting->UpdateMask(it->second)
921   Записывает в mhcApi->m->fastPatchModelFitting значение fastPatchModelFitting
923   Объявляет — auto meshSmoothing = std::make_shared<MeshSmoothing<float>>();
924   Вызывает meshSmoothing->SetTopology(rigGeometry->GetMesh(faceMeshIndex), /*identityWeight=*/0.44f, /*step=*/1.0f)
927   Объявляет — auto it = mhcApi->m->masks.find(DeltaMushMaskName);
928   Если (it != mhcApi->m->masks.end())
930     Вызывает meshSmoothing->SetWeights(it->second.Weights())
933   Записывает в mhcApi->m->meshSmoothing значение meshSmoothing
935   Если (FMetaHumanFileResourceLoader::ResourceExists(PresetsPath))
937     Объявляет — const JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(PresetsPath);
938     Вызывает mhcApi->m->presets.clear()
939     Перебор — for (const auto& [name, obj] : json.Object())
941       Объявляет — auto state = std::shared_ptr<State>(new State);
942       Объявляет — auto pmState = std::make_shared<PatchBlendModel<float>::State>();
943       Вызывает pmState->FromJson(obj)
944       Если (pmState->NumPatches() != mhcApi->m->patchBlendModel->NumPatches())
946         Вызывает LOG_WARNING("invalid preset {}", name)
947         Переходит к следующей итерации — continue;
949       Объявляет — bool valid = true;
950       Цикл — for (int regionIndex = 0; regionIndex < pmState->NumPatches(); ++regionIndex)
952         Обновляет valid операцией &= с (pmState->PatchPcaWeights(regionIndex).size() == mhcApi->m->patchBlendModel->NumPcaModesForPatch(regionIndex))
954       Если (!valid)
956         Вызывает LOG_WARNING("invalid preset {}", name)
957         Переходит к следующей итерации — continue;
959       Записывает в state->m->faceState значение pmState
960       Записывает в mhcApi->m->presets[name] значение state
964   Объявляет — const JsonElement symmetryJson = FMetaHumanFileResourceLoader::GetJsonElementForFile(SymmetryPath);
965   Если (symmetryJson.Contains("symmetry"))
967     Если (symmetryJson["symmetry"].IsObject())
969       Записывает в mhcApi->m->symmetries значение symmetryJson["symmetry"].Get<std::map<std::string, std::vector<int>>>()[faceMeshName]
971     Иначе
973       Записывает в mhcApi->m->symmetries значение symmetryJson["symmetry"].Get<std::vector<int>>()
976   Если (mhcApi->m->symmetries.size() > 0)
978     Объявляет — const int vertexOffset = mhcApi->m->patchBlendModelDataManipulator->NumJoints();
979     Цикл — for (size_t k = 0; k < mhcApi->m->symmetries.size(); ++k)
981       Записывает в patchModelSymmetries[k + vertexOffset] значение mhcApi->m->symmetries[k] + vertexOffset
985   Вызывает mhcApi->m->bodySurfaceJointMap.clear()
986   Если (FMetaHumanFileResourceLoader::ResourceExists(BodyJointsMappingPath))
988     Объявляет — const JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(BodyJointsMappingPath);
989     Если (json.Contains("joint_correspondence"))
991       Перебор — for (const auto& element : json["joint_correspondence"].Array())
993         Объявляет — const std::string jointName = element["joint_name"].String();
994         Объявляет — const int jointIndex = rigGeometry->GetJointRig().GetJointIndex(jointName);
995         Объявляет — const int vID = element["vID"].Get<int>();
996         Если (vID < rigGeometry->GetMesh(0).NumVertices())
998           Вызывает mhcApi->m->bodySurfaceJointMap.push_back({ jointIndex, rigGeometry->GetJointRig().NumJoints() + vID })
1004   Объявляет — auto defaultSettings = std::make_shared<MetaHumanCreatorAPI::Settings>();
1005   Записывает в defaultSettings->m->evaluationSettings.regionHfScales значение Eigen::VectorXf::Ones(mhcApi->m->patchBlendModel->NumPatches())
1006   Записывает в defaultSettings->m->evaluationSettings.regionVertexDeltaScales значение Eigen::VectorXf::Ones(mhcApi->m->patchBlendModel->NumPatches())
1007   Объявляет — auto defaultDmtGizmoData = std::make_shared<DmtGizmoData>();
1008   Объявляет — auto defaultDmtLandmarkData = std::make_shared<DmtLandmarkData>();
1010   Вызывает LoadLandmarksAndGizmos(LandmarksPath, *rigGeometry, *mhcApi->m->patchBlendModel, mhcApi->m->symmetries, *defaultDmtGizmoData, *defaultDmtLandmarkData)
1012   Записывает в defaultSettings->m->dmtSettings.symmetricDmt значение defaultDmtGizmoData->HasSymmetry()
1013   Цикл — for (int idx = 0; idx < mhcApi->m->patchBlendModel->NumPatches(); ++idx)
1015     Если (StringToLower(mhcApi->m->patchBlendModel->PatchName(idx)) == "neck")
1017       Записывает в defaultSettings->m->fittingSettings.fixedRegion значение idx
1018       Записывает в defaultSettings->m->bodyFitSettings.fixedRegion значение idx
1022   Объявляет — auto defaultState = std::shared_ptr<MetaHumanCreatorAPI::State>(new MetaHumanCreatorAPI::State());
1024   Записывает в defaultState->m->faceState значение std::make_shared<PatchBlendModel<float>::State>(mhcApi->m->patchBlendModel->CreateState())
1025   Объявляет — auto dmtModel = std::make_shared<DmtModel<float>>(mhcApi->m->patchBlendModel, patchModelSymmetries, mhcApi->m->threadPool);
1026   Вызывает dmtModel->Init(defaultDmtLandmarkData->vertexIndices, mhcApi->m->patchBlendModelDataManipulator->NumJoints(), defaultSettings->m->dmtSettings.singleRegionPerLandmark, defaultSettings->m->dmtSettings.dmtRegularization)
1031   Записывает в defaultState->m->dmtModel значение dmtModel
1032   Записывает в defaultState->m->settings значение defaultSettings
1033   Записывает в defaultState->m->dmtGizmoData значение defaultDmtGizmoData
1034   Записывает в defaultState->m->dmtLandmarkData значение defaultDmtLandmarkData
1035   Записывает в mhcApi->m->defaultState значение defaultState
1037   Объявляет — auto loadBlendModel = [](const std::string& filename) { if (FMetaHumanFileResourceLoader::ResourceExists(filename)) { auto model = std::make_shared<IdentityBlendModel<float>>(); if (model->LoadModelBinary(filename)) { return model; } else { CARBON_CRITICAL("failed to load model \"{}\"", filename); } } return std::shared_ptr<IdentityBlendModel<float>>(); };
1053   Объявляет — auto eyelashesVariants = loadBlendModel(EyelashesVariantsPath);
1054   Объявляет — auto teethVariants = loadBlendModel(TeethVariantsPath);
1055   Объявляет — auto speciesVariants = loadBlendModel(SpeciesVariantsPath);
1056   Если (eyelashesVariants)
1058     Записывает в mhcApi->m->variants["eyelashes"] значение eyelashesVariants
1060   Если (teethVariants)
1062     Записывает в mhcApi->m->variants["teeth"] значение teethVariants
1064   Если (speciesVariants)
1066     Записывает в mhcApi->m->variants["species"] значение speciesVariants
1069   Объявляет — auto hfVariants = loadBlendModel(HFVariantsPath);
1070   Если (hfVariants)
1072     Объявляет — auto faceRange = mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(faceMeshIndex);
1073     Объявляет — Eigen::MatrixXf hfMatrix = hfVariants->ModelMatrix()->toDense();
1074     Записывает в mhcApi->m->hfVariants значение hfMatrix.block(3 * faceRange.first, 0, 3 * (faceRange.second - faceRange.first), hfMatrix.cols())
1077   Если (FMetaHumanFileResourceLoader::ResourceExists(FaceLodGenerationConfigPath))
1079     Записывает в mhcApi->m->lodGenerationData значение std::make_shared<LodGeneration<float>>()
1080     Если (!mhcApi->m->lodGenerationData->LoadModelBinary(FaceLodGenerationConfigPath))
1082       Вызывает CARBON_CRITICAL("failed to load lod generation model \"{}\"", FaceLodGenerationConfigPath)
1084     Вызывает mhcApi->m->lodGenerationData->SetThreadPool(mhcApi->m->threadPool)
1086   Иначе
1088     Вызывает LOG_WARNING("No face lod generation config found; only lod 0 will be available")
1091   Объявляет — auto assetGenerationData = std::make_shared<AssetGeneration<float>>();
1092   Если (assetGenerationData->LoadModelBinary(AssetGenerationConfigPath))
1094     Вызывает assetGenerationData->SetThreadPool(mhcApi->m->threadPool)
1095     Записывает в mhcApi->m->assetGenerationData значение assetGenerationData
1097   Иначе
1099     Вызывает LOG_WARNING("failed to load asset generation model \"{}\"", AssetGenerationConfigPath)
1102   Если (InBodyDnaReader)
1104     Объявляет — dna::BinaryStreamReader* bodyStream = static_cast<dna::BinaryStreamReader*>(InBodyDnaReader);
1105     Объявляет — auto bodyRigGeometry = std::make_shared<RigGeometry<float>>();
1106     Вызывает TITAN_CHECK_OR_RETURN(bodyRigGeometry->Init(bodyStream, true), nullptr, "cannot load body rig geometry")
1107     Записывает в mhcApi->m->archetypeBodyGeometry значение bodyRigGeometry
1109     Записывает в mhcApi->m->faceBodyJointMapping значение skinningweightutils::CalculateFaceBodyJointMapping(rigGeometry->GetJointRig(), bodyRigGeometry->GetJointRig())
1110     Записывает в mhcApi->m->bodyFaceJointMapping значение skinningweightutils::CalculateBodyFaceJointMapping(rigGeometry->GetJointRig(), bodyRigGeometry->GetJointRig())
1113   Если (mhcApi->m->archetypeBodyGeometry)
1115     Объявляет — std::shared_ptr<FaceToBodySkinning> faceToBodySkinning = std::make_shared<FaceToBodySkinning>();
1116     Вызывает faceToBodySkinning->Init(*mhcApi->m->archetypeBodyGeometry, *mhcApi->m->archetypeFaceGeometry, HeadJointName)
1117     Записывает в mhcApi->m->faceToBodySkinning значение faceToBodySkinning
1120   Вызывает mhcApi->m->regionTranslationRanges.clear()
1121   Вызывает mhcApi->m->regionRotationRanges.clear()
1122   Вызывает mhcApi->m->regionScaleRanges.clear()
1123   Цикл — for (int i = 0; i < mhcApi->m->defaultState->m->faceState->NumPatches(); ++i)
1125     Объявляет — Eigen::Vector3f pos = mhcApi->m->defaultState->m->faceState->PatchTranslation(i);
1126     Объявляет — Eigen::Vector3f euler = mhcApi->m->defaultState->m->faceState->PatchRotationEulerDegrees(i);
1127     Объявляет — const float defaultTranslationRange = 0.1f;
1128     Объявляет — const float defaultRotationRange = 1.0f;
1129     Вызывает mhcApi->m->regionTranslationRanges.push_back({ pos - Eigen::Vector3f::Constant(defaultTranslationRange), pos + Eigen::Vector3f::Constant(defaultTranslationRange) })
1130     Вызывает mhcApi->m->regionRotationRanges.push_back({ euler - Eigen::Vector3f::Constant(defaultRotationRange), euler + Eigen::Vector3f::Constant(defaultRotationRange) })
1131     Вызывает mhcApi->m->regionScaleRanges.push_back({ 0.85f, 1.3f })
1133   Если (FMetaHumanFileResourceLoader::ResourceExists(boundsConfigFilename))
1135     Объявляет — const JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(boundsConfigFilename);
1136     Если (json.IsArray() && (int)json.Size() == mhcApi->m->patchBlendModel->NumPatches())
1138       Цикл — for (int i = 0; i < mhcApi->m->patchBlendModel->NumPatches(); ++i)
1140         Объявляет — Eigen::Vector3f minRange, maxRange;
1141         Вызывает io::FromJson(json[i][0], minRange)
1142         Вызывает io::FromJson(json[i][1], maxRange)
1143         Записывает в mhcApi->m->regionTranslationRanges[i].first значение minRange
1144         Записывает в mhcApi->m->regionTranslationRanges[i].second значение maxRange
1145         Если (json[i].Size() > 2)
1147           Вызывает io::FromJson(json[i][2], minRange)
1148           Вызывает io::FromJson(json[i][3], maxRange)
1149           Записывает в mhcApi->m->regionRotationRanges[i].first значение minRange
1150           Записывает в mhcApi->m->regionRotationRanges[i].second значение maxRange
1151           Записывает в mhcApi->m->regionScaleRanges[i].first значение json[i][4].Get<float>()
1152           Записывает в mhcApi->m->regionScaleRanges[i].second значение json[i][5].Get<float>()
1157   Иначе
1157     Если (mhcApi->m->presets.size() > 0)
1159       Перебор — for (const auto& [name, state] : mhcApi->m->presets)
1161         Цикл — for (int i = 0; i < mhcApi->m->defaultState->m->faceState->NumPatches(); ++i)
1163           Объявляет — Eigen::Vector3f pos = state->m->faceState->PatchTranslation(i);
1164           Объявляет — float scale = state->m->faceState->PatchScale(i);
1165           Объявляет — Eigen::Vector3f euler = state->m->faceState->PatchRotationEulerDegrees(i);
1167           Записывает в mhcApi->m->regionTranslationRanges[i].first значение mhcApi->m->regionTranslationRanges[i].first.array().min(pos.array())
1168           Записывает в mhcApi->m->regionTranslationRanges[i].second значение mhcApi->m->regionTranslationRanges[i].second.array().max(pos.array())
1169           Записывает в mhcApi->m->regionRotationRanges[i].first значение mhcApi->m->regionRotationRanges[i].first.array().min(euler.array())
1170           Записывает в mhcApi->m->regionRotationRanges[i].second значение mhcApi->m->regionRotationRanges[i].second.array().max(euler.array())
1171           Записывает в mhcApi->m->regionScaleRanges[i].first значение std::min(mhcApi->m->regionScaleRanges[i].first, scale)
1172           Записывает в mhcApi->m->regionScaleRanges[i].second значение std::max(mhcApi->m->regionScaleRanges[i].second, scale)
1195   Если (defaultDmtGizmoData->HasSymmetry())
1197     Объявляет — std::vector<std::pair<Eigen::Vector3f, Eigen::Vector3f>> newRegionTranslationRanges = mhcApi->m->regionTranslationRanges;
1198     Объявляет — std::vector<std::pair<Eigen::Vector3f, Eigen::Vector3f>> newRegionRotationRanges = mhcApi->m->regionRotationRanges;
1199     Объявляет — std::vector<std::pair<float, float>> newRegionScaleRanges = mhcApi->m->regionScaleRanges;
1200     Цикл — for (int i = 0; i < mhcApi->m->defaultState->m->faceState->NumPatches(); ++i)
1202       Объявляет — const int symmetricIndex = defaultDmtGizmoData->GetSymmetricIndex(i);
1203       Объявляет — auto symmetricSwap = [](const Eigen::Vector3f& p) -> Eigen::Vector3f { return Eigen::Vector3f(-p[0], p[1], p[2]); };
1208       Объявляет — const Eigen::Vector3f symmetricMinTranslation = symmetricSwap(mhcApi->m->regionTranslationRanges[symmetricIndex].first);
1209       Объявляет — const Eigen::Vector3f symmetricMaxTranslation = symmetricSwap(mhcApi->m->regionTranslationRanges[symmetricIndex].second);
1210       Объявляет — const Eigen::Vector3f symmetricMinRotation = -symmetricSwap(mhcApi->m->regionRotationRanges[symmetricIndex].first);
1211       Объявляет — const Eigen::Vector3f symmetricMaxRotation = -symmetricSwap(mhcApi->m->regionRotationRanges[symmetricIndex].second);
1213       Записывает в newRegionTranslationRanges[i].first значение 0.5f * (mhcApi->m->regionTranslationRanges[i].first.array() + symmetricMinTranslation.array().min(symmetricMaxTranslation.array()))
1214       Записывает в newRegionTranslationRanges[i].second значение 0.5f * (mhcApi->m->regionTranslationRanges[i].second.array() + symmetricMinTranslation.array().max(symmetricMaxTranslation.array()))
1215       Записывает в newRegionRotationRanges[i].first значение 0.5f * (mhcApi->m->regionRotationRanges[i].first.array() + symmetricMinRotation.array().min(symmetricMaxRotation.array()))
1216       Записывает в newRegionRotationRanges[i].second значение 0.5f * (mhcApi->m->regionRotationRanges[i].second.array() + symmetricMinRotation.array().max(symmetricMaxRotation.array()))
1217       Записывает в newRegionScaleRanges[i].first значение 0.5f * (mhcApi->m->regionScaleRanges[i].first + mhcApi->m->regionScaleRanges[symmetricIndex].first)
1218       Записывает в newRegionScaleRanges[i].second значение 0.5f * (mhcApi->m->regionScaleRanges[i].second + mhcApi->m->regionScaleRanges[symmetricIndex].second)
1220     Записывает в mhcApi->m->regionTranslationRanges значение newRegionTranslationRanges
1221     Записывает в mhcApi->m->regionRotationRanges значение newRegionRotationRanges
1222     Записывает в mhcApi->m->regionScaleRanges значение newRegionScaleRanges
1225   Записывает в mhcApi->m->neckRegionIndex значение -1
1226   Цикл — for (int i = 0; i < (int)mhcApi->m->patchBlendModel->PatchNames().size(); ++i)
1228     Если (mhcApi->m->patchBlendModel->PatchNames()[i] == "neck")
1230       Записывает в mhcApi->m->neckRegionIndex значение i
1234   Объявляет — const int numRegions = mhcApi->m->patchBlendModel->NumPatches();
1235   Вызывает mhcApi->m->isRegionNeighbor.resize(numRegions)
1236   Цикл — for (int i = 0; i < numRegions; ++i)
1238     Записывает в mhcApi->m->isRegionNeighbor[i] значение std::vector<bool>(numRegions, false)
1240   Перебор — for (const std::vector<std::tuple<int, int, float>>& vertexBlendWeights : mhcApi->m->patchBlendModel->BlendMatrix())
1242     Цикл — for (int i = 0; i < (int)vertexBlendWeights.size(); ++i)
1244       Объявляет — const int regionIndex1 = std::get<0>(vertexBlendWeights[i]);
1245       Цикл — for (int j = i + 1; j < (int)vertexBlendWeights.size(); ++j)
1247         Объявляет — const int regionIndex2 = std::get<0>(vertexBlendWeights[j]);
1248         Записывает в mhcApi->m->isRegionNeighbor[regionIndex1][regionIndex2] значение true
1249         Записывает в mhcApi->m->isRegionNeighbor[regionIndex2][regionIndex1] значение true
1255   Записывает в mhcApi->m->faceTrackingLandmarks значение std::make_shared<MeshLandmarks<float>>()
1256   Если (FMetaHumanFileResourceLoader::ResourceExists(faceTrackingLandmarksFilename))
1258     Вызывает mhcApi->m->faceTrackingLandmarks->Load(faceTrackingLandmarksFilename, rigGeometry->GetMesh(faceMeshIndex))
1261   Возвращает mhcApi
1263   Обработчик исключения — catch (const std::exception& e)
1265     Вызывает TITAN_SET_ERROR(-1, fmt::format("failure to initialize: {}", e.what()).c_str())
1266     Возвращает nullptr
```

<a id="sym-496416"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi::__anoned9be1390202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1038 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi::__anoned9be1390202(const std::string& filename)
```

Лямбда AST · строки 1038–1052

```
1037 Захват лямбды — []
1039 Если (FMetaHumanFileResourceLoader::ResourceExists(filename))
1041   Объявляет — auto model = std::make_shared<IdentityBlendModel<float>>();
1042   Если (model->LoadModelBinary(filename))
1044     Возвращает model
1046   Иначе
1048     Вызывает CARBON_CRITICAL("failed to load model \"{}\"", filename)
1051 Возвращает std::shared_ptr<IdentityBlendModel<float>>()
```

<a id="sym-496417"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi::__anoned9be1390302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1204 · function

```
Eigen::Vector3f TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi::__anoned9be1390302(const Eigen::Vector3f& p)
```

Лямбда AST · строки 1204–1206

```
1203 Захват лямбды — []
1205 Возвращает Eigen::Vector3f(-p[0], p[1], p[2])
```

<a id="sym-496418"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1270 · function

```
void TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetNumThreads(int numThreads)
```

Передаёт управление m->threadPool->SetNumThreads с аргументами numThreads. Сам вызов записан как отдельная инструкция.

AST · строки 1270–1270

```
1270 Вызывает m->threadPool->SetNumThreads(numThreads)
```

<a id="sym-496419"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1272 · function

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumThreads() const
```

AST · строки 1272–1275

```
1274 Возвращает (int)m->threadPool->NumThreads()
```

<a id="sym-496420"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1277 · function

```
std::shared_ptr<MetaHumanCreatorAPI::State> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateState() const
```

AST · строки 1277–1297

```
1279 Защищённый блок — try
1281   Операция — TITAN_RESET_ERROR
1282   Объявляет — auto state = std::shared_ptr<MetaHumanCreatorAPI::State>(new MetaHumanCreatorAPI::State());
1283   Записывает в state->m->mhcApi значение shared_from_this()
1284   Записывает в state->m->faceState значение m->defaultState->m->faceState
1285   Записывает в state->m->settings значение m->defaultState->m->settings
1286   Записывает в state->m->dmtModel значение m->defaultState->m->dmtModel
1287   Записывает в state->m->dmtGizmoData значение m->defaultState->m->dmtGizmoData
1288   Записывает в state->m->dmtLandmarkData значение m->defaultState->m->dmtLandmarkData
1289   Вызывает state->m->expressionActivations.reset()
1290   Возвращает state
1292   Обработчик исключения — catch (const std::exception& e)
1294     Вызывает TITAN_SET_ERROR(-1, fmt::format("failure to create state: {}", e.what()).c_str())
1295     Возвращает nullptr
```

<a id="sym-496421"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1299 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumVertices() const
```

AST · строки 1299–1302

```
1301 Возвращает m->patchBlendModelDataManipulator ? m->patchBlendModelDataManipulator->Size() : 0
```

<a id="sym-496422"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetLod0TriangleIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1304 · function

```
Eigen::Matrix<int,3,-1> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetLod0TriangleIndices() const
```

AST · строки 1304–1308

```
1306 Объявляет — constexpr int LodIndex = 0;
1307 Возвращает m->archetypeTriangulatedMeshes[LodIndex].Triangles()
```

<a id="sym-496423"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1310 · function

```
std::shared_ptr<PatchBlendModel<float>> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFacePatchBlendModel() const
```

AST · строки 1310–1313

```
1312 Возвращает m->facePatchBlendModel
```

<a id="sym-496424"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFaceTrackingLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1315 · function

```
std::shared_ptr<MeshLandmarks<float>> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFaceTrackingLandmarks() const
```

AST · строки 1315–1318

```
1317 Возвращает m->faceTrackingLandmarks
```

<a id="sym-496425"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1320 · function

```
const VertexWeights<float> * TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMask(const std::string & name) const
```

AST · строки 1320–1324

```
1322 Объявляет — auto it = m->masks.find(name);
1323 Возвращает (it != m->masks.end()) ? &it->second : nullptr
```

<a id="sym-496426"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNeckRegionIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1326 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNeckRegionIndex() const
```

AST · строки 1326–1329

```
1328 Возвращает m->neckRegionIndex
```

<a id="sym-496427"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1331 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumLOD0MeshVertices(HeadFitToTargetMeshes InMeshType) const
```

AST · строки 1331–1358

```
1333 Объявляет — int MeshIndex = -1;
1334 Выбор ветви — switch (InMeshType)
1336   Ветка HeadFitToTargetMeshes::Head
1337     Записывает в MeshIndex значение 0
1338     Выходит из ближайшего цикла или switch — break;
1340   Ветка HeadFitToTargetMeshes::RightEye
1341     Записывает в MeshIndex значение 4
1342     Выходит из ближайшего цикла или switch — break;
1344   Ветка HeadFitToTargetMeshes::LeftEye
1345     Записывает в MeshIndex значение 3
1346     Выходит из ближайшего цикла или switch — break;
1348   Ветка HeadFitToTargetMeshes::Teeth
1349     Записывает в MeshIndex значение 1
1350     Выходит из ближайшего цикла или switch — break;
1352   Ветка default
1353     Вызывает LOG_ERROR("Unknown mesh type")
1354     Возвращает -1
1357 Возвращает m->archetypeFaceGeometry->GetMesh(MeshIndex).NumVertices()
```

<a id="sym-496428"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertexSymmetries

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1360 · function

```
const std::vector<int> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertexSymmetries() const
```

Границы Ctags · строки 1360–1363

```
1362 Возвращает m->symmetries
```

<a id="sym-496429"></a>

## TITAN_API_NAMESPACE::DecodeExpressionModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1365 · function

```
Eigen::VectorXf TITAN_API_NAMESPACE::DecodeExpressionModelData(const Eigen::Matrix3Xf & evaluatedModelData)
```

AST · строки 1365–1385

```
1367 Объявляет — const int dof = 9;
1368 Объявляет — const int numTransformations = (int)evaluatedModelData.cols() / 3;
1369 Объявляет — Eigen::VectorXf flattened(numTransformations * dof);
1371 Объявляет — const Eigen::Matrix3Xf translation = evaluatedModelData.block<3, -1>(0, 0, 3, numTransformations);
1372 Объявляет — Eigen::Matrix3Xf rotation = evaluatedModelData.block<3, -1>(0, numTransformations, 3, numTransformations);
1373 Объявляет — const Eigen::Matrix3Xf scale = evaluatedModelData.block<3, -1>(0, 2 * numTransformations, 3, numTransformations);
1375 Записывает в rotation значение rotation.array() * (CARBON_PI / 180.0f)
1377 Цикл — for (int i = 0; i < numTransformations; ++i)
1379   Записывает в flattened.segment<3>(i * dof) значение translation.col(i)
1380   Записывает в flattened.segment<3>(i * dof + 3) значение rotation.col(i)
1381   Записывает в flattened.segment<3>(i * dof + 6) значение scale.col(i)
1384 Возвращает flattened
```

<a id="sym-496430"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1387 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate(const State & State,float * OutVertices) const
```

AST · строки 1387–1695

```
1389 Если (!OutVertices)
1391   Возвращает false
1394 Защищённый блок — try
1396   Операция — TITAN_RESET_ERROR
1397   Объявляет — Eigen::Matrix3Xf Vertices = Eigen::Matrix3Xf::Zero(3, m->patchBlendModelDataManipulator->Size());
1400   Объявляет — auto evaluationState = State.m->combinedState ? State.m->combinedState : State.m->faceState;
1401   Если (evaluationState)
1403     Объявляет — Eigen::VectorXf vertexDeltaScales;
1404     Если ((int)State.m->settings->m->evaluationSettings.regionVertexDeltaScales.size() == m->patchBlendModel->NumPatches())
1406       Записывает в vertexDeltaScales значение State.m->settings->m->evaluationSettings.regionVertexDeltaScales * State.m->settings->m->evaluationSettings.globalVertexDeltaScale
1408     Иначе
1410       Записывает в vertexDeltaScales значение Eigen::VectorXf::Constant(m->patchBlendModel->NumPatches(), State.m->settings->m->evaluationSettings.globalVertexDeltaScale)
1412     Объявляет — auto modelOutput = m->patchBlendModel->DeformedVertices(*evaluationState, vertexDeltaScales);
1413     Записывает в Vertices.leftCols(m->patchBlendModelDataManipulator->NumJoints()) значение modelOutput.leftCols(m->patchBlendModelDataManipulator->NumJoints())
1414     Объявляет — int currentPos = m->patchBlendModelDataManipulator->NumJoints();
1415     Перебор — for (int meshIndex : m->modelMeshIds)
1417       Объявляет — auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
1418       Объявляет — auto size = range.second - range.first;
1419       Записывает в Vertices.block(0, range.first, 3, size) значение modelOutput.block(0, currentPos, 3, size)
1420       Обновляет currentPos операцией += с size
1425   Если ((m->hfVariants.size() > 0) && (State.m->hfVariant >= 0) && (State.m->hfVariant < m->hfVariants.cols()) && m->meshSmoothing)
1428     Объявляет — auto faceRange = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
1429     Объявляет — Eigen::Matrix<float, 3, -1> faceVertices = Vertices(Eigen::all, Eigen::seq(faceRange.first, faceRange.second - 1));
1430     Вызывает m->meshSmoothing->Apply(faceVertices, State.m->settings->m->evaluationSettings.hfIterations)
1432     Объявляет — float globalScale = State.m->settings->m->evaluationSettings.globalHfScale;
1433     Обновляет faceVertices операцией += с m->hfVariants.col(State.m->hfVariant).reshaped(3, m->hfVariants.rows() / 3)
1434     Цикл — for (int vID = 0; vID < (int)faceVertices.cols(); ++vID)
1436       Объявляет — float weight = 0;
1437       Перебор — for (const auto& [regionId, _, regionWeight] : m->facePatchBlendModel->BlendMatrix()[vID])
1439         Обновляет weight операцией += с regionWeight * State.m->settings->m->evaluationSettings.regionHfScales[regionId]
1441       Объявляет — float perVertexScale = globalScale * weight;
1442       Записывает в Vertices.col(vID + faceRange.first) значение (1.0f - perVertexScale) * Vertices.col(vID + faceRange.first) + perVertexScale * faceVertices.col(vID)
1447   Если (State.m->combinedScale != 1.0f)
1449     Обновляет Vertices операцией *= с State.m->combinedScale
1454   Если (State.m->evaluateBodyState && State.m->settings->m->evaluationSettings.updateBodyJoints && State.m->bodyJointPositions)
1456     Объявляет — Eigen::Matrix<float, 3, -1> commonBodyJoints = m->faceToBodySkinning->ExtractCommonJointsFromBodyJoints(*State.m->bodyJointPositions);
1457     Объявляет — Eigen::Matrix<float, 3, -1> commonFaceJoints = m->faceToBodySkinning->ExtractCommonJointsFromFaceJoints(Vertices);
1458     Объявляет — Eigen::Matrix3Xf faceToBodyJointDeltas = commonBodyJoints - commonFaceJoints;
1459     Вызывает m->faceToBodySkinning->UpdateJoints(Vertices.leftCols(m->patchBlendModelDataManipulator->NumJoints()), faceToBodyJointDeltas)
1460     Перебор — for (int meshIndex : m->modelMeshIds)
1462       Объявляет — auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
1463       Вызывает m->faceToBodySkinning->UpdateVertices(meshIndex, Vertices.block(0, range.first, 3, range.second - range.first), faceToBodyJointDeltas)
1473   Если (State.m->m2mhDelta && State.m->m2mhDeltaScale != 0.0f)
1475     Объявляет — const auto faceRange = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
1476     Объявляет — const int numFaceVertices = faceRange.second - faceRange.first;
1477     Если ((int)State.m->m2mhDelta->cols() == numFaceVertices)
1479       Обновляет Vertices.block(0, faceRange.first, 3, numFaceVertices) операцией += с State.m->m2mhDeltaScale * (*State.m->m2mhDelta)
1482     Иначе
1484       Вызывает LOG_ERROR("M2MH delta size mismatch: {} vs face vertices {}", State.m->m2mhDelta->cols(), numFaceVertices)
1491   Если (State.m->evaluateBodyState)
1493     Объявляет — const int offset = m->patchBlendModelDataManipulator->NumJoints();
1494     Объявляет — auto it = m->masks.find(BodyBlendMaskName);
1495     Если (it != m->masks.end() && State.m->bodyDeltas)
1497       Перебор — for (const auto& [vID, alpha] : it->second.NonzeroVerticesAndWeights())
1499         Обновляет Vertices.col(offset + vID) операцией += с alpha * (*State.m->bodyDeltas).col(vID)
1505   Если (State.m->settings->m->evaluationSettings.useCanonicalBodyInEvaluation && State.m->canoncialBodyVertices)
1507     Объявляет — const auto faceRange = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
1508     Записывает в Vertices.block(0, faceRange.first, 3, faceRange.second - faceRange.first) значение *State.m->canoncialBodyVertices
1511   Объявляет — std::map<std::string, Eigen::Matrix<float, 3, -1>> lod0MeshVertices;
1514   Объявляет — const std::string teethVariantName = "teeth";
1515   Если (State.m->variantValues.size() > 0)
1517     Перебор — for (const auto& [variantType, variantValues] : State.m->variantValues)
1519       Если (variantType == teethVariantName)
1521         Объявляет — const int numVertices = m->variants[variantType]->NumVertices();
1522         Обновляет Vertices.leftCols(numVertices) операцией += с m->variants[variantType]->Evaluate(*variantValues)
1528   Если (m->lodGenerationData && State.m->settings->m->evaluationSettings.generateAssetsAndEvaluateAllLODs)
1531     Цикл — for (size_t i = 0; i < m->modelMeshIds.size(); ++i)
1533       Объявляет — int curMeshIndex = m->modelMeshIds[i];
1534       Объявляет — const auto& [start, end] = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(curMeshIndex);
1536       Записывает в lod0MeshVertices[m->archetypeFaceGeometry->GetMeshName(curMeshIndex)] значение (1.0 / State.m->combinedScale) * Vertices.block(0, start, 3, end - start)
1539     Если (m->assetGenerationData)
1542       Объявляет — std::map<std::string, Eigen::Matrix<float, 3, -1>> assetVertices;
1543       Объявляет — bool bGeneratedAssets = m->assetGenerationData->Apply(lod0MeshVertices, assetVertices);
1544       Если (!bGeneratedAssets)
1546         Вызывает LOG_ERROR("Failed to generate assets")
1547         Возвращает false
1551       Перебор — for (const auto& asset : assetVertices)
1553         Записывает в lod0MeshVertices[asset.first] значение asset.second
1554         Объявляет — int curMeshIndex = m->archetypeFaceGeometry->GetMeshIndex(asset.first);
1555         Объявляет — const auto& [start, end] = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(curMeshIndex);
1557         Записывает в Vertices.block(0, start, 3, end - start) значение State.m->combinedScale * asset.second
1560     Иначе
1562       Вызывает LOG_ERROR("No asset generation data present")
1563       Возвращает false
1569   Если (State.m->variantValues.size() > 0)
1571     Перебор — for (const auto& [variantType, variantValues] : State.m->variantValues)
1573       Если (variantType != teethVariantName)
1575         Объявляет — const int numVertices = m->variants[variantType]->NumVertices();
1576         Обновляет Vertices.leftCols(numVertices) операцией += с m->variants[variantType]->Evaluate(*variantValues)
1582   Если (m->lodGenerationData && State.m->settings->m->evaluationSettings.generateAssetsAndEvaluateAllLODs)
1584     Цикл — for (size_t i = 0; i < m->lodGenerationData->Lod0MeshNames().size(); ++i)
1586       Объявляет — int curMeshIndex = m->archetypeFaceGeometry->GetMeshIndex(m->lodGenerationData->Lod0MeshNames()[i]);
1587       Объявляет — const auto& [start, end] = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(curMeshIndex);
1588       Записывает в lod0MeshVertices[m->lodGenerationData->Lod0MeshNames()[i]] значение (1.0 / State.m->combinedScale) * Vertices.block(0, start, 3, end - start)
1591     Объявляет — std::map<std::string, Eigen::Matrix<float, 3, -1>> higherLodMeshVertices;
1592     Объявляет — bool bGeneratedLods = m->lodGenerationData->Apply(lod0MeshVertices, higherLodMeshVertices);
1593     Если (!bGeneratedLods)
1595       Вызывает LOG_ERROR("Failed to generate LODs")
1596       Возвращает false
1600     Перебор — for (const auto& lodMeshVertices : higherLodMeshVertices)
1602       Объявляет — int curMeshIndex = m->archetypeFaceGeometry->GetMeshIndex(lodMeshVertices.first);
1603       Объявляет — const auto& [start, end] = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(curMeshIndex);
1604       Записывает в Vertices.block(0, start, 3, end - start) значение State.m->combinedScale * lodMeshVertices.second
1609   Если (State.m->mhcApi->m->bindPoseJointsCalculation)
1611     Если (State.m->settings->m->evaluationSettings.updateFaceVolumetricJoints && (State.m->mhcApi->m->bindPoseJointsCalculation->VolumetricDataLoaded()))
1613       Объявляет — std::map<std::string, std::pair<int, int>> meshRanges;
1614       Перебор — for (const auto& meshId : m->archetypeFaceGeometry->GetMeshIndicesForLOD(0))
1616         Записывает в meshRanges[m->archetypeFaceGeometry->GetMeshName(meshId)] значение m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshId)
1618       Вызывает State.m->mhcApi->m->bindPoseJointsCalculation->UpdateVolumetric(Vertices, meshRanges, State.m->mhcApi->m->jointNameToIndex)
1622     Если (State.m->settings->m->evaluationSettings.updateFaceSurfaceJoints && (State.m->mhcApi->m->bindPoseJointsCalculation->SurfaceDataLoaded()))
1624       Вызывает State.m->mhcApi->m->bindPoseJointsCalculation->UpdateSurface(Vertices, m->patchBlendModelDataManipulator->NumJoints(), State.m->mhcApi->m->jointNameToIndex)
1628   Если (State.m->settings->m->evaluationSettings.updateBodySurfaceJoints && (State.m->mhcApi->m->bodySurfaceJointMap.size() > 0))
1630     Перебор — for (const auto& [jointIndex, vertexIdx] : State.m->mhcApi->m->bodySurfaceJointMap)
1632       Записывает в Vertices.col(jointIndex) значение Vertices.col(vertexIdx)
1636   Если (State.m->expressionActivations && !State.m->expressionActivations->empty())
1638     Объявляет — std::vector<Eigen::Ref<const Eigen::Matrix3Xf>> neutralMeshVertices;
1639     Цикл — for (int i = 0; i < m->patchBlendModelDataManipulator->GetNumMeshes(); ++i)
1641       Объявляет — auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(i);
1642       Вызывает neutralMeshVertices.push_back(Vertices(Eigen::all, Eigen::seq(range.first, range.second - 1)))
1645     Объявляет — const auto numMeshes = m->patchBlendModelDataManipulator->GetNumMeshes();
1646     Объявляет — std::vector<int> meshIndices(numMeshes);
1647     Вызывает std::iota(meshIndices.begin(), meshIndices.end(), 0)
1649     Вызывает m->archetypeFaceGeometry->SetRestPose(m->patchBlendModelDataManipulator->GetJointDeltas(Vertices), CoordinateSystem::World)
1650     Объявляет — Eigen::VectorXf combinedJointDeltas = Eigen::VectorXf::Zero(m->patchBlendModelDataManipulator->NumJoints() * 9);
1651     Перебор — for (const auto& [name, activation] : *State.m->expressionActivations)
1653       Объявляет — auto it = State.m->calibratedModelParameters->find(name);
1654       Если (it != State.m->calibratedModelParameters->end())
1656         Объявляет — const auto& expressionModel = m->rigCalibrationModelData->GetModel(name);
1657         Объявляет — const auto jointDeltas = expressionModel->Evaluate(it->second);
1658         Объявляет — const auto flattenedJointDeltas = DecodeExpressionModelData(jointDeltas);
1659         Обновляет combinedJointDeltas операцией += с activation * flattenedJointDeltas
1663     Объявляет — RigGeometry<float>::State state;
1664     Вызывает m->archetypeFaceGeometry->EvaluateWithPerMeshBlendshapes(DiffDataAffine<float, 3, 3> {}, DiffData<float>(combinedJointDeltas), std::vector<DiffDataMatrix<float, 3, -1>>(), meshIndices, neutralMeshVertices, state)
1671     Объявляет — const auto stateMeshIndices = state.MeshIndices();
1673     Цикл — for (int i = 0; i < m->archetypeFaceGeometry->GetJointRig().NumJoints(); ++i)
1675       Записывает в Vertices.col(i) значение state.GetWorldMatrix(i).block<3, 1>(0, 3)
1678     Объявляет — const auto resultVertices = state.MoveVertices();
1679     Цикл — for (int i = 0; i < (int)stateMeshIndices.size(); ++i)
1681       Объявляет — const int meshIndex = stateMeshIndices[i];
1682       Объявляет — const auto& [start, end] = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
1683       Записывает в Vertices.block(0, start, 3, end - start).noalias() значение resultVertices[i].Matrix()
1687   Вызывает std::memcpy(OutVertices, Vertices.data(), sizeof(float) * Vertices.size())
1689   Возвращает true
1691   Обработчик исключения — catch (const std::exception& e)
1693     Вызывает TITAN_HANDLE_EXCEPTION("failure to evaluate state: {}", e.what())
```

<a id="sym-496431"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::EvaluateNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1697 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::EvaluateNormals(const State & State,const Eigen::Matrix<float,3,-1> & InVertices,Eigen::Matrix<float,3,-1> & OutNormals,const std::vector<Eigen::Ref<const Eigen::Matrix<float,3,-1>>> & InBodyNormals) const
```

AST · строки 1697–1755

```
1699 Защищённый блок — try
1701   Операция — TITAN_RESET_ERROR
1702   Вызывает OutNormals.resize(3, m->patchBlendModelDataManipulator->Size())
1703   Вызывает OutNormals.setZero()
1705   Объявляет — std::vector<int> meshIndices;
1706   Если (State.m->settings->m->evaluationSettings.generateAssetsAndEvaluateAllLODs)
1708     Вызывает meshIndices.resize(m->archetypeFaceGeometry->NumMeshes())
1709     Вызывает std::iota(meshIndices.begin(), meshIndices.end(), 0)
1711   Иначе
1714     Записывает в meshIndices значение m->archetypeFaceGeometry->GetMeshIndicesForLOD(/*lod=*/0)
1717   Объявляет — auto computeNormals = [&](int start, int end) { for (int meshIndex = start; meshIndex < end; ++meshIndex) { auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex); m->archetypeTriangulatedMeshes[meshIndex].CalculateVertexNormalsRef( InVertices(Eigen::all, Eigen::seq(range.first, range.second - 1)), OutNormals(Eigen::all, Eigen::seq(range.first, range.second - 1)), VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/false, m->threadPool.get()); if ((int)InBodyNormals.size() > 0) { auto it = m->neckBodySnapConfig.find(m->archetypeFaceGeometry->GetMeshName(meshIndex)); if (it != m->neckBodySnapConfig.end()) { const auto& [bodyLod, snapConfig] = it->second; if (bodyLod < (int)InBodyNormals.size()) { // copy normals of neck seam for (size_t v = 0; v < snapConfig.sourceVertexIndices.size(); ++v) { OutNormals.col(range.first + snapConfig.targetVertexIndices[v]) = InBodyNormals[bodyLod].col(snapConfig.sourceVertexIndices[v]); } } } } } };
1745   Если (m->threadPool)
1746     Вызывает m->threadPool->AddTaskRangeAndWait((int)meshIndices.size(), computeNormals)
1747   Иначе
1748     Вызывает computeNormals(0, (int)meshIndices.size())
1749   Возвращает true
1751   Обработчик исключения — catch (const std::exception& e)
1753     Вызывает TITAN_HANDLE_EXCEPTION("failure to calculate normals: {}", e.what())
```

<a id="sym-496432"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::EvaluateNormals::__anoned9be1390402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1718 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::EvaluateNormals::__anoned9be1390402(int start, int end)
```

Лямбда AST · строки 1718–1744

```
1717 Захват лямбды — [&]
1719 Цикл — for (int meshIndex = start; meshIndex < end; ++meshIndex)
1721   Объявляет — auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
1722   Вызывает m->archetypeTriangulatedMeshes[meshIndex].CalculateVertexNormalsRef( InVertices(Eigen::all, Eigen::seq(range.first, range.second - 1)), OutNormals(Eigen::all, Eigen::seq(range.first, range.second - 1)), VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/false, m->threadPool.get())
1727   Если ((int)InBodyNormals.size() > 0)
1729     Объявляет — auto it = m->neckBodySnapConfig.find(m->archetypeFaceGeometry->GetMeshName(meshIndex));
1730     Если (it != m->neckBodySnapConfig.end())
1732       Объявляет — const auto& [bodyLod, snapConfig] = it->second;
1733       Если (bodyLod < (int)InBodyNormals.size())
1736         Цикл — for (size_t v = 0; v < snapConfig.sourceVertexIndices.size(); ++v)
1738           Записывает в OutNormals.col(range.first + snapConfig.targetVertexIndices[v]) значение InBodyNormals[bodyLod].col(snapConfig.sourceVertexIndices[v])
```

<a id="sym-496433"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1757 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertex(const float * InVertices,int DNAMeshIndex,int DNAVertexIndex,float OutVertexXYZ[3]) const
```

AST · строки 1757–1773

```
1759 Защищённый блок — try
1761   Операция — TITAN_RESET_ERROR
1762   Объявляет — int startIndex = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(DNAMeshIndex).first;
1763   Цикл — for (int k = 0; k < 3; ++k)
1765     Записывает в OutVertexXYZ[k] значение InVertices[3 * (startIndex + DNAVertexIndex) + k]
1767   Возвращает true
1769   Обработчик исключения — catch (const std::exception& e)
1771     Вызывает TITAN_HANDLE_EXCEPTION("failure to get vertex: {}", e.what())
```

<a id="sym-496434"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1775 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate(const State & State,Eigen::Matrix<float,3,-1> & OutVertices) const
```

AST · строки 1775–1788

```
1777 Защищённый блок — try
1779   Операция — TITAN_RESET_ERROR
1780   Вызывает OutVertices.resize(3, NumVertices())
1781   Вызывает Evaluate(State, OutVertices.data())
1782   Возвращает true
1784   Обработчик исключения — catch (const std::exception& e)
1786     Вызывает TITAN_HANDLE_EXCEPTION("failure to evaluate: {}", e.what())
```

<a id="sym-496435"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1790 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMeshVertices(const float * InVertices,int DNAMeshIndex,Eigen::Matrix<float,3,-1> & OutVertices) const
```

AST · строки 1790–1809

```
1792 Защищённый блок — try
1794   Операция — TITAN_RESET_ERROR
1795   Если (!InVertices)
1796     Возвращает false
1797   Если (!m || !m->patchBlendModelDataManipulator)
1798     Возвращает false
1799   Если (DNAMeshIndex < 0 || DNAMeshIndex >= m->patchBlendModelDataManipulator->GetNumMeshes())
1800     Возвращает false
1801   Объявляет — auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(DNAMeshIndex);
1802   Записывает в OutVertices значение Eigen::Map<const Eigen::Matrix<float, 3, -1>>(InVertices + 3 * range.first, 3, range.second - range.first)
1803   Возвращает true
1805   Обработчик исключения — catch (const std::exception& e)
1807     Вызывает TITAN_HANDLE_EXCEPTION("failure to get mesh vertices: {}", e.what())
```

<a id="sym-496436"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1811 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetBindPose(const float * InVertices,Eigen::Matrix<float,3,-1> & OutBindPose) const
```

AST · строки 1811–1827

```
1813 Защищённый блок — try
1815   Операция — TITAN_RESET_ERROR
1816   Если (!InVertices)
1817     Возвращает false
1818   Если (!m || !m->patchBlendModelDataManipulator)
1819     Возвращает false
1820   Записывает в OutBindPose значение Eigen::Map<const Eigen::Matrix<float, 3, -1>>(InVertices, 3, NumVertices()).leftCols(m->patchBlendModelDataManipulator->NumJoints())
1821   Возвращает true
1823   Обработчик исключения — catch (const std::exception& e)
1825     Вызывает TITAN_HANDLE_EXCEPTION("failure to get bind pose: {}", e.what())
```

<a id="sym-496437"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1829 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetParameters(const State & State,Eigen::VectorXf & OutParameters) const
```

AST · строки 1829–1841

```
1831 Защищённый блок — try
1833   Операция — TITAN_RESET_ERROR
1834   Записывает в OutParameters значение State.m->State()->SerializeToVector()
1835   Возвращает true
1837   Обработчик исключения — catch (const std::exception& e)
1839     Вызывает TITAN_HANDLE_EXCEPTION("failure to get state parameters: {}", e.what())
```

<a id="sym-496438"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1843 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetParameters(State & state,const Eigen::VectorXf & inParameters) const
```

AST · строки 1843–1858

```
1845 Защищённый блок — try
1847   Операция — TITAN_RESET_ERROR
1848   Объявляет — auto pbmStateConst = state.m->State();
1849   Объявляет — auto pbmState = std::const_pointer_cast<PatchBlendModel<float>::State>(pbmStateConst);
1850   Вызывает pbmState->DeserializeFromVector(inParameters)
1851   Вызывает state.m->UpdateCombinedState()
1852   Возвращает true
1854   Обработчик исключения — catch (const std::exception& e)
1856     Вызывает TITAN_HANDLE_EXCEPTION("failure to set state parameters: {}", e.what())
```

<a id="sym-496439"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetModelIdentifier

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1860 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetModelIdentifier(const State & State,std::string & OutIdentifier) const
```

AST · строки 1860–1872

```
1862 Защищённый блок — try
1864   Операция — TITAN_RESET_ERROR
1865   Записывает в OutIdentifier значение State.m->mhcApi->m->rigCalibrationModelData->GetModelVersionIdentifier()
1866   Возвращает true
1868   Обработчик исключения — catch (const std::exception& e)
1870     Вызывает TITAN_HANDLE_EXCEPTION("failure to get model identifier: {}", e.what())
```

<a id="sym-496440"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetPresetNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1874 · function

```
std::vector<std::string> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetPresetNames() const
```

AST · строки 1874–1882

```
1876 Объявляет — std::vector<std::string> names;
1877 Перебор — for (const auto& [name, _] : m->presets)
1879   Вызывает names.push_back(name)
1881 Возвращает names
```

<a id="sym-496441"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1884 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddPreset(const std::string & PresetName,std::shared_ptr<const State> & State)
```

AST · строки 1884–1908

```
1886 Защищённый блок — try
1888   Операция — TITAN_RESET_ERROR
1889   Если (PresetName.empty())
1891     Вызывает TITAN_HANDLE_EXCEPTION("Preset name cannot be empty.")
1893   Объявляет — auto it = m->presets.find(PresetName);
1894   Если (it != m->presets.end())
1896     Вызывает TITAN_HANDLE_EXCEPTION("Preset {} already exists.", PresetName)
1898   Иначе
1900     Записывает в m->presets[PresetName] значение State
1902   Возвращает true
1904   Обработчик исключения — catch (const std::exception& e)
1906     Вызывает TITAN_HANDLE_EXCEPTION("failure to add preset: {}", e.what())
```

<a id="sym-496442"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::RemovePreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1910 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::RemovePreset(const std::string & PresetName)
```

AST · строки 1910–1927

```
1912 Защищённый блок — try
1914   Операция — TITAN_RESET_ERROR
1915   Объявляет — auto it = m->presets.find(PresetName);
1916   Если (it == m->presets.end())
1918     Вызывает TITAN_HANDLE_EXCEPTION("No preset {}.", PresetName)
1920   Вызывает m->presets.erase(it)
1921   Возвращает true
1923   Обработчик исключения — catch (const std::exception& e)
1925     Вызывает TITAN_HANDLE_EXCEPTION("failure to remove preset: {}", e.what())
```

<a id="sym-496443"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumHFVariants

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1929 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumHFVariants() const
```

AST · строки 1929–1932

```
1931 Возвращает (int)m->hfVariants.cols()
```

<a id="sym-496444"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantTypes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1934 · function

```
std::vector<std::string> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantTypes() const
```

AST · строки 1934–1942

```
1936 Объявляет — std::vector<std::string> names;
1937 Перебор — for (const auto& [name, _] : m->variants)
1939   Вызывает names.push_back(name)
1941 Возвращает names
```

<a id="sym-496445"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1944 · function

```
std::vector<std::string> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantNames(const std::string & variantType) const
```

AST · строки 1944–1952

```
1946 Объявляет — auto it = m->variants.find(variantType);
1947 Если (it != m->variants.end())
1949   Возвращает it->second->ModeNames(0)
1951 Возвращает {}
```

<a id="sym-496446"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetExpressionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1954 · function

```
const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetExpressionNames() const
```

Возвращает результат m->rigCalibrationModelData->GetModelNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1954–1957

```
1956 Возвращает m->rigCalibrationModelData->GetModelNames()
```

<a id="sym-496447"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1959 · function

```
const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetRegionNames() const
```

Возвращает результат m->patchBlendModel->PatchNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1959–1962

```
1961 Возвращает m->patchBlendModel->PatchNames()
```

<a id="sym-496448"></a>

## TITAN_API_NAMESPACE::UpdateNeutralGeometry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1964 · function

```
void TITAN_API_NAMESPACE::UpdateNeutralGeometry(dna::Writer * InDna,const std::vector<Eigen::Matrix3Xf> & vertices,const Eigen::Matrix3Xf & localBindPoseJointTranslation)
```

AST · строки 1964–1972

```
1966 Цикл — for (int i = 0; i < (int)vertices.size(); ++i)
1968   Вызывает InDna->setVertexPositions((uint16_t)i, (dna::Position*)vertices[i].data(), (int)vertices[i].cols())
1971 Вызывает InDna->setNeutralJointTranslations((dna::Vector3*)localBindPoseJointTranslation.data(), (uint16_t)localBindPoseJointTranslation.cols())
```

<a id="sym-496449"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::UpdateFaceSkinWeightsFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 1974 · function

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::UpdateFaceSkinWeightsFromBody(const std::vector<std::pair<int,std::vector<Eigen::Triplet<float>>>> & InCombinedBodySkinWeights,const dna::Reader * InFaceDnaReader,dna::Writer * InOutDnaWriter) const
```

AST · строки 1974–2036

```
1976 Защищённый блок — try
1978   Объявляет — const dna::BinaryStreamReader* FaceImpl = static_cast<const dna::BinaryStreamReader*>(InFaceDnaReader);
1982   Объявляет — RigGeometry<float> rigGeometry;
1983   Объявляет — bool bInitialized = rigGeometry.Init(FaceImpl, true);
1984   Если (!bInitialized)
1986     Вызывает CARBON_CRITICAL("Failed to initialize face DNA rig geometry")
1989   Объявляет — const int numBodyJoints = m->archetypeBodyGeometry->GetJointRig().NumJoints();
1991   Объявляет — std::vector<SparseMatrix<float>> combinedBodySkinningWeights(InCombinedBodySkinWeights.size());
1992   Цикл — for (size_t lod = 0; lod < combinedBodySkinningWeights.size(); ++lod)
1994     Записывает в combinedBodySkinningWeights[lod] значение SparseMatrix<float>(InCombinedBodySkinWeights[lod].first, numBodyJoints)
1995     Вызывает combinedBodySkinningWeights[lod].setFromTriplets(InCombinedBodySkinWeights[lod].second.begin(), InCombinedBodySkinWeights[lod].second.end())
1998   Объявляет — std::vector<Eigen::Matrix<float, -1, -1>> updatedHeadSkinningWeights;
1999   Вызывает UpdateHeadMeshSkinningWeightsFromBody(rigGeometry, combinedBodySkinningWeights, m->neckBodySnapConfig, m->headVertexSkinningWeightsMasks, m->bodyFaceJointMapping, m->faceBodyJointMapping, m->barycentricCoordinatesForOddLods, updatedHeadSkinningWeights, m->threadPool)
2003   Объявляет — int lod = 0;
2004   Перебор — for (const auto& denseWeights : updatedHeadSkinningWeights)
2006     Объявляет — uint16_t headMeshIndex = (uint16_t)rigGeometry.HeadMeshIndex(lod);
2009     Цикл — for (int v = 0; v < denseWeights.rows(); ++v) // iterate over vertices in head
2011       Объявляет — std::vector<float> weights;
2012       Объявляет — std::vector<uint16_t> indices;
2014       Цикл — for (int j = 0; j < denseWeights.cols(); ++j)
2016         Если (std::fabs(denseWeights(v, j)) > std::numeric_limits<float>::min())
2018           Вызывает weights.push_back(denseWeights(v, j))
2019           Вызывает indices.emplace_back((uint16_t)j)
2023       Вызывает InOutDnaWriter->setSkinWeightsValues(headMeshIndex, v, weights.data(), (uint16_t)weights.size())
2024       Вызывает InOutDnaWriter->setSkinWeightsJointIndices(headMeshIndex, v, indices.data(), (uint16_t)indices.size())
2027     Операция — lod++
2030   Возвращает true
2032   Обработчик исключения — catch (const std::exception& e)
2034     Вызывает TITAN_HANDLE_EXCEPTION("failure updating head skinning weights from body: {}", e.what())
```

<a id="sym-496450"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SelectVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2038 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SelectVertex(const Eigen::Matrix<float,3,-1> & Vertices,const Eigen::Vector3f & Origin,const Eigen::Vector3f & Direction) const
```

AST · строки 2038–2075

```
2040 Объявляет — std::lock_guard<std::mutex> lock(m->meshQuery.mutex);
2042 Если (!m->meshQuery.aabbTree.get())
2044   Объявляет — int totalTriangles = 0;
2045   Перебор — for (int meshIndex : m->modelMeshIds)
2047     Обновляет totalTriangles операцией += с m->archetypeTriangulatedMeshes[meshIndex].NumTriangles()
2049   Вызывает m->meshQuery.triangles.resize(3, totalTriangles)
2050   Объявляет — int triOffset = 0;
2051   Перебор — for (int meshIndex : m->modelMeshIds)
2053     Объявляет — const int numTriangles = m->archetypeTriangulatedMeshes[meshIndex].NumTriangles();
2054     Объявляет — auto range = m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
2055     Записывает в m->meshQuery.triangles(Eigen::all, Eigen::seqN(triOffset, numTriangles)) значение m->archetypeTriangulatedMeshes[meshIndex].Triangles().array() + range.first
2056     Обновляет triOffset операцией += с numTriangles
2058   Записывает в m->meshQuery.aabbTree значение std::make_shared<AABBTree<float>>(Vertices.transpose(), m->meshQuery.triangles.transpose())
2060 Иначе
2062   Вызывает m->meshQuery.aabbTree->Update((const float*)Vertices.data(), m->threadPool.get())
2064 Объявляет — auto [tID, bc, dist] = m->meshQuery.aabbTree->intersectRay(Origin.transpose(), Direction.transpose());
2065 Если (tID >= 0)
2067   Объявляет — int bestK = 0;
2068   Объявляет — const Eigen::Matrix3f triangleVertices = Vertices(Eigen::all, m->meshQuery.triangles.col(tID).transpose());
2069   Объявляет — const Eigen::Vector3f intersection = triangleVertices * bc.transpose();
2070   Объявляет — const Eigen::RowVector3f distPerVertex = (triangleVertices.colwise() - intersection).colwise().norm();
2071   Вызывает distPerVertex.minCoeff(&bestK)
2072   Возвращает m->meshQuery.triangles.col(tID)[bestK]
2074 Возвращает -1
```

<a id="sym-496451"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2077 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::StateToDna(const State & State,dna::Writer * InOutDnaWriter) const
```

AST · строки 2077–2114

```
2079 Защищённый блок — try
2081   Объявляет — Eigen::Matrix<float, 3, -1> Vertices(3, NumVertices());
2082   Если (!Evaluate(State, Vertices.data()))
2084     Возвращает false
2087   Объявляет — std::vector<Eigen::Matrix3Xf> ModelVertices;
2088   Цикл — for (int i = 0; i < m->patchBlendModelDataManipulator->GetNumMeshes(); ++i)
2090     Вызывает ModelVertices.push_back(m->patchBlendModelDataManipulator->GetMeshVertices(Vertices, i))
2093   Объявляет — auto bindPoseJointPositions = m->patchBlendModelDataManipulator->GetJointDeltas(Vertices);
2095   Объявляет — std::vector<epic::nls::Affine<float, 3, 3>> jointWorldTransforms;
2096   Цикл — for (int i = 0; i < m->archetypeFaceGeometry->GetJointRig().NumJoints(); ++i)
2098     Объявляет — epic::nls::Affine<float, 3, 3> jointWorldTransform(m->archetypeFaceGeometry->GetBindMatrix(i));
2099     Вызывает jointWorldTransform.SetTranslation(bindPoseJointPositions.col(i))
2100     Вызывает jointWorldTransforms.push_back(jointWorldTransform)
2103   Объявляет — auto [localRotations, localTranslations] = epic::nls::rigutils::CalculateLocalJointRotationAndTranslation(*m->archetypeFaceGeometry, jointWorldTransforms);
2106   Вызывает UpdateNeutralGeometry(InOutDnaWriter, ModelVertices, localTranslations)
2108   Возвращает true
2110   Обработчик исключения — catch (const std::exception& e)
2112     Вызывает TITAN_HANDLE_EXCEPTION("failure serialize state to dna: {}", e.what())
```

<a id="sym-496452"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CopyBodyJointsToFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2116 · function

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CopyBodyJointsToFace(const dna::Reader * InBodyDnaReader,const dna::Reader * InFaceDnaReader,dna::Writer * InOutDnaWriter,bool bUpdateDescendentJoints) const
```

AST · строки 2116–2222

```
2118 Защищённый блок — try
2120   Объявляет — const dna::BinaryStreamReader* BodyImpl = static_cast<const dna::BinaryStreamReader*>(InBodyDnaReader);
2121   Объявляет — const dna::BinaryStreamReader* FaceImpl = static_cast<const dna::BinaryStreamReader*>(InFaceDnaReader);
2122   Объявляет — RigGeometry<float> bodyRigGeometry;
2123   Вызывает TITAN_CHECK_OR_RETURN(bodyRigGeometry.Init(BodyImpl, true), false, "cannot load rig geometry")
2124   Объявляет — RigGeometry<float> faceRigGeometry;
2125   Вызывает TITAN_CHECK_OR_RETURN(faceRigGeometry.Init(FaceImpl, true), false, "cannot load rig geometry")
2127   Объявляет — const JointRig2<float>& faceJointRig = faceRigGeometry.GetJointRig();
2128   Объявляет — const JointRig2<float>& bodyJointRig = bodyRigGeometry.GetJointRig();
2129   Объявляет — const int numFaceJoints = faceJointRig.NumJoints();
2130   Объявляет — const int numBodyJoints = bodyJointRig.NumJoints();
2132   Если (bUpdateDescendentJoints)
2135     Объявляет — std::vector<Affine<float, 3, 3>> faceJointLocalTransforms;
2136     Вызывает faceJointLocalTransforms.reserve(numFaceJoints)
2137     Объявляет — std::map<std::string, int> faceJointIndices;
2139     Цикл — for (std::uint16_t faceJointIndex = 0; faceJointIndex < faceJointRig.NumJoints(); faceJointIndex++)
2141       Записывает в faceJointIndices[faceJointRig.GetJointNames()[faceJointIndex]] значение faceJointIndex
2143       Объявляет — const int parentJointIndex = faceJointRig.GetParentIndex(faceJointIndex);
2144       Если (parentJointIndex >= 0)
2146         Объявляет — auto parentTransform = Affine<float, 3, 3>(faceRigGeometry.GetBindMatrix(parentJointIndex));
2147         Вызывает faceJointLocalTransforms.push_back(parentTransform.Inverse() * faceRigGeometry.GetBindMatrix(faceJointIndex))
2149       Иначе
2151         Вызывает faceJointLocalTransforms.push_back(faceRigGeometry.GetBindMatrix(faceJointIndex))
2155     Цикл — for (std::uint16_t bodyJointIndex = 0; bodyJointIndex < numBodyJoints; bodyJointIndex++)
2157       Объявляет — std::string bodyJointName= bodyJointRig.GetJointNames()[bodyJointIndex];
2158       Если (auto it = faceJointIndices.find(bodyJointName); it != faceJointIndices.end())
2160         Объявляет — Affine<float, 3, 3> parentTransform = Affine<float, 3, 3>();
2161         Если (const int parentJointIndex = bodyRigGeometry.GetJointRig().GetParentIndex(bodyJointIndex); parentJointIndex >= 0)
2163           Объявляет — std::string parentJointName = bodyRigGeometry.GetJointRig().GetJointNames()[parentJointIndex];
2164           Если (auto parentItr = faceJointIndices.find(parentJointName); parentItr != faceJointIndices.end())
2166             Записывает в parentTransform значение Affine<float, 3, 3>(bodyRigGeometry.GetBindMatrix(parentJointIndex))
2170         Записывает в faceJointLocalTransforms[it->second] значение parentTransform.Inverse() * bodyRigGeometry.GetBindMatrix(bodyJointIndex)
2174     Объявляет — Eigen::Matrix<float, 3, -1> restPose = Eigen::Matrix<float, 3, -1>(3, numFaceJoints);
2175     Объявляет — Eigen::Matrix<float, 3, -1> restOrientationEulers = Eigen::Matrix<float, 3, -1>(3, numFaceJoints);
2176     Объявляет — const float convertToDegrees = static_cast<float>(180 / CARBON_PI);
2178     Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numFaceJoints; jointIndex++)
2180       Записывает в restPose.col(jointIndex) значение faceJointLocalTransforms[jointIndex].Translation().template cast<float>()
2181       Записывает в restOrientationEulers.col(jointIndex) значение RotationMatrixToEulerXYZ(faceJointLocalTransforms[jointIndex].Linear().template cast<float>()) * convertToDegrees
2184     Вызывает faceRigGeometry.SetRestPose(restPose)
2185     Вызывает faceRigGeometry.SetRestOrientationEuler(restOrientationEulers)
2187   Иначе
2190     Объявляет — std::vector<Affine<float, 3, 3>> faceJointWorldTransforms;
2191     Объявляет — std::map<std::string, int> faceJointIndices;
2192     Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numFaceJoints; jointIndex++)
2194       Вызывает faceJointWorldTransforms.push_back(Affine<float, 3, 3>(faceRigGeometry.GetBindMatrix(jointIndex)))
2195       Записывает в faceJointIndices[faceJointRig.GetJointNames()[jointIndex]] значение jointIndex
2198     Цикл — for (std::uint16_t bodyJointIndex = 0; bodyJointIndex < numBodyJoints; bodyJointIndex++)
2200       Объявляет — std::string bodyJointName = bodyJointRig.GetJointNames()[bodyJointIndex];
2201       Если (auto it = faceJointIndices.find(bodyJointName); it != faceJointIndices.end())
2203         Записывает в faceJointWorldTransforms[it->second] значение bodyRigGeometry.GetBindMatrix(bodyJointIndex)
2207     Объявляет — Eigen::Matrix3Xf restPose, restOrientationEuler;
2208     Вызывает faceRigGeometry.CalculateLocalJointTransformsFromWorldTransforms(faceJointWorldTransforms, restPose, restOrientationEuler)
2210     Вызывает faceRigGeometry.SetRestOrientationEuler(restOrientationEuler)
2211     Вызывает faceRigGeometry.SetRestPose(restPose)
2215   Вызывает faceRigGeometry.SaveBindPoseToDna(InOutDnaWriter)
2216   Возвращает true
2218   Обработчик исключения — catch (const std::exception& e)
2220     Вызывает TITAN_HANDLE_EXCEPTION("failure serialize state to dna: {}", e.what())
```

<a id="sym-496453"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddRbfControlsFromReference

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2224 · function

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddRbfControlsFromReference(dna::Reader * InReferenceDnaReader,dna::Reader * InTargetDnaReader,dna::Writer * InOutDnaWriter) const
```

AST · строки 2224–2236

```
2226 Защищённый блок — try
2228   Вызывает rigutils::AddRBFLayerToDnaStream(InTargetDnaReader, InReferenceDnaReader, InOutDnaWriter)
2230   Возвращает true
2232   Обработчик исключения — catch (const std::exception& e)
2234     Вызывает TITAN_HANDLE_EXCEPTION("failure serialize state to dna: {}", e.what())
```

<a id="sym-496454"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2238 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State()
```

Границы Ctags · строки 2238–2241

```
2240 Пустое тело функции.
```

<a id="sym-496455"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2243 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::~State()
```

Границы Ctags · строки 2243–2246

```
2245 Операция — delete m
```

<a id="sym-496456"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2248 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State(const State & other)
```

Границы Ctags · строки 2248–2251

```
2250 Пустое тело функции.
```

<a id="sym-496457"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2253 · function

```
std::shared_ptr<MetaHumanCreatorAPI::State> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Clone() const
```

Границы Ctags · строки 2253–2265

```
2255 Защищённый блок — try
2257   Операция — TITAN_RESET_ERROR
2258   Возвращает std::shared_ptr<MetaHumanCreatorAPI::State>(new MetaHumanCreatorAPI::State(*this))
2260   Обработчик исключения — catch (const std::exception& e)
2262     Вызывает TITAN_SET_ERROR(-1, fmt::format("failure to clone state: {}", e.what()).c_str())
2263     Возвращает nullptr
```

<a id="sym-496458"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2267 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumGizmos() const
```

Границы Ctags · строки 2267–2270

```
2269 Возвращает (int)m->dmtGizmoData->vertexIndices.size()
```

<a id="sym-496459"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasGizmo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2272 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasGizmo(int GizmoIndex) const
```

Границы Ctags · строки 2272–2279

```
2274 Если ((GizmoIndex < 0) || (GizmoIndex >= (int)m->dmtGizmoData->vertexIndices.size()))
2276   Возвращает false
2278 Возвращает m->dmtGizmoData->vertexIndices[GizmoIndex] >= 0
```

<a id="sym-496460"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2281 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateGizmos(const float * InVertices,float * OutGizmos) const
```

Границы Ctags · строки 2281–2307

```
2283 Защищённый блок — try
2285   Операция — TITAN_RESET_ERROR
2286   Объявляет — int startIndex = m->mhcApi->m->patchBlendModelDataManipulator->NumJoints();
2287   Объявляет — Eigen::Map<const Eigen::Matrix3Xf> inVertices(InVertices, 3, m->mhcApi->m->patchBlendModel->NumVertices());
2288   Объявляет — Eigen::Map<Eigen::Matrix3Xf> outGizmos(OutGizmos, 3, NumGizmos());
2289   Цикл — for (int gizmoIndex = 0; gizmoIndex < (int)m->dmtGizmoData->vertexIndices.size(); ++gizmoIndex)
2291     Объявляет — const int vID = m->dmtGizmoData->vertexIndices[gizmoIndex];
2292     Если (vID >= 0)
2294       Записывает в outGizmos.col(gizmoIndex) значение inVertices.col(startIndex + vID)
2296     Иначе
2298       Вызывает outGizmos.col(gizmoIndex).setZero()
2301   Возвращает true
2303   Обработчик исключения — catch (const std::exception& e)
2305     Вызывает TITAN_HANDLE_EXCEPTION("failure to evaluate gizmos: {}", e.what())
```

<a id="sym-496461"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2309 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumLandmarks() const
```

Границы Ctags · строки 2309–2312

```
2311 Возвращает (int)m->dmtLandmarkData->vertexIndices.size()
```

<a id="sym-496462"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2314 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateLandmarks(const float * InVertices,float * OutLandmarks) const
```

Границы Ctags · строки 2314–2333

```
2316 Защищённый блок — try
2318   Операция — TITAN_RESET_ERROR
2319   Объявляет — int startIndex = m->mhcApi->m->patchBlendModelDataManipulator->NumJoints();
2320   Цикл — for (int landmarkIndex = 0; landmarkIndex < (int)m->dmtLandmarkData->vertexIndices.size(); ++landmarkIndex)
2322     Цикл — for (int k = 0; k < 3; ++k)
2324       Записывает в OutLandmarks[3 * landmarkIndex + k] значение InVertices[3 * (startIndex + m->dmtLandmarkData->vertexIndices[landmarkIndex]) + k]
2327   Возвращает true
2329   Обработчик исключения — catch (const std::exception& e)
2331     Вызывает TITAN_HANDLE_EXCEPTION("failure to evaluate landmarks: {}", e.what())
```

<a id="sym-496463"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2335 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const float * InVertices,int NumVertices)
```

Границы Ctags · строки 2335–2352

```
2337 Защищённый блок — try
2339   Операция — TITAN_RESET_ERROR
2341   Вызывает TITAN_CHECK_OR_RETURN(InVertices, false, "empty inputy")
2342   Объявляет — std::map<int, Eigen::Ref<const Eigen::Matrix<float, 3, -1>>> vertexMap;
2343   Объявляет — Eigen::Map<const Eigen::Matrix3Xf> VerticesMap(InVertices, 3, NumVertices);
2344   Вызывает vertexMap.insert({ 0, VerticesMap })
2345   Объявляет — FitToTargetOptions options;
2346   Возвращает FitToTarget(vertexMap, options, nullptr)
2348   Обработчик исключения — catch (const std::exception& e)
2350     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit to target: {}", e.what())
```

<a id="sym-496464"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2354 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const std::map<int,Eigen::Ref<const Eigen::Matrix<float,3,-1>>> & InVertices,const FitToTargetOptions & options,FitToTargetResult * result,bool useStabModel)
```

Границы Ctags · строки 2354–2741

```
2359 Защищённый блок — try
2361   Операция — TITAN_RESET_ERROR
2364   Объявляет — std::map<int, Eigen::Ref<const Eigen::Matrix<float, 3, -1>>> ValidTargetVertices;
2365   Объявляет — int totalNumVertices = 0;
2366   Перебор — for (int meshIndex : m->mhcApi->m->modelMeshIds)
2368     Объявляет — auto it = InVertices.find(meshIndex);
2369     Если (it != InVertices.end())
2371       Объявляет — auto range = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
2372       Объявляет — const int numVerticesInModel = range.second - range.first;
2373       Если (numVerticesInModel != it->second.cols())
2375         Вызывает TITAN_SET_ERROR(-1, fmt::format("failure to fit to target. Vertex number mismatch.").c_str())
2376         Возвращает false
2378       Вызывает ValidTargetVertices.insert({ meshIndex, it->second })
2379       Обновляет totalNumVertices операцией += с numVerticesInModel
2383   Объявляет — const int headLod0MeshIndex = 0;
2384   Объявляет — auto headIt = ValidTargetVertices.find(headLod0MeshIndex);
2385   Объявляет — const bool hasHead = (headIt != ValidTargetVertices.end());
2386   Объявляет — const int numFaceJoints = m->mhcApi->m->patchBlendModelDataManipulator->NumJoints();
2388   Объявляет — std::map<int, Eigen::Matrix<float, 3, -1>> canonicalMeshVertices;
2389   Перебор — for (const auto& [meshIndex, vertices] : ValidTargetVertices)
2391     Вызывает canonicalMeshVertices.insert({ meshIndex, vertices })
2393   Объявляет — const Eigen::Matrix<float, 3, -1>& archetypeFaceVertices = m->mhcApi->m->faceArchetypeMesh->Vertices();
2394   Объявляет — float inputToArchetypeScale = 1.0f;
2395   Объявляет — Affine<float, 3, 3> inputToArchetypeTransform;
2404   Если (!hasHead)
2414     Объявляет — const Eigen::Matrix<float, 3, -1> currentAllVerts = m->mhcApi->m->faceTeethEyesPatchBlendModel->DeformedVertices(*m->faceState);
2417     Объявляет — std::map<int, std::pair<int, int>> reducedRange;
2418     Объявляет — int cumStart = 0;
2419     Перебор — for (int mi : m->mhcApi->m->modelMeshIds)
2421       Объявляет — const auto fullRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(mi);
2422       Объявляет — const int nv = fullRange.second - fullRange.first;
2423       Записывает в reducedRange[mi] значение { cumStart, nv }
2424       Обновляет cumStart операцией += с nv
2427     Перебор — for (auto&& [meshIndex, vertices] : canonicalMeshVertices)
2429       Объявляет — auto rit = reducedRange.find(meshIndex);
2430       Если (rit == reducedRange.end())
2432         Вызывает LOG_ERROR("FitToTarget(no-head): mesh {} not in modelMeshIds — skipping", meshIndex)
2433         Переходит к следующей итерации — continue;
2435       Объявляет — const int start = rit->second.first;
2436       Объявляет — const int nv = rit->second.second;
2437       Если ((int)vertices.cols() != nv)
2439         Вызывает LOG_ERROR("FitToTarget(no-head): mesh {} vert count mismatch ({} vs model {})", meshIndex, (int)vertices.cols(), nv)
2441         Переходит к следующей итерации — continue;
2443       Объявляет — Eigen::Matrix<float, 3, -1> currentMeshVerts = currentAllVerts.block(0, start, 3, nv);
2445       Объявляет — const Eigen::Vector3f srcCenter = vertices.rowwise().mean();
2446       Объявляет — const Eigen::Vector3f refCenter = currentMeshVerts.rowwise().mean();
2447       Объявляет — const Eigen::Vector3f srcMin = vertices.rowwise().minCoeff();
2448       Объявляет — const Eigen::Vector3f srcMax = vertices.rowwise().maxCoeff();
2449       Объявляет — const Eigen::Vector3f refMin = currentMeshVerts.rowwise().minCoeff();
2450       Объявляет — const Eigen::Vector3f refMax = currentMeshVerts.rowwise().maxCoeff();
2452       Объявляет — float meshScale = 1.0f;
2453       Объявляет — Affine<float, 3, 3> meshTransform;
2454       Записывает в std::tie(meshScale, meshTransform) значение Procrustes<float, 3>::AlignRigidAndScale(vertices, currentMeshVerts, /*withRotation=*/true)
2456       Записывает в vertices значение meshTransform.Transform(meshScale * vertices)
2458       Объявляет — const Eigen::Vector3f dstMin = vertices.rowwise().minCoeff();
2459       Объявляет — const Eigen::Vector3f dstMax = vertices.rowwise().maxCoeff();
2460       Объявляет — const Eigen::Vector3f dstCenter = vertices.rowwise().mean();
2462       Вызывает LOG_INFO("FitToTarget(no-head) per-mesh Procrustes: meshIndex={}, verts={}, reducedStart={}, scale={}", meshIndex, nv, start, meshScale)
2464       Вызывает LOG_INFO("  src   centroid=({} {} {}) bbox=[{}..{}, {}..{}, {}..{}]", srcCenter.x(), srcCenter.y(), srcCenter.z(), srcMin.x(), srcMax.x(), srcMin.y(), srcMax.y(), srcMin.z(), srcMax.z())
2467       Вызывает LOG_INFO("  ref   centroid=({} {} {}) bbox=[{}..{}, {}..{}, {}..{}]", refCenter.x(), refCenter.y(), refCenter.z(), refMin.x(), refMax.x(), refMin.y(), refMax.y(), refMin.z(), refMax.z())
2470       Вызывает LOG_INFO("  post  centroid=({} {} {}) bbox=[{}..{}, {}..{}, {}..{}]", dstCenter.x(), dstCenter.y(), dstCenter.z(), dstMin.x(), dstMax.x(), dstMin.y(), dstMax.y(), dstMin.z(), dstMax.z())
2475   Иначе
2481     Объявляет — Eigen::Ref<const Eigen::Matrix<float, 3, -1>> headLod0Vertices = headIt->second;
2482     Объявляет — const int numHeadLod0Vertices = (int)headLod0Vertices.cols();
2483     Объявляет — VertexWeights<float> targetMask(Eigen::VectorXf::Ones(numHeadLod0Vertices));
2484     Объявляет — auto it = m->mhcApi->m->masks.find(FaceFitMaskName);
2485     Если (it != m->mhcApi->m->masks.end())
2487       Записывает в targetMask значение it->second
2490     Если (options.alignmentOptions == AlignmentOptions::None)
2495       Если (m->evaluateBodyState && m->bodyJointPositions && m->mhcApi->m->faceToBodySkinning)
2498         Объявляет — auto archetypeFaceJoints = m->mhcApi->m->patchBlendModel->BaseVertices().leftCols(numFaceJoints);
2499         Объявляет — Eigen::Matrix3Xf commonFaceJoints = m->mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromFaceJoints(archetypeFaceJoints);
2500         Объявляет — Eigen::Matrix3Xf commonBodyJoints = m->mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromBodyJoints(*m->bodyJointPositions);
2501         Объявляет — Eigen::Matrix3Xf bodyToFaceJointDeltas = commonFaceJoints - commonBodyJoints / m->bodyScale;
2504         Перебор — for (auto&& [meshIndex, vertices] : canonicalMeshVertices)
2506           Записывает в vertices значение vertices / m->bodyScale
2507           Вызывает m->mhcApi->m->faceToBodySkinning->UpdateVertices(meshIndex, vertices, bodyToFaceJointDeltas)
2511     Иначе
2513       Объявляет — const std::vector<int>& vIDs = targetMask.NonzeroVertices();
2514       Объявляет — NeutralPoseFittingParams<float> stabilizationParams;
2515       Записывает в stabilizationParams.numIterations значение m->settings->m->fittingSettings.numIterations
2516       Выбор ветви — switch (options.alignmentOptions)
2518         Ветка default
2519         Ветка AlignmentOptions::Translation
2520         Ветка AlignmentOptions::RotationTranslation
2522           Объявляет — const bool withRotation = (options.alignmentOptions == AlignmentOptions::RotationTranslation);
2523           Если (m->mhcApi->m->rigCalibrationModelData->GetStabilizationModel() && useStabModel)
2525             Записывает в stabilizationParams.rigidFitOptimizeRotation значение withRotation
2526             Записывает в stabilizationParams.rigidFitOptimizeTranslation значение true
2527             Записывает в stabilizationParams.rigidFitOptimizeScale значение false
2529           Иначе
2531             Записывает в inputToArchetypeTransform значение Procrustes<float, 3>::AlignRigid(headLod0Vertices(Eigen::all, vIDs), archetypeFaceVertices(Eigen::all, vIDs), withRotation)
2534           Выходит из ближайшего цикла или switch — break;
2535         Ветка AlignmentOptions::ScalingTranslation
2536         Ветка AlignmentOptions::ScalingRotationTranslation
2538           Объявляет — const bool withRotation = (options.alignmentOptions == AlignmentOptions::ScalingRotationTranslation);
2539           Если (m->mhcApi->m->rigCalibrationModelData->GetStabilizationModel() && useStabModel)
2541             Записывает в stabilizationParams.rigidFitOptimizeRotation значение withRotation
2542             Записывает в stabilizationParams.rigidFitOptimizeTranslation значение true
2543             Записывает в stabilizationParams.rigidFitOptimizeScale значение true
2545           Иначе
2547             Записывает в std::tie(inputToArchetypeScale, inputToArchetypeTransform) значение Procrustes<float, 3>::AlignRigidAndScale(headLod0Vertices(Eigen::all, vIDs), archetypeFaceVertices(Eigen::all, vIDs), withRotation)
2550           Выходит из ближайшего цикла или switch — break;
2553       Если (m->mhcApi->m->rigCalibrationModelData->GetStabilizationModel() && useStabModel)
2555         Объявляет — Eigen::VectorXf resultParams;
2556         Объявляет — float modelToTargetScale = 1.f;
2557         Объявляет — Affine<float, 3, 3> modelToTargetTransform;
2558         Записывает в std::tie(modelToTargetScale, modelToTargetTransform) значение NeutralPoseFittingOptimization<float>::RegisterPose(headLod0Vertices, m->mhcApi->m->rigCalibrationModelData->GetStabilizationModel(), stabilizationParams, targetMask.Weights(), resultParams)
2564         Вызывает modelToTargetTransform.SetTranslation(modelToTargetTransform.Translation() * modelToTargetScale)
2571         Записывает в inputToArchetypeScale значение 1.f / modelToTargetScale
2572         Вызывает inputToArchetypeTransform.SetLinear(modelToTargetTransform.Linear().transpose())
2573         Вызывает inputToArchetypeTransform.SetTranslation((-1.f) * inputToArchetypeScale * (modelToTargetTransform.Linear().transpose() * modelToTargetTransform.Translation()))
2576       Перебор — for (auto&& [meshIndex, vertices] : canonicalMeshVertices)
2578         Записывает в vertices значение inputToArchetypeTransform.Transform(inputToArchetypeScale * vertices)
2583   Объявляет — const auto& meshIds = m->mhcApi->m->modelMeshIds;
2584   Объявляет — std::vector<int> numVerticesPerMesh(meshIds.size());
2585   Цикл — for (size_t meshIdx = 0; meshIdx < meshIds.size(); ++meshIdx)
2587     Объявляет — const auto curMeshRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIds[meshIdx]);
2588     Записывает в numVerticesPerMesh[meshIdx] значение curMeshRange.second - curMeshRange.first
2591   Объявляет — Eigen::VectorXf targetMaskWeights = Eigen::VectorXf::Ones(m->mhcApi->m->faceTeethEyesPatchBlendModel->NumVertices());
2593   Объявляет — auto faceFitMaskIt = m->mhcApi->m->masks.find(FaceFitMaskName);
2594   Если (faceFitMaskIt != m->mhcApi->m->masks.end())
2596     Объявляет — const auto& mask = faceFitMaskIt->second;
2597     Записывает в targetMaskWeights.head(mask.NumVertices()) значение mask.Weights()
2599   Объявляет — VertexWeights<float> targetMaskFaceTeethEyes(targetMaskWeights);
2601   Объявляет — std::vector<int> vtxIds(totalNumVertices);
2602   Объявляет — Eigen::Matrix<float, 3, -1> allVertices(3, totalNumVertices);
2603   Объявляет — int totalUsed = 0;
2604   Объявляет — int totalAll = 0;
2605   Цикл — for (size_t meshIdx = 0; meshIdx < meshIds.size(); ++meshIdx)
2607     Объявляет — auto meshVertIt = canonicalMeshVertices.find(meshIds[meshIdx]);
2608     Если (meshVertIt != canonicalMeshVertices.end())
2610       Вызывает std::iota(vtxIds.begin() + totalUsed, vtxIds.end(), totalAll)
2611       Записывает в allVertices.block(0, totalUsed, 3, numVerticesPerMesh[meshIdx]) значение meshVertIt->second.block(0, 0, 3, numVerticesPerMesh[meshIdx])
2612       Обновляет totalUsed операцией += с numVerticesPerMesh[meshIdx]
2614     Обновляет totalAll операцией += с numVerticesPerMesh[meshIdx]
2617   Объявляет — Eigen::VectorXi targetVtxIds = Eigen::Map<Eigen::VectorXi>(vtxIds.data(), vtxIds.size());
2628   Объявляет — auto newState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
2630   Если (hasHead)
2632     Объявляет — NeutralPoseFittingParams<float> params;
2633     Записывает в params.numIterations значение m->settings->m->fittingSettings.numIterations
2634     Записывает в params.fixedRegion значение m->settings->m->fittingSettings.fixedRegion
2635     Записывает в params.modelFitOptimizeRigid значение false
2637     Объявляет — auto patchBlendModelOptimizationState = m->mhcApi->m->faceTeethEyesPatchBlendModel->CreateOptimizationState();
2639     Объявляет — Affine<float, 3, 3> modelToTargetRigid;
2640     Записывает в modelToTargetRigid значение NeutralPoseFittingOptimization<float>::RegisterPose(allVertices, targetVtxIds, modelToTargetRigid, m->mhcApi->m->faceTeethEyesPatchBlendModel, patchBlendModelOptimizationState, params, targetMaskFaceTeethEyes.Weights())
2648     Вызывает patchBlendModelOptimizationState.CopyToState(*newState)
2651   Записывает в m->faceScale значение 1.0f
2652   Вызывает m->UpdateBodyDeltas()
2655   Если (hasHead)
2660     Вызывает m->UpdateVertexDeltas(newState, canonicalMeshVertices)
2662   Иначе
2675     Объявляет — const auto& patchBlendModel = m->mhcApi->m->patchBlendModel;
2676     Объявляет — const Eigen::Matrix<float, 3, -1> currentVerts = patchBlendModel->DeformedVertices(*newState);
2677     Объявляет — Eigen::Matrix<float, 3, -1> mergedDeltas = newState->EvaluateVertexDeltas(*patchBlendModel);
2679     Объявляет — int currentPos = m->mhcApi->m->patchBlendModelDataManipulator->NumJoints();
2680     Перебор — for (int meshIndex : m->mhcApi->m->modelMeshIds)
2682       Объявляет — const auto range = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(meshIndex);
2683       Объявляет — const int size = range.second - range.first;
2684       Объявляет — auto meshIt = canonicalMeshVertices.find(meshIndex);
2685       Если (meshIt != canonicalMeshVertices.end())
2687         Объявляет — const auto baseEvalSlice = currentVerts.block(0, currentPos, 3, size) - mergedDeltas.block(0, currentPos, 3, size);
2689         Записывает в mergedDeltas.block(0, currentPos, 3, size) значение meshIt->second - baseEvalSlice
2691       Обновляет currentPos операцией += с size
2695     Цикл — for (int id = 0; id < patchBlendModel->NumPatches(); ++id)
2696       Вызывает newState->SetPatchVertexDeltas(id, Eigen::Matrix<float, 3, -1>())
2697     Вызывает newState->BakeVertexDeltas(mergedDeltas, *patchBlendModel)
2700   Записывает в m->faceState значение newState
2701   Вызывает m->UpdateCombinedState()
2713   Если (result)
2716     Если (m->bodyJointPositions && m->mhcApi->m->faceToBodySkinning && m->mhcApi->m->faceToBodySkinning->MainFaceJointIndex() >= 0 && options.alignmentOptions != AlignmentOptions::None)
2718       Объявляет — auto archetypeFaceJoints = m->mhcApi->m->patchBlendModel->BaseVertices().leftCols(numFaceJoints);
2719       Объявляет — Eigen::Matrix3Xf commonFaceJoints = m->mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromFaceJoints(archetypeFaceJoints);
2720       Объявляет — Eigen::Matrix3Xf commonBodyJoints = m->mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromBodyJoints(*m->bodyJointPositions);
2721       Объявляет — const int mainFaceJointIndex = m->mhcApi->m->faceToBodySkinning->MainFaceJointIndex();
2722       Объявляет — Eigen::Vector3f offset = commonBodyJoints.col(mainFaceJointIndex) - m->bodyScale * commonFaceJoints.col(mainFaceJointIndex);
2723       Записывает в result->scale значение inputToArchetypeScale * m->bodyScale
2724       Объявляет — Affine<float, 3, 3> transform = inputToArchetypeTransform;
2725       Вызывает transform.SetTranslation(transform.Translation() * m->bodyScale)
2726       Записывает в result->transform значение (Affine<float, 3, 3>::FromTranslation(offset) * transform).Matrix()
2728     Иначе
2730       Записывает в result->scale значение 1.0f
2731       Вызывает result->transform.setIdentity()
2735   Возвращает true
2737   Обработчик исключения — catch (const std::exception& e)
2739     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit to target: {}", e.what())
```

<a id="sym-496465"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2743 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const dna::Reader * reader,const FitToTargetOptions & options,FitToTargetResult * result)
```

Границы Ctags · строки 2743–2763

```
2745 Защищённый блок — try
2747   Операция — TITAN_RESET_ERROR
2749   Объявляет — RigGeometry<float> rigGeometry;
2750   Вызывает TITAN_CHECK_OR_RETURN(rigGeometry.Init(reader, true), false, "cannot load rig geometry")
2751   Объявляет — std::map<int, Eigen::Ref<const Eigen::Matrix<float, 3, -1>>> vertexMap;
2752   Перебор — for (auto meshIndex : m->mhcApi->m->modelMeshIds)
2754     Вызывает vertexMap.insert({ meshIndex, rigGeometry.GetMesh(meshIndex).Vertices() })
2757   Возвращает FitToTarget(vertexMap, options, result)
2759   Обработчик исключения — catch (const std::exception& e)
2761     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit to target: {}", e.what())
```

<a id="sym-496466"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2765 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const Eigen::Matrix<float,3,-1> & InBodyVertices,const FitToTargetOptions & options)
```

Границы Ctags · строки 2765–2787

```
2767 Защищённый блок — try
2769   Операция — TITAN_RESET_ERROR
2770   Объявляет — constexpr int faceMeshIndex = 0;
2771   Объявляет — std::pair<int, int> faceRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(faceMeshIndex);
2772   Объявляет — const int numFaceVertices = faceRange.second - faceRange.first;
2773   Если (numFaceVertices > InBodyVertices.cols())
2775     Возвращает false
2778   Объявляет — std::map<int, Eigen::Ref<const Eigen::Matrix<float, 3, -1>>> HeadPartsVertices;
2779   Вызывает HeadPartsVertices.insert(std::pair<int, Eigen::Ref<const Eigen::Matrix<float, 3, -1>>>(faceMeshIndex, InBodyVertices.leftCols(numFaceVertices)))
2781   Возвращает FitToTarget(HeadPartsVertices, options)
2783   Обработчик исключения — catch (const std::exception& e)
2785     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit to target: {}", e.what())
```

<a id="sym-496467"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHeadPartVerticesFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2789 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHeadPartVerticesFromBody(const Eigen::Matrix<float,3,-1> & InBodyVertices,Eigen::Matrix<float,3,-1> & OutHeadVertices) const
```

Границы Ctags · строки 2789–2808

```
2791 Защищённый блок — try
2793   Операция — TITAN_RESET_ERROR
2794   Объявляет — constexpr int faceMeshIndex = 0;
2795   Объявляет — const std::pair<int, int> faceRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(faceMeshIndex);
2796   Объявляет — const int numFaceVertices = faceRange.second - faceRange.first;
2797   Если (numFaceVertices > InBodyVertices.cols())
2799     Возвращает false
2801   Записывает в OutHeadVertices значение InBodyVertices.leftCols(numFaceVertices)
2802   Возвращает true
2804   Обработчик исключения — catch (const std::exception& e)
2806     Вызывает TITAN_HANDLE_EXCEPTION("failure to get head part vertices from body: {}", e.what())
```

<a id="sym-496468"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AdaptNeck

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2810 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AdaptNeck()
```

Границы Ctags · строки 2810–2855

```
2812 Защищённый блок — try
2814   Операция — TITAN_RESET_ERROR
2815   Объявляет — auto state = m->faceState;
2816   Если (state->HasPatchVertexDeltas())
2818     Объявляет — auto vertexDeltas = state->EvaluateVertexDeltas(*m->mhcApi->m->patchBlendModel);
2821     Объявляет — const int offset = m->mhcApi->m->patchBlendModelDataManipulator->NumJoints();
2822     Объявляет — auto it = m->mhcApi->m->masks.find(BodyBlendMaskName);
2823     Если (it != m->mhcApi->m->masks.end())
2825       Объявляет — const auto& mask = it->second;
2826       Объявляет — bool neckSeamIsNonZero = false;
2827       Перебор — for (int vID : mask.NonzeroVertices())
2829         Если (mask.Weights()[vID] >= 1.0f && vertexDeltas.col(offset + vID).squaredNorm() > 0)
2831           Записывает в neckSeamIsNonZero значение true
2832           Выходит из ближайшего цикла или switch — break;
2835       Если (neckSeamIsNonZero)
2837         Перебор — for (int vID : mask.NonzeroVertices())
2839           Обновляет vertexDeltas.col(offset + vID) операцией *= с 1.0f - it->second.Weights()[vID]
2844     Объявляет — auto newState = std::make_shared<PatchBlendModel<float>::State>(*state);
2845     Вызывает newState->BakeVertexDeltas(vertexDeltas, *m->mhcApi->m->patchBlendModel)
2846     Записывает в m->faceState значение newState
2847     Вызывает m->UpdateCombinedState()
2849   Возвращает true
2851   Обработчик исключения — catch (const std::exception& e)
2853     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset state: {}", e.what())
```

<a id="sym-496469"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2857 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDelta(const Eigen::Matrix<float,3,-1> & targetFaceVertices)
```

Границы Ctags · строки 2857–2888

```
2859 Защищённый блок — try
2861   Операция — TITAN_RESET_ERROR
2863   Объявляет — const auto faceRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
2864   Объявляет — const int numFaceVertices = faceRange.second - faceRange.first;
2866   Если ((int)targetFaceVertices.cols() != numFaceVertices)
2868     Вызывает CARBON_CRITICAL("CalculateM2MHDelta: targetFaceVertices has {} cols, expected {}", targetFaceVertices.cols(), numFaceVertices)
2874   Вызывает m->m2mhDelta.reset()
2876   Объявляет — const int totalSize = m->mhcApi->m->patchBlendModelDataManipulator->Size();
2877   Объявляет — Eigen::Matrix<float, 3, -1> evaluated(3, totalSize);
2878   Вызывает m->mhcApi->Evaluate(*this, evaluated.data())
2880   Записывает в m->m2mhDelta значение std::make_shared<Eigen::Matrix<float, 3, -1>>( targetFaceVertices - evaluated.block(0, faceRange.first, 3, numFaceVertices))
2882   Возвращает true
2884   Обработчик исключения — catch (const std::exception& e)
2886     Вызывает TITAN_HANDLE_EXCEPTION("failure to calculate M2MH delta: {}", e.what())
```

<a id="sym-496470"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDeltaFromBodyVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2890 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDeltaFromBodyVertices(const Eigen::Matrix<float,3,-1> & InBodyVertices)
```

Границы Ctags · строки 2890–2910

```
2892 Защищённый блок — try
2894   Операция — TITAN_RESET_ERROR
2895   Объявляет — constexpr int faceMeshIndex = 0;
2896   Объявляет — std::pair<int, int> faceRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(faceMeshIndex);
2897   Объявляет — const int numFaceVertices = faceRange.second - faceRange.first;
2898   Если (numFaceVertices > InBodyVertices.cols())
2900     Возвращает false
2903   Объявляет — Eigen::Ref<const Eigen::Matrix<float, 3, -1>> targetFaceVertices(InBodyVertices.leftCols(numFaceVertices));
2904   Возвращает CalculateM2MHDelta(targetFaceVertices)
2906   Обработчик исключения — catch (const std::exception& e)
2908     Вызывает TITAN_HANDLE_EXCEPTION("failure to calculate M2MH delta from body vertices: {}", e.what())
```

<a id="sym-496471"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetM2MHDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2912 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetM2MHDelta()
```

Границы Ctags · строки 2912–2916

```
2914 Вызывает m->m2mhDelta.reset()
2915 Записывает в m->m2mhDeltaScale значение 1.0f
```

<a id="sym-496472"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetM2MHDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2918 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetM2MHDeltaScale(float scale)
```

Выполняет присваивание m->m2mhDeltaScale из scale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2918–2921

```
2920 Записывает в m->m2mhDeltaScale значение scale
```

<a id="sym-496473"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetM2MHDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2923 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetM2MHDeltaScale() const
```

Границы Ctags · строки 2923–2926

```
2925 Возвращает m->m2mhDeltaScale
```

<a id="sym-496474"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetEvaluateBodyState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2928 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetEvaluateBodyState(bool enabled)
```

Границы Ctags · строки 2928–2932

```
2930 Записывает в m->evaluateBodyState значение enabled
2931 Вызывает m->UpdateCombinedState()
```

<a id="sym-496475"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2934 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Reset(bool resetBody)
```

Границы Ctags · строки 2934–2962

```
2936 Защищённый блок — try
2938   Операция — TITAN_RESET_ERROR
2939   Записывает в m->faceState значение m->mhcApi->m->defaultState->m->faceState
2943   Вызывает m->m2mhDelta.reset()
2944   Записывает в m->m2mhDeltaScale значение 1.0f
2945   Если (resetBody)
2947     Вызывает m->bodyState.reset()
2948     Вызывает m->bodyJointPositions.reset()
2949     Вызывает m->bodyDeltas.reset()
2950     Вызывает m->canoncialBodyVertices.reset()
2952   Иначе
2954     Вызывает m->UpdateCombinedState()
2956   Возвращает true
2958   Обработчик исключения — catch (const std::exception& e)
2960     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset state: {}", e.what())
```

<a id="sym-496476"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2964 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetRegion(int GizmoIndex,float alpha,const BlendOptions & InBlendOptions)
```

Границы Ctags · строки 2964–2975

```
2966 Защищённый блок — try
2968   Операция — TITAN_RESET_ERROR
2969   Возвращает Blend(GizmoIndex, { { alpha, m->mhcApi->m->defaultState.get() } }, InBlendOptions)
2971   Обработчик исключения — catch (const std::exception& e)
2973     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset state: {}", e.what())
```

<a id="sym-496477"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::BlendPresets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2977 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::BlendPresets(int GizmoIndex,const std::vector<std::pair<float,std::string>> & alphaAndPresetNames,const BlendOptions & InBlendOptions)
```

Границы Ctags · строки 2977–2997

```
2979 Защищённый блок — try
2981   Операция — TITAN_RESET_ERROR
2982   Объявляет — std::vector<std::pair<float, const State*>> alphaAndStates;
2983   Перебор — for (const auto& [alpha, name] : alphaAndPresetNames)
2985     Объявляет — auto it = m->mhcApi->m->presets.find(name);
2986     Если (it != m->mhcApi->m->presets.end())
2988       Вызывает alphaAndStates.push_back({ alpha, it->second.get() })
2991   Возвращает Blend(GizmoIndex, alphaAndStates, InBlendOptions)
2993   Обработчик исключения — catch (const std::exception& e)
2995     Вызывает TITAN_HANDLE_EXCEPTION("failure to blend presets: {}", e.what())
```

<a id="sym-496478"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 2999 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize(std::string & OutArchive) const
```

Границы Ctags · строки 2999–3062

```
3001 Защищённый блок — try
3003   Операция — TITAN_RESET_ERROR
3004   Вызывает OutArchive.clear()
3005   Объявляет — JsonElement StateJson(JsonElement::JsonType::Object);
3007   Объявляет — int Version = 3;
3008   Вызывает StateJson.Insert("Version", JsonElement(Version))
3009   Вызывает StateJson.Insert("ModelVersionIdentifier", JsonElement(m->mhcApi->m->rigCalibrationModelData->GetModelVersionIdentifier()))
3010   Вызывает StateJson.Insert("EvaluateBodyState", JsonElement(m->evaluateBodyState))
3012   Объявляет — auto PcaWeights = m->faceState->ConcatenatePatchPcaWeights();
3013   Вызывает StateJson.Insert("PcaWeights", io::ToJson(PcaWeights))
3015   Объявляет — JsonElement PatchesJson(JsonElement::JsonType::Object);
3017   Цикл — for (int PatchIndex = 0; PatchIndex < m->faceState->NumPatches(); ++PatchIndex)
3019     Объявляет — JsonElement PatchJson(JsonElement::JsonType::Object);
3020     Объявляет — Eigen::Vector3f Position = m->faceState->PatchTranslation(PatchIndex);
3021     Объявляет — Eigen::Vector3f Rotation = m->faceState->PatchRotationEulerDegrees(PatchIndex);
3023     Вызывает PatchJson.Insert("Position", io::ToJson(Position))
3024     Вызывает PatchJson.Insert("Rotation", io::ToJson(Rotation))
3026     Объявляет — Eigen::Matrix3Xf VertexDeltas = m->faceState->PatchVertexDeltas(PatchIndex);
3027     Если (VertexDeltas.size() > 0)
3029       Вызывает PatchJson.Insert("VertexDeltas", io::ToJson(VertexDeltas))
3032     Объявляет — const std::string PatchName = std::to_string(PatchIndex);
3033     Вызывает PatchesJson.Insert(PatchName, std::move(PatchJson))
3036   Вызывает StateJson.Insert("Patches", std::move(PatchesJson))
3038   Объявляет — const Eigen::Matrix3Xf ModelVertices = m->mhcApi->m->patchBlendModel->DeformedVertices(*m->faceState);
3039   Вызывает StateJson.Insert("ModelVertices", io::ToJson(ModelVertices))
3041   Объявляет — Eigen::VectorXi LandmarkIndices = Eigen::VectorXi::Zero(m->dmtLandmarkData->vertexIndices.size());
3042   Цикл — for (int i = 0; i < (int)LandmarkIndices.size(); ++i)
3044     Записывает в LandmarkIndices[i] значение m->dmtLandmarkData->vertexIndices[i]
3047   Вызывает StateJson.Insert("LandmarkIndices", io::ToJson(LandmarkIndices))
3049   Объявляет — JsonElement SettingsJson(JsonElement::JsonType::Object);
3050   Вызывает SettingsJson.Insert("VertexDeltaScale", JsonElement(m->settings->GlobalVertexDeltaScale()))
3051   Вызывает SettingsJson.Insert("DmtSymmetry", JsonElement(m->settings->DmtWithSymmetry()))
3053   Вызывает StateJson.Insert("Settings", std::move(SettingsJson))
3055   Записывает в OutArchive значение WriteJson(StateJson, -1)
3056   Возвращает true
3058   Обработчик исключения — catch (const std::exception& e)
3060     Вызывает TITAN_HANDLE_EXCEPTION("failure to serialize state: {}", e.what())
```

<a id="sym-496479"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3064 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize(const std::string & InArchive)
```

Границы Ctags · строки 3064–3210

```
3066 Защищённый блок — try
3068   Операция — TITAN_RESET_ERROR
3069   Если (InArchive.empty())
3071     Возвращает false
3074   Объявляет — auto StateJson = ReadJson(InArchive);
3076   Объявляет — auto newState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3077   Объявляет — auto newDmtLandmarkData = std::make_shared<DmtLandmarkData>(*m->dmtLandmarkData);
3079   Объявляет — int Version = 0;
3081   Если (StateJson.Contains("Version"))
3083     Записывает в Version значение StateJson["Version"].template Get<int>()
3085   Иначе
3087     Возвращает false
3090   Если (Version != 2 && Version != 3)
3092     Возвращает false
3095   Если (StateJson.Contains("ModelVersionIdentifier"))
3097     Объявляет — const std::string& expectedModelIdentifier = m->mhcApi->m->rigCalibrationModelData->GetModelVersionIdentifier();
3098     Если (StateJson["ModelVersionIdentifier"].String() != expectedModelIdentifier)
3100       Вызывает CARBON_CRITICAL("state contains wrong model version: \"{}\" instead of \"{}\"", StateJson["ModelVersionIdentifier"].String(), expectedModelIdentifier)
3103   Иначе
3105     Вызывает CARBON_CRITICAL("state does not contain model version")
3109   Объявляет — Eigen::VectorXf PcaWeights;
3110   Если (StateJson.Contains("PcaWeights"))
3112     Вызывает io::FromJson(StateJson["PcaWeights"], PcaWeights)
3114   Иначе
3116     Возвращает false
3118   Вызывает newState->SetConcatenatedPatchPcaWeights(PcaWeights)
3120   Если (StateJson.Contains("Patches"))
3122     Объявляет — const JsonElement& PatchesJson = StateJson["Patches"];
3123     Перебор — for (auto&& [PatchName, PatchJsonData] : PatchesJson.Map())
3125       Объявляет — int PatchId = std::stoi(PatchName);
3127       Объявляет — Eigen::Vector3f Position;
3128       Объявляет — Eigen::Vector3f Rotation;
3130       Вызывает io::FromJson(PatchJsonData["Position"], Position)
3131       Вызывает io::FromJson(PatchJsonData["Rotation"], Rotation)
3133       Вызывает newState->SetPatchTranslation(PatchId, Position)
3134       Вызывает newState->SetPatchRotationEulerDegrees(PatchId, Rotation)
3135       Если (PatchJsonData.Contains("VertexDeltas"))
3137         Объявляет — Eigen::Matrix3Xf VertexDeltas;
3138         Вызывает io::FromJson(PatchJsonData["VertexDeltas"], VertexDeltas)
3139         Вызывает newState->SetPatchVertexDeltas(PatchId, VertexDeltas)
3143   Иначе
3145     Возвращает false
3148   Объявляет — Eigen::VectorXi LandmarkIndicesEigen;
3149   Если (StateJson.Contains("LandmarkIndices"))
3151     Вызывает io::FromJson(StateJson["LandmarkIndices"], LandmarkIndicesEigen)
3153   Иначе
3155     Возвращает false
3158   Объявляет — std::vector<int> LandmarkIndices(LandmarkIndicesEigen.size());
3159   Цикл — for (int i = 0; i < (int)LandmarkIndicesEigen.size(); ++i)
3161     Записывает в LandmarkIndices[i] значение LandmarkIndicesEigen[i]
3164   Объявляет — auto LocalSettings = m->settings->Clone();
3166   Если (StateJson.Contains("Settings"))
3168     Если (StateJson["Settings"].Contains("VertexDeltaScale"))
3170       Вызывает LocalSettings->SetGlobalVertexDeltaScale(StateJson["Settings"]["VertexDeltaScale"].Get<float>())
3172     Если (StateJson["Settings"].Contains("DmtSymmetry"))
3174       Вызывает LocalSettings->SetDmtWithSymmetry(StateJson["Settings"]["DmtSymmetry"].Boolean())
3178   Записывает в m->settings значение LocalSettings
3181   Если (Version >= 3 && StateJson.Contains("EvaluateBodyState"))
3183     Записывает в m->evaluateBodyState значение StateJson["EvaluateBodyState"].Boolean()
3185   Иначе
3187     Записывает в m->evaluateBodyState значение true
3190   Записывает в newDmtLandmarkData->vertexIndices значение LandmarkIndices
3191   Записывает в newDmtLandmarkData->symmetries значение GetSymmetricIndices(newDmtLandmarkData->vertexIndices, m->mhcApi->m->symmetries)
3192   Записывает в m->faceState значение newState
3194   Записывает в m->dmtLandmarkData значение newDmtLandmarkData
3195   Объявляет — auto newDmtModel = m->mhcApi->m->defaultState->m->dmtModel->Clone();
3196   Вызывает newDmtModel->Init(newDmtLandmarkData->vertexIndices, m->mhcApi->m->patchBlendModelDataManipulator->NumJoints(), m->settings->m->dmtSettings.singleRegionPerLandmark, m->settings->m->dmtSettings.dmtRegularization)
3200   Записывает в m->dmtModel значение newDmtModel
3202   Вызывает m->UpdateCombinedState()
3204   Возвращает true
3206   Обработчик исключения — catch (const std::exception& e)
3208     Вызывает TITAN_HANDLE_EXCEPTION("failure to de-serialize state: {}", e.what())
```

<a id="sym-496480"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3213 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize(trio::BoundedIOStream * OutputStream) const
```

Границы Ctags · строки 3213–3255

```
3215 Защищённый блок — try
3217   Операция — TITAN_RESET_ERROR
3219   Объявляет — MHCBinaryOutputArchive archive { OutputStream };
3220   Операция — using SizeType = MHCBinaryOutputArchive::SizeType;
3222   Объявляет — int32_t Version = 3;
3223   Вызывает archive(m->MagicNumber)
3224   Вызывает archive(Version)
3225   Вызывает archive(m->mhcApi->m->rigCalibrationModelData->GetModelVersionIdentifier())
3227   Объявляет — SizeType numPatches = m->faceState->NumPatches();
3228   Вызывает archive(numPatches)
3230   Цикл — for (int PatchIndex = 0; PatchIndex < m->faceState->NumPatches(); ++PatchIndex)
3232     Вызывает archive(m->faceState->PatchScale(PatchIndex))
3233     Вызывает SerializeEigenMatrix(archive, OutputStream, m->faceState->PatchTranslation(PatchIndex))
3234     Вызывает SerializeEigenMatrix(archive, OutputStream, m->faceState->PatchRotation(PatchIndex).coeffs())
3235     Вызывает SerializeEigenMatrix(archive, OutputStream, m->faceState->PatchPcaWeights(PatchIndex))
3236     Вызывает SerializeEigenMatrix(archive, OutputStream, m->faceState->PatchVertexDeltas(PatchIndex))
3239   Объявляет — const Eigen::Matrix3Xf ModelVertices = m->mhcApi->m->patchBlendModel->DeformedVertices(*m->faceState);
3240   Вызывает SerializeEigenMatrix(archive, OutputStream, ModelVertices)
3242   Вызывает archive(m->dmtLandmarkData->vertexIndices)
3244   Вызывает archive(m->settings->GlobalVertexDeltaScale())
3245   Вызывает archive(m->settings->DmtWithSymmetry())
3247   Вызывает archive(m->evaluateBodyState)
3249   Возвращает true
3251   Обработчик исключения — catch (const std::exception& e)
3253     Вызывает TITAN_HANDLE_EXCEPTION("failure to serialize state: {}", e.what())
```

<a id="sym-496481"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3257 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize(trio::BoundedIOStream * InputStream)
```

Границы Ctags · строки 3257–3375

```
3259 Защищённый блок — try
3261   Операция — TITAN_RESET_ERROR
3262   Если (!InputStream)
3264     Возвращает false
3267   Объявляет — MHCBinaryInputArchive archive { InputStream };
3268   Операция — using SizeType = MHCBinaryOutputArchive::SizeType;
3270   Записывает в m->serializationVersionOnLoad значение { -1 }
3271   Объявляет — int32_t MagicNumber = { -1 };
3272   Вызывает archive(MagicNumber)
3273   Если (MagicNumber != m->MagicNumber)
3275     Вызывает LOG_WARNING("stream does not contain a MHC state")
3276     Возвращает false
3278   Вызывает archive(m->serializationVersionOnLoad)
3279   Если (m->serializationVersionOnLoad > 3)
3281     Вызывает LOG_ERROR("version {} is not supported", m->serializationVersionOnLoad)
3282     Возвращает false
3285   Объявляет — auto newState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3286   Объявляет — auto newDmtLandmarkData = std::make_shared<DmtLandmarkData>(*m->dmtLandmarkData);
3288   Объявляет — std::string modelVersionIdentifier;
3289   Вызывает archive(modelVersionIdentifier)
3290   Объявляет — const std::string& expectedModelIdentifier = m->mhcApi->m->rigCalibrationModelData->GetModelVersionIdentifier();
3291   Объявляет — const bool isExpectedModelVersionIdentifier = (modelVersionIdentifier == expectedModelIdentifier);
3292   Если (!isExpectedModelVersionIdentifier)
3294     Вызывает CARBON_CRITICAL("state contains wrong model version: \"{}\" instead of \"{}\"", modelVersionIdentifier, expectedModelIdentifier)
3297   Объявляет — SizeType numPatches;
3298   Вызывает archive(numPatches)
3299   Если (numPatches != (SizeType)m->faceState->NumPatches())
3301     Вызывает CARBON_CRITICAL("invalid number of patches: expected {}, but got {}", m->faceState->NumPatches(), numPatches)
3304   Цикл — for (int PatchIndex = 0; PatchIndex < m->faceState->NumPatches(); ++PatchIndex)
3306     Объявляет — float scale;
3307     Объявляет — Eigen::Vector3f translation;
3308     Объявляет — Eigen::Quaternionf rotation;
3309     Объявляет — Eigen::VectorXf pcaWeights;
3310     Объявляет — Eigen::Matrix3Xf vertexDeltas;
3311     Вызывает archive(scale)
3312     Вызывает DeserializeEigenMatrix(archive, InputStream, translation)
3313     Вызывает DeserializeEigenMatrix(archive, InputStream, rotation.coeffs())
3314     Вызывает DeserializeEigenMatrix(archive, InputStream, pcaWeights)
3315     Вызывает DeserializeEigenMatrix(archive, InputStream, vertexDeltas)
3316     Если (isExpectedModelVersionIdentifier)
3318       Вызывает newState->SetPatchScale(PatchIndex, scale)
3319       Вызывает newState->SetPatchTranslation(PatchIndex, translation)
3320       Вызывает newState->SetPatchRotation(PatchIndex, rotation)
3321       Вызывает newState->SetPatchPcaWeights(PatchIndex, pcaWeights)
3322       Вызывает newState->SetPatchVertexDeltas(PatchIndex, vertexDeltas)
3326   Объявляет — Eigen::Matrix3Xf ModelVertices;
3327   Вызывает DeserializeEigenMatrix(archive, InputStream, ModelVertices)
3328   Если (!isExpectedModelVersionIdentifier)
3334   Вызывает archive(newDmtLandmarkData->vertexIndices)
3335   Записывает в newDmtLandmarkData->symmetries значение GetSymmetricIndices(newDmtLandmarkData->vertexIndices, m->mhcApi->m->symmetries)
3337   Объявляет — auto LocalSettings = m->settings->Clone();
3338   Объявляет — float GlobalVertexDeltaScale {};
3339   Вызывает archive(GlobalVertexDeltaScale)
3340   Объявляет — bool DmtWithSymmetry {};
3341   Вызывает archive(DmtWithSymmetry)
3343   Вызывает LocalSettings->SetGlobalVertexDeltaScale(GlobalVertexDeltaScale)
3344   Вызывает LocalSettings->SetDmtWithSymmetry(DmtWithSymmetry)
3346   Записывает в m->settings значение LocalSettings
3349   Если (m->serializationVersionOnLoad >= 3)
3351     Вызывает archive(m->evaluateBodyState)
3353   Иначе
3355     Записывает в m->evaluateBodyState значение true
3358   Записывает в m->faceState значение newState
3359   Записывает в m->dmtLandmarkData значение newDmtLandmarkData
3360   Объявляет — auto newDmtModel = m->mhcApi->m->defaultState->m->dmtModel->Clone();
3361   Вызывает newDmtModel->Init(newDmtLandmarkData->vertexIndices, m->mhcApi->m->patchBlendModelDataManipulator->NumJoints(), m->settings->m->dmtSettings.singleRegionPerLandmark, m->settings->m->dmtSettings.dmtRegularization)
3365   Записывает в m->dmtModel значение newDmtModel
3367   Вызывает m->UpdateCombinedState()
3369   Возвращает true
3371   Обработчик исключения — catch (const std::exception& e)
3373     Вызывает TITAN_HANDLE_EXCEPTION("failure to de-serialize state: {}", e.what())
```

<a id="sym-496482"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Randomize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3377 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Randomize(float magnitude)
```

Границы Ctags · строки 3377–3408

```
3379 Защищённый блок — try
3381   Операция — TITAN_RESET_ERROR
3382   Объявляет — auto newState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3384   Объявляет — std::random_device rd;
3385   Объявляет — std::mt19937 gen(rd());
3386   Объявляет — std::uniform_real_distribution<> dis(-magnitude, magnitude);
3387   Цикл — for (int r = 0; r < newState->NumPatches(); ++r)
3389     Вызывает newState->SetPatchRotationEulerDegrees(r, Eigen::Vector3f((float)dis(gen), (float)dis(gen), (float)dis(gen)) / 10.0f)
3390     Вызывает newState->SetPatchTranslation(r, m->mhcApi->m->patchBlendModel->PatchCenterOfGravity(r) + Eigen::Vector3f((float)dis(gen), (float)dis(gen), (float)dis(gen)) / 10.0f)
3392     Объявляет — auto weights = newState->PatchPcaWeights(r);
3393     Цикл — for (int i = 0; i < weights.size(); ++i)
3395       Записывает в weights[i] значение (float)dis(gen)
3397     Вызывает newState->SetPatchPcaWeights(r, weights)
3400   Записывает в m->faceState значение newState
3401   Вызывает m->UpdateCombinedState()
3402   Возвращает true
3404   Обработчик исключения — catch (const std::exception& e)
3406     Вызывает TITAN_HANDLE_EXCEPTION("failure to randomize state: {}", e.what())
```

<a id="sym-496483"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3410 · function

```
const std::shared_ptr<const MetaHumanCreatorAPI::Settings> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSettings() const
```

Границы Ctags · строки 3410–3413

```
3412 Возвращает m->settings
```

<a id="sym-496484"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3415 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetSettings(const std::shared_ptr<MetaHumanCreatorAPI::Settings> & settings)
```

Выполняет присваивание m->settings из settings. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 3415–3415

```
3415 Записывает в m->settings значение settings
```

<a id="sym-496485"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetExpressionActivations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3417 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetExpressionActivations(const std::map<std::string,float> & expressionActivations)
```

Границы Ctags · строки 3417–3481

```
3419 Защищённый блок — try
3421   Операция — TITAN_RESET_ERROR
3423   Если (expressionActivations.empty())
3425     Вызывает m->expressionActivations.reset()
3426     Возвращает true
3430   Если (m->calibratedModelParameters == nullptr)
3432     Если (!Calibrate())
3434       Возвращает false
3439   Объявляет — std::shared_ptr<std::map<std::string, float>> cleanExpressionActivations = std::make_shared<std::map<std::string, float>>();
3440   Перебор — for (const auto& [name, activation] : expressionActivations)
3442     Если ((activation > 0) && (name != m->mhcApi->m->rigCalibrationModelData->GetNeutralName()))
3444       Объявляет — auto exprIt = m->calibratedModelParameters->find(name);
3445       Если (exprIt != m->calibratedModelParameters->end())
3447         Записывает в (*cleanExpressionActivations)[name] значение activation
3451   Записывает в m->expressionActivations значение cleanExpressionActivations
3453   Если (cleanExpressionActivations->empty())
3455     Возвращает true
3459   Объявляет — auto neutralIt = m->calibratedModelParameters->find(m->mhcApi->m->rigCalibrationModelData->GetNeutralName());
3460   Если (neutralIt != m->calibratedModelParameters->end())
3462     Если (neutralIt->second != m->State()->ConcatenatePatchPcaWeights())
3464       Если (!Calibrate())
3466         Возвращает false
3470   Иначе
3472     Возвращает false
3475   Возвращает true
3477   Обработчик исключения — catch (const std::exception& e)
3479     Вызывает TITAN_HANDLE_EXCEPTION("failure to set expression: {}", e.what())
```

<a id="sym-496486"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetNeckExclusionMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3483 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetNeckExclusionMask()
```

Границы Ctags · строки 3483–3501

```
3485 Защищённый блок — try
3487   Операция — TITAN_RESET_ERROR
3489   Объявляет — auto it = m->mhcApi->m->masks.find(FaceFitMaskName);
3490   Если (it != m->mhcApi->m->masks.end())
3492     Записывает в it->second значение VertexWeights<float>(it->second.NumVertices(), 1)
3495   Возвращает true
3497   Обработчик исключения — catch (const std::exception& e)
3499     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset neck exclusion mask: {}", e.what())
```

<a id="sym-496487"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3503 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectPreset(int GizmoIndex,const std::string & PresetName,const BlendOptions & InBlendOptions)
```

Границы Ctags · строки 3503–3522

```
3505 Защищённый блок — try
3507   Операция — TITAN_RESET_ERROR
3508   Объявляет — auto it = m->mhcApi->m->presets.find(PresetName);
3509   Если (it == m->mhcApi->m->presets.end())
3511     Возвращает false
3513   Иначе
3515     Возвращает Blend(GizmoIndex, { { 1.0f, it->second.get() } }, InBlendOptions)
3518   Обработчик исключения — catch (const std::exception& e)
3520     Вызывает TITAN_HANDLE_EXCEPTION("failure to select preset: {}", e.what())
```

<a id="sym-496488"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3524 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend(int GizmoIndex,const std::vector<std::pair<float,const State * >> & states,const BlendOptions & InBlendOptions)
```

Границы Ctags · строки 3524–3678

```
3526 Защищённый блок — try
3528   Операция — TITAN_RESET_ERROR
3529   Если (states.empty())
3531     Возвращает true
3533   Если (!m->faceState)
3535     Возвращает false
3538   Объявляет — float totalAlpha = 0;
3539   Перебор — for (const auto& [alpha, _] : states)
3541     Обновляет totalAlpha операцией += с alpha
3543   Если (totalAlpha == 0)
3545     Возвращает true
3548   Объявляет — auto newFaceState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3550   Объявляет — const bool blendAll = (GizmoIndex < 0) || (GizmoIndex >= newFaceState->NumPatches());
3552   Объявляет — auto relativePatchTranslation = [&](const PatchBlendModel<float>::State& state, int regionId) -> std::pair<Eigen::Vector3f, Eigen::Vector3f> { Eigen::Vector3f Center = Eigen::Vector3f::Zero(); int numRegions = 0; for (int i = 0; i < (int)m->mhcApi->m->isRegionNeighbor[regionId].size(); ++i) { if (m->mhcApi->m->isRegionNeighbor[regionId][i]) { Center += state.PatchTranslation(i); numRegions++; } } Center /= (float)numRegions; Eigen::Vector3f Offset = state.PatchTranslation(regionId) - Center; return { Center, Offset }; };
3570   Объявляет — auto updateNewState = [&](int regionId) { const Eigen::VectorXf faceCoeffs = m->faceState->PatchPcaWeights(regionId); const Eigen::Vector3f faceTranslation = m->faceState->PatchTranslation(regionId); const auto [relativeFaceOrigin, relativeFaceOffset] = relativePatchTranslation(*m->faceState, regionId); Eigen::Vector3f translation = faceTranslation; const float faceScale = m->faceState->PatchScale(regionId); Eigen::VectorXf coeffs = faceCoeffs; std::vector<Eigen::Quaternionf> qs; std::vector<float> qsWeights; float scale = faceScale; Eigen::Matrix<float, 3, -1> vertexDeltas = Eigen::Matrix<float, 3, -1>::Zero(3, m->mhcApi->m->patchBlendModel->NumVerticesForPatch(regionId)); if (m->faceState->HasPatchVertexDeltas(regionId)) { vertexDeltas = m->faceState->PatchVertexDeltas(regionId); } const Eigen::Matrix<float, 3, -1> initVertexDeltas = vertexDeltas; for (int k = 0; k < (int)states.size(); ++k) { const auto& [alpha, state] = states[k]; auto delta = (state->m->faceState->PatchPcaWeights(regionId) - faceCoeffs); coeffs += alpha * delta; qs.push_back(state->m->faceState->PatchRotation(regionId)); qsWeights.push_back(alpha); if (InBlendOptions.bBlendRelativeTranslation) { const auto [patchRelativeFaceOrigin, patchRelativeFaceOffset] = relativePatchTranslation(*state->m->faceState, regionId); translation += alpha * (relativeFaceOrigin + patchRelativeFaceOffset - faceTranslation); } else { translation += alpha * (state->m->faceState->PatchTranslation(regionId) - faceTranslation); } scale += alpha * (state->m->faceState->PatchScale(regionId) - faceScale); if (state->m->faceState->HasPatchVertexDeltas(regionId)) { float vertexDeltaScale = state->m->settings->GlobalVertexDeltaScale(); if (regionId < (int)state->m->settings->m->evaluationSettings.regionVertexDeltaScales.size()) { vertexDeltaScale *= state->m->settings->m->evaluationSettings.regionVertexDeltaScales[regionId]; } vertexDeltas += alpha * (vertexDeltaScale * state->m->faceState->PatchVertexDeltas(regionId) - initVertexDeltas); } else { vertexDeltas -= alpha * initVertexDeltas; } } Eigen::Quaternionf q = WeightedQuaternionAverage<float>(qs, qsWeights); if ((InBlendOptions.Type == FaceAttribute::Both) || (InBlendOptions.Type == FaceAttribute::Features)) { newFaceState->SetPatchPcaWeights(regionId, coeffs); if (vertexDeltas.squaredNorm() > 0) { newFaceState->SetPatchVertexDeltas(regionId, vertexDeltas); } else { newFaceState->ResetPatchVertexDeltas(regionId); } } if ((InBlendOptions.Type == FaceAttribute::Both) || (InBlendOptions.Type == FaceAttribute::Proportions)) { newFaceState->SetPatchRotation(regionId, newFaceState->PatchRotation(regionId).slerp(totalAlpha, q)); newFaceState->SetPatchTranslation(regionId, translation); newFaceState->SetPatchScale(regionId, scale); } };
3641   Объявляет — std::vector<bool> patchesBlended(newFaceState->NumPatches(), false);
3643   Если (blendAll)
3645     Цикл — for (int r = 0; r < newFaceState->NumPatches(); ++r)
3647       Если (r != m->mhcApi->GetNeckRegionIndex())
3649         Вызывает updateNewState(r)
3650         Записывает в patchesBlended[r] значение true
3654   Иначе
3656     Вызывает updateNewState(GizmoIndex)
3657     Записывает в patchesBlended[GizmoIndex] значение true
3658     Если (m->dmtGizmoData->HasSymmetry() && InBlendOptions.bBlendSymmetrically)
3660       Объявляет — const int symmetricIndex = m->dmtGizmoData->symmetries[GizmoIndex];
3661       Если ((symmetricIndex >= 0) && (symmetricIndex != GizmoIndex))
3663         Вызывает updateNewState(symmetricIndex)
3664         Записывает в patchesBlended[symmetricIndex] значение true
3669   Записывает в m->faceState значение newFaceState
3671   Вызывает m->UpdateCombinedState()
3672   Возвращает true
3674   Обработчик исключения — catch (const std::exception& e)
3676     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset state: {}", e.what())
```

<a id="sym-496489"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend::__anoned9be1390502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3553 · function

```
std::pair<Eigen::Vector3f,Eigen::Vector3f> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend::__anoned9be1390502(const PatchBlendModel<float>::State& state, int regionId)
```

Лямбда AST · строки 3553–3567

```
3552 Захват лямбды — [&]
3554 Объявляет — Eigen::Vector3f Center = Eigen::Vector3f::Zero();
3555 Объявляет — int numRegions = 0;
3556 Цикл — for (int i = 0; i < (int)m->mhcApi->m->isRegionNeighbor[regionId].size(); ++i)
3558   Если (m->mhcApi->m->isRegionNeighbor[regionId][i])
3560     Обновляет Center операцией += с state.PatchTranslation(i)
3561     Операция — numRegions++
3564 Обновляет Center операцией /= с (float)numRegions
3565 Объявляет — Eigen::Vector3f Offset = state.PatchTranslation(regionId) - Center;
3566 Возвращает { Center, Offset }
```

<a id="sym-496490"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend::__anoned9be1390602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3571 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend::__anoned9be1390602(int regionId)
```

Лямбда AST · строки 3571–3639

```
3570 Захват лямбды — [&]
3572 Объявляет — const Eigen::VectorXf faceCoeffs = m->faceState->PatchPcaWeights(regionId);
3573 Объявляет — const Eigen::Vector3f faceTranslation = m->faceState->PatchTranslation(regionId);
3574 Объявляет — const auto [relativeFaceOrigin, relativeFaceOffset] = relativePatchTranslation(*m->faceState, regionId);
3575 Объявляет — Eigen::Vector3f translation = faceTranslation;
3576 Объявляет — const float faceScale = m->faceState->PatchScale(regionId);
3577 Объявляет — Eigen::VectorXf coeffs = faceCoeffs;
3578 Объявляет — std::vector<Eigen::Quaternionf> qs;
3579 Объявляет — std::vector<float> qsWeights;
3580 Объявляет — float scale = faceScale;
3581 Объявляет — Eigen::Matrix<float, 3, -1> vertexDeltas = Eigen::Matrix<float, 3, -1>::Zero(3, m->mhcApi->m->patchBlendModel->NumVerticesForPatch(regionId));
3582 Если (m->faceState->HasPatchVertexDeltas(regionId))
3584   Записывает в vertexDeltas значение m->faceState->PatchVertexDeltas(regionId)
3586 Объявляет — const Eigen::Matrix<float, 3, -1> initVertexDeltas = vertexDeltas;
3588 Цикл — for (int k = 0; k < (int)states.size(); ++k)
3590   Объявляет — const auto& [alpha, state] = states[k];
3591   Объявляет — auto delta = (state->m->faceState->PatchPcaWeights(regionId) - faceCoeffs);
3592   Обновляет coeffs операцией += с alpha * delta
3593   Вызывает qs.push_back(state->m->faceState->PatchRotation(regionId))
3594   Вызывает qsWeights.push_back(alpha)
3595   Если (InBlendOptions.bBlendRelativeTranslation)
3597     Объявляет — const auto [patchRelativeFaceOrigin, patchRelativeFaceOffset] = relativePatchTranslation(*state->m->faceState, regionId);
3598     Обновляет translation операцией += с alpha * (relativeFaceOrigin + patchRelativeFaceOffset - faceTranslation)
3600   Иначе
3602     Обновляет translation операцией += с alpha * (state->m->faceState->PatchTranslation(regionId) - faceTranslation)
3604   Обновляет scale операцией += с alpha * (state->m->faceState->PatchScale(regionId) - faceScale)
3605   Если (state->m->faceState->HasPatchVertexDeltas(regionId))
3607     Объявляет — float vertexDeltaScale = state->m->settings->GlobalVertexDeltaScale();
3608     Если (regionId < (int)state->m->settings->m->evaluationSettings.regionVertexDeltaScales.size())
3610       Обновляет vertexDeltaScale операцией *= с state->m->settings->m->evaluationSettings.regionVertexDeltaScales[regionId]
3612     Обновляет vertexDeltas операцией += с alpha * (vertexDeltaScale * state->m->faceState->PatchVertexDeltas(regionId) - initVertexDeltas)
3614   Иначе
3616     Обновляет vertexDeltas операцией -= с alpha * initVertexDeltas
3620 Объявляет — Eigen::Quaternionf q = WeightedQuaternionAverage<float>(qs, qsWeights);
3621 Если ((InBlendOptions.Type == FaceAttribute::Both) || (InBlendOptions.Type == FaceAttribute::Features))
3623   Вызывает newFaceState->SetPatchPcaWeights(regionId, coeffs)
3624   Если (vertexDeltas.squaredNorm() > 0)
3626     Вызывает newFaceState->SetPatchVertexDeltas(regionId, vertexDeltas)
3628   Иначе
3630     Вызывает newFaceState->ResetPatchVertexDeltas(regionId)
3633 Если ((InBlendOptions.Type == FaceAttribute::Both) || (InBlendOptions.Type == FaceAttribute::Proportions))
3635   Вызывает newFaceState->SetPatchRotation(regionId, newFaceState->PatchRotation(regionId).slerp(totalAlpha, q))
3636   Вызывает newFaceState->SetPatchTranslation(regionId, translation)
3637   Вызывает newFaceState->SetPatchScale(regionId, scale)
```

<a id="sym-496491"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3680 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo(int GizmoIndex,const float DeltaXYZ[3],bool bInSymmetric)
```

Границы Ctags · строки 3680–3685

```
3682 Объявляет — TranslateGizmoOptions translateGizmoOptions;
3683 Записывает в translateGizmoOptions.bSymmetric значение bInSymmetric
3684 Возвращает TranslateGizmo(GizmoIndex, DeltaXYZ, translateGizmoOptions)
```

<a id="sym-496492"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3687 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo(int InGizmoIndex,const float InDeltaXYZ[3],const TranslateGizmoOptions & InTranslateGizmoOptions)
```

Границы Ctags · строки 3687–3727

```
3689 Защищённый блок — try
3691   Операция — TITAN_RESET_ERROR
3692   Если (!HasGizmo(InGizmoIndex))
3694     Возвращает false
3697   Объявляет — auto newFaceState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3699   Объявляет — Eigen::Vector3f CurrentPosition = newFaceState->PatchTranslation(InGizmoIndex);
3700   Объявляет — Eigen::Vector3f DeltaXYZ = Eigen::Map<const Eigen::Vector3f>(InDeltaXYZ);
3701   Объявляет — Eigen::Vector3f NewPosition = CurrentPosition + DeltaXYZ;
3703   Если (InTranslateGizmoOptions.bEnforceBounds)
3705     Объявляет — Eigen::Vector3f MinPosition;
3706     Объявляет — Eigen::Vector3f MaxPosition;
3707     Вызывает GetGizmoPositionBounds(InGizmoIndex, MinPosition.data(), MaxPosition.data(), InTranslateGizmoOptions.BBoxReduction, /*bInExpandToCurrent*/ true)
3708     Объявляет — Eigen::Vector3f NewBoundedPosition = NewPosition.array().max(MinPosition.array()).min(MaxPosition.array());
3709     Объявляет — Eigen::Vector3f BoundDelta = NewPosition - NewBoundedPosition;
3710     Записывает в NewPosition значение NewBoundedPosition.array() += 2.0f / (1.0f + (-2.0f * BoundDelta.array() * InTranslateGizmoOptions.BBoxSoftBound).exp()) - 1.0f
3713   Вызывает newFaceState->SetPatchTranslation(InGizmoIndex, NewPosition)
3714   Если (InTranslateGizmoOptions.bSymmetric && m->dmtGizmoData->HasSymmetry())
3716     Вызывает newFaceState->SymmetricRegionCopy(m->dmtGizmoData->symmetries, InGizmoIndex, /*includingPcaWeights=*/false)
3719   Записывает в m->faceState значение newFaceState
3720   Вызывает m->UpdateCombinedState()
3721   Возвращает true
3723   Обработчик исключения — catch (const std::exception& e)
3725     Вызывает TITAN_HANDLE_EXCEPTION("failure to translate gizmo: {}", e.what())
```

<a id="sym-496493"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3729 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoPosition(int InGizmoIndex,const float InPosition[3],const GizmoPositionOptions & InGizmoPositionOptions)
```

Границы Ctags · строки 3729–3763

```
3731 Защищённый блок — try
3733   Операция — TITAN_RESET_ERROR
3734   Если (!HasGizmo(InGizmoIndex))
3736     Возвращает false
3739   Объявляет — Eigen::Vector3f Position = Eigen::Map<const Eigen::Vector3f>(InPosition);
3740   Если (InGizmoPositionOptions.bEnforceBounds)
3742     Объявляет — Eigen::Vector3f minPosition;
3743     Объявляет — Eigen::Vector3f maxPosition;
3744     Вызывает GetGizmoPositionBounds(InGizmoIndex, minPosition.data(), maxPosition.data(), InGizmoPositionOptions.BBoxReduction, /*bInExpandToCurrent*/ true)
3745     Записывает в Position.array() значение Position.array().max(minPosition.array()).min(maxPosition.array())
3748   Объявляет — auto newFaceState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3749   Вызывает newFaceState->SetPatchTranslation(InGizmoIndex, Position)
3750   Если (InGizmoPositionOptions.bSymmetric && m->dmtGizmoData->HasSymmetry())
3752     Вызывает newFaceState->SymmetricRegionCopy(m->dmtGizmoData->symmetries, InGizmoIndex, /*includingPcaWeights=*/false)
3755   Записывает в m->faceState значение newFaceState
3756   Вызывает m->UpdateCombinedState()
3757   Возвращает true
3759   Обработчик исключения — catch (const std::exception& e)
3761     Вызывает TITAN_HANDLE_EXCEPTION("failure to set gizmo rotation: {}", e.what())
```

<a id="sym-496494"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3765 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPosition(int InGizmoIndex,float OutPosition[3]) const
```

Границы Ctags · строки 3765–3782

```
3767 Защищённый блок — try
3769   Операция — TITAN_RESET_ERROR
3770   Если (!HasGizmo(InGizmoIndex))
3772     Возвращает false
3774   Объявляет — Eigen::Map<Eigen::Vector3f> Position(OutPosition);
3775   Записывает в Position значение m->faceState->PatchTranslation(InGizmoIndex)
3776   Возвращает true
3778   Обработчик исключения — catch (const std::exception& e)
3780     Вызывает TITAN_HANDLE_EXCEPTION("failure to get gizmo translation: {}", e.what())
```

<a id="sym-496495"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPositionBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3784 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPositionBounds(int InGizmoIndex,float OutMinPosition[3],float OutMaxPosition[3],float InBBoxReduction,bool bInExpandToCurrent) const
```

Границы Ctags · строки 3784–3819

```
3786 Защищённый блок — try
3788   Операция — TITAN_RESET_ERROR
3789   Если (!HasGizmo(InGizmoIndex))
3791     Возвращает false
3793   Объявляет — Eigen::Vector3f MinPosition = m->mhcApi->m->regionTranslationRanges[InGizmoIndex].first;
3794   Объявляет — Eigen::Vector3f MaxPosition = m->mhcApi->m->regionTranslationRanges[InGizmoIndex].second;
3795   Объявляет — Eigen::Vector3f Delta = MaxPosition - MinPosition;
3796   Объявляет — float BBoxReduction = std::min(InBBoxReduction, 0.5f);
3797   Обновляет MinPosition операцией += с Delta * BBoxReduction
3798   Обновляет MaxPosition операцией -= с Delta * BBoxReduction
3800   Объявляет — Eigen::Map<Eigen::Vector3f> MapMinPosition(OutMinPosition);
3801   Объявляет — Eigen::Map<Eigen::Vector3f> MapMaxPosition(OutMaxPosition);
3802   Если (bInExpandToCurrent)
3804     Объявляет — Eigen::Vector3f CurrentPosition = m->faceState->PatchTranslation(InGizmoIndex);
3805     Записывает в MapMinPosition значение CurrentPosition.array().min(MinPosition.array())
3806     Записывает в MapMaxPosition значение CurrentPosition.array().max(MaxPosition.array())
3808   Иначе
3810     Записывает в MapMinPosition значение MinPosition
3811     Записывает в MapMaxPosition значение MaxPosition
3813   Возвращает true
3815   Обработчик исключения — catch (const std::exception& e)
3817     Вызывает TITAN_HANDLE_EXCEPTION("failure to get translate gizmo bounds: {}", e.what())
```

<a id="sym-496496"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3821 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation(int InGizmoIndex,const float InEulers[3],bool bInSymmetric)
```

Границы Ctags · строки 3821–3826

```
3823 Объявляет — GizmoRotationOptions Options;
3824 Записывает в Options.bSymmetric значение bInSymmetric
3825 Возвращает SetGizmoRotation(InGizmoIndex, InEulers, Options)
```

<a id="sym-496497"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3828 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation(int InGizmoIndex,const float InEulers[3],const GizmoRotationOptions & InGizmoRotationOptions)
```

Границы Ctags · строки 3828–3862

```
3830 Защищённый блок — try
3832   Операция — TITAN_RESET_ERROR
3833   Если (!HasGizmo(InGizmoIndex))
3835     Возвращает false
3838   Объявляет — Eigen::Vector3f Eulers = Eigen::Map<const Eigen::Vector3f>(InEulers);
3839   Если (InGizmoRotationOptions.bEnforceBounds)
3841     Объявляет — Eigen::Vector3f minEulers;
3842     Объявляет — Eigen::Vector3f maxEulers;
3843     Вызывает GetGizmoRotationBounds(InGizmoIndex, minEulers.data(), maxEulers.data(), /*bInExpandToCurrent*/ true)
3844     Записывает в Eulers.array() значение Eulers.array().max(minEulers.array()).min(maxEulers.array())
3847   Объявляет — auto newFaceState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3848   Вызывает newFaceState->SetPatchRotationEulerDegrees(InGizmoIndex, Eulers)
3849   Если (InGizmoRotationOptions.bSymmetric && m->dmtGizmoData->HasSymmetry())
3851     Вызывает newFaceState->SymmetricRegionCopy(m->dmtGizmoData->symmetries, InGizmoIndex, /*includingPcaWeights=*/false)
3854   Записывает в m->faceState значение newFaceState
3855   Вызывает m->UpdateCombinedState()
3856   Возвращает true
3858   Обработчик исключения — catch (const std::exception& e)
3860     Вызывает TITAN_HANDLE_EXCEPTION("failure to set gizmo rotation: {}", e.what())
```

<a id="sym-496498"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotationBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3864 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotationBounds(int InGizmoIndex,float OutMinEuler[3],float OutMaxEuler[3],bool bInExpandToCurrent) const
```

Границы Ctags · строки 3864–3895

```
3866 Защищённый блок — try
3868   Операция — TITAN_RESET_ERROR
3869   Если (!HasGizmo(InGizmoIndex))
3871     Возвращает false
3873   Объявляет — Eigen::Vector3f MinEuler = m->mhcApi->m->regionRotationRanges[InGizmoIndex].first;
3874   Объявляет — Eigen::Vector3f MaxEuler = m->mhcApi->m->regionRotationRanges[InGizmoIndex].second;
3876   Объявляет — Eigen::Map<Eigen::Vector3f> MapMinEuler(OutMinEuler);
3877   Объявляет — Eigen::Map<Eigen::Vector3f> MapMaxEuler(OutMaxEuler);
3878   Если (bInExpandToCurrent)
3880     Объявляет — Eigen::Vector3f CurrentEuler = m->faceState->PatchRotationEulerDegrees(InGizmoIndex);
3881     Записывает в MapMinEuler значение CurrentEuler.array().min(MinEuler.array())
3882     Записывает в MapMaxEuler значение CurrentEuler.array().max(MaxEuler.array())
3884   Иначе
3886     Записывает в MapMinEuler значение MinEuler
3887     Записывает в MapMaxEuler значение MaxEuler
3889   Возвращает true
3891   Обработчик исключения — catch (const std::exception& e)
3893     Вызывает TITAN_HANDLE_EXCEPTION("failure to get gizmo scale bounds: {}", e.what())
```

<a id="sym-496499"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3897 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotation(int InGizmoIndex,float OutEuler[3]) const
```

Границы Ctags · строки 3897–3914

```
3899 Защищённый блок — try
3901   Операция — TITAN_RESET_ERROR
3902   Если (!HasGizmo(InGizmoIndex))
3904     Возвращает false
3906   Объявляет — Eigen::Map<Eigen::Vector3f> eul(OutEuler);
3907   Записывает в eul значение m->faceState->PatchRotationEulerDegrees(InGizmoIndex)
3908   Возвращает true
3910   Обработчик исключения — catch (const std::exception& e)
3912     Вызывает TITAN_HANDLE_EXCEPTION("failure to set gizmo rotation: {}", e.what())
```

<a id="sym-496500"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3916 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale(int InGizmoIndex,float InScale,bool bInSymmetric)
```

Границы Ctags · строки 3916–3921

```
3918 Объявляет — GizmoScalingOptions Options;
3919 Записывает в Options.bSymmetric значение bInSymmetric
3920 Возвращает SetGizmoScale(InGizmoIndex, InScale, Options)
```

<a id="sym-496501"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3923 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale(int InGizmoIndex,float InScale,const GizmoScalingOptions & InGizmoScalingOptions)
```

Границы Ctags · строки 3923–3956

```
3925 Защищённый блок — try
3927   Операция — TITAN_RESET_ERROR
3928   Если (!HasGizmo(InGizmoIndex))
3930     Возвращает false
3933   Объявляет — float scale = InScale;
3934   Если (InGizmoScalingOptions.bEnforceBounds)
3936     Объявляет — float minScale { scale };
3937     Объявляет — float maxScale { scale };
3938     Вызывает GetGizmoScaleBounds(InGizmoIndex, minScale, maxScale, /*bInExpandToCurrent*/ true)
3939     Записывает в scale значение std::clamp(scale, minScale, maxScale)
3942   Объявляет — auto newFaceState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
3943   Вызывает newFaceState->SetPatchScale(InGizmoIndex, scale)
3944   Если (InGizmoScalingOptions.bSymmetric && m->dmtGizmoData->HasSymmetry())
3946     Вызывает newFaceState->SymmetricRegionCopy(m->dmtGizmoData->symmetries, InGizmoIndex, /*includingPcaWeights=*/false)
3948   Записывает в m->faceState значение newFaceState
3949   Вызывает m->UpdateCombinedState()
3950   Возвращает true
3952   Обработчик исключения — catch (const std::exception& e)
3954     Вызывает TITAN_HANDLE_EXCEPTION("failure to set gizmo scale: {}", e.what())
```

<a id="sym-496502"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScaleBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3958 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScaleBounds(int InGizmoIndex,float & OutMinScale,float & OutMaxScale,bool bInExpandToCurrent) const
```

Границы Ctags · строки 3958–3984

```
3960 Защищённый блок — try
3962   Операция — TITAN_RESET_ERROR
3963   Если (!HasGizmo(InGizmoIndex))
3965     Возвращает false
3967   Если (bInExpandToCurrent)
3969     Объявляет — const float currentScale = m->faceState->PatchScale(InGizmoIndex);
3970     Записывает в OutMinScale значение std::min(currentScale, m->mhcApi->m->regionScaleRanges[InGizmoIndex].first)
3971     Записывает в OutMaxScale значение std::max(currentScale, m->mhcApi->m->regionScaleRanges[InGizmoIndex].second)
3973   Иначе
3975     Записывает в OutMinScale значение m->mhcApi->m->regionScaleRanges[InGizmoIndex].first
3976     Записывает в OutMaxScale значение m->mhcApi->m->regionScaleRanges[InGizmoIndex].second
3978   Возвращает true
3980   Обработчик исключения — catch (const std::exception& e)
3982     Вызывает TITAN_HANDLE_EXCEPTION("failure to get gizmo scale bounds: {}", e.what())
```

<a id="sym-496503"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 3986 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScale(int GizmoIndex,float & scale) const
```

Границы Ctags · строки 3986–4002

```
3988 Защищённый блок — try
3990   Операция — TITAN_RESET_ERROR
3991   Если (!HasGizmo(GizmoIndex))
3993     Возвращает false
3995   Записывает в scale значение m->faceState->PatchScale(GizmoIndex)
3996   Возвращает true
3998   Обработчик исключения — catch (const std::exception& e)
4000     Вызывает TITAN_HANDLE_EXCEPTION("failure to get gizmo scale: {}", e.what())
```

<a id="sym-496504"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGlobalScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4004 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGlobalScale(float scale)
```

Границы Ctags · строки 4004–4018

```
4006 Защищённый блок — try
4008   Операция — TITAN_RESET_ERROR
4009   Записывает в m->faceScale значение scale
4010   Вызывает m->UpdateCombinedState()
4011   Вызывает m->UpdateBodyDeltas()
4012   Возвращает true
4014   Обработчик исключения — catch (const std::exception& e)
4016     Вызывает TITAN_HANDLE_EXCEPTION("failure to set global scale: {}", e.what())
```

<a id="sym-496505"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGlobalScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4020 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGlobalScale(float & scale) const
```

Границы Ctags · строки 4020–4032

```
4022 Защищённый блок — try
4024   Операция — TITAN_RESET_ERROR
4025   Записывает в scale значение m->combinedScale
4026   Возвращает true
4028   Обработчик исключения — catch (const std::exception& e)
4030     Вызывает TITAN_HANDLE_EXCEPTION("failure to get global scale: {}", e.what())
```

<a id="sym-496506"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4034 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetFaceScale(float scale)
```

Границы Ctags · строки 4034–4048

```
4036 Защищённый блок — try
4038   Операция — TITAN_RESET_ERROR
4039   Записывает в m->faceScale значение scale
4040   Вызывает m->UpdateCombinedState()
4041   Вызывает m->UpdateBodyDeltas()
4042   Возвращает true
4044   Обработчик исключения — catch (const std::exception& e)
4046     Вызывает TITAN_HANDLE_EXCEPTION("failure to set global scale: {}", e.what())
```

<a id="sym-496507"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4050 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetFaceScale(float & scale) const
```

Границы Ctags · строки 4050–4062

```
4052 Защищённый блок — try
4054   Операция — TITAN_RESET_ERROR
4055   Записывает в scale значение m->faceScale
4056   Возвращает true
4058   Обработчик исключения — catch (const std::exception& e)
4060     Вызывает TITAN_HANDLE_EXCEPTION("failure to get global scale: {}", e.what())
```

<a id="sym-496508"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4064 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateLandmark(int LandmarkIndex,const float DeltaXYZ[3],bool bInSymmetric)
```

Границы Ctags · строки 4064–4120

```
4066 Защищённый блок — try
4068   Операция — TITAN_RESET_ERROR
4069   Объявляет — const Eigen::Vector3f delta = Eigen::Map<const Eigen::Vector3f>(DeltaXYZ);
4070   Объявляет — auto newState = std::make_shared<PatchBlendModel<float>::State>(*m->State());
4072   Если (fabs(m->dmtModel->GetRegularizationWeight() - m->settings->m->dmtSettings.dmtRegularization) > 1e-7)
4074     Объявляет — auto newDmtModel = m->mhcApi->m->defaultState->m->dmtModel->Clone();
4075     Вызывает newDmtModel->Init(m->dmtLandmarkData->vertexIndices, m->mhcApi->m->patchBlendModelDataManipulator->NumJoints(), m->settings->m->dmtSettings.singleRegionPerLandmark, m->settings->m->dmtSettings.dmtRegularization)
4079     Записывает в m->dmtModel значение newDmtModel
4081   Объявляет — DmtModel<float>::SolveOptions solverOptions;
4082   Записывает в solverOptions.symmetric значение bInSymmetric
4083   Записывает в solverOptions.pcaThreshold значение m->settings->m->dmtSettings.dmtPcaThreshold
4084   Записывает в solverOptions.markerCompensate значение m->settings->m->dmtSettings.dmtStabilizeFixLandmarks
4085   Вызывает m->dmtModel->ForwardDmtDelta(*newState, LandmarkIndex, delta, solverOptions)
4086   Записывает в m->faceState значение newState
4087   Вызывает m->UpdateCombinedState()
4114   Возвращает true
4116   Обработчик исключения — catch (const std::exception& e)
4118     Вызывает TITAN_HANDLE_EXCEPTION("failure to translate landmark: {}", e.what())
```

<a id="sym-496509"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4122 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasLandmark(int VertexIndex) const
```

Границы Ctags · строки 4122–4125

```
4124 Возвращает GetItemIndex<int>(m->dmtLandmarkData->vertexIndices, VertexIndex) >= 0
```

<a id="sym-496510"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AddLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4127 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AddLandmark(int VertexIndex)
```

Границы Ctags · строки 4127–4161

```
4129 Защищённый блок — try
4131   Операция — TITAN_RESET_ERROR
4132   Объявляет — auto newDmtLandmarkData = std::make_shared<DmtLandmarkData>(*m->dmtLandmarkData);
4134   Если (GetItemIndex<int>(m->dmtLandmarkData->vertexIndices, VertexIndex) >= 0)
4136     Возвращает false
4139   Вызывает newDmtLandmarkData->vertexIndices.push_back(VertexIndex)
4141   Если ((m->mhcApi->m->symmetries.size() > 0) && (m->mhcApi->m->symmetries[VertexIndex] != VertexIndex))
4143     Вызывает newDmtLandmarkData->vertexIndices.push_back(m->mhcApi->m->symmetries[VertexIndex])
4145   Записывает в newDmtLandmarkData->symmetries значение GetSymmetricIndices(newDmtLandmarkData->vertexIndices, m->mhcApi->m->symmetries)
4146   Записывает в m->dmtLandmarkData значение newDmtLandmarkData
4148   Объявляет — auto newDmtModel = m->mhcApi->m->defaultState->m->dmtModel->Clone();
4149   Вызывает newDmtModel->Init(newDmtLandmarkData->vertexIndices, m->mhcApi->m->patchBlendModelDataManipulator->NumJoints(), m->settings->m->dmtSettings.singleRegionPerLandmark, m->settings->m->dmtSettings.dmtRegularization)
4153   Записывает в m->dmtModel значение newDmtModel
4155   Возвращает true
4157   Обработчик исключения — catch (const std::exception& e)
4159     Вызывает TITAN_HANDLE_EXCEPTION("failure to add landmark: {}", e.what())
```

<a id="sym-496511"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::RemoveLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4163 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::RemoveLandmark(int LandmarkIndex)
```

Границы Ctags · строки 4163–4196

```
4165 Защищённый блок — try
4167   Операция — TITAN_RESET_ERROR
4168   Объявляет — auto newDmtLandmarkData = std::make_shared<DmtLandmarkData>(*m->dmtLandmarkData);
4170   Объявляет — std::vector<int> newIndices;
4171   Объявляет — const int symmetricIndex = m->dmtLandmarkData->GetSymmetricIndex(LandmarkIndex);
4172   Цикл — for (int i = 0; i < (int)m->dmtLandmarkData->vertexIndices.size(); ++i)
4174     Если ((i != LandmarkIndex) && (i != symmetricIndex))
4176       Вызывает newIndices.push_back(m->dmtLandmarkData->vertexIndices[i])
4179   Записывает в newDmtLandmarkData->vertexIndices значение newIndices
4180   Записывает в newDmtLandmarkData->symmetries значение GetSymmetricIndices(newDmtLandmarkData->vertexIndices, m->mhcApi->m->symmetries)
4181   Записывает в m->dmtLandmarkData значение newDmtLandmarkData
4183   Объявляет — auto newDmtModel = m->mhcApi->m->defaultState->m->dmtModel->Clone();
4184   Вызывает newDmtModel->Init(newDmtLandmarkData->vertexIndices, m->mhcApi->m->patchBlendModelDataManipulator->NumJoints(), m->settings->m->dmtSettings.singleRegionPerLandmark, m->settings->m->dmtSettings.dmtRegularization)
4188   Записывает в m->dmtModel значение newDmtModel
4190   Возвращает true
4192   Обработчик исключения — catch (const std::exception& e)
4194     Вызывает TITAN_HANDLE_EXCEPTION("failure to remove landmark: {}", e.what())
```

<a id="sym-496512"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectFaceVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4198 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectFaceVertex(const Eigen::Vector3f & InOriginXYZ,const Eigen::Vector3f & InDirectionXYZ,Eigen::Vector3f & OutVertex,Eigen::Vector3f & OutNormal) const
```

Границы Ctags · строки 4198–4231

```
4200 Защищённый блок — try
4202   Операция — TITAN_RESET_ERROR
4203   Объявляет — int VertexID = -1;
4206   Объявляет — Eigen::Matrix<float, 3, -1> Vertices;
4207   Если (!m->mhcApi->Evaluate(*this, Vertices))
4209     Возвращает VertexID
4212   Объявляет — int vID = m->mhcApi->SelectVertex(Vertices, InOriginXYZ, InDirectionXYZ);
4213   Объявляет — auto faceRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
4215   Если (vID >= faceRange.first && vID < faceRange.second)
4217     Записывает в VertexID значение vID - faceRange.first
4218     Объявляет — Eigen::Matrix<float, 3, -1> Normals(3, faceRange.second - faceRange.first);
4220     Вызывает m->mhcApi->m->archetypeTriangulatedMeshes[0].CalculateVertexNormalsRef(Vertices(Eigen::all, Eigen::seq(faceRange.first, faceRange.second - 1)), Normals, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/false, m->mhcApi->m->threadPool.get())
4221     Записывает в OutVertex значение Vertices.col(vID)
4222     Записывает в OutNormal значение Normals.col(vID - faceRange.first)
4225   Возвращает VertexID
4227   Обработчик исключения — catch (const std::exception& e)
4229     Вызывает TITAN_CHECK_OR_RETURN(false, -1, "failure to select face landmark: {}", e.what())
```

<a id="sym-496513"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetBodyJointsAndBodyFaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4233 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetBodyJointsAndBodyFaceVertices(const float * InBodyBindPoses,const float * InBodyVertices)
```

Границы Ctags · строки 4233–4337

```
4235 Защищённый блок — try
4237   Операция — TITAN_RESET_ERROR
4238   Объявляет — const int numBodyJoints = m->mhcApi->m->archetypeBodyGeometry ? m->mhcApi->m->archetypeBodyGeometry->GetJointRig().NumJoints() : 0;
4239   Объявляет — const int numFaceJoints = m->mhcApi->m->archetypeFaceGeometry ? m->mhcApi->m->archetypeFaceGeometry->GetJointRig().NumJoints() : 0;
4241   Если (InBodyBindPoses && (numBodyJoints > 0))
4244     Объявляет — Eigen::Map<const Eigen::VectorX<Eigen::Matrix4f>> bodyBindPosesMap((const Eigen::Matrix4f*)InBodyBindPoses, numBodyJoints);
4245     Объявляет — auto bodyJointPositions = std::make_shared<Eigen::Matrix<float, 3, -1>>(3, numBodyJoints);
4246     Цикл — for (int jointIndex = 0; jointIndex < numBodyJoints; ++jointIndex)
4248       Записывает в bodyJointPositions->col(jointIndex) значение bodyBindPosesMap[jointIndex].block(0, 3, 3, 1)
4250     Записывает в m->bodyJointPositions значение bodyJointPositions
4252   Иначе
4254     Вызывает m->bodyJointPositions.reset()
4257   Если (InBodyVertices)
4260     Объявляет — auto faceRange = m->mhcApi->m->patchBlendModelDataManipulator->GetRangeForMeshIndex(0);
4261     Вызывает CARBON_ASSERT(faceRange.first == numFaceJoints, "number of face joints should match the model")
4262     Объявляет — const int numFaceVertices = faceRange.second - faceRange.first;
4264     Объявляет — auto bodyVertices = std::make_shared<Eigen::Matrix<float, 3, -1>>();
4265     Записывает в *bodyVertices значение Eigen::Map<const Eigen::Matrix<float, 3, -1>>(InBodyVertices, 3, numFaceVertices)
4266     Записывает в m->bodyFaceVertices значение bodyVertices
4269     Если (m->bodyJointPositions)
4271       Объявляет — float bodyScale = 1.0f;
4272       Объявляет — auto it = m->mhcApi->m->masks.find(BodyBlendMaskName);
4273       Если (it != m->mhcApi->m->masks.end())
4276         Объявляет — Eigen::Matrix4f AtA = Eigen::Matrix4f::Zero();
4277         Объявляет — Eigen::Vector4f Atb = Eigen::Vector4f::Zero();
4278         Объявляет — Eigen::Matrix<float, 3, 4> A = Eigen::Matrix<float, 3, 4>::Zero();
4279         Вызывает A.rightCols(3).setIdentity()
4280         Объявляет — Eigen::Vector3f b = Eigen::Vector3f::Zero();
4282         Цикл — for (int vID = 0; vID < it->second.NumVertices(); ++vID)
4284           Объявляет — float weight = 1.0f - it->second.Weights()[vID];
4285           Если (weight > 0)
4288             Объявляет — Eigen::Vector3f vertex = m->mhcApi->m->patchBlendModel->BaseVertices().col(numFaceJoints + vID);
4289             Записывает в A.col(0) значение vertex
4290             Записывает в b значение bodyVertices->col(vID)
4291             Обновляет AtA операцией += с A.transpose() * A * weight
4292             Обновляет Atb операцией += с A.transpose() * b * weight
4296         Записывает в bodyScale значение (AtA.inverse() * Atb)[0]
4300       Объявляет — auto archetypeFaceJoints = m->mhcApi->m->patchBlendModel->BaseVertices().leftCols(numFaceJoints);
4301       Объявляет — Eigen::Matrix3Xf commonFaceJoints = m->mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromFaceJoints(archetypeFaceJoints);
4302       Объявляет — Eigen::Matrix3Xf commonBodyJoints = m->mhcApi->m->faceToBodySkinning->ExtractCommonJointsFromBodyJoints(*m->bodyJointPositions);
4303       Объявляет — Eigen::Matrix3Xf bodyToFaceJointDeltas = commonFaceJoints - commonBodyJoints / bodyScale;
4306       Объявляет — const int meshIndex = 0;
4307       Объявляет — auto canoncialBodyVertices = std::make_shared<Eigen::Matrix<float, 3, -1>>(*bodyVertices / bodyScale);
4308       Вызывает m->mhcApi->m->faceToBodySkinning->UpdateVertices(meshIndex, *canoncialBodyVertices, bodyToFaceJointDeltas)
4309       Записывает в m->canoncialBodyVertices значение canoncialBodyVertices
4311       Если (!m->settings->m->evaluationSettings.lockBodyFaceState)
4313         Объявляет — auto bodyState = std::make_shared<PatchBlendModel<float>::State>(*m->faceState);
4314         Вызывает m->mhcApi->m->fastPatchModelFitting->Fit(*bodyState, *canoncialBodyVertices, m->settings->m->bodyFitSettings)
4315         Записывает в m->bodyState значение bodyState
4317       Записывает в m->bodyScale значение bodyScale
4318       Вызывает m->UpdateCombinedState()
4319       Вызывает m->UpdateBodyDeltas()
4322   Иначе
4324     Вызывает m->bodyFaceVertices.reset()
4325     Вызывает m->bodyDeltas.reset()
4326     Вызывает m->bodyState.reset()
4327     Вызывает m->canoncialBodyVertices.reset()
4328     Записывает в m->bodyScale значение 1.0f
4329     Вызывает m->UpdateCombinedState()
4331   Возвращает true
4333   Обработчик исключения — catch (const std::exception& e)
4335     Вызывает TITAN_HANDLE_EXCEPTION("failure to set body joints and deltas: {}", e.what())
```

<a id="sym-496514"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4340 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetVariant(const std::string & VariantType,float * VariantValues) const
```

Границы Ctags · строки 4340–4365

```
4342 Защищённый блок — try
4344   Если (!VariantValues)
4346     Возвращает true
4349   Объявляет — auto it = m->variantValues.find(VariantType);
4350   Если (it != m->variantValues.end())
4352     Вызывает std::memcpy(VariantValues, it->second->data(), sizeof(float) * it->second->size())
4353     Возвращает true
4355   Иначе
4357     Вызывает std::memset(VariantValues, 0, sizeof(float) * m->mhcApi->GetVariantNames(VariantType).size())
4359   Возвращает true
4361   Обработчик исключения — catch (const std::exception& e)
4363     Вызывает TITAN_HANDLE_EXCEPTION("failure to get variant: {}", e.what())
```

<a id="sym-496515"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSerializationVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4367 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSerializationVersion() const
```

Границы Ctags · строки 4367–4370

```
4369 Возвращает m->serializationVersionOnLoad
```

<a id="sym-496516"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetHFVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4372 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetHFVariant(int HFIndex)
```

Границы Ctags · строки 4372–4383

```
4374 Защищённый блок — try
4376   Записывает в m->hfVariant значение HFIndex
4377   Возвращает true
4379   Обработчик исключения — catch (const std::exception& e)
4381     Вызывает TITAN_HANDLE_EXCEPTION("failure to set hf variant: {}", e.what())
```

<a id="sym-496517"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHFVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4385 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHFVariant() const
```

Границы Ctags · строки 4385–4388

```
4387 Возвращает m->hfVariant
```

<a id="sym-496518"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4390 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetVariant(const std::string & VariantType,const float * VariantValues)
```

Границы Ctags · строки 4390–4419

```
4392 Защищённый блок — try
4394   Объявляет — auto it = m->mhcApi->m->variants.find(VariantType);
4395   Если (it != m->mhcApi->m->variants.end())
4397     Объявляет — int numParameters = it->second->NumParameters();
4398     Объявляет — auto coeffs = Eigen::Map<const Eigen::VectorXf>(VariantValues, numParameters);
4399     Если (VariantValues && (coeffs.squaredNorm() > 0))
4401       Записывает в m->variantValues[VariantType] значение std::make_shared<Eigen::VectorXf>(coeffs)
4403     Иначе
4406       Объявляет — auto itValues = m->variantValues.find(VariantType);
4407       Если (itValues != m->variantValues.end())
4409         Вызывает m->variantValues.erase(VariantType)
4413   Возвращает true
4415   Обработчик исключения — catch (const std::exception& e)
4417     Вызывает TITAN_HANDLE_EXCEPTION("failure to set variant: {}", e.what())
```

<a id="sym-496519"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Calibrate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4421 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Calibrate()
```

Границы Ctags · строки 4421–4438

```
4423 Защищённый блок — try
4425   Объявляет — const auto neutralParametersState = m->State()->ConcatenatePatchPcaWeights();
4426   Объявляет — std::map<std::string, Eigen::VectorXf> inputParams;
4427   Записывает в inputParams[m->mhcApi->m->rigCalibrationModelData->GetNeutralName()] значение neutralParametersState
4428   Объявляет — float lambda = 0.01f;
4430   Объявляет — const auto calibrationResult = RigCalibrationCore::CalibrateExpressionsAndSkinning(m->mhcApi->m->rigCalibrationModelData, inputParams, { lambda });
4431   Записывает в m->calibratedModelParameters значение std::make_shared<std::map<std::string, Eigen::VectorXf>>(calibrationResult)
4432   Возвращает true
4434   Обработчик исключения — catch (const std::exception& e)
4436     Вызывает TITAN_HANDLE_EXCEPTION("failure to calibrate expressions: {}", e.what())
```

<a id="sym-496520"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::DumpDataForAR

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4440 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::DumpDataForAR(const std::string & directoryName) const
```

Границы Ctags · строки 4440–4498

```
4442 Защищённый блок — try
4444   Объявляет — Eigen::Matrix<float, 3, -1> vertices;
4445   Если (!m->mhcApi->Evaluate(*this, vertices))
4446     Возвращает false
4447   Объявляет — const auto& rigGeometry = m->mhcApi->m->archetypeFaceGeometry;
4448   Если (!rigGeometry)
4449     Возвращает false
4451   Объявляет — JsonElement meshesJson(JsonElement::JsonType::Object);
4453   Цикл — for (int i = 0; i < (int)m->mhcApi->m->lod0MeshIds.size(); ++i)
4455     Объявляет — int meshIndex = m->mhcApi->m->lod0MeshIds[i];
4456     Объявляет — Eigen::Matrix<float, 3, -1> meshVertices;
4457     Вызывает m->mhcApi->GetMeshVertices(vertices.data(), meshIndex, meshVertices)
4458     Объявляет — Mesh<float> mesh = rigGeometry->GetMesh(meshIndex);
4459     Если ((int)meshVertices.cols() != mesh.NumVertices())
4460       Возвращает false
4461     Вызывает mesh.SetVertices(meshVertices)
4462     Объявляет — const std::string& meshName = rigGeometry->GetMeshName(meshIndex);
4463     Объявляет — std::string filename = meshName + ".obj";
4464     Вызывает ObjFileWriter<float>::writeObj(mesh, directoryName + "/" + filename)
4465     Вызывает meshesJson.Insert(meshName, JsonElement("./" + filename))
4467   Объявляет — JsonElement targetJson(JsonElement::JsonType::Object);
4468   Вызывает targetJson.Insert("meshes", std::move(meshesJson))
4471   Объявляет — Eigen::Matrix<float, 3, -1> bindPose;
4472   Если (!m->mhcApi->GetBindPose(vertices.data(), bindPose))
4473     Возвращает false
4474   Объявляет — std::string bindPoseFilename = "bind_pose.npy";
4475   Вызывает npy::SaveMatrixAsNpy(directoryName + "/" + bindPoseFilename, bindPose)
4476   Вызывает targetJson.Insert("bind_pose", JsonElement("./" + bindPoseFilename))
4479   Объявляет — Eigen::VectorXf serializedState = m->State()->SerializeToVector();
4480   Объявляет — std::string paramsFilename = "params.npy";
4481   Вызывает npy::SaveMatrixAsNpy(directoryName + "/" + paramsFilename, serializedState)
4482   Вызывает targetJson.Insert("params", JsonElement("./" + paramsFilename))
4483   Вызывает targetJson.Insert("model_version_identifier", JsonElement(m->mhcApi->m->rigCalibrationModelData->GetModelVersionIdentifier()))
4484   Вызывает targetJson.Insert("hf_id", JsonElement(m->hfVariant))
4485   Вызывает targetJson.Insert("scale", JsonElement(m->combinedScale))
4487   Объявляет — JsonElement finalJson(JsonElement::JsonType::Object);
4488   Вызывает finalJson.Insert("target", std::move(targetJson))
4490   Вызывает WriteFile(directoryName + "/" + "targets.json", WriteJson(finalJson, /*tabs=*/1))
4492   Возвращает true
4494   Обработчик исключения — catch (const std::exception& e)
4496     Вызывает TITAN_HANDLE_EXCEPTION("failure to export state for auto rigging: {}", e.what())
```

<a id="sym-496521"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4500 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings()
```

Границы Ctags · строки 4500–4503

```
4502 Пустое тело функции.
```

<a id="sym-496522"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::~Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4505 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::~Settings()
```

Границы Ctags · строки 4505–4508

```
4507 Операция — delete m
```

<a id="sym-496523"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4510 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings(const Settings & other)
```

Границы Ctags · строки 4510–4513

```
4512 Пустое тело функции.
```

<a id="sym-496524"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4515 · function

```
std::shared_ptr<MetaHumanCreatorAPI::Settings> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Clone() const
```

Границы Ctags · строки 4515–4527

```
4517 Защищённый блок — try
4519   Операция — TITAN_RESET_ERROR
4520   Возвращает std::shared_ptr<MetaHumanCreatorAPI::Settings>(new MetaHumanCreatorAPI::Settings(*this))
4522   Обработчик исключения — catch (const std::exception& e)
4524     Вызывает TITAN_SET_ERROR(-1, fmt::format("failure to clone settings: {}", e.what()).c_str())
4525     Возвращает nullptr
```

<a id="sym-496525"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4529 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalVertexDeltaScale() const
```

Границы Ctags · строки 4529–4529

```
4529 Возвращает m->evaluationSettings.globalVertexDeltaScale
```

<a id="sym-496526"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4530 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalVertexDeltaScale(float globalVertexDeltaScale)
```

Выполняет присваивание m->evaluationSettings.globalVertexDeltaScale из globalVertexDeltaScale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4530–4530

```
4530 Записывает в m->evaluationSettings.globalVertexDeltaScale значение globalVertexDeltaScale
```

<a id="sym-496527"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4531 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionVertexDeltaScale(int patchId) const
```

Возвращает результат индексирования m->evaluationSettings.regionVertexDeltaScales значением patchId. Проверка допустимости индекса внутри оператора [] зависит от типа m->evaluationSettings.regionVertexDeltaScales.

Границы Ctags · строки 4531–4531

```
4531 Возвращает m->evaluationSettings.regionVertexDeltaScales[patchId]
```

<a id="sym-496528"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4532 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionVertexDeltaScale(int patchId,float vertexDeltaScale)
```

Границы Ctags · строки 4532–4532

```
4532 Записывает в m->evaluationSettings.regionVertexDeltaScales[patchId] значение vertexDeltaScale
```

<a id="sym-496529"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GenerateAssetsAndEvaluateAllLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4533 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GenerateAssetsAndEvaluateAllLODs() const
```

Границы Ctags · строки 4533–4533

```
4533 Возвращает m->evaluationSettings.generateAssetsAndEvaluateAllLODs
```

<a id="sym-496530"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGenerateAssetsAndEvaluateAllLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4534 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGenerateAssetsAndEvaluateAllLODs(bool bGenerateAssetsAndEvaluateAllLODs)
```

Выполняет присваивание m->evaluationSettings.generateAssetsAndEvaluateAllLODs из bGenerateAssetsAndEvaluateAllLODs. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4534–4534

```
4534 Записывает в m->evaluationSettings.generateAssetsAndEvaluateAllLODs значение bGenerateAssetsAndEvaluateAllLODs
```

<a id="sym-496531"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtWithSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4535 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtWithSymmetry() const
```

Границы Ctags · строки 4535–4535

```
4535 Возвращает m->dmtSettings.symmetricDmt
```

<a id="sym-496532"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtWithSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4536 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtWithSymmetry(bool isDmtWithSymmetry)
```

Выполняет присваивание m->dmtSettings.symmetricDmt из isDmtWithSymmetry. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4536–4536

```
4536 Записывает в m->dmtSettings.symmetricDmt значение isDmtWithSymmetry
```

<a id="sym-496533"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtPcaThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4537 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtPcaThreshold() const
```

Границы Ctags · строки 4537–4537

```
4537 Возвращает m->dmtSettings.dmtPcaThreshold
```

<a id="sym-496534"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtPcaThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4538 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtPcaThreshold(float DmtPcaThreshold)
```

Выполняет присваивание m->dmtSettings.dmtPcaThreshold из DmtPcaThreshold. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4538–4538

```
4538 Записывает в m->dmtSettings.dmtPcaThreshold значение DmtPcaThreshold
```

<a id="sym-496535"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4539 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtRegularization() const
```

Границы Ctags · строки 4539–4539

```
4539 Возвращает m->dmtSettings.dmtRegularization
```

<a id="sym-496536"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4540 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtRegularization(float InDmtRegularization)
```

Выполняет присваивание m->dmtSettings.dmtRegularization из InDmtRegularization. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4540–4540

```
4540 Записывает в m->dmtSettings.dmtRegularization значение InDmtRegularization
```

<a id="sym-496537"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtStabilizeFixLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4541 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtStabilizeFixLandmarks() const
```

Границы Ctags · строки 4541–4541

```
4541 Возвращает m->dmtSettings.dmtStabilizeFixLandmarks
```

<a id="sym-496538"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtStabilizeFixLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4542 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtStabilizeFixLandmarks(bool bInDmtStabilizeFixLandmarks)
```

Выполняет присваивание m->dmtSettings.dmtStabilizeFixLandmarks из bInDmtStabilizeFixLandmarks. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4542–4542

```
4542 Записывает в m->dmtSettings.dmtStabilizeFixLandmarks значение bInDmtStabilizeFixLandmarks
```

<a id="sym-496539"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockBodyFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4543 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockBodyFaceState() const
```

Границы Ctags · строки 4543–4543

```
4543 Возвращает m->evaluationSettings.lockBodyFaceState
```

<a id="sym-496540"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockBodyFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4544 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockBodyFaceState(bool lockBodyFaceState)
```

Выполняет присваивание m->evaluationSettings.lockBodyFaceState из lockBodyFaceState. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4544–4544

```
4544 Записывает в m->evaluationSettings.lockBodyFaceState значение lockBodyFaceState
```

<a id="sym-496541"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4545 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockFaceScale() const
```

Границы Ctags · строки 4545–4545

```
4545 Возвращает m->evaluationSettings.lockFaceScale
```

<a id="sym-496542"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4546 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockFaceScale(bool lockFaceScale)
```

Выполняет присваивание m->evaluationSettings.lockFaceScale из lockFaceScale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4546–4546

```
4546 Записывает в m->evaluationSettings.lockFaceScale значение lockFaceScale
```

<a id="sym-496543"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodyJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4547 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodyJointsInEvaluation() const
```

Границы Ctags · строки 4547–4547

```
4547 Возвращает m->evaluationSettings.updateBodyJoints
```

<a id="sym-496544"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodyJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4548 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodyJointsInEvaluation(bool updateBodyJoints)
```

Выполняет присваивание m->evaluationSettings.updateBodyJoints из updateBodyJoints. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4548–4548

```
4548 Записывает в m->evaluationSettings.updateBodyJoints значение updateBodyJoints
```

<a id="sym-496545"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceSurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4549 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceSurfaceJointsInEvaluation() const
```

Границы Ctags · строки 4549–4549

```
4549 Возвращает m->evaluationSettings.updateFaceSurfaceJoints
```

<a id="sym-496546"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceVolumetricJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4550 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceVolumetricJointsInEvaluation() const
```

Границы Ctags · строки 4550–4550

```
4550 Возвращает m->evaluationSettings.updateFaceVolumetricJoints
```

<a id="sym-496547"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceVolumetricJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4551 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceVolumetricJointsInEvaluation(bool updateFaceVolumetricJoints)
```

Выполняет присваивание m->evaluationSettings.updateFaceVolumetricJoints из updateFaceVolumetricJoints. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4551–4551

```
4551 Записывает в m->evaluationSettings.updateFaceVolumetricJoints значение updateFaceVolumetricJoints
```

<a id="sym-496548"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceSurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4552 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceSurfaceJointsInEvaluation(bool updateFaceSurfaceJoints)
```

Выполняет присваивание m->evaluationSettings.updateFaceSurfaceJoints из updateFaceSurfaceJoints. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4552–4552

```
4552 Записывает в m->evaluationSettings.updateFaceSurfaceJoints значение updateFaceSurfaceJoints
```

<a id="sym-496549"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodySurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4553 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodySurfaceJointsInEvaluation() const
```

Границы Ctags · строки 4553–4553

```
4553 Возвращает m->evaluationSettings.updateBodySurfaceJoints
```

<a id="sym-496550"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodySurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4554 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodySurfaceJointsInEvaluation(bool updateBodySurfaceJoints)
```

Выполняет присваивание m->evaluationSettings.updateBodySurfaceJoints из updateBodySurfaceJoints. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4554–4554

```
4554 Записывает в m->evaluationSettings.updateBodySurfaceJoints значение updateBodySurfaceJoints
```

<a id="sym-496551"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCompatibilityEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4555 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCompatibilityEvaluation() const
```

Границы Ctags · строки 4555–4555

```
4555 Возвращает m->evaluationSettings.useCompatibilityEvaluation
```

<a id="sym-496552"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCompatibilityEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4556 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCompatibilityEvaluation(bool useCompatibilityEvaluation)
```

Выполняет присваивание m->evaluationSettings.useCompatibilityEvaluation из useCompatibilityEvaluation. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4556–4556

```
4556 Записывает в m->evaluationSettings.useCompatibilityEvaluation значение useCompatibilityEvaluation
```

<a id="sym-496553"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseScaleInBodyFit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4557 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseScaleInBodyFit() const
```

Границы Ctags · строки 4557–4557

```
4557 Возвращает m->bodyFitSettings.withScale
```

<a id="sym-496554"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseScaleInBodyFit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4558 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseScaleInBodyFit(bool useScaleInBodyFit)
```

Выполняет присваивание m->bodyFitSettings.withScale из useScaleInBodyFit. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4558–4558

```
4558 Записывает в m->bodyFitSettings.withScale значение useScaleInBodyFit
```

<a id="sym-496555"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::BodyFitRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4559 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::BodyFitRegularization() const
```

Границы Ctags · строки 4559–4559

```
4559 Возвращает m->bodyFitSettings.regularization
```

<a id="sym-496556"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetBodyFitRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4560 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetBodyFitRegularization(float bodyFitRegularization)
```

Выполняет присваивание m->bodyFitSettings.regularization из bodyFitRegularization. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4560–4560

```
4560 Записывает в m->bodyFitSettings.regularization значение bodyFitRegularization
```

<a id="sym-496557"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCanoncialBodyInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4561 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCanoncialBodyInEvaluation() const
```

Границы Ctags · строки 4561–4561

```
4561 Возвращает m->evaluationSettings.useCanonicalBodyInEvaluation
```

<a id="sym-496558"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCanonicalBodyInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4562 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCanonicalBodyInEvaluation(bool useCanconicalBodyInEvaluation)
```

Выполняет присваивание m->evaluationSettings.useCanonicalBodyInEvaluation из useCanconicalBodyInEvaluation. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4562–4562

```
4562 Записывает в m->evaluationSettings.useCanonicalBodyInEvaluation значение useCanconicalBodyInEvaluation
```

<a id="sym-496559"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalHFScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4563 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalHFScale() const
```

Границы Ctags · строки 4563–4563

```
4563 Возвращает m->evaluationSettings.globalHfScale
```

<a id="sym-496560"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalHFScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4564 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalHFScale(float Scale)
```

Выполняет присваивание m->evaluationSettings.globalHfScale из Scale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4564–4564

```
4564 Записывает в m->evaluationSettings.globalHfScale значение Scale
```

<a id="sym-496561"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionHfScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4565 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionHfScale(int patchId) const
```

Возвращает результат индексирования m->evaluationSettings.regionHfScales значением patchId. Проверка допустимости индекса внутри оператора [] зависит от типа m->evaluationSettings.regionHfScales.

Границы Ctags · строки 4565–4565

```
4565 Возвращает m->evaluationSettings.regionHfScales[patchId]
```

<a id="sym-496562"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionHfScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4566 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionHfScale(int patchId,float vertexDeltaScale)
```

Границы Ctags · строки 4566–4566

```
4566 Записывает в m->evaluationSettings.regionHfScales[patchId] значение vertexDeltaScale
```

<a id="sym-496563"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::HFIterations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4567 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::HFIterations() const
```

Границы Ctags · строки 4567–4567

```
4567 Возвращает m->evaluationSettings.hfIterations
```

<a id="sym-496564"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetHFIterations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.cpp, строка 4568 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetHFIterations(int Iterations)
```

Выполняет присваивание m->evaluationSettings.hfIterations из Iterations. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 4568–4568

```
4568 Записывает в m->evaluationSettings.hfIterations значение Iterations
```

<a id="sym-496565"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::~MetaHumanCreatorAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 61 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::~MetaHumanCreatorAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496414)

<a id="sym-496566"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 62 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI(MetaHumanCreatorAPI &&)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496567"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 63 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI(const MetaHumanCreatorAPI &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496568"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 64 · prototype

```
MetaHumanCreatorAPI & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::operator =(MetaHumanCreatorAPI &&)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496569"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 65 · prototype

```
MetaHumanCreatorAPI & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::operator =(const MetaHumanCreatorAPI &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496570"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 67 · prototype

```
std::shared_ptr<MetaHumanCreatorAPI> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateMHCApi(dna::Reader * InDnaReader,const char * InMhcDataPath,int numThreads=-1,dna::Reader * InBodyDnaReader=nullptr)
```

[Разбор связанной реализации](symbols-0497.md#sym-496415)

<a id="sym-496571"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 73 · prototype

```
void TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0497.md#sym-496418)

<a id="sym-496572"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 74 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumThreads() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496419)

<a id="sym-496573"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 76 · prototype

```
std::shared_ptr<State> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CreateState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496574"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertexSymmetries

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 78 · prototype

```
const std::vector<int> TITAN_API & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertexSymmetries() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496428)

<a id="sym-496575"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetExpressionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 80 · prototype

```
const std::vector<std::string> TITAN_API & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetExpressionNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496446)

<a id="sym-496576"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 83 · prototype

```
TITAN_API const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetRegionNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496447)

Комментарий исходника

```
! @returns all region names
```

<a id="sym-496577"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 85 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumVertices() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496421)

<a id="sym-496578"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetLod0TriangleIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 88 · prototype

```
Eigen::Matrix<int,3,-1> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetLod0TriangleIndices() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496422)

Комментарий исходника

```
! @returns LOD 0 triangle indices
```

<a id="sym-496579"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 91 · prototype

```
std::shared_ptr<TITAN_NAMESPACE::PatchBlendModel<float>> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFacePatchBlendModel() const
```

Комментарий исходника

```
! @returns the face-only PatchBlendModel (reduced to face mesh vertices only, no teeth/eyes)
```

<a id="sym-496580"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFaceTrackingLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 94 · prototype

```
std::shared_ptr<TITAN_NAMESPACE::MeshLandmarks<float>> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetFaceTrackingLandmarks() const
```

Комментарий исходника

```
! @returns the landmarks used for face landmark tracking
```

<a id="sym-496581"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 99 · prototype

```
TITAN_API const TITAN_NAMESPACE::VertexWeights<float> * TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMask(const std::string & name) const
```

Комментарий исходника

```
! @returns the named vertex-weight mask loaded from the MHC config (e.g. "body_blend"),
! or nullptr if not present. Indexed against the face patch blend model's vertex layout
! (shares indices with the combined BSE mesh).
```

<a id="sym-496582"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 101 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate(const State & State,float * OutVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496430)

<a id="sym-496583"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 104 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Evaluate(const State & State,Eigen::Matrix<float,3,-1> & OutVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496434)

Комментарий исходника

```
! Evaluates the state and sets all joints and vertices that are defined by the dna
```

<a id="sym-496584"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::EvaluateNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 107 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::EvaluateNormals(const State & State,const Eigen::Matrix<float,3,-1> & InVertices,Eigen::Matrix<float,3,-1> & OutNormals,const std::vector<Eigen::Ref<const Eigen::Matrix<float,3,-1>>> & InBodyNormals) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496431)

Комментарий исходника

```
! Computes the normals for all meshes and stores it to @p OutNormals
```

<a id="sym-496585"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 109 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVertex(const float * InVertices,int DNAMeshIndex,int DNAVertexIndex,float OutVertexXYZ[3]) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496433)

<a id="sym-496586"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 112 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetMeshVertices(const float * InVertices,int DNAMeshIndex,Eigen::Matrix<float,3,-1> & OutVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496435)

Комментарий исходника

```
! Gets the mesh vertices @p OutVertices based on @p InVertices (as calculated by @see Evaluate())
```

<a id="sym-496587"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 115 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetBindPose(const float * InVertices,Eigen::Matrix<float,3,-1> & OutBindPose) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496436)

Комментарий исходника

```
! Gets the joint positions @p OutBindPose based on @p InVertices (as calculated by @see Evaluate())
```

<a id="sym-496588"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 118 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetParameters(const State & State,Eigen::VectorXf & OutParameters) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496437)

Комментарий исходника

```
! Gets the state parameters @p OutParameters based on @p State
```

<a id="sym-496589"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 121 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SetParameters(State & State,const Eigen::VectorXf & InParameters) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496438)

Комментарий исходника

```
! Sets the state parameters @p InParameters into @p State
```

<a id="sym-496590"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetModelIdentifier

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 124 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetModelIdentifier(const State & State,std::string & OutIdentifier) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496439)

Комментарий исходника

```
! Gets the model identifier
```

<a id="sym-496591"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetPresetNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 127 · prototype

```
std::vector<std::string> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetPresetNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496440)

Комментарий исходника

```
! @returns all available presets
```

<a id="sym-496592"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 130 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddPreset(const std::string & PresetName,std::shared_ptr<const State> & State)
```

[Разбор связанной реализации](symbols-0497.md#sym-496441)

Комментарий исходника

```
! adds state @p State as preset with name @p PresetName
```

<a id="sym-496593"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::RemovePreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 133 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::RemovePreset(const std::string & PresetName)
```

[Разбор связанной реализации](symbols-0497.md#sym-496442)

Комментарий исходника

```
! remove preset @p PresetName from the list
```

<a id="sym-496594"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumHFVariants

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 135 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::NumHFVariants() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496443)

<a id="sym-496595"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantTypes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 138 · prototype

```
std::vector<std::string> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantTypes() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496444)

Комментарий исходника

```
! @return types of variants e.g. eyelashes or teeth
```

<a id="sym-496596"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 141 · prototype

```
std::vector<std::string> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetVariantNames(const std::string & variantType) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496445)

Комментарий исходника

```
! @return get name of variants for a certain variant type
```

<a id="sym-496597"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 144 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::StateToDna(const State & State,dna::Writer * InOutDnaWriter) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496451)

Комментарий исходника

```
! Convert the current face state to DNA. Note that this does NOT currently include the updated skinning weights which should be generated post auto-rigging using func UpdateFaceSkinningWeightsFromBody
```

<a id="sym-496598"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CopyBodyJointsToFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 146 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::CopyBodyJointsToFace(const dna::Reader * InBodyDnaReader,const dna::Reader * InFaceDnaReader,dna::Writer * InOutDnaWriter,bool bUpdateDescendentJoints) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496452)

<a id="sym-496599"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddRbfControlsFromReference

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 148 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::AddRbfControlsFromReference(dna::Reader * InReferenceDnaReader,dna::Reader * InTargetDnaReader,dna::Writer * InOutDnaWriter) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496453)

<a id="sym-496600"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::UpdateFaceSkinWeightsFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 152 · prototype

```
bool TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::UpdateFaceSkinWeightsFromBody(const std::vector<std::pair<int,std::vector<Eigen::Triplet<float>>>> & InCombinedBodySkinWeights,const dna::Reader * InFaceDnaReader,dna::Writer * InOutDnaWriter) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496449)

Комментарий исходника

```
! Update the face skinning weights from the combined body, such that the skinning weights exactly match those of the body at the neck seam and are blended between body and head in the neck region;
! weights should be provided for each lod as a pair of number of combined model vertices at that lod and triplets from a sparse joint influence matrix
```

<a id="sym-496601"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SelectVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 155 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::SelectVertex(const Eigen::Matrix<float,3,-1> & Vertices,const Eigen::Vector3f & Origin,const Eigen::Vector3f & Direction) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496450)

Комментарий исходника

```
! Selects a vertex from @p Vertices based on the ray defined by @p Origin and @p Direction.
```

<a id="sym-496602"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNeckRegionIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 158 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNeckRegionIndex() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496426)

Комментарий исходника

```
! @returns the neck region index
```

<a id="sym-496603"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 161 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorAPI::GetNumLOD0MeshVertices(HeadFitToTargetMeshes InMeshType) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496427)

Комментарий исходника

```
! Get the number of vertices for the supplied mesh type at LOD 0
```

<a id="sym-496604"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 164 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::MetaHumanCreatorAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496413)

<a id="sym-496605"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 181 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::~State()
```

[Разбор связанной реализации](symbols-0497.md#sym-496455)

<a id="sym-496606"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 182 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State(State &&)
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496607"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 183 · prototype

```
State & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::operator =(State &&)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496608"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 184 · prototype

```
State & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::operator =(const State &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496609"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 186 · prototype

```
std::shared_ptr<State> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496610"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 188 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumGizmos() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496458)

<a id="sym-496611"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 189 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateGizmos(const float * InVertices,float * OutGizmos) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496460)

<a id="sym-496612"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 191 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::NumLandmarks() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496461)

<a id="sym-496613"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 192 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::EvaluateLandmarks(const float * InVertices,float * OutLandmarks) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496462)

<a id="sym-496614"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::UpdateDmt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 195 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::UpdateDmt()
```

Комментарий исходника

```
! Update the underlying dmt model
```

<a id="sym-496615"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 198 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Reset(bool resetBody=false)
```

[Разбор связанной реализации](symbols-0497.md#sym-496475)

Комментарий исходника

```
! Reset the model to the mean
```

<a id="sym-496616"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 208 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetRegion(int GizmoIndex,float Alpha,const BlendOptions & InBlendOptions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496476)

Комментарий исходника

```
! Reset a region using @p alpha as a blend factor (1.0 will do a full reset). @p Type defines whether proportions, features, or both are reset.
```

<a id="sym-496617"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 214 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Blend(int GizmoIndex,const std::vector<std::pair<float,const State * >> & States,const BlendOptions & InBlendOptions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496488)

Комментарий исходника

```
Blend region @p GizmoIndex (all regions besides neck if -1) to @p States.
@p Type defines whether proportions, features, or both are blended.
```

<a id="sym-496618"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Randomize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 216 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Randomize(float magnitude)
```

[Разбор связанной реализации](symbols-0497.md#sym-496482)

<a id="sym-496619"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 218 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectPreset(int GizmoIndex,const std::string & PresetName,const BlendOptions & InBlendOptions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496487)

<a id="sym-496620"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::BlendPresets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 220 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::BlendPresets(int GizmoIndex,const std::vector<std::pair<float,std::string>> & alphaAndPresetNames,const BlendOptions & InBlendOptions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496477)

<a id="sym-496621"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 247 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const float * InVertices,int NumVertices)
```

[Разбор связанной реализации](symbols-0497.md#sym-496463)

<a id="sym-496622"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 249 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const std::map<int,Eigen::Ref<const Eigen::Matrix<float,3,-1>>> & InVertices,const FitToTargetOptions & options,FitToTargetResult * result=nullptr,bool useStabModel=true)
```

[Разбор связанной реализации](symbols-0497.md#sym-496464)

<a id="sym-496623"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 251 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const dna::Reader * InDnaReader,const FitToTargetOptions & option,FitToTargetResult * result=nullptr)
```

[Разбор связанной реализации](symbols-0497.md#sym-496465)

<a id="sym-496624"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 253 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::FitToTarget(const Eigen::Matrix<float,3,-1> & InBodyVertices,const FitToTargetOptions & options)
```

[Разбор связанной реализации](symbols-0497.md#sym-496466)

<a id="sym-496625"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHeadPartVerticesFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 256 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHeadPartVerticesFromBody(const Eigen::Matrix<float,3,-1> & InBodyVertices,Eigen::Matrix<float,3,-1> & OutHeadVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496467)

Комментарий исходника

```
! Extract the head-mesh vertex block from a combined body vertex array.
```

<a id="sym-496626"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AdaptNeck

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 259 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AdaptNeck()
```

[Разбор связанной реализации](symbols-0497.md#sym-496468)

Комментарий исходника

```
! Adapt the neck by blending the vertex delta to zero. Does not do anything if the vertex delta of the neck seam is alerady zero.
```

<a id="sym-496627"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 276 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDelta(const Eigen::Matrix<float,3,-1> & targetFaceVertices)
```

[Разбор связанной реализации](symbols-0497.md#sym-496469)

Комментарий исходника

```
Capture a runtime residual delta between @p targetFaceVertices and the face mesh
the current state evaluates to, so subsequent Evaluate() calls land on the target.

@param targetFaceVertices  3 x numFaceVertices, in canonical face DNA topology, in
                           the same scaled output space that Evaluate produces.
                           Caller is responsible for slicing combined-body topology
                           down to the face range before calling.

Subsequent Evaluate() calls add @c scale * delta on top of the regular pipeline.
Calling Calculate again replaces (does not accumulate) the delta. The delta is
captured against the *current* face state - if the caller mutates face state
afterwards the delta becomes stale until Reset / Calculate is called again.
Runtime-only - not serialized.
```

<a id="sym-496628"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDeltaFromBodyVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 279 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::CalculateM2MHDeltaFromBodyVertices(const Eigen::Matrix<float,3,-1> & InBodyVertices)
```

[Разбор связанной реализации](symbols-0497.md#sym-496470)

Комментарий исходника

```
! Calculate targetFaceVertices from body vertices and calculates M2MH Delta
```

<a id="sym-496629"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetM2MHDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 282 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetM2MHDelta()
```

[Разбор связанной реализации](symbols-0497.md#sym-496471)

Комментарий исходника

```
! Clear the M2MH residual delta. Does not change face PCA / per-patch state.
```

<a id="sym-496630"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetM2MHDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 285 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetM2MHDeltaScale(float scale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496472)

Комментарий исходника

```
! Runtime-only scale applied to the M2MH delta during Evaluate. Not serialized.
```

<a id="sym-496631"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetM2MHDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 288 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetM2MHDeltaScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496473)

Комментарий исходника

```
! Get scale applied to the M2MH delta.
```

<a id="sym-496632"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetEvaluateBodyState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 296 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetEvaluateBodyState(bool enabled)
```

[Разбор связанной реализации](symbols-0497.md#sym-496474)

Комментарий исходника

```
Runtime toggle: when @p enabled is false, UpdateCombinedState skips the bodyState
merge so combinedState mirrors faceState (face-only render). Use during M2MH /
preview flows where the body-side contribution should be temporarily ignored.
Defaults to true; not serialized.
```

<a id="sym-496633"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasGizmo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 298 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasGizmo(int GizmoIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496459)

<a id="sym-496634"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 307 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo(int GizmoIndex,const float DeltaXYZ[3],bool bInSymmetric)
```

[Разбор связанной реализации](symbols-0497.md#sym-496491)

<a id="sym-496635"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 308 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateGizmo(int GizmoIndex,const float DeltaXYZ[3],const TranslateGizmoOptions & InTranslateGizmoOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-496636"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 316 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoPosition(int InGizmoIndex,const float InPosition[3],const GizmoPositionOptions & InGizmoPositionOptions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496493)

<a id="sym-496637"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 317 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPosition(int InGizmoIndex,float OutPosition[3]) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496494)

<a id="sym-496638"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPositionBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 323 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoPositionBounds(int InGizmoIndex,float OutMinPosition[3],float OutMaxPosition[3],float InBBoxReduction,bool bInExpandToCurrent) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496495)

Комментарий исходника

```
Get the bounds of the gizmo
@param [in] InBBoxReduction      How much to reduce the bounding box ratio.
@param [in] bInExpandToCurrent   Whether to expand the bounds to include the current gizmo position
```

<a id="sym-496639"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 330 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation(int GizmoIndex,const float Eulers[3],bool bInSymmetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-496640"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 331 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoRotation(int GizmoIndex,const float Eulers[3],const GizmoRotationOptions & InGizmoRotationOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-496641"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 332 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotation(int GizmoIndex,float Euler[3]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496642"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotationBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 333 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoRotationBounds(int InGizmoIndex,float OutMinEuler[3],float OutMaxEuler[3],bool bInExpandToCurrent) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496498)

<a id="sym-496643"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 340 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale(int GizmoIndex,float scale,bool bInSymmetric)
```

[Разбор связанной реализации](symbols-0497.md#sym-496500)

<a id="sym-496644"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 341 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGizmoScale(int GizmoIndex,float scale,const GizmoScalingOptions & InGizmoScalingOptions)
```

[Разбор связанной реализации](symbols-0497.md#sym-496501)

<a id="sym-496645"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 342 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScale(int GizmoIndex,float & scale) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496503)

<a id="sym-496646"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScaleBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 343 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGizmoScaleBounds(int GizmoIndex,float & OutMinScale,float & OutMaxScale,bool bInExpandToCurrent) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496502)

<a id="sym-496647"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGlobalScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 345 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetGlobalScale(float scale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496504)

<a id="sym-496648"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGlobalScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 347 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetGlobalScale(float & scale) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496505)

<a id="sym-496649"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 349 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetFaceScale(float scale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496506)

<a id="sym-496650"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 351 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetFaceScale(float & scale) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496507)

<a id="sym-496651"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 353 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::TranslateLandmark(int LandmarkIndex,const float DeltaXYZ[3],bool bInSymmetric)
```

[Разбор связанной реализации](symbols-0497.md#sym-496508)

<a id="sym-496652"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AddLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 355 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::AddLandmark(int VertexIndex)
```

[Разбор связанной реализации](symbols-0497.md#sym-496510)

<a id="sym-496653"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 357 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::HasLandmark(int VertexIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496509)

<a id="sym-496654"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::RemoveLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 359 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::RemoveLandmark(int LandmarkIndex)
```

[Разбор связанной реализации](symbols-0497.md#sym-496511)

<a id="sym-496655"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectFaceVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 361 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SelectFaceVertex(const Eigen::Vector3f & InOriginXYZ,const Eigen::Vector3f & InDirectionXYZ,Eigen::Vector3f & OutVertex,Eigen::Vector3f & OutNormal) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496512)

<a id="sym-496656"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 367 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize(std::string & OutArchive) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496478)

Комментарий исходника

```
Serialize the state to a string.
IMPORTANT: variants, expressions, HF variant, face scale and global scale are not currently serialized; we may address this in future
```

<a id="sym-496657"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 373 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Serialize(trio::BoundedIOStream * OutputStream) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496480)

Комментарий исходника

```
Serialize the state to a stream.
IMPORTANT: variants, expressions, HF variant, face scale and global scale are not currently serialized; we may address this in future
```

<a id="sym-496658"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 375 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize(const std::string & InArchive)
```

[Разбор связанной реализации](symbols-0497.md#sym-496479)

<a id="sym-496659"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 376 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Deserialize(trio::BoundedIOStream * InputStream)
```

[Разбор связанной реализации](symbols-0497.md#sym-496481)

<a id="sym-496660"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 378 · prototype

```
const std::shared_ptr<const Settings> & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496661"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 380 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetSettings(const std::shared_ptr<Settings> & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-496662"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetExpressionActivations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 382 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetExpressionActivations(const std::map<std::string,float> & expressionActivations)
```

[Разбор связанной реализации](symbols-0497.md#sym-496485)

<a id="sym-496663"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetNeckExclusionMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 384 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::ResetNeckExclusionMask()
```

[Разбор связанной реализации](symbols-0497.md#sym-496486)

<a id="sym-496664"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetBodyJointsAndBodyFaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 387 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetBodyJointsAndBodyFaceVertices(const float * InBodyBindPoses,const float * InBodyVertices)
```

[Разбор связанной реализации](symbols-0497.md#sym-496513)

Комментарий исходника

```
! Update the face state base on the body bind pose and body "face" vertices (face vertices in the combined body/face model)
```

<a id="sym-496665"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetHFVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 390 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetHFVariant(int HFIndex)
```

[Разбор связанной реализации](symbols-0497.md#sym-496516)

Комментарий исходника

```
! Set high frequency variant @p HFIndex. Disable HF if @p HFIndex < 0
```

<a id="sym-496666"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHFVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 391 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetHFVariant() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496517)

<a id="sym-496667"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 394 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::SetVariant(const std::string & VariantType,const float * VariantValues)
```

[Разбор связанной реализации](symbols-0497.md#sym-496518)

Комментарий исходника

```
! Set values for variant @p VariantType. Set VariantValues to nullptr to clear the variants.
```

<a id="sym-496668"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 396 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetVariant(const std::string & VariantType,float * VariantValues) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496514)

<a id="sym-496669"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Calibrate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 399 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::Calibrate()
```

[Разбор связанной реализации](symbols-0497.md#sym-496519)

Комментарий исходника

```
! Calibrate expressions based on the Neutral state
```

<a id="sym-496670"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::DumpDataForAR

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 402 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::DumpDataForAR(const std::string & directoryName) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496520)

Комментарий исходника

```
! Dump all data required for auto rigging to local directory @p directoryName
```

<a id="sym-496671"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSerializationVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 404 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::GetSerializationVersion() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496515)

<a id="sym-496672"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 407 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State()
```

[Разбор связанной реализации](symbols-0497.md#sym-496454)

<a id="sym-496673"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 408 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::State::State(const State &)
```

[Разбор связанной реализации](symbols-0497.md#sym-496456)

<a id="sym-496674"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 420 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings()
```

[Разбор связанной реализации](symbols-0497.md#sym-496521)

<a id="sym-496675"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::~Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 421 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::~Settings()
```

[Разбор связанной реализации](symbols-0497.md#sym-496522)

<a id="sym-496676"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 422 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings(Settings &&)
```

Явное объявление · строки 422–422

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496677"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 423 · prototype

```
Settings & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::operator =(Settings &&)
```

Явное объявление · строки 423–423

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496678"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 424 · prototype

```
Settings & TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::operator =(const Settings &)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496679"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 426 · prototype

```
std::shared_ptr<Settings> TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496680"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 428 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalVertexDeltaScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496525)

<a id="sym-496681"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 429 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalVertexDeltaScale(float globalVertexDeltaScale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496526)

<a id="sym-496682"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 431 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionVertexDeltaScale(int patchId) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496527)

<a id="sym-496683"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 432 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionVertexDeltaScale(int patchId,float vertexDeltaScale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496528)

<a id="sym-496684"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GenerateAssetsAndEvaluateAllLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 434 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GenerateAssetsAndEvaluateAllLODs() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496529)

<a id="sym-496685"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGenerateAssetsAndEvaluateAllLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 435 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGenerateAssetsAndEvaluateAllLODs(bool bGenerateAssetsAndEvaluateAllLODs)
```

[Разбор связанной реализации](symbols-0497.md#sym-496530)

<a id="sym-496686"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtWithSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 437 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtWithSymmetry() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496531)

<a id="sym-496687"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtWithSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 438 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtWithSymmetry(bool isDmtWithSymmetry)
```

[Разбор связанной реализации](symbols-0497.md#sym-496532)

<a id="sym-496688"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtPcaThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 440 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtPcaThreshold() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496533)

<a id="sym-496689"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtPcaThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 441 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtPcaThreshold(float DmtPcaThreshold)
```

[Разбор связанной реализации](symbols-0497.md#sym-496534)

<a id="sym-496690"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 443 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtRegularization() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496535)

<a id="sym-496691"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 444 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtRegularization(float bInDmtRegularization)
```

[Разбор связанной реализации](symbols-0497.md#sym-496536)

<a id="sym-496692"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtStabilizeFixLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 446 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::DmtStabilizeFixLandmarks() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496537)

<a id="sym-496693"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtStabilizeFixLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 447 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetDmtStabilizeFixLandmarks(bool bInDmtStabilizeFixLandmarks)
```

[Разбор связанной реализации](symbols-0497.md#sym-496538)

<a id="sym-496694"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 449 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockFaceScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496541)

<a id="sym-496695"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 450 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockFaceScale(bool lockFaceScale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496542)

<a id="sym-496696"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockBodyFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 452 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::LockBodyFaceState() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496539)

<a id="sym-496697"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockBodyFaceState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 453 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetLockBodyFaceState(bool lockBodyState)
```

[Разбор связанной реализации](symbols-0497.md#sym-496540)

<a id="sym-496698"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodyJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 455 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodyJointsInEvaluation() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496543)

<a id="sym-496699"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodyJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 456 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodyJointsInEvaluation(bool updateBodyJoints)
```

[Разбор связанной реализации](symbols-0497.md#sym-496544)

<a id="sym-496700"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceSurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 458 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceSurfaceJointsInEvaluation() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496545)

<a id="sym-496701"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceSurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 459 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceSurfaceJointsInEvaluation(bool updateFaceSurfaceJoints)
```

[Разбор связанной реализации](symbols-0497.md#sym-496548)

<a id="sym-496702"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceVolumetricJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 461 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateFaceVolumetricJointsInEvaluation() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496546)

<a id="sym-496703"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceVolumetricJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 462 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateFaceVolumetricJointsInEvaluation(bool updateFaceVolumetricJoints)
```

[Разбор связанной реализации](symbols-0497.md#sym-496547)

<a id="sym-496704"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodySurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 464 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UpdateBodySurfaceJointsInEvaluation() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496549)

<a id="sym-496705"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodySurfaceJointsInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 465 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUpdateBodySurfaceJointsInEvaluation(bool updateFaceSurfaceJoints)
```

[Разбор связанной реализации](symbols-0497.md#sym-496550)

<a id="sym-496706"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCompatibilityEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 468 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCompatibilityEvaluation() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496551)

Комментарий исходника

```
Used for restoring old states as they were dependent on body state
```

<a id="sym-496707"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCompatibilityEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 470 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCompatibilityEvaluation(bool useCompatibilityEvaluation)
```

[Разбор связанной реализации](symbols-0497.md#sym-496552)

Комментарий исходника

```
Used for restoring old states as they were dependent on body state
```

<a id="sym-496708"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseScaleInBodyFit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 473 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseScaleInBodyFit() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496553)

<a id="sym-496709"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseScaleInBodyFit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 474 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseScaleInBodyFit(bool useScaleInBodyFit)
```

[Разбор связанной реализации](symbols-0497.md#sym-496554)

<a id="sym-496710"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::BodyFitRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 476 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::BodyFitRegularization() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496555)

<a id="sym-496711"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetBodyFitRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 477 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetBodyFitRegularization(float bodyFitRegularization)
```

[Разбор связанной реализации](symbols-0497.md#sym-496556)

<a id="sym-496712"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCanoncialBodyInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 479 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::UseCanoncialBodyInEvaluation() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496557)

<a id="sym-496713"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCanonicalBodyInEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 480 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetUseCanonicalBodyInEvaluation(bool useCanconicalBodyInEvaluation)
```

[Разбор связанной реализации](symbols-0497.md#sym-496558)

<a id="sym-496714"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalHFScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 482 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::GlobalHFScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496559)

<a id="sym-496715"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalHFScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 483 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetGlobalHFScale(float Scale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496560)

<a id="sym-496716"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionHfScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 485 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::RegionHfScale(int patchId) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496561)

<a id="sym-496717"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionHfScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 486 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetRegionHfScale(int patchId,float vertexDeltaScale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496562)

<a id="sym-496718"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::HFIterations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 488 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::HFIterations() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496563)

<a id="sym-496719"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetHFIterations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 489 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::SetHFIterations(int Iterations)
```

[Разбор связанной реализации](symbols-0497.md#sym-496564)

<a id="sym-496720"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorAPI.h, строка 492 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorAPI::Settings::Settings(const Settings &)
```

[Разбор связанной реализации](symbols-0497.md#sym-496523)

<a id="sym-496721"></a>

## TITAN_API_NAMESPACE::LoadPhysicsVolumeDefinitions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 72 · function

```
std::map<std::string,std::vector<PhysicsVolumeDefinition>> TITAN_API_NAMESPACE::LoadPhysicsVolumeDefinitions(const JsonElement & bodiesJson,const JsonElement & physicsVertexMasksJson,int topologyNumVertices)
```

AST · строки 72–106

```
74 Объявляет — std::map<std::string, std::vector<PhysicsVolumeDefinition>> physicsVolumeDefinitions;
75 Объявляет — std::map<std::string, VertexWeights<float>> physicsVertexMasks = VertexWeights<float>::LoadAllVertexWeights(physicsVertexMasksJson, topologyNumVertices);
77 Если (bodiesJson.Contains("physics_body_volumes"))
79   Перебор — for (const JsonElement& bodyDef : bodiesJson["physics_body_volumes"].Array())
81     Объявляет — PhysicsVolumeDefinition volumeDefinition;
83     Объявляет — const std::string jointName = bodyDef["joint_name"].String();
85     Объявляет — const std::string vertexMaskName = bodyDef["vertex_mask"].String();
86     Если (auto vertexWeightItr = physicsVertexMasks.find(vertexMaskName); vertexWeightItr != physicsVertexMasks.end())
88       Записывает в volumeDefinition.vertexIndices значение vertexWeightItr->second.NonzeroVertices()
91     Если (bodyDef.Contains("extent_joints"))
93       Перебор — for (const JsonElement& extentJoints : bodyDef["extent_joints"].Array())
95         Объявляет — const std::string extentJointName = extentJoints["extent_joint"].String();
96         Объявляет — float extentJointScale = extentJoints["scale"].Get<float>();
97         Вызывает volumeDefinition.extentJointsAndScale.push_back({ extentJointName, extentJointScale })
101     Вызывает physicsVolumeDefinitions[jointName].push_back(volumeDefinition)
105 Возвращает physicsVolumeDefinitions
```

<a id="sym-496722"></a>

## TITAN_API_NAMESPACE::LoadRegionVertexIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 108 · function

```
std::map<std::string,int> TITAN_API_NAMESPACE::LoadRegionVertexIndices(const std::string & RegionLandmarksPath,dna::Reader * CombinedBodyArchetypeDnaReader)
```

AST · строки 108–129

```
110 Объявляет — std::map<std::string, int> nameToVertexIndex;
112 Если (std::filesystem::exists(Utf8Path(RegionLandmarksPath)))
114   Объявляет — const int meshIndex = 0;
115   Объявляет — auto rigGeometry = std::make_shared<RigGeometry<float>>();
116   Вызывает TITAN_CHECK_OR_RETURN(rigGeometry->Init(CombinedBodyArchetypeDnaReader, true), {}, "cannot load rig geometry")
117   Объявляет — const std::string meshName = rigGeometry->GetMeshName(meshIndex);
119   Объявляет — auto meshLandmarks = std::make_shared<MeshLandmarks<float>>();
120   Вызывает meshLandmarks->Load(RegionLandmarksPath, rigGeometry->GetMesh(meshName), meshName)
122   Перебор — for (const auto& [name, baryCoord] : meshLandmarks->LandmarksBarycentricCoordinates())
124     Записывает в nameToVertexIndex[name] значение baryCoord.Index(0)
128 Возвращает nameToVertexIndex
```

<a id="sym-496723"></a>

## TITAN_API_NAMESPACE::LoadJsonMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 131 · function

```
bool TITAN_API_NAMESPACE::LoadJsonMask(VertexWeights<float> & output,const JsonElement & masksJson,const std::string & maskName,int numVertices)
```

AST · строки 131–140

```
133 Если (masksJson.Contains(maskName))
135   Вызывает output.Load(masksJson, maskName, numVertices)
136   Возвращает true
139 Возвращает false
```

<a id="sym-496724"></a>

## TITAN_API_NAMESPACE::BuildSolveTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 142 · function

```
bool TITAN_API_NAMESPACE::BuildSolveTargetMesh(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,std::shared_ptr<Mesh<float>> & outMesh)
```

AST · строки 142–171

```
147 Объявляет — const int numVertices = static_cast<int>(vertices.cols());
148 Объявляет — const int numTriangles = static_cast<int>(triangleIndices.cols());
150 Цикл — for (int i = 0; i < numTriangles; ++i)
152   Цикл — for (int k = 0; k < 3; ++k)
154     Объявляет — const int vertexIndex = triangleIndices(k, i);
155     Если (vertexIndex < 0 || vertexIndex >= numVertices)
157       Вызывает LOG_ERROR("Invalid triangle index: triangle {} vertex {} has index {} but vertex count is {}", i, k, vertexIndex, numVertices)
159       Возвращает false
164 Объявляет — auto targetMesh = std::make_shared<Mesh<float>>();
165 Вызывает targetMesh->SetTriangles(triangleIndices)
166 Вызывает targetMesh->SetVertices(vertices)
167 Вызывает targetMesh->CalculateVertexNormals()
169 Записывает в outMesh значение targetMesh
170 Возвращает true
```

<a id="sym-496725"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildCombinedSolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 173 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildCombinedSolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<LandmarkConstraints2D<float>> & landmarkConstraints2D,BodyShapeEditorTarget & outSolveTarget)
```

AST · строки 173–188

```
179 Объявляет — std::shared_ptr<Mesh<float>> mesh;
180 Если (!BuildSolveTargetMesh(vertices, triangleIndices, mesh))
181   Возвращает false
183 Вызывает outSolveTarget.SetMesh(BodyShapeEditorTarget::MeshSlot::Combined, mesh)
184 Перебор — for (const auto& [vIdx, pos] : keyPointCorrespondences)
185   Вызывает outSolveTarget.AddKeypoint(vIdx, pos)
186 Вызывает outSolveTarget.SetLandmarks2D(landmarkConstraints2D)
187 Возвращает true
```

<a id="sym-496726"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadOnlySolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 190 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadOnlySolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<LandmarkConstraints2D<float>> & landmarkConstraints2D,BodyShapeEditorTarget & outSolveTarget)
```

AST · строки 190–205

```
196 Объявляет — std::shared_ptr<Mesh<float>> mesh;
197 Если (!BuildSolveTargetMesh(vertices, triangleIndices, mesh))
198   Возвращает false
200 Вызывает outSolveTarget.SetMesh(BodyShapeEditorTarget::MeshSlot::Head, mesh)
201 Перебор — for (const auto& [vIdx, pos] : keyPointCorrespondences)
202   Вызывает outSolveTarget.AddKeypoint(vIdx, pos)
203 Вызывает outSolveTarget.SetLandmarks2D(landmarkConstraints2D)
204 Возвращает true
```

<a id="sym-496727"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildBodyOnlySolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 207 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildBodyOnlySolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<LandmarkConstraints2D<float>> & landmarkConstraints2D,BodyShapeEditorTarget & outSolveTarget)
```

AST · строки 207–222

```
213 Объявляет — std::shared_ptr<Mesh<float>> mesh;
214 Если (!BuildSolveTargetMesh(vertices, triangleIndices, mesh))
215   Возвращает false
217 Вызывает outSolveTarget.SetMesh(BodyShapeEditorTarget::MeshSlot::Body, mesh)
218 Перебор — for (const auto& [vIdx, pos] : keyPointCorrespondences)
219   Вызывает outSolveTarget.AddKeypoint(vIdx, pos)
220 Вызывает outSolveTarget.SetLandmarks2D(landmarkConstraints2D)
221 Возвращает true
```

<a id="sym-496728"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadAndBodySolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 224 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadAndBodySolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> headVertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> headTriangleIndices,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyVertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> bodyTriangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<LandmarkConstraints2D<float>> & landmarkConstraints2D,BodyShapeEditorTarget & outSolveTarget)
```

AST · строки 224–246

```
232 Объявляет — std::shared_ptr<Mesh<float>> headMesh;
233 Если (!BuildSolveTargetMesh(headVertices, headTriangleIndices, headMesh))
234   Возвращает false
236 Объявляет — std::shared_ptr<Mesh<float>> bodyMesh;
237 Если (!BuildSolveTargetMesh(bodyVertices, bodyTriangleIndices, bodyMesh))
238   Возвращает false
240 Вызывает outSolveTarget.SetMesh(BodyShapeEditorTarget::MeshSlot::Head, headMesh)
241 Вызывает outSolveTarget.SetMesh(BodyShapeEditorTarget::MeshSlot::Body, bodyMesh)
242 Перебор — for (const auto& [vIdx, pos] : keyPointCorrespondences)
243   Вызывает outSolveTarget.AddKeypoint(vIdx, pos)
244 Вызывает outSolveTarget.SetLandmarks2D(landmarkConstraints2D)
245 Возвращает true
```

<a id="sym-496729"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 248 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI()
```

AST · строки 248–251

```
249 Инициализирует — : m(new Private())
250 Пустое тело функции.
```

<a id="sym-496730"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::~MetaHumanCreatorBodyAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 253 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::~MetaHumanCreatorBodyAPI()
```

AST · строки 253–256

```
255 Операция — delete m
```

<a id="sym-496731"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 264 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State()
```

Границы Ctags · строки 264–267

```
266 Пустое тело функции.
```

<a id="sym-496732"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 269 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::~State()
```

Границы Ctags · строки 269–272

```
271 Операция — delete m
```

<a id="sym-496733"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 274 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State(const State & other)
```

Границы Ctags · строки 274–277

```
276 Пустое тело функции.
```

<a id="sym-496734"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateMHCBodyApi

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 279 · function

```
std::shared_ptr<MetaHumanCreatorBodyAPI> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateMHCBodyApi(const dna::Reader * PCABodyModel,dna::Reader * InCombinedBodyArchetypeDnaReader,const std::string & RBFModelPath,const std::string & SkinModelPath,const std::string & CombinedSkinningWeightGenerationConfigPath,const std::string & CombinedLodGenerationConfigPath,const std::string & PhysicsBodiesConfigPath,const std::string & BodyMasksPath,const std::string & RegionLandmarksPath,const std::string & PipelinePresetsPath,std::shared_ptr<PatchBlendModel<float>> FacePatchBlendModel,std::shared_ptr<MeshLandmarks<float>> FaceTrackingLandmarks,int numThreads)
```

AST · строки 279–407

```
293 Защищённый блок — try
295   Операция — TITAN_RESET_ERROR
296   Объявляет — std::shared_ptr<MetaHumanCreatorBodyAPI> APIInstance(new MetaHumanCreatorBodyAPI);
297   Если (numThreads != 0)
299     Записывает в APIInstance->m->threadPool значение std::make_shared<TaskThreadPool>(numThreads)
301   Вызывает APIInstance->m->ptr.SetThreadPool(APIInstance->m->threadPool)
302   Объявляет — std::shared_ptr<LodGeneration<float>> CombinedLodGenerationData;
303   Если (FMetaHumanFileResourceLoader::ResourceExists(CombinedLodGenerationConfigPath))
305     Записывает в CombinedLodGenerationData значение std::make_shared<LodGeneration<float>>()
306     Если (!CombinedLodGenerationData->LoadModelBinary(CombinedLodGenerationConfigPath))
308       Вызывает LOG_ERROR("Failed to load combined body model lod generation data")
309       Возвращает nullptr
312   Иначе
314     Вызывает LOG_WARNING("No lod generation data supplied; only lod 0 will be available")
317   Вызывает CombinedLodGenerationData->SetThreadPool(APIInstance->m->threadPool)
320   Объявляет — JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(CombinedSkinningWeightGenerationConfigPath);
321   Объявляет — CombinedBodyJointLodMapping<float> jointMapping;
322   Объявляет — bool bLoadMapping = jointMapping.ReadJson(json);
323   Если (!bLoadMapping)
325     Вызывает LOG_ERROR("Failed to parse skinning weight generation config for body model")
326     Возвращает nullptr
329   Объявляет — const std::vector<int> MaxSkinWeightsPerLod = { 12, 8, 8, 4 };
331   Объявляет — auto skinModelMemoryStream = FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(SkinModelPath);
332   Объявляет — auto RBFModelMemoryStream = FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(RBFModelPath);
334   Вызывает skinModelMemoryStream->open()
335   Вызывает RBFModelMemoryStream->open()
336   Вызывает APIInstance->m->ptr.Init(PCABodyModel, RBFModelMemoryStream.get(), skinModelMemoryStream.get(), InCombinedBodyArchetypeDnaReader, jointMapping.GetJointMapping(), MaxSkinWeightsPerLod, CombinedLodGenerationData)
337   Вызывает skinModelMemoryStream.release()
338   Вызывает RBFModelMemoryStream.release()
340   Объявляет — const JsonElement PhysicsBodiesConfigJson = FMetaHumanFileResourceLoader::GetJsonElementForFile(PhysicsBodiesConfigPath);
341   Объявляет — const JsonElement physicsVertexMasksJson = FMetaHumanFileResourceLoader::GetJsonElementForFile(BodyMasksPath);
343   Записывает в APIInstance->m->physicsBodiesVolumes значение LoadPhysicsVolumeDefinitions(PhysicsBodiesConfigJson, physicsVertexMasksJson, InCombinedBodyArchetypeDnaReader->getVertexPositionCount(0))
345   Объявляет — const auto landmarkMap = LoadRegionVertexIndices(RegionLandmarksPath, InCombinedBodyArchetypeDnaReader);
346   Перебор — for (const auto& regionName : APIInstance->m->ptr.GetRegionNames())
348     Если (regionName.substr(0, 5) != "joint")
350       Объявляет — auto it = landmarkMap.find(regionName);
351       Вызывает APIInstance->m->regionVertexIndices.push_back(it != landmarkMap.end() ? it->second : -1)
356   Объявляет — VertexWeights<float> weights;
357   Если (!LoadJsonMask(weights, physicsVertexMasksJson, "FitToTarget", InCombinedBodyArchetypeDnaReader->getVertexPositionCount(0)))
359     Записывает в weights значение VertexWeights<float>(Eigen::VectorXf::Ones(InCombinedBodyArchetypeDnaReader->getVertexPositionCount(0)))
361   Вызывает APIInstance->m->ptr.SetFittingVertexIDs(weights.NonzeroVertices())
363   Объявляет — const int neckSeamLoopsCount = 3;
364   Объявляет — std::vector<std::vector<int>> neckSeamLoops;
365   Цикл — for (int i = 0; i < neckSeamLoopsCount; ++i)
367     Если (LoadJsonMask(weights, physicsVertexMasksJson, "neck_seam_" + std::to_string(i), InCombinedBodyArchetypeDnaReader->getVertexPositionCount(0)))
369       Вызывает neckSeamLoops.push_back(weights.NonzeroVertices())
372   Вызывает APIInstance->m->ptr.SetNeckSeamVertexIDs(neckSeamLoops)
374   Вызывает APIInstance->m->presetNames.clear()
375   Вызывает APIInstance->m->presetStates.clear()
376   Вызывает std::sort(APIInstance->m->presetNames.begin(), APIInstance->m->presetNames.end())
378   Вызывает APIInstance->SetFacePatchBlendModel(FacePatchBlendModel)
379   Если (FacePatchBlendModel)
381     Объявляет — const auto defaultFaceState = FacePatchBlendModel->CreateState();
382     Записывает в APIInstance->m->defaultFacePatchParams значение defaultFaceState.SerializeToVector()
384   Записывает в APIInstance->m->faceTrackingLandmarks значение FaceTrackingLandmarks
386   Записывает в APIInstance->m->pipelinePresetsJsonFilepath значение PipelinePresetsPath
388   Объявляет — PipelineBundle bundle;
389   Если (!LoadPipelineBundle(PipelinePresetsPath, &APIInstance->m->ptr, bundle))
391     Вызывает LOG_ERROR("Failed to parse pipeline bundle '{}' for body solve", PipelinePresetsPath)
392     Возвращает nullptr
394   Записывает в APIInstance->m->pipelines значение std::move(bundle.pipelines)
395   Записывает в APIInstance->m->controlGroups значение std::move(bundle.controlGroups)
396   Записывает в APIInstance->m->maskPresets значение std::move(bundle.masks)
400   Возвращает APIInstance
402   Обработчик исключения — catch (const std::exception& e)
404     Вызывает TITAN_SET_ERROR(-1, TITAN_NAMESPACE::fmt::format("failure to initialize body: {}", e.what()).c_str())
405     Возвращает nullptr
```

<a id="sym-496735"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 409 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNumThreads(int numThreads)
```

Передаёт управление m->threadPool->SetNumThreads с аргументами numThreads. Сам вызов записан как отдельная инструкция.

AST · строки 409–409

```
409 Вызывает m->threadPool->SetNumThreads(numThreads)
```

<a id="sym-496736"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 411 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumThreads() const
```

AST · строки 411–414

```
413 Возвращает (int)m->threadPool->NumThreads()
```

<a id="sym-496737"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AddLegacyBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 416 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AddLegacyBody(const dna::Reader * LegacyBody,const av::StringView & LegacyBodyName)
```

AST · строки 416–422

```
418 Вызывает m->legacyBodiesNames.push_back(LegacyBodyName.c_str())
419 Объявляет — std::shared_ptr<BodyGeometry<float>> body = std::make_shared<BodyGeometry<float>>(m->threadPool);
420 Вызывает body->Init(LegacyBody, /*computeMeshNormals=*/false)
421 Вызывает m->legacyBodies.push_back(body)
```

<a id="sym-496738"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 424 · function

```
std::shared_ptr<MetaHumanCreatorBodyAPI::State> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateState() const
```

AST · строки 424–438

```
426 Защищённый блок — try
428   Операция — TITAN_RESET_ERROR
429   Объявляет — std::shared_ptr<MetaHumanCreatorBodyAPI::State> StateInstance { new MetaHumanCreatorBodyAPI::State() };
430   Записывает в StateInstance->m->ptr значение m->ptr.CreateState()
431   Возвращает StateInstance
433   Обработчик исключения — catch (const std::exception& e)
435     Вызывает TITAN_SET_ERROR(-1, TITAN_NAMESPACE::fmt::format("failure to create state: {}", e.what()).c_str())
436     Возвращает nullptr
```

<a id="sym-496739"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 440 · function

```
std::shared_ptr<MetaHumanCreatorBodyAPI::State> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Clone() const
```

Границы Ctags · строки 440–452

```
442 Защищённый блок — try
444   Операция — TITAN_RESET_ERROR
445   Возвращает std::shared_ptr<MetaHumanCreatorBodyAPI::State>(new MetaHumanCreatorBodyAPI::State(*this))
447   Обработчик исключения — catch (const std::exception& e)
449     Вызывает TITAN_SET_ERROR(-1, TITAN_NAMESPACE::fmt::format("failure to clone state: {}", e.what()).c_str())
450     Возвращает nullptr
```

<a id="sym-496740"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 454 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Reset()
```

Границы Ctags · строки 454–469

```
456 Защищённый блок — try
458   Операция — TITAN_RESET_ERROR
459   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*m->ptr);
460   Вызывает newState->Reset()
461   Записывает в m->ptr значение newState
462   Записывает в m->legacyBodyIndex значение -1
463   Возвращает true
465   Обработчик исключения — catch (const std::exception& e)
467     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset: {}", e.what())
```

<a id="sym-496741"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 471 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertex(int lod,const float * InVertices,int DNAVertexIndex,float OutVertexXYZ[3]) const
```

AST · строки 471–492

```
473 Защищённый блок — try
475   Операция — TITAN_RESET_ERROR
476   Объявляет — const std::vector<int>& BodyToCombinedMapping = m->ptr.GetBodyToCombinedMapping(lod);
477   Если (BodyToCombinedMapping.size() == 0)
479     Возвращает false
481   Объявляет — int CombinedIndex = BodyToCombinedMapping[DNAVertexIndex];
482   Цикл — for (int k = 0; k < 3; ++k)
484     Записывает в OutVertexXYZ[k] значение InVertices[3 * CombinedIndex + k]
486   Возвращает true
488   Обработчик исключения — catch (const std::exception& e)
490     Вызывает TITAN_HANDLE_EXCEPTION("failure to get vertex: {}", e.what())
```

<a id="sym-496742"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 494 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectVertex(const State & State,const Eigen::Vector3f & Origin,const Eigen::Vector3f & Direction,Eigen::Vector3f & OutVertex,Eigen::Vector3f & OutNormal) const
```

AST · строки 494–542

```
496 Защищённый блок — try
498   Операция — TITAN_RESET_ERROR
499   Объявляет — int VertexID = -1;
500   Объявляет — constexpr int LodIndex = 0;
502   Объявляет — std::lock_guard<std::mutex> lock(m->meshQuery.mutex);
504   Объявляет — float* VertexDataPtr = (float*)State.GetMesh(LodIndex).data();
505   Объявляет — Eigen::Matrix<float, 3, -1> Vertices = Eigen::Map<const Eigen::Matrix<float, 3, -1>>(VertexDataPtr, 3, State.GetMesh(LodIndex).size() / 3);
507   Если (!m->meshQuery.aabbTree.get())
509     Объявляет — av::ConstArrayView<int> TrianglesView = GetTriangles(LodIndex);
510     Объявляет — Eigen::Matrix<int, 3, -1> Triangles = Eigen::Map<const Eigen::Matrix<int, 3, -1>>( (int*)TrianglesView.data(), 3, TrianglesView.size() / 3);
512     Записывает в m->meshQuery.triangles значение Triangles
513     Записывает в m->meshQuery.aabbTree значение std::make_shared<AABBTree<float>>(Vertices.transpose(), m->meshQuery.triangles.transpose())
515   Иначе
517     Вызывает m->meshQuery.aabbTree->Update((const float*)Vertices.data(), m->threadPool.get())
520   Объявляет — auto [tID, bc, dist] = m->meshQuery.aabbTree->intersectRay(Origin.transpose(), Direction.transpose());
521   Если (tID >= 0)
523     Объявляет — int bestK = 0;
524     Объявляет — const Eigen::Matrix3f triangleVertices = Vertices(Eigen::all, m->meshQuery.triangles.col(tID).transpose());
525     Объявляет — const Eigen::Vector3f intersection = triangleVertices * bc.transpose();
526     Объявляет — const Eigen::RowVector3f distPerVertex = (triangleVertices.colwise() - intersection).colwise().norm();
527     Вызывает distPerVertex.minCoeff(&bestK)
528     Записывает в VertexID значение m->meshQuery.triangles.col(tID)[bestK]
530     Записывает в OutVertex значение Vertices.col(VertexID)
532     Объявляет — Eigen::Matrix<float, 3, -1> Normals = Eigen::Map<const Eigen::Matrix<float, 3, -1>>( (float*)State.GetMeshNormals(LodIndex).data(), 3, State.GetMeshNormals(LodIndex).size() / 3);
533     Записывает в OutNormal значение Normals.col(VertexID)
536   Возвращает VertexID
538   Обработчик исключения — catch (const std::exception& e)
540     Вызывает TITAN_CHECK_OR_RETURN(false, -1, "failure to select body vertex: {}", e.what())
```

<a id="sym-496743"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 544 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModel(std::shared_ptr<PatchBlendModel<float>> facePatchModel)
```

Передаёт управление m->ptr.SetFacePatchBlendModel с аргументами facePatchModel. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает m->ptr.SetFacePatchBlendModel(facePatchModel)
```

<a id="sym-496744"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 549 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModelParameters(State & state,const Eigen::VectorXf & parameters) const
```

AST · строки 549–569

```
551 Защищённый блок — try
553   Операция — TITAN_RESET_ERROR
554   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
555   Объявляет — PatchBlendModel<float>::State* pbmState = newBodyShapeState->GetFaceState();
556   Если (!pbmState)
558     Возвращает false
560   Вызывает pbmState->DeserializeFromVector(parameters)
561   Вызывает m->ptr.EvaluateState(*newBodyShapeState)
562   Записывает в state.m->ptr значение newBodyShapeState
563   Возвращает true
565   Обработчик исключения — catch (const std::exception& e)
567     Вызывает TITAN_HANDLE_EXCEPTION("failure to set state parameters: {}", e.what())
```

<a id="sym-496745"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFacePatchBlendModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 571 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFacePatchBlendModelParameters(Eigen::VectorXf & OutParameters) const
```

Границы Ctags · строки 571–588

```
573 Защищённый блок — try
575   Операция — TITAN_RESET_ERROR
576   Объявляет — const PatchBlendModel<float>::State* pbmState = m->ptr->GetFaceState();
577   Если (!pbmState)
579     Возвращает false
581   Записывает в OutParameters значение pbmState->SerializeToVector()
582   Возвращает true
584   Обработчик исключения — catch (const std::exception& e)
586     Вызывает TITAN_HANDLE_EXCEPTION("failure to get face patch blend model parameters: {}", e.what())
```

<a id="sym-496746"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AreFacePatchBlendModelParametersDefault

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 590 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AreFacePatchBlendModelParametersDefault(const State & state) const
```

AST · строки 590–602

```
592 Если (!m->defaultFacePatchParams.has_value())
594   Возвращает false
596 Объявляет — const PatchBlendModel<float>::State* pbmState = state.m->ptr->GetFaceState();
597 Если (!pbmState)
599   Возвращает false
601 Возвращает pbmState->SerializeToVector() == m->defaultFacePatchParams.value()
```

<a id="sym-496747"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 604 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetFacePatchBlendModel(State & state) const
```

AST · строки 604–618

```
606 Защищённый блок — try
608   Операция — TITAN_RESET_ERROR
609   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
610   Вызывает m->ptr.ResetFaceState(*newBodyShapeState)
611   Записывает в state.m->ptr значение newBodyShapeState
612   Возвращает true
614   Обработчик исключения — catch (const std::exception& e)
616     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset body shape face state: {}", e.what())
```

<a id="sym-496748"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetDefaultKeypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 620 · function

```
std::vector<MetaHumanCreatorBodyAPI::Keypoint> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetDefaultKeypoints() const
```

AST · строки 620–632

```
622 Объявляет — const auto& bseKeypoints = m->ptr.GetKeypoints();
623 Объявляет — std::vector<Keypoint> result;
624 Вызывает result.reserve(bseKeypoints.size())
626 Перебор — for (const auto& kp : bseKeypoints)
628   Вызывает result.push_back({kp.index, kp.name})
631 Возвращает result
```

<a id="sym-496749"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 634 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertexInfluenceWeights(const State & State,std::vector<TITAN_NAMESPACE::SparseMatrix<float>> & vertexInfluenceWeights) const
```

Передаёт управление m->ptr.GetVertexInfluenceWeights с аргументами *State.m->ptr, vertexInfluenceWeights. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает m->ptr.GetVertexInfluenceWeights(*State.m->ptr, vertexInfluenceWeights)
```

<a id="sym-496750"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 639 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Evaluate(State & State) const
```

AST · строки 639–643

```
641 Вызывает m->ptr.Solve(*State.m->ptr)
642 Записывает в State.m->legacyBodyIndex значение -1
```

<a id="sym-496751"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateConstraintRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 645 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateConstraintRange(const State & State,av::ArrayView<float> MinValues,av::ArrayView<float> MaxValues,bool bScaleWithHeight) const
```

Передаёт управление m->ptr.EvaluateConstraintRange с аргументами *State.m->ptr, MinValues, MaxValues, bScaleWithHeight. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает m->ptr.EvaluateConstraintRange(*State.m->ptr, MinValues, MaxValues, bScaleWithHeight)
```

<a id="sym-496752"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 650 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::StateToDna(const State & State,dna::Writer * InOutDnaWriter,bool combinedBodyAndFace,bool usePosedJoints) const
```

Передаёт управление m->ptr.StateToDna с аргументами *State.m->ptr, InOutDnaWriter, combinedBodyAndFace, usePosedJoints. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает m->ptr.StateToDna(*State.m->ptr, InOutDnaWriter, combinedBodyAndFace, usePosedJoints)
```

<a id="sym-496753"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::DumpState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 655 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::DumpState(const State & State,trio::BoundedIOStream * Stream) const
```

Передаёт управление m->ptr.DumpState с аргументами *State.m->ptr, Stream. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает m->ptr.DumpState(*State.m->ptr, Stream)
```

<a id="sym-496754"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RestoreState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 660 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RestoreState(trio::BoundedIOStream * Stream,std::shared_ptr<MetaHumanCreatorBodyAPI::State> OutState) const
```

AST · строки 660–675

```
662 Защищённый блок — try
664   Операция — TITAN_RESET_ERROR
665   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*OutState->m->ptr);
666   Записывает в newBodyShapeState значение m->ptr.RestoreState(Stream)
667   Записывает в OutState->m->ptr значение newBodyShapeState
669   Обработчик исключения — catch (const std::exception& e)
671     Вызывает TITAN_HANDLE_EXCEPTION("failure to restore body state: {}", e.what())
674 Возвращает true
```

<a id="sym-496755"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLegacyBodies

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 677 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLegacyBodies() const
```

AST · строки 677–680

```
679 Возвращает (int)m->legacyBodies.size()
```

<a id="sym-496756"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 682 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLODs() const
```

Возвращает результат m->ptr.NumLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает m->ptr.NumLODs()
```

<a id="sym-496757"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 687 · function

```
av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetTriangles(int lod) const
```

Возвращает результат m->ptr.GetMeshTriangles с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает m->ptr.GetMeshTriangles(lod)
```

<a id="sym-496758"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPhysicsBodyVolumes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 692 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPhysicsBodyVolumes(const::std::string & JointName) const
```

AST · строки 692–695

```
694 Возвращает static_cast<int>(m->physicsBodiesVolumes[JointName].size())
```

<a id="sym-496759"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPhysicsBodyBoundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 697 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPhysicsBodyBoundingBox(const State & State,const::std::string & JointName,int BodyVolumeIndex,Eigen::Vector3f & OutCenter,Eigen::Vector3f & OutExtents) const
```

AST · строки 697–748

```
699 Защищённый блок — try
701   Операция — TITAN_RESET_ERROR
702   Объявляет — PhysicsVolumeDefinition physicsVolumeDefinition = m->physicsBodiesVolumes[JointName][BodyVolumeIndex];
704   Объявляет — int jointIndex = m->ptr.GetJointIndex(JointName);
705   Объявляет — const Eigen::Transform<float, 3, Eigen::Affine>& jointTransform = State.m->ptr->GetJointBindMatrices().at(jointIndex);
707   Объявляет — const size_t numVertexExtents = physicsVolumeDefinition.vertexIndices.size();
708   Объявляет — const size_t extentSize = numVertexExtents + physicsVolumeDefinition.extentJointsAndScale.size();
709   Объявляет — Eigen::Matrix<float, 3, -1> BodyVertexExtents(3, extentSize);
711   Объявляет — constexpr int lodIndex = 0;
712   Объявляет — float* VertexDataPtr = (float*)State.GetMesh(lodIndex).data();
713   Объявляет — Eigen::Matrix<float, 3, -1> Vertices = Eigen::Map<const Eigen::Matrix<float, 3, -1>>(VertexDataPtr, 3, State.GetMesh(lodIndex).size() / 3);
714   Цикл — for (size_t i = 0; i < numVertexExtents; i++)
716     Объявляет — int VertexIndex = physicsVolumeDefinition.vertexIndices[i];
717     Если (VertexIndex < 0 || VertexIndex >= Vertices.cols())
718       Возвращает false
719     Записывает в BodyVertexExtents.col(i) значение jointTransform.inverse() * Vertices.col(VertexIndex)
722   Объявляет — auto GetJointExtentLocalPos = [&State, &jointTransform](const int extentJointIndex, const float scaleFactor) { const Eigen::Transform<float, 3, Eigen::Affine>& extentJointTransform = State.m->ptr->GetJointBindMatrices()[extentJointIndex]; Eigen::Vector3f extentLocalPos = (jointTransform.inverse() * extentJointTransform.translation()) * scaleFactor; return extentLocalPos; };
729   Цикл — for (size_t i = 0; i < physicsVolumeDefinition.extentJointsAndScale.size(); i++)
731     Объявляет — const int extentJointIndex = m->ptr.GetJointIndex(physicsVolumeDefinition.extentJointsAndScale[i].first);
732     Объявляет — const float scaleFactor = physicsVolumeDefinition.extentJointsAndScale[i].second;
733     Записывает в BodyVertexExtents.col(numVertexExtents + i) значение GetJointExtentLocalPos(extentJointIndex, scaleFactor)
736   Объявляет — Eigen::Vector3f boxMin = BodyVertexExtents.rowwise().minCoeff();
737   Объявляет — Eigen::Vector3f boxMax = BodyVertexExtents.rowwise().maxCoeff();
739   Записывает в OutCenter значение (boxMax + boxMin) * 0.5f
740   Записывает в OutExtents значение boxMax - boxMin
742   Обработчик исключения — catch (const std::exception& e)
744     Вызывает TITAN_HANDLE_EXCEPTION("failure to bounding box: {}", e.what())
747 Возвращает true
```

<a id="sym-496760"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPhysicsBodyBoundingBox::__anon2b3173070102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 723 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPhysicsBodyBoundingBox::__anon2b3173070102(const int extentJointIndex, const float scaleFactor)
```

Лямбда AST · строки 723–727

```
722 Захват лямбды — [&State, &jointTransform]
724 Объявляет — const Eigen::Transform<float, 3, Eigen::Affine>& extentJointTransform = State.m->ptr->GetJointBindMatrices()[extentJointIndex];
725 Объявляет — Eigen::Vector3f extentLocalPos = (jointTransform.inverse() * extentJointTransform.translation()) * scaleFactor;
726 Возвращает extentLocalPos
```

<a id="sym-496761"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 750 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumJoints() const
```

Возвращает результат m->ptr.NumJoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает m->ptr.NumJoints()
```

<a id="sym-496762"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 755 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform(const State & State,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

Передаёт управление m->ptr.GetNeutralJointTransform с аргументами *State.m->ptr, JointIndex, OutJointTranslation, OutJointRotation. Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает m->ptr.GetNeutralJointTransform(*State.m->ptr, JointIndex, OutJointTranslation, OutJointRotation)
```

<a id="sym-496763"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 760 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform(const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BindPoseMatrices,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

Передаёт управление m->ptr.GetNeutralJointTransform с аргументами BindPoseMatrices, JointIndex, OutJointTranslation, OutJointRotation. Сам вызов записан как отдельная инструкция.

AST · строки 760–763

```
762 Вызывает m->ptr.GetNeutralJointTransform(BindPoseMatrices, JointIndex, OutJointTranslation, OutJointRotation)
```

<a id="sym-496764"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointsTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 765 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointsTranslations(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InJoints) const
```

AST · строки 765–770

```
767 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
768 Вызывает m->ptr.SetNeutralJointsTranslations(*newBodyShapeState, InJoints)
769 Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496765"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 772 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointRotations(State & State,av::ConstArrayView<float> inJointRotations) const
```

AST · строки 772–777

```
774 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
775 Вызывает m->ptr.SetNeutralJointRotations(*newBodyShapeState, inJointRotations)
776 Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496766"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 779 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetGuiControls(State & State) const
```

AST · строки 779–786

```
781 Объявляет — const Eigen::VectorXf& guiControls = State.m->ptr->GetGuiControls();
782 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
783 Вызывает newBodyShapeState->SetGuiControls(Eigen::VectorXf::Zero(guiControls.size()))
784 Вызывает m->ptr.EvaluateState(*newBodyShapeState)
785 Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496767"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 788 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetGuiControls(State & State,av::ConstArrayView<float> guiControls) const
```

AST · строки 788–802

```
790 Объявляет — const Eigen::VectorXf& current = State.m->ptr->GetGuiControls();
791 Если (static_cast<int>(guiControls.size()) != current.size())
793   Вызывает LOG_ERROR("SetGuiControls: expected {} controls, got {}", current.size(), guiControls.size())
794   Завершает вызов без значения
796 Объявляет — Eigen::VectorXf next(current.size());
797 Цикл — for (int i = 0; i < current.size(); ++i)
797   Записывает в next[i] значение guiControls[i]
798 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
799 Вызывает newBodyShapeState->SetGuiControls(next)
800 Вызывает m->ptr.EvaluateState(*newBodyShapeState)
801 Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496768"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 804 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetScale(State & State) const
```

AST · строки 804–810

```
806 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
807 Вызывает newBodyShapeState->SetUniformScale(1.0f)
808 Вызывает m->ptr.EvaluateState(*newBodyShapeState)
809 Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496769"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 812 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateEvaluatePose(State & State,bool bEvaluatePose) const
```

AST · строки 812–822

```
814 Если (State.GetEvaluatePose() != bEvaluatePose)
816   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
819   Вызывает m->ptr.SetEvaluatePose(*newBodyShapeState, bEvaluatePose)
820   Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496770"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 824 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateApplyFloorOffset(State & State,bool bApplyFloorOffset) const
```

AST · строки 824–833

```
826 Если (State.GetApplyFloorOffset() != bApplyFloorOffset)
828   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
829   Вызывает newBodyShapeState->SetApplyFloorOffset(bApplyFloorOffset)
830   Вызывает m->ptr.EvaluateState(*newBodyShapeState)
831   Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496771"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 835 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralMesh(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> inMesh) const
```

AST · строки 835–844

```
837 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
838 Объявляет — const bool success = m->ptr.SetNeutralMesh(*newBodyShapeState, inMesh);
839 Если (success)
841   Записывает в State.m->ptr значение newBodyShapeState
843 Возвращает success
```

<a id="sym-496772"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RigidAttachmentToBind

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 846 · function

```
Eigen::Matrix3Xf TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RigidAttachmentToBind(const State & state,const std::string & jointName,const Eigen::Ref<const Eigen::Matrix3Xf> & posedVertices) const
```

AST · строки 846–853

```
851 Если (!state.m || !state.m->ptr)
851   Возвращает {}
852 Возвращает m->ptr.RigidAttachmentToBind(*state.m->ptr, jointName, posedVertices)
```

<a id="sym-496773"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CoreJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 855 · function

```
av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CoreJoints() const
```

AST · строки 855–858

```
857 Возвращает m->ptr.JointEstimator().CoreJoints()
```

<a id="sym-496774"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::HelperJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 860 · function

```
av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::HelperJoints() const
```

AST · строки 860–863

```
862 Возвращает m->ptr.JointEstimator().SurfaceJoints()
```

<a id="sym-496775"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FixJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 865 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FixJoints(State & State) const
```

AST · строки 865–870

```
867 Объявляет — auto meshView = State.GetMesh(0);
868 Объявляет — auto jointEstimate = m->ptr.JointEstimator().EstimateJointWorldTranslations(Eigen::Map<const Eigen::Matrix<float, 3, Eigen::Dynamic>> (meshView.data(), 3, meshView.size() / 3u));
869 Вызывает SetNeutralJointsTranslations(State, jointEstimate)
```

<a id="sym-496776"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::VolumetricallyFitHandAndFeetJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 872 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::VolumetricallyFitHandAndFeetJoints(State & State) const
```

AST · строки 872–877

```
874 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
875 Вызывает m->ptr.VolumetricallyFitHandAndFeetJoints(*newBodyShapeState)
876 Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496777"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::LegacyBodyName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 879 · function

```
const std::string & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::LegacyBodyName(int LegacyBodyIndex) const
```

Границы Ctags · строки 879–887

```
881 Если ((LegacyBodyIndex >= 0) && (LegacyBodyIndex < NumLegacyBodies()))
883   Возвращает m->legacyBodiesNames[LegacyBodyIndex]
885 Объявляет — static const std::string tmp = "";
886 Возвращает tmp
```

<a id="sym-496778"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectLegacyBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 889 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectLegacyBody(State & State,int LegacyBodyIndex,bool Fit) const
```

AST · строки 889–903

```
891 Если ((LegacyBodyIndex >= 0) && (LegacyBodyIndex < NumLegacyBodies()))
893   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
894   Вызывает m->ptr.SetCustomGeometryToState(*newBodyShapeState, m->legacyBodies[LegacyBodyIndex], Fit)
896   Цикл — for (int constraintIndex = 0; constraintIndex < newBodyShapeState->GetConstraintNum(); constraintIndex++)
898     Вызывает newBodyShapeState->RemoveConstraintTarget(constraintIndex)
901   Записывает в State.m->ptr значение newBodyShapeState
```

<a id="sym-496779"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPresetBodies

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 905 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPresetBodies() const
```

AST · строки 905–908

```
907 Возвращает (int)m->presetNames.size()
```

<a id="sym-496780"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPresetNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 910 · function

```
const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPresetNames() const
```

Границы Ctags · строки 910–913

```
912 Возвращает m->presetNames
```

<a id="sym-496781"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PresetBodyName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 915 · function

```
const std::string & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PresetBodyName(int PresetBodyIndex) const
```

Возвращает результат индексирования m->presetNames значением PresetBodyIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m->presetNames.

Границы Ctags · строки 915–918

```
917 Возвращает m->presetNames[PresetBodyIndex]
```

<a id="sym-496782"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 920 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumGizmos() const
```

AST · строки 920–923

```
922 Возвращает static_cast<int>(m->regionVertexIndices.size())
```

<a id="sym-496783"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 925 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateGizmos(const State & State,float * OutGizmos) const
```

AST · строки 925–950

```
927 Защищённый блок — try
929   Операция — TITAN_RESET_ERROR
930   Объявляет — Eigen::Map<const Eigen::Matrix3Xf> vertices(State.GetMesh(0).data(), 3, State.GetMesh(0).size());
931   Объявляет — Eigen::Map<Eigen::Matrix3Xf> outGizmos(OutGizmos, 3, NumGizmos());
932   Цикл — for (int gizmoIndex = 0; gizmoIndex < (int)m->regionVertexIndices.size(); ++gizmoIndex)
934     Объявляет — const int vID = m->regionVertexIndices[gizmoIndex];
935     Если (vID >= 0)
937       Записывает в outGizmos.col(gizmoIndex) значение vertices.col(vID)
939     Иначе
941       Вызывает outGizmos.col(gizmoIndex).setZero()
944   Возвращает true
946   Обработчик исключения — catch (const std::exception& e)
948     Вызывает TITAN_HANDLE_EXCEPTION("failure to evaluate gizmos: {}", e.what())
```

<a id="sym-496784"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 952 · function

```
const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRegionNames() const
```

Возвращает результат m->ptr.GetRegionNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 952–955

```
954 Возвращает m->ptr.GetRegionNames()
```

<a id="sym-496785"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetGuiControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 957 · function

```
const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetGuiControlNames() const
```

Возвращает результат m->ptr.GetGuiControlNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 957–960

```
959 Возвращает m->ptr.GetGuiControlNames()
```

<a id="sym-496786"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 962 · function

```
const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRawControlNames() const
```

Возвращает результат m->ptr.GetRawControlNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 962–965

```
964 Возвращает m->ptr.GetRawControlNames()
```

<a id="sym-496787"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 967 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectPreset(State & state,int RegionIndex,const std::string & PresetName,BodyAttribute Type) const
```

AST · строки 967–978

```
969 Защищённый блок — try
971   Операция — TITAN_RESET_ERROR
972   Возвращает BlendPresets(state, RegionIndex, { { 1.0f, PresetName } }, Type)
974   Обработчик исключения — catch (const std::exception& e)
976     Вызывает TITAN_HANDLE_EXCEPTION("failure to select preset: {}", e.what())
```

<a id="sym-496788"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BlendPresets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 980 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BlendPresets(State & state,int RegionIndex,const std::vector<std::pair<float,std::string>> & alphaAndPresetNames,BodyAttribute Type) const
```

AST · строки 980–1000

```
982 Защищённый блок — try
984   Операция — TITAN_RESET_ERROR
985   Объявляет — std::vector<std::pair<float, const State*>> alphaAndStates;
986   Перебор — for (const auto& [alpha, name] : alphaAndPresetNames)
988     Объявляет — auto it = m->presetStates.find(name);
989     Если (it != m->presetStates.end())
991       Вызывает alphaAndStates.push_back({ alpha, it->second.get() })
994   Возвращает Blend(state, RegionIndex, alphaAndStates, Type)
996   Обработчик исключения — catch (const std::exception& e)
998     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset state: {}", e.what())
```

<a id="sym-496789"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Blend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1002 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Blend(State & state,int RegionIndex,const std::vector<std::pair<float,const State * >> & states,BodyAttribute Type) const
```

AST · строки 1002–1026

```
1004 Защищённый блок — try
1006   Операция — TITAN_RESET_ERROR
1008   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1009   Объявляет — std::vector<std::pair<float, const BodyShapeEditor::State*>> bodyStates;
1010   Перебор — for (const auto& [alpha, s] : states)
1012     Вызывает bodyStates.push_back({ alpha, s->m->ptr.get() })
1015   Если (m->ptr.Blend(*newState, RegionIndex, bodyStates, (BodyShapeEditor::BodyAttribute)Type))
1017     Записывает в state.m->ptr значение newState
1018     Возвращает true
1020   Возвращает false
1022   Обработчик исключения — catch (const std::exception& e)
1024     Вызывает TITAN_HANDLE_EXCEPTION("failure to blend body states: {}", e.what())
```

<a id="sym-496790"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1028 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetVertexDeltaScale(State & state,float VertexDeltaScale) const
```

AST · строки 1028–1043

```
1030 Защищённый блок — try
1032   Операция — TITAN_RESET_ERROR
1033   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1034   Вызывает newState->SetVertexDeltaScale(VertexDeltaScale)
1035   Вызывает m->ptr.EvaluateState(*newState)
1036   Записывает в state.m->ptr значение newState
1037   Возвращает true
1039   Обработчик исключения — catch (const std::exception& e)
1041     Вызывает TITAN_HANDLE_EXCEPTION("failure to set vertex delta scale: {}", e.what())
```

<a id="sym-496791"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1045 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearVertexDeltas(State & State) const
```

AST · строки 1045–1061

```
1047 Защищённый блок — try
1049   Операция — TITAN_RESET_ERROR
1050   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
1051   Объявляет — const Eigen::Index numVerts = newBodyShapeState->GetVertexDeltas().cols();
1052   Вызывает newBodyShapeState->SetVertexDeltas(Eigen::Matrix<float, 3, -1>::Zero(3, numVerts))
1053   Вызывает m->ptr.EvaluateState(*newBodyShapeState)
1054   Записывает в State.m->ptr значение newBodyShapeState
1055   Возвращает true
1057   Обработчик исключения — catch (const std::exception& e)
1059     Вызывает TITAN_HANDLE_EXCEPTION("failure to clear vertex deltas: {}", e.what())
```

<a id="sym-496792"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1063 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFaceBlend(State & state,float faceBlend) const
```

AST · строки 1063–1078

```
1065 Защищённый блок — try
1067   Операция — TITAN_RESET_ERROR
1068   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1069   Вызывает newState->SetFaceBlend(faceBlend)
1070   Вызывает m->ptr.EvaluateState(*newState)
1071   Записывает в state.m->ptr значение newState
1072   Возвращает true
1074   Обработчик исключения — catch (const std::exception& e)
1076     Вызывает TITAN_HANDLE_EXCEPTION("failure to set face blend: {}", e.what())
```

<a id="sym-496793"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1080 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetSeamBlend(State & state,float seamBlend) const
```

AST · строки 1080–1095

```
1082 Защищённый блок — try
1084   Операция — TITAN_RESET_ERROR
1085   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1086   Вызывает newState->SetSeamBlend(seamBlend)
1087   Вызывает m->ptr.EvaluateState(*newState)
1088   Записывает в state.m->ptr значение newState
1089   Возвращает true
1091   Обработчик исключения — catch (const std::exception& e)
1093     Вызывает TITAN_HANDLE_EXCEPTION("failure to set seam blend: {}", e.what())
```

<a id="sym-496794"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearJointDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1097 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearJointDeltas(State & State) const
```

AST · строки 1097–1111

```
1099 Защищённый блок — try
1101   Операция — TITAN_RESET_ERROR
1102   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
1103   Вызывает m->ptr.ClearJointDeltas(*newBodyShapeState)
1104   Записывает в State.m->ptr значение newBodyShapeState
1105   Возвращает true
1107   Обработчик исключения — catch (const std::exception& e)
1109     Вызывает TITAN_HANDLE_EXCEPTION("failure to clear joint deltas: {}", e.what())
```

<a id="sym-496795"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AdaptNeckSeam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1113 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AdaptNeckSeam(State & State,const AdaptNeckSeamParams & Params) const
```

AST · строки 1113–1127

```
1115 Защищённый блок — try
1117   Операция — TITAN_RESET_ERROR
1118   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
1119   Вызывает m->ptr.AdaptNeckSeam(*newBodyShapeState, Params.laplacianWeight, Params.rings, Params.iterations, Params.seamLockSide)
1120   Записывает в State.m->ptr значение newBodyShapeState
1121   Возвращает true
1123   Обработчик исключения — catch (const std::exception& e)
1125     Вызывает TITAN_HANDLE_EXCEPTION("failure to adapt neck seam: {}", e.what())
```

<a id="sym-496796"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetNeckSeam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1129 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetNeckSeam(State & State) const
```

AST · строки 1129–1144

```
1131 Защищённый блок — try
1133   Операция — TITAN_RESET_ERROR
1134   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*State.m->ptr);
1135   Объявляет — const Eigen::Index numVerts = newBodyShapeState->GetBodySeamDelta().cols();
1136   Вызывает newBodyShapeState->SetBodySeamDelta(Eigen::Matrix<float, 3, -1>::Zero(3, numVerts))
1137   Записывает в State.m->ptr значение newBodyShapeState
1138   Возвращает true
1140   Обработчик исключения — catch (const std::exception& e)
1142     Вызывает TITAN_HANDLE_EXCEPTION("failure to reset neck seam: {}", e.what())
```

<a id="sym-496797"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1146 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget(State & state,const FitToTargetOptions & options,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InVertices,av::ConstArrayView<float> jointRotations,IterationFunc iterationFunc) const
```

AST · строки 1146–1238

```
1148 Операция — struct FCancelled {}
1149 Защищённый блок — try
1151   Операция — TITAN_RESET_ERROR
1152   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1160   Объявляет — const bool prevEvaluatePose = newState->GetEvaluatePose();
1161   Если (!prevEvaluatePose)
1161     Вызывает m->ptr.SetEvaluatePose(*newState, true)
1171   Объявляет — const bool prevFloorOffsetApplied = newState->GetApplyFloorOffset();
1172   Если (prevFloorOffsetApplied)
1172     Вызывает newState->SetApplyFloorOffset(false)
1174   Объявляет — BodyShapeEditor::FitToTargetOptions bseOptions;
1175   Записывает в bseOptions.iterations значение options.iterations
1177   Вызывает newState->ClearLockedControls()
1178   Вызывает newState->SetUniformScale(1.0f)
1179   Если (options.isAPose)
1181     Объявляет — const auto& controlNames = m->ptr.GetGuiControlNames();
1182     Объявляет — std::vector<int> poseIndices;
1183     Цикл — for (int i = 0; i < static_cast<int>(controlNames.size()); ++i)
1188       Если (controlNames[i].find("pose_driver") == 0 || controlNames[i] == "pose_rigid_pelvis.rx" || controlNames[i] == "pose_rigid_pelvis.ry" || controlNames[i] == "pose_rigid_pelvis.rz")
1193         Вызывает poseIndices.push_back(i)
1196     Вызывает newState->SetLockedControlIndices(poseIndices)
1199   Объявляет — auto iterationCallback = [iterationFunc](const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices) { if (iterationFunc) { av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size()); if (!iterationFunc(vertices, normals, bindPose, iterationCount, ESolveStepType::BodySolve)) { throw FCancelled{}; } } };
1210   Вызывает m->ptr.SolveForTemplateMesh(*newState, InVertices, bseOptions, jointRotations, {}, iterationCallback)
1213   Цикл — for (int constraintIndex = 0; constraintIndex < newState->GetConstraintNum(); constraintIndex++)
1215     Вызывает newState->RemoveConstraintTarget(constraintIndex)
1217   Вызывает newState->ClearLockedControls()
1221   Если (!prevEvaluatePose)
1221     Вызывает m->ptr.SetEvaluatePose(*newState, false)
1222   Если (prevFloorOffsetApplied)
1224     Вызывает newState->SetApplyFloorOffset(true)
1225     Вызывает m->ptr.EvaluateState(*newState)
1227   Записывает в state.m->ptr значение newState
1228   Возвращает true
1230   Обработчик исключения — catch (const FCancelled&)
1232     Возвращает false
1234   Обработчик исключения — catch (const std::exception& e)
1236     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit body to target: {}", e.what())
```

<a id="sym-496798"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget::__anon2b3173070202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1200 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget::__anon2b3173070202(const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices)
```

Лямбда AST · строки 1200–1209

```
1199 Захват лямбды — [iterationFunc]
1201 Если (iterationFunc)
1203   Объявляет — av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size());
1204   Если (!iterationFunc(vertices, normals, bindPose, iterationCount, ESolveStepType::BodySolve))
1206     Выбрасывает исключение — throw FCancelled{};
```

<a id="sym-496799"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1240 · function

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget(State & state,const FitToTargetOptions & options,const dna::Reader * InDnaReader) const
```

AST · строки 1240–1265

```
1244 Защищённый блок — try
1246   Операция — TITAN_RESET_ERROR
1248   Объявляет — auto xs = InDnaReader->getVertexPositionXs(0);
1249   Объявляет — auto ys = InDnaReader->getVertexPositionYs(0);
1250   Объявляет — auto zs = InDnaReader->getVertexPositionZs(0);
1251   Объявляет — Eigen::Matrix<float, 3, -1> vertices;
1252   Вызывает vertices.conservativeResize(3, xs.size())
1253   Цикл — for(int i = 0; i < static_cast<int>(xs.size()); ++i)
1255     Записывает в vertices(0, i) значение xs[i]
1256     Записывает в vertices(1, i) значение ys[i]
1257     Записывает в vertices(2, i) значение zs[i]
1259   Возвращает FitToTarget(state, options, vertices)
1261   Обработчик исключения — catch (const std::exception& e)
1263     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit to target: {}", e.what())
```

<a id="sym-496800"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateLandmarkConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1267 · function

```
std::shared_ptr<LandmarkConstraints2D<float>> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateLandmarkConstraints(const std::map<std::string,FaceTrackingLandmarkData> & faceLandmarks,const MetaShapeCamera<float> & camera) const
```

AST · строки 1267–1283

```
1269 Если (m->faceTrackingLandmarks)
1271   Объявляет — std::shared_ptr<LandmarkConstraints2D<float>> landmarkConstraint = std::make_shared<LandmarkConstraints2D<float>>();
1273   Объявляет — std::shared_ptr<const LandmarkInstance<float, 2>> landmarkInstance = CreateLandmarkInstanceForCamera(faceLandmarks, {}, camera);
1274   Объявляет — std::pair<TITAN_NAMESPACE::LandmarkInstance<float, 2>, Camera<float>> targetLandmarks;
1275   Записывает в targetLandmarks.first значение *landmarkInstance
1276   Записывает в targetLandmarks.second значение Camera(camera)
1278   Вызывает landmarkConstraint->SetMeshLandmarks(*m->faceTrackingLandmarks)
1279   Вызывает landmarkConstraint->SetTargetLandmarks({targetLandmarks})
1280   Возвращает landmarkConstraint
1282 Возвращает nullptr
```

<a id="sym-496801"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToArbitraryTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1285 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToArbitraryTarget(State & state,const ArbitraryFitSolveOptions & options,const BodyShapeEditorTarget & solveTarget,IterationFunc iterationFunc) const
```

AST · строки 1285–1365

```
1290 Операция — struct FCancelled {}
1291 Защищённый блок — try
1293   Операция — TITAN_RESET_ERROR
1294   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1296   Объявляет — auto iterationBodyCallback = [iterationFunc](const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices) { if (iterationFunc) { av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size()); if (!iterationFunc(vertices, normals, bindPose, iterationCount, ESolveStepType::BodySolve)) { throw FCancelled{}; } } };
1308   Объявляет — BodySolveConfiguration bseSolveConfiguration = options.bodySolveConfiguration;
1310   Если (!options.bSolveForPose)
1312     Объявляет — const auto& cn = m->ptr.GetGuiControlNames();
1313     Объявляет — std::vector<int> pi;
1314     Цикл — for (int i = 0; i < static_cast<int>(cn.size()); ++i)
1315       Если (cn[i].find("pose_driver") == 0)
1315         Вызывает pi.push_back(i)
1319     Объявляет — auto ex = newState->GetLockedControlIndices();
1320     Вызывает ex.insert(ex.end(), pi.begin(), pi.end())
1321     Вызывает newState->SetLockedControlIndices(ex)
1324   Если (options.bReloadSolveConfigurations)
1331     Объявляет — PipelineBundle bundle;
1332     Если (!LoadPipelineBundle(m->pipelinePresetsJsonFilepath, &m->ptr, bundle))
1334       Вызывает LOG_ERROR("Failed to parse pipeline bundle '{}' for body solve", m->pipelinePresetsJsonFilepath)
1335       Возвращает false
1337     Записывает в m->pipelines значение std::move(bundle.pipelines)
1338     Записывает в m->controlGroups значение std::move(bundle.controlGroups)
1339     Записывает в m->maskPresets значение std::move(bundle.masks)
1342   Вызывает m->ptr.SolveForArbitraryMeshWithICP(*newState, solveTarget, bseSolveConfiguration, {}, iterationBodyCallback)
1348   Цикл — for (int constraintIndex = 0; constraintIndex < newState->GetConstraintNum(); constraintIndex++)
1350     Вызывает newState->RemoveConstraintTarget(constraintIndex)
1353   Вызывает newState->ClearLockedControls()
1354   Записывает в state.m->ptr значение newState
1355   Возвращает true
1357   Обработчик исключения — catch (const FCancelled&)
1359     Возвращает false
1361   Обработчик исключения — catch (const std::exception& e)
1363     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit body to target: {}", e.what())
```

<a id="sym-496802"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToArbitraryTarget::__anon2b3173070302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1297 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToArbitraryTarget::__anon2b3173070302(const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices)
```

Лямбда AST · строки 1297–1306

```
1296 Захват лямбды — [iterationFunc]
1298 Если (iterationFunc)
1300   Объявляет — av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size());
1301   Если (!iterationFunc(vertices, normals, bindPose, iterationCount, ESolveStepType::BodySolve))
1303     Выбрасывает исключение — throw FCancelled{};
```

<a id="sym-496803"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AlignToTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1367 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AlignToTargetMesh(State & state,const BodyShapeEditorTarget & solveTarget) const
```

AST · строки 1367–1383

```
1370 Защищённый блок — try
1372   Операция — TITAN_RESET_ERROR
1373   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1375   Вызывает m->ptr.AlignToTargetMesh(*newState, solveTarget)
1376   Записывает в state.m->ptr значение newState
1377   Возвращает true
1379   Обработчик исключения — catch (const std::exception& e)
1381     Вызывает TITAN_HANDLE_EXCEPTION("failure to align body to target mesh: {}", e.what())
```

<a id="sym-496804"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitFaceToArbitraryTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1385 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitFaceToArbitraryTarget(State & state,const ArbitraryFitSolveOptions & options,const BodyShapeEditorTarget & solveTarget,IterationFunc iterationFunc) const
```

AST · строки 1385–1464

```
1390 Операция — struct FCancelled {}
1391 Защищённый блок — try
1393   Операция — TITAN_RESET_ERROR
1394   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1396   Объявляет — auto iterationFaceCallback = [iterationFunc](const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices) { if (iterationFunc) { av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size()); if (!iterationFunc(vertices, normals, bindPose, iterationCount, ESolveStepType::FaceSolve)) { throw FCancelled{}; } } };
1408   Объявляет — BodySolveConfiguration bseSolveConfiguration = options.bodySolveConfiguration;
1410   Если (!options.bSolveForPose)
1412     Объявляет — const auto& cn = m->ptr.GetGuiControlNames();
1413     Объявляет — std::vector<int> pi;
1414     Цикл — for (int i = 0; i < static_cast<int>(cn.size()); ++i)
1415       Если (cn[i].find("pose_driver") == 0)
1415         Вызывает pi.push_back(i)
1419     Объявляет — auto ex = newState->GetLockedControlIndices();
1420     Вызывает ex.insert(ex.end(), pi.begin(), pi.end())
1421     Вызывает newState->SetLockedControlIndices(ex)
1424   Если (options.bReloadSolveConfigurations)
1431     Объявляет — PipelineBundle bundle;
1432     Если (!LoadPipelineBundle(m->pipelinePresetsJsonFilepath, &m->ptr, bundle))
1434       Вызывает LOG_ERROR("Failed to parse pipeline bundle '{}' for body solve", m->pipelinePresetsJsonFilepath)
1435       Возвращает false
1437     Записывает в m->pipelines значение std::move(bundle.pipelines)
1438     Записывает в m->controlGroups значение std::move(bundle.controlGroups)
1439     Записывает в m->maskPresets значение std::move(bundle.masks)
1442   Вызывает m->ptr.SolveFace(*newState, solveTarget, bseSolveConfiguration, iterationFaceCallback)
1447   Цикл — for (int constraintIndex = 0; constraintIndex < newState->GetConstraintNum(); constraintIndex++)
1449     Вызывает newState->RemoveConstraintTarget(constraintIndex)
1452   Вызывает newState->ClearLockedControls()
1453   Записывает в state.m->ptr значение newState
1454   Возвращает true
1456   Обработчик исключения — catch (const FCancelled&)
1458     Возвращает false
1460   Обработчик исключения — catch (const std::exception& e)
1462     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit body to target: {}", e.what())
```

<a id="sym-496805"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitFaceToArbitraryTarget::__anon2b3173070402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1397 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitFaceToArbitraryTarget::__anon2b3173070402(const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices)
```

Лямбда AST · строки 1397–1406

```
1396 Захват лямбды — [iterationFunc]
1398 Если (iterationFunc)
1400   Объявляет — av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size());
1401   Если (!iterationFunc(vertices, normals, bindPose, iterationCount, ESolveStepType::FaceSolve))
1403     Выбрасывает исключение — throw FCancelled{};
```

<a id="sym-496806"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RefineVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1466 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RefineVertices(State & state,const TITAN_NAMESPACE::BodySolveConfiguration & options,const BodyShapeEditorTarget & solveTarget,const std::string & overrideVertexMaskName) const
```

AST · строки 1466–1495

```
1471 Защищённый блок — try
1473   Операция — TITAN_RESET_ERROR
1475   Объявляет — BodySolveConfiguration solveConfig = options;
1476   Если (!overrideVertexMaskName.empty())
1478     Если (auto maskItr = m->maskPresets.find(overrideVertexMaskName); maskItr != m->maskPresets.end())
1480       Записывает в solveConfig.vertexMask значение maskItr->second.Weights()
1484   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1485   Вызывает m->ptr.RefineVertices(*newState, solveTarget, solveConfig)
1486   Вызывает m->ptr.EvaluateState(*newState)
1488   Записывает в state.m->ptr значение newState
1489   Возвращает true
1491   Обработчик исключения — catch (const std::exception& e)
1493     Вызывает TITAN_HANDLE_EXCEPTION("failure to refine vertices: {}", e.what())
```

<a id="sym-496807"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1497 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget(State & state,const std::string & pipelineName,const ArbitraryFitSolveOptions & options,const BodyShapeEditorTarget & solveTarget,IterationFunc iterationFunc) const
```

AST · строки 1497–1652

```
1503 Операция — struct FCancelled {}
1504 Защищённый блок — try
1506   Операция — TITAN_RESET_ERROR
1507   Объявляет — auto newState = std::make_shared<BodyShapeEditor::State>(*state.m->ptr);
1508   Объявляет — ESolveStepType solveStepType = ESolveStepType::BodySolve;
1510   Объявляет — auto iterationCallback = [iterationFunc, &solveStepType](const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices) { if (iterationFunc) { av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size()); if (!iterationFunc(vertices, normals, bindPose, iterationCount, solveStepType)) { throw FCancelled{}; } } };
1522   Объявляет — auto progressCallback = [&solveStepType](int, int, const std::string& stepMessage) { if (stepMessage == "Scale Solve") solveStepType = ESolveStepType::ScaleSolve; else if (stepMessage == "Face Solve") solveStepType = ESolveStepType::FaceSolve; else if (stepMessage == "Refine Vertices") solveStepType = ESolveStepType::RefineVerticesSolve; else solveStepType = ESolveStepType::BodySolve; };
1534   Объявляет — BodySolveConfiguration bseSolveConfiguration = options.bodySolveConfiguration;
1536   Если (!options.bSolveForPose)
1538     Объявляет — const auto& cn = m->ptr.GetGuiControlNames();
1539     Объявляет — std::vector<int> pi;
1540     Цикл — for (int i = 0; i < static_cast<int>(cn.size()); ++i)
1541       Если (cn[i].find("pose_driver") == 0)
1541         Вызывает pi.push_back(i)
1545     Объявляет — auto ex = newState->GetLockedControlIndices();
1546     Вызывает ex.insert(ex.end(), pi.begin(), pi.end())
1547     Вызывает newState->SetLockedControlIndices(ex)
1550   Если (options.bReloadSolveConfigurations)
1557     Объявляет — PipelineBundle bundle;
1558     Если (!LoadPipelineBundle(m->pipelinePresetsJsonFilepath, &m->ptr, bundle))
1560       Вызывает LOG_ERROR("Failed to parse pipeline bundle '{}' for body solve", m->pipelinePresetsJsonFilepath)
1561       Возвращает false
1563     Записывает в m->pipelines значение std::move(bundle.pipelines)
1564     Записывает в m->controlGroups значение std::move(bundle.controlGroups)
1565     Записывает в m->maskPresets значение std::move(bundle.masks)
1568   Объявляет — std::vector<SolveStep> pipelineToRun;
1569   Если (m->pipelines.contains(pipelineName))
1571     Записывает в pipelineToRun значение m->pipelines[pipelineName]
1573   Иначе
1575     Вызывает LOG_ERROR("Failed to find pipeline {}", pipelineName)
1576     Возвращает false
1582   Объявляет — const int numControlsMhc = (int)m->ptr.GetGuiControlNames().size();
1583   Перебор — for (auto& step : pipelineToRun)
1588     Если (step.config.Parameters().empty())
1590       Выбор ветви — switch (step.kind)
1591         Ветка StepKind::BodySolve
1591           Записывает в step.config значение bseSolveConfiguration.body
1591           Выходит из ближайшего цикла или switch — break;
1592         Ветка StepKind::FaceSolve
1592           Записывает в step.config значение bseSolveConfiguration.face
1592           Выходит из ближайшего цикла или switch — break;
1593         Ветка StepKind::Refine
1593           Записывает в step.config значение bseSolveConfiguration.refinement
1593           Выходит из ближайшего цикла или switch — break;
1594         Ветка default
1594           Выходит из ближайшего цикла или switch — break;
1598     Если (!step.maskNames.empty())
1600       Объявляет — bool initialized = false;
1601       Перебор — for (const auto& n : step.maskNames)
1603         Объявляет — auto it = m->maskPresets.find(n);
1604         Если (it == m->maskPresets.end())
1604           Переходит к следующей итерации — continue;
1605         Если (!initialized)
1605           Записывает в step.vertexMask значение it->second.Weights()
1605           Записывает в initialized значение true
1606         Иначе
1606           Обновляет step.vertexMask операцией += с it->second.Weights()
1608       Если (initialized)
1609         Записывает в step.vertexMask значение step.vertexMask.cwiseMin(1.0f).cwiseMax(0.0f)
1612     Если (!step.controlGroupNames.empty())
1614       Объявляет — std::vector<bool> active(numControlsMhc, false);
1615       Перебор — for (const auto& g : step.controlGroupNames)
1617         Объявляет — auto it = m->controlGroups.find(g);
1618         Если (it == m->controlGroups.end())
1618           Переходит к следующей итерации — continue;
1619         Перебор — for (int idx : it->second)
1620           Если (idx >= 0 && idx < numControlsMhc)
1620             Записывает в active[idx] значение true
1622       Вызывает step.lockedControls.clear()
1623       Цикл — for (int i = 0; i < numControlsMhc; ++i)
1623         Если (!active[i])
1623           Вызывает step.lockedControls.push_back(i)
1628   Вызывает m->ptr.RunPipeline(*newState, solveTarget, bseSolveConfiguration, pipelineToRun, iterationCallback, progressCallback)
1635   Цикл — for (int constraintIndex = 0; constraintIndex < newState->GetConstraintNum(); constraintIndex++)
1637     Вызывает newState->RemoveConstraintTarget(constraintIndex)
1640   Вызывает newState->ClearLockedControls()
1641   Записывает в state.m->ptr значение newState
1642   Возвращает true
1644   Обработчик исключения — catch (const FCancelled&)
1646     Возвращает false
1648   Обработчик исключения — catch (const std::exception& e)
1650     Вызывает TITAN_HANDLE_EXCEPTION("failure to fit body to target: {}", e.what())
```

<a id="sym-496808"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget::__anon2b3173070502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1511 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget::__anon2b3173070502(const Eigen::Matrix<float, 3, -1>& vertices, const Eigen::Matrix<float, 3, -1>& normals, int iterationCount, float, const std::vector<Eigen::Transform<float, 3, Eigen::Affine>>& jointMatrices)
```

Лямбда AST · строки 1511–1520

```
1510 Захват лямбды — [iterationFunc, &solveStepType]
1512 Если (iterationFunc)
1514   Объявляет — av::ConstArrayView<float> bindPose((const float*)jointMatrices.data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) *jointMatrices.size());
1515   Если (!iterationFunc(vertices, normals, bindPose, iterationCount, solveStepType))
1517     Выбрасывает исключение — throw FCancelled{};
```

<a id="sym-496809"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget::__anon2b3173070602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1523 · function

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget::__anon2b3173070602(int, int, const std::string& stepMessage)
```

Лямбда AST · строки 1523–1532

```
1522 Захват лямбды — [&solveStepType]
1524 Если (stepMessage == "Scale Solve")
1525   Записывает в solveStepType значение ESolveStepType::ScaleSolve
1526 Иначе
1526   Если (stepMessage == "Face Solve")
1527     Записывает в solveStepType значение ESolveStepType::FaceSolve
1528   Иначе
1528     Если (stepMessage == "Refine Vertices")
1529       Записывает в solveStepType значение ESolveStepType::RefineVerticesSolve
1530     Иначе
1531       Записывает в solveStepType значение ESolveStepType::BodySolve
```

<a id="sym-496810"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1654 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> combinedBodyAndFaceVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

AST · строки 1654–1664

```
1656 Защищённый блок — try
1658   Возвращает m->ptr.GetMeasurements(combinedBodyAndFaceVertices, measurements, measurementNames)
1660   Обработчик исключения — catch (const std::exception& e)
1662     Вызывает TITAN_HANDLE_EXCEPTION("failure to get measurements: {}", e.what())
```

<a id="sym-496811"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1666 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> faceVertices,Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

AST · строки 1666–1677

```
1668 Защищённый блок — try
1670   Операция — TITAN_RESET_ERROR
1671   Возвращает m->ptr.GetMeasurements(faceVertices, bodyVertices, measurements, measurementNames)
1673   Обработчик исключения — catch (const std::exception& e)
1675     Вызывает TITAN_HANDLE_EXCEPTION("failure to get measurements: {}", e.what())
```

<a id="sym-496812"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1679 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumLOD0MeshVertices(int & OutNumMeshVertices,bool bInCombined) const
```

AST · строки 1679–1691

```
1681 Защищённый блок — try
1683   Операция — TITAN_RESET_ERROR
1684   Записывает в OutNumMeshVertices значение m->ptr.GetNumLOD0MeshVertices(bInCombined)
1685   Возвращает true
1687   Обработчик исключения — catch (const std::exception& e)
1689     Вызывает TITAN_HANDLE_EXCEPTION("failure to get number of body LOD0 mesh vertices: {}", e.what())
```

<a id="sym-496813"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1693 · function

```
av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetBodyToCombinedMapping(int lod) const
```

Возвращает результат m->ptr.GetBodyToCombinedMapping с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1693–1696

```
1695 Возвращает m->ptr.GetBodyToCombinedMapping(lod)
```

<a id="sym-496814"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1698 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMesh(int lod) const
```

Границы Ctags · строки 1698–1701

```
1700 Возвращает m->ptr->GetMesh(lod).Vertices()
```

<a id="sym-496815"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeshNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1703 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeshNormals(int lod) const
```

Границы Ctags · строки 1703–1706

```
1705 Возвращает m->ptr->GetMesh(lod).VertexNormals()
```

<a id="sym-496816"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1708 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetBindPose() const
```

Границы Ctags · строки 1708–1713

```
1710 Объявляет — av::ConstArrayView<float> view((const float*)m->ptr->GetJointBindMatrices().data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) * m->ptr->GetJointBindMatrices().size());
1712 Возвращает view
```

<a id="sym-496817"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetWorldPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1715 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetWorldPose() const
```

Границы Ctags · строки 1715–1720

```
1717 Объявляет — av::ConstArrayView<float> view((const float*)m->ptr->GetWorldMatrices().data(), sizeof(Eigen::Transform<float, 3, Eigen::Affine>) / sizeof(float) * m->ptr->GetWorldMatrices().size());
1719 Возвращает view
```

<a id="sym-496818"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1722 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeasurements() const
```

Возвращает результат m->ptr->GetNamedConstraintMeasurements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1722–1725

```
1724 Возвращает m->ptr->GetNamedConstraintMeasurements()
```

<a id="sym-496819"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1727 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetGuiControls() const
```

Границы Ctags · строки 1727–1731

```
1729 Объявляет — const Eigen::VectorXf& guiControls = m->ptr->GetGuiControls();
1730 Возвращает av::ConstArrayView<float>(guiControls.data(), guiControls.size())
```

<a id="sym-496820"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::AreGuiControlsZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1733 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::AreGuiControlsZero() const
```

Границы Ctags · строки 1733–1737

```
1735 Объявляет — const Eigen::VectorXf& guiControls = m->ptr->GetGuiControls();
1736 Возвращает guiControls.isZero()
```

<a id="sym-496821"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1739 · function

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetRawControls() const
```

Границы Ctags · строки 1739–1743

```
1741 Объявляет — const Eigen::VectorXf& rawControls = m->ptr->GetRawControls();
1742 Возвращает av::ConstArrayView<float>(rawControls.data(), rawControls.size())
```

<a id="sym-496822"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetCustomVertexInfluenceWeightsLOD0

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1745 · function

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetCustomVertexInfluenceWeightsLOD0(const SparseMatrix<float> & vertexInfluenceWeights)
```

Границы Ctags · строки 1745–1750

```
1747 Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*m->ptr);
1748 Вызывает newBodyShapeState->SetVertexInfluenceWeights(vertexInfluenceWeights)
1749 Записывает в m->ptr значение newBodyShapeState
```

<a id="sym-496823"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1752 · function

```
Eigen::Matrix3Xf TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourVertices(int ConstraintIndex) const
```

Возвращает результат m->ptr->GetContourVertices с аргументами ConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1752–1755

```
1754 Возвращает m->ptr->GetContourVertices(ConstraintIndex)
```

<a id="sym-496824"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourDebugVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1757 · function

```
Eigen::Matrix3Xf TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourDebugVertices(int ConstraintIndex) const
```

Возвращает результат m->ptr->GetContourDebugVertices с аргументами ConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1757–1760

```
1759 Возвращает m->ptr->GetContourDebugVertices(ConstraintIndex)
```

<a id="sym-496825"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintNum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1762 · function

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintNum() const
```

Возвращает результат m->ptr->GetConstraintNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1762–1765

```
1764 Возвращает m->ptr->GetConstraintNum()
```

<a id="sym-496826"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1767 · function

```
const std::string & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintName(int ConstraintIndex) const
```

Возвращает результат m->ptr->GetConstraintName с аргументами ConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1767–1770

```
1769 Возвращает m->ptr->GetConstraintName(ConstraintIndex)
```

<a id="sym-496827"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1772 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintTarget(int ConstraintIndex,float & OutTarget) const
```

Возвращает результат m->ptr->GetConstraintTarget с аргументами ConstraintIndex, OutTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1772–1775

```
1774 Возвращает m->ptr->GetConstraintTarget(ConstraintIndex, OutTarget)
```

<a id="sym-496828"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1777 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetConstraintTarget(int ConstraintIndex,float Target)
```

Границы Ctags · строки 1777–1793

```
1779 Защищённый блок — try
1781   Операция — TITAN_RESET_ERROR
1782   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*m->ptr);
1784   Вызывает newBodyShapeState->SetConstraintTarget(ConstraintIndex, Target)
1786   Записывает в m->ptr значение newBodyShapeState
1787   Возвращает true
1789   Обработчик исключения — catch (const std::exception& e)
1791     Вызывает TITAN_HANDLE_EXCEPTION("failure to set target constraint: {}", e.what())
```

<a id="sym-496829"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::RemoveConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1795 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::RemoveConstraintTarget(int ConstraintIndex)
```

Границы Ctags · строки 1795–1811

```
1797 Защищённый блок — try
1799   Операция — TITAN_RESET_ERROR
1800   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*m->ptr);
1802   Вызывает newBodyShapeState->RemoveConstraintTarget(ConstraintIndex)
1804   Записывает в m->ptr значение newBodyShapeState
1805   Возвращает true
1807   Обработчик исключения — catch (const std::exception& e)
1809     Вызывает TITAN_HANDLE_EXCEPTION("failure to remove target constraint: {}", e.what())
```

<a id="sym-496830"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1814 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetApplyFloorOffset(bool bFloorOffset)
```

Границы Ctags · строки 1814–1828

```
1816 Защищённый блок — try
1818   Операция — TITAN_RESET_ERROR
1819   Объявляет — auto newBodyShapeState = std::make_shared<BodyShapeEditor::State>(*m->ptr);
1820   Вызывает newBodyShapeState->SetApplyFloorOffset(bFloorOffset)
1821   Записывает в m->ptr значение newBodyShapeState
1822   Возвращает true
1824   Обработчик исключения — catch (const std::exception& e)
1826     Вызывает TITAN_HANDLE_EXCEPTION("failure to set target constraint: {}", e.what())
```

<a id="sym-496831"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1830 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetApplyFloorOffset() const
```

Возвращает результат m->ptr->GetApplyFloorOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1830–1833

```
1832 Возвращает m->ptr->GetApplyFloorOffset()
```

<a id="sym-496832"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1839 · function

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetEvaluatePose() const
```

Возвращает результат m->ptr->GetEvaluatePose без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1839–1842

```
1841 Возвращает m->ptr->GetEvaluatePose()
```

<a id="sym-496833"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1844 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFaceBlend() const
```

Возвращает результат m->ptr->GetFaceBlend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1844–1847

```
1846 Возвращает m->ptr->GetFaceBlend()
```

<a id="sym-496834"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1849 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetSeamBlend() const
```

Возвращает результат m->ptr->GetSeamBlend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1849–1852

```
1851 Возвращает m->ptr->GetSeamBlend()
```

<a id="sym-496835"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::VertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.cpp, строка 1854 · function

```
float TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::VertexDeltaScale() const
```

Возвращает результат m->ptr->VertexDeltaScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1854–1857

```
1856 Возвращает m->ptr->VertexDeltaScale()
```

<a id="sym-496836"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::~MetaHumanCreatorBodyAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 59 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::~MetaHumanCreatorBodyAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496730)

<a id="sym-496837"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 60 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI(MetaHumanCreatorBodyAPI &&)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496838"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 61 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI(const MetaHumanCreatorBodyAPI &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496839"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 62 · prototype

```
MetaHumanCreatorBodyAPI & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::operator =(MetaHumanCreatorBodyAPI &&)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496840"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 63 · prototype

```
MetaHumanCreatorBodyAPI & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::operator =(const MetaHumanCreatorBodyAPI &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496841"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateMHCBodyApi

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 65 · prototype

```
std::shared_ptr<MetaHumanCreatorBodyAPI> TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateMHCBodyApi(const dna::Reader * PCABodyModel,dna::Reader * InCombinedBodyArchetypeDnaReader,const std::string & RBFModelPath,const std::string & SkinModelPath,const std::string & CombinedSkinningWeightGenerationConfigPath,const std::string & CombinedLodGenerationConfigPath={},const std::string & PhysicsBodiesConfigPath={},const std::string & BodyMasksPath={},const std::string & RegionLandmarksPath={},const std::string & PipelinePresetsPath={},std::shared_ptr<TITAN_NAMESPACE::PatchBlendModel<float>> FacePatchBlendModel=nullptr,std::shared_ptr<TITAN_NAMESPACE::MeshLandmarks<float>> FaceTrackingLandmarks=nullptr,int numThreads=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-496842"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 79 · prototype

```
void TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0497.md#sym-496735)

<a id="sym-496843"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 80 · prototype

```
int TITAN_API TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumThreads() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496736)

<a id="sym-496844"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 82 · prototype

```
TITAN_API std::shared_ptr<State> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496845"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 84 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertex(int lod,const float * InVertices,int DNAVertexIndex,float OutVertexXYZ[3]) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496741)

<a id="sym-496846"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 86 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Evaluate(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496750)

<a id="sym-496847"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateConstraintRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 87 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateConstraintRange(const State & state,av::ArrayView<float> MinValues,av::ArrayView<float> MaxValues,bool bScaleWithHeight=false) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496751)

<a id="sym-496848"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 88 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::StateToDna(const State & State,dna::Writer * InOutDnaWriter,bool combinedBodyAndFace=false,bool usePosedJoints=false) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496752)

<a id="sym-496849"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::DumpState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 90 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::DumpState(const State & State,trio::BoundedIOStream * Stream) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496753)

<a id="sym-496850"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RestoreState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 91 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RestoreState(trio::BoundedIOStream * Stream,std::shared_ptr<State> OutState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496851"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AddLegacyBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 94 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AddLegacyBody(const dna::Reader * LegacyBody,const av::StringView & LegacyBodyName)
```

[Разбор связанной реализации](symbols-0497.md#sym-496737)

Комментарий исходника

```
! Add Legacy body - dna needs to contine the combined body/face model
```

<a id="sym-496852"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLegacyBodies

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 97 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLegacyBodies() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496755)

Комментарий исходника

```
! @returns the number of legacy bodies
```

<a id="sym-496853"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::LegacyBodyName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 100 · prototype

```
TITAN_API const std::string & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::LegacyBodyName(int LegacyBodyIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496777)

Комментарий исходника

```
! @returns the name of legacy body @p LegacyBodyIndex
```

<a id="sym-496854"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectLegacyBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 103 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectLegacyBody(State & State,int LegacyBodyIndex,bool Fit=false) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496778)

Комментарий исходника

```
! Update @p State using legacy body at index @p LegacyBodyIndex
```

<a id="sym-496855"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 106 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumLODs() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496756)

Комментарий исходника

```
! @returns the number of LODs supported by the API
```

<a id="sym-496856"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 109 · prototype

```
av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetTriangles(int lod) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496757)

Комментарий исходника

```
! @returns the triangle indices of LODs supported by the API
```

<a id="sym-496857"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPresetBodies

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 112 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPresetBodies() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496779)

Комментарий исходника

```
! @returns the number of preset bodies
```

<a id="sym-496858"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPresetNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 115 · prototype

```
TITAN_API const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPresetNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496780)

Комментарий исходника

```
! @returns all preset names
```

<a id="sym-496859"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PresetBodyName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 118 · prototype

```
TITAN_API const std::string & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PresetBodyName(int PresetBodyIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496781)

Комментарий исходника

```
! @returns the name of preset body @p PresetBodyIndex
```

<a id="sym-496860"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectPresetBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 121 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectPresetBody(State & State,int PresetBodyIndex) const
```

Комментарий исходника

```
! Update @p State using preset body at index @p PresetBodyIndex
```

<a id="sym-496861"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 124 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetVertexInfluenceWeights(const State & State,std::vector<TITAN_NAMESPACE::SparseMatrix<float>> & vertexInfluenceWeights) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496749)

Комментарий исходника

```
! Calculates the combined body vertex influence weights for the supplied body state at each lod; the body must have a pca skinning model
```

<a id="sym-496862"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPhysicsBodyVolumes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 127 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumPhysicsBodyVolumes(const::std::string & JointName) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496758)

Комментарий исходника

```
! @returns the numbers of physics body volumes
```

<a id="sym-496863"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPhysicsBodyBoundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 130 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetPhysicsBodyBoundingBox(const State & State,const::std::string & JointName,int BodyVolumeIndex,Eigen::Vector3f & OutCenter,Eigen::Vector3f & OutExtents) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496759)

Комментарий исходника

```
! Calculates the physics bounding box for the joint and volume index
```

<a id="sym-496864"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 132 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumJoints() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496761)

<a id="sym-496865"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 133 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform(const State & State,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496762)

<a id="sym-496866"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 134 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNeutralJointTransform(const std::vector<Eigen::Transform<float,3,Eigen::Affine>> & BindPoseMatrices,std::uint16_t JointIndex,Eigen::Vector3f & OutJointTranslation,Eigen::Vector3f & OutJointRotation) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496763)

<a id="sym-496867"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointsTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 136 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointsTranslations(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InJoints) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496764)

<a id="sym-496868"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 138 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralJointRotations(State & State,av::ConstArrayView<float> inJointRotations) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496765)

<a id="sym-496869"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 140 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetGuiControls(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496766)

<a id="sym-496870"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 146 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetGuiControls(State & State,av::ConstArrayView<float> guiControls) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496767)

Комментарий исходника

```
! Overwrite the full GUI-control vector on the state and re-evaluate.
! Caller must pass exactly GetGuiControlNames().size() values; existing
! values are replaced wholesale. Mirrors ResetGuiControls but lets the
! caller specify the pose (e.g. for tests that need to set
! pose_rigid_root.t* / pose_rigid_pelvis.r* before evaluation).
```

<a id="sym-496871"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 147 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetScale(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496768)

<a id="sym-496872"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 148 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateEvaluatePose(State & State,bool bEvaluatePose) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496769)

<a id="sym-496873"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 149 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::UpdateApplyFloorOffset(State & State,bool bApplyFloorOffset) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496770)

<a id="sym-496874"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 151 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetNeutralMesh(State & State,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> inMesh) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496771)

<a id="sym-496875"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RigidAttachmentToBind

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 161 · prototype

```
TITAN_API Eigen::Matrix3Xf TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RigidAttachmentToBind(const State & state,const std::string & jointName,const Eigen::Ref<const Eigen::Matrix3Xf> & posedVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496772)

Комментарий исходника

```
! Move `posedVertices` from the state's current pose frame back to the
! state's shape-adjusted bind frame, treating them as a rigid attachment
! to the joint named `jointName` (typically "head" for face attachments
! like eyes / teeth). Thin wrapper around
! `BodyShapeEditor::RigidAttachmentToBind` that pulls the BSE + BSE
! state from the PImpl, so callers don't need direct access to the
! underlying editor. Returns an empty matrix when `jointName` can't be
! resolved or the state's joint matrices aren't populated.
```

<a id="sym-496876"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CoreJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 166 · prototype

```
TITAN_API av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CoreJoints() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496773)

<a id="sym-496877"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::HelperJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 167 · prototype

```
TITAN_API av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::HelperJoints() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496774)

<a id="sym-496878"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FixJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 170 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FixJoints(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496775)

Комментарий исходника

```
Sets neutral joint translation based on vertex positions
```

<a id="sym-496879"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::VolumetricallyFitHandAndFeetJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 172 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::VolumetricallyFitHandAndFeetJoints(State & state) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496776)

<a id="sym-496880"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 175 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::NumGizmos() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496782)

Комментарий исходника

```
! @returns all number of gizmos used for region blending
```

<a id="sym-496881"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 178 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::EvaluateGizmos(const State & State,float * OutGizmos) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496783)

Комментарий исходника

```
! Gets the positions of the gizmos used for region blending
```

<a id="sym-496882"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 181 · prototype

```
TITAN_API const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRegionNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496784)

Комментарий исходника

```
! @returns all region names
```

<a id="sym-496883"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetGuiControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 184 · prototype

```
TITAN_API const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetGuiControlNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496785)

Комментарий исходника

```
! @returns all gui control names
```

<a id="sym-496884"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 187 · prototype

```
TITAN_API const std::vector<std::string> & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetRawControlNames() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496786)

Комментарий исходника

```
! @returns all raw control names
```

<a id="sym-496885"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Blend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 193 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::Blend(State & state,int RegionIndex,const std::vector<std::pair<float,const State * >> & States,BodyAttribute Type) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496789)

Комментарий исходника

```
Blend region @p RegionIndex (all regions if -1) to @p States.
@p Type defines whether skeleton, shaping, or both are blended.
```

<a id="sym-496886"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 195 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectPreset(State & state,int RegionIndex,const std::string & PresetName,BodyAttribute Type) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496787)

<a id="sym-496887"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BlendPresets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 197 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BlendPresets(State & state,int RegionIndex,const std::vector<std::pair<float,std::string>> & alphaAndPresetNames,BodyAttribute Type) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496788)

<a id="sym-496888"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 199 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetVertexDeltaScale(State & state,float VertexDeltaScale) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496790)

<a id="sym-496889"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 200 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearVertexDeltas(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496791)

<a id="sym-496890"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearJointDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 201 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ClearJointDeltas(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496794)

<a id="sym-496891"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 205 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFaceBlend(State & state,float faceBlend) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496792)

Комментарий исходника

```
! Blend the face PCA into the body mesh — 0 keeps the body face,
! 1 fully replaces it with the MHC face state's face. Re-evaluates.
```

<a id="sym-496892"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 208 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetSeamBlend(State & state,float seamBlend) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496793)

Комментарий исходника

```
! Blend the body-seam delta (smooth seam between head and body) — 0
! disables, 1 fully applies. Effective only when faceBlend > 0.
```

<a id="sym-496893"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AdaptNeckSeam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 218 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AdaptNeckSeam(State & State,const AdaptNeckSeamParams & Params) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496795)

<a id="sym-496894"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetNeckSeam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 219 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetNeckSeam(State & State) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496796)

<a id="sym-496895"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildCombinedSolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 240 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildCombinedSolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<TITAN_NAMESPACE::LandmarkConstraints2D<float>> & landmarkConstraints2D,TITAN_NAMESPACE::BodyShapeEditorTarget & outSolveTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-496896"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadOnlySolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 247 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadOnlySolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<TITAN_NAMESPACE::LandmarkConstraints2D<float>> & landmarkConstraints2D,TITAN_NAMESPACE::BodyShapeEditorTarget & outSolveTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-496897"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildBodyOnlySolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 254 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildBodyOnlySolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> vertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> triangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<TITAN_NAMESPACE::LandmarkConstraints2D<float>> & landmarkConstraints2D,TITAN_NAMESPACE::BodyShapeEditorTarget & outSolveTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-496898"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadAndBodySolveTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 261 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::BuildHeadAndBodySolveTarget(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> headVertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> headTriangleIndices,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyVertices,const Eigen::Ref<const Eigen::Matrix<int,3,-1>> bodyTriangleIndices,const std::vector<std::pair<int,Eigen::Vector3f>> & keyPointCorrespondences,const std::shared_ptr<TITAN_NAMESPACE::LandmarkConstraints2D<float>> & landmarkConstraints2D,TITAN_NAMESPACE::BodyShapeEditorTarget & outSolveTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-496899"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateLandmarkConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 270 · prototype

```
TITAN_API std::shared_ptr<TITAN_NAMESPACE::LandmarkConstraints2D<float>> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::CreateLandmarkConstraints(const std::map<std::string,FaceTrackingLandmarkData> & faceLandmarks,const TITAN_NAMESPACE::MetaShapeCamera<float> & camera) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496900"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 274 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget(State & state,const FitToTargetOptions & options,const Eigen::Ref<const Eigen::Matrix<float,3,-1>> InVertices,av::ConstArrayView<float> jointRotations={},IterationFunc iterationFunc={}) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496797)

<a id="sym-496901"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 278 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToTarget(State & state,const FitToTargetOptions & options,const dna::Reader * InDnaReader) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496799)

<a id="sym-496902"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToArbitraryTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 282 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitToArbitraryTarget(State & state,const ArbitraryFitSolveOptions & options,const TITAN_NAMESPACE::BodyShapeEditorTarget & solveTarget,IterationFunc iterationFunc={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496903"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AlignToTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 287 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AlignToTargetMesh(State & state,const TITAN_NAMESPACE::BodyShapeEditorTarget & solveTarget) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496904"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitFaceToArbitraryTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 290 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::FitFaceToArbitraryTarget(State & state,const ArbitraryFitSolveOptions & options,const TITAN_NAMESPACE::BodyShapeEditorTarget & solveTarget,IterationFunc iterationFunc={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496905"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RefineVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 295 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::RefineVertices(State & state,const TITAN_NAMESPACE::BodySolveConfiguration & options,const TITAN_NAMESPACE::BodyShapeEditorTarget & solveTarget,const std::string & overrideVertexMaskName="") const
```

Реализация для этой записи пока не установлена.

<a id="sym-496906"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 300 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::PipelineFitToArbitraryTarget(State & state,const std::string & pipelineName,const ArbitraryFitSolveOptions & options,const TITAN_NAMESPACE::BodyShapeEditorTarget & solveTarget,IterationFunc iterationFunc={}) const
```

Реализация для этой записи пока не установлена.

<a id="sym-496907"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 307 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> combinedBodyAndFaceVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496810)

Комментарий исходника

```
! Calculate measurements on the combined body vertices
```

<a id="sym-496908"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 310 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetMeasurements(Eigen::Ref<const Eigen::Matrix<float,3,-1>> faceVertices,Eigen::Ref<const Eigen::Matrix<float,3,-1>> bodyVertices,Eigen::VectorXf & measurements,std::vector<std::string> & measurementNames) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496811)

Комментарий исходника

```
! Calculate measurements on the body and face vertices
```

<a id="sym-496909"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 313 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetNumLOD0MeshVertices(int & OutNumMeshVertices,bool bInCombined) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496812)

Комментарий исходника

```
! Get the number of mesh vertices for LOD 0, either for the standalone body, or the combined body
```

<a id="sym-496910"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 315 · prototype

```
TITAN_API av::ConstArrayView<int> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetBodyToCombinedMapping(int lod) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496813)

<a id="sym-496911"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 317 · prototype

```
TITAN_API int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SelectVertex(const State & State,const Eigen::Vector3f & Origin,const Eigen::Vector3f & Direction,Eigen::Vector3f & OutVertex,Eigen::Vector3f & OutNormal) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496742)

<a id="sym-496912"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 319 · prototype

```
TITAN_API void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModel(std::shared_ptr<TITAN_NAMESPACE::PatchBlendModel<float>> facePatchModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-496913"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 320 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::SetFacePatchBlendModelParameters(State & state,const Eigen::VectorXf & parameters) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496744)

<a id="sym-496914"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetFacePatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 321 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::ResetFacePatchBlendModel(State & state) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496747)

<a id="sym-496915"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AreFacePatchBlendModelParametersDefault

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 322 · prototype

```
TITAN_API bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::AreFacePatchBlendModelParametersDefault(const State & state) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496746)

<a id="sym-496916"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetDefaultKeypoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 330 · prototype

```
TITAN_API std::vector<Keypoint> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::GetDefaultKeypoints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496917"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 333 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::MetaHumanCreatorBodyAPI()
```

[Разбор связанной реализации](symbols-0497.md#sym-496729)

<a id="sym-496918"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 342 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::~State()
```

[Разбор связанной реализации](symbols-0497.md#sym-496732)

<a id="sym-496919"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 343 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State(State &&)
```

Явное объявление · строки 343–343

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496920"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 344 · prototype

```
State & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::operator =(State &&)
```

Явное объявление · строки 344–344

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496921"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 345 · prototype

```
State & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::operator =(const State &)
```

Явное объявление · строки 345–345

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496922"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 347 · prototype

```
std::shared_ptr<State> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496923"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 349 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::Reset()
```

[Разбор связанной реализации](symbols-0497.md#sym-496740)

<a id="sym-496924"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 351 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMesh(int lod) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496814)

<a id="sym-496925"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeshNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 352 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeshNormals(int lod) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496815)

<a id="sym-496926"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 353 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetBindPose() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496816)

<a id="sym-496927"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetWorldPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 354 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetWorldPose() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496817)

<a id="sym-496928"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 355 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetMeasurements() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496818)

<a id="sym-496929"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 356 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetGuiControls() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496819)

<a id="sym-496930"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::AreGuiControlsZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 357 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::AreGuiControlsZero() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496820)

<a id="sym-496931"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFacePatchBlendModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 358 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFacePatchBlendModelParameters(Eigen::VectorXf & OutParameters) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496745)

<a id="sym-496932"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 359 · prototype

```
av::ConstArrayView<float> TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetRawControls() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496821)

<a id="sym-496933"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetCustomVertexInfluenceWeightsLOD0

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 361 · prototype

```
void TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetCustomVertexInfluenceWeightsLOD0(const TITAN_NAMESPACE::SparseMatrix<float> & vertexInfluenceWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-496934"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 363 · prototype

```
Eigen::Matrix3Xf TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourVertices(int ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496823)

<a id="sym-496935"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourDebugVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 364 · prototype

```
Eigen::Matrix3Xf TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetContourDebugVertices(int ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496824)

<a id="sym-496936"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintNum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 366 · prototype

```
int TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintNum() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496825)

<a id="sym-496937"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 367 · prototype

```
const std::string & TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintName(int ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496826)

<a id="sym-496938"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 368 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetConstraintTarget(int ConstraintIndex,float & OutTarget) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496827)

<a id="sym-496939"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 369 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetConstraintTarget(int ConstraintIndex,float Target)
```

[Разбор связанной реализации](symbols-0497.md#sym-496828)

<a id="sym-496940"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::RemoveConstraintTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 370 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::RemoveConstraintTarget(int ConstraintIndex)
```

[Разбор связанной реализации](symbols-0497.md#sym-496829)

<a id="sym-496941"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 372 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::SetApplyFloorOffset(bool floorOffset)
```

[Разбор связанной реализации](symbols-0497.md#sym-496830)

<a id="sym-496942"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 373 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetApplyFloorOffset() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496831)

<a id="sym-496943"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 378 · prototype

```
bool TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetEvaluatePose() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496832)

Комментарий исходника

```
Use MetaHumanCreatorBodyAPI::UpdateEvaluatePose(state, value) — the
toggle re-derives VertexDeltas to preserve the mesh and needs the
owning API instance.
```

<a id="sym-496944"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFaceBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 380 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetFaceBlend() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496833)

<a id="sym-496945"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetSeamBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 381 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::GetSeamBlend() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496834)

<a id="sym-496946"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::VertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 383 · prototype

```
float TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::VertexDeltaScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496835)

<a id="sym-496947"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 386 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State()
```

[Разбор связанной реализации](symbols-0497.md#sym-496731)

<a id="sym-496948"></a>

## TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/api/MetaHumanCreatorBodyAPI.h, строка 387 · prototype

```
TITAN_API_NAMESPACE::MetaHumanCreatorBodyAPI::State::State(const State &)
```

[Разбор связанной реализации](symbols-0497.md#sym-496733)

<a id="sym-496949"></a>

## BodyJointEstimator::BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 18 · prototype

```
BodyJointEstimator::BodyJointEstimator()
```

[Разбор связанной реализации](symbols-0498.md#sym-497163)

<a id="sym-496950"></a>

## BodyJointEstimator::~BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 19 · prototype

```
BodyJointEstimator::~BodyJointEstimator()
```

[Разбор связанной реализации](symbols-0498.md#sym-497162)

<a id="sym-496951"></a>

## BodyJointEstimator::BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 20 · prototype

```
BodyJointEstimator::BodyJointEstimator(const BodyJointEstimator & other)
```

[Разбор связанной реализации](symbols-0498.md#sym-497160)

<a id="sym-496952"></a>

## BodyJointEstimator::BodyJointEstimator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 21 · prototype

```
BodyJointEstimator::BodyJointEstimator(BodyJointEstimator && other)
```

[Разбор связанной реализации](symbols-0498.md#sym-497158)

<a id="sym-496953"></a>

## BodyJointEstimator::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 22 · prototype

```
BodyJointEstimator & BodyJointEstimator::operator =(const BodyJointEstimator & other)
```

[Разбор связанной реализации](symbols-0498.md#sym-497161)

<a id="sym-496954"></a>

## BodyJointEstimator::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 23 · prototype

```
BodyJointEstimator & BodyJointEstimator::operator =(BodyJointEstimator && other)
```

[Разбор связанной реализации](symbols-0498.md#sym-497159)

<a id="sym-496955"></a>

## BodyJointEstimator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 25 · prototype

```
void BodyJointEstimator::Init(const std::string & json)
```

[Разбор связанной реализации](symbols-0498.md#sym-497169)

<a id="sym-496956"></a>

## BodyJointEstimator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 26 · prototype

```
void BodyJointEstimator::Init(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0498.md#sym-497170)

<a id="sym-496957"></a>

## BodyJointEstimator::SurfaceJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 28 · prototype

```
const std::vector<int> & BodyJointEstimator::SurfaceJoints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497164)

<a id="sym-496958"></a>

## BodyJointEstimator::CoreJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 29 · prototype

```
const std::vector<int> & BodyJointEstimator::CoreJoints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497165)

<a id="sym-496959"></a>

## BodyJointEstimator::DependentJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 30 · prototype

```
const std::vector<int> & BodyJointEstimator::DependentJoints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497166)

<a id="sym-496960"></a>

## BodyJointEstimator::VertexJointMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 31 · prototype

```
const SparseMatrix<float> & BodyJointEstimator::VertexJointMatrix() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497167)

<a id="sym-496961"></a>

## BodyJointEstimator::JointJointMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 32 · prototype

```
const SparseMatrix<float> & BodyJointEstimator::JointJointMatrix() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497168)

<a id="sym-496962"></a>

## BodyJointEstimator::EstimateJointWorldTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 34 · prototype

```
Eigen::Matrix<float,3,-1> BodyJointEstimator::EstimateJointWorldTranslations(const Eigen::Ref<const Eigen::Matrix<float,3,-1>> & vertices) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497171)

<a id="sym-496963"></a>

## BodyJointEstimator::FixJointOrients

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyJointEstimator.h, строка 35 · prototype

```
void BodyJointEstimator::FixJointOrients(const BodyGeometry<float> & archetypeJoints,std::vector<Eigen::Transform<float,3,Eigen::Affine>> & targetJoints,const Eigen::Matrix3Xf & vertices) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497172)

<a id="sym-496964"></a>

## BodyMeasurement::FromJSON

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 29 · prototype

```
std::vector<BodyMeasurement> BodyMeasurement::FromJSON(const JsonElement & json,const Eigen::Matrix3Xf & baseVertices)
```

[Разбор связанной реализации](symbols-0498.md#sym-497176)

<a id="sym-496965"></a>

## BodyMeasurement::GetBodyMeasurements

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 33 · prototype

```
Eigen::VectorXf BodyMeasurement::GetBodyMeasurements(const std::vector<BodyMeasurement> & measurements,const Eigen::Matrix<float,3,-1> & mesh,const Eigen::VectorXf & RawControls)
```

[Разбор связанной реализации](symbols-0498.md#sym-497177)

<a id="sym-496966"></a>

## BodyMeasurement::UpdateBodyMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 38 · prototype

```
void BodyMeasurement::UpdateBodyMeasurementPoints(std::vector<BodyMeasurement> & measurements,const Eigen::Matrix<float,3,-1> & vertices,const Eigen::Matrix<float,3,-1> & vertexNormals,const HalfEdgeMesh<float> & heTopology,TaskThreadPool * threadPool,bool debug=false)
```

[Разбор связанной реализации](symbols-0498.md#sym-497179)

Комментарий исходника

```
! Update all measurement points (note that it is the callers responsibility to ensure that meshTools has been prepared with the right topology and half edge data structure
```

<a id="sym-496967"></a>

## BodyMeasurement::CreateSemanticMeasurement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 45 · prototype

```
BodyMeasurement BodyMeasurement::CreateSemanticMeasurement(const std::string & name,const Eigen::VectorXf & weights)
```

Реализация для этой записи пока не установлена.

<a id="sym-496968"></a>

## BodyMeasurement::UpdateVisualizationMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 47 · prototype

```
void BodyMeasurement::UpdateVisualizationMeasurementPoints(const Eigen::Matrix3Xf & vertices,int resampling)
```

[Разбор связанной реализации](symbols-0498.md#sym-497181)

<a id="sym-496969"></a>

## BodyMeasurement::GetMeasurementPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 49 · prototype

```
Eigen::Matrix3Xf BodyMeasurement::GetMeasurementPoints() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497183)

<a id="sym-496970"></a>

## BodyMeasurement::GetMeasurementDebugPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 50 · prototype

```
Eigen::Matrix3Xf BodyMeasurement::GetMeasurementDebugPoints(const Eigen::Matrix3Xf & vertices) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497178)

<a id="sym-496971"></a>

## BodyMeasurement::GetAlias

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 51 · function

```
std::string BodyMeasurement::GetAlias(const std::string & name)
```

AST · строки 51–65

```
53 Объявляет — const std::array<std::array<std::string,2>,1> nameAliases{ { // Last name is active one {"Bust", "Chest"} } };
58 Перебор — for (const auto& group : nameAliases)
60   Если (std::find(group.begin(), group.end(), name) != group.end())
61     Возвращает group.back()
64 Возвращает name
```

<a id="sym-496972"></a>

## BodyMeasurement::GetType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 67 · function

```
type_t BodyMeasurement::GetType() const
```

AST · строки 67–67

```
67 Возвращает m_type
```

<a id="sym-496973"></a>

## BodyMeasurement::GetName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 68 · function

```
const std::string & BodyMeasurement::GetName() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_name
```

<a id="sym-496974"></a>

## BodyMeasurement::GetVertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 69 · function

```
const std::vector<int> & BodyMeasurement::GetVertexIDs() const
```

Границы Ctags · строки 69–69

```
69 Возвращает m_vertexIDs
```

<a id="sym-496975"></a>

## BodyMeasurement::GetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 70 · function

```
const Eigen::VectorXf & BodyMeasurement::GetWeights() const
```

Границы Ctags · строки 70–70

```
70 Возвращает m_weights
```

<a id="sym-496976"></a>

## BodyMeasurement::GetNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 71 · function

```
const Eigen::Vector3f & BodyMeasurement::GetNormal() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_normal
```

<a id="sym-496977"></a>

## BodyMeasurement::GetFixedMaxInput

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 72 · function

```
float BodyMeasurement::GetFixedMaxInput() const
```

AST · строки 72–72

```
72 Возвращает maxInputValue
```

<a id="sym-496978"></a>

## BodyMeasurement::GetFixedMinInput

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 73 · function

```
float BodyMeasurement::GetFixedMinInput() const
```

AST · строки 73–73

```
73 Возвращает minInputValue
```

<a id="sym-496979"></a>

## BodyMeasurement::GetVariableMaxInput

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 74 · function

```
std::pair<float,float> BodyMeasurement::GetVariableMaxInput() const
```

AST · строки 74–74

```
74 Возвращает variableMaxInputValues
```

<a id="sym-496980"></a>

## BodyMeasurement::GetVariableMinInput

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 75 · function

```
std::pair<float,float> BodyMeasurement::GetVariableMinInput() const
```

AST · строки 75–75

```
75 Возвращает variableMinInputValues
```

<a id="sym-496981"></a>

## BodyMeasurement::GetBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyMeasurement.h, строка 76 · function

```
const std::vector<BarycentricCoordinates<float>> & BodyMeasurement::GetBarycentricCoordinates() const
```

Границы Ctags · строки 76–76

```
76 Возвращает m_barycentricCoordinates
```

<a id="sym-496982"></a>

## BodyShapeEditor::~BodyShapeEditor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 66 · prototype

```
BodyShapeEditor::~BodyShapeEditor()
```

[Разбор связанной реализации](symbols-0498.md#sym-497275)

<a id="sym-496983"></a>

## BodyShapeEditor::BodyShapeEditor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 67 · prototype

```
BodyShapeEditor::BodyShapeEditor()
```

[Разбор связанной реализации](symbols-0498.md#sym-497276)

<a id="sym-496984"></a>

## BodyShapeEditor::BodyShapeEditor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 69 · prototype

```
BodyShapeEditor::BodyShapeEditor(const BodyShapeEditor & other)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496985"></a>

## BodyShapeEditor::BodyShapeEditor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 70 · prototype

```
BodyShapeEditor::BodyShapeEditor(BodyShapeEditor && other)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-496986"></a>

## BodyShapeEditor::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 71 · prototype

```
BodyShapeEditor & BodyShapeEditor::operator =(const BodyShapeEditor & other)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496987"></a>

## BodyShapeEditor::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 72 · prototype

```
BodyShapeEditor & BodyShapeEditor::operator =(BodyShapeEditor && other)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-496988"></a>

## BodyShapeEditor::SetThreadPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 74 · prototype

```
void BodyShapeEditor::SetThreadPool(const std::shared_ptr<TaskThreadPool> & threadPool)
```

[Разбор связанной реализации](symbols-0498.md#sym-497286)

<a id="sym-496989"></a>

## BodyShapeEditor::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 76 · prototype

```
void BodyShapeEditor::Init(const dna::Reader * reader,trio::BoundedIOStream * rbfModelStream,trio::BoundedIOStream * skinModelStream,dna::Reader * InCombinedBodyArchetypeDnaReader,const std::vector<std::map<std::string,std::map<std::string,float>>> & JointSkinningWeightLodPropagationMap,const std::vector<int> & maxSkinWeightsPerVertexForEachLod={ 12, 8, 8, 4},std::shared_ptr<const LodGeneration<float>> combinedLodGenerationData=nullptr)
```

[Разбор связанной реализации](symbols-0498.md#sym-497354)

<a id="sym-496990"></a>

## BodyShapeEditor::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 83 · prototype

```
void BodyShapeEditor::Init(std::shared_ptr<BodyLogic<float>> BodyLogic,std::shared_ptr<BodyGeometry<float>> CombinedBodyArchetypeGeometry,std::shared_ptr<RigLogic<float>> CombinedBodyRigLogic,std::shared_ptr<BodyGeometry<float>> BodyGeometry,av::ConstArrayView<BodyMeasurement> contours,const std::vector<std::map<std::string,std::map<std::string,float>>> & JointSkinningWeightLodPropagationMap,const std::vector<int> & maxSkinWeightsPerVertexForEachLod={ 12, 8, 8, 4 },std::shared_ptr<const LodGeneration<float>> combinedLodGenerationData=nullptr,const std::map<std::string,VertexWeights<float>> & partWeights={})
```

[Разбор связанной реализации](symbols-0498.md#sym-497344)

<a id="sym-496991"></a>

## BodyShapeEditor::SetFittingVertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 93 · prototype

```
void BodyShapeEditor::SetFittingVertexIDs(const std::vector<int> & vertexIds)
```

[Разбор связанной реализации](symbols-0498.md#sym-497355)

<a id="sym-496992"></a>

## BodyShapeEditor::SetNeckSeamVertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 95 · prototype

```
void BodyShapeEditor::SetNeckSeamVertexIDs(const std::vector<std::vector<int>> & vertexIds)
```

[Разбор связанной реализации](symbols-0498.md#sym-497356)

<a id="sym-496993"></a>

## BodyShapeEditor::SetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 97 · prototype

```
void BodyShapeEditor::SetBodyToCombinedMapping(int lod,const std::vector<int> & bodyToCombinedMapping)
```

[Разбор связанной реализации](symbols-0498.md#sym-497357)

<a id="sym-496994"></a>

## BodyShapeEditor::GetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 99 · prototype

```
const std::vector<int> & BodyShapeEditor::GetBodyToCombinedMapping(int lod=0) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497358)

<a id="sym-496995"></a>

## BodyShapeEditor::NumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 101 · prototype

```
int BodyShapeEditor::NumLODs() const
```

[Разбор связанной реализации](symbols-0498.md#sym-497300)

<a id="sym-496996"></a>

## BodyShapeEditor::EvaluateConstraintRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 103 · prototype

```
void BodyShapeEditor::EvaluateConstraintRange(const State & state,av::ArrayView<float> MinValues,av::ArrayView<float> MaxValues,bool bScaleWithHeight) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497362)

<a id="sym-496997"></a>

## BodyShapeEditor::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 105 · prototype

```
std::shared_ptr<State> BodyShapeEditor::CreateState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-496998"></a>

## BodyShapeEditor::EvaluateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 128 · prototype

```
void BodyShapeEditor::EvaluateState(State & State) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497296)

Комментарий исходника

```
! Evaluate the state and update the meshes. Convenience wrapper that
! reads both axes off State (CalcStrategy::Auto routes via
! State::EvaluatePose; applyPose is taken directly from
! State::EvaluatePose).
```

<a id="sym-496999"></a>

## BodyShapeEditor::EvaluateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 136 · prototype

```
void BodyShapeEditor::EvaluateState(State & State,CalcStrategy strategy,bool isEvaluatingPose) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497297)

Комментарий исходника

```
! Explicit form — caller chooses both axes independently of the
! State's flag. `isEvaluatingPose` drives whether pose values are
! applied (RBF correctives, pose-driver shape controls, root/pelvis
! math); `strategy` selects the shape evaluator (linear approximation
! vs full skeletal). Auto pairs the path with isEvaluatingPose to
! preserve legacy behavior.
```

<a id="sym-497000"></a>

## BodyShapeEditor::SetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/bodyshapeeditor/include/bodyshapeeditor/BodyShapeEditor.h, строка 144 · prototype

```
void BodyShapeEditor::SetEvaluatePose(State & State,bool evaluatePose) const
```

[Разбор связанной реализации](symbols-0498.md#sym-497298)

Комментарий исходника

```
! Flip the state's EvaluatePose flag while preserving the visible
! mesh. Captures the current mesh under the OLD flag, flips the flag
! on the state, then re-derives VertexDeltas (via SetNeutralMesh) so
! the NEXT EvaluateState — under the new flag — reproduces the same
! vertices. Use this instead of State::SetEvaluatePose when you don't
! want the linear-vs-skeletal cross-term drift to surface on toggle.
```

