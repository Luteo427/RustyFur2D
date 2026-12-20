# Записи 482001–483000

[По модулям](README.md) · [Предыдущий том](symbols-0482.md) · [Следующий том](symbols-0484.md)

<a id="sym-482001"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialCameraIntrinsics

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 212 · function

```
void UMetaHumanDepthMeshComponent::UpdateMaterialCameraIntrinsics()
```

AST · строки 212–249

```
214 Если (CameraCalibration)
216   Объявляет — TArray<FCameraCalibration> Calibrations;
217   Объявляет — TArray<TPair<FString, FString>> StereoPairs;
218   Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoPairs)
220   Объявляет — const FCameraCalibration* DepthCalibration = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Depth; });
225   Если (!DepthCalibration)
227     Завершает вызов без значения
231   Объявляет — FMatrix DepthCameraIntrinsic = FMatrix::Identity;
232   Записывает в DepthCameraIntrinsic.M[0][0] значение DepthCalibration->FocalLength.X
233   Записывает в DepthCameraIntrinsic.M[1][1] значение DepthCalibration->FocalLength.Y
234   Записывает в DepthCameraIntrinsic.M[0][2] значение DepthCalibration->PrincipalPoint.X
235   Записывает в DepthCameraIntrinsic.M[1][2] значение DepthCalibration->PrincipalPoint.Y
237   Объявляет — const FMatrix InverseDepthCameraIntrinsic = DepthCameraIntrinsic.Inverse();
239   Если (UMaterialInstanceDynamic* DepthMaterial = Cast<UMaterialInstanceDynamic>(GetMaterial(0)))
241     Вызывает DepthMaterial->SetScalarParameterValue(FName("InvFocal"), InverseDepthCameraIntrinsic.M[0][0])
242     Вызывает DepthMaterial->SetScalarParameterValue(FName("InvX"), InverseDepthCameraIntrinsic.M[0][2])
243     Вызывает DepthMaterial->SetScalarParameterValue(FName("InvY"), InverseDepthCameraIntrinsic.M[1][2])
246   Вызывает SetSize(DepthCalibration->ImageSize.X, DepthCalibration->ImageSize.Y)
247   Вызывает SetDepthPlaneTransform(true)
```

<a id="sym-482002"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialCameraIntrinsics::__anon5b4ad3ea0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 221 · function

```
UMetaHumanDepthMeshComponent::UpdateMaterialCameraIntrinsics::__anon5b4ad3ea0202(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает InCalibration.CameraType == FCameraCalibration::Depth
```

<a id="sym-482003"></a>

## UMetaHumanFootageComponent::UMetaHumanFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 23 · function

```
UMetaHumanFootageComponent::UMetaHumanFootageComponent()
```

AST · строки 23–54

```
25 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> PlaneMesh(TEXT("/Engine/BasicShapes/Plane"));
26 Вызывает check(PlaneMesh.Object)
28 Перебор — for (EABImageViewMode ViewMode : { EABImageViewMode::A, EABImageViewMode::B })
30   Объявляет — const FString ViewModeName = StaticEnum<EABImageViewMode>()->GetNameStringByValue(static_cast<int64>(ViewMode));
31   Объявляет — const FString FootagePlaneName = FString::Format(TEXT("Footage Plane {0}"), { ViewModeName });
32   Объявляет — UStaticMeshComponent* FootagePlane = CreateDefaultSubobject<UStaticMeshComponent>(*FootagePlaneName);
34   Вызывает FootagePlane->SetStaticMesh(PlaneMesh.Object)
35   Вызывает FootagePlane->SetCollisionEnabled(ECollisionEnabled::NoCollision)
36   Записывает в FootagePlane->bVisibleInRayTracing значение false
37   Вызывает FootagePlane->SetupAttachment(this)
39   Объявляет — FFootagePlaneData FootagePlaneData;
40   Записывает в FootagePlaneData.FootagePlane значение FootagePlane
42   Вызывает FootagePlanes.Emplace(ViewMode, MoveTemp(FootagePlaneData))
44   Вызывает FootagePlane->SetupAttachment(this)
50 Если (IsInGameThread())
52   Вызывает CreateFootageMaterialInstances()
```

<a id="sym-482004"></a>

## UMetaHumanFootageComponent::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 56 · function

```
void UMetaHumanFootageComponent::PostLoad()
```

AST · строки 56–87

```
58 Вызывает Super::PostLoad()
63 Если (IsInGameThread())
65   Вызывает CreateFootageMaterialInstances()
67 Иначе
69   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = MakeWeakObjectPtr(this)]() { if (UMetaHumanFootageComponent* StrongThis = WeakThis.Get()) { StrongThis->CreateFootageMaterialInstances(); } })
78 Перебор — for (const TPair<EABImageViewMode, FFootagePlaneData>& FootagePlanePair : FootagePlanes)
80   Если (UStaticMeshComponent* FootagePlane = FootagePlanePair.Value.FootagePlane)
83     Вызывает FootagePlane->SetComponentToWorld(FootagePlane->GetRelativeTransform())
84     Вызывает FootagePlane->UpdateBounds()
```

<a id="sym-482005"></a>

## UMetaHumanFootageComponent::PostLoad::__anon572053ad0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 70 · function

```
UMetaHumanFootageComponent::PostLoad::__anon572053ad0102()
```

Лямбда AST · строки 70–75

```
69 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this)]
71 Если (UMetaHumanFootageComponent* StrongThis = WeakThis.Get())
73   Вызывает StrongThis->CreateFootageMaterialInstances()
```

<a id="sym-482006"></a>

## UMetaHumanFootageComponent::SetFootageResolution

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 89 · function

```
void UMetaHumanFootageComponent::SetFootageResolution(const FVector2D & InResolution)
```

AST · строки 89–94

```
91 Записывает в EffectiveCalibration.ImageSize значение InResolution
92 Записывает в EffectiveCalibration.PrincipalPoint значение EffectiveCalibration.ImageSize / 2
93 Записывает в EffectiveCalibration.FocalLength значение EffectiveCalibration.ImageSize
```

<a id="sym-482007"></a>

## UMetaHumanFootageComponent::SetCameraCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 96 · function

```
void UMetaHumanFootageComponent::SetCameraCalibration(class UCameraCalibration * InCameraCalibration)
```

AST · строки 96–116

```
98 Записывает в CameraCalibration значение InCameraCalibration
100 Если (CameraCalibration)
102   Объявляет — FExtendedLensFile* NonDepthCamera = CameraCalibration->CameraCalibrations.FindByPredicate([](const FExtendedLensFile& InCalibration) { return !InCalibration.IsDepthCamera; });
107   Если (ensure(NonDepthCamera))
109     Записывает в Camera значение NonDepthCamera->Name
112 Иначе
114   Записывает в Camera значение ""
```

<a id="sym-482008"></a>

## UMetaHumanFootageComponent::SetCameraCalibration::__anon572053ad0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 103 · function

```
UMetaHumanFootageComponent::SetCameraCalibration::__anon572053ad0202(const FExtendedLensFile& InCalibration)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает !InCalibration.IsDepthCamera
```

<a id="sym-482009"></a>

## UMetaHumanFootageComponent::SetCamera

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 118 · function

```
void UMetaHumanFootageComponent::SetCamera(const FString & InCamera)
```

Выполняет присваивание Camera из InCamera. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в Camera значение InCamera
```

<a id="sym-482010"></a>

## UMetaHumanFootageComponent::ConfigurePlane

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 123 · function

```
void UMetaHumanFootageComponent::ConfigurePlane(EABImageViewMode InView)
```

AST · строки 123–165

```
125 Объявляет — TArray<FCameraCalibration> Calibrations;
126 Объявляет — int32 CalibrationIndex = 0;
128 Если (CameraCalibration)
130   Объявляет — TArray<TPair<FString, FString>> StereoPairs;
131   Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoPairs)
132   Записывает в CalibrationIndex значение CameraCalibration->GetCalibrationIndexByName(Camera)
134 Иначе
136   Вызывает Calibrations.Add(EffectiveCalibration)
137   Записывает в CalibrationIndex значение 0
140 Объявляет — const FVector2D FootagePlaneSize{ 100.0, 100.0 };
141 Объявляет — const FVector2D FootageResolution(Calibrations[CalibrationIndex].ImageSize.X, Calibrations[CalibrationIndex].ImageSize.Y);
142 Объявляет — FTransform Transform = FTransform::Identity;
143 Обновляет Transform операцией *= с FTransform{ FRotator{ 0.0 }, FVector{ 0.0 }, FVector{ FootageResolution / FootagePlaneSize, 1.0 } }
144 Обновляет Transform операцией *= с FTransform(FVector(FootageResolution.X / 2.0 - Calibrations[CalibrationIndex].PrincipalPoint.X, FootageResolution.Y / 2.0 - Calibrations[CalibrationIndex].PrincipalPoint.Y, 0))
146 Объявляет — const float DesiredDistance = (DepthDataFar + 10.0f);
148 Вызывает check(DesiredDistance > 0.0f)
149 Объявляет — const float DistanceScale = Calibrations[CalibrationIndex].FocalLength.X / DesiredDistance;
151 Вызывает check(DistanceScale > 0.0f)
152 Обновляет Transform операцией *= с FTransform(FRotator(0), FVector(0), FVector(1.0 / DistanceScale, 1.0 / DistanceScale, 1))
153 Обновляет Transform операцией *= с FTransform(FRotator(0, 90, 0))
154 Обновляет Transform операцией *= с FTransform(FRotator(90, 0, 0))
155 Обновляет Transform операцией *= с FTransform(FVector(DesiredDistance, 0, 0))
157 Объявляет — FTransform InverseCameraExtrinsics = FTransform(Calibrations[CalibrationIndex].Transform.Inverse());
158 Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(InverseCameraExtrinsics)
159 Обновляет Transform операцией *= с InverseCameraExtrinsics
161 Объявляет — UStaticMeshComponent* FootagePlane = FootagePlanes[InView].FootagePlane;
162 Вызывает FootagePlane->SetWorldTransform(Transform)
163 Вызывает FootagePlane->SetComponentToWorld(Transform)
164 Вызывает FootagePlane->UpdateBounds()
```

<a id="sym-482011"></a>

## UMetaHumanFootageComponent::CreateFootageMaterialInstances

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 167 · function

```
void UMetaHumanFootageComponent::CreateFootageMaterialInstances()
```

AST · строки 167–182

```
170 Перебор — for (const TPair<EABImageViewMode, FFootagePlaneData>& FootagePlanePair : FootagePlanes)
172   Если (UStaticMeshComponent* FootagePlane = FootagePlanePair.Value.FootagePlane)
175     Объявляет — const bool bUseExternalSampler = false;
176     Объявляет — const int32 DepthComponent = 0;
177     Объявляет — UMaterialInstanceDynamic* FootageMaterial = CustomMaterialUtils::CreateMovieContourDepthMaterial(TEXT("Footage CaptureData Material"), bUseExternalSampler, DepthComponent);
179     Вызывает FootagePlane->SetMaterial(0, FootageMaterial)
```

<a id="sym-482012"></a>

## UMetaHumanFootageComponent::GetFootageMaterialInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 184 · function

```
UMaterialInstanceDynamic * UMetaHumanFootageComponent::GetFootageMaterialInstance(EABImageViewMode InViewMode)
```

AST · строки 184–188

```
186 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
187 Возвращает Cast<UMaterialInstanceDynamic>(FootagePlanes[InViewMode].FootagePlane->GetMaterial(0))
```

<a id="sym-482013"></a>

## UMetaHumanFootageComponent::GetFootagePlaneComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 190 · function

```
TArray<UStaticMeshComponent * > UMetaHumanFootageComponent::GetFootagePlaneComponents() const
```

AST · строки 190–198

```
192 Объявляет — TArray<UStaticMeshComponent*> PlaneComponents;
193 Вызывает Algo::Transform(FootagePlanes, PlaneComponents, [](const TPair<EABImageViewMode, FFootagePlaneData>& FootagePlanePair) { return FootagePlanePair.Value.FootagePlane; })
197 Возвращает PlaneComponents
```

<a id="sym-482014"></a>

## UMetaHumanFootageComponent::GetFootagePlaneComponents::__anon572053ad0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 194 · function

```
UMetaHumanFootageComponent::GetFootagePlaneComponents::__anon572053ad0302(const TPair<EABImageViewMode, FFootagePlaneData>& FootagePlanePair)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — []
195 Возвращает FootagePlanePair.Value.FootagePlane
```

<a id="sym-482015"></a>

## UMetaHumanFootageComponent::GetFootagePlaneComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 200 · function

```
UStaticMeshComponent * UMetaHumanFootageComponent::GetFootagePlaneComponent(EABImageViewMode InViewMode) const
```

AST · строки 200–204

```
202 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
203 Возвращает FootagePlanes[InViewMode].FootagePlane
```

<a id="sym-482016"></a>

## UMetaHumanFootageComponent::SetMediaTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 206 · function

```
void UMetaHumanFootageComponent::SetMediaTextures(UTexture * InColorMediaTexture,UTexture * InDepthMediaTexture,bool bNotifyMaterial)
```

AST · строки 206–229

```
208 Перебор — for (TPair<EABImageViewMode, FFootagePlaneData>& FootagePlanePair : FootagePlanes)
210   Объявляет — const EABImageViewMode ViewMode = FootagePlanePair.Key;
211   Объявляет — FFootagePlaneData& FootagePlaneData = FootagePlanePair.Value;
213   Записывает в FootagePlaneData.ColorMediaTexture значение InColorMediaTexture
214   Записывает в FootagePlaneData.DepthMediaTexture значение InDepthMediaTexture
217   Вызывает ShowColorChannel(ViewMode)
220   Если (bNotifyMaterial)
222     Если (UMaterialInstanceDynamic* FootageMaterial = GetFootageMaterialInstance(ViewMode))
224       Вызывает check(FootageMaterial->GetMaterial())
225       Вызывает FootageMaterial->GetMaterial()->PostEditChange()
```

<a id="sym-482017"></a>

## UMetaHumanFootageComponent::SetDepthRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 231 · function

```
void UMetaHumanFootageComponent::SetDepthRange(int32 InDepthNear,int32 InDepthFar)
```

AST · строки 231–246

```
233 Записывает в DepthDataNear значение InDepthNear
234 Записывает в DepthDataFar значение InDepthFar
236 Перебор — for (TPair<EABImageViewMode, FFootagePlaneData>& FootagePlanePair : FootagePlanes)
238   Объявляет — const EABImageViewMode ViewMode = FootagePlanePair.Key;
239   Объявляет — FFootagePlaneData& FootagePlaneData = FootagePlanePair.Value;
240   Если (UMaterialInstanceDynamic* FootageMaterial = GetFootageMaterialInstance(ViewMode))
242     Вызывает FootageMaterial->SetScalarParameterValue(TEXT("DepthNear"), DepthDataNear)
243     Вызывает FootageMaterial->SetScalarParameterValue(TEXT("DepthFar"), DepthDataFar)
```

<a id="sym-482018"></a>

## UMetaHumanFootageComponent::SetFootageVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 248 · function

```
void UMetaHumanFootageComponent::SetFootageVisible(EABImageViewMode InViewMode,bool bInIsVisible)
```

AST · строки 248–252

```
250 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
251 Вызывает FootagePlanes[InViewMode].FootagePlane->SetVisibility(bInIsVisible, true)
```

<a id="sym-482019"></a>

## UMetaHumanFootageComponent::ShowColorChannel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 254 · function

```
void UMetaHumanFootageComponent::ShowColorChannel(EABImageViewMode InViewMode)
```

AST · строки 254–263

```
256 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
257 Если (UMaterialInstanceDynamic* FootageMaterial = GetFootageMaterialInstance(InViewMode))
259   Вызывает FootageMaterial->SetTextureParameterValue(TEXT("Movie"), FootagePlanes[InViewMode].ColorMediaTexture)
261   Вызывает ConfigurePlane(InViewMode)
```

<a id="sym-482020"></a>

## UMetaHumanFootageComponent::SetUndistortionEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 265 · function

```
void UMetaHumanFootageComponent::SetUndistortionEnabled(EABImageViewMode InViewMode,bool bUndistort)
```

AST · строки 265–295

```
267 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
269 Если (!CameraCalibration)
271   Завершает вызов без значения
274 Объявляет — TArray<FCameraCalibration> Calibrations;
275 Объявляет — TArray<TPair<FString, FString>> StereoPairs;
276 Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoPairs)
278 Объявляет — int32 CalibrationIndex = CameraCalibration->GetCalibrationIndexByName(Camera);
280 Объявляет — const FCameraCalibration& Calib = Calibrations[CalibrationIndex];
282 Если (UMaterialInstanceDynamic* FootageMaterial = GetFootageMaterialInstance(InViewMode))
284   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("Undistort"), bUndistort ? 1.0f : 0.0f)
285   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("cx"), Calib.PrincipalPoint.X)
286   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("cy"), Calib.PrincipalPoint.Y)
287   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("fx"), Calib.FocalLength.X)
288   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("fy"), Calib.FocalLength.Y)
289   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("k1"), Calib.K1)
290   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("k2"), Calib.K2)
291   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("k3"), Calib.K3)
292   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("p1"), Calib.P1)
293   Вызывает FootageMaterial->SetScalarParameterValue(TEXT("p2"), Calib.P2)
```

<a id="sym-482021"></a>

## UMetaHumanFootageComponent::GetFootageScreenRect

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanFootageComponent.cpp, строка 297 · function

```
void UMetaHumanFootageComponent::GetFootageScreenRect(const FVector2D & InViewportSize,float & OutFieldOfView,FBox2D & OutScreenRect,FTransform & OutCameraTransform) const
```

AST · строки 297–344

```
299 Объявляет — TArray<FCameraCalibration> Calibrations;
300 Объявляет — int32 CalibrationIndex = 0;
302 Если (CameraCalibration)
304   Объявляет — TArray<TPair<FString, FString>> StereoPairs;
305   Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoPairs)
306   Записывает в CalibrationIndex значение CameraCalibration->GetCalibrationIndexByName(Camera)
308 Иначе
310   Вызывает Calibrations.Add(EffectiveCalibration)
311   Записывает в CalibrationIndex значение 0
314 Объявляет — const FVector2D ColorResolution(Calibrations[CalibrationIndex].ImageSize.X, Calibrations[CalibrationIndex].ImageSize.Y);
316 Если (InViewportSize.ComponentwiseAllGreaterThan(FVector2D::ZeroVector) && ColorResolution.ComponentwiseAllGreaterThan(FVector2D::ZeroVector))
318   Объявляет — const float ViewportAspect = InViewportSize.X / InViewportSize.Y;
319   Объявляет — const float ImageAspect = ColorResolution.X / ColorResolution.Y;
321   Объявляет — double FitToSize = ColorResolution.X;
322   Объявляет — double Scale = InViewportSize.X / ColorResolution.X;
324   Если (ImageAspect < ViewportAspect)
326     Записывает в FitToSize значение ColorResolution.Y * ViewportAspect
327     Записывает в Scale значение InViewportSize.Y / ColorResolution.Y
330   Записывает в OutFieldOfView значение 2.0f * FMath::RadiansToDegrees(FMath::Atan2(FitToSize / 2.0f, Calibrations[CalibrationIndex].FocalLength.X))
332   Объявляет — FTransform InverseCameraExtrinsics = FTransform(Calibrations[CalibrationIndex].Transform.Inverse());
333   Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(InverseCameraExtrinsics)
335   Записывает в OutCameraTransform значение InverseCameraExtrinsics
337   Объявляет — const double ScreenRectXMin = InViewportSize.X / 2 - (Calibrations[CalibrationIndex].PrincipalPoint.X * Scale);
338   Объявляет — const double ScreenRectXMax = InViewportSize.X / 2 + ((ColorResolution.X - Calibrations[CalibrationIndex].PrincipalPoint.X) * Scale);
339   Объявляет — const double ScreenRectYMin = InViewportSize.Y / 2 - (Calibrations[CalibrationIndex].PrincipalPoint.Y * Scale);
340   Объявляет — const double ScreenRectYMax = InViewportSize.Y / 2 + ((ColorResolution.Y - Calibrations[CalibrationIndex].PrincipalPoint.Y) * Scale);
342   Записывает в OutScreenRect значение FBox2D{ FVector2D(ScreenRectXMin, ScreenRectYMin), FVector2D(ScreenRectXMax, ScreenRectYMax) }
```

<a id="sym-482022"></a>

## FMetaHumanImageViewerEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanImageViewerEditorModule.cpp, строка 5 · function

```
void FMetaHumanImageViewerEditorModule::StartupModule()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-482023"></a>

## FMetaHumanImageViewerEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanImageViewerEditorModule.cpp, строка 10 · function

```
void FMetaHumanImageViewerEditorModule::ShutdownModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-482024"></a>

## FMetaHumanImageViewerEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanImageViewerEditorModule.h, строка 13 · prototype

```
void FMetaHumanImageViewerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0483.md#sym-482022)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-482025"></a>

## FMetaHumanImageViewerEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanImageViewerEditorModule.h, строка 14 · prototype

```
void FMetaHumanImageViewerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0483.md#sym-482023)

<a id="sym-482026"></a>

## UMetaHumanSceneCaptureComponent2D::UMetaHumanSceneCaptureComponent2D

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanSceneCaptureComponent2D.cpp, строка 20 · function

```
UMetaHumanSceneCaptureComponent2D::UMetaHumanSceneCaptureComponent2D(const FObjectInitializer & InObjectInitializer)
```

AST · строки 20–23

```
20 Инициализирует — : Super(InObjectInitializer)
22 Вызывает CaptureMeshPath.Reset()
```

<a id="sym-482027"></a>

## UMetaHumanSceneCaptureComponent2D::TickComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanSceneCaptureComponent2D.cpp, строка 25 · function

```
void UMetaHumanSceneCaptureComponent2D::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 25–74

```
27 Вызывает check(ViewportClientRef.IsValid())
29 Объявляет — TSharedPtr<FEditorViewportClient> ViewportClient = ViewportClientRef.Pin();
34 Объявляет — const FViewportCameraTransform SavedViewTransform = ViewportClient->GetViewTransform();
35 Объявляет — const bool bIsOrbiting = ViewportClient->bUsingOrbitCamera;
37 Если (bIsOrbiting)
39   Вызывает ViewportClient->ToggleOrbitCamera(false)
42 Объявляет — float CurrentFOVAngle = ViewportClient->ViewFOV;
43 Объявляет — float CurrentCustomNearClippingPlane = ViewportClient->GetNearClipPlane();
44 Объявляет — FRotator CurrentViewRotation = ViewportClient->GetViewRotation();
45 Объявляет — FVector CurrentViewLocation = ViewportClient->GetViewLocation();
47 Если (bIsOrbiting)
49   Вызывает ViewportClient->ToggleOrbitCamera(true)
52 Записывает в ViewportClient->GetViewTransform() значение SavedViewTransform
54 Объявляет — const bool bUseCaching = CVarEnableSceneCaptureCache.GetValueOnAnyThread();
55 Объявляет — const bool bShouldTick = CurrentNumTicksAfterCacheInvalidation <= NumTicksAfterCacheInvalidation;
57 Если (bShouldTick || !bUseCaching || CurrentFOVAngle != CachedFOVAngle || CurrentCustomNearClippingPlane != CachedCustomNearClippingPlane || CurrentViewRotation != CachedViewRotation || CurrentViewLocation != CachedViewLocation)
59   Операция — CurrentNumTicksAfterCacheInvalidation++
61   Записывает в CachedFOVAngle значение CurrentFOVAngle
62   Записывает в CachedCustomNearClippingPlane значение CurrentCustomNearClippingPlane
63   Записывает в CachedViewRotation значение CurrentViewRotation
64   Записывает в CachedViewLocation значение CurrentViewLocation
66   Записывает в FOVAngle значение CurrentFOVAngle
67   Записывает в bOverride_CustomNearClippingPlane значение true
68   Записывает в CustomNearClippingPlane значение CurrentCustomNearClippingPlane
70   Вызывает SetWorldTransform(FTransform{ CurrentViewRotation, CurrentViewLocation })
72   Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-482028"></a>

## UMetaHumanSceneCaptureComponent2D::SetViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanSceneCaptureComponent2D.cpp, строка 76 · function

```
void UMetaHumanSceneCaptureComponent2D::SetViewportClient(TWeakPtr<FEditorViewportClient> InViewportClient)
```

Выполняет присваивание ViewportClientRef из InViewportClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в ViewportClientRef значение InViewportClient
```

<a id="sym-482029"></a>

## UMetaHumanSceneCaptureComponent2D::SetViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanSceneCaptureComponent2D.cpp, строка 81 · function

```
void UMetaHumanSceneCaptureComponent2D::SetViewMode(EViewModeIndex InViewMode)
```

AST · строки 81–93

```
84 Вызывает ensure(InViewMode == EViewModeIndex::VMI_Lit || InViewMode == EViewModeIndex::VMI_Unlit || InViewMode == EViewModeIndex::VMI_LightingOnly)
87 Записывает в ShowFlags значение FEngineShowFlags{ ESFIM_Editor }
88 Вызывает ShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
89 Вызывает ShowFlags.SetAntiAliasing(false)
91 Объявляет — constexpr bool bCanDisableToneMapping = false;
92 Вызывает EngineShowFlagOverride(ESFIM_Editor, InViewMode, ShowFlags, bCanDisableToneMapping)
```

<a id="sym-482030"></a>

## UMetaHumanSceneCaptureComponent2D::InvalidateCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanSceneCaptureComponent2D.cpp, строка 95 · function

```
void UMetaHumanSceneCaptureComponent2D::InvalidateCache()
```

AST · строки 95–99

```
97 Записывает в CachedFOVAngle значение -1
98 Записывает в CurrentNumTicksAfterCacheInvalidation значение 0
```

<a id="sym-482031"></a>

## SABImage::Setup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 28 · function

```
void SABImage::Setup(bool bInManageTextures)
```

AST · строки 28–200

```
30 Вызывает SetImage(&Brush)
31 Вызывает SetNonConstBrush(&Brush)
33 Объявляет — UMetaHumanEditorSettings* Settings = GetMutableDefault<UMetaHumanEditorSettings>();
34 Вызывает Settings->OnSettingsChanged.AddSP(this, &SABImage::GeometryChanged)
36 Вызывает OnGeometryChanged.AddRaw(this, &SABImage::GeometryChanged)
38 Объявляет — TObjectPtr<UMaterialFactoryNew> MaterialFactory = NewObject<UMaterialFactoryNew>();
41 Объявляет — TObjectPtr<UMaterial> Material = (UMaterial*)MaterialFactory->FactoryCreateNew(UMaterial::StaticClass(), GetTransientPackage(), TEXT("ABView_Material"), RF_Standalone | RF_Public, NULL, GWarn);
42 Вызывает FAssetRegistryModule::AssetCreated(Material)
44 Объявляет — TObjectPtr<UMaterialExpressionCustom> CustomNode = NewObject<UMaterialExpressionCustom>(Material);
46 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("ViewMode", Material, CustomNode)
47 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("NavigationMode", Material, CustomNode)
48 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureObjectParameter>("MovieA", Material, CustomNode, false)
49 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureObjectParameter>("MovieB", Material, CustomNode, false)
50 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureCoordinate>("TexCoord", Material, CustomNode)
51 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("X", Material, CustomNode)
52 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("Y", Material, CustomNode)
53 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("AngleCos", Material, CustomNode)
54 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("AngleSin", Material, CustomNode)
55 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("Alpha", Material, CustomNode)
56 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("XMin", Material, CustomNode)
57 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("XMax", Material, CustomNode)
58 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("YMin", Material, CustomNode)
59 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("YMax", Material, CustomNode)
61 Объявляет — const FString Code = R"|(
float2 UV = TexCoord;

float4 Result;

if (ViewMode > -0.1 && ViewMode < 0.1) // A
{
	Result = MovieA.Sample(MovieASampler, UV);
}
else if (ViewMode > 0.9 && ViewMode < 1.1) // B
{
	Result = MovieB.Sample(MovieBSampler, UV);
}
else if (ViewMode > 1.9 && ViewMode < 2.1) // AB split
{
	// The X and Y position of the split in clip, not widget, UV space ie account for pan and zoom
	float ClipX = XMin + X * (XMax - XMin);
	float ClipY = YMin + Y * (YMax - YMin);

	// Create 2 vectors both centered on the split position origin. The first vector is the split line
	// orientation, the second vector is the UV sample postion. The sign of the z component of the cross product
	// of these defines which side of the AB line the UV sample is on.
	bool bOnASide = cross(float3(AngleCos, AngleSin, 0), float3(UV.x - ClipX, UV.y - ClipY, 0)).z < 0;

	float4 MovieASample = MovieA.Sample(MovieASampler, UV);

	if (bOnASide)
	{
		Result = MovieASample;
	}
	else
	{
		float4 MovieBSample = MovieB.Sample(MovieBSampler, UV);

		Result[0] = (MovieASample[0] * Alpha) + (MovieBSample[0] * (1 - Alpha));
		Result[1] = (MovieASample[1] * Alpha) + (MovieBSample[1] * (1 - Alpha));
		Result[2] = (MovieASample[2] * Alpha) + (MovieBSample[2] * (1 - Alpha));
	}
}
else if (ViewMode > 2.9 && ViewMode < 3.1) // AB side-by-side
{
	float2 WidgetUV;
	WidgetUV.x = (UV.x - XMin) / (XMax - XMin);
	WidgetUV.y = (UV.y - YMin) / (YMax - YMin);

	bool bOnASide = WidgetUV.x < 0.5;

	float2 ClipUV;
	if (bOnASide)
	{
		ClipUV.x = XMin + (WidgetUV.x * 2) * (XMax - XMin);
	}
	else
	{
		ClipUV.x = XMin + ((WidgetUV.x - 0.5) * 2) * (XMax - XMin);
	}
	ClipUV.y = YMin + ((WidgetUV.y - 0.25) * 2) * (YMax - YMin);

	if (ClipUV.x > 0 && ClipUV.x < 1 && ClipUV.y > 0 && ClipUV.y < 1)
	{
		if (bOnASide)
		{
			Result = MovieA.Sample(MovieASampler, ClipUV);
		}
		else
		{
			Result = MovieB.Sample(MovieBSampler, ClipUV);
		}
	}
	else
	{
		Result = float4(0, 0, 0, 0);
	}
}

return Result;
	)|";
139 Записывает в CustomNode->Code значение Code
140 Вызывает Material->SetShadingModel(EMaterialShadingModel::MSM_Unlit)
142 Ветка препроцессора — #if UE_VERSION_NEWER_THAN(5, 0, ENGINE_PATCH_VERSION)
143   Вызывает Material->GetExpressionCollection().AddExpression(CustomNode)
144   Записывает в Material->GetEditorOnlyData()->EmissiveColor.Expression значение CustomNode
145   Ветка препроцессора — #else
146     Вызывает Material->Expressions.Add(CustomNode)
147     Записывает в Material->EmissiveColor.Expression значение CustomNode
150 Записывает в Material->MaterialDomain значение EMaterialDomain::MD_UI
152 Вызывает Material->PreEditChange(nullptr)
153 Вызывает Material->PostEditChange()
155 Записывает в MaterialInstance значение UMaterialInstanceDynamic::Create(Material, nullptr)
157 Если (bInManageTextures)
159   Перебор — for (EABImageViewMode Mode : SingleViewModes())
161     Вызывает RenderTarget.Add(Mode, NewObject<UTextureRenderTarget2D>())
162     Вызывает RenderTarget[Mode]->InitAutoFormat(256, 256)
163     Вызывает RenderTarget[Mode]->UpdateResourceImmediate()
167 Вызывает MaterialInstance->SetScalarParameterValue(FName("ViewMode"), (int32) ViewMode)
168 Вызывает MaterialInstance->SetScalarParameterValue(FName("NavigationMode"), (int32) NavigationMode)
170 Если (!RenderTarget.IsEmpty())
172   Вызывает MaterialInstance->SetTextureParameterValue(FName("MovieA"), RenderTarget[EABImageViewMode::A])
173   Вызывает MaterialInstance->SetTextureParameterValue(FName("MovieB"), RenderTarget[EABImageViewMode::B])
176 Вызывает MaterialInstance->SetScalarParameterValue(FName("X"), Origin.X)
177 Вызывает MaterialInstance->SetScalarParameterValue(FName("Y"), Origin.Y)
178 Вызывает MaterialInstance->SetScalarParameterValue(FName("AngleCos"), FMath::Cos(Angle))
179 Вызывает MaterialInstance->SetScalarParameterValue(FName("AngleSin"), FMath::Sin(Angle))
180 Вызывает MaterialInstance->SetScalarParameterValue(FName("Alpha"), Alpha)
182 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMin"), 0)
183 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMax"), 1)
184 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMin"), 0)
185 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMax"), 1)
188 Вызывает OnViewChanged.AddLambda([this](FBox2f InUV) { Brush.SetUVRegion(InUV); MaterialInstance->SetScalarParameterValue(FName("XMin"), InUV.Min.X); MaterialInstance->SetScalarParameterValue(FName("XMax"), InUV.Max.X); MaterialInstance->SetScalarParameterValue(FName("YMin"), InUV.Min.Y); MaterialInstance->SetScalarParameterValue(FName("YMax"), InUV.Max.Y); })
198 Вызывает ResetABWipePostion()
199 Вызывает SMetaHumanImageViewer::ResetView()
```

<a id="sym-482032"></a>

## SABImage::Setup::__anon77ef920e0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 189 · function

```
SABImage::Setup::__anon77ef920e0102(FBox2f InUV)
```

Лямбда AST · строки 189–196

```
188 Захват лямбды — [this]
190 Вызывает Brush.SetUVRegion(InUV)
192 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMin"), InUV.Min.X)
193 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMax"), InUV.Max.X)
194 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMin"), InUV.Min.Y)
195 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMax"), InUV.Max.Y)
```

<a id="sym-482033"></a>

## SABImage::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 202 · function

```
void SABImage::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами MaterialInstance. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает InCollector.AddReferencedObject(MaterialInstance)
```

<a id="sym-482034"></a>

## SABImage::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 207 · function

```
FString SABImage::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SABImage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает TEXT("SABImage")
```

<a id="sym-482035"></a>

## SABImage::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 212 · function

```
FReply SABImage::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 212–272

```
214 Объявляет — FReply Reply = FReply::Unhandled();
216 Если (bOriginMove || bAngleMove || bAlphaMove)
220 Иначе
220   Если (ViewMode == EABImageViewMode::ABSplit && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
222     Объявляет — TArray<FVector2f> OriginLines, AngleLines, AlphaLines;
223     Вызывает GetLines(InGeometry, OriginLines, AngleLines, AlphaLines)
225     Объявляет — const FVector2f LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
227     Объявляет — FVector2f UVMouse;
228     Записывает в UVMouse.X значение LocalMouse.X / InGeometry.GetLocalSize().X
229     Записывает в UVMouse.Y значение LocalMouse.Y / InGeometry.GetLocalSize().Y
231     Записывает в bOriginMove значение false
232     Записывает в bAngleMove значение false
233     Записывает в bAlphaMove значение false
235     Если (HitLines(LocalMouse, OriginLines) || (LocalMouse.ComponentwiseAllGreaterThan(OriginLines[0]) && LocalMouse.ComponentwiseAllLessThan(OriginLines[2])))
239       Записывает в bOriginMove значение true
241       Записывает в OriginOffset значение Origin - UVMouse
243     Иначе
243       Если (HitLines(LocalMouse, AngleLines))
245         Записывает в bAngleMove значение true
247         Объявляет — const FVector2f Vector = UVMouse - Origin;
249         Записывает в AngleOffset значение Angle - FMath::Atan2(Vector.Y, Vector.X)
251       Иначе
251         Если (HitLines(LocalMouse, AlphaLines))
253           Записывает в bAlphaMove значение true
256     Если (bOriginMove || bAngleMove || bAlphaMove)
258       Записывает в Reply значение FReply::Handled()
261   Иначе
261     Если (NavigationMode == EABImageNavigationMode::TwoD)
263       Записывает в Reply значение HandleMouseButtonDown(InGeometry, Get2DLocalMouse(InGeometry, InMouseEvent, MouseSideOrig), InMouseEvent.GetEffectingButton())
266 Если (Reply.IsEventHandled())
268   Вызывает Reply.CaptureMouse(SharedThis(this))
271 Возвращает Reply
```

<a id="sym-482036"></a>

## SABImage::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 274 · function

```
FReply SABImage::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 274–300

```
276 Объявляет — FReply Reply = FReply::Unhandled();
278 Если (bOriginMove || bAngleMove || bAlphaMove)
280   Если (ViewMode == EABImageViewMode::ABSplit && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
282     Записывает в bOriginMove значение false
283     Записывает в bAngleMove значение false
284     Записывает в bAlphaMove значение false
286     Записывает в Reply значение FReply::Handled()
289 Иначе
289   Если (NavigationMode == EABImageNavigationMode::TwoD)
291     Записывает в Reply значение HandleMouseButtonUp(InGeometry, Get2DLocalMouse(InGeometry, InMouseEvent, MouseSideOrig), InMouseEvent.GetEffectingButton())
294 Если (Reply.IsEventHandled())
296   Вызывает Reply.ReleaseMouseCapture()
299 Возвращает Reply
```

<a id="sym-482037"></a>

## SABImage::OnMouseMove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 302 · function

```
FReply SABImage::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 302–408

```
304 Объявляет — FReply Reply = FReply::Unhandled();
306 Если (ViewMode == EABImageViewMode::ABSplit && !bIsPanning)
308   Объявляет — const FVector2f LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
310   Объявляет — FVector2f UVMouse;
311   Записывает в UVMouse.X значение LocalMouse.X / InGeometry.GetLocalSize().X
312   Записывает в UVMouse.Y значение LocalMouse.Y / InGeometry.GetLocalSize().Y
314   Если (bOriginMove)
316     Записывает в Origin значение UVMouse + OriginOffset
318     Вызывает MaterialInstance->SetScalarParameterValue(FName("X"), Origin.X)
319     Вызывает MaterialInstance->SetScalarParameterValue(FName("Y"), Origin.Y)
321   Иначе
321     Если (bAngleMove)
323       Объявляет — const FVector2f LocalOrigin(Origin.X * InGeometry.GetLocalSize().X, Origin.Y * InGeometry.GetLocalSize().Y);
324       Если ((LocalOrigin - LocalMouse).SizeSquared() > 400)
326         Объявляет — const FVector2f Vector = UVMouse - Origin;
328         Записывает в Angle значение FMath::Atan2(Vector.Y, Vector.X) + AngleOffset
330         Вызывает MaterialInstance->SetScalarParameterValue(FName("AngleCos"), FMath::Cos(Angle))
331         Вызывает MaterialInstance->SetScalarParameterValue(FName("AngleSin"), FMath::Sin(Angle))
334     Иначе
334       Если (bAlphaMove)
336         Объявляет — const FVector2f LocalOrigin(Origin.X * InGeometry.GetLocalSize().X, Origin.Y * InGeometry.GetLocalSize().Y);
337         Если ((LocalOrigin - LocalMouse).SizeSquared() > 400)
339           Объявляет — const FVector2f Vector = UVMouse - Origin;
341           Объявляет — float AlphaAngle = FMath::Atan2(Vector.Y, Vector.X);
343           Объявляет — FVector ZeroAlphaLine = FVector(FMath::Cos(Angle + QUARTER_PI), FMath::Sin(Angle + QUARTER_PI), 0);
344           Объявляет — FVector AlphaLine = FVector(FMath::Cos(AlphaAngle), FMath::Sin(AlphaAngle), 0);
346           Если (FVector::CrossProduct(ZeroAlphaLine, AlphaLine).Z > 0)
348             Записывает в AlphaAngle значение FMath::Clamp(FMath::Acos(FVector::DotProduct(ZeroAlphaLine, AlphaLine)), 0, HALF_PI)
350             Записывает в Alpha значение AlphaAngle / HALF_PI
351             Вызывает MaterialInstance->SetScalarParameterValue(FName("Alpha"), Alpha)
355       Иначе
357         Объявляет — TArray<FVector2f> OriginLines, AngleLines, AlphaLines;
358         Вызывает GetLines(InGeometry, OriginLines, AngleLines, AlphaLines)
360         Записывает в bOriginHighlighted значение false
361         Записывает в bAngleHighlighted значение false
362         Записывает в bAlphaHighlighted значение false
364         Если (HitLines(LocalMouse, OriginLines) || (LocalMouse.ComponentwiseAllGreaterThan(OriginLines[0]) && LocalMouse.ComponentwiseAllLessThan(OriginLines[2])))
368           Записывает в bOriginHighlighted значение true
370         Иначе
370           Если (HitLines(LocalMouse, AngleLines))
372             Записывает в bAngleHighlighted значение true
374           Иначе
374             Если (HitLines(LocalMouse, AlphaLines))
376               Записывает в bAlphaHighlighted значение true
380   Если (bOriginMove || bAngleMove || bAlphaMove || bOriginHighlighted || bAngleHighlighted || bAlphaHighlighted)
382     Записывает в Reply значение FReply::Handled()
386 Если (!Reply.IsEventHandled() && NavigationMode == EABImageNavigationMode::TwoD)
388   Объявляет — EABImageMouseSide CurrentMouseSide;
389   Объявляет — const FVector2f LocalMouse = Get2DLocalMouse(InGeometry, InMouseEvent, CurrentMouseSide);
390   Если (CurrentMouseSide == MouseSideOrig)
392     Записывает в Reply значение HandleMouseMove(InGeometry, LocalMouse)
394   Иначе
396     Записывает в Reply значение FReply::Handled()
400 Ветка препроцессора — #if WITH_EDITOR
401   Если (Reply.IsEventHandled())
403     Вызывает OnInvalidateDelegate.Broadcast()
407 Возвращает Reply
```

<a id="sym-482038"></a>

## SABImage::OnMouseWheel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 410 · function

```
FReply SABImage::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 410–420

```
412 Если (NavigationMode == EABImageNavigationMode::TwoD)
414   Возвращает HandleMouseWheel(InGeometry, Get2DLocalMouse(InGeometry, InMouseEvent, MouseSideOrig), InMouseEvent.GetWheelDelta())
416 Иначе
418   Возвращает FReply::Unhandled()
```

<a id="sym-482039"></a>

## SABImage::OnMouseButtonDoubleClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 422 · function

```
FReply SABImage::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 422–432

```
424 Если (NavigationMode == EABImageNavigationMode::TwoD)
426   Возвращает FReply::Handled()
428 Иначе
430   Возвращает FReply::Unhandled()
```

<a id="sym-482040"></a>

## SABImage::ResetABWipePostion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 434 · function

```
void SABImage::ResetABWipePostion()
```

AST · строки 434–450

```
436 Записывает в Origin значение FVector2f(0.5, 0.5)
437 Записывает в Angle значение -HALF_PI
438 Записывает в Alpha значение 0
440 Вызывает MaterialInstance->SetScalarParameterValue(FName("X"), Origin.X)
441 Вызывает MaterialInstance->SetScalarParameterValue(FName("Y"), Origin.Y)
442 Вызывает MaterialInstance->SetScalarParameterValue(FName("AngleCos"), FMath::Cos(Angle))
443 Вызывает MaterialInstance->SetScalarParameterValue(FName("AngleSin"), FMath::Sin(Angle))
444 Вызывает MaterialInstance->SetScalarParameterValue(FName("Alpha"), Alpha)
446 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMin"), 0)
447 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMax"), 1)
448 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMin"), 0)
449 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMax"), 1)
```

<a id="sym-482041"></a>

## SABImage::OnPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 452 · function

```
int32 SABImage::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool InParentEnabled) const
```

AST · строки 452–512

```
456 Если (InAllottedGeometry != Geometry)
458   Записывает в Geometry значение InAllottedGeometry
459   Вызывает OnGeometryChanged.Broadcast()
462 Объявляет — int32 LayerId = InLayerId;
464 Если (IsTextureView())
466   Операция — LayerId++
467   Записывает в LayerId значение SMetaHumanImageViewer::OnPaint(InArgs, InAllottedGeometry, InWidgetClippingRect, OutDrawElements, LayerId, InWidgetStyle, InParentEnabled)
470 Если (ViewMode == EABImageViewMode::ABSplit)
472   Объявляет — TArray<FVector2f> OriginLines, AngleLines, AlphaLines;
473   Вызывает GetLines(InAllottedGeometry, OriginLines, AngleLines, AlphaLines)
475   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, InAllottedGeometry.ToPaintGeometry(), OriginLines, ESlateDrawEffect::None, bOriginHighlighted ? HighlightedColour : NormalColour, true, LineThickness)
476   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, InAllottedGeometry.ToPaintGeometry(), AngleLines, ESlateDrawEffect::None, bAngleHighlighted ? HighlightedColour : NormalColour, true, LineThickness)
477   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, InAllottedGeometry.ToPaintGeometry(), AlphaLines, ESlateDrawEffect::None, bAlphaHighlighted ? HighlightedColour : NormalColour, true, LineThickness)
479   Объявляет — const FSlateFontInfo Font(FCoreStyle::GetDefaultFont(), 10, "Regular");
481   Объявляет — const FVector2f LocalOrigin = FVector2f(Origin.X * InAllottedGeometry.GetLocalSize().X, Origin.Y * InAllottedGeometry.GetLocalSize().Y);
483   Объявляет — float ALabelAngle = Angle + HALF_PI;
484   Объявляет — FVector2f ALabelLine = FVector2f(FMath::Cos(ALabelAngle), FMath::Sin(ALabelAngle));
485   Обновляет ALabelLine операцией *= с LabelOffset
487   Объявляет — const FText ALabel(LOCTEXT("ALabel", "A"));
488   Объявляет — const FVector2f ALabelSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(ALabel, Font, 1.0);
489   Объявляет — const FGeometry ALabelGeom = InAllottedGeometry.MakeChild(LocalOrigin - ALabelLine - (ALabelSize / 2), ALabelSize);
490   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, ALabelGeom.ToPaintGeometry(), ALabel, Font, ESlateDrawEffect::None, NormalColour)
492   Объявляет — float BLabelAngle = Angle - HALF_PI;
493   Объявляет — FVector2f BLabelLine = FVector2f(FMath::Cos(BLabelAngle), FMath::Sin(BLabelAngle));
494   Обновляет BLabelLine операцией *= с LabelOffset
496   Объявляет — const FText BLabel(LOCTEXT("BLabel", "B"));
497   Объявляет — const FVector2f BLabelSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(BLabel, Font, 1.0);
498   Объявляет — const FGeometry BLabelGeom = InAllottedGeometry.MakeChild(LocalOrigin - BLabelLine - (BLabelSize / 2), BLabelSize);
499   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, BLabelGeom.ToPaintGeometry(), BLabel, Font, ESlateDrawEffect::None, NormalColour)
501 Иначе
501   Если (ViewMode == EABImageViewMode::ABSide)
503     Объявляет — TArray<FVector2f> CenterLines;
505     Вызывает CenterLines.Add(FVector2f(InAllottedGeometry.GetLocalSize().X / 2, -10))
506     Вызывает CenterLines.Add(FVector2f(InAllottedGeometry.GetLocalSize().X / 2, InAllottedGeometry.GetLocalSize().Y + 10))
508     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, InAllottedGeometry.ToPaintGeometry(), CenterLines, ESlateDrawEffect::None, NormalColour, true, LineThickness)
511 Возвращает LayerId
```

<a id="sym-482042"></a>

## SABImage::SetTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 514 · function

```
void SABImage::SetTextures(UTexture * InTextureA,UTexture * InTextureB)
```

AST · строки 514–520

```
516 Вызывает check(RenderTarget.IsEmpty())
518 Вызывает MaterialInstance->SetTextureParameterValue(FName("MovieA"), InTextureA)
519 Вызывает MaterialInstance->SetTextureParameterValue(FName("MovieB"), InTextureB)
```

<a id="sym-482043"></a>

## SABImage::GetRenderTarget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 522 · function

```
UTextureRenderTarget2D * SABImage::GetRenderTarget(EABImageViewMode InMode) const
```

AST · строки 522–527

```
524 Вызывает check(RenderTarget.Contains(InMode))
526 Возвращает RenderTarget[InMode]
```

<a id="sym-482044"></a>

## SABImage::SetViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 529 · function

```
void SABImage::SetViewMode(EABImageViewMode InViewMode)
```

AST · строки 529–539

```
531 Если (InViewMode != ViewMode)
533   Записывает в ViewMode значение InViewMode
535   Вызывает SetDrawBlanking(ViewMode != EABImageViewMode::ABSide)
537   Вызывает MaterialInstance->SetScalarParameterValue(FName("ViewMode"), (int32)ViewMode)
```

<a id="sym-482045"></a>

## SABImage::GetViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 541 · function

```
EABImageViewMode SABImage::GetViewMode() const
```

AST · строки 541–544

```
543 Возвращает ViewMode
```

<a id="sym-482046"></a>

## SABImage::SetNavigationMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 546 · function

```
void SABImage::SetNavigationMode(EABImageNavigationMode InNavigationMode)
```

AST · строки 546–554

```
548 Если (InNavigationMode != NavigationMode)
550   Записывает в NavigationMode значение InNavigationMode
552   Вызывает MaterialInstance->SetScalarParameterValue(FName("NavigationMode"), (int32)NavigationMode)
```

<a id="sym-482047"></a>

## SABImage::GetNavigationMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 556 · function

```
EABImageNavigationMode SABImage::GetNavigationMode() const
```

AST · строки 556–559

```
558 Возвращает NavigationMode
```

<a id="sym-482048"></a>

## SABImage::GetLines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 561 · function

```
void SABImage::GetLines(const FGeometry & InGeometry,TArray<FVector2f> & OutOrigin,TArray<FVector2f> & OutAngle,TArray<FVector2f> & OutAlpha) const
```

AST · строки 561–587

```
563 Объявляет — const float HalfOriginSize = OriginSize / 2;
565 Объявляет — const FVector2f LocalOrigin = FVector2f(Origin.X * InGeometry.GetLocalSize().X, Origin.Y * InGeometry.GetLocalSize().Y);
567 Вызывает OutOrigin.Add(LocalOrigin + FVector2f(-HalfOriginSize, -HalfOriginSize))
568 Вызывает OutOrigin.Add(LocalOrigin + FVector2f(HalfOriginSize, -HalfOriginSize))
569 Вызывает OutOrigin.Add(LocalOrigin + FVector2f(HalfOriginSize, HalfOriginSize))
570 Вызывает OutOrigin.Add(LocalOrigin + FVector2f(-HalfOriginSize, HalfOriginSize))
571 Вызывает OutOrigin.Add(LocalOrigin + FVector2f(-HalfOriginSize, -HalfOriginSize))
573 Объявляет — FVector2f AngleLine = FVector2f(FMath::Cos(Angle) * InGeometry.GetLocalSize().X, FMath::Sin(Angle) * InGeometry.GetLocalSize().Y);
574 Обновляет AngleLine операцией *= с 10
576 Вызывает OutAngle.Add(LocalOrigin - AngleLine)
577 Вызывает OutAngle.Add(LocalOrigin + AngleLine)
579 Объявляет — const float AlphaAngle = (Angle + QUARTER_PI) + (Alpha * HALF_PI);
581 Объявляет — FVector2f AlphaLine = FVector2f(FMath::Cos(AlphaAngle) * InGeometry.GetLocalSize().X, FMath::Sin(AlphaAngle) * InGeometry.GetLocalSize().Y);
582 Вызывает AlphaLine.Normalize()
583 Обновляет AlphaLine операцией *= с AlphaLineLength
585 Вызывает OutAlpha.Add(LocalOrigin)
586 Вызывает OutAlpha.Add(LocalOrigin + AlphaLine)
```

<a id="sym-482049"></a>

## SABImage::HitLines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 589 · function

```
bool SABImage::HitLines(const FVector2f & InPoint,const TArray<FVector2f> & InLines) const
```

AST · строки 589–604

```
591 Цикл — for (int32 Index = 1; Index < InLines.Num(); ++Index)
593   Объявляет — const FVector2D ClosestPoint = FMath::ClosestPointOnSegment2D( FVector2D(InPoint), FVector2D(InLines[Index - 1]), FVector2D(InLines[Index]));
595   Объявляет — const float Dist = (FVector2D(InPoint) - ClosestPoint).Size();
597   Если (Dist < PickSensitivity)
599     Возвращает true
603 Возвращает false
```

<a id="sym-482050"></a>

## SABImage::GeometryChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 606 · function

```
void SABImage::GeometryChanged()
```

AST · строки 606–643

```
608 Объявляет — const FVector2f WidgetGeom = GetCachedGeometry().GetLocalSize();
610 Вызывает Brush.SetImageSize(WidgetGeom)
612 Вызывает Brush.SetUVRegion(FBox2f{ FVector2f{ 0.0f, 0.0f }, FVector2f{ 1.0f, 1.0f } })
614 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMin"), 0)
615 Вызывает MaterialInstance->SetScalarParameterValue(FName("XMax"), 1)
616 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMin"), 0)
617 Вызывает MaterialInstance->SetScalarParameterValue(FName("YMax"), 1)
619 Вызывает Brush.SetResourceObject(MaterialInstance)
623 Объявляет — UMetaHumanEditorSettings* Settings = GetMutableDefault<UMetaHumanEditorSettings>();
625 Объявляет — float OverSample = Settings->SampleCount;
627 Если (WidgetGeom.X * OverSample > Settings->MaximumResolution)
629   Записывает в OverSample значение Settings->MaximumResolution / WidgetGeom.X
632 Если (WidgetGeom.Y * OverSample > Settings->MaximumResolution)
634   Записывает в OverSample значение Settings->MaximumResolution / WidgetGeom.Y
637 Перебор — for (auto Target : RenderTarget)
639   Вызывает Target.Value->ResizeTarget(FMath::Max(1, WidgetGeom.X * OverSample), FMath::Max(1, WidgetGeom.Y * OverSample))
642 Вызывает SMetaHumanImageViewer::GeometryChanged()
```

<a id="sym-482051"></a>

## SABImage::Get2DLocalMouse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 645 · function

```
FVector2f SABImage::Get2DLocalMouse(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,EABImageMouseSide & OutMouseSide)
```

AST · строки 645–673

```
649 Записывает в OutMouseSide значение EABImageMouseSide::NotApplicable
651 Объявляет — FVector2f LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
653 Если (ViewMode == EABImageViewMode::ABSide)
655   Объявляет — const FVector2f LocalSize = InGeometry.GetLocalSize();
657   Если (LocalMouse.X < LocalSize.X / 2)
659     Записывает в OutMouseSide значение EABImageMouseSide::A
661   Иначе
663     Записывает в OutMouseSide значение EABImageMouseSide::B
664     Обновляет LocalMouse.X операцией -= с LocalSize.X / 2
667   Обновляет LocalMouse.X операцией *= с 2
668   Обновляет LocalMouse.Y операцией -= с LocalSize.Y / 4
669   Обновляет LocalMouse.Y операцией *= с 2
672 Возвращает LocalMouse
```

<a id="sym-482052"></a>

## SABImage::AdjustZoomForFootageInDualView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/SABImage.cpp, строка 675 · function

```
void SABImage::AdjustZoomForFootageInDualView(double InFootageAspect) const
```

AST · строки 675–708

```
685 Вызывает check(ViewMode == EABImageViewMode::ABSide)
687 Объявляет — const FVector2f WidgetGeom = GetCachedGeometry().GetLocalSize();
689 Если (WidgetGeom.X > 0)
691   Объявляет — double FullWidgetAspect = WidgetGeom.Y / WidgetGeom.X;
692   Объявляет — double DualWidgetAspect = WidgetGeom.Y / (WidgetGeom.X / 2);
694   Если (InFootageAspect > FullWidgetAspect)
696     Объявляет — double ScaleFactor = 1;
698     Если (InFootageAspect < DualWidgetAspect)
700       Записывает в ScaleFactor значение DualWidgetAspect / InFootageAspect
703     Обновляет ScaleFactor операцией /= с 2
705     Вызывает OnViewChanged.Broadcast(FBox2f(FVector2f(0.5 - ScaleFactor / 2, 0.5 - ScaleFactor / 2), FVector2f(0.5 + ScaleFactor / 2, 0.5 + ScaleFactor / 2)))
```

<a id="sym-482053"></a>

## STrackerImageViewer::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 19 · function

```
void STrackerImageViewer::Construct(const FArguments & InArgs)
```

AST · строки 19–39

```
21 Записывает в PointSize значение 5.f
22 Записывает в bShouldDrawPoints значение InArgs._ShouldDrawPoints
23 Записывает в bShouldDrawCurves значение InArgs._ShouldDrawCurves
25 Записывает в DefaultCurvesColor значение InArgs._DefaultCurvesColor
26 Записывает в DefaultPointsColor значение InArgs._DefaultPointsColor
27 Записывает в HighlightedColor значение InArgs._HighlightedColor
28 Записывает в SelectedColor значение InArgs._SelectedColor
29 Записывает в DeactivatedColor значение InArgs._DeactivatedColor
31 Вызывает OnGeometryChanged.AddSP(this, &STrackerImageViewer::UpdateDisplayedDataForWidget)
33 Вызывает SABImage::Construct(SABImage::FArguments() .Image(InArgs._Image))
36 Вызывает CVarShowFullCurve.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateSP(this, &STrackerImageViewer::UpdatePointPositionFullCurve))
38 Вызывает SetCursor(EMouseCursor::Default)
```

<a id="sym-482054"></a>

## STrackerImageViewer::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 41 · function

```
FReply STrackerImageViewer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 41–80

```
43 Объявляет — FReply Reply = FReply::Unhandled();
45 Если (!DragOperation.IsSet())
47   Если (CanEditCurvesAndPoints() && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && !bIsPanning)
49     Объявляет — FVector2D MousePosition = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
51     Объявляет — bool bMakingSelection = ResolveSelectionForMouseClick(InMouseEvent, MousePosition);
52     Объявляет — bool bManipulationInitiated = SetManipulationStateForMouseClick(InMouseEvent, MousePosition);
54     Если (!bMakingSelection && !bManipulationInitiated)
56       Вызывает ViewState.SelectedPointIds.Empty()
57       Вызывает ViewState.SelectedCurveNames.Empty()
60     Вызывает CurveDataController->SetCurveSelection(ViewState.SelectedCurveNames, false)
62     Записывает в Reply значение FReply::Handled()
64   Иначе
66     Записывает в Reply значение SABImage::OnMouseButtonDown(InGeometry, InMouseEvent)
70 Если (Reply.IsEventHandled())
72   Вызывает Reply.CaptureMouse(SharedThis(this))
74 Иначе
74   Если (InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
76     Записывает в Reply значение FReply::Handled()
79 Возвращает Reply
```

<a id="sym-482055"></a>

## STrackerImageViewer::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 82 · function

```
FReply STrackerImageViewer::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 82–135

```
84 Объявляет — FReply Reply = FReply::Unhandled();
86 Объявляет — bool bWasPanning = bIsPanning;
88 Если (DragOperation.IsSet())
90   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
92     Если (DragOperation->IsDragging())
94       Вызывает DragOperation->DragImpl->OnEndDrag()
97     Вызывает DragOperation.Reset()
99     Записывает в Reply значение FReply::Handled()
102 Иначе
102   Если (CanEditCurvesAndPoints() && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && !bIsPanning)
104     Если (InMouseEvent.IsControlDown())
106       Объявляет — FVector2D LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
107       Вызывает AddRemoveKey(LocalMouse, true)
109     Иначе
109       Если (InMouseEvent.IsAltDown())
111         Объявляет — FVector2D LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
112         Вызывает AddRemoveKey(LocalMouse, false)
115     Записывает в Reply значение FReply::Handled()
117   Иначе
119     Записывает в Reply значение SABImage::OnMouseButtonUp(InGeometry, InMouseEvent)
124 Если (bWasPanning && !bIsPanning)
126   Вызывает UpdateDisplayedDataForWidget()
129 Если (Reply.IsEventHandled())
131   Вызывает Reply.ReleaseMouseCapture()
134 Возвращает Reply
```

<a id="sym-482056"></a>

## STrackerImageViewer::OnMouseMove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 137 · function

```
FReply STrackerImageViewer::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 137–173

```
139 Объявляет — FReply RetVal = FReply::Handled();
140 Если (!bIsPanning && CanEditCurvesAndPoints())
142   Объявляет — FVector2D LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
144   Если (DragOperation.IsSet())
146     Объявляет — FVector2D InitialPosition = DragOperation->GetInitialPosition();
148     Если (!DragOperation->IsDragging() && DragOperation->AttemptDragStart(InMouseEvent))
150       Вызывает DragOperation->DragImpl->OnBeginDrag(LocalMouse, InMouseEvent)
152     Иначе
152       Если (DragOperation->IsDragging())
154         Вызывает DragOperation->DragImpl->OnDrag(LocalMouse, InMouseEvent)
157     Возвращает RetVal
159   Иначе
161     Вызывает ResolveHighlightingForMouseMove(LocalMouse)
165 Записывает в RetVal значение SABImage::OnMouseMove(InGeometry, InMouseEvent)
167 Если (bIsPanning)
169   Вызывает UpdateDisplayedDataForWidget()
172 Возвращает RetVal
```

<a id="sym-482057"></a>

## STrackerImageViewer::OnMouseWheel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 175 · function

```
FReply STrackerImageViewer::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 175–182

```
177 Объявляет — FReply RetVal = SABImage::OnMouseWheel(InGeometry, InMouseEvent);
179 Вызывает UpdateDisplayedDataForWidget()
181 Возвращает RetVal
```

<a id="sym-482058"></a>

## STrackerImageViewer::OnKeyDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 184 · function

```
FReply STrackerImageViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 184–196

```
186 Если (CanEditCurvesAndPoints())
188   Если (InKeyEvent.GetKey() == EKeys::Escape)
190     Вызывает ViewState.SelectedPointIds.Empty()
191     Возвращает FReply::Handled()
195 Возвращает SMetaHumanImageViewer::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-482059"></a>

## STrackerImageViewer::OnPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 198 · function

```
int32 STrackerImageViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 198–228

```
202 Объявляет — int32 LayerId = SABImage::OnPaint(InArgs, InAllottedGeometry, InWidgetClippingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled);
204 Если (IsSingleView())
206   Если (bShouldDrawPoints.Get())
208     Вызывает DrawControlVertices(OutDrawElements, LayerId + 1, InAllottedGeometry)
211   Если (bShouldDrawCurves.Get())
213     Вызывает DrawTrackingCurves(OutDrawElements, LayerId + 1, InAllottedGeometry)
215     Если (CVarShowFullCurve->GetBool())
217       Вызывает DrawTrackingCurvesFromAllPoints(OutDrawElements, LayerId + 1, InAllottedGeometry)
221   Если (DragOperation.IsSet())
223     Вызывает DragOperation->DragImpl->OnDragOperationPaint(InAllottedGeometry, OutDrawElements, LayerId + 1)
227 Возвращает LayerId
```

<a id="sym-482060"></a>

## STrackerImageViewer::ContainsData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 230 · function

```
bool STrackerImageViewer::ContainsData() const
```

AST · строки 230–241

```
232 Объявляет — bool bContainsData = false;
234 Объявляет — const UMetaHumanContourData* ContourData = CurveDataController.IsValid() ? CurveDataController->GetContourData() : nullptr;
235 Если (ContourData)
237   Записывает в bContainsData значение ContourData->FrameTrackingContourData.ContainsData()
240 Возвращает bContainsData
```

<a id="sym-482061"></a>

## STrackerImageViewer::SetTrackerImageSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 243 · function

```
void STrackerImageViewer::SetTrackerImageSize(const FIntPoint & InTrackerImageSize)
```

AST · строки 243–247

```
245 Записывает в TrackerImageSize значение FVector2D(InTrackerImageSize.X, InTrackerImageSize.Y)
246 Вызывает UpdateDisplayedDataForWidget()
```

<a id="sym-482062"></a>

## STrackerImageViewer::ResetTrackerImageScreenRect

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 249 · function

```
void STrackerImageViewer::ResetTrackerImageScreenRect(const FBox2D & InTrackerScreenRect)
```

AST · строки 249–261

```
251 Если (InTrackerScreenRect.bIsValid)
253   Записывает в TrackerImageRect значение InTrackerScreenRect
255 Иначе
257   Записывает в TrackerImageRect значение FBox2D{ FVector2D::ZeroVector, Geometry.GetLocalSize() }
260 Вызывает UpdateDisplayedDataForWidget()
```

<a id="sym-482063"></a>

## STrackerImageViewer::UpdateCurveSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 263 · function

```
void STrackerImageViewer::UpdateCurveSelection(bool bClearPointSelection)
```

AST · строки 263–286

```
265 Вызывает ViewState.SelectedCurveNames.Empty()
267 Если (bClearPointSelection)
269   Вызывает ViewState.SelectedPointIds.Empty()
272 Если (CurveDataController.IsValid())
274   Записывает в ViewState.SelectedCurveNames значение CurveDataController->GetContourData()->GetSelectedCurves()
276   Перебор — for (const FString& Name : ViewState.SelectedCurveNames)
278     Если (CurveDataController->GetContourData()->ContourIsVisible(Name))
280       Вызывает ViewState.SelectedPointIds.Append(CurveDataController->GetPointIdsWithEndPointsForCurve(Name))
284   Вызывает UpdateDisplayedDataForWidget()
```

<a id="sym-482064"></a>

## STrackerImageViewer::SetDataControllerForCurrentFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 288 · function

```
void STrackerImageViewer::SetDataControllerForCurrentFrame(const TSharedPtr<FMetaHumanCurveDataController> InCurveDataController)
```

AST · строки 288–309

```
290 Если (CurveDataController.IsValid())
293   Вызывает CurveDataController->GetCurvesSelectedDelegate().RemoveAll(this)
294   Вызывает CurveDataController->TriggerContourUpdate().RemoveAll(this)
295   Вызывает CurveDataController->ViewportPointSelectionRetrieverDelegate().Unbind()
298 Записывает в ViewState значение FViewerStatesForFrame()
299 Записывает в CurveDataController значение InCurveDataController
301 Если (CurveDataController)
303   Вызывает CurveDataController->TriggerContourUpdate().AddSP(this, &STrackerImageViewer::UpdateDisplayedDataForWidget)
304   Вызывает CurveDataController->GetCurvesSelectedDelegate().AddSP(this, &STrackerImageViewer::UpdateCurveSelection)
305   Вызывает CurveDataController->ViewportPointSelectionRetrieverDelegate().BindSP(this, &STrackerImageViewer::GetViewportSelectedPointIds)
308 Вызывает UpdateDisplayedDataForWidget()
```

<a id="sym-482065"></a>

## STrackerImageViewer::SetEditCurvesAndPointsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 311 · function

```
void STrackerImageViewer::SetEditCurvesAndPointsEnabled(bool bInCanEdit)
```

Выполняет присваивание bCanEditPointsAndCurves из bInCanEdit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в bCanEditPointsAndCurves значение bInCanEdit
```

<a id="sym-482066"></a>

## STrackerImageViewer::SetCurvesColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 316 · function

```
void STrackerImageViewer::SetCurvesColor(FLinearColor InColor)
```

Выполняет присваивание DefaultCurvesColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–319

```
318 Записывает в DefaultCurvesColor значение InColor
```

<a id="sym-482067"></a>

## STrackerImageViewer::SetPointsColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 321 · function

```
void STrackerImageViewer::SetPointsColor(FLinearColor InColor)
```

Выполняет присваивание DefaultPointsColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в DefaultPointsColor значение InColor
```

<a id="sym-482068"></a>

## STrackerImageViewer::SetPointsSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 326 · function

```
void STrackerImageViewer::SetPointsSize(float InSize)
```

Выполняет присваивание PointSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в PointSize значение InSize
```

<a id="sym-482069"></a>

## STrackerImageViewer::ResetView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 331 · function

```
void STrackerImageViewer::ResetView()
```

AST · строки 331–335

```
333 Вызывает SMetaHumanImageViewer::ResetView()
334 Вызывает UpdateDisplayedDataForWidget()
```

<a id="sym-482070"></a>

## STrackerImageViewer::UpdateDisplayedDataForWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 337 · function

```
void STrackerImageViewer::UpdateDisplayedDataForWidget()
```

AST · строки 337–374

```
339 Если (CurveDataController.IsValid())
341   Объявляет — FBox2D UV = GetImageAttribute().Get()->GetUVRegion();
342   Объявляет — FVector2D WidgetSize = GetPaintSpaceGeometry().GetLocalSize();
344   Вызывает ViewState.SplineDensePoints.Empty()
345   Записывает в ViewState.SplineDensePointsImageSpace значение CurveDataController->GetDensePointsForVisibleCurves()
346   Перебор — for (TPair<FString, TArray<FVector2D>>& DensePoints : ViewState.SplineDensePointsImageSpace)
348     Объявляет — TArray<FVector2D> WidgetSpacePoints;
349     Перебор — for (const FVector2D& Point : DensePoints.Value)
351       Вызывает WidgetSpacePoints.Add(GetPointPositionOnScreen(Point, UV, WidgetSize))
353     Вызывает ViewState.SplineDensePoints.Add(DensePoints.Key, WidgetSpacePoints)
356   Записывает в ViewState.ControlVerticesForDraw значение CurveDataController->GetAllVisibleControlVertices()
357   Перебор — for (FControlVertex& Point : ViewState.ControlVerticesForDraw)
359     Записывает в Point.PointPosition значение GetPointPositionOnScreen(Point.PointPosition, UV, WidgetSize)
360     Записывает в Point.LinePoints значение GetPointAtPosition(Point.PointPosition)
363   Если (CVarShowFullCurve->GetBool())
365     Вызывает UpdatePointPositionFullCurve(nullptr)
368 Иначе
370   Вызывает ViewState.SplineDensePointsImageSpace.Empty()
371   Вызывает ViewState.SplineDensePoints.Empty()
372   Вызывает ViewState.ControlVerticesForDraw.Empty()
```

<a id="sym-482071"></a>

## STrackerImageViewer::UpdatePointPositionFullCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 377 · function

```
void STrackerImageViewer::UpdatePointPositionFullCurve(IConsoleVariable * InVar)
```

AST · строки 377–396

```
379 Если (CurveDataController.IsValid())
381   Объявляет — FBox2D UV = GetImageAttribute().Get()->GetUVRegion();
382   Объявляет — FVector2D WidgetSize = GetPaintSpaceGeometry().GetLocalSize();
384   Вызывает ViewState.AllDensePointsForSplines.Empty()
385   Объявляет — TMap<FString, TArray<FVector2D>> DenseSplinePoints = CurveDataController->GetFullSplineDataForVisibleCurves();
386   Перебор — for (const TPair<FString, TArray<FVector2D>>& DensePoints : DenseSplinePoints)
388     Объявляет — TArray<FVector2D> WidgetSpacePoints;
389     Перебор — for (const FVector2D& Point : DensePoints.Value)
391       Вызывает WidgetSpacePoints.Add(GetPointPositionOnScreen(Point, UV, WidgetSize))
393     Вызывает ViewState.AllDensePointsForSplines.Add(DensePoints.Key, WidgetSpacePoints)
```

<a id="sym-482072"></a>

## STrackerImageViewer::AddRemoveKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 398 · function

```
void STrackerImageViewer::AddRemoveKey(const FVector2D & InMousePos,bool bAdd)
```

AST · строки 398–409

```
400 Объявляет — TPair<FString, FVector2D> ClosestInsertionData = GetClosestInsertionPosition(InMousePos, DistanceToCurveForHighlighting);
402 Если (!ClosestInsertionData.Key.IsEmpty())
404   Если (CurveDataController->AddRemoveKey(ClosestInsertionData.Value, ClosestInsertionData.Key, bAdd))
406     Вызывает UpdateCurveSelection(false)
```

<a id="sym-482073"></a>

## STrackerImageViewer::CanEditCurvesAndPoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 411 · function

```
bool STrackerImageViewer::CanEditCurvesAndPoints() const
```

AST · строки 411–414

```
413 Возвращает CurveDataController && bCanEditPointsAndCurves && IsSingleView() && GetNavigationMode() == EABImageNavigationMode::TwoD
```

<a id="sym-482074"></a>

## STrackerImageViewer::GetPointPositionOnScreen

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 416 · function

```
FVector2D STrackerImageViewer::GetPointPositionOnScreen(const FVector2D & InImagePosition,const FBox2D & InUV,const FVector2D & InWidgetSize) const
```

AST · строки 416–432

```
423 Объявляет — FVector2D OffsetPos = InImagePosition;
424 Обновляет OffsetPos операцией -= с TrackerImageSize / 2.0
425 Обновляет OffsetPos операцией *= с TrackerImageRect.GetSize().X / TrackerImageSize.X
426 Обновляет OffsetPos операцией += с TrackerImageRect.GetCenter()
428 Обновляет OffsetPos операцией /= с InWidgetSize
429 Обновляет OffsetPos операцией -= с InUV.Min
430 Обновляет OffsetPos операцией *= с InWidgetSize / (InUV.Max - InUV.Min)
431 Возвращает OffsetPos
```

<a id="sym-482075"></a>

## STrackerImageViewer::GetPointPositionOnImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 434 · function

```
FVector2D STrackerImageViewer::GetPointPositionOnImage(const FVector2D & InScreenPosition,bool bUseImageUV) const
```

AST · строки 434–456

```
437 Объявляет — FBox2D UV = FBox2D(FVector2D(0.0, 0.0), FVector2D(1.0, 1.0));
439 Если (bUseImageUV)
441   Записывает в UV значение GetImageAttribute().Get()->GetUVRegion()
444 Объявляет — FVector2D WidgetSize = GetPaintSpaceGeometry().GetLocalSize();
445 Объявляет — FVector2D OffsetPos = InScreenPosition;
447 Обновляет OffsetPos операцией /= с WidgetSize / (UV.Max - UV.Min)
448 Обновляет OffsetPos операцией += с UV.Min
449 Обновляет OffsetPos операцией *= с WidgetSize
451 Обновляет OffsetPos операцией -= с TrackerImageRect.GetCenter()
452 Обновляет OffsetPos операцией /= с TrackerImageRect.GetSize().X / TrackerImageSize.X
453 Обновляет OffsetPos операцией += с TrackerImageSize / 2.0
455 Возвращает OffsetPos
```

<a id="sym-482076"></a>

## STrackerImageViewer::GetViewportSelectedPointIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 458 · function

```
TSet<int32> & STrackerImageViewer::GetViewportSelectedPointIds()
```

Границы Ctags · строки 458–461

```
460 Возвращает ViewState.SelectedPointIds
```

<a id="sym-482077"></a>

## STrackerImageViewer::GetPointColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 463 · function

```
FLinearColor STrackerImageViewer::GetPointColor(const int32 InPointID) const
```

AST · строки 463–491

```
466 Если (InPointID == ViewState.HighlightedPointID)
468   Возвращает HighlightedColor
471 Объявляет — FLinearColor Color = DefaultPointsColor;
472 Объявляет — TArray<FString> CurveNames = CurveDataController->GetCurveNamesForPointId(InPointID);
473 Объявляет — bool bActive = false;
475 Перебор — for (const FString& CurveName : CurveNames)
477   Объявляет — const TPair<bool, bool> SelectedAndActiveStatus = CurveDataController->GetCurveSelectedAndActiveStatus(CurveName);
478   Обновляет bActive операцией |= с SelectedAndActiveStatus.Value
481 Если (ViewState.SelectedPointIds.Contains(InPointID))
483   Записывает в Color значение SelectedColor
485 Иначе
485   Если (!bActive)
487     Записывает в Color значение DeactivatedColor
490 Возвращает Color
```

<a id="sym-482078"></a>

## STrackerImageViewer::GetCurveColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 493 · function

```
FLinearColor STrackerImageViewer::GetCurveColor(const FString & InCurveName) const
```

AST · строки 493–512

```
495 Объявляет — FLinearColor Color = DefaultCurvesColor;
496 Объявляет — const TPair<bool, bool> SelectedActiveState = CurveDataController->GetCurveSelectedAndActiveStatus(InCurveName);
498 Если (InCurveName == ViewState.HighlightedCurveName)
500   Записывает в Color значение HighlightedColor
502 Иначе
502   Если (SelectedActiveState.Key)
504     Записывает в Color значение SelectedColor
506   Иначе
506     Если (!SelectedActiveState.Value)
508       Записывает в Color значение DeactivatedColor
511 Возвращает Color
```

<a id="sym-482079"></a>

## STrackerImageViewer::GetClosestInsertionPosition

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 514 · function

```
TPair<FString,FVector2D> STrackerImageViewer::GetClosestInsertionPosition(const FVector2D & InMousePosition,const float InDistanceToCheck) const
```

AST · строки 514–555

```
516 Объявляет — FString CurveName;
517 Объявляет — FVector2D ClosestCurveInsertionPoint;
518 Объявляет — float RefinedSmallestDistance = TNumericLimits<float>::Max();
520 Объявляет — FVector2D MouseImagePosition = GetPointPositionOnImage(InMousePosition);
521 Объявляет — TMap<FString, int32> ClosestPoints = GetClosestSplinePointOnCurves(InMousePosition, InDistanceToCheck);
523 Перебор — for (const TPair<FString, int32>& PairData : ClosestPoints)
525   Объявляет — TArray<FVector2D> Points = ViewState.SplineDensePointsImageSpace[PairData.Key];
526   Объявляет — int32 Itr = PairData.Value;
528   Если (Itr > 0)
530     Объявляет — const FVector2D ClosestPointToSegment = FMath::ClosestPointOnSegment2D(MouseImagePosition, Points[Itr - 1], Points[Itr]);
531     Объявляет — const double Distance = FVector2D::Distance(MouseImagePosition, ClosestPointToSegment);
533     Если (Distance < RefinedSmallestDistance && Distance < InDistanceToCheck)
535       Записывает в RefinedSmallestDistance значение Distance
536       Записывает в CurveName значение PairData.Key
537       Записывает в ClosestCurveInsertionPoint значение ClosestPointToSegment
540   Если (Itr < Points.Num() - 1)
542     Объявляет — const FVector2D ClosestPointToSegment = FMath::ClosestPointOnSegment2D(MouseImagePosition, Points[Itr + 1], Points[Itr]);
543     Объявляет — const double Distance = FVector2D::Distance(MouseImagePosition, ClosestPointToSegment);
545     Если (Distance < RefinedSmallestDistance && Distance < InDistanceToCheck)
547       Записывает в RefinedSmallestDistance значение Distance
548       Записывает в CurveName значение PairData.Key
549       Записывает в ClosestCurveInsertionPoint значение ClosestPointToSegment
554 Возвращает { CurveName, ClosestCurveInsertionPoint }
```

<a id="sym-482080"></a>

## STrackerImageViewer::GetClosestSplinePointOnCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 557 · function

```
TMap<FString,int32> STrackerImageViewer::GetClosestSplinePointOnCurves(const FVector2D & InMousePosition,const float InDistanceToCheck) const
```

AST · строки 557–587

```
559 Объявляет — TMap<FString, int32> ClosestPoints;
562 Объявляет — FVector2D MouseImagePosition = GetPointPositionOnImage(InMousePosition);
563 Перебор — for (const TPair<FString, TArray<FVector2D>>& DenseCurveData : ViewState.SplineDensePointsImageSpace)
565   Объявляет — float SmallestDistance = TNumericLimits<float>::Max();
566   Объявляет — int32 ClosestPointIterator = -1;
567   Объявляет — int32 PointIterator = -1;
569   Перебор — for (const FVector2D& Point : DenseCurveData.Value)
571     Операция — ++PointIterator
572     Объявляет — double CalcDistance = FVector2D::Distance(MouseImagePosition, Point);
573     Если (CalcDistance < SmallestDistance)
575       Записывает в SmallestDistance значение CalcDistance
576       Записывает в ClosestPointIterator значение PointIterator
580   Если (ClosestPointIterator != -1)
582     Вызывает ClosestPoints.Add(DenseCurveData.Key, ClosestPointIterator)
586 Возвращает ClosestPoints
```

<a id="sym-482081"></a>

## STrackerImageViewer::DrawControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 589 · function

```
void STrackerImageViewer::DrawControlVertices(FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FGeometry & AllottedGeometry) const
```

AST · строки 589–599

```
591 Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry();
592 Объявляет — FSlateFontInfo SummaryFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
594 Перебор — for (const FControlVertex& Point : ViewState.ControlVerticesForDraw)
596   Объявляет — FLinearColor Color = GetPointColor(Point.PointId);
597   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, MyGeometry, Point.LinePoints, ESlateDrawEffect::None, Color, true, 2.f)
```

<a id="sym-482082"></a>

## STrackerImageViewer::DrawTrackingCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 601 · function

```
void STrackerImageViewer::DrawTrackingCurves(FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FGeometry & AllottedGeometry) const
```

AST · строки 601–613

```
603 Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry();
605 Перебор — for(const TPair<FString, TArray<FVector2D>>& Points : ViewState.SplineDensePoints)
607   Если (Points.Value.Num() > 1)
609     Объявляет — FLinearColor Color = GetCurveColor(Points.Key);
610     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, MyGeometry, Points.Value, ESlateDrawEffect::None, Color, true, 1.5f)
```

<a id="sym-482083"></a>

## STrackerImageViewer::DrawTrackingCurvesFromAllPoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 616 · function

```
void STrackerImageViewer::DrawTrackingCurvesFromAllPoints(FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FGeometry & AllottedGeometry) const
```

AST · строки 616–628

```
618 Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry();
620 Перебор — for (const TPair<FString, TArray<FVector2D>>& Points : ViewState.AllDensePointsForSplines)
622   Если (Points.Value.Num() > 1)
624     Объявляет — FLinearColor Color = FLinearColor::Blue;
625     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InLayerId, MyGeometry, Points.Value, ESlateDrawEffect::None, Color, true, 1.5f)
```

<a id="sym-482084"></a>

## STrackerImageViewer::ResolveHighlightingForMouseMove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 630 · function

```
void STrackerImageViewer::ResolveHighlightingForMouseMove(const FVector2D & InMousePosition)
```

AST · строки 630–645

```
632 Вызывает ViewState.HighlightedCurveName.Empty()
633 Записывает в ViewState.HighlightedPointID значение 0
635 Объявляет — bool bCheckCurveHighlight = bShouldDrawCurves.Get();
636 Если (bShouldDrawPoints.Get())
638   Обновляет bCheckCurveHighlight операцией &= с !SetHighlightingFromPoint(InMousePosition)
641 Если (bCheckCurveHighlight)
643   Вызывает SetHighlightingFromCurve(InMousePosition)
```

<a id="sym-482085"></a>

## STrackerImageViewer::ResolveSelectionFromMarquee

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 647 · function

```
void STrackerImageViewer::ResolveSelectionFromMarquee(const FSlateRect & InSelectionMarquee)
```

AST · строки 647–664

```
649 Вызывает ViewState.SelectedPointIds.Empty()
650 Вызывает ViewState.SelectedCurveNames.Empty()
652 Если (bShouldDrawCurves.Get() || bShouldDrawPoints.Get())
654   Перебор — for (const FControlVertex& Point : ViewState.ControlVerticesForDraw)
656     Если (InSelectionMarquee.ContainsPoint(Point.PointPosition))
658       Вызывает ViewState.SelectedPointIds.Add(Point.PointId)
662   Вызывает CurveDataController->ResolveCurveSelectionFromSelectedPoints(ViewState.SelectedPointIds)
```

<a id="sym-482086"></a>

## STrackerImageViewer::PopulateSelectionListForMouseClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 666 · function

```
void STrackerImageViewer::PopulateSelectionListForMouseClick()
```

AST · строки 666–702

```
668 Объявляет — bool bSelectionHandledForCurves = false;
669 Если (ViewState.SelectedCurveNames.Contains(ViewState.HighlightedCurveName))
671   Вызывает ViewState.SelectedCurveNames.Remove(ViewState.HighlightedCurveName)
672   Перебор — for(const int32 ID : CurveDataController->GetPointIdsWithEndPointsForCurve((ViewState.HighlightedCurveName)))
674     Вызывает ViewState.SelectedPointIds.Remove(ID)
676   Записывает в bSelectionHandledForCurves значение true
678 Иначе
678   Если (!ViewState.HighlightedCurveName.IsEmpty())
680     Вызывает ViewState.SelectedCurveNames.Add(ViewState.HighlightedCurveName)
681     Вызывает ViewState.SelectedPointIds.Append(CurveDataController->GetPointIdsWithEndPointsForCurve(ViewState.HighlightedCurveName))
683     Записывает в bSelectionHandledForCurves значение true
686 Если (!bSelectionHandledForCurves)
688   Если (ViewState.SelectedPointIds.Contains(ViewState.HighlightedPointID))
690     Вызывает ViewState.SelectedPointIds.Remove(ViewState.HighlightedPointID)
691     Перебор — for(const FString& CurveName : CurveDataController->GetCurveNamesForPointId(ViewState.HighlightedPointID))
693       Вызывает ViewState.SelectedCurveNames.Remove(CurveName)
696   Иначе
696     Если (ViewState.HighlightedPointID > 0)
698       Вызывает ViewState.SelectedPointIds.Add(ViewState.HighlightedPointID)
699       Вызывает CurveDataController->ResolveCurveSelectionFromSelectedPoints(ViewState.SelectedPointIds)
```

<a id="sym-482087"></a>

## STrackerImageViewer::GetPointAtPosition

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 704 · function

```
TArray<FVector2D> STrackerImageViewer::GetPointAtPosition(const FVector2D & InScreenPosition) const
```

AST · строки 704–715

```
706 Объявляет — const UE::Geometry::TPolygon2<float> Poly = UE::Geometry::FPolygon2f::MakeCircle(PointSize, LinesPerCircle);
707 Объявляет — TArray<FVector2D> Point;
708 Вызывает Point.Reserve(Poly.GetVertices().Num())
709 Перебор — for(const UE::Math::TVector2<float>& Vert : Poly.GetVertices())
711   Вызывает Point.Add(FVector2D(Vert.X, Vert.Y) + InScreenPosition)
714 Возвращает Point
```

<a id="sym-482088"></a>

## STrackerImageViewer::SetHighlightingFromPoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 717 · function

```
bool STrackerImageViewer::SetHighlightingFromPoint(const FVector2D & InMousePos)
```

AST · строки 717–735

```
719 Перебор — for(const FControlVertex& Point : ViewState.ControlVerticesForDraw)
721   Если (FVector2D::Distance(InMousePos, Point.PointPosition) < PointSize + 1)
723     Записывает в ViewState.HighlightedPointID значение Point.PointId
725     Если (Point.bIsSinglePointCurve)
727       Записывает в ViewState.HighlightedCurveName значение Point.CurveNames.Last()
730     Возвращает true
734 Возвращает false
```

<a id="sym-482089"></a>

## STrackerImageViewer::SetHighlightingFromCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 737 · function

```
bool STrackerImageViewer::SetHighlightingFromCurve(const FVector2D & InMousePos)
```

AST · строки 737–749

```
739 Объявляет — bool bSuccess = false;
740 Объявляет — TPair<FString, FVector2D> CurveInsertionData = GetClosestInsertionPosition(InMousePos, DistanceToCurveForHighlighting);
742 Если (!CurveInsertionData.Key.IsEmpty())
744   Записывает в ViewState.HighlightedCurveName значение CurveInsertionData.Key
745   Записывает в bSuccess значение true
748 Возвращает bSuccess
```

<a id="sym-482090"></a>

## STrackerImageViewer::ResolveSelectionForMouseClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 751 · function

```
bool STrackerImageViewer::ResolveSelectionForMouseClick(const FPointerEvent & InMouseEvent,const FVector2D & InMousePos)
```

AST · строки 751–779

```
753 Объявляет — bool bIsSelecting = false;
755 Если (InMouseEvent.IsShiftDown())
757   Вызывает PopulateSelectionListForMouseClick()
758   Записывает в bIsSelecting значение true
760 Иначе
760   Если (!ViewState.HighlightedCurveName.IsEmpty() && !ViewState.SelectedCurveNames.Contains(ViewState.HighlightedCurveName))
762     Вызывает ViewState.SelectedCurveNames.Empty()
763     Вызывает ViewState.SelectedPointIds.Empty()
765     Вызывает ViewState.SelectedCurveNames.Add(ViewState.HighlightedCurveName)
766     Вызывает ViewState.SelectedPointIds.Append(CurveDataController->GetPointIdsWithEndPointsForCurve(ViewState.HighlightedCurveName))
768     Записывает в bIsSelecting значение true
770   Иначе
770     Если (ViewState.HighlightedPointID > 0 && !ViewState.SelectedPointIds.Contains(ViewState.HighlightedPointID))
772       Вызывает ViewState.SelectedCurveNames.Empty()
773       Вызывает ViewState.SelectedPointIds.Empty()
774       Вызывает ViewState.SelectedPointIds.Add(ViewState.HighlightedPointID)
775       Записывает в bIsSelecting значение true
778 Возвращает bIsSelecting
```

<a id="sym-482091"></a>

## STrackerImageViewer::SetManipulationStateForMouseClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/STrackerImageViewer.cpp, строка 781 · function

```
bool STrackerImageViewer::SetManipulationStateForMouseClick(const FPointerEvent & InMouseEvent,const FVector2D & InMousePos)
```

AST · строки 781–818

```
783 Объявляет — bool bClickedOnSelectedCurve = ViewState.SelectedCurveNames.Contains(ViewState.HighlightedCurveName);
784 Объявляет — bool bClickedOnSelectedPoint = ViewState.SelectedPointIds.Contains(ViewState.HighlightedPointID);
785 Объявляет — bool bMovingPoints = bClickedOnSelectedPoint && !InMouseEvent.IsControlDown() && !InMouseEvent.GetModifierKeys().AnyModifiersDown();
786 Объявляет — bool bMovingCurves = bClickedOnSelectedCurve && !InMouseEvent.IsControlDown() && !InMouseEvent.GetModifierKeys().AnyModifiersDown();
787 Объявляет — bool bMovingSelectionMarque = (!bMovingPoints && !bMovingCurves) && InMouseEvent.IsShiftDown();
789 Если (bMovingPoints)
791   Объявляет — TUniquePtr<FMetaHumanPointDragOperation> KeyDrag = MakeUnique<FMetaHumanPointDragOperation>();
792   Вызывает KeyDrag->Initialize(CurveDataController, ViewState.SelectedPointIds)
793   Вызывает KeyDrag->OnGetPostionOnImageDelegate.BindSP(this, &STrackerImageViewer::GetPointPositionOnImage)
795   Записывает в DragOperation значение FMetaHumanCurveEditorDelayedDrag(InMousePos, InMouseEvent.GetEffectingButton())
796   Записывает в DragOperation->DragImpl значение MoveTemp(KeyDrag)
798 Иначе
798   Если (bMovingCurves)
800     Объявляет — TUniquePtr<FMetaHumanPointDragOperation> KeyDrag = MakeUnique<FMetaHumanPointDragOperation>();
801     Вызывает KeyDrag->Initialize(CurveDataController, ViewState.SelectedPointIds)
802     Вызывает KeyDrag->OnGetPostionOnImageDelegate.BindSP(this, &STrackerImageViewer::GetPointPositionOnImage)
804     Записывает в DragOperation значение FMetaHumanCurveEditorDelayedDrag(InMousePos, InMouseEvent.GetEffectingButton())
805     Записывает в DragOperation->DragImpl значение MoveTemp(KeyDrag)
807   Иначе
807     Если (bMovingSelectionMarque)
809       Объявляет — TUniquePtr<FMetaHumanMarqueSelectOperation> DrawMarque = MakeUnique<FMetaHumanMarqueSelectOperation>();
810       Вызывает DrawMarque->Initialize(CurveDataController)
811       Вызывает DrawMarque->ResolveMarqueeSelectionDelegate.BindSP(this, &STrackerImageViewer::ResolveSelectionFromMarquee)
813       Записывает в DragOperation значение FMetaHumanCurveEditorDelayedDrag(InMousePos, InMouseEvent.GetEffectingButton())
814       Записывает в DragOperation->DragImpl значение MoveTemp(DrawMarque)
817 Возвращает bMovingPoints || bMovingCurves || bMovingSelectionMarque
```

<a id="sym-482092"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 9 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FVector2D,FOnGetPositionOnImage,const FVector2D &,bool bUseImageUV)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector2D,FOnGetPositionOnImage,const FVector2D &,bool bUseImageUV). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-482093"></a>

## IMetaHumanEditorDragOperation::~IMetaHumanEditorDragOperation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 15 · prototype

```
IMetaHumanEditorDragOperation::~IMetaHumanEditorDragOperation()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-482094"></a>

## IMetaHumanEditorDragOperation::OnBeginDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 16 · prototype

```
void IMetaHumanEditorDragOperation::OnBeginDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-482095"></a>

## IMetaHumanEditorDragOperation::OnDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 17 · prototype

```
void IMetaHumanEditorDragOperation::OnDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-482096"></a>

## IMetaHumanEditorDragOperation::OnEndDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 18 · prototype

```
void IMetaHumanEditorDragOperation::OnEndDrag()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-482097"></a>

## IMetaHumanEditorDragOperation::OnDragOperationPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 19 · prototype

```
void IMetaHumanEditorDragOperation::OnDragOperationPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-482098"></a>

## FMetaHumanPointDragOperation::OnBeginDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 26 · prototype

```
void FMetaHumanPointDragOperation::OnBeginDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481978)

<a id="sym-482099"></a>

## FMetaHumanPointDragOperation::OnDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 27 · prototype

```
void FMetaHumanPointDragOperation::OnDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481979)

<a id="sym-482100"></a>

## FMetaHumanPointDragOperation::OnEndDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 28 · prototype

```
void FMetaHumanPointDragOperation::OnEndDrag()
```

[Разбор связанной реализации](symbols-0482.md#sym-481980)

<a id="sym-482101"></a>

## FMetaHumanPointDragOperation::OnDragOperationPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 29 · prototype

```
void FMetaHumanPointDragOperation::OnDragOperationPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

[Разбор связанной реализации](symbols-0482.md#sym-481981)

<a id="sym-482102"></a>

## FMetaHumanPointDragOperation::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 31 · prototype

```
void FMetaHumanPointDragOperation::Initialize(TSharedPtr<class FMetaHumanCurveDataController> InCurveDataController,const TSet<int32> & InSelectedIds)
```

[Разбор связанной реализации](symbols-0482.md#sym-481977)

<a id="sym-482103"></a>

## FMetaHumanMarqueSelectOperation::OnBeginDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 50 · prototype

```
void FMetaHumanMarqueSelectOperation::OnBeginDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481983)

<a id="sym-482104"></a>

## FMetaHumanMarqueSelectOperation::OnDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 51 · prototype

```
void FMetaHumanMarqueSelectOperation::OnDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481984)

<a id="sym-482105"></a>

## FMetaHumanMarqueSelectOperation::OnEndDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 52 · prototype

```
void FMetaHumanMarqueSelectOperation::OnEndDrag()
```

[Разбор связанной реализации](symbols-0482.md#sym-481985)

<a id="sym-482106"></a>

## FMetaHumanMarqueSelectOperation::OnDragOperationPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 53 · prototype

```
void FMetaHumanMarqueSelectOperation::OnDragOperationPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

[Разбор связанной реализации](symbols-0482.md#sym-481986)

<a id="sym-482107"></a>

## FMetaHumanMarqueSelectOperation::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 55 · prototype

```
void FMetaHumanMarqueSelectOperation::Initialize(TSharedPtr<class FMetaHumanCurveDataController> InCurveDataController)
```

[Разбор связанной реализации](symbols-0482.md#sym-481982)

<a id="sym-482108"></a>

## FMetaHumanCurveEditorDelayedDrag::FMetaHumanCurveEditorDelayedDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanCurveDragOperations.h, строка 76 · function

```
FMetaHumanCurveEditorDelayedDrag::FMetaHumanCurveEditorDelayedDrag(FVector2D InInitialPosition,FKey InEffectiveKey)
```

AST · строки 76–80

```
77 Инициализирует — : FDelayedDrag(InInitialPosition, InEffectiveKey)
79 Вызывает SetTriggerScaleFactor(0.01f)
```

<a id="sym-482109"></a>

## UMetaHumanDepthMeshComponent::UMetaHumanDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 18 · prototype

```
UE_API UMetaHumanDepthMeshComponent::UMetaHumanDepthMeshComponent(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0482.md#sym-481989)

<a id="sym-482110"></a>

## UMetaHumanDepthMeshComponent::OnRegister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 21 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0482.md#sym-481990)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-482111"></a>

## UMetaHumanDepthMeshComponent::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 22 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481991)

<a id="sym-482112"></a>

## UMetaHumanDepthMeshComponent::CalcBounds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 26 · prototype

```
UE_API FBoxSphereBounds UMetaHumanDepthMeshComponent::CalcBounds(const FTransform & InLocalToWorld) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481992)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-482113"></a>

## UMetaHumanDepthMeshComponent::SetDepthTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 30 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::SetDepthTexture(class UTexture * InDepthTexture)
```

[Разбор связанной реализации](symbols-0482.md#sym-481993)

Комментарий исходника

```
Sets the texture with depth data to display the mesh
```

<a id="sym-482114"></a>

## UMetaHumanDepthMeshComponent::SetCameraCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 33 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::SetCameraCalibration(class UCameraCalibration * InCameraCalibration)
```

[Разбор связанной реализации](symbols-0482.md#sym-481994)

Комментарий исходника

```
Sets the camera calibration to calculate the placement of the depth mesh on the viewport
```

<a id="sym-482115"></a>

## UMetaHumanDepthMeshComponent::SetDepthRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 36 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::SetDepthRange(float InDepthNear,float InDepthFar)
```

[Разбор связанной реализации](symbols-0482.md#sym-481995)

Комментарий исходника

```
Set the depth near and far planes to clamp the display of depth data
```

<a id="sym-482116"></a>

## UMetaHumanDepthMeshComponent::SetSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 39 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::SetSize(int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0482.md#sym-481996)

Комментарий исходника

```
Set the resolution of the depth mesh
```

<a id="sym-482117"></a>

## UMetaHumanDepthMeshComponent::SetDepthPlaneTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 43 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::SetDepthPlaneTransform(bool bInNotifyMaterial=false)
```

[Разбор связанной реализации](symbols-0482.md#sym-481998)

Комментарий исходника

```
Sets depth plane transform based on the depth far plane
```

<a id="sym-482118"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialDepth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 45 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::UpdateMaterialDepth()
```

[Разбор связанной реализации](symbols-0482.md#sym-481997)

<a id="sym-482119"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 46 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::UpdateMaterialTexture()
```

[Разбор связанной реализации](symbols-0482.md#sym-482000)

<a id="sym-482120"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialCameraIntrinsics

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanDepthMeshComponent.h, строка 47 · prototype

```
UE_API void UMetaHumanDepthMeshComponent::UpdateMaterialCameraIntrinsics()
```

[Разбор связанной реализации](symbols-0483.md#sym-482001)

<a id="sym-482121"></a>

## UMetaHumanFootageComponent::UMetaHumanFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 42 · prototype

```
UE_API UMetaHumanFootageComponent::UMetaHumanFootageComponent()
```

[Разбор связанной реализации](symbols-0483.md#sym-482003)

<a id="sym-482122"></a>

## UMetaHumanFootageComponent::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 45 · prototype

```
UE_API void UMetaHumanFootageComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0483.md#sym-482004)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-482123"></a>

## UMetaHumanFootageComponent::SetCameraCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 49 · prototype

```
UE_API void UMetaHumanFootageComponent::SetCameraCalibration(class UCameraCalibration * InCameraCalibration)
```

[Разбор связанной реализации](symbols-0483.md#sym-482007)

Комментарий исходника

```
Position the plane meshes to be in the right location and scale based given a camera calibration
```

<a id="sym-482124"></a>

## UMetaHumanFootageComponent::SetFootageResolution

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 52 · prototype

```
UE_API void UMetaHumanFootageComponent::SetFootageResolution(const FVector2D & InResolution)
```

[Разбор связанной реализации](symbols-0483.md#sym-482006)

Комментарий исходника

```
When no calibration is known, specify the footage resolution instead in order to position the plane
```

<a id="sym-482125"></a>

## UMetaHumanFootageComponent::SetCamera

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 55 · prototype

```
UE_API void UMetaHumanFootageComponent::SetCamera(const FString & InCamera)
```

[Разбор связанной реализации](symbols-0483.md#sym-482009)

Комментарий исходника

```
Sets the active camera to use in the calibration
```

<a id="sym-482126"></a>

## UMetaHumanFootageComponent::SetMediaTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 58 · prototype

```
UE_API void UMetaHumanFootageComponent::SetMediaTextures(class UTexture * InColorMediaTexture,class UTexture * InDepthMediaTexture,bool bNotifyMaterial=false)
```

[Разбор связанной реализации](symbols-0483.md#sym-482016)

Комментарий исходника

```
Set the media textures that represent color and depth data. The visibility of each texture is controlled by ShowRGBChannel and ShowDepthChannel
```

<a id="sym-482127"></a>

## UMetaHumanFootageComponent::SetDepthRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 61 · prototype

```
UE_API void UMetaHumanFootageComponent::SetDepthRange(int32 InDepthNear,int32 InDepthFar)
```

[Разбор связанной реализации](symbols-0483.md#sym-482017)

Комментарий исходника

```
Sets the depth range used in the footage plane material
```

<a id="sym-482128"></a>

## UMetaHumanFootageComponent::GetFootagePlaneComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 64 · prototype

```
UE_API TArray<class UStaticMeshComponent * > UMetaHumanFootageComponent::GetFootagePlaneComponents() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482013)

Комментарий исходника

```
Returns both plane components
```

<a id="sym-482129"></a>

## UMetaHumanFootageComponent::GetFootagePlaneComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 67 · prototype

```
UE_API class UStaticMeshComponent * UMetaHumanFootageComponent::GetFootagePlaneComponent(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482015)

Комментарий исходника

```
Returns the plane component of the given AB view mode
```

<a id="sym-482130"></a>

## UMetaHumanFootageComponent::SetFootageVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 70 · prototype

```
UE_API void UMetaHumanFootageComponent::SetFootageVisible(EABImageViewMode InViewMode,bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0483.md#sym-482018)

Комментарий исходника

```
Set the footage plane visibility on the given AB view mode
```

<a id="sym-482131"></a>

## UMetaHumanFootageComponent::ShowColorChannel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 73 · prototype

```
UE_API void UMetaHumanFootageComponent::ShowColorChannel(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482019)

Комментарий исходника

```
Display the color channel in the given AB view mode
```

<a id="sym-482132"></a>

## UMetaHumanFootageComponent::SetUndistortionEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 76 · prototype

```
UE_API void UMetaHumanFootageComponent::SetUndistortionEnabled(EABImageViewMode InViewMode,bool bUndistort)
```

[Разбор связанной реализации](symbols-0483.md#sym-482020)

Комментарий исходника

```
Set if we should display undistort the footage being displayed
```

<a id="sym-482133"></a>

## UMetaHumanFootageComponent::GetFootageScreenRect

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 84 · prototype

```
UE_API void UMetaHumanFootageComponent::GetFootageScreenRect(const FVector2D & InViewportSize,float & OutFieldOfView,FBox2D & OutScreenRect,FTransform & OutCameraTransform) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482021)

Комментарий исходника

```
Calculates the field of view required to focus on this footage component
also returns the screen rectangle this component occupies on screen a transform
corresponding the extrinsic camera parameters that can be used to focus the viewport
on the footage in 3D space
```

<a id="sym-482134"></a>

## UMetaHumanFootageComponent::CreateFootageMaterialInstances

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 89 · prototype

```
UE_API void UMetaHumanFootageComponent::CreateFootageMaterialInstances()
```

[Разбор связанной реализации](symbols-0483.md#sym-482011)

Комментарий исходника

```
Creates the material used to display color and depth data from footage in the viewport
```

<a id="sym-482135"></a>

## UMetaHumanFootageComponent::GetFootageMaterialInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 92 · prototype

```
UE_API class UMaterialInstanceDynamic * UMetaHumanFootageComponent::GetFootageMaterialInstance(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482012)

Комментарий исходника

```
Returns the material instance of a given AB view mode
```

<a id="sym-482136"></a>

## UMetaHumanFootageComponent::ConfigurePlane

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanFootageComponent.h, строка 95 · prototype

```
UE_API void UMetaHumanFootageComponent::ConfigurePlane(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482010)

Комментарий исходника

```
Configure a given AB footage plane to display color
```

<a id="sym-482137"></a>

## UMetaHumanSceneCaptureComponent2D::UMetaHumanSceneCaptureComponent2D

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanSceneCaptureComponent2D.h, строка 18 · prototype

```
UE_API UMetaHumanSceneCaptureComponent2D::UMetaHumanSceneCaptureComponent2D(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482026)

<a id="sym-482138"></a>

## UMetaHumanSceneCaptureComponent2D::TickComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanSceneCaptureComponent2D.h, строка 21 · prototype

```
UE_API void UMetaHumanSceneCaptureComponent2D::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0483.md#sym-482027)

Комментарий исходника

```
~ USceneCaptureComponent2D interface
```

<a id="sym-482139"></a>

## UMetaHumanSceneCaptureComponent2D::SetViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanSceneCaptureComponent2D.h, строка 26 · prototype

```
UE_API void UMetaHumanSceneCaptureComponent2D::SetViewportClient(TWeakPtr<class FEditorViewportClient> InPerformerViewportClient)
```

[Разбор связанной реализации](symbols-0483.md#sym-482028)

Комментарий исходника

```
Sets the viewport client that controls this component
```

<a id="sym-482140"></a>

## UMetaHumanSceneCaptureComponent2D::SetViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanSceneCaptureComponent2D.h, строка 29 · prototype

```
UE_API void UMetaHumanSceneCaptureComponent2D::SetViewMode(EViewModeIndex InViewMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482029)

Комментарий исходника

```
Set the ShowFlags for this component based a view mode index
```

<a id="sym-482141"></a>

## UMetaHumanSceneCaptureComponent2D::InvalidateCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/MetaHumanSceneCaptureComponent2D.h, строка 31 · prototype

```
UE_API void UMetaHumanSceneCaptureComponent2D::InvalidateCache()
```

[Разбор связанной реализации](symbols-0483.md#sym-482030)

<a id="sym-482142"></a>

## SABImage::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 21 · prototype

```
SABImage::DECLARE_MULTICAST_DELEGATE(FOnInvalidate)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInvalidate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-482143"></a>

## SABImage::OnInvalidate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 23 · function

```
FOnInvalidate & SABImage::OnInvalidate()
```

Границы Ctags · строки 23–23

```
23 Возвращает OnInvalidateDelegate
```

<a id="sym-482144"></a>

## SABImage::Setup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 26 · prototype

```
UE_API void SABImage::Setup(bool bInManageTextures)
```

[Разбор связанной реализации](symbols-0483.md#sym-482031)

<a id="sym-482145"></a>

## SABImage::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 28 · prototype

```
UE_API void SABImage::AddReferencedObjects(FReferenceCollector &)
```

[Разбор связанной реализации](symbols-0483.md#sym-482033)

<a id="sym-482146"></a>

## SABImage::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 29 · prototype

```
UE_API FString SABImage::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482034)

<a id="sym-482147"></a>

## SABImage::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 31 · prototype

```
UE_API FReply SABImage::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482035)

<a id="sym-482148"></a>

## SABImage::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 32 · prototype

```
UE_API FReply SABImage::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482036)

<a id="sym-482149"></a>

## SABImage::OnMouseMove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 33 · prototype

```
UE_API FReply SABImage::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482037)

<a id="sym-482150"></a>

## SABImage::OnMouseWheel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 34 · prototype

```
UE_API FReply SABImage::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482038)

<a id="sym-482151"></a>

## SABImage::OnMouseButtonDoubleClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 35 · prototype

```
UE_API FReply SABImage::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482039)

<a id="sym-482152"></a>

## SABImage::OnPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 37 · prototype

```
UE_API int32 SABImage::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool InParentEnabled) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482041)

<a id="sym-482153"></a>

## SABImage::SetTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 41 · prototype

```
UE_API void SABImage::SetTextures(UTexture * InTextureA,UTexture * InTextureB)
```

[Разбор связанной реализации](symbols-0483.md#sym-482042)

<a id="sym-482154"></a>

## SABImage::GetRenderTarget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 42 · prototype

```
UE_API UTextureRenderTarget2D * SABImage::GetRenderTarget(EABImageViewMode InMode) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482043)

<a id="sym-482155"></a>

## SABImage::SetViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 44 · prototype

```
UE_API void SABImage::SetViewMode(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482044)

<a id="sym-482156"></a>

## SABImage::GetViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 45 · prototype

```
UE_API EABImageViewMode SABImage::GetViewMode() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482045)

<a id="sym-482157"></a>

## SABImage::SingleViewModes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 47 · function

```
TArray<EABImageViewMode> SABImage::SingleViewModes() const
```

AST · строки 47–47

```
47 Возвращает { EABImageViewMode::A, EABImageViewMode::B }
```

<a id="sym-482158"></a>

## SABImage::AllViewModes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 48 · function

```
TArray<EABImageViewMode> SABImage::AllViewModes() const
```

AST · строки 48–51

```
50 Возвращает { EABImageViewMode::A, EABImageViewMode::B, EABImageViewMode::ABSide, EABImageViewMode::ABSplit }
```

<a id="sym-482159"></a>

## SABImage::IsSingleView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 52 · function

```
bool SABImage::IsSingleView() const
```

AST · строки 52–52

```
52 Возвращает SingleViewModes().Contains(ViewMode)
```

<a id="sym-482160"></a>

## SABImage::IsMultiView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 53 · function

```
bool SABImage::IsMultiView() const
```

AST · строки 53–53

```
53 Возвращает !IsSingleView()
```

<a id="sym-482161"></a>

## SABImage::IsTextureView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 54 · function

```
bool SABImage::IsTextureView() const
```

AST · строки 54–54

```
54 Возвращает (IsMultiView() || NavigationMode == EABImageNavigationMode::TwoD)
```

<a id="sym-482162"></a>

## SABImage::SetNavigationMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 56 · prototype

```
UE_API void SABImage::SetNavigationMode(EABImageNavigationMode InNavigationMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482046)

<a id="sym-482163"></a>

## SABImage::GetNavigationMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 57 · prototype

```
UE_API EABImageNavigationMode SABImage::GetNavigationMode() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482047)

<a id="sym-482164"></a>

## SABImage::AdjustZoomForFootageInDualView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 59 · prototype

```
UE_API void SABImage::AdjustZoomForFootageInDualView(double InFootageAspect) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482052)

<a id="sym-482165"></a>

## SABImage::ResetABWipePostion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 62 · prototype

```
UE_API void SABImage::ResetABWipePostion()
```

[Разбор связанной реализации](symbols-0483.md#sym-482040)

Комментарий исходника

```
Reset the position of wipe mode to default
```

<a id="sym-482166"></a>

## SABImage::GetLines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 98 · prototype

```
UE_API void SABImage::GetLines(const FGeometry & InGeometry,TArray<FVector2f> & OutOrigin,TArray<FVector2f> & OutAngle,TArray<FVector2f> & OutAlpha) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482048)

<a id="sym-482167"></a>

## SABImage::HitLines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 99 · prototype

```
UE_API bool SABImage::HitLines(const FVector2f & InPoint,const TArray<FVector2f> & InLines) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482049)

<a id="sym-482168"></a>

## SABImage::GeometryChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 103 · prototype

```
UE_API void SABImage::GeometryChanged()
```

[Разбор связанной реализации](symbols-0483.md#sym-482050)

<a id="sym-482169"></a>

## SABImage::Get2DLocalMouse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SABImage.h, строка 111 · prototype

```
UE_API FVector2f SABImage::Get2DLocalMouse(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,EABImageMouseSide & OutMouseSide)
```

[Разбор связанной реализации](symbols-0483.md#sym-482051)

<a id="sym-482170"></a>

## SMetaHumanOverlayWidget::SMetaHumanOverlayWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SMetaHumanOverlayWidget.h, строка 24 · function

```
SMetaHumanOverlayWidget::SMetaHumanOverlayWidget()
```

AST · строки 24–27

```
26 Записывает в NoEntryBrush значение FSlateVectorImageBrush(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir() + TEXT("/Icons/ImageViewerNoEntry_20.svg"), FVector2D(20, 20))
```

<a id="sym-482171"></a>

## SMetaHumanOverlayWidget::OnPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SMetaHumanOverlayWidget.h, строка 29 · function

```
int32 SMetaHumanOverlayWidget::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool InParentEnabled) const
```

AST · строки 29–60

```
33 Объявляет — int32 LayerId = T::OnPaint(InArgs, InAllottedGeometry, InWidgetClippingRect, OutDrawElements, InLayerId, InWidgetStyle, InParentEnabled);
35 Если (!Overlay.IsEmpty())
37   Объявляет — const FSlateColorBrush Brush = FSlateColorBrush(FLinearColor::White);
38   Объявляет — const FLinearColor Colour = FLinearColor(0, 0, 0, 0.5);
40   Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", 12);
41   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
43   Объявляет — const FVector2D TextBB = FontMeasureService->Measure(Overlay, FontInfo);
45   Объявляет — const FGeometry Box = InAllottedGeometry.MakeChild(TextBB, FSlateLayoutTransform(FVector2D((InAllottedGeometry.GetLocalSize().X - TextBB.X) / 2 + 15, InAllottedGeometry.GetLocalSize().Y - TextBB.Y - 10)));
47   Операция — LayerId++
48   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, InAllottedGeometry.ToPaintGeometry(), &Brush, ESlateDrawEffect::None, Colour)
50   Операция — LayerId++
51   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, Box.ToPaintGeometry(), Overlay, FontInfo)
53   Объявляет — const FGeometry NoEntryBox = InAllottedGeometry.MakeChild(FVector2D(20, 20), FSlateLayoutTransform(FVector2D((InAllottedGeometry.GetLocalSize().X - TextBB.X) / 2 - 15, InAllottedGeometry.GetLocalSize().Y - TextBB.Y - 12)));
55   Операция — LayerId++
56   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, NoEntryBox.ToPaintGeometry(), &NoEntryBrush, ESlateDrawEffect::None, FLinearColor(1, 1, 1))
59 Возвращает LayerId
```

<a id="sym-482172"></a>

## SMetaHumanOverlayWidget::SetOverlay

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/SMetaHumanOverlayWidget.h, строка 62 · function

```
void SMetaHumanOverlayWidget::SetOverlay(const FText & InOverlay)
```

Выполняет присваивание Overlay из InOverlay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в Overlay значение InOverlay
```

<a id="sym-482173"></a>

## STrackerImageViewer::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 43 · function

```
STrackerImageViewer::SLATE_BEGIN_ARGS(STrackerImageViewer)
```

AST · строки 43–51

```
44 Инициализирует — : _ShouldDrawPoints(true) , _ShouldDrawCurves(true) , _DefaultCurvesColor(FLinearColor::Green) , _DefaultPointsColor(FLinearColor::Green) , _HighlightedColor(FLinearColor::White) , _SelectedColor(FLinearColor::Yellow) , _DeactivatedColor(FLinearColor::Gray)
51 Пустое тело функции.
```

<a id="sym-482174"></a>

## STrackerImageViewer::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 52 · prototype

```
STrackerImageViewer::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-482175"></a>

## STrackerImageViewer::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 79 · prototype

```
UE_API FReply STrackerImageViewer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482054)

<a id="sym-482176"></a>

## STrackerImageViewer::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 80 · prototype

```
UE_API FReply STrackerImageViewer::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482055)

<a id="sym-482177"></a>

## STrackerImageViewer::OnMouseMove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 81 · prototype

```
UE_API FReply STrackerImageViewer::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482056)

<a id="sym-482178"></a>

## STrackerImageViewer::OnMouseWheel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 82 · prototype

```
UE_API FReply STrackerImageViewer::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482057)

<a id="sym-482179"></a>

## STrackerImageViewer::OnKeyDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 83 · prototype

```
UE_API FReply STrackerImageViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482058)

<a id="sym-482180"></a>

## STrackerImageViewer::SupportsKeyboardFocus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 85 · function

```
bool STrackerImageViewer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-482181"></a>

## STrackerImageViewer::OnPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 87 · prototype

```
UE_API int32 STrackerImageViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool InParentEnabled) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482059)

<a id="sym-482182"></a>

## STrackerImageViewer::GetTrackerImageSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 92 · function

```
UE_API FVector2D STrackerImageViewer::GetTrackerImageSize() const
```

AST · строки 92–92

```
92 Возвращает TrackerImageSize
```

<a id="sym-482183"></a>

## STrackerImageViewer::ContainsData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 95 · prototype

```
UE_API bool STrackerImageViewer::ContainsData() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482060)

Комментарий исходника

```
True if the viewer Data Controller contains data
```

<a id="sym-482184"></a>

## STrackerImageViewer::SetTrackerImageSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 98 · prototype

```
UE_API void STrackerImageViewer::SetTrackerImageSize(const FIntPoint & InTrackerImageSize)
```

[Разбор связанной реализации](symbols-0483.md#sym-482061)

Комментарий исходника

```
Sets the size of the underlying tracker image. Used to calculate the correct placement of curves and points in the image being displayed
```

<a id="sym-482185"></a>

## STrackerImageViewer::ResetTrackerImageScreenRect

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 101 · prototype

```
UE_API void STrackerImageViewer::ResetTrackerImageScreenRect(const FBox2D & InTrackerScreenRect=FBox2D{ ForceInit })
```

[Разбор связанной реализации](symbols-0483.md#sym-482062)

Комментарий исходника

```
Set the tracker image screen rect used to place the tracking contours in the correct location on screen. By default this will be the entire widget area
```

<a id="sym-482186"></a>

## STrackerImageViewer::UpdateCurveSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 104 · prototype

```
UE_API void STrackerImageViewer::UpdateCurveSelection(bool bClearPointSelection)
```

[Разбор связанной реализации](symbols-0483.md#sym-482063)

Комментарий исходника

```
A function connected to a callback in controller when curve selection is changed
```

<a id="sym-482187"></a>

## STrackerImageViewer::SetDataControllerForCurrentFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 107 · prototype

```
UE_API void STrackerImageViewer::SetDataControllerForCurrentFrame(TSharedPtr<class FMetaHumanCurveDataController> InShapeAnnotation)
```

[Разбор связанной реализации](symbols-0483.md#sym-482064)

Комментарий исходника

```
Sets the data controller for the current frame
```

<a id="sym-482188"></a>

## STrackerImageViewer::SetEditCurvesAndPointsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 110 · prototype

```
UE_API void STrackerImageViewer::SetEditCurvesAndPointsEnabled(bool bInCanEdit)
```

[Разбор связанной реализации](symbols-0483.md#sym-482065)

Комментарий исходника

```
Sets whether or not the points and curves can be edited user interaction
```

<a id="sym-482189"></a>

## STrackerImageViewer::SetCurvesColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 113 · prototype

```
UE_API void STrackerImageViewer::SetCurvesColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0483.md#sym-482066)

Комментарий исходника

```
Set the color for curves. This will update the default color
```

<a id="sym-482190"></a>

## STrackerImageViewer::SetPointsColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 116 · prototype

```
UE_API void STrackerImageViewer::SetPointsColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0483.md#sym-482067)

Комментарий исходника

```
Set the color for points. This will update the default color
```

<a id="sym-482191"></a>

## STrackerImageViewer::SetPointsSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 119 · prototype

```
UE_API void STrackerImageViewer::SetPointsSize(float InSize)
```

[Разбор связанной реализации](symbols-0483.md#sym-482068)

Комментарий исходника

```
Set the size for points. This will update the default size
```

<a id="sym-482192"></a>

## STrackerImageViewer::ResetView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 122 · prototype

```
UE_API void STrackerImageViewer::ResetView()
```

[Разбор связанной реализации](symbols-0483.md#sym-482069)

Комментарий исходника

```
Resets the view to default
```

<a id="sym-482193"></a>

## STrackerImageViewer::UpdateDisplayedDataForWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 125 · prototype

```
UE_API void STrackerImageViewer::UpdateDisplayedDataForWidget()
```

[Разбор связанной реализации](symbols-0483.md#sym-482070)

Комментарий исходника

```
Update visual data for points and curves on this widget from underlying contour data
```

<a id="sym-482194"></a>

## STrackerImageViewer::UpdatePointPositionFullCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 128 · prototype

```
UE_API void STrackerImageViewer::UpdatePointPositionFullCurve(IConsoleVariable * InVar)
```

[Разбор связанной реализации](symbols-0483.md#sym-482071)

Комментарий исходника

```
A wrapper around Update point position for CVar
```

<a id="sym-482195"></a>

## STrackerImageViewer::GetPointPositionOnImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 131 · prototype

```
UE_API FVector2D STrackerImageViewer::GetPointPositionOnImage(const FVector2D & InScreenPosition,bool bUseImageUV=true) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482075)

Комментарий исходника

```
Returns image coordinates for specified screen position
```

<a id="sym-482196"></a>

## STrackerImageViewer::GetViewportSelectedPointIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 134 · prototype

```
UE_API TSet<int32> & STrackerImageViewer::GetViewportSelectedPointIds()
```

[Разбор связанной реализации](symbols-0483.md#sym-482076)

Комментарий исходника

```
Returns a reference to selected points ids stored in the viewport
```

<a id="sym-482197"></a>

## STrackerImageViewer::CanEditCurvesAndPoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 139 · prototype

```
UE_API bool STrackerImageViewer::CanEditCurvesAndPoints() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482073)

<a id="sym-482198"></a>

## STrackerImageViewer::GetPointPositionOnScreen

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 141 · prototype

```
UE_API FVector2D STrackerImageViewer::GetPointPositionOnScreen(const FVector2D & InOriginalPosition,const FBox2D & InUV,const FVector2D & InWidgetSize) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482074)

<a id="sym-482199"></a>

## STrackerImageViewer::GetPointColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 142 · prototype

```
UE_API FLinearColor STrackerImageViewer::GetPointColor(const int32 InPointID) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482077)

<a id="sym-482200"></a>

## STrackerImageViewer::GetCurveColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 143 · prototype

```
UE_API FLinearColor STrackerImageViewer::GetCurveColor(const FString & InCurveName) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482078)

<a id="sym-482201"></a>

## STrackerImageViewer::GetClosestInsertionPosition

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 146 · prototype

```
UE_API TPair<FString,FVector2D> STrackerImageViewer::GetClosestInsertionPosition(const FVector2D & InMousePosition,const float InDistanceToCheck) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482079)

Комментарий исходника

```
Returns a curve name and closest position on that curve to mouse pos. OutParam is the closest index on dense spline
```

<a id="sym-482202"></a>

## STrackerImageViewer::GetClosestSplinePointOnCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 149 · prototype

```
UE_API TMap<FString,int32> STrackerImageViewer::GetClosestSplinePointOnCurves(const FVector2D & InMousePosition,const float InDistanceToCheck) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482080)

Комментарий исходника

```
Returns the map of curves with corresponding dense spline point ID within a check distance from mouse
```

<a id="sym-482203"></a>

## STrackerImageViewer::DrawControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 151 · prototype

```
UE_API void STrackerImageViewer::DrawControlVertices(FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482081)

<a id="sym-482204"></a>

## STrackerImageViewer::DrawTrackingCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 152 · prototype

```
UE_API void STrackerImageViewer::DrawTrackingCurves(FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482082)

<a id="sym-482205"></a>

## STrackerImageViewer::DrawTrackingCurvesFromAllPoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 153 · prototype

```
UE_API void STrackerImageViewer::DrawTrackingCurvesFromAllPoints(FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482083)

<a id="sym-482206"></a>

## STrackerImageViewer::ResolveHighlightingForMouseMove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 155 · prototype

```
UE_API void STrackerImageViewer::ResolveHighlightingForMouseMove(const FVector2D & InMousePosition)
```

[Разбор связанной реализации](symbols-0483.md#sym-482084)

<a id="sym-482207"></a>

## STrackerImageViewer::ResolveSelectionFromMarquee

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 156 · prototype

```
UE_API void STrackerImageViewer::ResolveSelectionFromMarquee(const FSlateRect & InSelectionMarquee)
```

[Разбор связанной реализации](symbols-0483.md#sym-482085)

<a id="sym-482208"></a>

## STrackerImageViewer::PopulateSelectionListForMouseClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 157 · prototype

```
UE_API void STrackerImageViewer::PopulateSelectionListForMouseClick()
```

[Разбор связанной реализации](symbols-0483.md#sym-482086)

<a id="sym-482209"></a>

## STrackerImageViewer::AddRemoveKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 158 · prototype

```
UE_API void STrackerImageViewer::AddRemoveKey(const FVector2D & InMousePos,bool bAdd)
```

[Разбор связанной реализации](symbols-0483.md#sym-482072)

<a id="sym-482210"></a>

## STrackerImageViewer::GetPointAtPosition

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 160 · prototype

```
UE_API TArray<FVector2D> STrackerImageViewer::GetPointAtPosition(const FVector2D & InScreenPosition) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482087)

<a id="sym-482211"></a>

## STrackerImageViewer::SetHighlightingFromPoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 161 · prototype

```
UE_API bool STrackerImageViewer::SetHighlightingFromPoint(const FVector2D & InMousePos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482088)

<a id="sym-482212"></a>

## STrackerImageViewer::SetHighlightingFromCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 162 · prototype

```
UE_API bool STrackerImageViewer::SetHighlightingFromCurve(const FVector2D & InMousePos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482089)

<a id="sym-482213"></a>

## STrackerImageViewer::ResolveSelectionForMouseClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 163 · prototype

```
UE_API bool STrackerImageViewer::ResolveSelectionForMouseClick(const FPointerEvent & InMouseEvent,const FVector2D & InMousePos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482090)

<a id="sym-482214"></a>

## STrackerImageViewer::SetManipulationStateForMouseClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/STrackerImageViewer.h, строка 164 · prototype

```
UE_API bool STrackerImageViewer::SetManipulationStateForMouseClick(const FPointerEvent & InMouseEvent,const FVector2D & InMousePos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482091)

<a id="sym-482215"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 19 · prototype

```
UE_API void CustomMaterialUtils::SetupExpression(class UMaterialExpressionTextureObjectParameter * InExpression,const FName & InName,bool bInUseExternalSampler)
```

[Разбор связанной реализации](symbols-0482.md#sym-481971)

<a id="sym-482216"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 20 · prototype

```
UE_API void CustomMaterialUtils::SetupExpression(class UMaterialExpressionScalarParameter * InExpression,const FName & InName,bool bInUseExternalSampler)
```

[Разбор связанной реализации](symbols-0482.md#sym-481972)

<a id="sym-482217"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 21 · prototype

```
UE_API void CustomMaterialUtils::SetupExpression(class UMaterialExpressionVectorParameter * InExpression,const FName & InName,bool bInUseExternalSampler)
```

[Разбор связанной реализации](symbols-0482.md#sym-481973)

<a id="sym-482218"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 22 · prototype

```
UE_API void CustomMaterialUtils::SetupExpression(class UMaterialExpression * InExpression,const FName & InName,bool bInUseExternalSampler)
```

[Разбор связанной реализации](symbols-0482.md#sym-481974)

<a id="sym-482219"></a>

## CustomMaterialUtils::AddInput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 25 · function

```
void CustomMaterialUtils::AddInput(const FName & InName,UMaterial * InMaterial,UMaterialExpressionCustom * InCustomNode,bool bInUseExternalSampler=false)
```

AST · строки 25–37

```
27 Объявляет — T* Expression = NewObject<T>(InMaterial);
29 Вызывает SetupExpression(Expression, InName, bInUseExternalSampler)
31 Вызывает InMaterial->GetExpressionCollection().AddExpression(Expression)
33 Объявляет — FCustomInput CustomInput;
34 Записывает в CustomInput.InputName значение InName
35 Записывает в CustomInput.Input.Expression значение Expression
36 Вызывает InCustomNode->Inputs.Add(CustomInput)
```

<a id="sym-482220"></a>

## CustomMaterialUtils::CreateMovieContourDepthMaterial

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 46 · prototype

```
UE_API UMaterialInstanceDynamic * CustomMaterialUtils::CreateMovieContourDepthMaterial(const FName & InName,bool bInUseExternalSampler,int32 InDepthComponent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481975)

Комментарий исходника

```
A material that can show the raw footage, a contour overlay, and depth data. Material parameters are:
"Movie"			Texture		RGBA or depth texture
"Contours"		Texture		RGBA texture which is overlaid on above
"ShowDarken"	Scalar		If >0.5 image is dimmed down
"ShowContours"	Scalar		If >0.5 overlay is applied
"DepthNear"		Scalar		Minium visible depth value
"DepthFar"		Scalar		Maximum visible depth value
```

<a id="sym-482221"></a>

## CustomMaterialUtils::CreateDepthMeshMaterial

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Public/Utils/CustomMaterialUtils.h, строка 59 · prototype

```
UE_API UMaterialInstanceDynamic * CustomMaterialUtils::CreateDepthMeshMaterial(const FName & InName)
```

[Разбор связанной реализации](symbols-0482.md#sym-481976)

Комментарий исходника

```
A material that can show depth data as a 3D mesh. Material parameters are:
"Movie"				Texture		Depth texture
"InvFocal"			Scalar		The focal length component of the inverse of the camera intrinsic matrix
"InvX"				Scalar		The X principle point component of the inverse of the camera intrinsic matrix
"InvY"				Scalar		the Y principle point component of the inverse of the camera intrinsic matrix
"DepthNear"			Scalar		Minimum visible depth value
"DepthFar"			Scalar		Maximum visible depth value
"InvExtrinsicRow0	Vector		The first row of the depth camera extrinsic matrix
"InvExtrinsicRow1	Vector		The second row of the depth camera extrinsic matrix
"InvExtrinsicRow2	Vector		The third row of the depth camera extrinsic matrix
"InvExtrinsicRow3	Vector		The fourth row of the depth camera extrinsic matrix
```

<a id="sym-482222"></a>

## dlib::dense_feature_extractor::dense_feature_extractor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 24 · prototype

```
dlib::dense_feature_extractor::dense_feature_extractor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-482223"></a>

## dlib::dense_feature_extractor::setup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 27 · function

```
void dlib::dense_feature_extractor::setup(const std::vector<sample_type> & x,const std::vector<double> & y)
```

AST · строки 27–40

```
32 Вызывает DLIB_CASSERT(x.size() > 0)
33 Вызывает DLIB_CASSERT(x.size() == y.size())
34 Перебор — for (auto& el : x)
35   Вызывает DLIB_CASSERT(el.size() == x[0].size(), "All the vectors in a training set have to have the same dimensionality.")
37 Вызывает DLIB_CASSERT(x[0].size() != 0, "The vectors can't be empty.")
39 Записывает в num_feats значение x[0].size()
```

<a id="sym-482224"></a>

## dlib::dense_feature_extractor::get_random_features

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 43 · function

```
void dlib::dense_feature_extractor::get_random_features(dlib::rand & rnd,size_t num,std::vector<feature> & feats) const
```

AST · строки 43–63

```
49 Вызывает DLIB_ASSERT(max_num_feats() != 0)
50 Записывает в num значение std::min(num, num_feats)
52 Вызывает feats.clear()
53 Цикл — for (size_t i = 0; i < num_feats; ++i)
54   Вызывает feats.push_back(i)
57 Цикл — for (size_t i = 0; i < num; ++i)
59   Объявляет — auto idx = rnd.get_integer_in_range(i,num_feats);
60   Вызывает std::swap(feats[i], feats[idx])
62 Вызывает feats.resize(num)
```

<a id="sym-482225"></a>

## dlib::dense_feature_extractor::extract_feature_value

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 65 · function

```
double dlib::dense_feature_extractor::extract_feature_value(const sample_type & item,const feature & f) const
```

AST · строки 65–72

```
70 Вызывает DLIB_ASSERT(max_num_feats() != 0)
71 Возвращает item(f)
```

<a id="sym-482226"></a>

## dlib::dense_feature_extractor::max_num_feats

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 74 · function

```
size_t dlib::dense_feature_extractor::max_num_feats() const
```

AST · строки 74–78

```
77 Возвращает num_feats
```

<a id="sym-482227"></a>

## dlib::serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 80 · function

```
void dlib::serialize(const dense_feature_extractor & item,std::ostream & out)
```

AST · строки 80–84

```
82 Вызывает serialize("dense_feature_extractor", out)
83 Вызывает serialize(item.num_feats, out)
```

<a id="sym-482228"></a>

## dlib::deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 86 · function

```
void dlib::deserialize(dense_feature_extractor & item,std::istream & in)
```

AST · строки 86–90

```
88 Вызывает check_serialized_version("dense_feature_extractor", in)
89 Вызывает deserialize(item.num_feats, in)
```

<a id="sym-482229"></a>

## dlib::serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 110 · function

```
void dlib::serialize(const internal_tree_node<feature_extractor> & item,std::ostream & out)
```

AST · строки 110–116

```
112 Вызывает serialize(item.left, out)
113 Вызывает serialize(item.right, out)
114 Вызывает serialize(item.split_threshold, out)
115 Вызывает serialize(item.split_feature, out)
```

<a id="sym-482230"></a>

## dlib::deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 119 · function

```
void dlib::deserialize(internal_tree_node<feature_extractor> & item,std::istream & in)
```

AST · строки 119–125

```
121 Вызывает deserialize(item.left, in)
122 Вызывает deserialize(item.right, in)
123 Вызывает deserialize(item.split_threshold, in)
124 Вызывает deserialize(item.split_feature, in)
```

<a id="sym-482231"></a>

## dlib::random_forest_regression_function::random_forest_regression_function

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 140 · prototype

```
dlib::random_forest_regression_function::random_forest_regression_function()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-482232"></a>

## dlib::random_forest_regression_function::random_forest_regression_function

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 143 · function

```
dlib::random_forest_regression_function::random_forest_regression_function(feature_extractor_type && fe_,std::vector<std::vector<internal_tree_node<feature_extractor>>> && trees_,std::vector<std::vector<float>> && leaves_)
```

AST · строки 143–165

```
147 Инициализирует — : fe(std::move(fe_)), trees(std::move(trees_)), leaves(std::move(leaves_))
152 Вызывает DLIB_ASSERT(trees.size() > 0)
153 Вызывает DLIB_ASSERT(trees.size() == leaves.size(), "Every set of tree nodes has to have leaves")
154 Ветка препроцессора — #ifdef ENABLE_ASSERTS
155   Цикл — for (size_t i = 0; i < trees.size(); ++i)
157     Вызывает DLIB_ASSERT(trees[i].size() > 0, "A tree can't have 0 leaves.")
158     Перебор — for (auto& node : trees[i])
160       Вызывает DLIB_ASSERT(trees[i].size()+leaves[i].size() > node.left, "left node index in tree is too big. There is no associated tree node or leaf.")
161       Вызывает DLIB_ASSERT(trees[i].size()+leaves[i].size() > node.right, "right node index in tree is too big. There is no associated tree node or leaf.")
```

<a id="sym-482233"></a>

## dlib::random_forest_regression_function::get_num_trees

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 167 · function

```
size_t dlib::random_forest_regression_function::get_num_trees() const
```

Возвращает результат trees.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–171

```
170 Возвращает trees.size()
```

<a id="sym-482234"></a>

## dlib::random_forest_regression_function::get_internal_tree_nodes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 173 · function

```
const std::vector<std::vector<internal_tree_node<feature_extractor>>> & dlib::random_forest_regression_function::get_internal_tree_nodes() const
```

Границы Ctags · строки 173–174

```
174 Возвращает trees
```

<a id="sym-482235"></a>

## dlib::random_forest_regression_function::get_tree_leaves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 176 · function

```
const std::vector<std::vector<float>> & dlib::random_forest_regression_function::get_tree_leaves() const
```

Границы Ctags · строки 176–177

```
177 Возвращает leaves
```

<a id="sym-482236"></a>

## dlib::random_forest_regression_function::get_feature_extractor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 179 · function

```
const feature_extractor_type & dlib::random_forest_regression_function::get_feature_extractor() const
```

Границы Ctags · строки 179–180

```
180 Возвращает fe
```

<a id="sym-482237"></a>

## dlib::random_forest_regression_function::operator () 

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 182 · function

```
double dlib::random_forest_regression_function::operator () (const sample_type & x) const
```

AST · строки 182–208

```
186 Вызывает DLIB_ASSERT(get_num_trees() > 0)
188 Объявляет — double accum = 0;
190 Цикл — for (size_t i = 0; i < trees.size(); ++i)
192   Объявляет — auto& tree = trees[i];
194   Объявляет — uint32_t idx = 0;
195   Цикл с условием — while(idx < tree.size())
197     Объявляет — auto feature_value = fe.extract_feature_value(x, tree[idx].split_feature);
198     Если (feature_value < tree[idx].split_threshold)
199       Записывает в idx значение tree[idx].left
200     Иначе
201       Записывает в idx значение tree[idx].right
204   Обновляет accum операцией += с leaves[i][idx-tree.size()]
207 Возвращает accum/trees.size()
```

<a id="sym-482238"></a>

## dlib::serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 210 · function

```
void dlib::serialize(const random_forest_regression_function & item,std::ostream & out)
```

AST · строки 210–216

```
212 Вызывает serialize("random_forest_regression_function", out)
213 Вызывает serialize(item.fe, out)
214 Вызывает serialize(item.trees, out)
215 Вызывает serialize(item.leaves, out)
```

<a id="sym-482239"></a>

## dlib::deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 218 · function

```
void dlib::deserialize(random_forest_regression_function & item,std::istream & in)
```

AST · строки 218–224

```
220 Вызывает check_serialized_version("random_forest_regression_function", in)
221 Вызывает deserialize(item.fe, in)
222 Вызывает deserialize(item.trees, in)
223 Вызывает deserialize(item.leaves, in)
```

<a id="sym-482240"></a>

## dlib::random_forest_regression_trainer::random_forest_regression_trainer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 258 · prototype

```
dlib::random_forest_regression_trainer::random_forest_regression_trainer()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-482241"></a>

## dlib::random_forest_regression_trainer::get_feature_extractor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 261 · function

```
const feature_extractor_type & dlib::random_forest_regression_trainer::get_feature_extractor() const
```

Границы Ctags · строки 261–265

```
264 Возвращает fe_
```

<a id="sym-482242"></a>

## dlib::random_forest_regression_trainer::set_feature_extractor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 267 · function

```
void dlib::random_forest_regression_trainer::set_feature_extractor(const feature_extractor_type & feat_extractor)
```

Выполняет присваивание fe_ из feat_extractor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–272

```
271 Записывает в fe_ значение feat_extractor
```

<a id="sym-482243"></a>

## dlib::random_forest_regression_trainer::set_seed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 274 · function

```
void dlib::random_forest_regression_trainer::set_seed(const std::string & seed)
```

Выполняет присваивание random_seed из seed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–279

```
278 Записывает в random_seed значение seed
```

<a id="sym-482244"></a>

## dlib::random_forest_regression_trainer::get_random_seed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 281 · function

```
const std::string & dlib::random_forest_regression_trainer::get_random_seed() const
```

Границы Ctags · строки 281–285

```
284 Возвращает random_seed
```

<a id="sym-482245"></a>

## dlib::random_forest_regression_trainer::get_num_trees

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 287 · function

```
size_t dlib::random_forest_regression_trainer::get_num_trees() const
```

AST · строки 287–291

```
290 Возвращает num_trees
```

<a id="sym-482246"></a>

## dlib::random_forest_regression_trainer::set_num_trees

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 293 · function

```
void dlib::random_forest_regression_trainer::set_num_trees(size_t num)
```

AST · строки 293–299

```
297 Вызывает DLIB_CASSERT(num > 0)
298 Записывает в num_trees значение num
```

<a id="sym-482247"></a>

## dlib::random_forest_regression_trainer::set_feature_subsampling_fraction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 301 · function

```
void dlib::random_forest_regression_trainer::set_feature_subsampling_fraction(double frac)
```

AST · строки 301–307

```
305 Вызывает DLIB_CASSERT(0 < frac && frac <= 1)
306 Записывает в feature_subsampling_frac значение frac
```

<a id="sym-482248"></a>

## dlib::random_forest_regression_trainer::get_feature_subsampling_frac

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 309 · function

```
double dlib::random_forest_regression_trainer::get_feature_subsampling_frac() const
```

AST · строки 309–313

```
312 Возвращает feature_subsampling_frac
```

<a id="sym-482249"></a>

## dlib::random_forest_regression_trainer::set_min_samples_per_leaf

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 315 · function

```
void dlib::random_forest_regression_trainer::set_min_samples_per_leaf(size_t num)
```

AST · строки 315–321

```
319 Вызывает DLIB_ASSERT(num > 0)
320 Записывает в min_samples_per_leaf значение num
```

<a id="sym-482250"></a>

## dlib::random_forest_regression_trainer::get_min_samples_per_leaf

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 323 · function

```
size_t dlib::random_forest_regression_trainer::get_min_samples_per_leaf() const
```

AST · строки 323–327

```
326 Возвращает min_samples_per_leaf
```

<a id="sym-482251"></a>

## dlib::random_forest_regression_trainer::be_verbose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 329 · function

```
void dlib::random_forest_regression_trainer::be_verbose()
```

Выполняет присваивание verbose из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–333

```
332 Записывает в verbose значение true
```

<a id="sym-482252"></a>

## dlib::random_forest_regression_trainer::be_quiet

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 335 · function

```
void dlib::random_forest_regression_trainer::be_quiet()
```

Выполняет присваивание verbose из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–339

```
338 Записывает в verbose значение false
```

<a id="sym-482253"></a>

## dlib::random_forest_regression_trainer::train

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 341 · function

```
trained_function_type dlib::random_forest_regression_trainer::train(const std::vector<sample_type> & x,const std::vector<double> & y) const
```

AST · строки 341–348

```
346 Объявляет — std::vector<double> junk;
347 Возвращает do_train(x,y,junk,false)
```

<a id="sym-482254"></a>

## dlib::random_forest_regression_trainer::train

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 350 · function

```
trained_function_type dlib::random_forest_regression_trainer::train(const std::vector<sample_type> & x,const std::vector<double> & y,std::vector<double> & oob_values) const
```

Возвращает результат do_train с аргументами x,y,oob_values,true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–357

```
356 Возвращает do_train(x,y,oob_values,true)
```

<a id="sym-482255"></a>

## dlib::random_forest_regression_trainer::do_train

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 361 · function

```
trained_function_type dlib::random_forest_regression_trainer::do_train(const std::vector<sample_type> & x,const std::vector<double> & y,std::vector<double> & oob_values,bool compute_oob_values) const
```

AST · строки 361–591

```
368 Вызывает DLIB_CASSERT(x.size() == y.size())
369 Вызывает DLIB_CASSERT(x.size() > 0)
371 Объявляет — feature_extractor_type fe = fe_;
372 Вызывает fe.setup(x,y)
374 Вызывает DLIB_CASSERT(fe.max_num_feats() != 0)
376 Объявляет — std::vector<std::vector<internal_tree_node<feature_extractor>>> all_trees(num_trees);
377 Объявляет — std::vector<std::vector<float>> all_leaves(num_trees);
379 Объявляет — const size_t feats_per_node = std::max(1.0,std::round(fe.max_num_feats()*feature_subsampling_frac));
388 Объявляет — const uint32_t max_num_nodes = y.size();
390 Объявляет — std::vector<uint32_t> oob_hits;
392 Если (compute_oob_values)
394   Вызывает oob_values.resize(y.size())
395   Вызывает oob_hits.resize(y.size())
399 Объявляет — std::mutex m;
403 Объявляет — auto build_tree = [&](long i) { dlib::rand rnd(random_seed + std::to_string(i)); auto& tree = all_trees[i]; auto& leaves = all_leaves[i]; // Check if there are fewer than min_samples_per_leaf and if so then // don't make any tree.  Just average the things and be done. 
                if (y.size() <= min_samples_per_leaf)
                {
                    leaves.push_back(mean(mat(y)));
                    return;
                }


                double sumy = 0;
                // pick a random bootstrap of the data.
                std::vector<std::pair<float,uint32_t>> idxs(y.size());
                for (auto& idx : idxs) {
                    idx = std::make_pair(0.0f, static_cast<uint32_t>(rnd.get_integer(y.size())));
                    sumy += y[idx.second];
                }

                // We are going to use ranges_to_process as a stack that tracks which
                // range of samples we are going to split next.
                std::vector<range_t> ranges_to_process;
                // start with the root of the tree, i.e. the entire range of training
                // samples.
                ranges_to_process.emplace_back(sumy, 0, static_cast<uint32_t>(y.size()));
                // push an unpopulated root node into the tree.  We will populate it
                // when we process its corresponding range. 
                tree.emplace_back();

                std::vector<typename feature_extractor::feature> feats;

                while(ranges_to_process.size() > 0)
                {
                    // Grab the next range/node to process.
                    const auto range = ranges_to_process.back();
                    ranges_to_process.pop_back();


                    // Get the split features we will consider at this node.
                    fe.get_random_features(rnd, feats_per_node, feats);
                    // Then find the best split
                    auto best_split = find_best_split_among_feats(fe, range, feats, x, y, idxs); 

                    range_t left_split(best_split.left_sum, range.begin, best_split.split_idx);
                    range_t right_split(best_split.right_sum, best_split.split_idx, range.end);

                    DLIB_ASSERT(left_split.begin < left_split.end);
                    DLIB_ASSERT(right_split.begin < right_split.end);

                    // Now that we know the split we can populate the parent node we popped
                    // from ranges_to_process.
                    tree[range.tree_idx].split_threshold = best_split.split_threshold; 
                    tree[range.tree_idx].split_feature = best_split.split_feature; 

                    // If the left split is big enough to make a new interior leaf
                    // node. We also stop splitting if all the samples went into this node.
                    // This could happen if the features are all uniform so there just
                    // isn't any way to split them anymore. if (left_split.size() > min_samples_per_leaf && right_split.size() != 0) { // allocate an interior leaf node for it. left_split.tree_idx = tree.size(); tree.emplace_back(); // set the pointer in the parent node to the newly allocated // node. tree[range.tree_idx].left = left_split.tree_idx; ranges_to_process.emplace_back(left_split); } else { // Add to leaves. Don't forget to set the pointer in the
                        // parent node to the newly allocated leaf node.
                        tree[range.tree_idx].left = leaves.size() + max_num_nodes;
                        leaves.emplace_back(static_cast<float>(left_split.avg()));
                    }


                    // If the right split is big enough to make a new interior leaf
                    // node. We also stop splitting if all the samples went into this node.
                    // This could happen if the features are all uniform so there just
                    // isn't any way to split them anymore. if (right_split.size() > min_samples_per_leaf && left_split.size() != 0) { // allocate an interior leaf node for it. right_split.tree_idx = tree.size(); tree.emplace_back(); // set the pointer in the parent node to the newly allocated // node. tree[range.tree_idx].right = right_split.tree_idx; ranges_to_process.emplace_back(right_split); } else { // Add to leaves. Don't forget to set the pointer in the
                        // parent node to the newly allocated leaf node.
                        tree[range.tree_idx].right = leaves.size() + max_num_nodes;
                        leaves.emplace_back(static_cast<float>(right_split.avg()));
                    }
                } // end while (still building tree)

                // Fix the leaf pointers in the tree now that we know the correct
                // tree.size() value.
                DLIB_CASSERT(max_num_nodes >= tree.size()); 
                const auto offset = max_num_nodes - tree.size();
                for (auto& n : tree)
                {
                    if (n.left >= max_num_nodes)
                        n.left -= offset;
                    if (n.right >= max_num_nodes)
                        n.right -= offset;
                }
                

                if (compute_oob_values)
                {
                    std::sort(idxs.begin(), idxs.end(), 
                        [](const std::pair<float,uint32_t>& a, const std::pair<float,uint32_t>& b) {return a.second<b.second; });

                    std::lock_guard<std::mutex> lock(m);

                    size_t j = 0;
                    for (size_t i = 0; i < oob_values.size(); ++i)
                    {
                        // check if i is in idxs
                        while(j < idxs.size() && i > idxs[j].second)
                            ++j;

                        // i isn't in idxs so it's an oob sample and we should process it. if (j == idxs.size() || idxs[j].second != i) { oob_hits[i]++; // walk the tree to find the leaf value for this oob sample uint32_t idx = 0; while(idx < tree.size()) { auto feature_value = fe.extract_feature_value(x[i], tree[idx].split_feature); if (feature_value < tree[idx].split_threshold) idx = tree[idx].left; else idx = tree[idx].right; } oob_values[i] += leaves[idx-tree.size()]; } } } };
557 Если (verbose)
558   Вызывает parallel_for_verbose(0, num_trees, build_tree)
559 Иначе
560   Вызывает parallel_for(0, num_trees, build_tree)
563 Если (compute_oob_values)
565   Объявляет — double meanval = 0;
566   Объявляет — double cnt = 0;
567   Цикл — for (size_t i = 0; i < oob_values.size(); ++i)
569     Если (oob_hits[i] != 0)
571       Обновляет oob_values[i] операцией /= с oob_hits[i]
572       Обновляет meanval операцией += с oob_values[i]
573       Операция — ++cnt
579   Если (cnt != 0)
581     Объявляет — const double typical_value = meanval/cnt;
582     Цикл — for (size_t i = 0; i < oob_values.size(); ++i)
584       Если (oob_hits[i] == 0)
585         Записывает в oob_values[i] значение typical_value
590 Возвращает trained_function_type(std::move(fe), std::move(all_trees), std::move(all_leaves))
```

<a id="sym-482256"></a>

## dlib::random_forest_regression_trainer::do_train::__anonb3ece56e0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 404 · function

```
dlib::random_forest_regression_trainer::do_train::__anonb3ece56e0102(long i)
```

Лямбда AST · строки 404–555

```
403 Захват лямбды — [&]
405 Объявляет — dlib::rand rnd(random_seed + std::to_string(i));
406 Объявляет — auto& tree = all_trees[i];
407 Объявляет — auto& leaves = all_leaves[i];
411 Если (y.size() <= min_samples_per_leaf)
413   Вызывает leaves.push_back(mean(mat(y)))
414   Завершает вызов без значения
418 Объявляет — double sumy = 0;
420 Объявляет — std::vector<std::pair<float,uint32_t>> idxs(y.size());
421 Перебор — for (auto& idx : idxs)
422   Записывает в idx значение std::make_pair(0.0f, static_cast<uint32_t>(rnd.get_integer(y.size())))
423   Обновляет sumy операцией += с y[idx.second]
428 Объявляет — std::vector<range_t> ranges_to_process;
431 Вызывает ranges_to_process.emplace_back(sumy, 0, static_cast<uint32_t>(y.size()))
434 Вызывает tree.emplace_back()
436 Объявляет — std::vector<typename feature_extractor::feature> feats;
438 Цикл с условием — while(ranges_to_process.size() > 0)
441   Объявляет — const auto range = ranges_to_process.back();
442   Вызывает ranges_to_process.pop_back()
446   Вызывает fe.get_random_features(rnd, feats_per_node, feats)
448   Объявляет — auto best_split = find_best_split_among_feats(fe, range, feats, x, y, idxs);
450   Объявляет — range_t left_split(best_split.left_sum, range.begin, best_split.split_idx);
451   Объявляет — range_t right_split(best_split.right_sum, best_split.split_idx, range.end);
453   Вызывает DLIB_ASSERT(left_split.begin < left_split.end)
454   Вызывает DLIB_ASSERT(right_split.begin < right_split.end)
458   Записывает в tree[range.tree_idx].split_threshold значение best_split.split_threshold
459   Записывает в tree[range.tree_idx].split_feature значение best_split.split_feature
465   Если (left_split.size() > min_samples_per_leaf && right_split.size() != 0)
468     Записывает в left_split.tree_idx значение tree.size()
469     Вызывает tree.emplace_back()
472     Записывает в tree[range.tree_idx].left значение left_split.tree_idx
474     Вызывает ranges_to_process.emplace_back(left_split)
476   Иначе
480     Записывает в tree[range.tree_idx].left значение leaves.size() + max_num_nodes
481     Вызывает leaves.emplace_back(static_cast<float>(left_split.avg()))
489   Если (right_split.size() > min_samples_per_leaf && left_split.size() != 0)
492     Записывает в right_split.tree_idx значение tree.size()
493     Вызывает tree.emplace_back()
496     Записывает в tree[range.tree_idx].right значение right_split.tree_idx
498     Вызывает ranges_to_process.emplace_back(right_split)
500   Иначе
504     Записывает в tree[range.tree_idx].right значение leaves.size() + max_num_nodes
505     Вызывает leaves.emplace_back(static_cast<float>(right_split.avg()))
511 Вызывает DLIB_CASSERT(max_num_nodes >= tree.size())
512 Объявляет — const auto offset = max_num_nodes - tree.size();
513 Перебор — for (auto& n : tree)
515   Если (n.left >= max_num_nodes)
516     Обновляет n.left операцией -= с offset
517   Если (n.right >= max_num_nodes)
518     Обновляет n.right операцией -= с offset
522 Если (compute_oob_values)
524   Вызывает std::sort(idxs.begin(), idxs.end(), [](const std::pair<float,uint32_t>& a, const std::pair<float,uint32_t>& b) {return a.second<b.second; })
527   Объявляет — std::lock_guard<std::mutex> lock(m);
529   Объявляет — size_t j = 0;
530   Цикл — for (size_t i = 0; i < oob_values.size(); ++i)
533     Цикл с условием — while(j < idxs.size() && i > idxs[j].second)
534       Операция — ++j
537     Если (j == idxs.size() || idxs[j].second != i)
539       Операция — oob_hits[i]++
542       Объявляет — uint32_t idx = 0;
543       Цикл с условием — while(idx < tree.size())
545         Объявляет — auto feature_value = fe.extract_feature_value(x[i], tree[idx].split_feature);
546         Если (feature_value < tree[idx].split_threshold)
547           Записывает в idx значение tree[idx].left
548         Иначе
549           Записывает в idx значение tree[idx].right
551       Обновляет oob_values[i] операцией += с leaves[idx-tree.size()]
```

<a id="sym-482257"></a>

## dlib::random_forest_regression_trainer::do_train::__anonb3ece56e0102::__anonb3ece56e0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 525 · function

```
dlib::random_forest_regression_trainer::do_train::__anonb3ece56e0102::__anonb3ece56e0202(const std::pair<float,uint32_t>& a, const std::pair<float,uint32_t>& b)
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — []
525 Возвращает a.second<b.second
```

<a id="sym-482258"></a>

## dlib::random_forest_regression_trainer::range_t::range_t

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 595 · function

```
dlib::random_forest_regression_trainer::range_t::range_t(double sumy,uint32_t begin,uint32_t end)
```

AST · строки 595–599

```
599 Инициализирует — : sumy(sumy), begin(begin), end(end), tree_idx(0)
599 Пустое тело функции.
```

<a id="sym-482259"></a>

## dlib::random_forest_regression_trainer::range_t::size

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 609 · function

```
uint32_t dlib::random_forest_regression_trainer::range_t::size() const
```

AST · строки 609–609

```
609 Возвращает end-begin
```

<a id="sym-482260"></a>

## dlib::random_forest_regression_trainer::range_t::avg

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 610 · function

```
double dlib::random_forest_regression_trainer::range_t::avg() const
```

AST · строки 610–610

```
610 Возвращает sumy/size()
```

<a id="sym-482261"></a>

## dlib::random_forest_regression_trainer::best_split_details::operator <

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 622 · function

```
bool dlib::random_forest_regression_trainer::best_split_details::operator <(const best_split_details & rhs) const
```

Результат определяет оператор < для левого операнда score и правого операнда rhs.score.

AST · строки 622–625

```
624 Возвращает score < rhs.score
```

<a id="sym-482262"></a>

## dlib::random_forest_regression_trainer::find_best_split

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 628 · function

```
best_split_details dlib::random_forest_regression_trainer::find_best_split(const range_t & range,const std::vector<double> & y,const std::vector<std::pair<float,uint32_t>> & idxs)
```

AST · строки 628–685

```
649 Объявляет — size_t best_i = range.begin;
650 Объявляет — double best_score = -1;
651 Объявляет — double left_sum = 0;
652 Объявляет — double best_left_sum = y[idxs[range.begin].second];
653 Объявляет — const auto size = range.size();
654 Объявляет — size_t left_size = 0;
655 Цикл — for (size_t i = range.begin; i+1 < range.end; ++i)
657   Операция — ++left_size
658   Обновляет left_sum операцией += с y[idxs[i].second]
662   Если (idxs[i].first==idxs[i+1].first)
663     Переходит к следующей итерации — continue;
665   Объявляет — const double right_sum = range.sumy-left_sum;
667   Объявляет — const double score = left_sum*left_sum/left_size + right_sum*right_sum/(size-left_size);
669   Если (score > best_score)
671     Записывает в best_score значение score
672     Записывает в best_i значение i
673     Записывает в best_left_sum значение left_sum
677 Объявляет — best_split_details result;
678 Записывает в result.score значение best_score
679 Записывает в result.left_sum значение best_left_sum
680 Записывает в result.right_sum значение range.sumy-best_left_sum
681 Записывает в result.split_idx значение best_i+1
682 Записывает в result.split_threshold значение (idxs[best_i].first+idxs[best_i+1].first)/2
684 Возвращает result
```

<a id="sym-482263"></a>

## dlib::random_forest_regression_trainer::find_best_split_among_feats

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 688 · function

```
best_split_details dlib::random_forest_regression_trainer::find_best_split_among_feats(const feature_extractor & fe,const range_t & range,const std::vector<typename feature_extractor::feature> & feats,const std::vector<sample_type> & x,const std::vector<double> & y,std::vector<std::pair<float,uint32_t>> & idxs)
```

AST · строки 688–723

```
697 Объявляет — auto compare_first = [](const std::pair<float,uint32_t>& a, const std::pair<float,uint32_t>& b) { return a.first<b.first; };
698 Объявляет — best_split_details best;
699 Перебор — for (auto& feat : feats)
703   Цикл — for (auto i = range.begin; i < range.end; ++i)
704     Записывает в idxs[i].first значение fe.extract_feature_value(x[idxs[i].second], feat)
706   Вызывает std::stable_sort(idxs.begin()+range.begin, idxs.begin()+range.end, compare_first)
708   Объявляет — auto split = find_best_split(range, y, idxs);
710   Если (best < split)
712     Записывает в best значение split
713     Записывает в best.split_feature значение feat
718 Цикл — for (auto i = range.begin; i < range.end; ++i)
719   Записывает в idxs[i].first значение fe.extract_feature_value(x[idxs[i].second], best.split_feature)
720 Вызывает std::stable_sort(idxs.begin()+range.begin, idxs.begin()+range.end, compare_first)
722 Возвращает best
```

<a id="sym-482264"></a>

## dlib::random_forest_regression_trainer::find_best_split_among_feats::__anonb3ece56e0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanMeshTracker/Private/rlibv/include/ThirdParty/dlib/dlib_original_sources/random_forest_regression_original_dlib_source.h, строка 697 · function

```
dlib::random_forest_regression_trainer::find_best_split_among_feats::__anonb3ece56e0302(const std::pair<float,uint32_t>& a, const std::pair<float,uint32_t>& b)
```

Лямбда AST · строки 697–697

```
697 Захват лямбды — []
697 Возвращает a.first<b.first
```

<a id="sym-482265"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.cpp, строка 17 · function

```
FText UAssetDefinition_MetaHumanPerformance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHuman", "PerformanceAssetName", "MetaHuman Performance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает NSLOCTEXT("MetaHuman", "PerformanceAssetName", "MetaHuman Performance")
```

<a id="sym-482266"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_MetaHumanPerformance::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FColor::Red
```

<a id="sym-482267"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.cpp, строка 27 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanPerformance::GetAssetClass() const
```

Возвращает результат UMetaHumanPerformance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UMetaHumanPerformance::StaticClass()
```

<a id="sym-482268"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.cpp, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanPerformance::GetAssetCategories() const
```

AST · строки 32–35

```
34 Возвращает FModuleManager::GetModuleChecked<IMetaHumanCoreEditorModule>(TEXT("MetaHumanCoreEditor")).GetMetaHumanAssetCategoryPath()
```

<a id="sym-482269"></a>

## UAssetDefinition_MetaHumanPerformance::OpenAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.cpp, строка 37 · function

```
EAssetCommandResult UAssetDefinition_MetaHumanPerformance::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 37–89

```
39 Объявляет — UE::CaptureData::FImageSequencePathChecker ImageSequencePathChecker(GetAssetDisplayName());
41 Перебор — for (UMetaHumanPerformance* Performance : InOpenArgs.LoadObjects<UMetaHumanPerformance>())
43   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
45     Объявляет — UMetaHumanPerformanceEditor* IdentityAssetEditor = NewObject<UMetaHumanPerformanceEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
46     Вызывает IdentityAssetEditor->SetObjectToEdit(Performance)
47     Вызывает IdentityAssetEditor->Initialize()
49     Объявляет — FString FunctionalityMessage;
51     Если (!FMetaHumanMinSpec::IsSupported())
53       Обновляет FunctionalityMessage операцией += с FText::Format(LOCTEXT("MinSpecPerformanceMessage", "Minimum specification for using a Performance is not met. Stability and performance maybe effected.\n\nMinimum specification is: {0}."), FMetaHumanMinSpec::GetMinSpec()).ToString()
56     Если (!FMetaHumanSupportedRHI::IsSupported())
58       Если (!FunctionalityMessage.IsEmpty())
60         Обновляет FunctionalityMessage операцией += с TEXT("\n\n")
63       Обновляет FunctionalityMessage операцией += с FText::Format(LOCTEXT("UnsupportedRHIPerformanceMessage", "Processing a Performance will not be possible with the current RHI. To enable processing make sure the RHI is set to {0}."), FMetaHumanSupportedRHI::GetSupportedRHINames()).ToString()
66     Если (!FunctionalityMessage.IsEmpty())
68       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(FunctionalityMessage), LOCTEXT("MinSpecPerformanceTitle", "Minimum specification"))
72   Если (Performance)
74     Объявляет — const UFootageCaptureData* FootageCaptureData = Performance->FootageCaptureData;
76     Если (FootageCaptureData)
78       Вызывает ImageSequencePathChecker.Check(*FootageCaptureData)
83 Если (ImageSequencePathChecker.HasError())
85   Вызывает ImageSequencePathChecker.DisplayDialog()
88 Возвращает EAssetCommandResult::Handled
```

<a id="sym-482270"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.h, строка 17 · prototype

```
FText UAssetDefinition_MetaHumanPerformance::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482265)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-482271"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_MetaHumanPerformance::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482266)

<a id="sym-482272"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanPerformance::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482267)

<a id="sym-482273"></a>

## UAssetDefinition_MetaHumanPerformance::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanPerformance::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482268)

<a id="sym-482274"></a>

## UAssetDefinition_MetaHumanPerformance::OpenAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/AssetDefinitions/AssetDefinition_MetaHumanPerformance.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_MetaHumanPerformance::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482269)

<a id="sym-482275"></a>

## UE::MetaHuman::Private::AddFocalLengthProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 26 · function

```
void UE::MetaHuman::Private::AddFocalLengthProperty(IDetailLayoutBuilder & InDetailBuilder,IDetailGroup & InFacialTrackingGroup,UMetaHumanPerformance * InPerformance)
```

AST · строки 26–95

```
28 Объявляет — TSharedRef<IPropertyHandle> FocalLengthProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, FocalLength));
30 Объявляет — IDetailPropertyRow& FocalLengthRow = InFacialTrackingGroup.AddPropertyRow(FocalLengthProperty);
32 Объявляет — TSharedPtr<SWidget> NameWidget;
33 Объявляет — TSharedPtr<SWidget> ValueWidget;
34 Вызывает FocalLengthRow.GetDefaultWidgets(NameWidget, ValueWidget)
36 Операция — FocalLengthRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 5, 0, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText_Lambda([InPerformance]() { if (InPerformance->FocalLength < 0) { return LOCTEXT("FocalNotSetTooltip", "Focal length is set when the \"Estimate\" button is pressed"); } else { return FText::FromString(FString::Printf(TEXT("%.2f pixels"), InPerformance->FocalLength)); } }) .Text_Lambda([InPerformance]() { if (InPerformance->FocalLength < 0) { return LOCTEXT("FocalNotSet", "Not Set"); } else { return FText::FromString(FString::Printf(TEXT("%.2f px"), InPerformance->FocalLength)); } }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 0, 0, 0) [ SNew(SButton) .Text(LOCTEXT("FocalEstimate", "Estimate")) .IsEnabled_Lambda([InPerformance]() { return InPerformance->CanProcess(); }) .OnClicked_Lambda([InPerformance]() { FString ErrorMessage; if (!InPerformance->EstimateFocalLength(ErrorMessage)) { FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(FString::Printf(TEXT("Failed to estimate focal length:\n%s"), *ErrorMessage))); } return FReply::Handled(); }) ] ]
```

<a id="sym-482276"></a>

## UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 51 · function

```
UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040102()
```

Лямбда AST · строки 51–60

```
50 Захват лямбды — [InPerformance]
52 Если (InPerformance->FocalLength < 0)
54   Возвращает LOCTEXT("FocalNotSetTooltip", "Focal length is set when the \"Estimate\" button is pressed")
56 Иначе
58   Возвращает FText::FromString(FString::Printf(TEXT("%.2f pixels"), InPerformance->FocalLength))
```

<a id="sym-482277"></a>

## UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 62 · function

```
UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040202()
```

Лямбда AST · строки 62–71

```
61 Захват лямбды — [InPerformance]
63 Если (InPerformance->FocalLength < 0)
65   Возвращает LOCTEXT("FocalNotSet", "Not Set")
67 Иначе
69   Возвращает FText::FromString(FString::Printf(TEXT("%.2f px"), InPerformance->FocalLength))
```

<a id="sym-482278"></a>

## UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 80 · function

```
UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040302()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [InPerformance]
81 Возвращает InPerformance->CanProcess()
```

<a id="sym-482279"></a>

## UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 84 · function

```
UE::MetaHuman::Private::AddFocalLengthProperty::__anonf8063e040402()
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [InPerformance]
85 Объявляет — FString ErrorMessage;
86 Если (!InPerformance->EstimateFocalLength(ErrorMessage))
88   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(FString::Printf(TEXT("Failed to estimate focal length:\n%s"), *ErrorMessage)))
91 Возвращает FReply::Handled()
```

<a id="sym-482280"></a>

## UE::MetaHuman::Private::AddHeadPoseCalibrationProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 97 · function

```
void UE::MetaHuman::Private::AddHeadPoseCalibrationProperties(UMetaHumanPerformance * InPerformance,IDetailPropertyRow & InOutNeutralPoseCalibrationEnabledRow,IDetailPropertyRow & InOutNeutralPoseCalibrationFrameRow,IDetailPropertyRow & InOutNeutralPoseCalibrationAlphaRow,IDetailPropertyRow & InOutNeutralPoseCalibrationCurvesRow)
```

AST · строки 97–136

```
103 Если (InPerformance->InputType == EDataInputType::MonoFootage)
105   Вызывает InOutNeutralPoseCalibrationEnabledRow.EditCondition(true, {})
106   Вызывает InOutNeutralPoseCalibrationFrameRow.EditCondition(TAttribute<bool>::CreateLambda([InPerformance] { return InPerformance->bNeutralPoseCalibrationEnabled; }), {})
110   Вызывает InOutNeutralPoseCalibrationAlphaRow.EditCondition(TAttribute<bool>::CreateLambda([InPerformance] { return InPerformance->bNeutralPoseCalibrationEnabled; }), {})
114   Вызывает InOutNeutralPoseCalibrationCurvesRow.EditCondition(TAttribute<bool>::CreateLambda([InPerformance] { return InPerformance->bNeutralPoseCalibrationEnabled; }), {})
119   Вызывает InOutNeutralPoseCalibrationEnabledRow.EditConditionHides(false)
120   Вызывает InOutNeutralPoseCalibrationFrameRow.EditConditionHides(false)
121   Вызывает InOutNeutralPoseCalibrationAlphaRow.EditConditionHides(false)
122   Вызывает InOutNeutralPoseCalibrationCurvesRow.EditConditionHides(false)
124 Иначе
126   Вызывает InOutNeutralPoseCalibrationEnabledRow.EditCondition(false, {})
127   Вызывает InOutNeutralPoseCalibrationFrameRow.EditCondition(false, {})
128   Вызывает InOutNeutralPoseCalibrationAlphaRow.EditCondition(false, {})
129   Вызывает InOutNeutralPoseCalibrationCurvesRow.EditCondition(false, {})
131   Вызывает InOutNeutralPoseCalibrationEnabledRow.EditConditionHides(true)
132   Вызывает InOutNeutralPoseCalibrationFrameRow.EditConditionHides(true)
133   Вызывает InOutNeutralPoseCalibrationAlphaRow.EditConditionHides(true)
134   Вызывает InOutNeutralPoseCalibrationCurvesRow.EditConditionHides(true)
```

<a id="sym-482281"></a>

## UE::MetaHuman::Private::AddHeadPoseCalibrationProperties::__anonf8063e040502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 107 · function

```
UE::MetaHuman::Private::AddHeadPoseCalibrationProperties::__anonf8063e040502
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [InPerformance]
108 Возвращает InPerformance->bNeutralPoseCalibrationEnabled
```

<a id="sym-482282"></a>

## UE::MetaHuman::Private::AddHeadPoseCalibrationProperties::__anonf8063e040602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 111 · function

```
UE::MetaHuman::Private::AddHeadPoseCalibrationProperties::__anonf8063e040602
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [InPerformance]
112 Возвращает InPerformance->bNeutralPoseCalibrationEnabled
```

<a id="sym-482283"></a>

## UE::MetaHuman::Private::AddHeadPoseCalibrationProperties::__anonf8063e040702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 115 · function

```
UE::MetaHuman::Private::AddHeadPoseCalibrationProperties::__anonf8063e040702
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [InPerformance]
116 Возвращает InPerformance->bNeutralPoseCalibrationEnabled
```

<a id="sym-482284"></a>

## UE::MetaHuman::Private::AddHeadMovementProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 138 · function

```
void UE::MetaHuman::Private::AddHeadMovementProperties(UMetaHumanPerformance * InPerformance,IDetailPropertyRow & InOutAutoChooseReferenceFrameRow,IDetailPropertyRow & InOutHeadMovementReferenceFrameRow)
```

AST · строки 138–158

```
142 Если (InPerformance->InputType == EDataInputType::DepthFootage || InPerformance->InputType == EDataInputType::MonoFootage)
144   Вызывает InOutAutoChooseReferenceFrameRow.EditCondition(TAttribute<bool>::CreateLambda([] { return true; }), {})
145   Вызывает InOutHeadMovementReferenceFrameRow.EditCondition(TAttribute<bool>::CreateLambda([InPerformance] { return !InPerformance->bAutoChooseHeadMovementReferenceFrame; }), {})
147   Вызывает InOutAutoChooseReferenceFrameRow.EditConditionHides(false)
148   Вызывает InOutHeadMovementReferenceFrameRow.EditConditionHides(false)
150 Иначе
152   Вызывает InOutAutoChooseReferenceFrameRow.EditCondition(TAttribute<bool>::CreateLambda([] { return false; }), {})
153   Вызывает InOutHeadMovementReferenceFrameRow.EditCondition(TAttribute<bool>::CreateLambda([] { return false; }), {})
155   Вызывает InOutAutoChooseReferenceFrameRow.EditConditionHides(true)
156   Вызывает InOutHeadMovementReferenceFrameRow.EditConditionHides(true)
```

<a id="sym-482285"></a>

## UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 144 · function

```
UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040802
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — []
144 Возвращает true
```

<a id="sym-482286"></a>

## UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 145 · function

```
UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040902
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [InPerformance]
145 Возвращает !InPerformance->bAutoChooseHeadMovementReferenceFrame
```

<a id="sym-482287"></a>

## UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 152 · function

```
UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040a02
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает false
```

<a id="sym-482288"></a>

## UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 153 · function

```
UE::MetaHuman::Private::AddHeadMovementProperties::__anonf8063e040b02
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Возвращает false
```

<a id="sym-482289"></a>

## UE::MetaHuman::Private::AddInvertedBooleanProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 161 · function

```
void UE::MetaHuman::Private::AddInvertedBooleanProperty(UMetaHumanPerformance * InPerformance,TSharedRef<IPropertyHandle> InBooleanProperty,IDetailPropertyRow & InOutBooleanRow,FCheckLambda InCheckLambda)
```

AST · строки 161–201

```
163 Объявляет — TSharedPtr<SWidget> NameWidget;
164 Объявляет — TSharedPtr<SWidget> ValueWidget;
166 Вызывает InOutBooleanRow.GetDefaultWidgets(NameWidget, ValueWidget)
168 Операция — InOutBooleanRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([InPerformance, CheckLambda = MoveTemp(InCheckLambda)]() { return CheckLambda() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([InBooleanProperty](ECheckBoxState InState) { InBooleanProperty->SetValue(InState != ECheckBoxState::Checked); }) .IsEnabled_Lambda([InPerformance, InBooleanProperty]() { return InPerformance && InPerformance->CanEditChange(InBooleanProperty->GetProperty()); }) .ToolTipText_Lambda([InBooleanProperty]() { FText OutText; InBooleanProperty->GetValueAsDisplayText(OutText); const FText Inverted = OutText.EqualTo(FText::FromString(TEXT("True"))) ? FText::FromString(TEXT("False")) : FText::FromString(TEXT("True")); return Inverted; }) ]
```

<a id="sym-482290"></a>

## UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 179 · function

```
UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040c02()
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [InPerformance, CheckLambda = MoveTemp(InCheckLambda)]
180 Возвращает CheckLambda() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-482291"></a>

## UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 183 · function

```
UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040d02(ECheckBoxState InState)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [InBooleanProperty]
184 Вызывает InBooleanProperty->SetValue(InState != ECheckBoxState::Checked)
```

<a id="sym-482292"></a>

## UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 187 · function

```
UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040e02()
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [InPerformance, InBooleanProperty]
188 Возвращает InPerformance && InPerformance->CanEditChange(InBooleanProperty->GetProperty())
```

<a id="sym-482293"></a>

## UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040f02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 191 · function

```
UE::MetaHuman::Private::AddInvertedBooleanProperty::__anonf8063e040f02()
```

Лямбда AST · строки 191–199

```
190 Захват лямбды — [InBooleanProperty]
192 Объявляет — FText OutText;
193 Вызывает InBooleanProperty->GetValueAsDisplayText(OutText)
194 Объявляет — const FText Inverted = OutText.EqualTo(FText::FromString(TEXT("True"))) ? FText::FromString(TEXT("False")) : FText::FromString(TEXT("True"));
198 Возвращает Inverted
```

<a id="sym-482294"></a>

## FMetaHumanPerformanceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 205 · function

```
TSharedRef<IDetailCustomization> FMetaHumanPerformanceCustomization::MakeInstance()
```

AST · строки 205–208

```
207 Возвращает MakeShared<FMetaHumanPerformanceCustomization>()
```

<a id="sym-482295"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 210 · function

```
void FMetaHumanPerformanceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 210–608

```
212 Объявляет — using namespace UE::MetaHuman::Private;
214 Объявляет — UMetaHumanPerformance* Performance = nullptr;
217 Если (!InDetailBuilder.GetSelectedObjects().IsEmpty())
219   Записывает в Performance значение Cast<UMetaHumanPerformance>(InDetailBuilder.GetSelectedObjects()[0].Get())
221 Иначе
223   Завершает вызов без значения
226 Объявляет — TSharedPtr<SWidget> NameWidget;
227 Объявляет — TSharedPtr<SWidget> ValueWidget;
229 Объявляет — TSharedRef<IPropertyHandle> CameraProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, Camera));
230 Объявляет — IDetailPropertyRow* CameraRow = InDetailBuilder.EditDefaultProperty(CameraProperty);
231 Вызывает check(CameraRow)
233 Вызывает CameraRow->GetDefaultWidgets(NameWidget, ValueWidget)
235 Объявляет — TSharedRef<SMetaHumanCameraCombo> CameraCombo = SNew(SMetaHumanCameraCombo, &Performance->CameraNames, &Performance->Camera, Performance, CameraProperty.ToSharedPtr());
236 Вызывает Performance->OnSourceDataChanged().AddSP(CameraCombo, &SMetaHumanCameraCombo::HandleSourceDataChanged)
238 Операция — CameraRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ CameraCombo ]
250 Объявляет — TSharedRef<IPropertyHandle> SolveTypeHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, SolveType));
254 Объявляет — const bool bDisableChinCompress = !Performance->HasSolverHierarchicalDefinitionsPlusChinCompressConfig();
255 Если (bDisableChinCompress)
257   Объявляет — uint8 SolveTypeValue = 0;
258   Если (SolveTypeHandle->GetValue(SolveTypeValue) == FPropertyAccess::Success)
260     Объявляет — const UEnum* Enum = StaticEnum<ESolveType>();
261     Если (static_cast<ESolveType>(SolveTypeValue) == ESolveType::AdditionalTweakersPlusChinCompress)
263       Вызывает SolveTypeHandle->SetValue(static_cast<uint8>(ESolveType::AdditionalTweakers))
267   Объявляет — TSharedRef<FPropertyRestriction> Restriction = MakeShared<FPropertyRestriction>( NSLOCTEXT("MetaHumanPerformance", "SolveTypeRestriction", "Additional Tweakers plus Chin Compress is not a valid option for this config") );
272   Вызывает Restriction->AddDisabledValue(TEXT("AdditionalTweakersPlusChinCompress"))
273   Вызывает SolveTypeHandle->AddRestriction(Restriction)
276 Объявляет — TSharedRef<IPropertyHandle> SkipPreviewProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipPreview));
278 Если (Performance->InputType != EDataInputType::MonoFootage)
280   Объявляет — IDetailPropertyRow* SkipPreviewRow = InDetailBuilder.EditDefaultProperty(SkipPreviewProperty);
281   Вызывает check(SkipPreviewRow)
283   Вызывает AddInvertedBooleanProperty(Performance, SkipPreviewProperty, *SkipPreviewRow, [Performance]() { return Performance && Performance->bSkipPreview && Performance->SolveType != ESolveType::Preview; })
289 Объявляет — TSharedRef<IPropertyHandle> SkipFilteringProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipFiltering));
290 Объявляет — IDetailPropertyRow* SkipFilteringRow = InDetailBuilder.EditDefaultProperty(SkipFilteringProperty);
291 Вызывает check(SkipFilteringRow)
293 Вызывает AddInvertedBooleanProperty(Performance, SkipFilteringProperty, *SkipFilteringRow, [Performance]() { return Performance && Performance->bSkipFiltering && Performance->FootageCaptureData; })
298 Объявляет — TSharedRef<IPropertyHandle> SkipTongueSolveProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipTongueSolve));
300 Если (Performance->InputType != EDataInputType::MonoFootage)
302   Объявляет — IDetailPropertyRow* SkipTongueSolveRow = InDetailBuilder.EditDefaultProperty(SkipTongueSolveProperty);
303   Вызывает check(SkipTongueSolveRow)
305   Вызывает AddInvertedBooleanProperty(Performance, SkipTongueSolveProperty, *SkipTongueSolveRow, [Performance]() { return Performance && Performance->bSkipTongueSolve && Performance->GetAudioForProcessing(); })
311 Объявляет — TSharedRef<IPropertyHandle> SkipPerVertexSolveProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipPerVertexSolve));
312 Объявляет — IDetailPropertyRow* SkipPerVertexSolveRow = InDetailBuilder.EditDefaultProperty(SkipPerVertexSolveProperty);
313 Вызывает check(SkipPerVertexSolveRow)
315 Вызывает AddInvertedBooleanProperty(Performance, SkipPerVertexSolveProperty, *SkipPerVertexSolveRow, [Performance]() { return Performance && Performance->bSkipPerVertexSolve && Performance->FootageCaptureData; })
320 Объявляет — TSharedRef<IPropertyHandle> SkipDiagnosticsProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipDiagnostics));
321 Объявляет — IDetailPropertyRow* SkipDiagnosticsRow = InDetailBuilder.EditDefaultProperty(SkipDiagnosticsProperty);
322 Вызывает check(SkipDiagnosticsRow)
324 Вызывает AddInvertedBooleanProperty(Performance, SkipDiagnosticsProperty, *SkipDiagnosticsRow, [Performance]() { return Performance && Performance->bSkipDiagnostics && Performance->FootageCaptureData; })
329 Объявляет — TSharedRef<IPropertyHandle> UserExcludedFramesProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, UserExcludedFrames));
330 Объявляет — TSharedRef<IPropertyHandle> ProcessingExcludedFramesProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, ProcessingExcludedFrames));
332 Объявляет — IDetailCategoryBuilder& ExcludedFramesCategory = InDetailBuilder.EditCategory(UserExcludedFramesProperty->GetDefaultCategoryName());
334 Вызывает ExcludedFramesCategory.AddCustomBuilder(MakeShareable(new FFrameRangeArrayBuilder(UserExcludedFramesProperty, Performance->UserExcludedFrames, &Performance->OnGetCurrentFrame())), false)
335 Вызывает ExcludedFramesCategory.AddCustomBuilder(MakeShareable(new FFrameRangeArrayBuilder(ProcessingExcludedFramesProperty, Performance->ProcessingExcludedFrames)), false)
337 Объявляет — bool bShowAudioChannelDetail = Performance->InputType == EDataInputType::Audio && !Performance->bRealtimeAudio;
338 Объявляет — TSharedRef<IPropertyHandle> AudioChannelProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, AudioChannelIndex));
339 Объявляет — IDetailPropertyRow* AudioChannelRow = InDetailBuilder.EditDefaultProperty(AudioChannelProperty);
341 Если (bShowAudioChannelDetail)
343   Вызывает AudioChannelRow->EditCondition(TAttribute<bool>::CreateLambda([Performance] { return !Performance->bDownmixChannels; }), {})
344   Вызывает AudioChannelRow->EditConditionHides(false)
346 Иначе
348   Вызывает AudioChannelRow->EditCondition(TAttribute<bool>::CreateLambda([] { return false; }), {})
349   Вызывает AudioChannelRow->EditConditionHides(true)
352 Объявляет — TSharedRef<IPropertyHandle> RealtimeAudioMoodProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, RealtimeAudioMood));
353 Объявляет — IDetailPropertyRow* RealtimeAudioMoodRow = InDetailBuilder.EditDefaultProperty(RealtimeAudioMoodProperty);
354 Вызывает check(RealtimeAudioMoodRow)
356 Вызывает RealtimeAudioMoodRow->GetDefaultWidgets(NameWidget, ValueWidget)
358 Операция — RealtimeAudioMoodRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SAudioDrivenAnimationMood, false, RealtimeAudioMoodProperty) ]
368 Объявляет — IDetailCategoryBuilder& DataCategory = InDetailBuilder.EditCategory(TEXT("Data"));
369 Объявляет — IDetailCategoryBuilder& VisualizationCategory = InDetailBuilder.EditCategory(TEXT("Visualization"));
370 Объявляет — IDetailCategoryBuilder& ProcessingCategory = InDetailBuilder.EditCategory(TEXT("Processing Parameters"));
371 Объявляет — IDetailCategoryBuilder& DiagnosticsCategory = InDetailBuilder.EditCategory(TEXT("Processing Diagnostics"));
373 Вызывает DataCategory.SetSortOrder(1000)
374 Вызывает VisualizationCategory.SetSortOrder(1001)
375 Вызывает ProcessingCategory.SetSortOrder(1002)
376 Вызывает ExcludedFramesCategory.SetSortOrder(1003)
377 Вызывает DiagnosticsCategory.SetSortOrder(1004)
379 Объявляет — TSharedRef<IPropertyHandle> AutoChooseReferenceFrameProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bAutoChooseHeadMovementReferenceFrame));
380 Объявляет — TSharedRef<IPropertyHandle> HeadMovementReferenceFrameProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, HeadMovementReferenceFrame));
382 Объявляет — TSharedRef<IPropertyHandle> NeutralPoseCalibrationEnabledProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bNeutralPoseCalibrationEnabled));
383 Объявляет — TSharedRef<IPropertyHandle> NeutralPoseCalibrationFrameProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, NeutralPoseCalibrationFrame));
384 Объявляет — TSharedRef<IPropertyHandle> NeutralPoseCalibrationAlphaProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, NeutralPoseCalibrationAlpha));
385 Объявляет — TSharedRef<IPropertyHandle> NeutralPoseCalibrationCurvesProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, NeutralPoseCalibrationCurves));
387 Объявляет — TSharedRef<IPropertyHandle> FaceTrackingProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bFaceTracking));
388 Объявляет — TSharedRef<IPropertyHandle> BodyTrackingProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bBodyTracking));
389 Объявляет — TSharedRef<IPropertyHandle> BodyHeightProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, BodyHeight));
391 Вызывает InDetailBuilder.HideProperty(FaceTrackingProperty)
392 Вызывает InDetailBuilder.HideProperty(BodyTrackingProperty)
394 Если (Performance->InputType == EDataInputType::MonoFootage)
397   Объявляет — IDetailGroup& FacialTrackingGroup = ProcessingCategory.AddGroup(TEXT("FacialTracking"), LOCTEXT("FacialTracking", "Facial Tracking"), false, true);
399   Операция — FacialTrackingGroup.HeaderRow() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([FaceTrackingProperty] { bool bValue = false; FaceTrackingProperty->GetValue(bValue); return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([FaceTrackingProperty, &FacialTrackingGroup](ECheckBoxState NewState) { FacialTrackingGroup.ToggleExpansion(NewState == ECheckBoxState::Checked); FaceTrackingProperty->SetValue(NewState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("FacialTracking", "Facial Tracking")) ] ]
431   Объявляет — IDetailPropertyRow& SkipPreviewRow = FacialTrackingGroup.AddPropertyRow(SkipPreviewProperty);
432   Вызывает AddInvertedBooleanProperty(Performance, SkipPreviewProperty, SkipPreviewRow, [Performance]() { return Performance && Performance->bSkipPreview && Performance->SolveType != ESolveType::Preview; })
437   Объявляет — IDetailPropertyRow& SkipTongueSolveRow = FacialTrackingGroup.AddPropertyRow(SkipTongueSolveProperty);
438   Вызывает AddInvertedBooleanProperty(Performance, SkipTongueSolveProperty, SkipTongueSolveRow, [Performance]() { return Performance && Performance->bSkipTongueSolve && Performance->GetAudioForProcessing(); })
443   Объявляет — IDetailPropertyRow& AutoChooseReferenceFrameRow = FacialTrackingGroup.AddPropertyRow(AutoChooseReferenceFrameProperty);
444   Объявляет — IDetailPropertyRow& HeadMovementReferenceFrameRow = FacialTrackingGroup.AddPropertyRow(HeadMovementReferenceFrameProperty);
446   Вызывает UE::MetaHuman::Private::AddHeadMovementProperties(Performance, AutoChooseReferenceFrameRow, HeadMovementReferenceFrameRow)
448   Объявляет — IDetailPropertyRow& NeutralPoseCalibrationEnabledRow = FacialTrackingGroup.AddPropertyRow(NeutralPoseCalibrationEnabledProperty);
449   Объявляет — IDetailPropertyRow& NeutralPoseCalibrationFrameRow = FacialTrackingGroup.AddPropertyRow(NeutralPoseCalibrationFrameProperty);
450   Объявляет — IDetailPropertyRow& NeutralPoseCalibrationAlphaRow = FacialTrackingGroup.AddPropertyRow(NeutralPoseCalibrationAlphaProperty);
451   Объявляет — IDetailPropertyRow& NeutralPoseCalibrationCurvesRow = FacialTrackingGroup.AddPropertyRow(NeutralPoseCalibrationCurvesProperty);
453   Вызывает UE::MetaHuman::Private::AddHeadPoseCalibrationProperties(Performance, NeutralPoseCalibrationEnabledRow, NeutralPoseCalibrationFrameRow, NeutralPoseCalibrationAlphaRow, NeutralPoseCalibrationCurvesRow)
459   Вызывает FacialTrackingGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, HeadMovementMode)))
462   Вызывает FacialTrackingGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bHeadStabilization)))
465   Вызывает FacialTrackingGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, MonoSmoothingParams)))
468   Вызывает UE::MetaHuman::Private::AddFocalLengthProperty(InDetailBuilder, FacialTrackingGroup, Performance)
470   Объявляет — IDetailGroup& AdvancedGroup = FacialTrackingGroup.AddGroup( TEXT("Advanced"), LOCTEXT("Advanced", "Advanced"), false);
473   Вызывает AdvancedGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, HeadAllowedRotationLeftRight)))
476   Вызывает AdvancedGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, HeadAllowedRotationUpDown)))
479   Вызывает AdvancedGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, HeadRotationHandler)))
482   Вызывает AdvancedGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, MonocularAnimationPipelineModels)))
485   Если (IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
487     Объявляет — IDetailGroup& BodyTrackingGroup = ProcessingCategory.AddGroup(TEXT("BodyTracking"), LOCTEXT("BodyTracking", "Body Tracking"), false, true);
488     Операция — BodyTrackingGroup.HeaderRow() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([BodyTrackingProperty] { bool bValue = false; BodyTrackingProperty->GetValue(bValue); return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([BodyTrackingProperty, &BodyTrackingGroup](ECheckBoxState NewState) { BodyTrackingGroup.ToggleExpansion(NewState == ECheckBoxState::Checked); BodyTrackingProperty->SetValue(NewState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("BodyTracking", "Body Tracking")) ] ]
519     Объявляет — TSharedRef<IPropertyHandle> AutoBodyHeightProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bAutoBodyHeight));
522     Объявляет — IDetailPropertyRow& AutoBodyHeightRow = BodyTrackingGroup.AddPropertyRow(AutoBodyHeightProperty);
523     Объявляет — IDetailPropertyRow& BodyHeightRow = BodyTrackingGroup.AddPropertyRow(BodyHeightProperty);
524     Вызывает BodyHeightRow.EditCondition(TAttribute<bool>::CreateLambda([Performance] { return !Performance->bAutoBodyHeight; }), {})
525     Вызывает BodyHeightRow.EditConditionHides(false)
527     Вызывает BodyTrackingGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bEnableFootLocking)))
530     Объявляет — IDetailGroup& BodyAdvancedGroup = BodyTrackingGroup.AddGroup( TEXT("Advanced"), LOCTEXT("Advanced", "Advanced"), false);
533     Вызывает BodyAdvancedGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, BodyDetectionConfidence)))
536     Вызывает BodyAdvancedGroup.AddPropertyRow( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, BodyTrackingConfidence)))
542 Иначе
544   Объявляет — IDetailPropertyRow* AutoChooseReferenceFrameRow = InDetailBuilder.EditDefaultProperty(AutoChooseReferenceFrameProperty);
545   Вызывает check(AutoChooseReferenceFrameRow)
547   Объявляет — IDetailPropertyRow* HeadMovementReferenceFrameRow = InDetailBuilder.EditDefaultProperty(HeadMovementReferenceFrameProperty);
548   Вызывает check(HeadMovementReferenceFrameRow)
550   Вызывает UE::MetaHuman::Private::AddHeadMovementProperties(Performance, *AutoChooseReferenceFrameRow, *HeadMovementReferenceFrameRow)
554   Объявляет — IDetailPropertyRow* NeutralPoseCalibrationEnabledRow = InDetailBuilder.EditDefaultProperty(NeutralPoseCalibrationEnabledProperty);
555   Вызывает check(NeutralPoseCalibrationEnabledRow)
556   Объявляет — IDetailPropertyRow* NeutralPoseCalibrationFrameRow = InDetailBuilder.EditDefaultProperty(NeutralPoseCalibrationFrameProperty);
557   Вызывает check(NeutralPoseCalibrationFrameRow)
558   Объявляет — IDetailPropertyRow* NeutralPoseCalibrationAlphaRow = InDetailBuilder.EditDefaultProperty(NeutralPoseCalibrationAlphaProperty);
559   Вызывает check(NeutralPoseCalibrationAlphaRow)
560   Объявляет — IDetailPropertyRow* NeutralPoseCalibrationCurvesRow = InDetailBuilder.EditDefaultProperty(NeutralPoseCalibrationCurvesProperty);
561   Вызывает check(NeutralPoseCalibrationCurvesRow)
563   Вызывает UE::MetaHuman::Private::AddHeadPoseCalibrationProperties(Performance, *NeutralPoseCalibrationEnabledRow, *NeutralPoseCalibrationFrameRow, *NeutralPoseCalibrationAlphaRow, *NeutralPoseCalibrationCurvesRow)
569   Объявляет — IDetailPropertyRow* BodyHeightRow = InDetailBuilder.EditDefaultProperty(BodyHeightProperty);
570   Вызывает check(BodyHeightRow)
571   Вызывает BodyHeightRow->EditCondition(false, {})
572   Вызывает BodyHeightRow->EditConditionHides(true)
575 Объявляет — TSharedRef<IPropertyHandle> ShowSkeletonProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bShowSkeleton));
576 Объявляет — IDetailPropertyRow* ShowSkeletonRow = InDetailBuilder.EditDefaultProperty(ShowSkeletonProperty);
577 Вызывает check(ShowSkeletonRow)
579 Объявляет — TSharedRef<IPropertyHandle> SkeletonOffsetProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, SkeletonOffset));
580 Объявляет — IDetailPropertyRow* SkeletonOffsetRow = InDetailBuilder.EditDefaultProperty(SkeletonOffsetProperty);
581 Вызывает check(SkeletonOffsetRow)
583 Объявляет — TSharedRef<IPropertyHandle> SkeletonColorProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, SkeletonColor));
584 Объявляет — IDetailPropertyRow* SkeletonColorRow = InDetailBuilder.EditDefaultProperty(SkeletonColorProperty);
585 Вызывает check(SkeletonColorRow)
587 Вызывает ShowSkeletonRow->Visibility(TAttribute<EVisibility>::CreateLambda([Performance] { return Performance->InputType == EDataInputType::MonoFootage && Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) ? EVisibility::Visible : EVisibility::Collapsed; }))
592 Вызывает SkeletonOffsetRow->Visibility(TAttribute<EVisibility>::CreateLambda([Performance] { return Performance->InputType == EDataInputType::MonoFootage && Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) ? EVisibility::Visible : EVisibility::Collapsed; }))
597 Вызывает SkeletonColorRow->Visibility(TAttribute<EVisibility>::CreateLambda([Performance] { return Performance->InputType == EDataInputType::MonoFootage && Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) ? EVisibility::Visible : EVisibility::Collapsed; }))
602 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
604   Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
606   Вызывает BodyTracker.CustomizePerformanceDetails(InDetailBuilder)
```

<a id="sym-482296"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041002

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 284 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041002()
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [Performance]
285 Возвращает Performance && Performance->bSkipPreview && Performance->SolveType != ESolveType::Preview
```

<a id="sym-482297"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 294 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041102()
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [Performance]
295 Возвращает Performance && Performance->bSkipFiltering && Performance->FootageCaptureData
```

<a id="sym-482298"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 306 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041202()
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [Performance]
307 Возвращает Performance && Performance->bSkipTongueSolve && Performance->GetAudioForProcessing()
```

<a id="sym-482299"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 316 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041302()
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [Performance]
317 Возвращает Performance && Performance->bSkipPerVertexSolve && Performance->FootageCaptureData
```

<a id="sym-482300"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 325 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041402()
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [Performance]
326 Возвращает Performance && Performance->bSkipDiagnostics && Performance->FootageCaptureData
```

<a id="sym-482301"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 343 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041502
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [Performance]
343 Возвращает !Performance->bDownmixChannels
```

<a id="sym-482302"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 348 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041602
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — []
348 Возвращает false
```

<a id="sym-482303"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 409 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041702
```

Лямбда AST · строки 409–413

```
408 Захват лямбды — [FaceTrackingProperty]
410 Объявляет — bool bValue = false;
411 Вызывает FaceTrackingProperty->GetValue(bValue)
412 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-482304"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 415 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041802(ECheckBoxState NewState)
```

Лямбда AST · строки 415–418

```
414 Захват лямбды — [FaceTrackingProperty, &FacialTrackingGroup]
416 Вызывает FacialTrackingGroup.ToggleExpansion(NewState == ECheckBoxState::Checked)
417 Вызывает FaceTrackingProperty->SetValue(NewState == ECheckBoxState::Checked)
```

<a id="sym-482305"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 433 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041902()
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [Performance]
434 Возвращает Performance && Performance->bSkipPreview && Performance->SolveType != ESolveType::Preview
```

<a id="sym-482306"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 439 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041a02()
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [Performance]
440 Возвращает Performance && Performance->bSkipTongueSolve && Performance->GetAudioForProcessing()
```

<a id="sym-482307"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 498 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041b02
```

Лямбда AST · строки 498–502

```
497 Захват лямбды — [BodyTrackingProperty]
499 Объявляет — bool bValue = false;
500 Вызывает BodyTrackingProperty->GetValue(bValue)
501 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-482308"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 504 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041c02(ECheckBoxState NewState)
```

Лямбда AST · строки 504–507

```
503 Захват лямбды — [BodyTrackingProperty, &BodyTrackingGroup]
505 Вызывает BodyTrackingGroup.ToggleExpansion(NewState == ECheckBoxState::Checked)
506 Вызывает BodyTrackingProperty->SetValue(NewState == ECheckBoxState::Checked)
```

<a id="sym-482309"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 524 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041d02
```

Лямбда AST · строки 524–524

```
524 Захват лямбды — [Performance]
524 Возвращает !Performance->bAutoBodyHeight
```

<a id="sym-482310"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 588 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041e02
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [Performance]
589 Возвращает Performance->InputType == EDataInputType::MonoFootage && Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-482311"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041f02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 593 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e041f02
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [Performance]
594 Возвращает Performance->InputType == EDataInputType::MonoFootage && Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-482312"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e042002

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.cpp, строка 598 · function

```
FMetaHumanPerformanceCustomization::CustomizeDetails::__anonf8063e042002
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [Performance]
599 Возвращает Performance->InputType == EDataInputType::MonoFootage && Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-482313"></a>

## FMetaHumanPerformanceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanPerformanceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0483.md#sym-482294)

<a id="sym-482314"></a>

## FMetaHumanPerformanceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanPerformanceCustomizations.h, строка 16 · prototype

```
void FMetaHumanPerformanceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0483.md#sym-482295)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-482315"></a>

## FMetaHumanSequenceExportCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanSequenceExportCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FMetaHumanSequenceExportCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FMetaHumanSequenceExportCustomization>()
```

<a id="sym-482316"></a>

## FMetaHumanSequenceExportCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanSequenceExportCustomization.cpp, строка 20 · function

```
void FMetaHumanSequenceExportCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 20–45

```
22 Объявляет — TSharedRef<IPropertyHandle> TargetProp = InDetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, TargetMetaHumanClass),UMetaHumanPerformanceExportLevelSequenceSettings::StaticClass());
26 Объявляет — IDetailPropertyRow* PropertyRow = InDetailBuilder.EditDefaultProperty(TargetProp);
28 Операция — PropertyRow->CustomWidget() .NameContent() [ TargetProp->CreatePropertyNameWidget() // uses UPROPERTY DisplayName/tooltip ] .ValueContent() .MinDesiredWidth(400.f) [ // Filtered picker; shows the same icon/thumbnail as stock SNew(SObjectPropertyEntryBox) .PropertyHandle(TargetProp) .AllowedClass(UBlueprint::StaticClass()) .AllowClear(true) .DisplayThumbnail(true) .ThumbnailPool(InDetailBuilder.GetThumbnailPool()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(this, &FMetaHumanSequenceExportCustomization::ShouldFilterBlueprint)) ]
```

<a id="sym-482317"></a>

## FMetaHumanSequenceExportCustomization::ShouldFilterBlueprint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanSequenceExportCustomization.cpp, строка 49 · function

```
bool FMetaHumanSequenceExportCustomization::ShouldFilterBlueprint(const FAssetData & InAssetData) const
```

AST · строки 49–65

```
51 Объявляет — FString ParentPath;
52 Если (!InAssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentPath) || ParentPath.IsEmpty())
54   Возвращает true
58 Объявляет — UClass* NativeParentClass = UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(ParentPath));
59 Если (!NativeParentClass || !NativeParentClass->IsChildOf<AActor>())
61   Возвращает true
64 Возвращает false
```

<a id="sym-482318"></a>

## FMetaHumanSequenceExportCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanSequenceExportCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanSequenceExportCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0483.md#sym-482315)

<a id="sym-482319"></a>

## FMetaHumanSequenceExportCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanSequenceExportCustomization.h, строка 16 · prototype

```
void FMetaHumanSequenceExportCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0483.md#sym-482316)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-482320"></a>

## FMetaHumanSequenceExportCustomization::ShouldFilterBlueprint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Customizations/MetaHumanSequenceExportCustomization.h, строка 20 · prototype

```
bool FMetaHumanSequenceExportCustomization::ShouldFilterBlueprint(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482317)

<a id="sym-482321"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanBodyAnimRetargeter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-482322"></a>

## FMetaHumanBodyAnimRetargeter::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.cpp, строка 14 · function

```
bool FMetaHumanBodyAnimRetargeter::Initialize(const USkeletalMesh * InSourceMesh,const USkeletalMesh * InTargetMesh,const UIKRetargeter * InRetargeter)
```

AST · строки 14–56

```
19 Вызывает check(IsInGameThread())
21 Если (!InSourceMesh || !InTargetMesh || !InRetargeter)
23   Вызывает UE_LOGF(LogMetaHumanBodyAnimRetargeter, Error, "Can't initialize the retargeter with null skeletal mesh or null retargeter.")
24   Возвращает false
27 Вызывает SourceMesh.Reset(InSourceMesh)
28 Вызывает TargetMesh.Reset(InTargetMesh)
30 Объявляет — FRetargetInitParameters InitParams;
31 Записывает в InitParams.SourceSkeletalMesh значение SourceMesh.Get()
32 Записывает в InitParams.TargetSkeletalMesh значение TargetMesh.Get()
33 Записывает в InitParams.RetargeterAsset значение InRetargeter
34 Вызывает Processor.Initialize(InitParams)
36 Если (!Processor.IsInitialized())
38   Вызывает UE_LOGF(LogMetaHumanBodyAnimRetargeter, Error, "Retargeter processor failed to initialize.")
39   Возвращает false
43 Записывает в Profile значение FRetargetProfile()
44 Вызывает Profile.FillProfileWithAssetSettings(InRetargeter)
46 Если (Algo::AnyOf(Processor.GetRetargetOps(), [](const FInstancedStruct& OpStruct) { const FIKRetargetOpBase& Op = OpStruct.Get<FIKRetargetOpBase>(); return Op.IsEnabled() && !Op.IsInitialized(); }))
52   Вызывает UE_LOGF(LogMetaHumanBodyAnimRetargeter, Warning, "Retargeter '%ls' is not fully configured and may produce incorrect animation", *InRetargeter->GetName())
55 Возвращает true
```

<a id="sym-482323"></a>

## FMetaHumanBodyAnimRetargeter::Initialize::__anon2d1e08d30102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.cpp, строка 47 · function

```
FMetaHumanBodyAnimRetargeter::Initialize::__anon2d1e08d30102(const FInstancedStruct& OpStruct)
```

Лямбда AST · строки 47–50

```
46 Захват лямбды — []
48 Объявляет — const FIKRetargetOpBase& Op = OpStruct.Get<FIKRetargetOpBase>();
49 Возвращает Op.IsEnabled() && !Op.IsInitialized()
```

<a id="sym-482324"></a>

## FMetaHumanBodyAnimRetargeter::RetargetFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.cpp, строка 58 · function

```
void FMetaHumanBodyAnimRetargeter::RetargetFrame(const TMap<FString,FTransform> & InBodyAnimationData,TMap<FString,FTransform> & OutBodyAnimationData,float InDeltaTime)
```

AST · строки 58–133

```
63 Вызывает check(IsInGameThread())
65 Если (!Processor.IsInitialized())
67   Завершает вызов без значения
70 Объявляет — const FReferenceSkeleton& SourceRefSkeleton = SourceMesh->GetRefSkeleton();
71 Объявляет — TArray<FTransform> SourceGlobalPose = SourceRefSkeleton.GetRefBonePose();
73 Цикл — for (int32 BoneIndex = 0; BoneIndex < SourceRefSkeleton.GetNum(); ++BoneIndex)
75   Объявляет — const FString BoneName = SourceRefSkeleton.GetBoneName(BoneIndex).ToString();
76   Объявляет — const FTransform* LocalTransform = InBodyAnimationData.Find(BoneName);
77   Если (!LocalTransform)
79     Объявляет — const int32 ParentIndex = SourceRefSkeleton.GetParentIndex(BoneIndex);
80     Если (ParentIndex != INDEX_NONE)
82       Записывает в SourceGlobalPose[BoneIndex] значение SourceGlobalPose[BoneIndex] * SourceGlobalPose[ParentIndex]
85   Иначе
87     Объявляет — const int32 ParentIndex = SourceRefSkeleton.GetParentIndex(BoneIndex);
88     Если (ParentIndex == INDEX_NONE)
90       Записывает в SourceGlobalPose[BoneIndex] значение *LocalTransform
92     Иначе
94       Записывает в SourceGlobalPose[BoneIndex] значение *LocalTransform * SourceGlobalPose[ParentIndex]
100 Перебор — for (FTransform& Transform : SourceGlobalPose)
102   Вызывает Transform.SetScale3D(FVector::OneVector)
106 Вызывает Processor.ApplySourceScaleToPose(SourceGlobalPose)
108 Объявляет — FRetargetRunParameters RunParams;
109 Записывает в RunParams.SourceGlobalPose значение &SourceGlobalPose
110 Записывает в RunParams.Profile значение &Profile
111 Записывает в RunParams.DeltaTime значение InDeltaTime
112 Объявляет — const TArray<FTransform>& TargetGlobalPose = Processor.RunRetargeter(RunParams);
114 Объявляет — const FReferenceSkeleton& TargetRefSkeleton = TargetMesh->GetRefSkeleton();
116 Вызывает OutBodyAnimationData.Reset()
117 Вызывает OutBodyAnimationData.Reserve(TargetRefSkeleton.GetNum())
119 Цикл — for (int32 BoneIndex = 0; BoneIndex < TargetRefSkeleton.GetNum(); ++BoneIndex)
121   Объявляет — const FString BoneName = TargetRefSkeleton.GetBoneName(BoneIndex).ToString();
122   Объявляет — const int32 ParentIndex = TargetRefSkeleton.GetParentIndex(BoneIndex);
124   Если (ParentIndex == INDEX_NONE)
126     Вызывает OutBodyAnimationData.Add(BoneName, TargetGlobalPose[BoneIndex])
128   Иначе
130     Вызывает OutBodyAnimationData.Add(BoneName, TargetGlobalPose[BoneIndex].GetRelativeTransform(TargetGlobalPose[ParentIndex]))
```

<a id="sym-482325"></a>

## FMetaHumanBodyAnimRetargeter::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.h, строка 15 · prototype

```
bool FMetaHumanBodyAnimRetargeter::Initialize(const USkeletalMesh * InSourceMesh,const USkeletalMesh * InTargetMesh,const UIKRetargeter * InRetargeter)
```

[Разбор связанной реализации](symbols-0483.md#sym-482322)

<a id="sym-482326"></a>

## FMetaHumanBodyAnimRetargeter::IsInitialized

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.h, строка 17 · function

```
bool FMetaHumanBodyAnimRetargeter::IsInitialized() const
```

Возвращает результат Processor.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает Processor.IsInitialized()
```

<a id="sym-482327"></a>

## FMetaHumanBodyAnimRetargeter::RetargetFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanBodyAnimRetargeter.h, строка 19 · prototype

```
void FMetaHumanBodyAnimRetargeter::RetargetFrame(const TMap<FString,FTransform> & InBodyAnimationData,TMap<FString,FTransform> & OutBodyAnimationData,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0483.md#sym-482324)

<a id="sym-482328"></a>

## UE::Private::CaptureDataUtils::GetCalibrationForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 104 · function

```
TOptional<FCameraCalibration> UE::Private::CaptureDataUtils::GetCalibrationForView(const TArray<FCameraCalibration> & InCameraCalibrations,TObjectPtr<const UImgMediaSource> InView,int32 InViewIndex)
```

AST · строки 104–138

```
108 Вызывает check(InView)
110 Объявляет — UPackage* Package = InView->GetPackage();
111 Вызывает check(Package)
113 Объявляет — FMetaData& MetaData = Package->GetMetaData();
115 Объявляет — FName CameraIdTag = GET_MEMBER_NAME_CHECKED(UCaptureMetadata, CameraId);
116 Если (MetaData.HasValue(InView, CameraIdTag))
118   Объявляет — FString CameraId = MetaData.GetValue(InView, CameraIdTag);
120   Объявляет — const FCameraCalibration* Found = InCameraCalibrations.FindByPredicate([CameraId](const FCameraCalibration& InCameraCalibration) { return InCameraCalibration.CameraId == CameraId; });
126   Если (Found)
128     Возвращает *Found
132 Если (InCameraCalibrations.IsValidIndex(InViewIndex))
134   Возвращает InCameraCalibrations[InViewIndex]
137 Возвращает {}
```

<a id="sym-482329"></a>

## UE::Private::CaptureDataUtils::GetCalibrationForView::__anonddaebffd0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 122 · function

```
UE::Private::CaptureDataUtils::GetCalibrationForView::__anonddaebffd0202(const FCameraCalibration& InCameraCalibration)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [CameraId]
123 Возвращает InCameraCalibration.CameraId == CameraId
```

<a id="sym-482330"></a>

## UMetaHumanPerformance::UMetaHumanPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 141 · function

```
UMetaHumanPerformance::UMetaHumanPerformance()
```

AST · строки 141–158

```
143 Записывает в HeadMovementReferenceFrame значение 0
144 Записывает в bAutoChooseHeadMovementReferenceFrame значение 1
146 Записывает в ViewportSettings значение CreateDefaultSubobject<UMetaHumanPerformanceViewportSettings>(TEXT("MetaHuman Performance Viewport Settings"))
148 Записывает в HeadMovementReferenceFrameCalculated значение -1
150 Записывает в bMetaHumanAuthoringObjectsPresent значение FMetaHumanAuthoringObjects::ArePresent()
152 Объявляет — static constexpr const TCHAR* SmoothingPath = TEXT("/MetaHumanCoreTech/RealtimeMono/DefaultSmoothing.DefaultSmoothing");
153 Записывает в MonoSmoothingParams значение LoadObject<UMetaHumanRealtimeSmoothingParams>(GetTransientPackage(), SmoothingPath)
155 Ветка препроцессора — #if WITH_EDITOR
156   Вызывает OnProcessingFinishedDelegate.AddUObject(this, &UMetaHumanPerformance::SendTelemetryForProcessFootageRequest)
```

<a id="sym-482331"></a>

## UMetaHumanPerformance::BeginDestroy

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 160 · function

```
void UMetaHumanPerformance::BeginDestroy()
```

AST · строки 160–168

```
162 Перебор — for (TSharedPtr<UE::MetaHuman::Pipeline::FPipeline> Pipeline : Pipelines)
164   Вызывает Pipeline->Reset()
167 Вызывает Super::BeginDestroy()
```

<a id="sym-482332"></a>

## UMetaHumanPerformance::GetPrimaryAssetId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 170 · function

```
FPrimaryAssetId UMetaHumanPerformance::GetPrimaryAssetId() const
```

AST · строки 170–182

```
173 Если (FCoreUObjectDelegates::GetPrimaryAssetIdForObject.IsBound() && (IsAsset() || (HasAnyFlags(RF_ClassDefaultObject) && !GetClass()->HasAnyClassFlags(CLASS_Native))) )
178   Возвращает FCoreUObjectDelegates::GetPrimaryAssetIdForObject.Execute(this)
181 Возвращает FPrimaryAssetId(GetClass()->GetFName(), GetFName())
```

<a id="sym-482333"></a>

## UMetaHumanPerformance::PreEditChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 184 · function

```
void UMetaHumanPerformance::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

AST · строки 184–191

```
186 Вызывает Super::PreEditChange(InPropertyAboutToChange)
188 Записывает в PreviousTimecodeAlignment значение TimecodeAlignment
189 Записывает в PreviousFootageCaptureData значение FootageCaptureData
190 Записывает в PreviousDefaultSolver значение DefaultSolver
```

<a id="sym-482334"></a>

## UMetaHumanPerformance::HasFrameRateNominatorEqualZero

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 193 · function

```
bool UMetaHumanPerformance::HasFrameRateNominatorEqualZero()
```

AST · строки 193–230

```
195 Если (!FootageCaptureData)
197   Возвращает false
200 Объявляет — bool bNumeratorIsZero = false;
203 Если (FMath::IsNearlyZero(FootageCaptureData->Metadata.FrameRate))
205   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Capture data frame rate is zero. Please set a valid value before using this capture data.")
206   Записывает в bNumeratorIsZero значение true
209 Цикл — for (int32 Index = 0; Index < FootageCaptureData->ImageSequences.Num(); ++Index)
211   Объявляет — const TObjectPtr<UImgMediaSource>& ImageSequence = FootageCaptureData->ImageSequences[Index];
212   Если (IsValid(ImageSequence) && ImageSequence->FrameRateOverride.Numerator == 0)
214     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Image sequence with index=%d has frame rate numerator equal zero. Please set a valid value before using this sequence.", Index)
215     Обновляет bNumeratorIsZero операцией |= с true
219 Цикл — for (int32 Index = 0; Index < FootageCaptureData->DepthSequences.Num(); ++Index)
221   Объявляет — const TObjectPtr<UImgMediaSource>& DepthSequence = FootageCaptureData->DepthSequences[Index];
222   Если (IsValid(DepthSequence) && DepthSequence->FrameRateOverride.Numerator == 0)
224     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Depth sequence with index=%d has frame rate numerator equal zero. Please set a valid value before using this sequence.", Index)
225     Обновляет bNumeratorIsZero операцией |= с true
229 Возвращает bNumeratorIsZero
```

<a id="sym-482335"></a>

## UMetaHumanPerformance::HasEmptyProcessingLimits

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 232 · function

```
bool UMetaHumanPerformance::HasEmptyProcessingLimits() const
```

AST · строки 232–236

```
234 Возвращает ProcessingLimitFrameRange.GetLowerBoundValue().Value >= ProcessingLimitFrameRange.GetUpperBoundValue().Value
```

<a id="sym-482336"></a>

## UMetaHumanPerformance::ApplySourceDataChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 238 · function

```
void UMetaHumanPerformance::ApplySourceDataChange()
```

AST · строки 238–302

```
240 Объявляет — const uint32 OldStart = StartFrameToProcess;
241 Объявляет — const uint32 OldEnd = EndFrameToProcess;
243 Вызывает UpdateFrameRanges()
245 Объявляет — const uint32 LimitLower = ProcessingLimitFrameRange.GetLowerBoundValue().Value;
246 Объявляет — const uint32 LimitUpper = ProcessingLimitFrameRange.GetUpperBoundValue().Value;
251 Если (HasEmptyProcessingLimits() && OldEnd > OldStart && !bHasPendingProcessingRange)
253   Записывает в bHasPendingProcessingRange значение true
254   Записывает в PendingStartFrameToProcess значение OldStart
255   Записывает в PendingEndFrameToProcess значение OldEnd
258 Если (bHasPendingProcessingRange && !HasEmptyProcessingLimits())
265   Объявляет — const bool bRequestOverlapsLimits = (PendingStartFrameToProcess <= LimitUpper) && (PendingEndFrameToProcess >= LimitLower);
266   Если (bRequestOverlapsLimits)
268     Записывает в EndFrameToProcess значение FMath::Clamp(PendingEndFrameToProcess, LimitLower, LimitUpper)
269     Записывает в StartFrameToProcess значение FMath::Clamp(PendingStartFrameToProcess, LimitLower, EndFrameToProcess)
271   Иначе
273     Записывает в StartFrameToProcess значение LimitLower
274     Записывает в EndFrameToProcess значение LimitUpper
276   Записывает в bHasPendingProcessingRange значение false
278 Иначе
280   Записывает в StartFrameToProcess значение LimitLower
281   Записывает в EndFrameToProcess значение LimitUpper
285 Если (EndFrameToProcess > StartFrameToProcess)
287   Записывает в HeadMovementReferenceFrame значение FMath::Clamp(HeadMovementReferenceFrame, StartFrameToProcess, EndFrameToProcess - 1)
288   Записывает в NeutralPoseCalibrationFrame значение FMath::Clamp(NeutralPoseCalibrationFrame, StartFrameToProcess, EndFrameToProcess - 1)
291 Вызывает ResetOutput(true)
292 Вызывает UserExcludedFrames.Reset()
294 Ветка препроцессора — #if WITH_EDITOR
295   Объявляет — constexpr bool bResetRanges = true;
296   Вызывает OnSourceDataChangedDelegate.Broadcast(FootageCaptureData, GetAudioForProcessing(), bResetRanges)
297   Вызывает OnFrameRangeChangedDelegate.Broadcast(StartFrameToProcess, EndFrameToProcess)
298   Вызывает OnIdentityChangedDelegate.Broadcast(Identity)
301 Вызывает UpdateCaptureDataConfigName()
```

<a id="sym-482337"></a>

## UMetaHumanPerformance::SubscribeFootageObserver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 304 · function

```
void UMetaHumanPerformance::SubscribeFootageObserver(UFootageCaptureData * InFootage)
```

AST · строки 304–312

```
306 Если (!InFootage || SubscribedFootageCaptureData == InFootage)
308   Завершает вызов без значения
310 Вызывает InFootage->OnCaptureDataInternalsChanged().AddUObject(this, &UMetaHumanPerformance::OnCaptureDataInternalsChanged)
311 Записывает в SubscribedFootageCaptureData значение InFootage
```

<a id="sym-482338"></a>

## UMetaHumanPerformance::UnsubscribeFootageObserver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 314 · function

```
void UMetaHumanPerformance::UnsubscribeFootageObserver(UFootageCaptureData * InFootage)
```

AST · строки 314–325

```
316 Если (!InFootage)
318   Завершает вызов без значения
320 Вызывает InFootage->OnCaptureDataInternalsChanged().RemoveAll(this)
321 Если (SubscribedFootageCaptureData == InFootage)
323   Записывает в SubscribedFootageCaptureData значение nullptr
```

<a id="sym-482339"></a>

## UMetaHumanPerformance::SetFootageCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 327 · function

```
void UMetaHumanPerformance::SetFootageCaptureData(UFootageCaptureData * InFootageCaptureData)
```

AST · строки 327–352

```
329 Вызывает UnsubscribeFootageObserver(FootageCaptureData)
331 Записывает в FootageCaptureData значение InFootageCaptureData
333 Вызывает Camera.Reset()
334 Вызывает UFootageCaptureData::PopulateCameraNames(FootageCaptureData, Camera, CameraNames)
335 Записывает в FocalLength значение -1
337 Если (HasFrameRateNominatorEqualZero())
339   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "SetFootageCaptureData: footage capture data has invalid frame rate; assignment rejected.")
340   Записывает в FootageCaptureData значение nullptr
341   Вызывает Camera.Reset()
342   Вызывает CameraNames.Reset()
343   Вызывает ApplySourceDataChange()
344   Завершает вызов без значения
347 Вызывает SetFaceTrackingModels()
349 Вызывает ApplySourceDataChange()
351 Вызывает SubscribeFootageObserver(FootageCaptureData)
```

<a id="sym-482340"></a>

## UMetaHumanPerformance::SetFaceTrackingModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 354 · function

```
void UMetaHumanPerformance::SetFaceTrackingModels()
```

AST · строки 354–368

```
356 Если (bBodyTracking)
358   Вызывает MonocularAnimationPipelineModels.SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration::SmallFace)
360 Иначе
360   Если (FootageCaptureData && FootageCaptureData->Metadata.DeviceClass == EFootageDeviceClass::StereoHMC)
362     Вызывает MonocularAnimationPipelineModels.SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration::StereoHMC)
364   Иначе
366     Вызывает MonocularAnimationPipelineModels.SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration::Default)
```

<a id="sym-482341"></a>

## UMetaHumanPerformance::SetInputType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 371 · function

```
void UMetaHumanPerformance::SetInputType(EDataInputType InInputType)
```

AST · строки 371–411

```
373 Записывает в InputType значение InInputType
378 Записывает в BodyTrackerFinalPipelineStage значение 0
381 Если (InputType != EDataInputType::Audio)
383   Если (HasFrameRateNominatorEqualZero())
385     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "SetInputType: footage capture data has invalid frame rate; resetting footage.")
386     Вызывает UnsubscribeFootageObserver(FootageCaptureData)
388     Записывает в FootageCaptureData значение nullptr
389     Вызывает Camera.Reset()
390     Вызывает CameraNames.Reset()
391     Вызывает ApplySourceDataChange()
392     Ветка препроцессора — #if WITH_EDITOR
393       Вызывает OnDataInputTypeChangedDelegate.Broadcast(InputType)
395     Завершает вызов без значения
399 Вызывает ApplySourceDataChange()
400 Ветка препроцессора — #if WITH_EDITOR
401   Вызывает OnDataInputTypeChangedDelegate.Broadcast(InputType)
404 Объявляет — UFootageCaptureData* const ShouldSubscribeTo = (InputType != EDataInputType::Audio) ? FootageCaptureData.Get() : nullptr;
406 Если (SubscribedFootageCaptureData != ShouldSubscribeTo)
408   Вызывает UnsubscribeFootageObserver(SubscribedFootageCaptureData.Get())
409   Вызывает SubscribeFootageObserver(ShouldSubscribeTo)
```

<a id="sym-482342"></a>

## UMetaHumanPerformance::SetAudio

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 413 · function

```
void UMetaHumanPerformance::SetAudio(USoundWave * InAudio)
```

AST · строки 413–423

```
415 Записывает в Audio значение InAudio
417 Если (InputType != EDataInputType::Audio)
419   Завершает вызов без значения
422 Вызывает ApplySourceDataChange()
```

<a id="sym-482343"></a>

## UMetaHumanPerformance::SetIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 425 · function

```
void UMetaHumanPerformance::SetIdentity(UMetaHumanIdentity * InIdentity)
```

AST · строки 425–432

```
427 Записывает в Identity значение InIdentity
428 Вызывает ResetOutput(true)
429 Ветка препроцессора — #if WITH_EDITOR
430   Вызывает OnIdentityChangedDelegate.Broadcast(Identity)
```

<a id="sym-482344"></a>

## UMetaHumanPerformance::SetProcessingRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 434 · function

```
void UMetaHumanPerformance::SetProcessingRange(int32 InStartFrame,int32 InEndFrame)
```

AST · строки 434–496

```
436 Объявляет — const uint32 LimitLower = ProcessingLimitFrameRange.GetLowerBoundValue().Value;
437 Объявляет — const uint32 LimitUpper = ProcessingLimitFrameRange.GetUpperBoundValue().Value;
440 Объявляет — const uint32 SafeStart = static_cast<uint32>(FMath::Max(0, InStartFrame));
441 Объявляет — const uint32 SafeEnd = static_cast<uint32>(FMath::Max(0, InEndFrame));
446 Если (HasEmptyProcessingLimits())
448   Записывает в bHasPendingProcessingRange значение true
449   Записывает в PendingStartFrameToProcess значение SafeStart
450   Записывает в PendingEndFrameToProcess значение SafeEnd
451   Завершает вызов без значения
454 Записывает в bHasPendingProcessingRange значение false
459 Объявляет — const bool bRequestOverlapsLimits = (SafeStart <= LimitUpper) && (SafeEnd >= LimitLower);
460 Если (bRequestOverlapsLimits)
462   Записывает в EndFrameToProcess значение FMath::Clamp(SafeEnd, LimitLower, LimitUpper)
463   Записывает в StartFrameToProcess значение FMath::Clamp(SafeStart, LimitLower, EndFrameToProcess)
465 Иначе
467   Записывает в StartFrameToProcess значение LimitLower
468   Записывает в EndFrameToProcess значение LimitUpper
471 Ветка препроцессора — #if WITH_EDITOR
472   Вызывает OnFrameRangeChangedDelegate.Broadcast(StartFrameToProcess, EndFrameToProcess)
476 Если (EndFrameToProcess > StartFrameToProcess)
478   Объявляет — const uint32 NewHMRF = FMath::Clamp(HeadMovementReferenceFrame, StartFrameToProcess, EndFrameToProcess - 1);
479   Если (NewHMRF != HeadMovementReferenceFrame)
481     Записывает в HeadMovementReferenceFrame значение NewHMRF
482     Ветка препроцессора — #if WITH_EDITOR
483       Вызывает OnHeadMovementReferenceFrameChangedDelegate.Broadcast(bAutoChooseHeadMovementReferenceFrame, NewHMRF)
487   Объявляет — const uint32 NewNPCF = FMath::Clamp(NeutralPoseCalibrationFrame, StartFrameToProcess, EndFrameToProcess - 1);
488   Если (NewNPCF != NeutralPoseCalibrationFrame)
490     Записывает в NeutralPoseCalibrationFrame значение NewNPCF
491     Ветка препроцессора — #if WITH_EDITOR
492       Вызывает OnNeutralPoseCalibrationChangedDelegate.Broadcast()
```

<a id="sym-482345"></a>

## UMetaHumanPerformance::SetControlRigAssetReference

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 498 · function

```
void UMetaHumanPerformance::SetControlRigAssetReference(const FControlRigAssetStrongReference & InControlRigAssetReference)
```

AST с фрагментами · строки 498–511

```
500 Записывает в ControlRigAssetReference значение InControlRigAssetReference
501 Если (!ControlRigAssetReference.IsValid())
503   Вызывает LoadDefaultControlRig()
505 Ветка препроцессора — #if WITH_EDITOR
506   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnControlRigClassChangedDelegate.Broadcast(ControlRigAssetReference.GetBlueprintClass());
508   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnControlRigAssetReferenceChangedDelegate.Broadcast(ControlRigAssetReference);
```

<a id="sym-482346"></a>

## UMetaHumanPerformance::SetDepthDistanceRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 513 · function

```
void UMetaHumanPerformance::SetDepthDistanceRange(float InMinDistance,float InMaxDistance)
```

AST · строки 513–517

```
515 Записывает в MaxDistance значение FMath::Max(0.0f, InMaxDistance)
516 Записывает в MinDistance значение FMath::Clamp(InMinDistance, 0.0f, MaxDistance)
```

<a id="sym-482347"></a>

## UMetaHumanPerformance::ShouldFilterControlRigAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 519 · function

```
bool UMetaHumanPerformance::ShouldFilterControlRigAsset(const FAssetData & InAssetData)
```

AST · строки 519–527

```
522 Объявляет — constexpr bool bCheckSkeleton = false;
523 Объявляет — constexpr bool bCheckAnimatable = false;
524 Объявляет — constexpr bool bCheckInversion = true;
525 Объявляет — static FControlRigClassFilter Filter(bCheckSkeleton, bCheckAnimatable, bCheckInversion, nullptr);
526 Возвращает !Filter.MatchesFilter(InAssetData)
```

<a id="sym-482348"></a>

## UMetaHumanPerformance::ShouldFilterVisualizationObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 529 · function

```
bool UMetaHumanPerformance::ShouldFilterVisualizationObject(const FAssetData & InAssetData)
```

AST · строки 529–565

```
531 Если (!bBodyTracking && InAssetData.AssetClassPath == USkeletalMesh::StaticClass()->GetClassPathName())
533   Возвращает false
536 Если (bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) && InAssetData.AssetClassPath == UBlueprint::StaticClass()->GetClassPathName())
538   Объявляет — FString NativeParent;
539   Если (InAssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, NativeParent))
541     Объявляет — static const FTopLevelAssetPath ParentAssetPath(TEXT("/Script/Engine"), TEXT("Actor"));
543     Объявляет — const FSoftClassPath SoftClass(NativeParent);
544     Объявляет — const FTopLevelAssetPath AsTopLevel = SoftClass.GetAssetPath();
545     Если (ParentAssetPath == AsTopLevel)
547       Объявляет — const IAssetRegistry& Registry = IAssetRegistry::GetChecked();
549       Объявляет — TArray<FName> HardPackageDeps;
551       Вызывает Registry.GetDependencies(InAssetData.PackageName, HardPackageDeps, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::FDependencyQuery { UE::AssetRegistry::EDependencyQuery::Hard })
555       Объявляет — const bool bDependsOnMHRuntime = HardPackageDeps.Contains(FName(TEXT("/Script/MetaHumanSDKRuntime")));
558       Возвращает !bDependsOnMHRuntime
564 Возвращает true
```

<a id="sym-482349"></a>

## UMetaHumanPerformance::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 567 · function

```
void UMetaHumanPerformance::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST с фрагментами · строки 567–864

```
569 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
571 Если (FProperty* Property = InPropertyChangedEvent.Property)
573   Объявляет — const FName PropertyName = *Property->GetName();
574   Объявляет — FName MemberPropertyName;
576   Если (InPropertyChangedEvent.MemberProperty)
578     Записывает в MemberPropertyName значение *InPropertyChangedEvent.MemberProperty->GetName()
581   Объявляет — const bool bDataInputTypeChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, InputType);
582   Объявляет — const bool bFootageCaptureDataChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, FootageCaptureData);
583   Объявляет — const bool bAudioChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Audio);
584   Объявляет — const bool bCameraChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Camera);
585   Объявляет — bool bTimecodeAlignmentChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, TimecodeAlignment);
586   Объявляет — const bool bIdentityChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Identity);
587   Объявляет — const bool bVisualizeObjectChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, VisualizationObject);
588   Объявляет — const bool bShowSkeletonChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bShowSkeleton);
589   Объявляет — const bool bSkeletonOffsetChanged = MemberPropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, SkeletonOffset);
590   Объявляет — const bool bSkeletonColorChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, SkeletonColor);
591   Объявляет — const bool bStartFrameChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, StartFrameToProcess);
592   Объявляет — const bool bEndFrameChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, EndFrameToProcess);
593   Объявляет — const bool bRealtimeAudioChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bRealtimeAudio);
594   Объявляет — const bool bControlRigClassChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ControlRigAssetReference);
595   Объявляет — const bool bDefaultSolverChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, DefaultSolver);
596   Объявляет — const bool bHeadMovementModeChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, HeadMovementMode);
597   Объявляет — const bool bAutoChooseHeadMovementReferenceFrameChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bAutoChooseHeadMovementReferenceFrame);
598   Объявляет — const bool bHeadMovementReferenceFrameChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, HeadMovementReferenceFrame);
599   Объявляет — const bool bNeutralPoseCalibrationEnabledChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bNeutralPoseCalibrationEnabled);
600   Объявляет — const bool bNeutralPoseCalibrationFrameChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, NeutralPoseCalibrationFrame);
601   Объявляет — const bool bNeutralPoseCalibrationAlphaChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, NeutralPoseCalibrationAlpha);
602   Объявляет — const bool bNeutralPoseCalibrationCurvesChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, NeutralPoseCalibrationCurves);
603   Объявляет — const bool bExcludedFrameChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, UserExcludedFrames);
604   Объявляет — const bool bBodyTrackingChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bBodyTracking);
605   Объявляет — const bool bDepthDistanceChanged = (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MinDistance) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MaxDistance));
607   Если (bTimecodeAlignmentChanged && ContainsAnimationDataType(EFrameAnimationDataType::Any) && (TimecodeAlignment == ETimecodeAlignment::None || PreviousTimecodeAlignment == ETimecodeAlignment::None))
609     Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ChangePerformanceTimecodeAlignment", "Changing the timecode alignment will delete processed results"), LOCTEXT("ChangePerformanceTimecodeAlignmentTitle", "Change timecode alignment"), TEXT("ChangePerformanceTimecodeAlignment"));
614     Записывает в Info.ConfirmText значение LOCTEXT("ChangePerformanceTimecode_ConfirmText", "Ok")
615     Записывает в Info.CancelText значение LOCTEXT("ChangePerformanceTimecode_CancelText", "Cancel")
617     Объявляет — FSuppressableWarningDialog ShouldChangeTimecodeAlignmentDialog(Info);
618     Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldChangeTimecodeAlignmentDialog.ShowModal();
620     Если (UserInput == FSuppressableWarningDialog::EResult::Cancel)
622       Записывает в TimecodeAlignment значение PreviousTimecodeAlignment
624       Записывает в bTimecodeAlignmentChanged значение false
628   Объявляет — const FText InvalidFrameRateMessage = LOCTEXT( "MetaHumanPerformance_InvalidFrameRateMessage", "Selected capture data frame rate or image/depth sequence has invalid frame rate. Can't proceed. See log for more info." );
633   Объявляет — const FText InvalidFrameRateTitle = LOCTEXT("MetaHumanPerformance_InvalidFrameRateTitle", "Invalid Frame Rate Error");
635   Если (bDataInputTypeChanged)
637     Объявляет — const UFootageCaptureData* const CapturedFootage = FootageCaptureData;
638     Вызывает SetInputType(InputType)
639     Если (!FootageCaptureData && CapturedFootage)
641       Вызывает FMessageDialog::Open(EAppMsgType::Ok, InvalidFrameRateMessage, InvalidFrameRateTitle)
644   Иначе
644     Если (bAudioChanged)
646       Вызывает SetAudio(Audio)
648     Иначе
648       Если (bFootageCaptureDataChanged)
654         Вызывает UnsubscribeFootageObserver(PreviousFootageCaptureData)
656         Объявляет — UFootageCaptureData* const CapturedFootage = FootageCaptureData;
657         Вызывает SetFootageCaptureData(FootageCaptureData)
659         Если (!FootageCaptureData && CapturedFootage)
661           Вызывает FMessageDialog::Open(EAppMsgType::Ok, InvalidFrameRateMessage, InvalidFrameRateTitle)
664       Иначе
664         Если (bCameraChanged)
666           Вызывает UFootageCaptureData::PopulateCameraNames(FootageCaptureData, Camera, CameraNames)
667           Записывает в FocalLength значение -1
669           Объявляет — const bool bResetRanges = false;
670           Вызывает OnSourceDataChangedDelegate.Broadcast(FootageCaptureData, GetAudioForProcessing(), bResetRanges)
671           Вызывает OnFrameRangeChangedDelegate.Broadcast(StartFrameToProcess, EndFrameToProcess)
672           Вызывает OnVisualizeObjectChangedDelegate.Broadcast(VisualizationObject)
673           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnVisualizeMeshChangedDelegate.Broadcast(VisualizationMesh);
675           Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
677         Иначе
677           Если (bTimecodeAlignmentChanged && (TimecodeAlignment == ETimecodeAlignment::None || PreviousTimecodeAlignment == ETimecodeAlignment::None))
680             Если (HasFrameRateNominatorEqualZero())
682               Вызывает UnsubscribeFootageObserver(FootageCaptureData)
683               Записывает в FootageCaptureData значение nullptr
684               Вызывает Camera.Reset()
685               Вызывает CameraNames.Reset()
686               Записывает в PreviousFootageCaptureData значение nullptr
687               Записывает в PreviousDefaultSolver значение nullptr
688               Вызывает FMessageDialog::Open(EAppMsgType::Ok, InvalidFrameRateMessage, InvalidFrameRateTitle)
689               Завершает вызов без значения
692             Вызывает UpdateFrameRanges()
694             Записывает в StartFrameToProcess значение ProcessingLimitFrameRange.GetLowerBoundValue().Value
695             Записывает в EndFrameToProcess значение ProcessingLimitFrameRange.GetUpperBoundValue().Value
696             Если (EndFrameToProcess > StartFrameToProcess)
698               Записывает в HeadMovementReferenceFrame значение FMath::Clamp(HeadMovementReferenceFrame, StartFrameToProcess, EndFrameToProcess - 1)
699               Записывает в NeutralPoseCalibrationFrame значение FMath::Clamp(NeutralPoseCalibrationFrame, StartFrameToProcess, EndFrameToProcess - 1)
702             Вызывает ResetOutput(true)
703             Вызывает UserExcludedFrames.Reset()
705             Вызывает OnDataInputTypeChangedDelegate.Broadcast(InputType)
706             Объявляет — const bool bResetRanges = true;
707             Вызывает OnSourceDataChangedDelegate.Broadcast(FootageCaptureData, GetAudioForProcessing(), bResetRanges)
708             Вызывает OnFrameRangeChangedDelegate.Broadcast(StartFrameToProcess, EndFrameToProcess)
709             Вызывает OnIdentityChangedDelegate.Broadcast(Identity)
711             Вызывает UpdateCaptureDataConfigName()
713             Вызывает SubscribeFootageObserver(FootageCaptureData)
717           Иначе
717             Если (bTimecodeAlignmentChanged)
719               Объявляет — const int32 StartFrameToProcessOffset = StartFrameToProcess - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
720               Объявляет — const int32 EndFrameToProcessOffset = EndFrameToProcess - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
721               Объявляет — const int32 HeadMovementReferenceFrameOffset = HeadMovementReferenceFrame - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
722               Объявляет — const int32 NeutralPoseCalibrationFrameOffset = NeutralPoseCalibrationFrame - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
723               Объявляет — int32 ExcludedFramesShift = ProcessingLimitFrameRange.GetLowerBoundValue().Value;
725               Вызывает UpdateFrameRanges()
727               Записывает в StartFrameToProcess значение StartFrameToProcessOffset + ProcessingLimitFrameRange.GetLowerBoundValue().Value
728               Записывает в EndFrameToProcess значение EndFrameToProcessOffset + ProcessingLimitFrameRange.GetLowerBoundValue().Value
729               Записывает в HeadMovementReferenceFrame значение HeadMovementReferenceFrameOffset + ProcessingLimitFrameRange.GetLowerBoundValue().Value
730               Записывает в NeutralPoseCalibrationFrame значение NeutralPoseCalibrationFrameOffset + ProcessingLimitFrameRange.GetLowerBoundValue().Value
731               Записывает в ExcludedFramesShift значение ProcessingLimitFrameRange.GetLowerBoundValue().Value - ExcludedFramesShift
733               Перебор — for (TArray<FFrameRange>* ExcludedFrames : { &UserExcludedFrames, &ProcessingExcludedFrames })
735                 Цикл — for (int32 Index = 0; Index < ExcludedFrames->Num(); ++Index)
737                   Если ((*ExcludedFrames)[Index].StartFrame >= 0)
739                     Обновляет (*ExcludedFrames)[Index].StartFrame операцией += с ExcludedFramesShift
742                   Если ((*ExcludedFrames)[Index].EndFrame >= 0)
744                     Обновляет (*ExcludedFrames)[Index].EndFrame операцией += с ExcludedFramesShift
749               Объявляет — const bool bResetRanges = true;
750               Вызывает OnSourceDataChangedDelegate.Broadcast(FootageCaptureData, GetAudioForProcessing(), bResetRanges)
751               Вызывает OnFrameRangeChangedDelegate.Broadcast(StartFrameToProcess, EndFrameToProcess)
752               Вызывает OnVisualizeObjectChangedDelegate.Broadcast(VisualizationObject)
753               Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnVisualizeMeshChangedDelegate.Broadcast(VisualizationMesh);
755               Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
757             Иначе
757               Если (bIdentityChanged)
759                 Вызывает SetIdentity(Identity)
761               Иначе
761                 Если (bVisualizeObjectChanged)
763                   Вызывает OnVisualizeObjectChangedDelegate.Broadcast(VisualizationObject)
765                   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (VisualizationObject && VisualizationObject->IsA(USkeletalMesh::StaticClass()))
768                   Записывает в VisualizationMesh значение Cast<USkeletalMesh>(VisualizationObject)
770                   Операция — else { VisualizationMesh = nullptr
775   Вызывает OnVisualizeMeshChangedDelegate.Broadcast(VisualizationMesh)
776   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
778 Иначе
778   Если (bShowSkeletonChanged || bSkeletonOffsetChanged || bSkeletonColorChanged)
780     Вызывает OnSkeletonParamsChangedDelegate.Broadcast()
782   Иначе
782     Если (bStartFrameChanged || bEndFrameChanged)
784       Если (bEndFrameChanged)
786         Записывает в EndFrameToProcess значение FMath::Clamp(EndFrameToProcess, StartFrameToProcess, ProcessingLimitFrameRange.GetUpperBoundValue().Value)
788       Вызывает SetProcessingRange(StartFrameToProcess, EndFrameToProcess)
790     Иначе
790       Если (bRealtimeAudioChanged)
792         Вызывает OnRealtimeAudioChangedDelegate.Broadcast(bRealtimeAudio)
794       Иначе
794         Если (bControlRigClassChanged)
796           Если (!ControlRigAssetReference.IsValid())
798             Вызывает LoadDefaultControlRig()
800           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnControlRigClassChangedDelegate.Broadcast(ControlRigAssetReference.GetBlueprintClass());
802           Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnControlRigAssetReferenceChangedDelegate.Broadcast(ControlRigAssetReference);
805         Иначе
805           Если (bDefaultSolverChanged)
807             Если (PreviousDefaultSolver)
809               Вызывает PreviousDefaultSolver->OnInternalsChanged().RemoveAll(this)
812             Вызывает UpdateCaptureDataConfigName()
814             Если (DefaultSolver)
816               Вызывает DefaultSolver->OnInternalsChanged().AddUObject(this, &UMetaHumanPerformance::UpdateCaptureDataConfigName)
819           Иначе
819             Если (bHeadMovementModeChanged)
821               Вызывает OnHeadMovementModeChangedDelegate.Broadcast(HeadMovementMode)
823               Если (HeadMovementMode == EPerformanceHeadMovementMode::ControlRig)
825                 Вызывает OnHeadMovementReferenceFrameChangedDelegate.Broadcast(bAutoChooseHeadMovementReferenceFrame, HeadMovementReferenceFrame)
828             Иначе
828               Если (bAutoChooseHeadMovementReferenceFrameChanged || bHeadMovementReferenceFrameChanged)
830                 Если (EndFrameToProcess > StartFrameToProcess)
832                   Записывает в HeadMovementReferenceFrame значение FMath::Clamp(HeadMovementReferenceFrame, StartFrameToProcess, EndFrameToProcess - 1)
834                 Вызывает OnHeadMovementReferenceFrameChangedDelegate.Broadcast(bAutoChooseHeadMovementReferenceFrame, HeadMovementReferenceFrame)
836               Иначе
836                 Если (bNeutralPoseCalibrationEnabledChanged || bNeutralPoseCalibrationFrameChanged || bNeutralPoseCalibrationAlphaChanged || bNeutralPoseCalibrationCurvesChanged)
838                   Если (EndFrameToProcess > StartFrameToProcess)
840                     Записывает в NeutralPoseCalibrationFrame значение FMath::Clamp(NeutralPoseCalibrationFrame, StartFrameToProcess, EndFrameToProcess - 1)
842                   Вызывает OnNeutralPoseCalibrationChangedDelegate.Broadcast()
844                 Иначе
844                   Если (bExcludedFrameChanged)
846                     Вызывает OnExcludedFramesChangedDelegate.Broadcast()
848                   Иначе
848                     Если (bBodyTrackingChanged)
850                       Объявляет — EMetaHumanBodyTrackerMode Mode = bBodyTracking ? EMetaHumanBodyTrackerMode::Offline : EMetaHumanBodyTrackerMode::None;
852                       Вызывает SetFaceTrackingModels()
854                       Вызывает OnBodyTrackerModeChangedDelegate.Broadcast(Mode)
856                     Иначе
856                       Если (bDepthDistanceChanged)
858                         Вызывает SetDepthDistanceRange(MinDistance, MaxDistance)
861 Записывает в PreviousFootageCaptureData значение nullptr
862 Записывает в PreviousDefaultSolver значение nullptr
```

<a id="sym-482350"></a>

## UMetaHumanPerformance::PostEditUndo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 866 · function

```
void UMetaHumanPerformance::PostEditUndo()
```

AST · строки 866–886

```
868 Вызывает Super::PostEditUndo()
872 Объявляет — UFootageCaptureData* const SubscribedNow = SubscribedFootageCaptureData.Get();
873 Объявляет — UFootageCaptureData* const ShouldSubscribeTo = (InputType != EDataInputType::Audio) ? FootageCaptureData.Get() : nullptr;
875 Если (SubscribedNow != ShouldSubscribeTo)
877   Вызывает UnsubscribeFootageObserver(SubscribedNow)
878   Вызывает SubscribeFootageObserver(ShouldSubscribeTo)
883 Вызывает UpdateFrameRanges()
884 Вызывает UFootageCaptureData::PopulateCameraNames(FootageCaptureData, Camera, CameraNames)
885 Вызывает UpdateCaptureDataConfigName()
```

<a id="sym-482351"></a>

## UMetaHumanPerformance::PostInitProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 888 · function

```
void UMetaHumanPerformance::PostInitProperties()
```

AST · строки 888–904

```
890 Вызывает Super::PostInitProperties()
896 Если (!HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(EObjectFlags::RF_WasLoaded))
898   Записывает в InputType значение EDataInputType::MonoFootage
901 Вызывает LoadDefaultTracker()
902 Вызывает LoadDefaultSolver()
903 Вызывает LoadDefaultControlRig()
```

<a id="sym-482352"></a>

## UMetaHumanPerformance::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 906 · function

```
void UMetaHumanPerformance::PostLoad()
```

AST с фрагментами · строки 906–959

```
908 Вызывает Super::PostLoad()
910 Если (ControlRig_DEPRECATED)
912   Вызывает ControlRigAssetReference.Set(ControlRig_DEPRECATED->GetControlRigAssetReference().GetRigClass())
913   Записывает в ControlRig_DEPRECATED значение nullptr
916 Ветка препроцессора — #if WITH_EDITORONLY_DATA
917   Если (ControlRigClass_DEPRECATED)
919     Вызывает ControlRigAssetReference.Set(ControlRigClass_DEPRECATED)
920     Записывает в ControlRigClass_DEPRECATED значение nullptr
924 Если (OverrideVisualizationMesh_DEPRECATED)
926   Записывает в VisualizationObject значение OverrideVisualizationMesh_DEPRECATED
927   Записывает в OverrideVisualizationMesh_DEPRECATED значение nullptr
930 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
935 Объявляет — else if (VisualizationObject && VisualizationObject->IsA(USkeletalMesh::StaticClass()))
937 Записывает в VisualizationMesh значение Cast<USkeletalMesh>(VisualizationObject)
939 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS LoadDefaultTracker();
942 Вызывает LoadDefaultSolver()
943 Вызывает LoadDefaultControlRig()
944 Вызывает UpdateFrameRanges()
946 Вызывает UpdateCaptureDataConfigName()
948 Если (InputType != EDataInputType::Audio)
950   Вызывает SubscribeFootageObserver(FootageCaptureData)
953 Если (DefaultSolver)
955   Вызывает DefaultSolver->OnInternalsChanged().AddUObject(this, &UMetaHumanPerformance::UpdateCaptureDataConfigName)
958 Вызывает UFootageCaptureData::PopulateCameraNames(FootageCaptureData, Camera, CameraNames)
```

<a id="sym-482353"></a>

## UMetaHumanPerformance::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 961 · function

```
void UMetaHumanPerformance::Serialize(FArchive & Ar)
```

AST · строки 961–984

```
963 Вызывает Super::Serialize(Ar)
965 Если (!ContourTrackingResults_DEPRECATED.IsEmpty())
967   Записывает в ContourTrackingResults значение ContourTrackingResults_DEPRECATED
968   Вызывает ContourTrackingResults_DEPRECATED.Empty()
970 Иначе
972   Операция — Ar << ContourTrackingResults
975 Если (!AnimationData_DEPRECATED.IsEmpty())
977   Записывает в AnimationData значение AnimationData_DEPRECATED
978   Вызывает AnimationData_DEPRECATED.Empty()
980 Иначе
982   Операция — Ar << AnimationData
```

<a id="sym-482354"></a>

## UMetaHumanPerformance::CanExportAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 986 · function

```
bool UMetaHumanPerformance::CanExportAnimation() const
```

Возвращает результат ContainsAnimationDataType с аргументами EFrameAnimationDataType::Any. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–990

```
989 Возвращает ContainsAnimationDataType(EFrameAnimationDataType::Any)
```

<a id="sym-482355"></a>

## UMetaHumanPerformance::ExportAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 992 · function

```
void UMetaHumanPerformance::ExportAnimation(EPerformanceExportRange InExportRange)
```

AST · строки 992–1000

```
994 Если (!CanExportAnimation())
996   Завершает вызов без значения
999 Вызывает UMetaHumanPerformanceExportUtils::ExportAnimationSequence(this)
```

<a id="sym-482356"></a>

## UMetaHumanPerformance::GetFrameRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1002 · function

```
FFrameRate UMetaHumanPerformance::GetFrameRate() const
```

AST · строки 1002–1012

```
1004 Если (FootageCaptureData && !FootageCaptureData->ImageSequences.IsEmpty() && FootageCaptureData->ImageSequences[0])
1006   Возвращает FootageCaptureData->ImageSequences[0]->FrameRateOverride
1008 Иначе
1010   Возвращает FFrameRate(30, 1)
```

<a id="sym-482357"></a>

## UMetaHumanPerformance::CreateSequencedImageTrackInfos

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1014 · function

```
TArray<UE::MetaHuman::FSequencedImageTrackInfo> UMetaHumanPerformance::CreateSequencedImageTrackInfos()
```

AST · строки 1014–1042

```
1016 Объявляет — using namespace UE::MetaHuman;
1018 Если (!IsValid(FootageCaptureData))
1020   Возвращает {}
1023 Объявляет — TArray<const UImgMediaSource*> ImageMediaSources;
1024 Вызывает ImageMediaSources.Append(FootageCaptureData->ImageSequences)
1025 Вызывает ImageMediaSources.Append(FootageCaptureData->DepthSequences)
1027 Объявляет — TArray<FSequencedImageTrackInfo> SequencedImageTrackInfos;
1028 Вызывает SequencedImageTrackInfos.Reserve(ImageMediaSources.Num())
1030 Перебор — for (const UImgMediaSource* ImageMediaSource : ImageMediaSources)
1032   Если (IsValid(ImageMediaSource))
1034     Если (const TRange<FFrameNumber>* MediaRange = MediaFrameRanges.Find(ImageMediaSource))
1036       Вызывает SequencedImageTrackInfos.Emplace(ImageMediaSource->FrameRateOverride, *MediaRange)
1041 Возвращает SequencedImageTrackInfos
```

<a id="sym-482358"></a>

## UMetaHumanPerformance::UpdateFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1044 · function

```
void UMetaHumanPerformance::UpdateFrameRanges()
```

AST · строки 1044–1067

```
1046 Вызывает MediaFrameRanges.Reset()
1047 Записывает в ProcessingLimitFrameRange значение TRange<FFrameNumber>(0, 0)
1048 Объявляет — TRange<FFrameNumber> MaxFrameRange(0, 0);
1050 Объявляет — FFrameRate FrameRate = GetFrameRate();
1052 Если (InputType == EDataInputType::Audio)
1054   Если (TObjectPtr<class USoundWave> AudioForProcessing = GetAudioForProcessing())
1056     Объявляет — TRange<FFrameNumber> AudioFrameRange = UFootageCaptureData::GetAudioFrameRange(FrameRate, TimecodeAlignment, AudioForProcessing, GetAudioMediaTimecode(), GetAudioMediaTimecodeRate());
1058     Записывает в MaxFrameRange значение AudioFrameRange
1059     Записывает в ProcessingLimitFrameRange значение AudioFrameRange
1060     Вызывает MediaFrameRanges.Add(AudioForProcessing, AudioFrameRange)
1063 Иначе
1063   Если (FootageCaptureData && FootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::ImageSequencesOnly))
1065     Вызывает FootageCaptureData->GetFrameRanges(FrameRate, TimecodeAlignment, true, MediaFrameRanges, ProcessingLimitFrameRange, MaxFrameRange)
```

<a id="sym-482359"></a>

## UMetaHumanPerformance::CalculateAudioProcessingOffset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1069 · function

```
float UMetaHumanPerformance::CalculateAudioProcessingOffset()
```

AST · строки 1069–1073

```
1071 Объявляет — uint32 OffsetInFrames = StartFrameToProcess - MediaFrameRanges[GetAudioForProcessing()].GetLowerBoundValue().Value;
1072 Возвращает OffsetInFrames / GetFrameRate().AsDecimal()
```

<a id="sym-482360"></a>

## UMetaHumanPerformance::StartPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1075 · function

```
EStartPipelineErrorType UMetaHumanPerformance::StartPipeline(bool bInIsScriptedProcessing)
```

AST · строки 1075–1304

```
1077 Вызывает Pipelines.Reset()
1078 Записывает в PipelineFrameRangesIndex значение 0
1079 Вызывает PipelineFrameRanges.Reset()
1080 Вызывает PipelineExcludedFrames.Reset()
1081 Вызывает RateMatchingExcludedFrames.Reset()
1082 Записывает в PipelineStage значение 0
1084 Если (!CanProcess())
1086   Возвращает EStartPipelineErrorType::Disabled
1090 Вызывает UpdateFrameRanges()
1092 Если (InputType == EDataInputType::DepthFootage || InputType == EDataInputType::MonoFootage)
1094   Если (!FootageCaptureDataViewLookupsAreValid())
1096     Возвращает EStartPipelineErrorType::Disabled
1100 Если (InputType == EDataInputType::DepthFootage)
1102   Объявляет — using namespace UE::MetaHuman;
1104   Объявляет — TArray<FSequencedImageTrackInfo> SequencedImageTrackInfos = CreateSequencedImageTrackInfos();
1106   Если (!SequencedImageTrackInfos.IsEmpty())
1108     Объявляет — const bool bTracksHaveDifferentFrameRates = TracksHaveDifferentFrameRates(SequencedImageTrackInfos);
1109     Объявляет — const bool bTracksHaveCompatibleFrameRates = TracksHaveCompatibleFrameRates(SequencedImageTrackInfos);
1111     Если (bTracksHaveDifferentFrameRates && bTracksHaveCompatibleFrameRates)
1113       Объявляет — const FFrameRate TargetFrameRate = GetFrameRate();
1114       Объявляет — const TArray<FFrameNumber> RateMatchingDropFrames = CalculateRateMatchingDropFrames( TargetFrameRate, MoveTemp(SequencedImageTrackInfos), ProcessingLimitFrameRange );
1120       Записывает в RateMatchingExcludedFrames значение PackIntoFrameRanges(RateMatchingDropFrames)
1122       Вызывает UE_LOGF( LogMetaHumanPerformance, Warning, "Detected mismatch in image media frame rates. We need to exclude some frames from processing to make sure everything " "is paired up correctly (%ls)", *GetPathName() )
1138 Объявляет — TArray<FFrameRange> CombinedExcludedFrames;
1139 Объявляет — FFrameRange CurrentExcludedFrameRange;
1140 Цикл — for (uint32 Frame = StartFrameToProcess; Frame < EndFrameToProcess; ++Frame)
1142   Если (FFrameRange::ContainsFrame(Frame, UserExcludedFrames) || FFrameRange::ContainsFrame(Frame, RateMatchingExcludedFrames) || (InputType != EDataInputType::Audio && FootageCaptureData && FFrameRange::ContainsFrame(Frame - GetMediaStartFrame().Value, FootageCaptureData->CaptureExcludedFrames)))
1145     Если (CurrentExcludedFrameRange.StartFrame == -1)
1147       Записывает в CurrentExcludedFrameRange.StartFrame значение Frame
1149     Иначе
1149       Если (CurrentExcludedFrameRange.EndFrame != Frame - 1)
1151         Вызывает CombinedExcludedFrames.Add(CurrentExcludedFrameRange)
1153         Записывает в CurrentExcludedFrameRange.StartFrame значение Frame
1156     Записывает в CurrentExcludedFrameRange.EndFrame значение Frame
1160 Если (CurrentExcludedFrameRange.StartFrame != -1)
1162   Вызывает CombinedExcludedFrames.Add(CurrentExcludedFrameRange)
1165 Цикл — for (int32 Index = CombinedExcludedFrames.Num() - 1; Index >= 0; --Index)
1167   Если (CombinedExcludedFrames[Index].StartFrame == CombinedExcludedFrames[Index].EndFrame)
1169     Вызывает PipelineExcludedFrames.Add(CombinedExcludedFrames[Index])
1170     Вызывает CombinedExcludedFrames.RemoveAt(Index)
1174 Объявляет — FFrameRange CurrentIncludedFrameRange;
1175 Цикл — for (uint32 Frame = StartFrameToProcess; Frame < EndFrameToProcess; ++Frame)
1177   Если (!FFrameRange::ContainsFrame(Frame, CombinedExcludedFrames))
1179     Если (CurrentIncludedFrameRange.StartFrame == -1)
1181       Записывает в CurrentIncludedFrameRange.StartFrame значение Frame
1183     Иначе
1183       Если (CurrentIncludedFrameRange.EndFrame != Frame - 1)
1185         Операция — CurrentIncludedFrameRange.EndFrame++
1186         Вызывает PipelineFrameRanges.Add(CurrentIncludedFrameRange)
1188         Записывает в CurrentIncludedFrameRange.StartFrame значение Frame
1191     Записывает в CurrentIncludedFrameRange.EndFrame значение Frame
1195 Если (CurrentIncludedFrameRange.StartFrame != -1)
1197   Операция — CurrentIncludedFrameRange.EndFrame++
1198   Вызывает PipelineFrameRanges.Add(CurrentIncludedFrameRange)
1201 Если (PipelineFrameRanges.IsEmpty())
1203   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "No frame to process!")
1204   Возвращает EStartPipelineErrorType::NoFrames
1212 Записывает в SolverConfigData значение DefaultSolver->GetSolverConfigData(FootageCaptureData)
1215 Если (bEasyToEditControlCurves)
1217   Записывает в SolverConfigData значение UMetaHumanFaceAnimationSolver::SetEasyToEditControlConstraints(SolverConfigData)
1220 Записывает в SolverTemplateData значение DefaultSolver->GetSolverTemplateData(FootageCaptureData)
1221 Записывает в SolverDefinitionsData значение DefaultSolver->GetSolverDefinitionsData(FootageCaptureData)
1222 Записывает в SolverHierarchicalDefinitionsData значение DefaultSolver->GetSolverHierarchicalDefinitionsData(FootageCaptureData)
1223 Записывает в SolverHierarchicalDefinitionsPlusChinCompressData значение DefaultSolver->GetSolverHierarchicalDefinitionsPlusChinCompressData(FootageCaptureData)
1228 Если (InputType == EDataInputType::Audio)
1230   Если (bRealtimeAudio)
1232     Записывает в RealtimeSpeechToAnimSolver значение MakeShared<UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode>("RealtimeSpeechToAnimSolver")
1233     Вызывает RealtimeSpeechToAnimSolver->LoadModels()
1235     Вызывает RealtimeSpeechToAnimSolver->SetMood(RealtimeAudioMood)
1236     Вызывает RealtimeSpeechToAnimSolver->SetMoodIntensity(RealtimeAudioMoodIntensity)
1237     Вызывает RealtimeSpeechToAnimSolver->SetLookahead(RealtimeAudioLookahead)
1239   Иначе
1241     Записывает в SpeechToAnimSolver значение MakeShared<UE::MetaHuman::Pipeline::FSpeechToAnimNode>("SpeechToAnimSolver")
1242     Вызывает SpeechToAnimSolver->LoadModels(AudioDrivenAnimationModels)
1244     Вызывает SpeechToAnimSolver->SetMood(AudioDrivenAnimationSolveOverrides.Mood)
1245     Вызывает SpeechToAnimSolver->SetMoodIntensity(AudioDrivenAnimationSolveOverrides.MoodIntensity)
1246     Вызывает SpeechToAnimSolver->SetOutputControls(AudioDrivenAnimationOutputControls)
1249 Иначе
1249   Если ((InputType == EDataInputType::DepthFootage || InputType == EDataInputType::MonoFootage) && bFaceTracking && !bSkipTongueSolve && GetAudioForProcessing() != nullptr)
1251     Записывает в TongueSolver значение MakeShared<UE::MetaHuman::Pipeline::FTongueTrackerNode>("TongueSolver")
1252     Вызывает TongueSolver->LoadModels()
1256 Если (InputType == EDataInputType::MonoFootage && bFaceTracking)
1258   Записывает в RealtimeMonoSolver значение MakeShared<UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode>("RealtimeMonoSolver")
1259   Вызывает RealtimeMonoSolver->SetModels(MonocularAnimationPipelineModels)
1261   Операция — (void)RealtimeMonoSolver->LoadModels()
1262   Вызывает RealtimeMonoSolver->SetHeadStabilization(bHeadStabilization)
1263   Вызывает RealtimeMonoSolver->SetFocalLength(FocalLength)
1264   Вызывает RealtimeMonoSolver->SetHeadAllowedRotation(true, HeadAllowedRotationLeftRight, HeadAllowedRotationUpDown)
1265   Вызывает RealtimeMonoSolver->SetHeadRotationErrorHandler(HeadRotationHandler)
1268 Записывает в CurrentlyProcessedPerformance значение this
1269 Записывает в HeadMovementReferenceFrameCalculated значение -1
1270 Записывает в ScaleEstimate значение -1
1271 Вызывает ResetOutput(false)
1273 Записывает в ProcessingStartTime значение FPlatformTime::Seconds()
1274 Записывает в bIsScriptedProcessing значение bInIsScriptedProcessing
1276 Если (InputType == EDataInputType::Audio || InputType == EDataInputType::MonoFootage)
1278   Вызывает StartPipelineStage()
1280 Иначе
1280   Если (bBlockingProcessing)
1282     Объявляет — bool bTrackersLoaded = DefaultTracker->LoadTrackersSynchronous();
1284     Вызывает check(bTrackersLoaded)
1286     Вызывает StartPipelineStage()
1288   Иначе
1290     Вызывает DefaultTracker->LoadTrackers(true, [this](bool bTrackersLoaded) { check(bTrackersLoaded); #if WITH_EDITOR GEditor->GetTimerManager()->SetTimerForNextTick([this]() { StartPipelineStage(); }); #endif })
1303 Возвращает EStartPipelineErrorType::None
```

<a id="sym-482361"></a>

## UMetaHumanPerformance::StartPipeline::__anonddaebffd0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1291 · function

```
UMetaHumanPerformance::StartPipeline::__anonddaebffd0302(bool bTrackersLoaded)
```

Лямбда AST · строки 1291–1300

```
1290 Захват лямбды — [this]
1292 Вызывает check(bTrackersLoaded)
1294 Ветка препроцессора — #if WITH_EDITOR
1295   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { StartPipelineStage(); })
```

<a id="sym-482362"></a>

## UMetaHumanPerformance::StartPipeline::__anonddaebffd0302::__anonddaebffd0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1296 · function

```
UMetaHumanPerformance::StartPipeline::__anonddaebffd0302::__anonddaebffd0402()
```

Лямбда AST · строки 1296–1298

```
1295 Захват лямбды — [this]
1297 Вызывает StartPipelineStage()
```

<a id="sym-482363"></a>

## WriteRigDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1306 · function

```
void WriteRigDNA(TSharedPtr<IDNAReader> InDNAReader,const FString & InDebuggingFolder)
```

AST · строки 1306–1313

```
1308 Если (InDNAReader.IsValid())
1310   Объявляет — const FString PathToDNAFile = InDebuggingFolder / FString(TEXT("tracking_rig.dna"));
1311   Вызывает WriteDNAToFile(InDNAReader.Get(), EDNADataLayer::All, PathToDNAFile)
```

<a id="sym-482364"></a>

## WriteRigDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1316 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void WriteRigDNA(TWeakObjectPtr<UDNAAsset> InDNAAsset,const FString & InDebuggingFolder)
```

AST · строки 1316–1325

```
1318 Если (InDNAAsset.Get())
1320   Объявляет — TArray<uint8> DNABuffer = UE::Wrappers::FMetaHumanConformer::DNAToBuffer(InDNAAsset.Get());
1321   Объявляет — TSharedPtr<class IDNAReader> DNAReader = ReadDNAFromBuffer(&DNABuffer);
1322   Объявляет — const FString PathToDNAFile = InDebuggingFolder / FString(TEXT("tracking_rig.dna"));
1323   Вызывает WriteDNAToFile(DNAReader.Get(), EDNADataLayer::All, PathToDNAFile)
```

<a id="sym-482365"></a>

## UMetaHumanPerformance::StartPipelineStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 1327 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMetaHumanPerformance::StartPipelineStage()
```

AST файла с фрагментами · строки 1327–3948

```
1329 Вызывает Pipelines.Add(MakeShared<UE::MetaHuman::Pipeline::FPipeline>())
1330 Объявляет — int32 PipelineIndex = Pipelines.Num() - 1;
1331 Объявляет — UE::MetaHuman::Pipeline::FPipeline& Pipeline = *(Pipelines[PipelineIndex].Get());
1332 Вызывает check(!Pipeline.IsRunning())
1333 Вызывает Pipeline.Reset()
1335 Записывает в PipelineStageStartTime значение FPlatformTime::Seconds()
1337 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDropFrameNode> DropFrame = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FDropFrameNode>("DropFrame");
1338 Записывает в DropFrame->ExcludedFrames значение PipelineExcludedFrames
1340 Если (PipelineStage == 0 && InputType == EDataInputType::Audio)
1342   Вызывает check(GetAudioForProcessing())
1344   Если (bRealtimeAudio)
1346     Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FAudioLoadNode> AudioInput = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FAudioLoadNode>("Audio");
1347     Вызывает AudioInput->Load(GetAudioForProcessing())
1348     Записывает в AudioInput->FrameRate значение GetFrameRate().AsDecimal()
1349     Записывает в AudioInput->FrameOffset значение StartFrameToProcess - MediaFrameRanges[GetAudioForProcessing()].GetLowerBoundValue().Value
1351     Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FAudioConvertNode> Convert = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FAudioConvertNode>("Convert");
1352     Записывает в Convert->NumChannels значение 1
1353     Записывает в Convert->SampleRate значение 16000
1355     Вызывает Pipeline.AddNode(RealtimeSpeechToAnimSolver)
1357     Вызывает Pipeline.MakeConnection(AudioInput, Convert)
1358     Вызывает Pipeline.MakeConnection(Convert, RealtimeSpeechToAnimSolver)
1360     Записывает в AnimationResultsPinName значение RealtimeSpeechToAnimSolver->Name + ".Animation Out"
1362   Иначе
1364     Вызывает AddSpeechToAnimSolveToPipeline(Pipeline, SpeechToAnimSolver, AnimationResultsPinName)
1367 Иначе
1367   Если (PipelineStage == 0 && InputType == EDataInputType::MonoFootage)
1369     Вызывает check(FootageCaptureData)
1370     Вызывает check(FootageCaptureData->ImageSequences.Num() != 0)
1371     Объявляет — const int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(Camera);
1372     Вызывает check(ViewIndex >= 0 && ViewIndex < FootageCaptureData->ImageSequences.Num())
1374     Объявляет — const UImgMediaSource* ImageSequence = FootageCaptureData->ImageSequences[ViewIndex];
1375     Вызывает check(ImageSequence)
1377     Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FUEImageLoadNode> Color = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FUEImageLoadNode>("Color");
1378     Записывает в Color->bFailOnMissingFile значение true
1380     Объявляет — FString ColorFilePath;
1381     Объявляет — int32 ColorFrameOffset = 0;
1382     Объявляет — int32 ColorNumFrames = 0;
1384     Если (!FTrackingPathUtils::GetTrackingFilePathAndInfo(ImageSequence, ColorFilePath, ColorFrameOffset, ColorNumFrames))
1386       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1387       Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1388       Вызывает FailPipelineData->SetErrorMessage(FString::Printf(TEXT("Failed to find image sequence in file path %s"), *ImageSequence->GetFullPath()))
1389       Вызывает FailPipelineData->SetErrorNodeName(Color->Name)
1390       Вызывает FailPipelineData->SetErrorNodeCode(UE::MetaHuman::Pipeline::FUEImageLoadNode::ErrorCode::BadFilePath)
1391       Вызывает CurrentlyProcessedPerformance.Reset()
1392       Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1393       Завершает вызов без значения
1396     Объявляет — const int32 FrameNumberOffset = ColorFrameOffset - MediaFrameRanges[ImageSequence].GetLowerBoundValue().Value;
1397     Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(FrameNumberOffset);
1398     Записывает в Color->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(ColorFilePath, MoveTemp(FrameNumberTransformer))
1400     Вызывает Pipeline.MakeConnection(DropFrame, Color)
1402     Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> AnimationResultsNode = nullptr;
1403     Вызывает AnimationResultsPinName.Reset()
1405     Если (bFaceTracking)
1407       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNeutralFrameNode> NeutralFrame = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FNeutralFrameNode>("Neutral Frame");
1409       Вызывает Pipeline.MakeConnection(Color, NeutralFrame)
1411       Вызывает Pipeline.AddNode(RealtimeMonoSolver)
1413       Вызывает Pipeline.MakeConnection(NeutralFrame, RealtimeMonoSolver)
1415       Записывает в AnimationResultsPinName значение RealtimeMonoSolver->Name + ".Animation Out"
1417       Записывает в AnimationResultsNode значение RealtimeMonoSolver
1419       Если (MonoSmoothingParams)
1421         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode> Smoothing = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode>("Smoothing");
1422         Записывает в Smoothing->Parameters значение MonoSmoothingParams->Parameters
1423         Записывает в Smoothing->DeltaTime значение GetFrameRate().AsInterval()
1425         Вызывает Pipeline.MakeConnection(AnimationResultsNode, Smoothing)
1427         Записывает в AnimationResultsNode значение Smoothing
1428         Записывает в AnimationResultsPinName значение Smoothing->Name + ".Animation Out"
1431       Вызывает AddTongueSolveToPipeline(Pipeline, TongueSolver, AnimationResultsNode, DropFrame, AnimationResultsNode, AnimationResultsPinName)
1434     Если (bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
1436       Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
1438       Объявляет — IMetaHumanBodyTrackerInterface::FBodyTrackerInputParams BodyTrackerInputParams;
1439       Записывает в BodyTrackerInputParams.BodyTrackerMode значение EMetaHumanBodyTrackerMode::Offline
1440       Записывает в BodyTrackerInputParams.PipelineStage значение PipelineStage
1441       Записывает в BodyTrackerInputParams.PipelineFrameRangesIndex значение PipelineFrameRangesIndex
1442       Записывает в BodyTrackerInputParams.PipelineFrameRanges значение PipelineFrameRanges
1443       Записывает в BodyTrackerInputParams.PipelineExcludedFrames значение PipelineExcludedFrames
1444       Записывает в BodyTrackerInputParams.ImageSrcNode значение Color
1445       Записывает в BodyTrackerInputParams.FaceAnimSrcNode значение AnimationResultsNode
1446       Записывает в BodyTrackerInputParams.AnimationData значение AnimationData
1447       Записывает в BodyTrackerInputParams.ImageSequenceRange.StartFrame значение MediaFrameRanges[ImageSequence].GetLowerBoundValue().Value
1448       Записывает в BodyTrackerInputParams.ImageSequenceRange.EndFrame значение MediaFrameRanges[ImageSequence].GetUpperBoundValue().Value
1449       Записывает в BodyTrackerInputParams.bSkipPreview значение bSkipPreview
1450       Записывает в BodyTrackerInputParams.bAutoBodyHeight значение bAutoBodyHeight
1451       Записывает в BodyTrackerInputParams.BodyHeight значение BodyHeight
1452       Записывает в BodyTrackerInputParams.Fps значение GetFrameRate().AsDecimal()
1453       Записывает в BodyTrackerInputParams.Performance значение this
1454       Записывает в BodyTrackerInputParams.BodyTrackerData значение BodyTrackerData
1456       Объявляет — IMetaHumanBodyTrackerInterface::FBodyTrackerOutputParams BodyTrackerOutputParams;
1457       Если (!BodyTracker.ExtendPipeline(BodyTrackerInputParams, Pipeline, BodyTrackerOutputParams))
1459         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1460         Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1461         Вызывает FailPipelineData->SetErrorMessage("Failed to setup body tracker")
1462         Вызывает CurrentlyProcessedPerformance.Reset()
1463         Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1464         Завершает вызов без значения
1467       Записывает в AnimationResultsPinName значение BodyTrackerOutputParams.AnimationPinName
1468       Записывает в BodyTrackerData значение BodyTrackerOutputParams.BodyTrackerData
1469       Записывает в BodyTrackerFinalPipelineStage значение BodyTrackerOutputParams.BodyTrackerFinalPipelineStage
1472     Если (AnimationResultsPinName.IsEmpty())
1474       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1475       Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1476       Вызывает FailPipelineData->SetErrorMessage("Failed to setup setup animation")
1477       Вызывает CurrentlyProcessedPerformance.Reset()
1478       Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1479       Завершает вызов без значения
1482   Иначе
1482     Если (PipelineStage == 0)
1484       Вызывает check(FootageCaptureData)
1485       Вызывает check(FootageCaptureData->ImageSequences.Num() != 0)
1486       Вызывает check(!FootageCaptureData->CameraCalibrations.IsEmpty())
1487       Вызывает check(!FootageCaptureData->CameraCalibrations[0]->CameraCalibrations.IsEmpty())
1489       Объявляет — const int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(Camera);
1490       Вызывает check(ViewIndex >= 0 && ViewIndex < FootageCaptureData->ImageSequences.Num())
1492       Объявляет — const UImgMediaSource* ImageSequence = FootageCaptureData->ImageSequences[ViewIndex];
1493       Вызывает check(ImageSequence)
1495       Объявляет — const FFrameRate TargetFrameRate = GetFrameRate();
1497       Объявляет — FString ColorFilePath;
1498       Объявляет — int32 ColorFrameOffset = 0;
1499       Объявляет — int32 ColorNumFrames = 0;
1500       Вызывает FTrackingPathUtils::GetTrackingFilePathAndInfo(ImageSequence, ColorFilePath, ColorFrameOffset, ColorNumFrames)
1502       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FUEImageLoadNode> Color = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FUEImageLoadNode>("Color");
1503       Записывает в Color->bFailOnMissingFile значение true
1505       Если (UE::MetaHuman::FrameRatesAreCompatible(ImageSequence->FrameRateOverride, TargetFrameRate))
1507         Объявляет — const int32 FrameNumberOffset = ColorFrameOffset - MediaFrameRanges[ImageSequence].GetLowerBoundValue().Value;
1508         Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(ImageSequence->FrameRateOverride, TargetFrameRate, FrameNumberOffset);
1509         Записывает в Color->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(ColorFilePath, MoveTemp(FrameNumberTransformer))
1511       Иначе
1513         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1514         Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1515         Вызывает FailPipelineData->SetErrorMessage( FString::Printf( TEXT("Failed to create the frame path resolver for the image load node. The image frame rate (%.2f) is incompatible with the target frame rate (%.2f)"), ImageSequence->FrameRateOverride.AsDecimal(), TargetFrameRate.AsDecimal() ) )
1522         Вызывает FailPipelineData->SetErrorNodeName(Color->Name)
1523         Вызывает FailPipelineData->SetErrorNodeCode(UE::MetaHuman::Pipeline::FUEImageLoadNode::ErrorCode::NoFramePathResolver)
1524         Вызывает CurrentlyProcessedPerformance.Reset()
1525         Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1526         Завершает вызов без значения
1529       Вызывает Pipeline.MakeConnection(DropFrame, Color)
1531       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> GenericTracker = nullptr;
1533       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FHyprsenseNode> OfflineTracker = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FHyprsenseNode>("GenericTracker");
1534       Записывает в GenericTracker значение OfflineTracker
1540       Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1541       Операция — #define EFFECTIVE_TRACKER(TRACKER) TSharedPtr<UE::NNE::IModelInstanceRunSync> TRACKER = DefaultTracker->TRACKER.IsValid() ? DefaultTracker->TRACKER : DefaultTracker->TRACKER##Model;
1542       Вызывает EFFECTIVE_TRACKER(FullFaceTracker)
1543       Вызывает EFFECTIVE_TRACKER(FaceDetector)
1544       Вызывает EFFECTIVE_TRACKER(BrowsDenseTracker)
1545       Вызывает EFFECTIVE_TRACKER(EyesDenseTracker)
1546       Вызывает EFFECTIVE_TRACKER(MouthDenseTracker)
1547       Вызывает EFFECTIVE_TRACKER(LipzipDenseTracker)
1548       Вызывает EFFECTIVE_TRACKER(NasioLabialsDenseTracker)
1549       Вызывает EFFECTIVE_TRACKER(ChinDenseTracker)
1550       Вызывает EFFECTIVE_TRACKER(TeethDenseTracker)
1551       Вызывает EFFECTIVE_TRACKER(TeethConfidenceTracker)
1552       Операция — #undef EFFECTIVE_TRACKER
1553       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bool bSetTrackersSuccessfully = OfflineTracker->SetTrackers(FullFaceTracker, FaceDetector, BrowsDenseTracker, EyesDenseTracker, MouthDenseTracker, LipzipDenseTracker, NasioLabialsDenseTracker, ChinDenseTracker, TeethDenseTracker, TeethConfidenceTracker);
1565       Если (!bSetTrackersSuccessfully)
1569         Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "%ls", *OfflineTracker->GetErrorMessage())
1572       Вызывает Pipeline.MakeConnection(Color, GenericTracker)
1574       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> Tracker = GenericTracker;
1576       Записывает в TrackingResultsPinName значение Tracker->Name + ".Contours Out"
1578       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> DepthNode = nullptr;
1579       Если (FootageCaptureData->DepthSequences.IsValidIndex(ViewIndex))
1581         Объявляет — const UImgMediaSource* DepthSequence = FootageCaptureData->DepthSequences[ViewIndex];
1582         Вызывает check(DepthSequence)
1584         Объявляет — FString DepthFilePath;
1585         Объявляет — int32 DepthFrameOffset = 0;
1586         Объявляет — int32 DepthNumFrames = 0;
1587         Вызывает FTrackingPathUtils::GetTrackingFilePathAndInfo(DepthSequence, DepthFilePath, DepthFrameOffset, DepthNumFrames)
1589         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthLoadNode> Depth = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FDepthLoadNode>("Depth");
1590         Записывает в Depth->bFailOnMissingFile значение true
1592         Записывает в DepthNode значение Depth
1594         Если (UE::MetaHuman::FrameRatesAreCompatible(DepthSequence->FrameRateOverride, TargetFrameRate))
1596           Объявляет — const int32 FrameNumberOffset = DepthFrameOffset - MediaFrameRanges[DepthSequence].GetLowerBoundValue().Value;
1597           Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(DepthSequence->FrameRateOverride, TargetFrameRate, FrameNumberOffset);
1598           Записывает в Depth->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(DepthFilePath, MoveTemp(FrameNumberTransformer))
1600         Иначе
1602           Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1603           Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1604           Вызывает FailPipelineData->SetErrorMessage( FString::Printf( TEXT("Failed to create the frame path resolver for the depth node. The depth frame rate (%.2f) is incompatible with the target frame rate (%.2f)"), DepthSequence->FrameRateOverride.AsDecimal(), TargetFrameRate.AsDecimal() ) )
1611           Вызывает FailPipelineData->SetErrorNodeName(Color->Name)
1612           Вызывает FailPipelineData->SetErrorNodeCode(UE::MetaHuman::Pipeline::FDepthLoadNode::ErrorCode::NoFramePathResolver)
1613           Вызывает CurrentlyProcessedPerformance.Reset()
1614           Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1615           Завершает вызов без значения
1618         Вызывает Pipeline.MakeConnection(DropFrame, Depth)
1620       Иначе
1622         Объявляет — int32 OtherViewIndex = INDEX_NONE;
1623         Объявляет — const UImgMediaSource* OtherImageSequence = nullptr;
1624         Цикл — for (int32 Index = 0; Index < FootageCaptureData->ImageSequences.Num(); ++Index)
1626           Если (Index != ViewIndex)
1628             Записывает в OtherImageSequence значение FootageCaptureData->ImageSequences[Index]
1629             Записывает в OtherViewIndex значение Index
1630             Выходит из ближайшего цикла или switch — break;
1634         Вызывает check(OtherImageSequence)
1636         Объявляет — FString OtherColorFilePath;
1637         Объявляет — int32 OtherColorFrameOffset = 0;
1638         Объявляет — int32 OtherColorNumFrames = 0;
1639         Вызывает FTrackingPathUtils::GetTrackingFilePathAndInfo(OtherImageSequence, OtherColorFilePath, OtherColorFrameOffset, OtherColorNumFrames)
1641         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FUEImageLoadNode> OtherCamera = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FUEImageLoadNode>("OtherCamera");
1642         Записывает в OtherCamera->bFailOnMissingFile значение true
1644         Если (UE::MetaHuman::FrameRatesAreCompatible(OtherImageSequence->FrameRateOverride, TargetFrameRate))
1646           Объявляет — const int32 FrameNumberOffset = OtherColorFrameOffset - MediaFrameRanges[OtherImageSequence].GetLowerBoundValue().Value;
1647           Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(OtherImageSequence->FrameRateOverride, TargetFrameRate, FrameNumberOffset);
1648           Записывает в OtherCamera->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(OtherColorFilePath, MoveTemp(FrameNumberTransformer))
1650         Иначе
1652           Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1653           Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1654           Вызывает FailPipelineData->SetErrorMessage( FString::Printf( TEXT("Failed to create the frame path resolver for the image load node. The image frame rate (%.2f) is incompatible with the target frame rate (%.2f)"), OtherImageSequence->FrameRateOverride.AsDecimal(), TargetFrameRate.AsDecimal() ) )
1661           Вызывает FailPipelineData->SetErrorNodeName(OtherCamera->Name)
1662           Вызывает FailPipelineData->SetErrorNodeCode(UE::MetaHuman::Pipeline::FUEImageLoadNode::ErrorCode::NoFramePathResolver)
1663           Вызывает CurrentlyProcessedPerformance.Reset()
1664           Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1665           Завершает вызов без значения
1668         Вызывает Pipeline.MakeConnection(DropFrame, OtherCamera)
1670         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthGenerateNode> DepthGenerate = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FDepthGenerateNode>("DepthGenerate");
1671         Записывает в DepthNode значение DepthGenerate
1673         Объявляет — TArray<FCameraCalibration> CameraCalibrations;
1674         Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
1675         Вызывает FootageCaptureData->CameraCalibrations[0]->ConvertToTrackerNodeCameraModels(CameraCalibrations, StereoReconstructionPairs)
1677         Объявляет — TOptional<FCameraCalibration> CameraCalibration = UE::Private::CaptureDataUtils::GetCalibrationForView(CameraCalibrations, ImageSequence, ViewIndex);
1679         Объявляет — TOptional<FCameraCalibration> OtherCameraCalibration = UE::Private::CaptureDataUtils::GetCalibrationForView(CameraCalibrations, OtherImageSequence, OtherViewIndex);
1682         Если (!CameraCalibration.IsSet() || !OtherCameraCalibration.IsSet())
1684           Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1685           Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1686           Вызывает FailPipelineData->SetErrorMessage(TEXT("Failed to create a depth generate node. The calibration doesn't match the provided cameras"))
1687           Вызывает FailPipelineData->SetErrorNodeName(DepthGenerate->Name)
1688           Вызывает FailPipelineData->SetErrorNodeCode(UE::MetaHuman::Pipeline::FDepthGenerateNode::ErrorCode::FailedToInitialize)
1689           Вызывает CurrentlyProcessedPerformance.Reset()
1690           Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1691           Завершает вызов без значения
1694         Вызывает DepthGenerate->Calibrations.Add(MoveTemp(CameraCalibration.GetValue()))
1695         Вызывает DepthGenerate->Calibrations.Add(MoveTemp(OtherCameraCalibration.GetValue()))
1697         Записывает в DepthGenerate->DistanceRange значение FFloatRange::Inclusive(MinDistance, MaxDistance)
1699         Вызывает Pipeline.MakeConnection(Color, DepthGenerate, 0, 0)
1700         Вызывает Pipeline.MakeConnection(OtherCamera, DepthGenerate, 0, 1)
1702         Записывает в OtherCamera->Pins[0].bIsPassthrough значение false
1705       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FFlowNode> Flow = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FFlowNode>("Flow");
1706       Записывает в Flow->SolverConfigData значение SolverConfigData
1707       Вызывает Pipeline.MakeConnection(Color, Flow)
1709       Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode> Solver = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode>("Solver");
1710       Записывает в Solver->NumberOfFrames значение PipelineFrameRanges[PipelineFrameRangesIndex].EndFrame - PipelineFrameRanges[PipelineFrameRangesIndex].StartFrame
1711       Записывает в Solver->SolverTemplateData значение SolverTemplateData
1712       Записывает в Solver->SolverConfigData значение SolverConfigData
1713       Записывает в Solver->bSkipPredictiveSolver значение SolveType != ESolveType::Preview && bSkipPreview
1714       Записывает в Solver->bSkipDiagnostics значение bSkipDiagnostics
1716       Если (SolveType == ESolveType::Preview)
1718         Записывает в Solver->bSkipPerVertexSolve значение true
1720       Иначе
1722         Записывает в Solver->bSkipPerVertexSolve значение bSkipPerVertexSolve
1725       Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
1726       Вызывает FootageCaptureData->CameraCalibrations[0]->ConvertToTrackerNodeCameraModels(Solver->Calibrations, StereoReconstructionPairs)
1727       Записывает в Solver->Camera значение Camera
1728       Записывает в Flow->Calibrations значение Solver->Calibrations
1729       Записывает в Flow->Camera значение Camera
1730       Вызывает Pipeline.MakeConnection(Flow, Solver)
1732       Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1734         Если (Face->RigComponent)
1740           Объявляет — TArray<uint8> DNABuffer = Face->GetDNABuffer();
1741           Если (!DNABuffer.IsEmpty())
1743             Записывает в Solver->DNAReader значение ReadDNAFromBuffer(&DNABuffer)
1745           Если (!Solver->DNAReader.IsValid())
1748             Записывает в Solver->DNAReader значение USkelMeshDNAUtils::GetDNAReader(Face->RigComponent->GetSkeletalMeshAsset())
1750           Записывает в Solver->BrowJSONData значение Face->GetBrowsBuffer()
1751           Записывает в Solver->PCARigMemoryBuffer значение Face->GetPCARig()
1753           Если ((!Face->HasPredictiveSolvers() && !Solver->bSkipPredictiveSolver) || !Face->HasPredictiveWithoutTeethSolver())
1755             Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Predictive solvers are not trained")
1758             Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1759             Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1760             Вызывает FailPipelineData->SetErrorMessage("Predictive solvers are not trained")
1761             Вызывает FailPipelineData->SetErrorNodeName(Solver->Name)
1762             Вызывает FailPipelineData->SetErrorNodeCode(UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::ErrorCode::UntrainedSolvers)
1763             Вызывает CurrentlyProcessedPerformance.Reset()
1764             Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1767             Записывает в Solver->bSkipPredictiveSolver значение true
1769             Завершает вызов без значения
1773           Записывает в Solver->PredictiveSolvers значение Face->GetPredictiveSolvers()
1774           Записывает в Solver->PredictiveWithoutTeethSolver значение Face->GetPredictiveWithoutTeethSolver()
1778       Если (CVarEnableExportTrackingDataSolverPass1.GetValueOnAnyThread())
1780         Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1781         Объявляет — FString Name = FPaths::GetCleanFilename(GetOuter()->GetName());
1782         Записывает в Solver->DebuggingFolder значение FPaths::ProjectSavedDir() / Name
1783         Если (!PlatformFile.DirectoryExists(*Solver->DebuggingFolder))
1785           Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*Solver->DebuggingFolder);
1786           Если (!bCreatedFolder)
1788             Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to create folder to save debugging data during tracking")
1793         Если (Solver->DNAReader.IsValid())
1795           Вызывает WriteRigDNA(Solver->DNAReader, *Solver->DebuggingFolder)
1797         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (Solver->DNAAsset.IsValid())
1801         Вызывает WriteRigDNA(Solver->DNAAsset, *Solver->DebuggingFolder)
1803         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1807       Если (!bSkipDiagnostics)
1809         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode> DepthMapDiagnostics = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode>("DepthMapDiagnostics");
1810         Записывает в DepthMapDiagnostics->Calibrations значение Solver->Calibrations
1811         Записывает в DepthMapDiagnostics->Camera значение Camera
1812         Записывает в DepthMapDiagnosticsResultsPinName значение DepthMapDiagnostics->Name + ".DepthMap Diagnostics Out"
1814         Вызывает Pipeline.MakeConnection(Tracker, DepthMapDiagnostics)
1815         Вызывает Pipeline.MakeConnection(DepthNode, DepthMapDiagnostics)
1816         Вызывает Pipeline.MakeConnection(DepthMapDiagnostics, Solver)
1818       Иначе
1820         Вызывает Pipeline.MakeConnection(Tracker, Solver)
1821         Вызывает Pipeline.MakeConnection(DepthNode, Solver)
1824       Записывает в AnimationResultsPinName значение Solver->Name + ".Animation Out"
1825       Записывает в ScaleDiagnosticsResultsPinName значение Solver->Name + ".Scale Diagnostics Out"
1827       Если (SolveType == ESolveType::Preview && bSkipFiltering)
1829         Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> AnimationResultsNode;
1830         Вызывает AddTongueSolveToPipeline(Pipeline, TongueSolver, Solver, DropFrame, AnimationResultsNode, AnimationResultsPinName)
1833     Иначе
1833       Если (PipelineStage > 0 && InputType == EDataInputType::MonoFootage)
1835         Если (bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
1837           Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
1839           Объявляет — IMetaHumanBodyTrackerInterface::FBodyTrackerInputParams BodyTrackerInputParams;
1840           Записывает в BodyTrackerInputParams.BodyTrackerMode значение EMetaHumanBodyTrackerMode::Offline
1841           Записывает в BodyTrackerInputParams.PipelineStage значение PipelineStage
1842           Записывает в BodyTrackerInputParams.PipelineFrameRangesIndex значение PipelineFrameRangesIndex
1843           Записывает в BodyTrackerInputParams.PipelineFrameRanges значение PipelineFrameRanges
1844           Записывает в BodyTrackerInputParams.PipelineExcludedFrames значение PipelineExcludedFrames
1845           Записывает в BodyTrackerInputParams.AnimationData значение AnimationData
1846           Записывает в BodyTrackerInputParams.bSkipPreview значение bSkipPreview
1847           Записывает в BodyTrackerInputParams.bAutoBodyHeight значение bAutoBodyHeight
1848           Записывает в BodyTrackerInputParams.BodyHeight значение BodyHeight
1849           Записывает в BodyTrackerInputParams.Fps значение GetFrameRate().AsDecimal()
1850           Записывает в BodyTrackerInputParams.Performance значение this
1851           Записывает в BodyTrackerInputParams.BodyTrackerData значение BodyTrackerData
1852           Записывает в BodyTrackerInputParams.bEnableFootLocking значение bEnableFootLocking
1854           Объявляет — IMetaHumanBodyTrackerInterface::FBodyTrackerOutputParams BodyTrackerOutputParams;
1855           Если (!BodyTracker.ExtendPipeline(BodyTrackerInputParams, Pipeline, BodyTrackerOutputParams))
1857             Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
1858             Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::ProcessError)
1859             Вызывает FailPipelineData->SetErrorMessage("Failed to setup body tracker")
1860             Вызывает CurrentlyProcessedPerformance.Reset()
1861             Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
1862             Завершает вызов без значения
1865           Записывает в AnimationResultsPinName значение BodyTrackerOutputParams.AnimationPinName
1866           Записывает в BodyTrackerData значение BodyTrackerOutputParams.BodyTrackerData
1867           Записывает в BodyTrackerFinalPipelineStage значение BodyTrackerOutputParams.BodyTrackerFinalPipelineStage
1870       Иначе
1870         Если (PipelineStage == 1)
1872           Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingManagedNode> PostProcessing = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingManagedNode>("PostProcessing");
1873           Записывает в PostProcessing->TemplateData значение SolverTemplateData
1874           Записывает в PostProcessing->ConfigData значение SolverConfigData
1875           Записывает в PostProcessing->DefinitionsData значение SolverDefinitionsData
1876           Записывает в PostProcessing->HierarchicalDefinitionsData значение SolverHierarchicalDefinitionsData
1877           Записывает в PostProcessing->HierarchicalDefinitionsPlusChinCompressData значение SolverHierarchicalDefinitionsPlusChinCompressData
1879           Объявляет — EMeshSolverDefinitionsType SolverDefinitionsType = EMeshSolverDefinitionsType::Standard;
1880           Выбор ветви — switch (SolveType)
1882             Ветка ESolveType::Standard
1884               Записывает в SolverDefinitionsType значение EMeshSolverDefinitionsType::Standard
1885               Выходит из ближайшего цикла или switch — break;
1888             Ветка ESolveType::AdditionalTweakers
1890               Записывает в SolverDefinitionsType значение EMeshSolverDefinitionsType::Hierarchical
1891               Выходит из ближайшего цикла или switch — break;
1894             Ветка ESolveType::AdditionalTweakersPlusChinCompress
1896               Записывает в SolverDefinitionsType значение EMeshSolverDefinitionsType::HierarchicalPlusChinCompress
1897               Выходит из ближайшего цикла или switch — break;
1900             Ветка default
1902               Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Unhandled Solver value")
1903               Выходит из ближайшего цикла или switch — break;
1907           Записывает в PostProcessing->MeshSolverDefinitionsType значение SolverDefinitionsType
1909           Если (CVarEnableExportTrackingDataSolverPass2.GetValueOnAnyThread())
1911             Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1912             Объявляет — FString Name = FPaths::GetCleanFilename(GetOuter()->GetName());
1913             Записывает в PostProcessing->DebuggingFolder значение FPaths::ProjectSavedDir() / Name
1914             Если (!PlatformFile.DirectoryExists(*PostProcessing->DebuggingFolder))
1916               Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*PostProcessing->DebuggingFolder);
1917               Если (!bCreatedFolder)
1919                 Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to create folder to save debugging data during tracking")
1924           Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
1925           Вызывает FootageCaptureData->CameraCalibrations[0]->ConvertToTrackerNodeCameraModels(PostProcessing->Calibrations, StereoReconstructionPairs)
1926           Записывает в PostProcessing->Camera значение Camera
1928           Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1930             Если (Face->RigComponent)
1936               Объявляет — TArray<uint8> DNABuffer = Face->GetDNABuffer();
1937               Если (!DNABuffer.IsEmpty())
1939                 Записывает в PostProcessing->DNAReader значение ReadDNAFromBuffer(&DNABuffer)
1941               Если (!PostProcessing->DNAReader.IsValid())
1944                 Записывает в PostProcessing->DNAReader значение USkelMeshDNAUtils::GetDNAReader(Face->RigComponent->GetSkeletalMeshAsset())
1947               Записывает в PostProcessing->PredictiveWithoutTeethSolver значение Face->GetPredictiveWithoutTeethSolver()
1949               Цикл — for (int32 Frame = PipelineFrameRanges[PipelineFrameRangesIndex].StartFrame; Frame < PipelineFrameRanges[PipelineFrameRangesIndex].EndFrame; ++Frame)
1951                 Объявляет — int32 AnimationFrame = Frame - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
1952                 Если (AnimationData[AnimationFrame].ContainsData(EFrameAnimationDataType::Face))
1954                   Вызывает PostProcessing->TrackingData.Add(ContourTrackingResults[AnimationFrame])
1955                   Вызывает PostProcessing->FrameData.Add(AnimationData[AnimationFrame])
1961           Вызывает Pipeline.MakeConnection(DropFrame, PostProcessing)
1963           Если (CVarEnableExportTrackingDataSolverPass2.GetValueOnAnyThread())
1966             Если (PostProcessing->DNAReader.IsValid())
1968               Вызывает WriteRigDNA(PostProcessing->DNAReader, *PostProcessing->DebuggingFolder)
1970             Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (PostProcessing->DNAAsset.IsValid())
1974             Вызывает WriteRigDNA(PostProcessing->DNAAsset, *PostProcessing->DebuggingFolder)
1976             Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS } AnimationResultsPinName = PostProcessing->Name + ".Animation Out";
1981             Если (bSkipFiltering)
1983               Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> AnimationResultsNode;
1984               Вызывает AddTongueSolveToPipeline(Pipeline, TongueSolver, PostProcessing, DropFrame, AnimationResultsNode, AnimationResultsPinName)
1987           Иначе
1987             Если (PipelineStage == 2)
1989               Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterManagedNode> PostProcessingFilter = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterManagedNode>("PostProcessingFiltering");
1990               Записывает в PostProcessingFilter->TemplateData значение SolverTemplateData
1991               Записывает в PostProcessingFilter->ConfigData значение SolverConfigData
1992               Записывает в PostProcessingFilter->DefinitionsData значение SolverDefinitionsData
1993               Записывает в PostProcessingFilter->HierarchicalDefinitionsData значение SolverHierarchicalDefinitionsData
1994               Записывает в PostProcessingFilter->HierarchicalDefinitionsPlusChinCompressData значение SolverHierarchicalDefinitionsPlusChinCompressData
1995               Объявляет — EMeshSolverDefinitionsType SolverDefinitionsType = EMeshSolverDefinitionsType::Standard;
1996               Выбор ветви — switch (SolveType)
1998                 Ветка ESolveType::Preview
1999                 Ветка ESolveType::Standard
2001                   Записывает в SolverDefinitionsType значение EMeshSolverDefinitionsType::Standard
2002                   Выходит из ближайшего цикла или switch — break;
2005                 Ветка ESolveType::AdditionalTweakers
2007                   Записывает в SolverDefinitionsType значение EMeshSolverDefinitionsType::Hierarchical
2008                   Выходит из ближайшего цикла или switch — break;
2011                 Ветка ESolveType::AdditionalTweakersPlusChinCompress
2013                   Записывает в SolverDefinitionsType значение EMeshSolverDefinitionsType::HierarchicalPlusChinCompress
2014                   Выходит из ближайшего цикла или switch — break;
2017                 Ветка default
2019                   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Unhandled Solver value")
2020                   Выходит из ближайшего цикла или switch — break;
2024               Записывает в PostProcessingFilter->MeshSolverDefinitionsType значение SolverDefinitionsType
2026               Если (CVarEnableExportTrackingDataSolverPass2.GetValueOnAnyThread())
2028                 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
2029                 Объявляет — FString Name = FPaths::GetCleanFilename(GetOuter()->GetName());
2030                 Записывает в PostProcessingFilter->DebuggingFolder значение FPaths::ProjectSavedDir() / Name
2033               Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2035                 Если (Face->RigComponent)
2042                   Объявляет — TArray<uint8> DNABuffer = Face->GetDNABuffer();
2043                   Если (!DNABuffer.IsEmpty())
2045                     Записывает в PostProcessingFilter->DNAReader значение ReadDNAFromBuffer(&DNABuffer)
2047                   Если (!PostProcessingFilter->DNAReader.IsValid())
2050                     Записывает в PostProcessingFilter->DNAReader значение USkelMeshDNAUtils::GetDNAReader(Face->RigComponent->GetSkeletalMeshAsset())
2053                   Цикл — for (int32 Frame = PipelineFrameRanges[PipelineFrameRangesIndex].StartFrame; Frame < PipelineFrameRanges[PipelineFrameRangesIndex].EndFrame; ++Frame)
2055                     Объявляет — int32 AnimationFrame = Frame - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
2056                     Если (AnimationData[AnimationFrame].ContainsData(EFrameAnimationDataType::Face))
2058                       Вызывает PostProcessingFilter->FrameData.Add(AnimationData[AnimationFrame])
2064               Вызывает Pipeline.MakeConnection(DropFrame, PostProcessingFilter)
2066               Записывает в AnimationResultsPinName значение PostProcessingFilter->Name + ".Animation Out"
2068               Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> AnimationResultsNode;
2069               Вызывает AddTongueSolveToPipeline(Pipeline, TongueSolver, PostProcessingFilter, DropFrame, AnimationResultsNode, AnimationResultsPinName)
2072           Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameComplete;
2073           Объявляет — UE::MetaHuman::Pipeline::FProcessComplete OnProcessComplete;
2075           Вызывает OnFrameComplete.AddUObject(this, &UMetaHumanPerformance::FrameComplete)
2076           Вызывает OnProcessComplete.AddUObject(this, &UMetaHumanPerformance::ProcessComplete)
2078           Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParameters;
2079           Вызывает PipelineRunParameters.SetStartFrame(PipelineFrameRanges[PipelineFrameRangesIndex].StartFrame)
2080           Вызывает PipelineRunParameters.SetEndFrame(PipelineFrameRanges[PipelineFrameRangesIndex].EndFrame)
2081           Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
2082           Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
2083           Вызывает PipelineRunParameters.SetGpuToUse(UE::MetaHuman::Pipeline::FPipeline::PickPhysicalDevice())
2085           Объявляет — UE::MetaHuman::Pipeline::EPipelineMode Mode;
2086           Если (bBlockingProcessing)
2088             Если (bBodyTracking)
2094               Записывает в Mode значение UE::MetaHuman::Pipeline::EPipelineMode::PushSync
2096             Иначе
2098               Записывает в Mode значение UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes
2101           Иначе
2103             Записывает в Mode значение UE::MetaHuman::Pipeline::EPipelineMode::PushAsyncNodes
2105           Вызывает PipelineRunParameters.SetMode(Mode)
2109           Вызывает Pipeline.Run(PipelineRunParameters)
2111           Если (bBlockingProcessing)
2113             Вызывает Pipelines[PipelineIndex]->Reset()
2115             Если (PipelineIndex == 0)
2117               Вызывает Pipelines.Reset()
2122 Вложенное определение — static FString MetaHumanFrameRangesToString(const TArray<FFrameRange>& InFrameRanges)
2139 Вложенное определение — void UMetaHumanPerformance::SendTelemetryForProcessFootageRequest(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
2308 Вложенное определение — FString UMetaHumanPerformance::GetHashedPerformanceAssetID()
2318 Вложенное определение — TObjectPtr<class USoundWave> UMetaHumanPerformance::GetAudioForProcessing() const
2332 Вложенное определение — FTimecode UMetaHumanPerformance::GetAudioMediaTimecode() const
2357 Вложенное определение — FFrameRate UMetaHumanPerformance::GetAudioMediaTimecodeRate() const
2382 Вложенное определение — void UMetaHumanPerformance::AddSpeechToAnimSolveToPipeline(UE::MetaHuman::Pipeline::FPipeline& InPipeline, TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> InSpeechAnimNode, FString& OutAnimationResultsPinName)
2401 Вложенное определение — void UMetaHumanPerformance::AddTongueSolveToPipeline(UE::MetaHuman::Pipeline::FPipeline& InPipeline, TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> InTongueSolveNode, TSharedPtr<UE::MetaHuman::Pipeline::FNode> InInputNode, TSharedPtr<UE::MetaHuman::Pipeline::FDropFrameNode> InDropFrameNode, TSharedPtr<UE::MetaHuman::Pipeline::FNode>& OutAnimationResultsNode, FString& OutAnimationResultsPinName)
2422 Вложенное определение — void UMetaHumanPerformance::CancelPipeline()
2459 Вложенное определение — bool UMetaHumanPerformance::IsProcessing() const
2464 Вложенное определение — bool UMetaHumanPerformance::CanProcess() const
2589 Вложенное определение — FText UMetaHumanPerformance::GetCannotProcessTooltipText() const
2729 Вложенное определение — void UMetaHumanPerformance::SetBlockingProcessing(bool bInBlockingProcessing)
2734 Вложенное определение — void UMetaHumanPerformance::SetBodyTracking(bool bInBodyTracking)
2744 Вложенное определение — inline FVector CalcCameraLocation(const FMatrix& InCameraTransform)
2753 Вложенное определение — bool UMetaHumanPerformance::DiagnosticsIndicatesProcessingIssue(FText& OutDiagnosticsWarningMessage) const
2898 Вложенное определение — void UMetaHumanPerformance::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
2984 Вложенное определение — void UMetaHumanPerformance::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
3121 Вложенное определение — void UMetaHumanPerformance::ResetOutput(bool bInWholeSequence)
3200 Вложенное определение — bool UMetaHumanPerformance::ContainsAnimationData() const
3205 Вложенное определение — bool UMetaHumanPerformance::ContainsAnimationDataType(EFrameAnimationDataType InDataType) const
3213 Вложенное определение — TArray<FFrameAnimationData> UMetaHumanPerformance::GetAnimationData(int32 InStartFrameNumber, int32 InEndFrameNumber) const
3228 Вложенное определение — int32 UMetaHumanPerformance::GetNumberOfProcessedFrames() const
3242 Вложенное определение — const TRange<FFrameNumber>& UMetaHumanPerformance::GetProcessingLimitFrameRange() const
3247 Вложенное определение — const TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>>& UMetaHumanPerformance::GetMediaFrameRanges() const
3252 Вложенное определение — FFrameNumber UMetaHumanPerformance::GetMediaStartFrame() const
3274 Вложенное определение — TRange<FFrameNumber> UMetaHumanPerformance::GetExportFrameRange(EPerformanceExportRange InExportRange) const
3286 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3307 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3351 Вложенное определение — USkeletalMesh* UMetaHumanPerformance::GetHeadMesh() const
3372 Вложенное определение — bool UMetaHumanPerformance::HasValidAnimationPose() const
3387 Вложенное определение — FTransform UMetaHumanPerformance::GetFirstValidAnimationPose() const
3405 Вложенное определение — FTransform UMetaHumanPerformance::CalculateReferenceFramePose()
3453 Вложенное определение — TSet<FString> UMetaHumanPerformance::GetAnimationCurveNames() const
3471 Вложенное определение — void UMetaHumanPerformance::LoadDefaultTracker()
3479 Вложенное определение — void UMetaHumanPerformance::LoadDefaultSolver()
3491 Вложенное определение — void UMetaHumanPerformance::LoadDefaultControlRig()
3506 Ветка препроцессора — #if WITH_EDITOR
3507   Вложенное определение — bool UMetaHumanPerformance::CanEditChange(const FProperty* InProperty) const
3528 Вложенное определение — void UMetaHumanPerformance::UpdateCaptureDataConfigName()
3540 Вложенное определение — void UMetaHumanPerformance::OnCaptureDataInternalsChanged()
3554 Вложенное определение — bool UMetaHumanPerformance::HasDepthData() const
3596 Вложенное определение — bool UMetaHumanPerformance::NeedsCalibrationForDepthGeneration() const
3607 Вложенное определение — bool UMetaHumanPerformance::ShouldShowDepthParameters() const
3619 Вложенное определение — bool UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled() const
3674 Вложенное определение — EFrameRangeType UMetaHumanPerformance::GetExcludedFrame(const int32 InFrameNumber) const
3696 Вложенное определение — FVector UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(USkeletalMeshComponent* InSkelMeshComponent, const FName& InBoneName)
3725 Вложенное определение — bool UMetaHumanPerformance::EstimateFocalLength(FString &OutErrorMessage)
3809 Вложенное определение — void UMetaHumanPerformance::EstimateFocalLengthFrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
3824 Вложенное определение — void UMetaHumanPerformance::EstimateFocalLengthProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
3839 Вложенное определение — FTransform UMetaHumanPerformance::AudioDrivenHeadPoseTransform(const FTransform& InHeadBonePose) const
3846 Вложенное определение — FTransform UMetaHumanPerformance::AudioDrivenHeadPoseTransformInverse(const FTransform& InRootBonePose) const
3853 Вложенное определение — bool UMetaHumanPerformance::FootageCaptureDataViewLookupsAreValid() const
3932 Ветка препроцессора — #if WITH_EDITOR
3933   Вложенное определение — bool UMetaHumanPerformance::HasSolverHierarchicalDefinitionsPlusChinCompressConfig() const
3947 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-482366"></a>

## MetaHumanFrameRangesToString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2122 · function

```
FString MetaHumanFrameRangesToString(const TArray<FFrameRange> & InFrameRanges)
```

AST · строки 2122–2137

```
2124 Объявляет — FString FrameRangesAsString;
2126 Перебор — for (const FFrameRange& FrameRange : InFrameRanges)
2128   Если (!FrameRangesAsString.IsEmpty())
2130     Обновляет FrameRangesAsString операцией += с TEXT(", ")
2133   Обновляет FrameRangesAsString операцией += с FString::Printf(TEXT("%i - %i"), FrameRange.StartFrame, FrameRange.EndFrame)
2136 Возвращает FrameRangesAsString
```

<a id="sym-482367"></a>

## UMetaHumanPerformance::SendTelemetryForProcessFootageRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2139 · function

```
void UMetaHumanPerformance::SendTelemetryForProcessFootageRequest(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 2139–2306

```
2141 Если (!GEngine->AreEditorAnalyticsEnabled() || !FEngineAnalytics::IsAvailable())
2143   Завершает вызов без значения
2193 Объявляет — TArray< FAnalyticsEventAttribute > EventAttributes;
2195 Если (Identity)
2198   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("IdentityID"), Identity->GetHashedIdentityAssetID()))
2202 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PerformanceID"), GetHashedPerformanceAssetID()))
2205 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DataInputType"), UEnum::GetDisplayValueAsText(InputType).ToString()))
2208 Если (InputType != EDataInputType::Audio)
2210   Объявляет — FString DeviceType = "unspecified";
2211   Записывает в DeviceType значение UEnum::GetDisplayValueAsText(this->FootageCaptureData->Metadata.DeviceClass).ToString()
2212   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DeviceType"), DeviceType))
2216 Объявляет — int32 LengthInFrames = 0;
2217 Если (InputType == EDataInputType::Audio)
2219   Объявляет — TObjectPtr<USoundWave> AudioForProcessing = GetAudioForProcessing();
2220   Записывает в LengthInFrames значение MediaFrameRanges[AudioForProcessing].GetUpperBoundValue().Value - MediaFrameRanges[AudioForProcessing].GetLowerBoundValue().Value
2222 Иначе
2222   Если (TObjectPtr<UImgMediaSource> ImageSequence = FootageCaptureData->ImageSequences[0])
2224     Записывает в LengthInFrames значение MediaFrameRanges[ImageSequence].GetUpperBoundValue().Value - MediaFrameRanges[ImageSequence].GetLowerBoundValue().Value
2227 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LengthInFrames"), LengthInFrames))
2228 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Framerate"), GetFrameRate().AsDecimal()))
2229 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("RangeStart"), StartFrameToProcess))
2230 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("RangeEnd"), EndFrameToProcess))
2232 Если (InputType == EDataInputType::DepthFootage)
2234   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SolveType"), UEnum::GetDisplayValueAsText(SolveType).ToString()))
2235   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipPreview"), bSkipPreview))
2236   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipFiltering"), bSkipFiltering))
2237   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipTongueSolve"), bSkipTongueSolve))
2238   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipPerVertexSolve"), bSkipPerVertexSolve))
2239   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipDiagnostics"), bSkipDiagnostics))
2240   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MinimumDepthMapFaceCoverage"), MinimumDepthMapFaceCoverage))
2241   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MinimumDepthMapFaceWidth"), MinimumDepthMapFaceWidth))
2242   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MaximumStereoBaselineDifferenceFromIdentity"), MaximumStereoBaselineDifferenceFromIdentity))
2243   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MaximumScaleDifferenceFromIdentity"), MaximumScaleDifferenceFromIdentity))
2246 Если (InputType == EDataInputType::MonoFootage)
2248   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipTongueSolve"), bSkipTongueSolve))
2249   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HeadStabilization"), bHeadStabilization))
2250   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FocalLength"), FocalLength))
2251   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipPreview"), bSkipPreview))
2252   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SkipFace"), !bFaceTracking))
2254   Объявляет — EMetaHumanBodyTrackerMode Mode = bBodyTracking ? EMetaHumanBodyTrackerMode::Offline : EMetaHumanBodyTrackerMode::None;
2255   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("BodyTrackingMode"), UEnum::GetDisplayValueAsText(Mode).ToString()))
2258 Если (TObjectPtr<class USoundWave> AudioForProcessing = GetAudioForProcessing())
2260   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("AudioSampleRate"), AudioForProcessing->GetSampleRateForCurrentPlatform()))
2261   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("AudioNumChannels"), AudioForProcessing->NumChannels))
2262   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("AudioDuration"), AudioForProcessing->GetDuration()))
2263   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("RealtimeAudioSolve"), bRealtimeAudio))
2265   Если (bRealtimeAudio)
2267     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Mood"), UEnum::GetDisplayValueAsText(RealtimeAudioMood).ToString()))
2268     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MoodIntensity"), RealtimeAudioMoodIntensity))
2269     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Lookahead"), RealtimeAudioLookahead))
2271   Иначе
2273     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Mood"), UEnum::GetDisplayValueAsText(AudioDrivenAnimationSolveOverrides.Mood).ToString()))
2274     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("MoodIntensity"), AudioDrivenAnimationSolveOverrides.MoodIntensity))
2278 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FrameRanges"), MetaHumanFrameRangesToString(PipelineFrameRanges)))
2279 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ExcludedFrames"), MetaHumanFrameRangesToString(PipelineExcludedFrames)))
2280 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeTaken"), FPlatformTime::Seconds() - ProcessingStartTime))
2282 Объявляет — FString ExitStatus;
2283 Объявляет — FText DiagnosticsWarningMessage;
2284 Выбор ветви — switch (InPipelineData->GetExitStatus()) // Unfortunately EPipelineExitStatus is not an UENUM so cant use UEnum::GetDisplayValueAsText
2286   Ветка UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok
2287     Записывает в ExitStatus значение TEXT("Ok")
2288     Вызывает DiagnosticsIndicatesProcessingIssue(DiagnosticsWarningMessage)
2289     Выходит из ближайшего цикла или switch — break;
2291   Ветка UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted
2292     Записывает в ExitStatus значение TEXT("Aborted")
2293     Выходит из ближайшего цикла или switch — break;
2295   Ветка default
2296     Записывает в ExitStatus значение FString::Printf(TEXT("Code %i"), (int32)InPipelineData->GetExitStatus())
2298 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ExitStatus"), ExitStatus))
2300 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ErrorNodeName"), InPipelineData->GetErrorNodeName()))
2301 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ErrorNodeCode"), InPipelineData->GetErrorNodeCode()))
2302 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DiagnosticsWarningMessage"), DiagnosticsWarningMessage.ToString()))
2303 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ScriptedProcessing"), bIsScriptedProcessing))
2305 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.MetaHumanPlugin.ProcessFootage"), EventAttributes)
```

<a id="sym-482368"></a>

## UMetaHumanPerformance::GetHashedPerformanceAssetID

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2308 · function

```
FString UMetaHumanPerformance::GetHashedPerformanceAssetID()
```

AST · строки 2308–2316

```
2310 Объявляет — FPrimaryAssetId PerformanceAssetID = this->GetPrimaryAssetId();
2311 Объявляет — FString PerformanceAssetIDStr = PerformanceAssetID.PrimaryAssetType.GetName().ToString() / PerformanceAssetID.PrimaryAssetName.ToString();
2312 Объявляет — FSHA1 PerformanceIDSha1;
2313 Вызывает PerformanceIDSha1.UpdateWithString(*PerformanceAssetIDStr, PerformanceAssetIDStr.Len())
2314 Объявляет — FSHAHash PerformanceIDHash = PerformanceIDSha1.Finalize();
2315 Возвращает PerformanceIDHash.ToString()
```

<a id="sym-482369"></a>

## UMetaHumanPerformance::GetAudioForProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2318 · function

```
TObjectPtr<class USoundWave> UMetaHumanPerformance::GetAudioForProcessing() const
```

AST · строки 2318–2330

```
2320 Если (InputType == EDataInputType::Audio)
2322   Возвращает Audio
2324 Иначе
2324   Если (FootageCaptureData && !FootageCaptureData->AudioTracks.IsEmpty())
2326     Возвращает FootageCaptureData->AudioTracks[0]
2329 Возвращает nullptr
```

<a id="sym-482370"></a>

## UMetaHumanPerformance::GetAudioMediaTimecode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2332 · function

```
FTimecode UMetaHumanPerformance::GetAudioMediaTimecode() const
```

AST · строки 2332–2355

```
2334 Объявляет — FTimecode AudioTimecode;
2336 Если (InputType == EDataInputType::Audio)
2338   Объявляет — FSoundWaveTimecodeInfo TimecodeInfo = Audio->TimecodeInfo;
2339   Объявляет — const double NumSecondsSinceMidnight = TimecodeInfo.GetNumSecondsSinceMidnight();
2340   Записывает в AudioTimecode значение FTimecode(NumSecondsSinceMidnight, TimecodeInfo.TimecodeRate, TimecodeInfo.bTimecodeIsDropFrame, /* InbRollover = */ true)
2342 Иначе
2342   Если (FootageCaptureData)
2344     Если (FootageCaptureData->AudioTracks.Num() > 0)
2346       Объявляет — TOptional<FTimecode> TimecodeOpt = USoundWaveTimecodeUtils::GetTimecode(FootageCaptureData->AudioTracks[0].Get());
2347       Если (TimecodeOpt.IsSet())
2349         Записывает в AudioTimecode значение TimecodeOpt.GetValue()
2354 Возвращает AudioTimecode
```

<a id="sym-482371"></a>

## UMetaHumanPerformance::GetAudioMediaTimecodeRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2357 · function

```
FFrameRate UMetaHumanPerformance::GetAudioMediaTimecodeRate() const
```

AST · строки 2357–2380

```
2359 Объявляет — FFrameRate MediaFrameRate = GetFrameRate();
2361 Если (InputType == EDataInputType::Audio && Audio)
2363   Если (Audio->GetTimecodeInfo())
2365     Записывает в MediaFrameRate значение Audio->GetTimecodeInfo()->TimecodeRate
2368 Иначе
2368   Если (FootageCaptureData)
2370     Если (FootageCaptureData->AudioTracks.Num() > 0)
2372       Объявляет — TOptional<FFrameRate> FrameRateOpt = USoundWaveTimecodeUtils::GetFrameRate(FootageCaptureData->AudioTracks[0].Get());
2373       Если (FrameRateOpt.IsSet())
2375         Записывает в MediaFrameRate значение FrameRateOpt.GetValue()
2379 Возвращает MediaFrameRate
```

<a id="sym-482372"></a>

## UMetaHumanPerformance::AddSpeechToAnimSolveToPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2382 · function

```
void UMetaHumanPerformance::AddSpeechToAnimSolveToPipeline(UE::MetaHuman::Pipeline::FPipeline & InPipeline,TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> InSpeechAnimNode,FString & OutAnimationResultsPinName)
```

AST · строки 2382–2399

```
2384 Объявляет — TObjectPtr<class USoundWave> AudioForProcessing = GetAudioForProcessing();
2385 Если (AudioForProcessing)
2387   Вызывает InPipeline.AddNode(InSpeechAnimNode)
2389   Записывает в InSpeechAnimNode->Audio значение AudioForProcessing
2390   Записывает в InSpeechAnimNode->bDownmixChannels значение bDownmixChannels
2391   Записывает в InSpeechAnimNode->AudioChannelIndex значение AudioChannelIndex
2392   Записывает в InSpeechAnimNode->OffsetSec значение CalculateAudioProcessingOffset()
2393   Записывает в InSpeechAnimNode->FrameRate значение GetFrameRate().AsDecimal()
2394   Записывает в InSpeechAnimNode->ProcessingStartFrameOffset значение StartFrameToProcess
2395   Записывает в InSpeechAnimNode->bGenerateBlinks значение bGenerateBlinks && InputType == EDataInputType::Audio
2397   Записывает в AnimationResultsPinName значение InSpeechAnimNode->Name + ".Animation Out"
```

<a id="sym-482373"></a>

## UMetaHumanPerformance::AddTongueSolveToPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2401 · function

```
void UMetaHumanPerformance::AddTongueSolveToPipeline(UE::MetaHuman::Pipeline::FPipeline & InPipeline,TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> InTongueSolveNode,TSharedPtr<UE::MetaHuman::Pipeline::FNode> InInputNode,TSharedPtr<UE::MetaHuman::Pipeline::FDropFrameNode> InDropFrameNode,TSharedPtr<UE::MetaHuman::Pipeline::FNode> & OutAnimationResultsNode,FString & OutAnimationResultsPinName)
```

AST · строки 2401–2420

```
2403 Если (!bSkipTongueSolve && GetAudioForProcessing() != nullptr)
2405   Вызывает AddSpeechToAnimSolveToPipeline(InPipeline, InTongueSolveNode, OutAnimationResultsPinName)
2407   Вызывает InPipeline.MakeConnection(InDropFrameNode, InTongueSolveNode)
2409   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FAnimationMergeNode> AnimationMerge = InPipeline.MakeNode<UE::MetaHuman::Pipeline::FAnimationMergeNode>("AnimationMerge");
2411   Записывает в AnimationMerge->Animation0Name значение "face"
2412   Записывает в AnimationMerge->Animation1Name значение "tongue"
2414   Вызывает InPipeline.MakeConnection(InInputNode, AnimationMerge, 0, 0)
2415   Вызывает InPipeline.MakeConnection(InTongueSolveNode, AnimationMerge, 0, 1)
2417   Записывает в OutAnimationResultsNode значение AnimationMerge
2418   Записывает в OutAnimationResultsPinName значение AnimationMerge->Name + ".Animation Out"
```

<a id="sym-482374"></a>

## UMetaHumanPerformance::CancelPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2422 · function

```
void UMetaHumanPerformance::CancelPipeline()
```

AST · строки 2422–2457

```
2424 Если (IsProcessing())
2426   Если (SpeechToAnimSolver)
2428     Вызывает SpeechToAnimSolver->CancelModelSolve()
2431   Если (TongueSolver)
2433     Вызывает TongueSolver->CancelModelSolve()
2436   Перебор — for (TSharedPtr<UE::MetaHuman::Pipeline::FPipeline> Pipeline : Pipelines)
2438     Вызывает Pipeline->Cancel()
2441   Если (DefaultTracker && DefaultTracker->IsLoadingTrackers())
2443     Если (!bBlockingProcessing)
2445       Вызывает DefaultTracker->CancelLoadTrackers()
2447     Вызывает CurrentlyProcessedPerformance.Reset()
2450     Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> FailPipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
2451     Вызывает FailPipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted)
2452     Вызывает FailPipelineData->SetErrorMessage("Tracker loading canceled")
2454     Вызывает OnProcessingFinishedDelegate.Broadcast(FailPipelineData)
```

<a id="sym-482375"></a>

## UMetaHumanPerformance::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2459 · function

```
bool UMetaHumanPerformance::IsProcessing() const
```

AST · строки 2459–2462

```
2461 Возвращает CurrentlyProcessedPerformance.IsValid() && CurrentlyProcessedPerformance.Get() == this
```

<a id="sym-482376"></a>

## UMetaHumanPerformance::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2464 · function

```
bool UMetaHumanPerformance::CanProcess() const
```

AST · строки 2464–2587

```
2468 Если (IsProcessing())
2470   Возвращает false
2473 Если (CurrentlyProcessedPerformance.IsValid() && CurrentlyProcessedPerformance.Get() != this)
2475   Возвращает false
2478 Если (InputType == EDataInputType::Audio)
2480   Если (GetAudioForProcessing() == nullptr)
2482     Возвращает false
2485 Иначе
2487   Если (!FootageCaptureData)
2489     Возвращает false
2492   Если (InputType == EDataInputType::MonoFootage)
2494     Если (!FootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::ImageSequencesOnly))
2496       Возвращает false
2499     Если (!bFaceTracking && (!IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) || !bBodyTracking))
2501       Возвращает false
2505   Иначе
2507     Если (!IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
2509       Возвращает false
2512     Если (!FootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::ImageSequences | ECaptureDataInitializedCheck::Metadata))
2514       Возвращает false
2517     Если (!FootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::Calibrations))
2519       Если (!(FootageCaptureData->DepthSequences.IsEmpty() && FootageCaptureData->ImageSequences.Num() >= 2))
2521         Возвращает false
2527     Если (!FootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::DepthSequences) && FootageCaptureData->ImageSequences.Num() < 2)
2529       Возвращает false
2532     Если (!Identity)
2534       Возвращает false
2537     Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2539       Если (!Face->RigComponent)
2541         Возвращает false
2544       Если (Face->IsAsyncPredictiveSolverTrainingActive())
2546         Возвращает false
2549       Если (!Face->bIsAutoRigged)
2551         Возвращает false
2554     Иначе
2556       Возвращает false
2559     Если (!DefaultTracker || DefaultTracker->IsLoadingTrackers() || !DefaultTracker->CanProcess())
2561       Возвращает false
2564     Если (!DefaultSolver || !DefaultSolver->CanProcess())
2566       Возвращает false
2570   Если (!FMetaHumanSupportedRHI::IsSupported())
2572     Возвращает false
2575   Если (!bMetaHumanAuthoringObjectsPresent)
2577     Возвращает false
2581 Если (ProcessingLimitFrameRange.GetUpperBoundValue() <= ProcessingLimitFrameRange.GetLowerBoundValue())
2583   Возвращает false
2586 Возвращает true
```

<a id="sym-482377"></a>

## UMetaHumanPerformance::GetCannotProcessTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2589 · function

```
FText UMetaHumanPerformance::GetCannotProcessTooltipText() const
```

AST · строки 2589–2727

```
2591 Объявляет — FText ToEnableThisOption = LOCTEXT("CannotProcessThisOptionIsDisabled", "To enable this option");
2592 Если (IsProcessing())
2594   Возвращает FText::Format(LOCTEXT("CannotProcessAlreadyProcessingTooltipText", "{0} stop the processing of the current Performance."), ToEnableThisOption)
2597 Если (CurrentlyProcessedPerformance.IsValid() && CurrentlyProcessedPerformance.Get() != this)
2599   Возвращает LOCTEXT("CannotProcessProcessingAnotherPerformanceTooltipText", "Another Performance is currently being processed. To enable this option, first stop the processing of that one.")
2602 Если (InputType == EDataInputType::Audio)
2604   Если (GetAudioForProcessing() == nullptr)
2606     Возвращает FText::Format(LOCTEXT("CannotProcessAudioNotSetTooltipText", "{0} set the Audio property of this Performance in the Details panel."), ToEnableThisOption)
2609 Иначе
2611   Если (!FootageCaptureData)
2613     Возвращает FText::Format(LOCTEXT("CannotProcessFootageDataNotInitializedTooltipText", "{0} set the Footage Capture Data property of this Performance in the Details panel."), ToEnableThisOption)
2616   Если (InputType == EDataInputType::MonoFootage)
2618     Объявляет — UFootageCaptureData::FVerifyResult VerifyResult = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::ImageSequencesOnly);
2619     Если (VerifyResult.HasError())
2621       Возвращает FText::Format(LOCTEXT("CannotProcessMonoFootageDataNotVerifiedTooltipText", "{0} set a valid Footage Capture Data property of this Performance in the Details panel. {1}."), ToEnableThisOption, FText::FromString(*VerifyResult.StealError()))
2624     Если (!bFaceTracking && (!IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()) || !bBodyTracking))
2626       Возвращает LOCTEXT("FaceAndBodyDisabled", "Enable either face or body solving")
2629   Иначе
2631     Если (!IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
2633       Возвращает FText::Format(LOCTEXT("CannotProcessFootagePluginDisabledTooltipText", "{0} please make sure the Depth Processing plugin is enabled. (Available on Fab)"), ToEnableThisOption)
2636     Объявляет — UFootageCaptureData::FVerifyResult VerifyResult = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::ImageSequences | ECaptureDataInitializedCheck::Metadata);
2637     Если (VerifyResult.HasError())
2639       Возвращает FText::Format(LOCTEXT("CannotProcessFootageDataNotVerifiedTooltipText", "{0} set a valid Footage Capture Data property of this Performance in the Details panel. {1}."), ToEnableThisOption, FText::FromString(*VerifyResult.StealError()))
2642     Записывает в VerifyResult значение FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Calibrations)
2643     Если (VerifyResult.HasError())
2645       Если (!(FootageCaptureData->DepthSequences.IsEmpty() && FootageCaptureData->ImageSequences.Num() >= 2))
2647         Возвращает FText::Format(LOCTEXT("CannotProcessFootageDataNotVerifiedTooltipText", "{0} set a valid Footage Capture Data property of this Performance in the Details panel. {1}."), ToEnableThisOption, FText::FromString(*VerifyResult.StealError()))
2651     Записывает в VerifyResult значение FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::DepthSequences)
2652     Если (VerifyResult.HasError() && FootageCaptureData->ImageSequences.Num() < 2)
2654       Возвращает FText::Format(LOCTEXT("CannotProcessFootageDataNotVerifiedWithoutDepthTooltipText", "{0} set a valid Footage Capture Data property of this Performance in the Details panel. {1}."), ToEnableThisOption, FText::FromString(*VerifyResult.StealError()))
2657     Если (!Identity)
2659       Возвращает FText::Format(LOCTEXT("CannotProcessIdentityNotSetTooltipText", "{0} set the MetaHuman Identity property of this Performance in the Details panel."), ToEnableThisOption)
2662     Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2664       Если (!Face->RigComponent)
2667         Возвращает LOCTEXT("CannotProcessNoRigComponentTooltipText", "This option is disabled because the Rig Component of the Face is missing.")
2670       Если (Face->IsAsyncPredictiveSolverTrainingActive())
2672         Возвращает FText::Format(LOCTEXT("CannotProcessAsyncPredictiveSolverActiveTooltipText", "{0} please wait for the Prepare for Performance\nstep in MetaHuman Identity to complete."), ToEnableThisOption)
2675       Если (!Face->bIsAutoRigged)
2677         Возвращает FText::Format(LOCTEXT("CannotProcessAsyncUseM2MHOnceTooltipText", "{0} first use Mesh to MetaHuman option in MetaHuman Identity at least once."), ToEnableThisOption)
2680     Иначе
2682       Возвращает FText::Format(LOCTEXT("CannotProcessFaceMissingTooltipText", "{0} first add Face Part to MetaHuman Identity."), ToEnableThisOption)
2686     Если (!DefaultTracker)
2688       Возвращает FText::Format(LOCTEXT("CannotProcessDefaultTrackerMissingTooltipText", "{0} please ensure that the Default Tracker property\nin the Details panel is set, and correctly configured."), ToEnableThisOption)
2690     Иначе
2690       Если (DefaultTracker->IsLoadingTrackers())
2692         Возвращает FText::Format(LOCTEXT("CannotProcessLoadingTrackersTooltipText", "{0} please wait for the trackers to finish loading."), ToEnableThisOption)
2694       Иначе
2694         Если (!DefaultTracker->CanProcess())
2696           Возвращает FText::Format(LOCTEXT("CannotProcessMisconfiguredTrackerTooltipText", "{0} please ensure all models specified in the Tracker asset are correct."), ToEnableThisOption)
2700     Если (!DefaultSolver)
2702       Возвращает FText::Format(LOCTEXT("CannotProcessMissingDefaultSolverTooltipText", "{0} please ensure that the Default Solver property\nin the Details panel is set, and correctly configured."), ToEnableThisOption)
2704     Иначе
2704       Если (!DefaultSolver->CanProcess())
2706         Возвращает FText::Format(LOCTEXT("CannotProcessDefaultSolverCantProcessTooltipText", "{0} please ensure that the Default Solver is correctly configured."), ToEnableThisOption)
2710   Если (!FMetaHumanSupportedRHI::IsSupported())
2712     Возвращает FText::Format(LOCTEXT("CannotProcessInvalidRHI", "{0} please ensure that the RHI is set to {1}."), ToEnableThisOption, FMetaHumanSupportedRHI::GetSupportedRHINames())
2715   Если (!bMetaHumanAuthoringObjectsPresent)
2717     Возвращает LOCTEXT("MissingAuthoringObjects", "MetaHuman authoring objects are not present")
2721 Если (ProcessingLimitFrameRange.GetUpperBoundValue() <= ProcessingLimitFrameRange.GetLowerBoundValue())
2723   Возвращает FText::Format(LOCTEXT("CannotProcessInvalidRangeTooltipText", "{0} please ensure that the processing range is valid."), ToEnableThisOption)
2726 Возвращает FText()
```

<a id="sym-482378"></a>

## UMetaHumanPerformance::SetBlockingProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2729 · function

```
void UMetaHumanPerformance::SetBlockingProcessing(bool bInBlockingProcessing)
```

Выполняет присваивание bBlockingProcessing из bInBlockingProcessing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2729–2732

```
2731 Записывает в bBlockingProcessing значение bInBlockingProcessing
```

<a id="sym-482379"></a>

## UMetaHumanPerformance::SetBodyTracking

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2734 · function

```
void UMetaHumanPerformance::SetBodyTracking(bool bInBodyTracking)
```

AST · строки 2734–2742

```
2736 Записывает в bBodyTracking значение bInBodyTracking
2738 Вызывает SetFaceTrackingModels()
2740 Объявляет — EMetaHumanBodyTrackerMode Mode = bBodyTracking ? EMetaHumanBodyTrackerMode::Offline : EMetaHumanBodyTrackerMode::None;
2741 Вызывает OnBodyTrackerModeChangedDelegate.Broadcast(Mode)
```

<a id="sym-482380"></a>

## CalcCameraLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2744 · function

```
FVector CalcCameraLocation(const FMatrix & InCameraTransform)
```

AST · строки 2744–2751

```
2747 Объявляет — FVector T = InCameraTransform.GetOrigin();
2748 Объявляет — FRotator R = InCameraTransform.Rotator();
2749 Объявляет — FMatrix RMat = UE::Math::TRotationMatrix<double>::Make(R);
2750 Возвращает -RMat.GetTransposed().TransformFVector4(FVector4(T, 1.f))
```

<a id="sym-482381"></a>

## UMetaHumanPerformance::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2753 · function

```
bool UMetaHumanPerformance::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 2753–2895

```
2755 Если (bSkipDiagnostics || InputType != EDataInputType::DepthFootage)
2757   Возвращает false
2760 Объявляет — int32 NumBadDepthMapFrames = 0;
2763 Объявляет — const int32 ProcessingLimitStartFrame = ProcessingLimitFrameRange.GetLowerBoundValue().Value;
2764 Цикл — for (uint32 FrameNumber = StartFrameToProcess - ProcessingLimitStartFrame; FrameNumber < EndFrameToProcess - ProcessingLimitStartFrame; ++FrameNumber)
2766   Если (AnimationData[FrameNumber].ContainsData(EFrameAnimationDataType::Face) && (DepthMapDiagnosticResults[FrameNumber].NumFacePixels == 0 || static_cast<float>(DepthMapDiagnosticResults[FrameNumber].NumFaceValidDepthMapPixels) / DepthMapDiagnosticResults[FrameNumber].NumFacePixels*100 < MinimumDepthMapFaceCoverage))
2769     Операция — NumBadDepthMapFrames++
2773 Объявляет — bool bDiagnosticsIndicatesIssue = false;
2774 Если (NumBadDepthMapFrames > 0)
2776   Записывает в OutDiagnosticsWarningMessage значение FText::Format(LOCTEXT("ProcessingDiagnosticsWarning1", "{0} frames contained less than {1}% valid depth-map pixels in the region of the face.\nPlease check the depth-maps for the shot and ensure that there is adequate coverage in the region of the face; you may need to re-ingest your capture data with better Min Distance and/or Max Distance properties set in the CaptureSource asset in order to fix this."), NumBadDepthMapFrames, MinimumDepthMapFaceCoverage)
2778   Записывает в bDiagnosticsIndicatesIssue значение true
2782 Объявляет — int32 NumBadFaceWidthFrames = 0;
2783 Цикл — for (uint32 FrameNumber = StartFrameToProcess - ProcessingLimitStartFrame; FrameNumber < EndFrameToProcess - ProcessingLimitStartFrame; ++FrameNumber)
2785   Если (AnimationData[FrameNumber].ContainsData(EFrameAnimationDataType::Face) && DepthMapDiagnosticResults[FrameNumber].FaceWidthInPixels < MinimumDepthMapFaceWidth)
2787     Операция — NumBadFaceWidthFrames++
2791 Если (NumBadFaceWidthFrames > 0)
2793   Записывает в bDiagnosticsIndicatesIssue значение true
2794   Объявляет — FText FaceWidthDiagnosticsWarningMessage = FText::Format(LOCTEXT("FaceWidthDiagnosticsWarningMessage", "{0} frames contained a face of width less than {1} pixels in the depth-map.\nPlease ensure that the face covers a larger area of the image in order to obtain good animation results."), NumBadFaceWidthFrames, MinimumDepthMapFaceWidth);
2797   Если (OutDiagnosticsWarningMessage.ToString().Len() > 0)
2799     Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n\n") + FaceWidthDiagnosticsWarningMessage.ToString())
2801   Иначе
2803     Записывает в OutDiagnosticsWarningMessage значение FaceWidthDiagnosticsWarningMessage
2807 Объявляет — float ScaleDiff = 100.0f * FMath::Abs(1.0f - ScaleEstimate);
2808 Если (ScaleDiff > MaximumScaleDifferenceFromIdentity)
2810   Записывает в bDiagnosticsIndicatesIssue значение true
2811   Объявляет — FText ScaleDiagnosticsWarningMessage = FText::Format(LOCTEXT("ScaleDiagnosticsWarningMessage", "Difference between estimated Performance head scale and Identity head-scale is {0}%, which is more than the {1}% threshold.\nThis may indicate an issue with the camera calibration for the CaptureData for the Identity or Performance."), ScaleDiff, MaximumScaleDifferenceFromIdentity);
2814   Если (OutDiagnosticsWarningMessage.ToString().Len() > 0)
2816     Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n\n") + ScaleDiagnosticsWarningMessage.ToString())
2818   Иначе
2820     Записывает в OutDiagnosticsWarningMessage значение ScaleDiagnosticsWarningMessage
2826 Если (Identity != nullptr)
2828   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2830     Цикл — for (int32 Pose = 0; Pose < Face->GetPoses().Num(); ++Pose)
2832       Объявляет — UMetaHumanIdentityPose* CurPose = Face->GetPoses()[Pose];
2833       Если (CurPose)
2835         Если (UFootageCaptureData* IdentityFootageCaptureData = Cast<UFootageCaptureData>(CurPose->GetCaptureData()))
2837           Если (!IdentityFootageCaptureData->CameraCalibrations.IsEmpty() && FootageCaptureData != nullptr && !FootageCaptureData->CameraCalibrations.IsEmpty())
2839             Объявляет — auto& IdentityFootageCameraCalibration = IdentityFootageCaptureData->CameraCalibrations[0];
2840             Объявляет — auto& FootageCameraCalibration = FootageCaptureData->CameraCalibrations[0];
2842             Если (IdentityFootageCameraCalibration->StereoPairs.Num() == FootageCameraCalibration->StereoPairs.Num())
2844               Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
2845               Объявляет — TArray<FCameraCalibration> PerformanceCameraCalibrations, IdentityCameraCalibrations;
2846               Вызывает FootageCameraCalibration->ConvertToTrackerNodeCameraModels(PerformanceCameraCalibrations, StereoReconstructionPairs)
2847               Вызывает IdentityFootageCameraCalibration->ConvertToTrackerNodeCameraModels(IdentityCameraCalibrations, StereoReconstructionPairs)
2849               Цикл — for (int32 Pair = 0; Pair < IdentityFootageCameraCalibration->StereoPairs.Num(); ++Pair)
2852                 Если (!FootageCameraCalibration->CameraCalibrations[FootageCameraCalibration->StereoPairs[Pair].CameraIndex1].IsDepthCamera && !FootageCameraCalibration->CameraCalibrations[FootageCameraCalibration->StereoPairs[Pair].CameraIndex2].IsDepthCamera && !IdentityFootageCameraCalibration->CameraCalibrations[IdentityFootageCameraCalibration->StereoPairs[Pair].CameraIndex1].IsDepthCamera && !IdentityFootageCameraCalibration->CameraCalibrations[IdentityFootageCameraCalibration->StereoPairs[Pair].CameraIndex2].IsDepthCamera)
2857                   Объявляет — FVector IdentityTranslation1 = CalcCameraLocation(IdentityCameraCalibrations[IdentityFootageCameraCalibration->StereoPairs[Pair].CameraIndex1].Transform);
2858                   Объявляет — FVector IdentityTranslation2 = CalcCameraLocation(IdentityCameraCalibrations[IdentityFootageCameraCalibration->StereoPairs[Pair].CameraIndex2].Transform);
2859                   Объявляет — FVector PerformanceTranslation1 = CalcCameraLocation(PerformanceCameraCalibrations[FootageCameraCalibration->StereoPairs[Pair].CameraIndex1].Transform);
2860                   Объявляет — FVector PerformanceTranslation2 = CalcCameraLocation(PerformanceCameraCalibrations[FootageCameraCalibration->StereoPairs[Pair].CameraIndex2].Transform);
2862                   Объявляет — double IdentityBaseline = (IdentityTranslation2 - IdentityTranslation1).Length();
2863                   Объявляет — double PerformanceBaseline = (PerformanceTranslation2 - PerformanceTranslation1).Length();
2865                   Объявляет — float PercentBaselineDiff = 100.0f * FMath::Abs(IdentityBaseline - PerformanceBaseline) / PerformanceBaseline;
2866                   Если (PercentBaselineDiff > MaximumStereoBaselineDifferenceFromIdentity)
2868                     Записывает в bDiagnosticsIndicatesIssue значение true
2869                     Объявляет — FText CalibrationDiagnosticsWarningMessage = FText::Format(LOCTEXT("CalibrationDiagnosticsWarningMessage3", "Difference between Identity and Performance CaptureData stereo baselines is {0}%, which is more than the {1}% threshold.\nThis may indicate an issue with the camera calibration for the CaptureData for the Identity or Performance."), PercentBaselineDiff, MaximumStereoBaselineDifferenceFromIdentity);
2873                     Если (OutDiagnosticsWarningMessage.ToString().Len() > 0)
2875                       Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n\n") + CalibrationDiagnosticsWarningMessage.ToString())
2877                     Иначе
2879                       Записывает в OutDiagnosticsWarningMessage значение CalibrationDiagnosticsWarningMessage
2882                     Выходит из ближайшего цикла или switch — break;
2894 Возвращает bDiagnosticsIndicatesIssue
```

<a id="sym-482382"></a>

## UMetaHumanPerformance::FrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2898 · function

```
void UMetaHumanPerformance::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 2898–2982

```
2900 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformance::FrameComplete)
2902 Объявляет — const int32 FrameNumber = InPipelineData->GetFrameNumber();
2904 Вызывает UE_LOGF(LogMetaHumanPerformance, Verbose, "Processed Frame %d (Frame range %i, Stage %i)", FrameNumber, PipelineFrameRangesIndex + 1, PipelineStage + 1)
2906 Объявляет — const int32 AnimationFrameNumber = FrameNumber - ProcessingLimitFrameRange.GetLowerBoundValue().Value;
2907 Вызывает check(AnimationFrameNumber >= 0 && AnimationFrameNumber < ContourTrackingResults.Num())
2908 Вызывает check(ContourTrackingResults.Num() == AnimationData.Num())
2910 Если (PipelineStage == 0)
2912   Если (!TrackingResultsPinName.IsEmpty() && InPipelineData->HasData<FFrameTrackingContourData>(TrackingResultsPinName))
2914     Объявляет — FFrameTrackingContourData FrameTrackingContourData(InPipelineData->MoveData<FFrameTrackingContourData>(TrackingResultsPinName));
2915     Записывает в ContourTrackingResults[AnimationFrameNumber].Camera значение Camera
2916     Записывает в ContourTrackingResults[AnimationFrameNumber].TrackingContours значение MoveTemp(FrameTrackingContourData.TrackingContours)
2917     Если (!bSkipDiagnostics)
2919       Объявляет — TMap<FString, FDepthMapDiagnosticsResult> CurDepthMapDiagnosticsResult(InPipelineData->MoveData<TMap<FString, FDepthMapDiagnosticsResult>>(DepthMapDiagnosticsResultsPinName));
2920       Вызывает check(CurDepthMapDiagnosticsResult.Num() == 1)
2921       Записывает в DepthMapDiagnosticResults[AnimationFrameNumber] значение CurDepthMapDiagnosticsResult.begin()->Value
2926 Если (PipelineStage >= 0)
2928   Объявляет — FFrameAnimationData& AnimationFrame = AnimationData[AnimationFrameNumber];
2929   Записывает в AnimationFrame значение InPipelineData->MoveData<FFrameAnimationData>(AnimationResultsPinName)
2931   Если (InputType == EDataInputType::MonoFootage)
2936     Объявляет — FTransform Pose = AnimationFrame.Pose;
2938     Объявляет — FVector Trans;
2939     Записывает в Trans.X значение -Pose.GetTranslation().Y
2940     Записывает в Trans.Y значение -Pose.GetTranslation().Z
2941     Записывает в Trans.Z значение Pose.GetTranslation().X
2943     Вызывает Pose.SetTranslation(Trans)
2945     Записывает в AnimationFrame.Pose значение FMetaHumanHeadTransform::HeadToRoot(Pose)
2947   Иначе
2947     Если (InputType == EDataInputType::Audio)
2949       Объявляет — FTransform TransformedPose = AudioDrivenHeadPoseTransform(AnimationFrame.Pose);
2950       Записывает в AnimationFrame.Pose значение TransformedPose
2954   Если (!bSkipDiagnostics && ScaleEstimate < 0 && PipelineStage == 0 && InputType == EDataInputType::DepthFootage && AnimationFrame.ContainsData(EFrameAnimationDataType::Face))
2960     Записывает в ScaleEstimate значение InPipelineData->MoveData<float>(ScaleDiagnosticsResultsPinName)
2965 Если (CVarEnableDebugAnimation.GetValueOnAnyThread())
2967   Объявляет — FFrameAnimationData& AnimationFrame = AnimationData[AnimationFrameNumber];
2968   Объявляет — const float DebugCurveValue = static_cast<float>(AnimationFrameNumber) / static_cast<float>(EndFrameToProcess);
2968   Операция — ;
2969   Перебор — for (TPair<FString, float>& Controls : AnimationFrame.AnimationData)
2971     Записывает в Controls.Value значение DebugCurveValue
2974   Объявляет — const FVector DebugCurveVector(DebugCurveValue);
2975   Вызывает AnimationFrame.Pose.SetLocation(DebugCurveVector)
2976   Вызывает AnimationFrame.Pose.SetRotation(FRotator::MakeFromEuler(DebugCurveVector).Quaternion())
2979 Вызывает MarkPackageDirty()
2981 Вызывает OnFrameProcessedDelegate.Broadcast(FrameNumber)
```

<a id="sym-482383"></a>

## UMetaHumanPerformance::ProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 2984 · function

```
void UMetaHumanPerformance::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST с фрагментами · строки 2984–3119

```
2986 Объявляет — const double PipelineStageElapsedTime = FPlatformTime::Seconds() - PipelineStageStartTime;
2987 Вызывает UE_LOGF(LogMetaHumanPerformance, Display, "Finished Pipeline (Frame range %i, Stage %i) in %f seconds", PipelineFrameRangesIndex + 1, PipelineStage + 1, PipelineStageElapsedTime)
2988 Записывает в PipelineStageStartTime значение 0.0
2990 Объявляет — int32 CompletedPipeline = Pipelines.Num() - 1;
2991 Объявляет — const int32 MaxStages = 999;
2993 Если (!bBodyTracking)
2995   Если (PipelineStage == 0 && SolveType == ESolveType::Preview)
2997     Операция — PipelineStage++
2999   Иначе
2999     Если (PipelineStage == 0 && (InputType == EDataInputType::Audio || InputType == EDataInputType::MonoFootage))
3001       Обновляет PipelineStage операцией += с 2
3004   Если (PipelineStage == 1 && bSkipFiltering)
3006     Операция — PipelineStage++
3009   Если (PipelineStage == 2)
3011     Записывает в PipelineStage значение MaxStages
3014 Иначе
3016   Если (PipelineStage == BodyTrackerFinalPipelineStage)
3018     Записывает в PipelineStage значение MaxStages
3022 Операция — PipelineStage++
3024 Если (PipelineStage == 1)
3026   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnStage1ProcessingFinishedDelegate.Broadcast();
3028   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3031 Вызывает OnStageProcessingFinishedDelegate.Broadcast(PipelineStage)
3033 Если (PipelineStage >= MaxStages)
3035   Операция — PipelineFrameRangesIndex++
3036   Записывает в PipelineStage значение 0
3039 Если (PipelineFrameRangesIndex < PipelineFrameRanges.Num() && InPipelineData->GetExitStatus() == UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok)
3041   Вызывает StartPipelineStage()
3043   Если (!bBlockingProcessing)
3045     Вызывает Pipelines[CompletedPipeline]->Reset()
3048 Иначе
3050   Вызывает SolverConfigData.Reset()
3051   Вызывает SolverTemplateData.Reset()
3052   Вызывает SolverDefinitionsData.Reset()
3053   Вызывает SolverHierarchicalDefinitionsData.Reset()
3054   Вызывает SolverHierarchicalDefinitionsPlusChinCompressData.Reset()
3055   Вызывает TongueSolver.Reset()
3056   Вызывает SpeechToAnimSolver.Reset()
3057   Вызывает RealtimeMonoSolver.Reset()
3058   Вызывает RealtimeSpeechToAnimSolver.Reset()
3059   Вызывает BodyTrackerData.Reset()
3060   Записывает в BodyTrackerFinalPipelineStage значение 0
3062   Вызывает CurrentlyProcessedPerformance.Reset()
3063   Вызывает OnProcessingFinishedDelegate.Broadcast(InPipelineData)
3065   Если (!bBlockingProcessing)
3067     Вызывает Pipelines[CompletedPipeline]->Reset()
3068     Вызывает Pipelines.Reset()
3071   Вызывает OnProcessingFinishedDynamic.Broadcast()
3073   Если (InPipelineData->GetExitStatus() == UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok)
3080     Объявляет — const int32 MinFaceCurveCount = (GetAudioForProcessing() != nullptr) ? 21 : 1;
3082     Объявляет — const bool bFaceProcessingExpected = InputType == EDataInputType::DepthFootage || (InputType == EDataInputType::MonoFootage && bFaceTracking);
3086     Объявляет — constexpr float MissingFaceFractionThreshold = 0.5f;
3088     Если (bFaceProcessingExpected && EndFrameToProcess > StartFrameToProcess)
3090       Объявляет — const uint32 ProcessingLimitStartFrame = ProcessingLimitFrameRange.GetLowerBoundValue().Value;
3091       Объявляет — int64 FramesWithoutFace = 0;
3092       Цикл — for (uint32 FrameNumber = StartFrameToProcess - ProcessingLimitStartFrame; FrameNumber < EndFrameToProcess - ProcessingLimitStartFrame; ++FrameNumber)
3094         Если (AnimationData[FrameNumber].AnimationData.Num() < MinFaceCurveCount)
3096           Операция — ++FramesWithoutFace
3100       Объявляет — const int64 NumProcessedFrames = static_cast<int64>(EndFrameToProcess - StartFrameToProcess);
3101       Объявляет — const float MissingFraction = static_cast<float>(FramesWithoutFace) / static_cast<float>(NumProcessedFrames);
3102       Если (MissingFraction > MissingFaceFractionThreshold)
3104         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "No face was detected in %lld of %lld processed frames (%.1f%%) in range [%u, %u]. " "See https://dev.epicgames.com/documentation/metahuman/facial-performance-capture-guidelines for guidance on capture and processing.", FramesWithoutFace, NumProcessedFrames, MissingFraction * 100.0f, StartFrameToProcess, EndFrameToProcess)
3113   Записывает в PipelineFrameRangesIndex значение 0
3114   Вызывает PipelineFrameRanges.Reset()
3115   Записывает в PipelineStage значение 0
3118 Вызывает MarkPackageDirty()
```

<a id="sym-482384"></a>

## UMetaHumanPerformance::ResetOutput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3121 · function

```
void UMetaHumanPerformance::ResetOutput(bool bInWholeSequence)
```

AST · строки 3121–3198

```
3123 Объявляет — const int32 ProcessingLimitStartFrame = ProcessingLimitFrameRange.GetLowerBoundValue().Value;
3124 Объявляет — const int32 NumFrames = ProcessingLimitFrameRange.GetUpperBoundValue().Value - ProcessingLimitStartFrame;
3128 Если (NumFrames <= 0)
3130   Вызывает ContourTrackingResults.Reset()
3131   Вызывает AnimationData.Reset()
3132   Вызывает DepthMapDiagnosticResults.Reset()
3133   Вызывает ProcessingExcludedFrames.Reset()
3134   Завершает вызов без значения
3137 Если (!bInWholeSequence && (AnimationData.Num() != NumFrames || DepthMapDiagnosticResults.Num() != NumFrames))
3139   Записывает в bInWholeSequence значение true
3140   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Frame Range mismatch! Resetting animation data")
3143 Если (bInWholeSequence)
3145   Вызывает ContourTrackingResults.Reset(NumFrames)
3146   Вызывает ContourTrackingResults.AddDefaulted(NumFrames)
3148   Вызывает AnimationData.Reset(NumFrames)
3149   Вызывает AnimationData.AddDefaulted(NumFrames)
3151   Вызывает DepthMapDiagnosticResults.Reset(NumFrames)
3152   Вызывает DepthMapDiagnosticResults.AddDefaulted(NumFrames)
3154   Вызывает ProcessingExcludedFrames.Reset()
3156 Иначе
3158   Цикл — for (uint32 AnimationFrameNumber = StartFrameToProcess - ProcessingLimitStartFrame; AnimationFrameNumber < EndFrameToProcess - ProcessingLimitStartFrame; ++AnimationFrameNumber)
3160     Записывает в ContourTrackingResults[AnimationFrameNumber] значение FFrameTrackingContourData()
3161     Записывает в AnimationData[AnimationFrameNumber] значение FFrameAnimationData()
3162     Записывает в DepthMapDiagnosticResults[AnimationFrameNumber] значение FDepthMapDiagnosticsResult()
3165   Объявляет — const int32 StartFrameToProcessInt32 = (int32) StartFrameToProcess;
3166   Объявляет — const int32 EndFrameToProcessInt32 = (int32) EndFrameToProcess;
3168   Цикл — for (int32 Index = 0; Index < ProcessingExcludedFrames.Num(); ++Index)
3170     Объявляет — FFrameRange& FrameRange = ProcessingExcludedFrames[Index];
3172     Если (FrameRange.StartFrame >= StartFrameToProcessInt32 && FrameRange.EndFrame < EndFrameToProcessInt32)
3174       Вызывает ProcessingExcludedFrames.RemoveAt(Index)
3175       Операция — Index--
3177     Иначе
3177       Если (FrameRange.StartFrame < StartFrameToProcessInt32 && FrameRange.EndFrame > EndFrameToProcessInt32)
3179         Объявляет — FFrameRange SplitFrameRange;
3180         Записывает в SplitFrameRange.Name значение FrameRange.Name
3181         Записывает в SplitFrameRange.StartFrame значение EndFrameToProcessInt32
3182         Записывает в SplitFrameRange.EndFrame значение FrameRange.EndFrame
3184         Записывает в FrameRange.EndFrame значение StartFrameToProcessInt32 - 1
3186         Вызывает ProcessingExcludedFrames.Insert(SplitFrameRange, Index + 1)
3188       Иначе
3188         Если (FrameRange.StartFrame <= EndFrameToProcessInt32 && FrameRange.EndFrame >= EndFrameToProcessInt32)
3190           Записывает в FrameRange.StartFrame значение EndFrameToProcessInt32
3192         Иначе
3192           Если (FrameRange.StartFrame <= StartFrameToProcessInt32 && FrameRange.EndFrame >= StartFrameToProcessInt32)
3194             Записывает в FrameRange.EndFrame значение StartFrameToProcessInt32 - 1
```

<a id="sym-482385"></a>

## UMetaHumanPerformance::ContainsAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3200 · function

```
bool UMetaHumanPerformance::ContainsAnimationData() const
```

Возвращает результат ContainsAnimationDataType с аргументами EFrameAnimationDataType::Face. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3200–3203

```
3202 Возвращает ContainsAnimationDataType(EFrameAnimationDataType::Face)
```

<a id="sym-482386"></a>

## UMetaHumanPerformance::ContainsAnimationDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3205 · function

```
bool UMetaHumanPerformance::ContainsAnimationDataType(EFrameAnimationDataType InDataType) const
```

AST · строки 3205–3211

```
3207 Возвращает Algo::AnyOf(AnimationData, [InDataType](const FFrameAnimationData& InAnimationData) { return InAnimationData.ContainsData(InDataType); })
```

<a id="sym-482387"></a>

## UMetaHumanPerformance::ContainsAnimationDataType::__anonddaebffd0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3208 · function

```
UMetaHumanPerformance::ContainsAnimationDataType::__anonddaebffd0502(const FFrameAnimationData& InAnimationData)
```

Лямбда AST · строки 3208–3210

```
3207 Захват лямбды — [InDataType]
3209 Возвращает InAnimationData.ContainsData(InDataType)
```

<a id="sym-482388"></a>

## UMetaHumanPerformance::GetAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3213 · function

```
TArray<FFrameAnimationData> UMetaHumanPerformance::GetAnimationData(int32 InStartFrameNumber,int32 InEndFrameNumber) const
```

AST · строки 3213–3226

```
3215 Объявляет — int32 EndFrameNumber = InEndFrameNumber == -1 ? AnimationData.Num() : InEndFrameNumber;
3217 Объявляет — TArray<FFrameAnimationData> Data;
3218 Вызывает Data.Reserve(EndFrameNumber - InStartFrameNumber)
3220 Цикл — for (int32 Index = InStartFrameNumber; Index < EndFrameNumber; ++Index)
3222   Вызывает Data.Add(AnimationData[Index])
3225 Возвращает Data
```

<a id="sym-482389"></a>

## UMetaHumanPerformance::GetNumberOfProcessedFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3228 · function

```
int32 UMetaHumanPerformance::GetNumberOfProcessedFrames() const
```

AST · строки 3228–3240

```
3230 Объявляет — int32 ProcessedFrameNum = 0;
3231 Перебор — for (const FFrameAnimationData& Data : AnimationData)
3233   Если (!Data.AnimationData.IsEmpty())
3235     Операция — ++ProcessedFrameNum
3239 Возвращает ProcessedFrameNum
```

<a id="sym-482390"></a>

## UMetaHumanPerformance::GetProcessingLimitFrameRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3242 · function

```
const TRange<FFrameNumber> & UMetaHumanPerformance::GetProcessingLimitFrameRange() const
```

Границы Ctags · строки 3242–3245

```
3244 Возвращает ProcessingLimitFrameRange
```

<a id="sym-482391"></a>

## UMetaHumanPerformance::GetMediaFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3247 · function

```
const TMap<TWeakObjectPtr<UObject>,TRange<FFrameNumber>> & UMetaHumanPerformance::GetMediaFrameRanges() const
```

Границы Ctags · строки 3247–3250

```
3249 Возвращает MediaFrameRanges
```

<a id="sym-482392"></a>

## UMetaHumanPerformance::GetMediaStartFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3252 · function

```
FFrameNumber UMetaHumanPerformance::GetMediaStartFrame() const
```

AST · строки 3252–3272

```
3254 Объявляет — FFrameNumber Frame = -1;
3257 Если (FootageCaptureData && !FootageCaptureData->ImageSequences.IsEmpty() && FootageCaptureData->ImageSequences[0] && MediaFrameRanges.Contains(FootageCaptureData->ImageSequences[0]))
3259   Записывает в Frame значение MediaFrameRanges[FootageCaptureData->ImageSequences[0]].GetLowerBoundValue()
3262 Если (Frame == -1 || InputType == EDataInputType::Audio)
3264   Объявляет — TObjectPtr<class USoundWave> AudioForProcessing = GetAudioForProcessing();
3265   Если (AudioForProcessing && MediaFrameRanges.Contains(AudioForProcessing))
3267     Записывает в Frame значение MediaFrameRanges[AudioForProcessing].GetLowerBoundValue()
3271 Возвращает Frame
```

<a id="sym-482393"></a>

## UMetaHumanPerformance::GetExportFrameRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3274 · function

```
TRange<FFrameNumber> UMetaHumanPerformance::GetExportFrameRange(EPerformanceExportRange InExportRange) const
```

AST · строки 3274–3284

```
3276 Если (InExportRange == EPerformanceExportRange::ProcessingRange)
3278   Возвращает TRange<FFrameNumber>(static_cast<int32>(StartFrameToProcess), static_cast<int32>(EndFrameToProcess))
3280 Иначе
3282   Возвращает ProcessingLimitFrameRange
```

<a id="sym-482394"></a>

## UMetaHumanPerformance::GetVisualizationMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3287 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS USkeletalMesh * UMetaHumanPerformance::GetVisualizationMesh() const
```

AST · строки 3287–3306

```
3289 Если (VisualizationMesh != nullptr)
3291   Возвращает VisualizationMesh
3294 Если (Identity != nullptr)
3296   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
3298     Если (Face->IsConformalRigValid())
3300       Возвращает Face->RigComponent->GetSkeletalMeshAsset()
3305 Возвращает nullptr
```

<a id="sym-482395"></a>

## UMetaHumanPerformance::GetTotalPipelineStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3309 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 UMetaHumanPerformance::GetTotalPipelineStage() const
```

AST · строки 3309–3349

```
3312 Если (InputType == EDataInputType::Audio)
3314   Возвращает 1
3318 Если (InputType == EDataInputType::MonoFootage)
3320   Если (!bBodyTracking)
3322     Возвращает 1
3327   Возвращает BodyTrackerFinalPipelineStage > 0 ? BodyTrackerFinalPipelineStage + 1 : 5
3335 Объявляет — const bool bSkipPostProcessing = (SolveType == ESolveType::Preview);
3337 Объявляет — int32 NumStages = 1;
3338 Если (!bSkipPostProcessing)
3340   Операция — ++NumStages
3343 Если (!bSkipFiltering)
3345   Операция — ++NumStages
3348 Возвращает NumStages
```

<a id="sym-482396"></a>

## UMetaHumanPerformance::GetHeadMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3351 · function

```
USkeletalMesh * UMetaHumanPerformance::GetHeadMesh() const
```

AST · строки 3351–3370

```
3353 Если (VisualizationObject && OnGetHeadMeshDelegate.IsBound())
3355   Возвращает OnGetHeadMeshDelegate.Execute()
3358 Если (Identity != nullptr)
3360   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
3362     Если (Face->IsConformalRigValid())
3364       Возвращает Face->RigComponent->GetSkeletalMeshAsset()
3369 Возвращает nullptr
```

<a id="sym-482397"></a>

## UMetaHumanPerformance::HasValidAnimationPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3372 · function

```
bool UMetaHumanPerformance::HasValidAnimationPose() const
```

AST · строки 3372–3385

```
3374 Если (ContainsAnimationDataType(EFrameAnimationDataType::Face))
3376   Объявляет — const FFrameAnimationData* FoundFrameWithValidPose = AnimationData.FindByPredicate([](const FFrameAnimationData& InAnimationData) { return InAnimationData.Pose.IsValid(); });
3381   Возвращает FoundFrameWithValidPose != nullptr
3384 Возвращает false
```

<a id="sym-482398"></a>

## UMetaHumanPerformance::HasValidAnimationPose::__anonddaebffd0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3377 · function

```
UMetaHumanPerformance::HasValidAnimationPose::__anonddaebffd0602(const FFrameAnimationData& InAnimationData)
```

Лямбда AST · строки 3377–3379

```
3376 Захват лямбды — []
3378 Возвращает InAnimationData.Pose.IsValid()
```

<a id="sym-482399"></a>

## UMetaHumanPerformance::GetFirstValidAnimationPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3387 · function

```
FTransform UMetaHumanPerformance::GetFirstValidAnimationPose() const
```

AST · строки 3387–3403

```
3389 Если (ContainsAnimationDataType(EFrameAnimationDataType::Face))
3391   Объявляет — const FFrameAnimationData* FoundFrameWithValidPose = AnimationData.FindByPredicate([](const FFrameAnimationData& InAnimationData) { return InAnimationData.Pose.IsValid(); });
3396   Если (FoundFrameWithValidPose != nullptr)
3398     Возвращает FoundFrameWithValidPose->Pose
3402 Возвращает FTransform::Identity
```

<a id="sym-482400"></a>

## UMetaHumanPerformance::GetFirstValidAnimationPose::__anonddaebffd0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3392 · function

```
UMetaHumanPerformance::GetFirstValidAnimationPose::__anonddaebffd0702(const FFrameAnimationData& InAnimationData)
```

Лямбда AST · строки 3392–3394

```
3391 Захват лямбды — []
3393 Возвращает InAnimationData.Pose.IsValid()
```

<a id="sym-482401"></a>

## UMetaHumanPerformance::CalculateReferenceFramePose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3405 · function

```
FTransform UMetaHumanPerformance::CalculateReferenceFramePose()
```

AST · строки 3405–3450

```
3407 Объявляет — FTransform ReferenceFrameRootPose = FTransform::Identity;
3409 Если (ContainsAnimationDataType(EFrameAnimationDataType::Face))
3413   Если (HeadMovementReferenceFrame == 0 && HeadMovementReferenceFrame < uint32(GetProcessingLimitFrameRange().GetLowerBoundValue().Value) )
3415     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Initializing new property HeadMovementReferenceFrame to the first valid frame number")
3416     Записывает в HeadMovementReferenceFrame значение GetProcessingLimitFrameRange().GetLowerBoundValue().Value
3419   Объявляет — const FFrameAnimationData& RefFrameAnimData = AnimationData[HeadMovementReferenceFrame - GetProcessingLimitFrameRange().GetLowerBoundValue().Value];
3420   Записывает в HeadMovementReferenceFrameCalculated значение HeadMovementReferenceFrame - GetProcessingLimitFrameRange().GetLowerBoundValue().Value
3422   Если (RefFrameAnimData.Pose.IsValid())
3424     Записывает в ReferenceFrameRootPose значение RefFrameAnimData.Pose
3427   Если (bAutoChooseHeadMovementReferenceFrame)
3429     Объявляет — FQuat FrontalRotation = FRotator{ 0.0, 90.0, 0.0 }.Quaternion();
3430     Объявляет — float MinAngle = TNumericLimits<float>::Max();
3431     Цикл — for (int32 Frame = 0; Frame < AnimationData.Num(); Frame++)
3433       Объявляет — const FFrameAnimationData& CurAnimData = AnimationData[Frame];
3434       Если (CurAnimData.Pose.IsValid())
3436         Объявляет — FQuat RelativeQuaternion = FrontalRotation.Inverse() * CurAnimData.Pose.GetRotation();
3437         Объявляет — float Angle = 2.0f * FMath::Acos(RelativeQuaternion.W);
3438         Если (Angle < MinAngle)
3440           Записывает в MinAngle значение Angle
3441           Записывает в ReferenceFrameRootPose значение CurAnimData.Pose
3442           Записывает в HeadMovementReferenceFrameCalculated значение Frame
3449 Возвращает ReferenceFrameRootPose
```

<a id="sym-482402"></a>

## UMetaHumanPerformance::GetAnimationCurveNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3453 · function

```
TSet<FString> UMetaHumanPerformance::GetAnimationCurveNames() const
```

AST · строки 3453–3469

```
3455 Объявляет — TSet<FString> CurveNames;
3457 Объявляет — const FFrameAnimationData* FirstFrameContainsFaceAnim = AnimationData.FindByPredicate([](const FFrameAnimationData& InAnimationData) { return InAnimationData.ContainsData(EFrameAnimationDataType::Face); });
3463 Если (FirstFrameContainsFaceAnim)
3465   Вызывает FirstFrameContainsFaceAnim->AnimationData.GetKeys(CurveNames)
3468 Возвращает CurveNames
```

<a id="sym-482403"></a>

## UMetaHumanPerformance::GetAnimationCurveNames::__anonddaebffd0802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3459 · function

```
UMetaHumanPerformance::GetAnimationCurveNames::__anonddaebffd0802(const FFrameAnimationData& InAnimationData)
```

Лямбда AST · строки 3459–3461

```
3458 Захват лямбды — []
3460 Возвращает InAnimationData.ContainsData(EFrameAnimationDataType::Face)
```

<a id="sym-482404"></a>

## UMetaHumanPerformance::LoadDefaultTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3471 · function

```
void UMetaHumanPerformance::LoadDefaultTracker()
```

AST · строки 3471–3477

```
3473 Если (DefaultTracker == nullptr)
3475   Записывает в DefaultTracker значение UMetaHumanFaceContourTrackerAsset::LoadDefaultTracker()
```

<a id="sym-482405"></a>

## UMetaHumanPerformance::LoadDefaultSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3479 · function

```
void UMetaHumanPerformance::LoadDefaultSolver()
```

AST с фрагментами · строки 3479–3489

```
3481 Если (DefaultSolver == nullptr)
3483   Объявляет — static constexpr const TCHAR* GenericSolverPath = TEXT("/" UE_PLUGIN_NAME "/Solver/GenericFaceAnimationSolver.GenericFaceAnimationSolver");
3484   Если (UMetaHumanFaceAnimationSolver* Solver = LoadObject<UMetaHumanFaceAnimationSolver>(GetTransientPackage(), GenericSolverPath))
3486     Записывает в DefaultSolver значение Solver
```

<a id="sym-482406"></a>

## UMetaHumanPerformance::LoadDefaultControlRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3491 · function

```
void UMetaHumanPerformance::LoadDefaultControlRig()
```

AST · строки 3491–3504

```
3493 Если (!HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
3495   Если (!ControlRigAssetReference.IsValid())
3497     Объявляет — const TSoftObjectPtr<UObject> FaceboardControlRigAsset = FMetaHumanCommonDataUtils::GetDefaultControlRigFromRegistry(FMetaHumanCommonDataUtils::GetAnimatorPluginFaceControlRigPath());
3498     Если (UObject* LoadedObject = FaceboardControlRigAsset.LoadSynchronous())
3500       Записывает в ControlRigAssetReference значение FControlRigAssetStrongReference(LoadedObject)
```

<a id="sym-482407"></a>

## UMetaHumanPerformance::CanEditChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3507 · function

```
bool UMetaHumanPerformance::CanEditChange(const FProperty * InProperty) const
```

AST · строки 3507–3525

```
3509 Объявляет — bool bParentCanEditChange = Super::CanEditChange(InProperty);
3511 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipPreview))
3513   Обновляет bParentCanEditChange операцией &= с (SolveType != ESolveType::Preview)
3515 Иначе
3515   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipTongueSolve))
3517     Обновляет bParentCanEditChange операцией &= с (GetAudioForProcessing() != nullptr)
3519   Иначе
3519     Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bSkipPerVertexSolve))
3521       Обновляет bParentCanEditChange операцией &= с (SolveType != ESolveType::Preview)
3524 Возвращает bParentCanEditChange && !IsProcessing()
```

<a id="sym-482408"></a>

## UMetaHumanPerformance::UpdateCaptureDataConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3528 · function

```
void UMetaHumanPerformance::UpdateCaptureDataConfigName()
```

AST · строки 3528–3538

```
3530 Если (DefaultSolver)
3532   Вызывает DefaultSolver->GetConfigDisplayName(FootageCaptureData, CaptureDataConfig)
3534 Иначе
3536   Записывает в CaptureDataConfig значение TEXT("")
```

<a id="sym-482409"></a>

## UMetaHumanPerformance::OnCaptureDataInternalsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3540 · function

```
void UMetaHumanPerformance::OnCaptureDataInternalsChanged()
```

AST · строки 3540–3552

```
3542 Вызывает UpdateCaptureDataConfigName()
3545 Вызывает UFootageCaptureData::PopulateCameraNames(FootageCaptureData, Camera, CameraNames)
3547 Ветка препроцессора — #if WITH_EDITOR
3549   Объявляет — constexpr bool bResetRanges = false;
3550   Вызывает OnSourceDataChangedDelegate.Broadcast(FootageCaptureData, GetAudioForProcessing(), bResetRanges)
```

<a id="sym-482410"></a>

## UMetaHumanPerformance::HasDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3554 · function

```
bool UMetaHumanPerformance::HasDepthData() const
```

AST · строки 3554–3594

```
3556 Если (!IsValid(FootageCaptureData))
3558   Возвращает false
3561 Если (FootageCaptureData->DepthSequences.IsEmpty())
3563   Возвращает false
3566 Если (FootageCaptureData->CameraCalibrations.IsEmpty())
3568   Возвращает false
3571 Объявляет — const UCameraCalibration* CameraCalibration = FootageCaptureData->CameraCalibrations[0];
3573 Если (!IsValid(CameraCalibration))
3575   Возвращает false
3578 Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
3579 Объявляет — TArray<FCameraCalibration> Calibrations;
3581 Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoReconstructionPairs)
3583 Объявляет — FCameraCalibration* DepthCalibration = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Depth; });
3588 Если (!DepthCalibration)
3590   Возвращает false
3593 Возвращает true
```

<a id="sym-482411"></a>

## UMetaHumanPerformance::HasDepthData::__anonddaebffd0902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3584 · function

```
UMetaHumanPerformance::HasDepthData::__anonddaebffd0902(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 3584–3586

```
3583 Захват лямбды — []
3585 Возвращает InCalibration.CameraType == FCameraCalibration::Depth
```

<a id="sym-482412"></a>

## UMetaHumanPerformance::NeedsCalibrationForDepthGeneration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3596 · function

```
bool UMetaHumanPerformance::NeedsCalibrationForDepthGeneration() const
```

AST · строки 3596–3605

```
3599 Возвращает CanProcess() && InputType == EDataInputType::DepthFootage && IsValid(FootageCaptureData) && FootageCaptureData->DepthSequences.IsEmpty() && FootageCaptureData->ImageSequences.Num() >= 2 && !FootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::Calibrations)
```

<a id="sym-482413"></a>

## UMetaHumanPerformance::ShouldShowDepthParameters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3607 · function

```
bool UMetaHumanPerformance::ShouldShowDepthParameters() const
```

AST · строки 3607–3617

```
3609 Если (FootageCaptureData && FootageCaptureData->DepthSequences.IsEmpty() && FootageCaptureData->ImageSequences.Num() >= 2)
3613   Возвращает true
3616 Возвращает false
```

<a id="sym-482414"></a>

## UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3619 · function

```
bool UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled() const
```

AST · строки 3619–3672

```
3621 Если (bSkipDiagnostics)
3623   Возвращает true
3626 Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
3627 Объявляет — TArray<FCameraCalibration> Calibrations;
3628 Вызывает verify(IsValid(FootageCaptureData))
3630 Если (FootageCaptureData->CameraCalibrations.IsEmpty())
3632   Возвращает false
3635 Объявляет — const UCameraCalibration* CameraCalibration = FootageCaptureData->CameraCalibrations[0];
3637 Если (!IsValid(CameraCalibration))
3639   Возвращает false
3642 Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoReconstructionPairs)
3644 Объявляет — FCameraCalibration* DepthCalibration = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Depth; });
3649 Если (!DepthCalibration)
3651   Возвращает false
3654 Объявляет — const int32 RGBIndex = CameraCalibration->GetCalibrationIndexByName(Camera);
3656 Если (!Calibrations.IsValidIndex(RGBIndex))
3658   Возвращает false
3661 Вызывает verify(Calibrations.Num() >= 2)
3662 Объявляет — FVector RGBTranslation = CalcCameraLocation(Calibrations[RGBIndex].Transform);
3663 Объявляет — FVector DepthTranslation = CalcCameraLocation(DepthCalibration->Transform);
3664 Объявляет — FVector Diff = RGBTranslation - DepthTranslation;
3666 Если (Diff.Length() > 0.001)
3668   Возвращает false
3671 Возвращает true
```

<a id="sym-482415"></a>

## UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled::__anonddaebffd0a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3645 · function

```
UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled::__anonddaebffd0a02(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 3645–3647

```
3644 Захват лямбды — []
3646 Возвращает InCalibration.CameraType == FCameraCalibration::Depth
```

<a id="sym-482416"></a>

## UMetaHumanPerformance::GetExcludedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3674 · function

```
EFrameRangeType UMetaHumanPerformance::GetExcludedFrame(const int32 InFrameNumber) const
```

AST · строки 3674–3694

```
3676 Если (FFrameRange::ContainsFrame(InFrameNumber, UserExcludedFrames))
3678   Возвращает EFrameRangeType::UserExcluded
3680 Иначе
3680   Если (FFrameRange::ContainsFrame(InFrameNumber, ProcessingExcludedFrames))
3682     Возвращает EFrameRangeType::ProcessingExcluded
3684   Иначе
3684     Если (FFrameRange::ContainsFrame(InFrameNumber, RateMatchingExcludedFrames))
3686       Возвращает EFrameRangeType::RateMatchingExcluded
3688     Иначе
3688       Если (InputType != EDataInputType::Audio && FootageCaptureData && !FootageCaptureData->ImageSequences.IsEmpty() && FootageCaptureData->ImageSequences[0] && FFrameRange::ContainsFrame(InFrameNumber - GetMediaStartFrame().Value, FootageCaptureData->CaptureExcludedFrames))
3690         Возвращает EFrameRangeType::CaptureExcluded
3693 Возвращает EFrameRangeType::None
```

<a id="sym-482417"></a>

## UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3696 · function

```
FVector UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(USkeletalMeshComponent * InSkelMeshComponent,const FName & InBoneName)
```

AST с фрагментами · строки 3696–3723

```
3698 Объявляет — FVector BonePosition = FVector::ZeroVector;
3700 Объявляет — USkeletalMesh* SkelMesh = InSkelMeshComponent->GetSkeletalMeshAsset();
3701 Если (SkelMesh)
3703   Если (UDNA* DNAAsset = USkelMeshDNAUtils::GetMeshDNAAsset(SkelMesh))
3705     Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
3707   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3712   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FReferenceSkeleton
3713   Записывает в & RefSkel значение SkelMesh->GetRefSkeleton()
3714   Объявляет — int32 BoneIndex = RefSkel.FindBoneIndex(InBoneName);
3716   Если (BoneIndex != INDEX_NONE)
3718     Записывает в BonePosition значение FAnimationRuntime::GetComponentSpaceTransformRefPose(RefSkel, BoneIndex).GetLocation()
3722 Возвращает BonePosition
```

<a id="sym-482418"></a>

## UMetaHumanPerformance::EstimateFocalLength

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3725 · function

```
bool UMetaHumanPerformance::EstimateFocalLength(FString & OutErrorMessage)
```

AST · строки 3725–3807

```
3727 Записывает в bEstimateFocalLengthOK значение false
3728 Записывает в EstimateFocalLengthErrorMessage значение ""
3730 Объявляет — UE::MetaHuman::Pipeline::FPipeline Pipeline;
3732 Вызывает check(FootageCaptureData)
3733 Вызывает check(FootageCaptureData->ImageSequences.Num() != 0)
3734 Объявляет — const int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(Camera);
3735 Вызывает check(ViewIndex >= 0 && ViewIndex < FootageCaptureData->ImageSequences.Num())
3737 Объявляет — const UImgMediaSource* ImageSequence = FootageCaptureData->ImageSequences[ViewIndex];
3738 Вызывает check(ImageSequence)
3740 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FUEImageLoadNode> Color = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FUEImageLoadNode>("Color");
3741 Записывает в Color->bFailOnMissingFile значение true
3743 Объявляет — FString ColorFilePath;
3744 Объявляет — int32 ColorFrameOffset = 0;
3745 Объявляет — int32 ColorNumFrames = 0;
3747 Если (FTrackingPathUtils::GetTrackingFilePathAndInfo(ImageSequence, ColorFilePath, ColorFrameOffset, ColorNumFrames))
3749   Объявляет — const int32 FrameNumberOffset = ColorFrameOffset - MediaFrameRanges[ImageSequence].GetLowerBoundValue().Value;
3750   Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(FrameNumberOffset);
3751   Записывает в Color->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(ColorFilePath, MoveTemp(FrameNumberTransformer))
3753   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNeutralFrameNode> NeutralFrame = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FNeutralFrameNode>("Neutral Frame");
3754   Записывает в NeutralFrame->bIsNeutralFrame значение true
3756   Вызывает Pipeline.MakeConnection(Color, NeutralFrame)
3758   Записывает в RealtimeMonoSolver значение Pipeline.MakeNode<UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode>("RealtimeMonoSolver")
3759   Вызывает RealtimeMonoSolver->SetModels(MonocularAnimationPipelineModels)
3760   Объявляет — const bool bModelsLoaded = RealtimeMonoSolver->LoadModels();
3761   Если (!bModelsLoaded)
3763     Записывает в OutErrorMessage значение FString::Printf(TEXT("Failed to load monocular pipeline models"))
3764     Возвращает false
3766   Вызывает RealtimeMonoSolver->SetHeadStabilization(bHeadStabilization)
3768   Вызывает Pipeline.MakeConnection(NeutralFrame, RealtimeMonoSolver)
3770   Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameComplete;
3771   Объявляет — UE::MetaHuman::Pipeline::FProcessComplete OnProcessComplete;
3773   Вызывает OnFrameComplete.AddUObject(this, &UMetaHumanPerformance::EstimateFocalLengthFrameComplete)
3774   Вызывает OnProcessComplete.AddUObject(this, &UMetaHumanPerformance::EstimateFocalLengthProcessComplete)
3776   Объявляет — uint32 CurrentFrame = OnGetCurrentFrame().Execute().Value;
3778   Если (CurrentFrame >= StartFrameToProcess && CurrentFrame < EndFrameToProcess)
3780     Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParameters;
3781     Вызывает PipelineRunParameters.SetStartFrame(CurrentFrame)
3782     Вызывает PipelineRunParameters.SetEndFrame(CurrentFrame + 1)
3783     Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
3784     Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
3785     Вызывает PipelineRunParameters.SetMode(UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes)
3787     Вызывает Pipeline.Run(PipelineRunParameters)
3789   Иначе
3791     Записывает в EstimateFocalLengthErrorMessage значение "Current frame outside of range"
3794 Иначе
3796   Записывает в EstimateFocalLengthErrorMessage значение FString::Printf(TEXT("Failed to find image sequence in file path %s"), *ImageSequence->GetFullPath())
3799 Если (!bEstimateFocalLengthOK)
3801   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Can not estimate focal length - %ls", *EstimateFocalLengthErrorMessage)
3804 Записывает в OutErrorMessage значение EstimateFocalLengthErrorMessage
3806 Возвращает bEstimateFocalLengthOK
```

<a id="sym-482419"></a>

## UMetaHumanPerformance::EstimateFocalLengthFrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3809 · function

```
void UMetaHumanPerformance::EstimateFocalLengthFrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 3809–3822

```
3811 Объявляет — const FString FocalLengthPin = RealtimeMonoSolver->Name + ".Focal Length Out";
3812 Объявляет — const FString ConfidencePin = RealtimeMonoSolver->Name + ".Confidence Out";
3814 Если (InPipelineData->HasData<float>(FocalLengthPin) && InPipelineData->HasData<float>(ConfidencePin) && InPipelineData->GetData<float>(ConfidencePin) > 0.5)
3816   Записывает в FocalLength значение InPipelineData->GetData<float>(FocalLengthPin)
3818 Иначе
3820   Записывает в EstimateFocalLengthErrorMessage значение "No focal length found"
```

<a id="sym-482420"></a>

## UMetaHumanPerformance::EstimateFocalLengthProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3824 · function

```
void UMetaHumanPerformance::EstimateFocalLengthProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 3824–3837

```
3826 Если (EstimateFocalLengthErrorMessage.IsEmpty())
3828   Если (InPipelineData->GetExitStatus() == UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok)
3830     Записывает в bEstimateFocalLengthOK значение true
3832   Иначе
3834     Записывает в EstimateFocalLengthErrorMessage значение "Failed to run"
```

<a id="sym-482421"></a>

## UMetaHumanPerformance::AudioDrivenHeadPoseTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3839 · function

```
FTransform UMetaHumanPerformance::AudioDrivenHeadPoseTransform(const FTransform & InHeadBonePose) const
```

AST · строки 3839–3844

```
3841 Объявляет — FTransform RootBonePose = FMetaHumanHeadTransform::HeadToRoot(InHeadBonePose);
3842 Обновляет RootBonePose операцией *= с AudioDrivenAnimationViewportTransform
3843 Возвращает RootBonePose
```

<a id="sym-482422"></a>

## UMetaHumanPerformance::AudioDrivenHeadPoseTransformInverse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3846 · function

```
FTransform UMetaHumanPerformance::AudioDrivenHeadPoseTransformInverse(const FTransform & InRootBonePose) const
```

AST · строки 3846–3851

```
3848 Объявляет — FTransform RootBonePose = InRootBonePose* AudioDrivenAnimationViewportTransform.Inverse();
3849 Объявляет — FTransform HeadBonePose = FMetaHumanHeadTransform::RootToHead(RootBonePose);
3850 Возвращает HeadBonePose
```

<a id="sym-482423"></a>

## UMetaHumanPerformance::FootageCaptureDataViewLookupsAreValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3853 · function

```
bool UMetaHumanPerformance::FootageCaptureDataViewLookupsAreValid() const
```

AST · строки 3853–3930

```
3860 Если (!IsValid(FootageCaptureData))
3862   Объявляет — const UEnum* InputTypeEnum = StaticEnum<EDataInputType>();
3863   Вызывает check(InputTypeEnum)
3865   Объявляет — const FString ProcessingMode = InputTypeEnum->GetNameStringByValue(static_cast<int64>(InputType));
3867   Вызывает UE_LOGF( LogMetaHumanPerformance, Error, "Footage capture data is invalid (nullptr). We were expecting it to be valid for the %ls processing mode", *ProcessingMode )
3873   Возвращает false
3876 Объявляет — const int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(Camera);
3879 Если (!FootageCaptureData->ImageSequences.IsValidIndex(ViewIndex))
3881   Вызывает UE_LOGF( LogMetaHumanPerformance, Error, "Failed to find an image sequence for camera \"%ls\", please check that the camera names being used " "for the processing match those found in the footage capture data calibration", *Camera )
3888   Возвращает false
3891 Если (!IsValid(FootageCaptureData->ImageSequences[ViewIndex]))
3893   Вызывает UE_LOGF( LogMetaHumanPerformance, Error, "Found an image sequence for camera \"%ls\", but it was invalid (nullptr)", *Camera )
3899   Возвращает false
3902 Если (InputType == EDataInputType::DepthFootage)
3905   Если (!FootageCaptureData->DepthSequences.IsValidIndex(ViewIndex))
3907     Вызывает UE_LOGF( LogMetaHumanPerformance, Warning, "Failed to find a depth sequence for camera \"%ls\", please check that the camera names being used " "for the processing match those found in the footage capture data calibration", *Camera )
3914     Возвращает true
3917   Если (!IsValid(FootageCaptureData->DepthSequences[ViewIndex]))
3919     Вызывает UE_LOGF( LogMetaHumanPerformance, Error, "Found a depth sequence for camera \"%ls\", but it was invalid (nullptr)", *Camera )
3925     Возвращает false
3929 Возвращает true
```

<a id="sym-482424"></a>

## UMetaHumanPerformance::HasSolverHierarchicalDefinitionsPlusChinCompressConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformance.cpp, строка 3933 · function

```
bool UMetaHumanPerformance::HasSolverHierarchicalDefinitionsPlusChinCompressConfig() const
```

AST · строки 3933–3943

```
3935 Если (DefaultSolver)
3937   Возвращает DefaultSolver->GetSolverHierarchicalDefinitionsPlusChinCompressData(FootageCaptureData).Len() > 0
3939 Иначе
3941   Возвращает false
```

<a id="sym-482425"></a>

## UMetaHumanPerformanceEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditor.cpp, строка 9 · function

```
void UMetaHumanPerformanceEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

Передаёт управление InObjectsToEdit.Add с аргументами ObjectToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает InObjectsToEdit.Add(ObjectToEdit)
```

<a id="sym-482426"></a>

## UMetaHumanPerformanceEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditor.cpp, строка 14 · function

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanPerformanceEditor::CreateToolkit()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FMetaHumanPerformanceEditorToolkit>(this)
```

<a id="sym-482427"></a>

## UMetaHumanPerformanceEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditor.cpp, строка 19 · function

```
void UMetaHumanPerformanceEditor::SetObjectToEdit(UObject * InObject)
```

Выполняет присваивание ObjectToEdit из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в ObjectToEdit значение InObject
```

<a id="sym-482428"></a>

## UMetaHumanPerformanceEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditor.h, строка 21 · prototype

```
void UMetaHumanPerformanceEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0483.md#sym-482425)

<a id="sym-482429"></a>

## UMetaHumanPerformanceEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditor.h, строка 22 · prototype

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanPerformanceEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0483.md#sym-482426)

<a id="sym-482430"></a>

## UMetaHumanPerformanceEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditor.h, строка 24 · prototype

```
void UMetaHumanPerformanceEditor::SetObjectToEdit(UObject * InObjects)
```

[Разбор связанной реализации](symbols-0483.md#sym-482427)

<a id="sym-482431"></a>

## FMetaHumanPerformanceEditorToolkit::FMetaHumanPerformanceEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 85 · function

```
FMetaHumanPerformanceEditorToolkit::FMetaHumanPerformanceEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 85–160

```
86 Инициализирует — : FMetaHumanToolkitBase{ InOwningAssetEditor } , Performance{ nullptr }
90 Объявляет — UMetaHumanPerformanceEditor *PerformanceEditor = Cast<UMetaHumanPerformanceEditor>(InOwningAssetEditor);
91 Вызывает check(PerformanceEditor)
94 Вызывает FMetaHumanPerformanceCommands::Register()
96 Объявляет — TArray<UObject*> ObjectsToEdit;
97 Вызывает PerformanceEditor->GetObjectsToEdit(ObjectsToEdit)
98 Вызывает check(!ObjectsToEdit.IsEmpty() && ObjectsToEdit[0])
99 Записывает в Performance значение CastChecked<UMetaHumanPerformance>(ObjectsToEdit[0])
100 Вызывает check(Performance)
102 Записывает в DisplayContourData значение NewObject<UMetaHumanContourData>()
103 Записывает в CurveDataController значение MakeShared<FMetaHumanCurveDataController>(DisplayContourData, ECurveDisplayMode::Visualization)
106 Вызывает InitPerformerViewport()
111 Объявляет — FString LayoutString = TEXT("Standalone_MetaHumanPerformanceEditor_Layout_v1");
112 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName(LayoutString)) ->AddArea ( // Create a vertical area and spawn the toolbar FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( // Split the tab and pass the tab id to the tab spawner FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->AddTab(ImageReviewTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(ViewportTabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.4f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(PreviewSettingsTabId, ETabState::ClosedTab) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(ControlRigTabId, ETabState::OpenedTab) ) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->SetHideTabWell(true) ->AddTab(TimelineTabId, ETabState::OpenedTab) ) )
```

<a id="sym-482432"></a>

## FMetaHumanPerformanceEditorToolkit::~FMetaHumanPerformanceEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 162 · function

```
FMetaHumanPerformanceEditorToolkit::~FMetaHumanPerformanceEditorToolkit()
```

AST · строки 162–184

```
164 Вызывает DetailsView.Reset()
166 Если (Performance)
169   Вызывает Performance->CancelPipeline()
172 Если (TimelineSequencer)
174   Вызывает TimelineSequencer->Close()
177 Если (FootageComponent)
179   Перебор — for (UPrimitiveComponent* FootagePlaneComponent : FootageComponent->GetFootagePlaneComponents())
181     Вызывает PreviewScene->RemoveComponent(FootagePlaneComponent)
```

<a id="sym-482433"></a>

## FMetaHumanPerformanceEditorToolkit::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 186 · function

```
void FMetaHumanPerformanceEditorToolkit::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 186–231

```
188 Если (FProperty* Property = InPropertyChangedEvent.Property)
194   Объявляет — const FName PropertyName = *Property->GetName();
195   Объявляет — FName MemberPropertyName;
197   Если (InPropertyChangedEvent.MemberProperty)
199     Записывает в MemberPropertyName значение *InPropertyChangedEvent.MemberProperty->GetName()
202   Объявляет — bool bSkipUpdate = false;
204   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, VisualizationObject)
205   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bShowSkeleton)
206   Обновляет bSkipUpdate операцией |= с MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, SkeletonOffset)
207   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, SkeletonColor)
208   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, StartFrameToProcess)
209   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, EndFrameToProcess)
210   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bRealtimeAudio)
211   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, ControlRigAssetReference)
212   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, DefaultSolver)
213   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bAutoChooseHeadMovementReferenceFrame)
214   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, HeadMovementReferenceFrame)
215   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bNeutralPoseCalibrationEnabled)
216   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, NeutralPoseCalibrationFrame)
217   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, NeutralPoseCalibrationAlpha)
218   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, NeutralPoseCalibrationCurves)
219   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, UserExcludedFrames)
220   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, bBodyTracking)
221   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, MinDistance)
222   Обновляет bSkipUpdate операцией |= с PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, MaxDistance)
224   Если (bSkipUpdate)
226     Завершает вызов без значения
230 Вызывает FMetaHumanToolkitBase::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-482434"></a>

## FMetaHumanPerformanceEditorToolkit::GetToolkitFName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 233 · function

```
FName FMetaHumanPerformanceEditorToolkit::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "MetaHumanPerformanceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает TEXT("MetaHumanPerformanceEditor")
```

<a id="sym-482435"></a>

## FMetaHumanPerformanceEditorToolkit::GetBaseToolkitName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 238 · function

```
FText FMetaHumanPerformanceEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "BaseToolkitName", "Performance Editor Toolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает LOCTEXT("BaseToolkitName", "Performance Editor Toolkit")
```

<a id="sym-482436"></a>

## FMetaHumanPerformanceEditorToolkit::GetToolkitToolTipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 243 · function

```
FText FMetaHumanPerformanceEditorToolkit::GetToolkitToolTipText() const
```

AST · строки 243–247

```
245 Объявляет — FText AssetName = FText::FromString(Performance->GetName());
246 Возвращает FText::Format(LOCTEXT("PerformanceToolkitToolTipTextExtended", "Asset: {0} (Performance)"), AssetName)
```

<a id="sym-482437"></a>

## FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabPrefix

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 249 · function

```
FString FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 249–252

```
251 Возвращает LOCTEXT("WorldCentricTabPrefix", "MetaHuman").ToString()
```

<a id="sym-482438"></a>

## FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabColorScale

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 254 · function

```
FLinearColor FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 254–257

```
256 Возвращает FColor::White
```

<a id="sym-482439"></a>

## FMetaHumanPerformanceEditorToolkit::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 259 · function

```
void FMetaHumanPerformanceEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 259–283

```
262 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu", "Performance Editor"))
265 Вызывает FMetaHumanToolkitBase::RegisterTabSpawners(InTabManager)
274 Вызывает InTabManager->RegisterTabSpawner(ImageReviewTabId, FOnSpawnTab::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab)) .SetDisplayName(LOCTEXT("ImageReviewTab", "Image Review")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Tabs.ImageReview")))
279 Вызывает InTabManager->RegisterTabSpawner(ControlRigTabId, FOnSpawnTab::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::SpawnControlRigTab)) .SetDisplayName(LOCTEXT("ControlRigTab", "Control Rig")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Tabs.ControlRig")))
```

<a id="sym-482440"></a>

## FMetaHumanPerformanceEditorToolkit::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 285 · function

```
void FMetaHumanPerformanceEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 285–292

```
288 Вызывает FMetaHumanToolkitBase::UnregisterTabSpawners(InTabManager)
291 Вызывает InTabManager->UnregisterTabSpawner(ImageReviewTabId)
```

<a id="sym-482441"></a>

## FMetaHumanPerformanceEditorToolkit::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 294 · function

```
void FMetaHumanPerformanceEditorToolkit::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 294–312

```
296 Вызывает FMetaHumanToolkitBase::AddReferencedObjects(InCollector)
298 Если (RecordControlRigFace != nullptr)
300   Вызывает InCollector.AddReferencedObject(RecordControlRigFace)
303 Если (RecordControlRigBody != nullptr)
305   Вызывает InCollector.AddReferencedObject(RecordControlRigBody)
308 Если (DisplayContourData != nullptr)
310   Вызывает InCollector.AddReferencedObject(DisplayContourData)
```

<a id="sym-482442"></a>

## FMetaHumanPerformanceEditorToolkit::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 314 · function

```
FString FMetaHumanPerformanceEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetaHumanPerformanceEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает TEXT("FMetaHumanPerformanceEditorToolkit")
```

<a id="sym-482443"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameFace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 319 · function

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameFace() const
```

Возвращает результат TEXT с аргументами "Face". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает TEXT("Face")
```

<a id="sym-482444"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameEffectiveBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 324 · function

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameEffectiveBody() const
```

Возвращает результат TEXT с аргументами "Driver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает TEXT("Driver")
```

<a id="sym-482445"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameRealBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 329 · function

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameRealBody() const
```

Возвращает результат TEXT с аргументами "Body". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает TEXT("Body")
```

<a id="sym-482446"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameActor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 334 · function

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameActor() const
```

AST · строки 334–337

```
336 Возвращает Performance->GetName() + TEXT(" Actor")
```

<a id="sym-482447"></a>

## FMetaHumanPerformanceEditorToolkit::UpdateVisualizationObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 339 · function

```
void FMetaHumanPerformanceEditorToolkit::UpdateVisualizationObject(UObject * InVisualizeObject)
```

AST с фрагментами · строки 339–482

```
341 Если (VisualizationObjectComponent)
343   Вызывает PreviewActor->RemoveInstanceComponent(VisualizationObjectComponent)
344   Вызывает VisualizationObjectComponent->DestroyComponent()
345   Записывает в VisualizationObjectComponent значение nullptr
348 Если (!InVisualizeObject && Performance->Identity)
350   Если (UMetaHumanIdentityFace* Face = Performance->Identity->FindPartOfClass<UMetaHumanIdentityFace>())
352     Если (Face->RigComponent)
354       Записывает в InVisualizeObject значение Face->RigComponent->GetSkeletalMeshAsset()
359 Если (!InVisualizeObject)
361   Завершает вызов без значения
364 Если (InVisualizeObject->IsA(USkeletalMesh::StaticClass()))
366   Объявляет — USkeletalMeshComponent* FaceSkeletalMeshComponent = NewObject<USkeletalMeshComponent>(PreviewActor, *GetPossessableNameFace());
367   Записывает в VisualizationObjectComponent значение FaceSkeletalMeshComponent
369   Вызывает PreviewActor->AddInstanceComponent(VisualizationObjectComponent)
370   Вызывает VisualizationObjectComponent->AttachToComponent(PreviewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
371   Вызывает VisualizationObjectComponent->RegisterComponent()
373   Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(InVisualizeObject);
374   Вызывает FaceSkeletalMeshComponent->SetSkeletalMesh(Mesh)
376   Объявляет — FPropertyChangedEvent SkelMeshChangedEvent(USkeletalMeshComponent::StaticClass()->FindPropertyByName(TEXT("SkeletalMeshAsset")));
377   Вызывает FaceSkeletalMeshComponent->PostEditChangeProperty(SkelMeshChangedEvent)
379   Если (Mesh)
381     Если (Mesh->GetPostProcessAnimBlueprint() == nullptr)
389       Объявляет — TArray<FAssetData> AnimBPData;
390       Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(TEXT("/" UE_PLUGIN_NAME "/IdentityTemplate/Face_PostProcess_AnimBP"), AnimBPData)
391       Если (!AnimBPData.IsEmpty())
393         Объявляет — const FAssetData& AnimBPAsset = AnimBPData[0];
394         Если (AnimBPAsset.IsValid())
396           Если (AnimBPAsset.IsInstanceOf(UAnimBlueprint::StaticClass()))
399             Объявляет — UAnimBlueprint* LoadedAnimBP = Cast<UAnimBlueprint>(AnimBPAsset.GetAsset());
400             Вызывает FaceSkeletalMeshComponent->SetOverridePostProcessAnimBP(LoadedAnimBP->GetAnimBlueprintGeneratedClass())
402           Иначе
402             Если (AnimBPAsset.IsInstanceOf(UAnimBlueprintGeneratedClass::StaticClass()))
405               Объявляет — UAnimBlueprintGeneratedClass* LoadedAnimBP = Cast<UAnimBlueprintGeneratedClass>(AnimBPAsset.GetAsset());
406               Вызывает FaceSkeletalMeshComponent->SetOverridePostProcessAnimBP(LoadedAnimBP)
411     Иначе
414       Вызывает FaceSkeletalMeshComponent->SetOverridePostProcessAnimBP(nullptr)
418     Объявляет — const TArray<FSkeletalMaterial>& Materials = Mesh->GetMaterials();
419     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Materials.Num(); ++MaterialIndex)
421       Вызывает FaceSkeletalMeshComponent->SetMaterial(MaterialIndex, Materials[MaterialIndex].MaterialInterface)
423     Вызывает FaceSkeletalMeshComponent->MarkRenderStateDirty()
426 Иначе
426   Если (InVisualizeObject->IsA(UBlueprint::StaticClass()))
428     Если (Performance->bBodyTracking && BodyDriverActor && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
430       Объявляет — UChildActorComponent* BlueprintComponent = NewObject<UChildActorComponent>(PreviewActor, TEXT("Blueprint"));
431       Записывает в VisualizationObjectComponent значение BlueprintComponent
433       Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(InVisualizeObject);
434       Объявляет — UClass* BlueprintClass = Blueprint->GeneratedClass;
435       Вызывает BlueprintComponent->SetChildActorClass(BlueprintClass)
437       Вызывает PreviewActor->AddInstanceComponent(VisualizationObjectComponent)
438       Вызывает VisualizationObjectComponent->AttachToComponent(PreviewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
439       Вызывает VisualizationObjectComponent->RegisterComponent()
441       Объявляет — AActor* BlueprintActor = BlueprintComponent->GetChildActor();
442       Вызывает check(BlueprintActor)
444       Объявляет — USkeletalMeshComponent* Driver = NewObject<USkeletalMeshComponent>(BlueprintActor, *GetPossessableNameEffectiveBody());
445       Вызывает BlueprintActor->AddInstanceComponent(Driver)
446       Вызывает Driver->AttachToComponent(BlueprintActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
447       Вызывает Driver->RegisterComponent()
449       Вызывает Driver->SetSkeletalMesh(BodyDriverActor->BodyDriverSkeletalMesh)
451       Вызывает BodyDriverActor->SetBodyDriverSkeletalMeshComponent(Driver)
453       Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
455       Объявляет — UIKRetargeter* Retargeter = LoadObject<UIKRetargeter>(BlueprintActor, BodyTracker.GetMetaHumanRetargeterAssetPath());
457       Объявляет — URetargetComponent* RetargetComponent = NewObject<URetargetComponent>(BlueprintActor, "Retarget");
458       Вызывает BlueprintActor->AddInstanceComponent(RetargetComponent)
459       Вызывает RetargetComponent->RegisterComponent()
461       Вызывает RetargetComponent->SetForceOtherMeshesToFollowControlledMesh(true)
462       Вызывает RetargetComponent->SetRetargetAsset(Retargeter)
464       Объявляет — TArray<USceneComponent*> BPComps;
465       Вызывает BlueprintActor->GetRootComponent()->GetChildrenComponents(true, BPComps)
467       Вызывает RetargetComponent->SetSourcePerformerMesh(Driver)
469       Перебор — for (USceneComponent* BPComp : BPComps)
471         Если (BPComp->GetName() == GetPossessableNameRealBody())
473           Вызывает RetargetComponent->SetControlledMesh(Cast<USkeletalMeshComponent>(BPComp))
478   Иначе
480     Вызывает check(false)
```

<a id="sym-482448"></a>

## FMetaHumanPerformanceEditorToolkit::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 484 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleUndoOrRedoTransaction(const FTransaction * InTransaction)
```

AST · строки 484–544

```
486 Вызывает UpdateVisualizationObject(Performance->VisualizationObject)
489 Вызывает RebindSequencerPossessableObjects()
492 Объявляет — bool bDataInputTypeChanged = HasPropertyChanged(InTransaction, GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, InputType));
493 Объявляет — bool bFootageCaptureDataChanged = HasPropertyChanged(InTransaction, GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, FootageCaptureData));
494 Объявляет — bool bAudioChanged = HasPropertyChanged(InTransaction, GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, Audio));
495 Объявляет — bool bCameraChanged = HasPropertyChanged(InTransaction, GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, Camera));
496 Объявляет — bool bTimecodeAlignmentChanged = HasPropertyChanged(InTransaction, GET_MEMBER_NAME_CHECKED(UMetaHumanPerformance, TimecodeAlignment));
498 Если (bDataInputTypeChanged || bFootageCaptureDataChanged || bAudioChanged || bCameraChanged || bTimecodeAlignmentChanged)
500   Вызывает HandleSourceDataChanged(Performance->FootageCaptureData, Performance->GetAudioForProcessing(), false)
502   Если (bDataInputTypeChanged || bFootageCaptureDataChanged || bAudioChanged || bTimecodeAlignmentChanged)
504     Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
505     Вызывает check(MovieScene)
507     Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
508     Объявляет — TRange<FFrameNumber> ProcessingFrameRange(0, 0);
510     Если (Performance->InputType == EDataInputType::Audio)
512       Объявляет — TObjectPtr<class USoundWave> AudioForProcessing = Performance->GetAudioForProcessing();
513       Если (AudioForProcessing)
515         Записывает в ProcessingFrameRange значение UFootageCaptureData::GetAudioFrameRange(TickRate, Performance->TimecodeAlignment, AudioForProcessing, Performance->GetAudioMediaTimecode(), Performance->GetAudioMediaTimecodeRate())
517       Иначе
519         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "InputType is Audio but no audio asset is assigned - unable to calculate processing frame range")
522     Иначе
522       Если (Performance->FootageCaptureData)
524         Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges;
525         Объявляет — TRange<FFrameNumber> MaxFrameRange;
527         Вызывает Performance->FootageCaptureData->GetFrameRanges(TickRate, Performance->TimecodeAlignment, true, MediaFrameRanges, ProcessingFrameRange, MaxFrameRange)
530     Вызывает TimelineSequencer->SetGlobalTime(ProcessingFrameRange.GetLowerBoundValue())
533   Вызывает GetMetaHumanPerformerViewportClient()->UpdateABVisibility()
537 Вызывает HandleHeadMovementModeChanged(Performance->HeadMovementMode)
540 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
541 Объявляет — const FFrameTime CurrentGlobalTime = TimelineSequencer->GetGlobalTime().ConvertTo(MovieScene->GetTickResolution());
542 Вызывает TimelineSequencer->SetGlobalTime(CurrentGlobalTime + 1)
543 Вызывает TimelineSequencer->SetGlobalTime(CurrentGlobalTime)
```

<a id="sym-482449"></a>

## FMetaHumanPerformanceEditorToolkit::HasPropertyChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 546 · function

```
bool FMetaHumanPerformanceEditorToolkit::HasPropertyChanged(const FTransaction * InTransaction,const FName & InPropertyName) const
```

AST · строки 546–579

```
548 Объявляет — const FTransactionDiff Diff = InTransaction->GenerateDiff();
550 Объявляет — TArray<UObject*> AffectedObjects;
551 Вызывает InTransaction->GetTransactionObjects(AffectedObjects)
553 Перебор — for (const TPair<FName, TSharedPtr<FTransactionObjectEvent>>& DiffMapPair : Diff.DiffMap)
555   Объявляет — const FString ObjectName = DiffMapPair.Key.ToString();
556   Объявляет — const TSharedPtr<FTransactionObjectEvent>& TransactionObjectEvent = DiffMapPair.Value;
558   Если (TransactionObjectEvent->HasPropertyChanges())
560     Объявляет — const int32 ObjectIndex = AffectedObjects.IndexOfByPredicate([this](const UObject* InObject) { return InObject != nullptr && Performance; });
565     Если (ObjectIndex != INDEX_NONE)
567       Перебор — for (const FName& PropertyNameThatChanged : TransactionObjectEvent->GetChangedProperties())
569         Если (InPropertyName == PropertyNameThatChanged)
571           Возвращает true
578 Возвращает false
```

<a id="sym-482450"></a>

## FMetaHumanPerformanceEditorToolkit::HasPropertyChanged::__anon66de6d0a0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 561 · function

```
FMetaHumanPerformanceEditorToolkit::HasPropertyChanged::__anon66de6d0a0102(const UObject* InObject)
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — [this]
562 Возвращает InObject != nullptr && Performance
```

<a id="sym-482451"></a>

## FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 581 · function

```
void FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects()
```

AST · строки 581–638

```
583 Вызывает check(Sequence)
585 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
586 Вызывает check(MovieScene)
589 Объявляет — const FString ActorPossessableName = GetPossessableNameActor();
590 Объявляет — FMovieScenePossessable* ActorPossessable = MovieScene->FindPossessable([ActorPossessableName](const FMovieScenePossessable& Possessable) { return Possessable.GetName() == ActorPossessableName; });
595 Если (ActorPossessable)
597   Записывает в PerformerActorBindingId значение ActorPossessable->GetGuid()
598   Вызывает Sequence->BindPossessableObject(PerformerActorBindingId, *PreviewActor, PreviewActor)
600 Иначе
602   Вызывает PerformerActorBindingId.Invalidate()
606 Объявляет — const FString PossessableNameFace = GetPossessableNameFace();
607 Объявляет — FMovieScenePossessable* FaceComponentPossessable = MovieScene->FindPossessable([PossessableNameFace](const FMovieScenePossessable& Possessable) { return Possessable.GetName() == PossessableNameFace; });
612 Если (FaceComponentPossessable && GetFaceSkeletalMeshComponent())
614   Записывает в PerformerFaceBindingId значение FaceComponentPossessable->GetGuid()
615   Вызывает Sequence->BindPossessableObject(PerformerFaceBindingId, *GetFaceSkeletalMeshComponent(), PreviewActor)
617 Иначе
619   Вызывает PerformerFaceBindingId.Invalidate()
623 Объявляет — const FString PossessableNameBody = GetPossessableNameRealBody();
624 Объявляет — FMovieScenePossessable* BodyComponentPossessable = MovieScene->FindPossessable([PossessableNameBody](const FMovieScenePossessable& Possessable) { return Possessable.GetName() == PossessableNameBody; });
629 Если (BodyComponentPossessable && GetBodySkeletalMeshComponent())
631   Записывает в PerformerBodyBindingId значение BodyComponentPossessable->GetGuid()
632   Вызывает Sequence->BindPossessableObject(PerformerBodyBindingId, *GetBodySkeletalMeshComponent(), PreviewActor)
634 Иначе
636   Вызывает PerformerBodyBindingId.Invalidate()
```

<a id="sym-482452"></a>

## FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects::__anon66de6d0a0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 591 · function

```
FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects::__anon66de6d0a0202(const FMovieScenePossessable& Possessable)
```

Лямбда AST · строки 591–593

```
590 Захват лямбды — [ActorPossessableName]
592 Возвращает Possessable.GetName() == ActorPossessableName
```

<a id="sym-482453"></a>

## FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects::__anon66de6d0a0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 608 · function

```
FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects::__anon66de6d0a0302(const FMovieScenePossessable& Possessable)
```

Лямбда AST · строки 608–610

```
607 Захват лямбды — [PossessableNameFace]
609 Возвращает Possessable.GetName() == PossessableNameFace
```

<a id="sym-482454"></a>

## FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects::__anon66de6d0a0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 625 · function

```
FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects::__anon66de6d0a0402(const FMovieScenePossessable& Possessable)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [PossessableNameBody]
626 Возвращает Possessable.GetName() == PossessableNameBody
```

<a id="sym-482455"></a>

## FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 640 · function

```
TSharedRef<SDockTab> FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab(const FSpawnTabArgs & InArgs)
```

AST · строки 640–673

```
642 Объявляет — const FEditorViewportCommands& Commands = FEditorViewportCommands::Get();
643 Объявляет — TSharedPtr<FUICommandList> ImageReviewCommandList = MakeShared<FUICommandList>();
644 Вызывает ImageReviewCommandList->MapAction(Commands.FocusViewportToSelection, FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleImageReviewFocus))
647 Вызывает check(InArgs.GetTabId() == ImageReviewTabId)
648 Записывает в ImageViewer значение SNew(SMetaHumanOverlayWidget<SMetaHumanImageViewer>) .CommandList(ImageReviewCommandList)
650 Вызывает ImageViewer->SetImage(&ImageViewerBrush)
651 Вызывает ImageViewer->SetNonConstBrush(&ImageViewerBrush)
652 Вызывает ImageViewerBrush.SetUVRegion(FBox2f{ FVector2f{ 0.0f, 0.0f }, FVector2f{ 1.0f, 1.0f } })
654 Вызывает ImageViewer->OnViewChanged.AddLambda([this](FBox2f InUV) { ImageViewerBrush.SetUVRegion(InUV); })
659 Вызывает HandleSequencerGlobalTimeChanged()
661 Возвращает SNew(SDockTab) .Label(LOCTEXT("ImageReviewTabTitle", "Image Review")) .ToolTipText(LOCTEXT("ImageReviewTabTooltip", "Use this to review the original footage")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ ImageViewer.ToSharedRef() ] ]
```

<a id="sym-482456"></a>

## FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab::__anon66de6d0a0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 655 · function

```
FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab::__anon66de6d0a0502(FBox2f InUV)
```

Лямбда AST · строки 655–657

```
654 Захват лямбды — [this]
656 Вызывает ImageViewerBrush.SetUVRegion(InUV)
```

<a id="sym-482457"></a>

## FMetaHumanPerformanceEditorToolkit::SpawnControlRigTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 675 · function

```
TSharedRef<SDockTab> FMetaHumanPerformanceEditorToolkit::SpawnControlRigTab(const FSpawnTabArgs & InArgs)
```

AST · строки 675–687

```
677 Вызывает check(InArgs.GetTabId() == ControlRigTabId)
679 Объявляет — TSharedRef<SDockTab> ControlRigTab = SNew(SDockTab) .Label(LOCTEXT("ControlRigTabTitle", "Control Rig")) .ToolTipText(LOCTEXT("ControlRigTabTooltip", "Use this to review how the solved animation behaves on the Control Rig.")) .TabColorScale(GetTabColorScale());
684 Вызывает ControlRigManager.InitializeControlRigTabContents(ControlRigTab)
686 Возвращает ControlRigTab
```

<a id="sym-482458"></a>

## FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 689 · function

```
void FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor()
```

AST · строки 689–759

```
691 Вызывает FMetaHumanToolkitBase::PostInitAssetEditor()
693 Вызывает Performance->OnDataInputTypeChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleDataInputTypeChanged)
694 Вызывает Performance->OnSourceDataChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleSourceDataChanged)
695 Вызывает Performance->OnIdentityChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleIdentityChanged)
696 Вызывает Performance->OnVisualizeObjectChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged)
697 Вызывает Performance->OnSkeletonParamsChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleSkeletonParamsChanged)
698 Вызывает Performance->OnControlRigAssetReferenceChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleControlRigAssetReferenceChanged)
699 Вызывает Performance->OnHeadMovementModeChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleHeadMovementModeChanged)
700 Вызывает Performance->OnHeadMovementReferenceFrameChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleHeadMovementReferenceFrameChanged)
701 Вызывает Performance->OnNeutralPoseCalibrationChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleNeutralPoseCalibrationChanged)
702 Вызывает Performance->OnFrameRangeChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleFrameRangeChanged)
703 Вызывает Performance->OnRealtimeAudioChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleRealtimeAudioChanged)
704 Вызывает Performance->OnFrameProcessed().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleFrameProcessed)
705 Вызывает Performance->OnProcessingFinished().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleProcessingFinished)
706 Вызывает Performance->OnStageProcessingFinished().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleStageProcessingFinished)
707 Вызывает Performance->OnExcludedFramesChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleSequencerGlobalTimeChanged)
708 Вызывает Performance->OnGetCurrentFrame().BindSP(this, &FMetaHumanPerformanceEditorToolkit::GetCurrentFrameNumber)
709 Вызывает Performance->OnBodyTrackerModeChanged().AddSP(this, &FMetaHumanPerformanceEditorToolkit::HandleBodyTrackerModeChanged)
710 Вызывает Performance->OnGetHeadMesh().BindSP(this, &FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMesh)
712 Вызывает Sequence->GetExcludedFrameInfo.BindSP(this, &FMetaHumanPerformanceEditorToolkit::GetExcludedFrameInfo)
719 Объявляет — struct FScopedTransactionDiscard { FScopedTransactionDiscard() : Trans(FScopedTransaction(FText::GetEmpty())) { } ~FScopedTransactionDiscard() { Trans.Cancel(); } FScopedTransaction Trans; } TransactionDiscard;
734 Вызывает HandleSourceDataChanged(Performance->FootageCaptureData, Performance->GetAudioForProcessing(), true)
735 Вызывает HandleFrameRangeChanged(Performance->StartFrameToProcess, Performance->EndFrameToProcess)
737 Объявляет — EMetaHumanBodyTrackerMode BodyTrackerMode = Performance->bBodyTracking ? EMetaHumanBodyTrackerMode::Offline : EMetaHumanBodyTrackerMode::None;
738 Вызывает HandleBodyTrackerModeChanged(BodyTrackerMode)
739 Вызывает HandleVisualizeObjectChanged(Performance->VisualizationObject)
740 Вызывает HandleSequencerGlobalTimeChanged()
742 Вызывает ExtendToolBar()
743 Вызывает ExtendMenu()
746 Вызывает GetMetaHumanPerformerViewportClient()->SetEditCurvesAndPointsEnabled(false)
749 Вызывает GetMetaHumanPerformerViewportClient()->UpdateABVisibility()
752 Вызывает GetMetaHumanPerformerViewportClient()->SetCurveDataController(CurveDataController)
755 Вызывает TimelineSequencer->SetGlobalTime(Performance->ViewportSettings->CurrentFrameTime)
758 Записывает в bIsToolkitInitializing значение false
```

<a id="sym-482459"></a>

## FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor::FScopedTransactionDiscard::FScopedTransactionDiscard

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 721 · function

```
FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor::FScopedTransactionDiscard::FScopedTransactionDiscard()
```

AST · строки 721–724

```
722 Инициализирует — : Trans(FScopedTransaction(FText::GetEmpty()))
723 Пустое тело функции.
```

<a id="sym-482460"></a>

## FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor::FScopedTransactionDiscard::~FScopedTransactionDiscard

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 726 · function

```
FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor::FScopedTransactionDiscard::~FScopedTransactionDiscard()
```

Передаёт управление Trans.Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 726–729

```
728 Вызывает Trans.Cancel()
```

<a id="sym-482461"></a>

## FMetaHumanPerformanceEditorToolkit::InitPerformerViewport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 761 · function

```
void FMetaHumanPerformanceEditorToolkit::InitPerformerViewport()
```

AST · строки 761–769

```
763 Вызывает check(PreviewActor)
765 Записывает в ControlRigComponent значение NewObject<UMetaHumanPerformanceControlRigComponent>(PreviewActor, TEXT("Face Control Rig"))
766 Вызывает PreviewActor->AddInstanceComponent(ControlRigComponent)
767 Вызывает ControlRigComponent->AttachToComponent(PreviewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
768 Вызывает ControlRigComponent->RegisterComponent()
```

<a id="sym-482462"></a>

## FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 771 · function

```
TSharedPtr<FEditorViewportClient> FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient() const
```

AST · строки 771–806

```
773 Объявляет — TSharedRef<FMetaHumanPerformanceViewportClient> PerformanceViewportClient = MakeShared<FMetaHumanPerformanceViewportClient>(PreviewScene.Get(), Performance);
776 Вызывает PerformanceViewportClient->SetRigComponent(TAttribute<USkeletalMeshComponent*>::CreateLambda([this] { // The mesh return from this function goes into some quite complex logic for the A/B split // window to, amongst other things, set its visibility to different scene capture components. // These operations are introducing rendering artifacts when applied to a MetaHuman visualization // object used in body tracking. When body tracking is enabled A/B is not really relevant, although // its not disabled. Returning nothing prevents artefacts and does no harm since BPs are not // part of A/B split anyway. if (Performance->bBodyTracking) { USkeletalMeshComponent* NullSkeletalMeshComponent = nullptr; return NullSkeletalMeshComponent; } else { return GetFaceSkeletalMeshComponent(); } }))
795 Вызывает PerformanceViewportClient->SetFootageComponent(TAttribute<UMetaHumanFootageComponent*>::CreateLambda([this] { return FootageComponent; }))
800 Вызывает PerformanceViewportClient->SetControlRigComponent(TAttribute<UMetaHumanPerformanceControlRigComponent*>::CreateLambda([this] { return ControlRigComponent; }))
805 Возвращает PerformanceViewportClient
```

<a id="sym-482463"></a>

## FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient::__anon66de6d0a0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 777 · function

```
FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient::__anon66de6d0a0602
```

Лямбда AST · строки 777–793

```
776 Захват лямбды — [this]
784 Если (Performance->bBodyTracking)
786   Объявляет — USkeletalMeshComponent* NullSkeletalMeshComponent = nullptr;
787   Возвращает NullSkeletalMeshComponent
789 Иначе
791   Возвращает GetFaceSkeletalMeshComponent()
```

<a id="sym-482464"></a>

## FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient::__anon66de6d0a0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 796 · function

```
FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient::__anon66de6d0a0702
```

Лямбда AST · строки 796–798

```
795 Захват лямбды — [this]
797 Возвращает FootageComponent
```

<a id="sym-482465"></a>

## FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient::__anon66de6d0a0802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 801 · function

```
FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient::__anon66de6d0a0802
```

Лямбда AST · строки 801–803

```
800 Захват лямбды — [this]
802 Возвращает ControlRigComponent
```

<a id="sym-482466"></a>

## FMetaHumanPerformanceEditorToolkit::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 808 · function

```
void FMetaHumanPerformanceEditorToolkit::BindCommands()
```

AST · строки 808–858

```
810 Вызывает FMetaHumanToolkitBase::BindCommands()
812 Объявляет — const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get();
814 Вызывает ToolkitCommands->MapAction(Commands.StartProcessingShot, FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleProcessButtonClicked), FCanExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::CanProcess))
817 Вызывает ToolkitCommands->MapAction(Commands.CancelProcessingShot, FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleCancelButtonClicked), FCanExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::CanCancel))
820 Вызывает ToolkitCommands->MapAction(Commands.ExportAnimation, FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleExportAnimationClicked), FCanExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::CanExportAnimation))
823 Вызывает ToolkitCommands->MapAction(Commands.ExportLevelSequence, FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleExportLevelSequenceClicked), FCanExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::CanExportLevelSequence))
827 Вызывает ABCommandList.MapAction(Commands.ToggleRig, GetMetaHumanPerformerViewportClient(), &FMetaHumanPerformanceViewportClient::ToggleRigVisibility, &FMetaHumanPerformanceViewportClient::CanExecuteAction, &FMetaHumanPerformanceViewportClient::IsRigVisible)
833 Вызывает ABCommandList.MapAction(Commands.ToggleFootage, GetMetaHumanPerformerViewportClient(), &FMetaHumanPerformanceViewportClient::ToggleFootageVisibility, &FMetaHumanPerformanceViewportClient::CanExecuteAction, &FMetaHumanPerformanceViewportClient::IsFootageVisible)
839 Вызывает ABCommandList.MapAction(Commands.ToggleControlRigDisplay, GetMetaHumanPerformerViewportClient(), &FMetaHumanPerformanceViewportClient::ToggleControlRigVisibility, &FMetaHumanPerformanceViewportClient::CanExecuteAction, &FMetaHumanPerformanceViewportClient::IsControlRigVisible)
845 Вызывает check(Commands.ViewSetupStore.Num() == Commands.ViewSetupRestore.Num())
847 Цикл — for (int32 ViewSetupSlot = 0; ViewSetupSlot < Commands.ViewSetupStore.Num(); ++ViewSetupSlot)
849   Вызывает ToolkitCommands->MapAction(Commands.ViewSetupStore[ViewSetupSlot], FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked, ViewSetupSlot, true))
852   Вызывает ToolkitCommands->MapAction(Commands.ViewSetupRestore[ViewSetupSlot], FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked, ViewSetupSlot, false))
856 Вызывает ToolkitCommands->MapAction(Commands.ToggleShowFramesAsTheyAreProcessed, FExecuteAction::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::HandleShowFramesAsTheyAreProcessed))
```

<a id="sym-482467"></a>

## FMetaHumanPerformanceEditorToolkit::GetMetaHumanPerformerViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 860 · function

```
TSharedRef<FMetaHumanPerformanceViewportClient> FMetaHumanPerformanceEditorToolkit::GetMetaHumanPerformerViewportClient() const
```

AST · строки 860–863

```
862 Возвращает StaticCastSharedPtr<FMetaHumanPerformanceViewportClient>(ViewportClient).ToSharedRef()
```

<a id="sym-482468"></a>

## FMetaHumanPerformanceEditorToolkit::ExtendToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 865 · function

```
void FMetaHumanPerformanceEditorToolkit::ExtendToolBar()
```

AST · строки 865–921

```
867 Объявляет — const FName MainToolbarMenuName = GetToolMenuToolbarName();
868 Объявляет — const FName SectionName = UToolMenus::JoinMenuPaths(MainToolbarMenuName, TEXT("DynamicToolbarSection"));
870 Если (UToolMenu* ToolBarMenu = UToolMenus::Get()->ExtendMenu(MainToolbarMenuName))
874   Если (!ToolBarMenu->FindSection(SectionName))
876     Вызывает ToolBarMenu->AddDynamicSection(SectionName, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get(); UMetaHumanPerformanceEditorContext* Context = InMenu->FindContext<UMetaHumanPerformanceEditorContext>(); if (Context && Context->MetaHumanPerformanceEditorToolkit.IsValid()) { FMetaHumanPerformanceEditorToolkit* MetaHumanPerformanceEditorToolkit = Context->MetaHumanPerformanceEditorToolkit.Pin().Get(); FToolMenuSection& ProcessingSection = InMenu->AddSection(TEXT("Processing")); { ProcessingSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.StartProcessingShot, Commands.StartProcessingShot->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanPerformanceEditorToolkit, &FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText), FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.StartProcessingShot") } ) ); ProcessingSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.CancelProcessingShot, Commands.CancelProcessingShot->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanPerformanceEditorToolkit, &FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText), FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.CancelProcessingShot") } ) ); } FToolMenuSection& ExportSection = InMenu->AddSection(TEXT("Export")); { ExportSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ExportAnimation, TAttribute<FText>{}, TAttribute<FText>{}, FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.ExportAnimation") })); ExportSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ExportLevelSequence, TAttribute<FText>{}, TAttribute<FText>{}, FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.ExportLevelSequence") })); } } }) )
```

<a id="sym-482469"></a>

## FMetaHumanPerformanceEditorToolkit::ExtendToolBar::__anon66de6d0a0902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 877 · function

```
FMetaHumanPerformanceEditorToolkit::ExtendToolBar::__anon66de6d0a0902(UToolMenu* InMenu)
```

Лямбда AST · строки 877–917

```
876 Захват лямбды — [this]
878 Объявляет — const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get();
879 Объявляет — UMetaHumanPerformanceEditorContext* Context = InMenu->FindContext<UMetaHumanPerformanceEditorContext>();
880 Если (Context && Context->MetaHumanPerformanceEditorToolkit.IsValid())
882   Объявляет — FMetaHumanPerformanceEditorToolkit* MetaHumanPerformanceEditorToolkit = Context->MetaHumanPerformanceEditorToolkit.Pin().Get();
884   Объявляет — FToolMenuSection& ProcessingSection = InMenu->AddSection(TEXT("Processing"));
886   Вызывает ProcessingSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.StartProcessingShot, Commands.StartProcessingShot->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanPerformanceEditorToolkit, &FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText), FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.StartProcessingShot") } ) )
894   Вызывает ProcessingSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.CancelProcessingShot, Commands.CancelProcessingShot->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanPerformanceEditorToolkit, &FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText), FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.CancelProcessingShot") } ) )
904   Объявляет — FToolMenuSection& ExportSection = InMenu->AddSection(TEXT("Export"));
906   Вызывает ExportSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ExportAnimation, TAttribute<FText>{}, TAttribute<FText>{}, FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.ExportAnimation") }))
911   Вызывает ExportSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.ExportLevelSequence, TAttribute<FText>{}, TAttribute<FText>{}, FSlateIcon{ FMetaHumanPerformanceStyle::Get().GetStyleSetName(), TEXT("Performance.Toolbar.ExportLevelSequence") }))
```

<a id="sym-482470"></a>

## FMetaHumanPerformanceEditorToolkit::ExtendMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 923 · function

```
void FMetaHumanPerformanceEditorToolkit::ExtendMenu()
```

AST · строки 923–977

```
925 Объявляет — const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get();
927 Объявляет — const FName PerformanceMenuName = UToolMenus::JoinMenuPaths(GetToolMenuAppName(), TEXT("Performance"));
929 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
931 Если (!ToolMenus->IsMenuRegistered(PerformanceMenuName))
933   Объявляет — UToolMenu* PerformanceMenu = ToolMenus->RegisterMenu(PerformanceMenuName);
935   Объявляет — FToolMenuSection& ProcessingSection = PerformanceMenu->AddSection(TEXT("PerformanceMenuProcessing"), LOCTEXT("PerformanceMenuProcessingSection", "Processing"));
937   Вызывает ProcessingSection.AddMenuEntry( Commands.StartProcessingShot, Commands.StartProcessingShot->GetLabel(), TAttribute<FText>::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText), Commands.StartProcessingShot->GetIcon() )
943   Вызывает ProcessingSection.AddMenuEntry( Commands.CancelProcessingShot, Commands.CancelProcessingShot->GetLabel(), TAttribute<FText>::CreateSP(this, &FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText), Commands.CancelProcessingShot->GetIcon() )
950   Объявляет — FToolMenuSection& ExportAnimationSection = PerformanceMenu->AddSection(TEXT("PerformanceMenuExportAnimation"), LOCTEXT("PerformanceMenuExportAnimationSection", "Animation Export"));
952   Вызывает ExportAnimationSection.AddMenuEntry(Commands.ExportAnimation)
953   Вызывает ExportAnimationSection.AddMenuEntry(Commands.ExportLevelSequence)
957 Объявляет — const FName PerformanceMainMenuName = UToolMenus::JoinMenuPaths(GetToolMenuName(), TEXT("Performance"));
959 Если (!ToolMenus->IsMenuRegistered(PerformanceMainMenuName))
961   Вызывает ToolMenus->RegisterMenu(PerformanceMainMenuName, PerformanceMenuName)
964 Если (UToolMenu* MainMenu = ToolMenus->ExtendMenu(GetToolMenuName()))
966   Объявляет — const FToolMenuInsert MenuInsert{ TEXT("Tools"), EToolMenuInsertType::After };
968   Объявляет — FToolMenuSection& Section = MainMenu->FindOrAddSection(NAME_None);
970   Объявляет — FToolMenuEntry& PerformanceEntry = Section.AddSubMenu(TEXT("Performance"), LOCTEXT("PerformanceEditorPerformanceMenuLabel", "MetaHuman Animator"), LOCTEXT("PerformanceEditorPerformanceMenuTooltip", "Commands used in MetaHuman Animator workflow"), FNewToolMenuChoice{});
975   Записывает в PerformanceEntry.InsertPosition значение MenuInsert
```

<a id="sym-482471"></a>

## FMetaHumanPerformanceEditorToolkit::HandleDataInputTypeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 979 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleDataInputTypeChanged(EDataInputType InDataInputType)
```

AST · строки 979–989

```
982 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
983 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
985 Объявляет — EMetaHumanBodyTrackerMode BodyTrackerMode = Performance->bBodyTracking ? EMetaHumanBodyTrackerMode::Offline : EMetaHumanBodyTrackerMode::None;
986 Вызывает HandleBodyTrackerModeChanged(BodyTrackerMode)
988 Вызывает HandleVisualizeObjectChanged(Performance->VisualizationObject)
```

<a id="sym-482472"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 991 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleSourceDataChanged(UFootageCaptureData * InFootageCaptureData,USoundWave * InAudio,bool bInResetRanges)
```

AST · строки 991–1201

```
993 Вызывает check(TimelineSequencer.IsValid())
994 Вызывает check(Sequence)
996 Вызывает ClearMediaTracks()
998 Вызывает DestroyDepthMeshComponent()
1000 Если (FootageComponent != nullptr)
1002   Перебор — for (UStaticMeshComponent* FootagePlaneComponent : FootageComponent->GetFootagePlaneComponents())
1004     Вызывает PreviewScene->RemoveComponent(FootagePlaneComponent)
1005     Вызывает FootagePlaneComponent->DestroyComponent()
1008   Вызывает FootageComponent->DestroyComponent()
1009   Записывает в FootageComponent значение nullptr
1013 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1014 Вызывает check(MovieScene)
1016 Вызывает Sequence->SetTickRate(InFootageCaptureData)
1018 Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
1019 Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges;
1020 Объявляет — TRange<FFrameNumber> ProcessingFrameRange(0, 0);
1021 Объявляет — TRange<FFrameNumber> MaxFrameRange;
1023 Если (Performance->InputType == EDataInputType::Audio)
1025   Если (InAudio)
1027     Объявляет — TRange<FFrameNumber> AudioFrameRange = UFootageCaptureData::GetAudioFrameRange(TickRate, Performance->TimecodeAlignment, InAudio, Performance->GetAudioMediaTimecode(), Performance->GetAudioMediaTimecodeRate());
1028     Записывает в MaxFrameRange значение AudioFrameRange
1029     Записывает в ProcessingFrameRange значение AudioFrameRange
1030     Вызывает MediaFrameRanges.Add(InAudio, AudioFrameRange)
1033 Иначе
1033   Если (InFootageCaptureData && InFootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::ImageSequencesOnly))
1035     Вызывает InFootageCaptureData->GetFrameRanges(TickRate, Performance->TimecodeAlignment, true, MediaFrameRanges, ProcessingFrameRange, MaxFrameRange)
1038 Если (Performance->InputType != EDataInputType::Audio && InFootageCaptureData && InFootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::ImageSequencesOnly))
1041   Объявляет — int32 ViewIndex = InFootageCaptureData->GetViewIndexByCameraName(Performance->Camera);
1043   Объявляет — FIntPoint TrackerImageSize;
1046   Если (ViewIndex >= 0 && ViewIndex < InFootageCaptureData->ImageSequences.Num())
1048     Объявляет — const TObjectPtr<class UImgMediaSource> ImageSequence = InFootageCaptureData->ImageSequences[ViewIndex];
1050     Если (ImageSequence && MediaFrameRanges.Contains(ImageSequence))
1052       Объявляет — FTimecode ImageTimecode = UImageSequenceTimecodeUtils::GetTimecode(ImageSequence.Get());
1054       Объявляет — const TRange<FFrameNumber>& ImageFrameRange = MediaFrameRanges[ImageSequence];
1055       Вызывает SetMediaTrack(EMediaTrackType::Colour, UMetaHumanPerformanceMovieSceneMediaTrack::StaticClass(), ImageSequence, ImageTimecode, ImageFrameRange.GetLowerBoundValue())
1058       Перебор — for (UMovieSceneSection* MediaSection : ColourMediaTrack->GetAllSections())
1060         Если (UMetaHumanPerformanceMovieSceneMediaSection* PerformanceMediaSection = Cast<UMetaHumanPerformanceMovieSceneMediaSection>(MediaSection))
1062           Записывает в PerformanceMediaSection->PerformanceShot значение Performance
1066       Объявляет — FIntPoint OLDImageDimensions = InFootageCaptureData->GetFootageColorResolution();
1067       Объявляет — int32 NumImageFrames = 0;
1068       Объявляет — FIntVector2 ImDims;
1069       Вызывает FImageSequenceUtils::GetImageSequenceInfoFromAsset(ImageSequence, ImDims, NumImageFrames)
1070       Записывает в TrackerImageSize значение FIntPoint(ImDims.X, ImDims.Y)
1073       Вызывает ImageViewerBrush.SetResourceObject(ColourMediaTexture)
1074       Вызывает ImageViewerBrush.SetImageSize(FVector2f(ImDims.X, ImDims.Y))
1075       Если (ImageViewer.IsValid())
1077         Вызывает ImageViewer->ResetView()
1080     Иначе
1082       Если (ImageSequence)
1084         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Image sequence available but no frame range found - skipping colour track setup. This can occur when image media is missing.")
1086       Вызывает ImageViewerBrush.SetResourceObject(nullptr)
1090   Если (Performance->InputType == EDataInputType::DepthFootage && ViewIndex >= 0 && ViewIndex < InFootageCaptureData->DepthSequences.Num())
1092     Объявляет — const TObjectPtr<class UImgMediaSource> DepthSequence = InFootageCaptureData->DepthSequences[ViewIndex];
1094     Если (DepthSequence && MediaFrameRanges.Contains(DepthSequence))
1096       Объявляет — FTimecode DepthTimecode = UImageSequenceTimecodeUtils::GetTimecode(DepthSequence.Get());
1098       Объявляет — const TRange<FFrameNumber>& DepthFrameRange = MediaFrameRanges[DepthSequence];
1099       Вызывает SetMediaTrack(EMediaTrackType::Depth, UMetaHumanPerformanceMovieSceneMediaTrack::StaticClass(), DepthSequence, DepthTimecode, DepthFrameRange.GetLowerBoundValue())
1101       Перебор — for (UMovieSceneSection* MediaSection : DepthMediaTrack->GetAllSections())
1103         Если (UMetaHumanPerformanceMovieSceneMediaSection* PerformanceMediaSection = Cast<UMetaHumanPerformanceMovieSceneMediaSection>(MediaSection))
1105           Записывает в PerformanceMediaSection->PerformanceShot значение Performance
1106           Записывает в PerformanceMediaSection->bIsDepthTrack значение true
1110     Иначе
1110       Если (DepthSequence)
1112         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Depth sequence available but no frame range found - skipping depth track setup. This can occur when image media is missing.")
1117   Если (ColourMediaTrack)
1119     Если (USceneComponent* PreviewComponent = MetaHumanCaptureDataUtils::CreatePreviewComponent(InFootageCaptureData, PreviewActor))
1121       Записывает в FootageComponent значение Cast<UMetaHumanFootageComponent>(PreviewComponent)
1122       Если (FootageComponent != nullptr)
1124         Вызывает FootageComponent->SetCamera(Performance->Camera)
1125         Вызывает FootageComponent->SetMediaTextures(ColourMediaTexture, DepthMediaTexture)
1127         Вызывает PreviewActor->AddOwnedComponent(FootageComponent)
1128         Перебор — for (UPrimitiveComponent* FootagePlaneComponent : FootageComponent->GetFootagePlaneComponents())
1130           Вызывает PreviewScene->AddComponent(FootagePlaneComponent, FootagePlaneComponent->GetComponentTransform())
1136   Вызывает GetMetaHumanPerformerViewportClient()->SetTrackerImageSize(TrackerImageSize)
1138   Объявляет — FLandmarkConfigIdentityHelper ConfigHelper;
1139   Объявляет — FFrameTrackingContourData ConfigData = ConfigHelper.GetDefaultContourDataFromConfig(FVector2D(TrackerImageSize.X, TrackerImageSize.Y), ECurvePresetType::Performance);
1142   Объявляет — const FString ContourDataConfigVersion = "";
1143   Вызывает CurveDataController->InitializeContoursFromConfig(ConfigData, ContourDataConfigVersion)
1145   Если (!InFootageCaptureData->CameraCalibrations.IsEmpty())
1147     Вызывает CreateDepthMeshComponent(InFootageCaptureData->CameraCalibrations[0])
1148     Вызывает SetDepthMeshTexture(DepthMediaTexture)
1151 Иначе
1153   Вызывает CurveDataController->ClearContourData()
1154   Вызывает ImageViewerBrush.SetResourceObject(nullptr)
1158 Если (InAudio)
1160   Если (MediaFrameRanges.Contains(InAudio))
1162     Объявляет — const TRange<FFrameNumber>& AudioFrameRange = MediaFrameRanges[InAudio];
1163     Вызывает SetMediaTrack(UMetaHumanPerformanceMovieSceneAudioTrack::StaticClass(), InAudio, Performance->GetAudioMediaTimecode(), AudioFrameRange.GetLowerBoundValue())
1165     Перебор — for (UMovieSceneSection* AudioSection : AudioMediaTrack->GetAllSections())
1167       Если (UMetaHumanPerformanceMovieSceneAudioSection* PerformanceAudioSection = Cast<UMetaHumanPerformanceMovieSceneAudioSection>(AudioSection))
1169         Записывает в PerformanceAudioSection->PerformanceShot значение Performance
1173   Иначе
1175     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Audio track available but no frame range found - skipping audio track setup. This can occur when image media is missing.")
1179 Если (bInResetRanges && MaxFrameRange.HasLowerBound() && MaxFrameRange.HasUpperBound())
1182   Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
1183   Объявляет — const float ViewTimeOffset = .1f;
1184   Записывает в EditorData.WorkStart значение TickRate.AsSeconds(MaxFrameRange.GetLowerBoundValue()) - ViewTimeOffset
1185   Записывает в EditorData.WorkEnd значение TickRate.AsSeconds(MaxFrameRange.GetUpperBoundValue()) + ViewTimeOffset
1186   Записывает в EditorData.ViewStart значение EditorData.WorkStart
1187   Записывает в EditorData.ViewEnd значение EditorData.WorkEnd
1189   Вызывает MovieScene->SetPlaybackRange(MaxFrameRange)
1193 Вызывает TimelineSequencer->RefreshTree()
1195 Если (bInResetRanges)
1197   Вызывает TimelineSequencer->SetGlobalTime(ProcessingFrameRange.GetLowerBoundValue())
1200 Вызывает HandleSequencerGlobalTimeChanged()
```

<a id="sym-482473"></a>

## FMetaHumanPerformanceEditorToolkit::HandleIdentityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1203 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleIdentityChanged(UMetaHumanIdentity * InIdentity)
```

AST · строки 1203–1210

```
1205 Вызывает HandleVisualizeObjectChanged(Performance->VisualizationObject)
1207 Вызывает HandleSequencerGlobalTimeChanged()
1209 Вызывает GetMetaHumanPerformerViewportClient()->ResetABWipePostion()
```

<a id="sym-482474"></a>

## FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1212 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged(UObject * InVisualizeObject)
```

AST · строки 1212–1373

```
1214 Вызывает check(TimelineSequencer.IsValid())
1215 Вызывает check(Sequence)
1217 Вызывает UpdateVisualizationObject(Performance->VisualizationObject)
1219 Записывает в VisualizationObjectOffset значение FVector::ZeroVector
1221 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1224 Перебор — for (const FGuid& PossessableToRemove : { PerformerActorBindingId, PerformerFaceBindingId, PerformerBodyBindingId })
1226   Если (PossessableToRemove.IsValid())
1228     Вызывает MovieScene->RemovePossessable(PossessableToRemove)
1229     Вызывает Sequence->UnbindPossessableObjects(PossessableToRemove)
1233 Вызывает PerformerActorBindingId.Invalidate()
1234 Вызывает PerformerFaceBindingId.Invalidate()
1235 Вызывает PerformerBodyBindingId.Invalidate()
1238 Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemRemoved)
1240 Если (VisualizationObjectComponent)
1242   Объявляет — FVector SolverPosition = FVector::ZeroVector;
1243   Объявляет — FVector MeshPosition = FVector::ZeroVector;
1244   Объявляет — FName NoseBoneName = "FACIAL_C_12IPV_NoseUpper2";
1246   Если (Performance->Identity)
1248     Если (UMetaHumanIdentityFace* Face = Performance->Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1250       Если (Face->RigComponent)
1252         Записывает в SolverPosition значение UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(Face->RigComponent, NoseBoneName)
1257     Вызывает PreviewActor->SetActorLabel(Performance->Identity->GetName())
1259   Иначе
1259     Если (Performance->bBodyTracking)
1261       Объявляет — FTransform NoseBoneTransform;
1262       Объявляет — USkeleton* MetaHumanSkeleton = LoadObject<USkeleton>(nullptr, TEXT("/MetaHuman/IdentityTemplate/Face_Archetype_Skeleton.Face_Archetype_Skeleton"));
1264       Если (MetaHumanSkeleton)
1266         Если (UMetaHumanPerformanceExportUtils::GetBoneGlobalTransform(MetaHumanSkeleton, NoseBoneName, NoseBoneTransform))
1268           Записывает в SolverPosition значение NoseBoneTransform.GetLocation()
1273   Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
1274   Если (VisualizationObjectComponent->IsA(UChildActorComponent::StaticClass()))
1276     Вызывает Actors.Add(Cast<UChildActorComponent>(VisualizationObjectComponent)->GetChildActor())
1278   Иначе
1280     Вызывает Actors.Add(PreviewActor)
1289   Объявляет — const bool bSelectActors = false;
1290   Объявляет — const TArray<FGuid> ActorIds = TimelineSequencer->AddActors(Actors, bSelectActors);
1291   Если (!ActorIds.IsEmpty() && ActorIds[0].IsValid())
1293     Записывает в PerformerActorBindingId значение ActorIds[0]
1295     Если (FMovieScenePossessable* ActorPossessable = MovieScene->FindPossessable(PerformerActorBindingId))
1297       Вызывает ActorPossessable->SetName(GetPossessableNameActor())
1298       Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshTree)
1302     Объявляет — FMovieScenePossessable* FaceComponentPossessable = MovieScene->FindPossessable([this](const FMovieScenePossessable& Possessable) { return Possessable.GetName() == GetPossessableNameFace(); });
1307     Если (FaceComponentPossessable)
1309       Записывает в PerformerFaceBindingId значение FaceComponentPossessable->GetGuid()
1312       Вызывает FaceComponentPossessable->SetName(GetPossessableNameFace())
1316     Объявляет — FMovieScenePossessable* RealBodyComponentPossessable = MovieScene->FindPossessable([this](const FMovieScenePossessable& Possessable) { return Possessable.GetName() == GetPossessableNameRealBody(); });
1321     Если (RealBodyComponentPossessable)
1323       Объявляет — const FGuid Possessable = RealBodyComponentPossessable->GetGuid();
1324       Вызывает MovieScene->RemovePossessable(Possessable)
1325       Вызывает Sequence->UnbindPossessableObjects(Possessable)
1329     Объявляет — FMovieScenePossessable* EffectiveBodyComponentPossessable = MovieScene->FindPossessable([this](const FMovieScenePossessable& Possessable) { return Possessable.GetName() == GetPossessableNameEffectiveBody(); });
1334     Если (EffectiveBodyComponentPossessable)
1336       Записывает в PerformerBodyBindingId значение EffectiveBodyComponentPossessable->GetGuid()
1339       Вызывает EffectiveBodyComponentPossessable->SetName(GetPossessableNameRealBody())
1346     Записывает в MeshPosition значение UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(GetFaceSkeletalMeshComponent(), NoseBoneName)
1348     Если (!SolverPosition.IsZero() && !MeshPosition.IsZero())
1350       Записывает в VisualizationObjectOffset значение SolverPosition - MeshPosition
1353       Записывает в VisualizationObjectOffset.X значение 0
1354       Записывает в VisualizationObjectOffset.Y значение 0
1358   Вызывает TimelineSequencer->RefreshTree()
1361 Вызывает HandleSequencerGlobalTimeChanged()
1364 Вызывает HandleControlRigAssetReferenceChanged(Performance->ControlRigAssetReference)
1367 Вызывает HandleHeadMovementModeChanged(Performance->HeadMovementMode)
1370 Объявляет — const FFrameTime CurrentGlobalTime = TimelineSequencer->GetGlobalTime().ConvertTo(MovieScene->GetTickResolution());
1371 Вызывает TimelineSequencer->SetGlobalTime(CurrentGlobalTime + 1)
1372 Вызывает TimelineSequencer->SetGlobalTime(CurrentGlobalTime)
```

<a id="sym-482475"></a>

## FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged::__anon66de6d0a0a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1303 · function

```
FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged::__anon66de6d0a0a02(const FMovieScenePossessable& Possessable)
```

Лямбда AST · строки 1303–1305

```
1302 Захват лямбды — [this]
1304 Возвращает Possessable.GetName() == GetPossessableNameFace()
```

<a id="sym-482476"></a>

## FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged::__anon66de6d0a0b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1317 · function

```
FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged::__anon66de6d0a0b02(const FMovieScenePossessable& Possessable)
```

Лямбда AST · строки 1317–1319

```
1316 Захват лямбды — [this]
1318 Возвращает Possessable.GetName() == GetPossessableNameRealBody()
```

<a id="sym-482477"></a>

## FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged::__anon66de6d0a0c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1330 · function

```
FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged::__anon66de6d0a0c02(const FMovieScenePossessable& Possessable)
```

Лямбда AST · строки 1330–1332

```
1329 Захват лямбды — [this]
1331 Возвращает Possessable.GetName() == GetPossessableNameEffectiveBody()
```

<a id="sym-482478"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSkeletonParamsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1375 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleSkeletonParamsChanged()
```

AST · строки 1375–1381

```
1377 Если (BodyDriverActor)
1379   Вызывает BodyDriverActor->SetVisualizationSkeletalMeshParams(Performance->bShowSkeleton, Performance->SkeletonOffset, Performance->SkeletonColor)
```

<a id="sym-482479"></a>

## FMetaHumanPerformanceEditorToolkit::HandleControlRigAssetReferenceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1383 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleControlRigAssetReferenceChanged(const FControlRigAssetStrongReference & InControlRigAssetReference)
```

AST · строки 1383–1490

```
1385 Записывает в RecordControlRigFace значение nullptr
1386 Записывает в RecordControlRigBody значение nullptr
1388 Объявляет — TArray<TTuple<FGuid, FControlRigAssetStrongReference, TObjectPtr<UControlRig>&, EFrameAnimationDataType>> PerformerRigs;
1390 Вызывает PerformerRigs.Add(TTuple<FGuid, FControlRigAssetStrongReference, TObjectPtr<UControlRig>&, EFrameAnimationDataType>(PerformerFaceBindingId, InControlRigAssetReference, RecordControlRigFace, EFrameAnimationDataType::Face))
1392 Если (Performance->bBodyTracking && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
1394   Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
1395   Вызывает PerformerRigs.Add(TTuple<FGuid, FControlRigAssetStrongReference, TObjectPtr<UControlRig>&, EFrameAnimationDataType>(PerformerBodyBindingId, FControlRigAssetStrongReference(LoadClass<UControlRig>(nullptr, *BodyTracker.GetBodyControlRigAssetPath())), RecordControlRigBody, EFrameAnimationDataType::Body))
1398 Перебор — for (const TTuple<FGuid, FControlRigAssetStrongReference, TObjectPtr<UControlRig>&, EFrameAnimationDataType>& Item : PerformerRigs)
1400   Объявляет — const FGuid PerformerBindingId = Item.Get<0>();
1401   Объявляет — const FControlRigAssetStrongReference& PerformerControlRigAssetRef = Item.Get<1>();
1402   Объявляет — TObjectPtr<UControlRig>& PerformerControlRig = Item.Get<2>();
1403   Объявляет — EFrameAnimationDataType AnimationDataType = Item.Get<3>();
1405   Если (PerformerControlRigAssetRef.IsValid())
1407     Если (PerformerBindingId.IsValid())
1409       Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1412       Если (UMovieSceneControlRigParameterTrack* ControlRigTrack = MovieScene->FindTrack<UMovieSceneControlRigParameterTrack>(PerformerBindingId))
1414         Вызывает MovieScene->RemoveTrack(*ControlRigTrack)
1419       Записывает в PerformerControlRig значение NewObject<UControlRig>(Performance, PerformerControlRigAssetRef.GetRigClass())
1420       Если (PerformerControlRig != nullptr)
1422         Вызывает PerformerControlRig->Initialize()
1423         Вызывает PerformerControlRig->Evaluate_AnyThread()
1426       Если (UMovieSceneControlRigParameterTrack* ControlRigTrack = MovieScene->AddTrack<UMovieSceneControlRigParameterTrack>(PerformerBindingId))
1428         Объявляет — UClass* ControlRigClass = PerformerControlRigAssetRef.GetRigClass();
1429         Объявляет — FString ObjectName = (ControlRigClass->GetName());
1430         Вызывает ObjectName.RemoveFromEnd(TEXT("_C"))
1432         Объявляет — UControlRig* ControlRig = NewObject<UControlRig>(ControlRigTrack, ControlRigClass, FName(*ObjectName), RF_Transactional);
1433         Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
1434         Вызывает ControlRig->GetObjectBinding()->BindToObject(VisualizationObjectComponent)
1435         Вызывает ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, ControlRig->GetObjectBinding()->GetBoundObject())
1436         Вызывает ControlRig->Initialize()
1437         Вызывает ControlRig->Evaluate_AnyThread()
1439         Вызывает ControlRigTrack->Modify()
1440         Вызывает ControlRigTrack->SetTrackName(FName{ *ObjectName })
1441         Вызывает ControlRigTrack->SetDisplayName(FText::FromString(ObjectName))
1443         Объявляет — constexpr bool bSequencerOwnsControlRig = true;
1444         Объявляет — UMovieSceneControlRigParameterSection* ControlRigSection = CastChecked<UMovieSceneControlRigParameterSection>(ControlRigTrack->CreateControlRigSection(0, ControlRig, bSequencerOwnsControlRig));
1445         Вызывает ControlRigSection->Modify()
1447         Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
1448         Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
1449         Вызывает TimelineSequencer->ObjectImplicitlyAdded(ControlRig)
1452         Объявляет — const TArray64<FFrameAnimationData>& AnimationData = Performance->AnimationData;
1453         Объявляет — const int32 ProcessingLimitStartFrame = Performance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value;
1454         Объявляет — const FTransform ReferenceTransform = Performance->CalculateReferenceFramePose();
1455         Цикл — for (int32 AnimationFrameIndex = 0; AnimationFrameIndex < AnimationData.Num(); ++AnimationFrameIndex)
1457           Если (AnimationData[AnimationFrameIndex].ContainsData(AnimationDataType))
1459             Вызывает UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData(Performance, Sequence, AnimationFrameIndex + ProcessingLimitStartFrame, ControlRigSection, ReferenceTransform, GetInterpolationMode(AnimationFrameIndex + ProcessingLimitStartFrame), PerformerControlRig, VisualizationObjectOffset)
1463         Если (PerformerBindingId == PerformerFaceBindingId)
1465           Вызывает UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled(ControlRigTrack, !Performance->bBodyTracking && Performance->HeadMovementMode == EPerformanceHeadMovementMode::ControlRig)
1468         Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
1470         Если (PerformerBindingId == PerformerFaceBindingId)
1473           Вызывает ControlRigManager.SetControlRig(ControlRig)
1474           Вызывает ControlRigManager.SetFaceBoardShapeColor(FLinearColor::Gray)
1475           Вызывает ControlRigComponent->SetControlRig(ControlRig)
1479     Иначе
1481       Если (PerformerBindingId == PerformerFaceBindingId)
1484         Вызывает ControlRigManager.SetControlRig(nullptr)
1485         Вызывает ControlRigComponent->SetControlRig(nullptr)
```

<a id="sym-482480"></a>

## FMetaHumanPerformanceEditorToolkit::HandleHeadMovementReferenceFrameChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1492 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleHeadMovementReferenceFrameChanged(bool bInAutoChooseHeadMovementReferenceFrame,uint32 InHeadMovementReferenceFrame)
```

Передаёт управление UpdateControlRigHeadPose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1495

```
1494 Вызывает UpdateControlRigHeadPose()
```

<a id="sym-482481"></a>

## FMetaHumanPerformanceEditorToolkit::HandleHeadMovementModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1497 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleHeadMovementModeChanged(EPerformanceHeadMovementMode InHeadMovementMode)
```

AST · строки 1497–1598

```
1499 Вызывает check(Sequence)
1501 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1502 Вызывает check(MovieScene)
1504 Если (!Performance->bBodyTracking)
1506   Объявляет — const FTransform ReferenceFrameTransform = Performance->CalculateReferenceFramePose();
1508   Если (VisualizationObjectComponent)
1510     Если (InHeadMovementMode == EPerformanceHeadMovementMode::Disabled || ReferenceFrameTransform.Equals(FTransform::Identity))
1513       Объявляет — FName NoseBoneName = "FACIAL_C_12IPV_NoseTip2";
1514       Объявляет — FVector SkelMeshPosition = UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(GetFaceSkeletalMeshComponent(), NoseBoneName);
1515       Объявляет — FTransform DefaultRootTransform;
1516       Вызывает DefaultRootTransform.SetTranslation(FVector(50, 0, -SkelMeshPosition.Z))
1517       Вызывает DefaultRootTransform.SetRotation(FQuat(FRotator(0, 90, 0)))
1518       Вызывает VisualizationObjectComponent->SetWorldTransform(DefaultRootTransform)
1520     Иначе
1523       Вызывает VisualizationObjectComponent->SetWorldTransform(ReferenceFrameTransform)
1527 Иначе
1529   Если (VisualizationObjectComponent)
1531     Вызывает VisualizationObjectComponent->SetRelativeRotation(FRotator(0, 90, 0))
1532     Вызывает VisualizationObjectComponent->SetRelativeLocation(FVector(0, 0, 0))
1536 Объявляет — FGuid TransformBindingId = PerformerBodyBindingId.IsValid() ? PerformerBodyBindingId : PerformerFaceBindingId;
1538 Если (TransformBindingId.IsValid())
1541   Если (UMovieScene3DTransformTrack* TransformTrack = MovieScene->FindTrack<UMovieScene3DTransformTrack>(TransformBindingId))
1543     Вызывает MovieScene->RemoveTrack(*TransformTrack)
1546   Если (!Performance->bBodyTracking && InHeadMovementMode == EPerformanceHeadMovementMode::TransformTrack)
1548     Если (UMovieScene3DTransformTrack* TransformTrack = MovieScene->AddTrack<UMovieScene3DTransformTrack>(TransformBindingId))
1550       Если (UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->CreateNewSection()))
1552         Вызывает TransformSection->Modify()
1553         Вызывает TransformSection->SetMask(FMovieSceneTransformMask{ EMovieSceneTransformChannel::All })
1555         Объявляет — const FVector Location = VisualizationObjectComponent->GetComponentLocation();
1556         Объявляет — const FVector Rotation = VisualizationObjectComponent->GetComponentRotation().Euler();
1557         Объявляет — const FVector Scale = VisualizationObjectComponent->GetComponentScale();
1559         Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
1560         Вызывает DoubleChannels[0]->SetDefault(Location.X)
1561         Вызывает DoubleChannels[1]->SetDefault(Location.Y)
1562         Вызывает DoubleChannels[2]->SetDefault(Location.Z)
1564         Вызывает DoubleChannels[3]->SetDefault(Rotation.X)
1565         Вызывает DoubleChannels[4]->SetDefault(Rotation.Y)
1566         Вызывает DoubleChannels[5]->SetDefault(Rotation.Z)
1568         Вызывает DoubleChannels[6]->SetDefault(Scale.X)
1569         Вызывает DoubleChannels[7]->SetDefault(Scale.Y)
1570         Вызывает DoubleChannels[8]->SetDefault(Scale.Z)
1572         Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
1574         Вызывает TransformTrack->AddSection(*TransformSection)
1577         Объявляет — const TArray64<FFrameAnimationData>& AnimationData = Performance->AnimationData;
1578         Объявляет — const int32 ProcessingLimitStartFrame = Performance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value;
1579         Цикл — for (int32 AnimationFrameIndex = 0; AnimationFrameIndex < AnimationData.Num(); ++AnimationFrameIndex)
1581           Если (AnimationData[AnimationFrameIndex].ContainsData(TransformBindingId == PerformerBodyBindingId ? EFrameAnimationDataType::Body : EFrameAnimationDataType::Face))
1583             Вызывает UMetaHumanPerformanceExportUtils::BakeTransformAnimationData(Performance, Sequence, AnimationFrameIndex + ProcessingLimitStartFrame, TransformSection, GetInterpolationMode(AnimationFrameIndex + ProcessingLimitStartFrame), FTransform::Identity, VisualizationObjectOffset)
1587         Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
1593   Если (UMovieSceneControlRigParameterTrack* ControlRigTrack = MovieScene->FindTrack<UMovieSceneControlRigParameterTrack>(PerformerFaceBindingId))
1595     Вызывает UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled(ControlRigTrack, !Performance->bBodyTracking && Performance->HeadMovementMode == EPerformanceHeadMovementMode::ControlRig)
```

<a id="sym-482482"></a>

## FMetaHumanPerformanceEditorToolkit::HandleNeutralPoseCalibrationChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1600 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleNeutralPoseCalibrationChanged()
```

Передаёт управление UpdateControlRigHeadPose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1600–1603

```
1602 Вызывает UpdateControlRigHeadPose()
```

<a id="sym-482483"></a>

## FMetaHumanPerformanceEditorToolkit::HandleFootageDepthDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1605 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleFootageDepthDataChanged(float InNear,float InFar)
```

AST · строки 1605–1614

```
1607 Если (FootageComponent != nullptr)
1609   Вызывает FootageComponent->SetDepthRange(InNear, InFar)
1611   Вызывает HandleSequencerGlobalTimeChanged()
1612   Вызывает GetMetaHumanPerformerViewportClient()->Invalidate()
```

<a id="sym-482484"></a>

## FMetaHumanPerformanceEditorToolkit::InitToolMenuContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1616 · function

```
void FMetaHumanPerformanceEditorToolkit::InitToolMenuContext(struct FToolMenuContext & InMenuContext)
```

AST · строки 1616–1623

```
1618 Вызывает FAssetEditorToolkit::InitToolMenuContext(InMenuContext)
1620 Объявляет — UMetaHumanPerformanceEditorContext* Context = NewObject<UMetaHumanPerformanceEditorContext>();
1621 Записывает в Context->MetaHumanPerformanceEditorToolkit значение SharedThis(this)
1622 Вызывает InMenuContext.AddObject(Context)
```

<a id="sym-482485"></a>

## FMetaHumanPerformanceEditorToolkit::HandleFrameRangeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1625 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleFrameRangeChanged(int32 InStartFrame,int32 InEndFrame)
```

AST · строки 1625–1644

```
1627 Вызывает check(Sequence)
1629 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1630 Вызывает check(MovieScene)
1632 Объявляет — const FFrameNumber StartFrameNumber{ InStartFrame };
1633 Объявляет — const FFrameNumber EndFrameNumber{ InEndFrame };
1635 Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
1636 Объявляет — const FFrameRate FrameRate = GetFrameRate();
1638 Объявляет — const FFrameTime TransformedStartFrameNumber = FFrameRate::TransformTime(StartFrameNumber, FrameRate, TickRate);
1639 Объявляет — const FFrameTime TransformedEndFrameNumber = FFrameRate::TransformTime(EndFrameNumber, FrameRate, TickRate);
1641 Объявляет — const TRange<FFrameNumber> TransformedFrameRange{ TransformedStartFrameNumber.GetFrame(), TransformedEndFrameNumber.GetFrame() };
1643 Вызывает MovieScene->SetPlaybackRange(TransformedFrameRange)
```

<a id="sym-482486"></a>

## FMetaHumanPerformanceEditorToolkit::HandleRealtimeAudioChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1646 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleRealtimeAudioChanged(bool bInRealtimeAudio)
```

AST · строки 1646–1651

```
1649 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
1650 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
```

<a id="sym-482487"></a>

## FMetaHumanPerformanceEditorToolkit::HandleFrameProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1653 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleFrameProcessed(int32 InFrameNumber)
```

AST · строки 1653–1677

```
1655 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FMetaHumanPerformanceEditorToolkit::HandleFrameProcessed)
1657 Объявляет — const FFrameNumber CurrentFrameNumber = GetCurrentFrameNumber();
1658 Если (CurrentFrameNumber.Value == InFrameNumber)
1660   Вызывает HandleSequencerGlobalTimeChanged()
1663 Вызывает UpdateSequencerAnimationData(InFrameNumber)
1665 Если (bShowFramesAsTheyAreProcessed)
1669   Если (Performance->InputType != EDataInputType::DepthFootage || Performance->GetPipelineStage() == 0 || Performance->GetPipelineStage() == 1)
1671     Объявляет — const FFrameRate TickRate = Sequence->GetMovieScene()->GetTickResolution();
1672     Объявляет — const FFrameRate FrameRate = GetFrameRate();
1673     Объявляет — const FFrameTime FrameTime = FFrameRate::TransformTime(InFrameNumber, FrameRate, TickRate);
1674     Вызывает TimelineSequencer->SetGlobalTime(FrameTime)
```

<a id="sym-482488"></a>

## FMetaHumanPerformanceEditorToolkit::HandleStageProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1679 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleStageProcessingFinished(int32 InStageCompleted)
```

AST · строки 1679–1689

```
1681 Если (InStageCompleted == 1)
1684   Если (!Performance->bBodyTracking && Performance->HeadMovementMode == EPerformanceHeadMovementMode::ControlRig)
1686     Вызывает UpdateControlRigHeadPose()
```

<a id="sym-482489"></a>

## FMetaHumanPerformanceEditorToolkit::HandleProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1691 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleProcessingFinished(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

AST · строки 1691–1746

```
1693 Если (InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok && InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted)
1696   Если (!InPipelineData->GetErrorNodeName().IsEmpty() && InPipelineData->GetErrorNodeName().Equals("Solver", ESearchCase::IgnoreCase) && InPipelineData->GetErrorNodeCode() == UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::ErrorCode::UntrainedSolvers)
1699     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("PipelineUntrainedSolversError", "The Performance Pipeline cannot be processed because the MetaHuman Identity has not been prepared to process performances.\n\nUse the \"Prepare for Performance\" button in the MetaHuman Identity editor to prepare the MetaHuman Identity."))
1701   Иначе
1701     Если (!InPipelineData->GetErrorNodeName().IsEmpty() && InPipelineData->GetErrorNodeName().Equals("Solver", ESearchCase::IgnoreCase) && InPipelineData->GetErrorNodeCode() == UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::ErrorCode::NoContourData)
1704       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("PipelineFrameContourTrackingFailedError", "The Performance Pipeline has failed because it failed to detect a face in frame {0}.\n\nTry excluding this frame and any others where the face is occluded or not visible from the Processing Range."), InPipelineData->GetFrameNumber()))
1708     Иначе
1711       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("PipelineProcessingError", "The Processing Pipeline failed with an error."))
1713   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "The Processing Pipeline failed with an error: %ls", *InPipelineData->GetErrorMessage())
1715 Иначе
1717   Вызывает check(Performance)
1719   Если (InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted)
1721     Объявляет — FText DiagnosticsWarningMessage;
1722     Если (Performance->DiagnosticsIndicatesProcessingIssue(DiagnosticsWarningMessage))
1724       Вызывает FMessageDialog::Open(EAppMsgType::Ok, DiagnosticsWarningMessage, LOCTEXT("PipelineProcessingDiagnosticsWarningTitle", "Processing Pipeline Diagnostics Warning"))
1725       Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "The Processing Pipeline diagnostics check found a potential issue with the data: %ls", *DiagnosticsWarningMessage.ToString())
1731 Вызывает Performance->CalculateReferenceFramePose()
1734 Если (!Performance->bBodyTracking && Performance->HeadMovementMode == EPerformanceHeadMovementMode::ControlRig)
1736   Вызывает UpdateControlRigHeadPose()
1740 Если (Performance->bNeutralPoseCalibrationEnabled)
1742   Вызывает HandleNeutralPoseCalibrationChanged()
1745 Вызывает SetControlsEnabled(true)
```

<a id="sym-482490"></a>

## FMetaHumanPerformanceEditorToolkit::UpdateControlRigHeadPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1748 · function

```
void FMetaHumanPerformanceEditorToolkit::UpdateControlRigHeadPose()
```

AST · строки 1748–1788

```
1750 Вызывает check(Performance)
1751 Если (Performance->ContainsAnimationDataType(EFrameAnimationDataType::Face) && PerformerFaceBindingId.IsValid())
1753   Вызывает check(TimelineSequencer)
1754   Вызывает check(Sequence)
1756   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1757   Вызывает check(MovieScene)
1759   Если (UMovieSceneControlRigParameterTrack* ControlRigTrack = MovieScene->FindTrack<UMovieSceneControlRigParameterTrack>(PerformerFaceBindingId))
1761     Вызывает check(!ControlRigTrack->GetAllSections().IsEmpty())
1762     Если (UMovieSceneControlRigParameterSection* ControlRigSection = Cast<UMovieSceneControlRigParameterSection>(ControlRigTrack->GetAllSections()[0]))
1765       Вызывает TimelineSequencer->EnterSilentMode()
1766       Объявляет — FTransform ReferenceTransform = Performance->CalculateReferenceFramePose();
1767       Объявляет — const TArray64<FFrameAnimationData>& AnimationData = Performance->AnimationData;
1768       Объявляет — const int32 ProcessingLimitStartFrame = Performance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value;
1770       Вызывает ControlRigSection->Modify()
1772       Цикл — for (int32 AnimationFrameIndex = 0; AnimationFrameIndex < AnimationData.Num(); ++AnimationFrameIndex)
1774         Если (AnimationData[AnimationFrameIndex].ContainsData(EFrameAnimationDataType::Face))
1776           Вызывает UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData(Performance, Sequence, AnimationFrameIndex + ProcessingLimitStartFrame, ControlRigSection, ReferenceTransform, GetInterpolationMode(AnimationFrameIndex + ProcessingLimitStartFrame), RecordControlRigFace, VisualizationObjectOffset)
1781       Вызывает TimelineSequencer->ExitSilentMode()
1784       Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-482491"></a>

## FMetaHumanPerformanceEditorToolkit::UpdatePostProcessAnimBP

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1790 · function

```
void FMetaHumanPerformanceEditorToolkit::UpdatePostProcessAnimBP()
```

AST · строки 1790–1805

```
1792 Если (!Performance->bBodyTracking && Performance->HeadMovementMode == EPerformanceHeadMovementMode::ControlRig)
1796   Объявляет — USkeletalMeshComponent* FaceSkeletalMeshComponent = GetFaceSkeletalMeshComponent();
1797   Если (FaceSkeletalMeshComponent)
1799     Если (UAnimInstance* PostProcessInstance = FaceSkeletalMeshComponent->GetPostProcessInstance())
1801       Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty>(PostProcessInstance, TEXT("Enable Head Movement IK"), true)
```

<a id="sym-482492"></a>

## FMetaHumanPerformanceEditorToolkit::HandleGetViewABMenuContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1807 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleGetViewABMenuContents(EABImageViewMode InViewMode,FMenuBuilder & InMenuBuilder)
```

AST · строки 1807–1833

```
1809 Объявляет — const FMetaHumanToolkitCommands& BaseCommands = FMetaHumanToolkitCommands::Get();
1810 Объявляет — const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get();
1812 Вызывает InMenuBuilder.BeginSection(TEXT("GeometryExtensionsHook"), LOCTEXT("GeometrySectionLabel", "Geometry"))
1814 Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleRig)
1815 Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleControlRigDisplay)
1817 Если (Performance->InputType == EDataInputType::DepthFootage)
1819   Вызывает InMenuBuilder.AddMenuEntry(BaseCommands.ToggleDepthMesh)
1822 Вызывает InMenuBuilder.EndSection()
1824 Если (Performance->InputType == EDataInputType::DepthFootage)
1826   Вызывает InMenuBuilder.BeginSection(TEXT("FootageExtensionsHook"), LOCTEXT("FootageSectionLabel", "Video"))
1828   Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleFootage)
1829   Вызывает InMenuBuilder.AddMenuEntry(BaseCommands.ToggleUndistortion)
1831   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-482493"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSequencerMovieSceneDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1835 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleSequencerMovieSceneDataChanged(EMovieSceneDataChangeType InDataChangeType)
```

AST · строки 1835–1891

```
1837 Вызывает check(Sequence)
1840 Если (InDataChangeType == EMovieSceneDataChangeType::TrackValueChanged || InDataChangeType == EMovieSceneDataChangeType::Unknown)
1842   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1843   Вызывает check(MovieScene)
1845   Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
1846   Объявляет — const FFrameNumber StartFrameNumber = PlaybackRange.GetLowerBoundValue();
1847   Объявляет — const FFrameNumber EndFrameNumber = PlaybackRange.GetUpperBoundValue();
1849   Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
1850   Объявляет — const FFrameRate FrameRate = GetFrameRate();
1852   Объявляет — const FFrameTime TransformedStartFrameNumber = FFrameRate::TransformTime(StartFrameNumber, TickRate, FrameRate);
1853   Объявляет — const FFrameTime TransformedEndFrameNumber = FFrameRate::TransformTime(EndFrameNumber, TickRate, FrameRate);
1855   Объявляет — const int32 ExistingStartFrameToProcess = Performance->StartFrameToProcess;
1856   Объявляет — const int32 ExistingEndFrameToProcess = Performance->EndFrameToProcess;
1858   Объявляет — const TRange<FFrameNumber> FrameRange = Performance->GetProcessingLimitFrameRange();
1859   Записывает в Performance->StartFrameToProcess значение FMath::Clamp(TransformedStartFrameNumber.FrameNumber.Value, FrameRange.GetLowerBoundValue().Value, FrameRange.GetUpperBoundValue().Value)
1860   Записывает в Performance->EndFrameToProcess значение FMath::Clamp(TransformedEndFrameNumber.FrameNumber.Value, FrameRange.GetLowerBoundValue().Value, FrameRange.GetUpperBoundValue().Value)
1862   Если (Performance->StartFrameToProcess != ExistingStartFrameToProcess || Performance->EndFrameToProcess != ExistingEndFrameToProcess)
1864     Вызывает Performance->MarkPackageDirty()
1867   Вызывает HandleFrameRangeChanged(Performance->StartFrameToProcess, Performance->EndFrameToProcess)
1870   Объявляет — uint32 HeadMovementReferenceFrame = FMath::Clamp(Performance->HeadMovementReferenceFrame, Performance->StartFrameToProcess, Performance->EndFrameToProcess - 1);
1871   Если (HeadMovementReferenceFrame != Performance->HeadMovementReferenceFrame)
1873     Записывает в Performance->HeadMovementReferenceFrame значение HeadMovementReferenceFrame
1874     Вызывает HandleHeadMovementReferenceFrameChanged(Performance->bAutoChooseHeadMovementReferenceFrame, HeadMovementReferenceFrame)
1878   Объявляет — uint32 NeutralPoseCalibrationFrame = FMath::Clamp(Performance->NeutralPoseCalibrationFrame, Performance->StartFrameToProcess, Performance->EndFrameToProcess - 1);
1879   Если (NeutralPoseCalibrationFrame != Performance->NeutralPoseCalibrationFrame)
1881     Записывает в Performance->NeutralPoseCalibrationFrame значение NeutralPoseCalibrationFrame
1882     Вызывает HandleNeutralPoseCalibrationChanged()
1886   Если (Performance->IsProcessing())
1888     Вызывает SetControlsEnabled(false)
```

<a id="sym-482494"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSequencerGlobalTimeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1893 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleSequencerGlobalTimeChanged()
```

AST · строки 1893–1970

```
1895 Вызывает FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged()
1897 Если (CurveDataController.IsValid())
1899   Объявляет — bool bUpdatedContourData = false;
1900   Объявляет — const FFrameNumber CurrentAnimationFrameNumber = GetCurrentAnimationFrameNumber();
1901   Объявляет — TArray64<FFrameTrackingContourData>& ContourTrackingResults = Performance->ContourTrackingResults;
1902   Если (ContourTrackingResults.IsValidIndex(CurrentAnimationFrameNumber.Value))
1904     Объявляет — const FFrameTrackingContourData& ContourData = ContourTrackingResults[CurrentAnimationFrameNumber.Value];
1906     Если ((ContourData.Camera.IsEmpty() || ContourData.Camera == Performance->Camera) && ContourData.ContainsData())
1908       Вызывает CurveDataController->UpdateFromContourData(ContourData, true)
1909       Записывает в bUpdatedContourData значение true
1913   Если (!bUpdatedContourData)
1915     Вызывает CurveDataController->ClearDrawData()
1919 Если (ControlRigComponent != nullptr)
1921   Вызывает ControlRigComponent->UpdateControlRigShapes()
1923 Вызывает ControlRigManager.UpdateControlRigShapes()
1925 Если (!bIsToolkitInitializing)
1929   Записывает в Performance->ViewportSettings->CurrentFrameTime значение TimelineSequencer->GetGlobalTime().Time
1932 Объявляет — EFrameRangeType ExcludedFrameRangeType = Performance->GetExcludedFrame(GetCurrentFrameNumber().Value);
1933 Объявляет — FText Overlay;
1935 Если (ExcludedFrameRangeType != EFrameRangeType::None)
1940   Если (ExcludedFrameRangeType != EFrameRangeType::RateMatchingExcluded)
1942     Вызывает UEnum::GetDisplayValueAsText(ExcludedFrameRangeType, Overlay)
1946 Если (ImageViewer.IsValid())
1948   Вызывает ImageViewer->SetOverlay(Overlay)
1951 Если (ViewportClient && ViewportClient->GetEditorViewportWidget())
1953   Вызывает GetMetaHumanPerformerViewportClient()->SetOverlay(Overlay)
1956 Если (BodyDriverActor)
1958   Объявляет — FFrameAnimationData FrameAnimationData;
1960   Объявляет — const int32 AnimationFrameNumber = GetCurrentAnimationFrameNumber().Value;
1961   Если (AnimationFrameNumber >= 0 && AnimationFrameNumber < Performance->AnimationData.Num())
1963     Записывает в FrameAnimationData значение Performance->AnimationData[AnimationFrameNumber]
1966   Вызывает BodyDriverActor->Update(FrameAnimationData)
1969 Вызывает UpdatePostProcessAnimBP()
```

<a id="sym-482495"></a>

## FMetaHumanPerformanceEditorToolkit::DeleteSequencerKeysInProcessingRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 1972 · function

```
void FMetaHumanPerformanceEditorToolkit::DeleteSequencerKeysInProcessingRange()
```

AST · строки 1972–2042

```
1974 Вызывает check(Sequence)
1975 Вызывает check(TimelineSequencer)
1977 Вызывает TimelineSequencer->EnterSilentMode()
1979 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1980 Вызывает check(MovieScene)
1982 Объявляет — const FFrameRate FrameRate = GetFrameRate();
1983 Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
1984 Объявляет — const FFrameTime StartFrameTime = FFrameRate::TransformTime(static_cast<int32>(Performance->StartFrameToProcess), FrameRate, TickRate);
1985 Объявляет — const FFrameTime EndFrameTime = FFrameRate::TransformTime(static_cast<int32>(Performance->EndFrameToProcess - 1), FrameRate, TickRate);
1986 Объявляет — const TRange<FFrameNumber> FrameRange{ StartFrameTime.GetFrame(), EndFrameTime.GetFrame() };
1993 Объявляет — const TArray<UMovieSceneSection*>& Sections = MovieScene->GetAllSections();
1994 Перебор — for (UMovieSceneSection* Section : Sections)
1996   Если (!Section->IsA<UMovieSceneControlRigParameterSection>() && !Section->IsA<UMovieScene3DTransformSection>())
1999     Переходит к следующей итерации — continue;
2002   Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
2004   Вызывает Section->Modify()
2006   Перебор — for (FMovieSceneFloatChannel* FloatChannel : ChannelProxy.GetChannels<FMovieSceneFloatChannel>())
2012     Объявляет — TArrayView<const FFrameNumber> AllTimes = FloatChannel->GetTimes();
2013     Объявляет — TArrayView<const FMovieSceneFloatValue> AllValues = FloatChannel->GetValues();
2015     Вызывает check(AllTimes.Num() == AllValues.Num())
2017     Объявляет — TArray<FFrameNumber> RemainingTimes;
2018     Объявляет — TArray<FMovieSceneFloatValue> RemainingValues;
2020     Цикл — for (int32 Index = 0; Index < AllTimes.Num(); ++Index)
2022       Если (AllTimes[Index] < FrameRange.GetLowerBoundValue() || AllTimes[Index] > FrameRange.GetUpperBoundValue())
2024         Вызывает RemainingTimes.Add(AllTimes[Index])
2025         Вызывает RemainingValues.Add(AllValues[Index])
2029     Вызывает FloatChannel->Reset()
2030     Вызывает FloatChannel->AddKeys(RemainingTimes, RemainingValues)
2033   Перебор — for (FMovieSceneDoubleChannel* DoubleChannel : ChannelProxy.GetChannels<FMovieSceneDoubleChannel>())
2035     Объявляет — TArray<FKeyHandle> KeyHandles;
2036     Вызывает DoubleChannel->GetKeys(FrameRange, nullptr, &KeyHandles)
2037     Вызывает DoubleChannel->DeleteKeys(KeyHandles)
2041 Вызывает TimelineSequencer->ExitSilentMode()
```

<a id="sym-482496"></a>

## FMetaHumanPerformanceEditorToolkit::UpdateSequencerAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2044 · function

```
void FMetaHumanPerformanceEditorToolkit::UpdateSequencerAnimationData(int32 InFrameNumber)
```

AST · строки 2044–2117

```
2046 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FMetaHumanPerformanceEditorToolkit::UpdateSequencerAnimationData)
2048 Вызывает check(TimelineSequencer)
2049 Вызывает check(Performance)
2050 Вызывает check(Sequence)
2053 Вызывает TimelineSequencer->EnterSilentMode()
2055 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2056 Вызывает check(MovieScene)
2059 Объявляет — FTransform ReferenceTransform;
2060 Если (Performance->HeadMovementReferenceFrameCalculated == -1)
2062   Записывает в ReferenceTransform значение Performance->GetFirstValidAnimationPose()
2064 Иначе
2066   Записывает в ReferenceTransform значение Performance->AnimationData[Performance->HeadMovementReferenceFrameCalculated].Pose
2069 Объявляет — TArray<TTuple<FGuid, TObjectPtr<UControlRig>, EFrameAnimationDataType>> PerformerRigs;
2071 Вызывает PerformerRigs.Add(TTuple<FGuid, TObjectPtr<UControlRig>, EFrameAnimationDataType>(PerformerFaceBindingId, RecordControlRigFace, EFrameAnimationDataType::Face))
2072 Вызывает PerformerRigs.Add(TTuple<FGuid, TObjectPtr<UControlRig>, EFrameAnimationDataType>(PerformerBodyBindingId, RecordControlRigBody, EFrameAnimationDataType::Body))
2074 Перебор — for (const TTuple<FGuid, TObjectPtr<UControlRig>, EFrameAnimationDataType>& Item : PerformerRigs)
2076   Объявляет — const FGuid PerformerBindingId = Item.Get<0>();
2077   Объявляет — TObjectPtr<UControlRig> ControlRig = Item.Get<1>();
2078   Объявляет — EFrameAnimationDataType AnimationDataType = Item.Get<2>();
2080   Если (PerformerBindingId.IsValid())
2082     Если (UMovieSceneControlRigParameterTrack* ControlRigTrack = MovieScene->FindTrack<UMovieSceneControlRigParameterTrack>(PerformerBindingId))
2084       Вызывает check(!ControlRigTrack->GetAllSections().IsEmpty())
2085       Если (UMovieSceneControlRigParameterSection* ControlRigSection = Cast<UMovieSceneControlRigParameterSection>(ControlRigTrack->GetAllSections()[0]))
2087         Объявляет — const TArray64<FFrameAnimationData>& AnimationData = Performance->AnimationData;
2089         Если (AnimationData[InFrameNumber - Performance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value].ContainsData(AnimationDataType))
2091           Вызывает ControlRigSection->Modify()
2092           Вызывает UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData(Performance, Sequence, InFrameNumber, ControlRigSection, ReferenceTransform, GetInterpolationMode(InFrameNumber), ControlRig, VisualizationObjectOffset)
2099 Если (!Performance->bBodyTracking && Performance->HeadMovementMode == EPerformanceHeadMovementMode::TransformTrack)
2101   Если (PerformerFaceBindingId.IsValid())
2103     Если (UMovieScene3DTransformTrack* TransformTrack = MovieScene->FindTrack<UMovieScene3DTransformTrack>(PerformerFaceBindingId))
2105       Вызывает check(!TransformTrack->GetAllSections().IsEmpty())
2106       Если (UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->GetAllSections()[0]))
2108         Вызывает TransformSection->Modify()
2109         Вызывает UMetaHumanPerformanceExportUtils::BakeTransformAnimationData(Performance, Sequence, InFrameNumber, TransformSection, GetInterpolationMode(InFrameNumber), FTransform::Identity, VisualizationObjectOffset)
2116 Вызывает TimelineSequencer->ExitSilentMode()
```

<a id="sym-482497"></a>

## FMetaHumanPerformanceEditorToolkit::GetFrameRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2119 · function

```
FFrameRate FMetaHumanPerformanceEditorToolkit::GetFrameRate() const
```

AST · строки 2119–2139

```
2121 Если (Performance)
2123   Объявляет — const FFrameRate FrameRate = Performance->GetFrameRate();
2124   Если (FrameRate.IsValid())
2126     Возвращает FrameRate
2131 Вызывает check(Sequence)
2133 Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
2135   Возвращает MovieScene->GetDisplayRate()
2138 Возвращает FFrameRate{}
```

<a id="sym-482498"></a>

## FMetaHumanPerformanceEditorToolkit::GetCurrentFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2141 · function

```
FFrameNumber FMetaHumanPerformanceEditorToolkit::GetCurrentFrameNumber() const
```

AST · строки 2141–2153

```
2143 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2144 Вызывает check(MovieScene)
2146 Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
2147 Объявляет — const FFrameRate FrameRate = GetFrameRate();
2150 Объявляет — const FFrameTime CurrentFrameTime = TimelineSequencer->GetGlobalTime().ConvertTo(FrameRate);
2152 Возвращает CurrentFrameTime.GetFrame()
```

<a id="sym-482499"></a>

## FMetaHumanPerformanceEditorToolkit::GetCurrentAnimationFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2155 · function

```
FFrameNumber FMetaHumanPerformanceEditorToolkit::GetCurrentAnimationFrameNumber() const
```

AST · строки 2155–2158

```
2157 Возвращает GetCurrentFrameNumber() - Performance->GetProcessingLimitFrameRange().GetLowerBoundValue()
```

<a id="sym-482500"></a>

## FMetaHumanPerformanceEditorToolkit::SetControlsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2160 · function

```
void FMetaHumanPerformanceEditorToolkit::SetControlsEnabled(bool bIsEnabled)
```

AST · строки 2160–2171

```
2162 Если (DetailsView.IsValid())
2164   Вызывает DetailsView->ForceRefresh()
2167 Если (Sequence)
2169   Вызывает Sequence->GetMovieScene()->SetReadOnly(!bIsEnabled)
```

<a id="sym-482501"></a>

## FMetaHumanPerformanceEditorToolkit::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2173 · function

```
bool FMetaHumanPerformanceEditorToolkit::CanProcess() const
```

AST · строки 2173–2176

```
2175 Возвращает Performance && Performance->CanProcess()
```

<a id="sym-482502"></a>

## FMetaHumanPerformanceEditorToolkit::CanCancel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2178 · function

```
bool FMetaHumanPerformanceEditorToolkit::CanCancel() const
```

AST · строки 2178–2181

```
2180 Возвращает Performance && Performance->IsProcessing()
```

<a id="sym-482503"></a>

## FMetaHumanPerformanceEditorToolkit::CanExportAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2183 · function

```
bool FMetaHumanPerformanceEditorToolkit::CanExportAnimation() const
```

AST · строки 2183–2186

```
2185 Возвращает Performance && Performance->CanExportAnimation()
```

<a id="sym-482504"></a>

## FMetaHumanPerformanceEditorToolkit::CanExportLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2188 · function

```
bool FMetaHumanPerformanceEditorToolkit::CanExportLevelSequence() const
```

AST · строки 2188–2191

```
2190 Возвращает CanExportAnimation() && !Performance->bBodyTracking
```

<a id="sym-482505"></a>

## FMetaHumanPerformanceEditorToolkit::HandleProcessButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2193 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleProcessButtonClicked()
```

AST · строки 2193–2242

```
2195 Если (!Performance->IsProcessing())
2197   Объявляет — bool bShouldStartProcessing = true;
2199   Если (Performance->InputType == EDataInputType::DepthFootage)
2202     Объявляет — FString ConfigName;
2203     Объявляет — bool bDeviceModelSet = Performance->DefaultSolver->GetConfigDisplayName(Performance->FootageCaptureData, ConfigName);
2204     Объявляет — bool bHasDepthData = Performance->HasDepthData();
2205     Объявляет — bool bDepthCameraConsistentWithRGBCamera = Performance->DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled();
2207     Если (!bDeviceModelSet || !bHasDepthData || !bDepthCameraConsistentWithRGBCamera)
2209       Записывает в bShouldStartProcessing значение DisplayWarningsBeforeProcessing(bDeviceModelSet, bHasDepthData, bDepthCameraConsistentWithRGBCamera)
2213   Если (bShouldStartProcessing)
2215     Объявляет — const bool bIsScriptedProcessing = false;
2216     Записывает в ActiveNotifier значение FMetaHumanPerformanceNotifier::Attach(Performance)
2218     Объявляет — EStartPipelineErrorType StartPipelineError = Performance->StartPipeline(bIsScriptedProcessing);
2220     Если (StartPipelineError == EStartPipelineErrorType::None)
2222       Вызывает ActiveNotifier->StartShowing()
2224       Вызывает DeleteSequencerKeysInProcessingRange()
2226       Вызывает SetControlsEnabled(false)
2228       Записывает в bShowFramesAsTheyAreProcessed значение Performance->bShowFramesAsTheyAreProcessed
2230     Иначе
2230       Если (StartPipelineError == EStartPipelineErrorType::NoFrames)
2232         Вызывает ActiveNotifier.Reset()
2233         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("PipelineNoFramesError", "No frames for processing have been selected"))
2235       Иначе
2237         Вызывает ActiveNotifier.Reset()
2238         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("PipelineUnknownError", "Unknown error starting processing pipeline"))
```

<a id="sym-482506"></a>

## FMetaHumanPerformanceEditorToolkit::HandleCancelButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2244 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleCancelButtonClicked()
```

AST · строки 2244–2254

```
2246 Если (Performance->IsProcessing())
2248   Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("ShouldCancelProcessingPipeline", "Cancel processing the current shot?"));
2249   Если (Response == EAppReturnType::Yes)
2251     Вызывает Performance->CancelPipeline()
```

<a id="sym-482507"></a>

## FMetaHumanPerformanceEditorToolkit::HandleExportAnimationClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2256 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleExportAnimationClicked()
```

AST · строки 2256–2291

```
2258 Вызывает check(Sequence)
2260 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2262 Объявляет — const FFrameRate ProcessingRate = GetFrameRate();
2263 Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
2265 Если (ProcessingRate != DisplayRate)
2267   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "The shot frame rate of %ls doesn't match the current display frame rate of %ls. The animation will be exported using the display rate.", *ProcessingRate.ToPrettyText().ToString(), *DisplayRate.ToPrettyText().ToString())
2270 Объявляет — UMetaHumanPerformanceExportAnimationSettings* ExportSettings = UMetaHumanPerformanceExportUtils::GetExportAnimationSequenceSettings(Performance);
2271 Записывает в ExportSettings->bShowExportDialog значение true
2277 Если (BodyDriverActor && BodyDriverActor->MHSkeletalMeshSizedBare)
2279   Записывает в ExportSettings->SourceSkeletalMesh значение BodyDriverActor->MHSkeletalMeshSizedBare
2280   Записывает в ExportSettings->SMPLSourceSkeletalMesh значение BodyDriverActor->SMPLXSkeletalMeshSkinned
2283 Вызывает UMetaHumanPerformanceExportUtils::ExportAnimationSequence(Performance, ExportSettings)
2285 Если (GEngine->AreEditorAnalyticsEnabled() && FEngineAnalytics::IsAvailable())
2287   Объявляет — bool bIsAnimationSequence = true;
2288   Объявляет — bool bIsWholeSequence = ExportSettings->ExportRange == EPerformanceExportRange::WholeSequence;
2289   Вызывает SendTelemetryForPerformanceExportRequest(bIsAnimationSequence, bIsWholeSequence)
```

<a id="sym-482508"></a>

## FMetaHumanPerformanceEditorToolkit::HandleExportLevelSequenceClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2293 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleExportLevelSequenceClicked()
```

AST · строки 2293–2311

```
2295 Если (!CanExportAnimation())
2297   Завершает вызов без значения
2300 Объявляет — UMetaHumanPerformanceExportLevelSequenceSettings* ExportSettings = UMetaHumanPerformanceExportUtils::GetExportLevelSequenceSettings(Performance);
2301 Записывает в ExportSettings->bShowExportDialog значение true
2303 Вызывает UMetaHumanPerformanceExportUtils::ExportLevelSequence(Performance, ExportSettings)
2305 Если (GEngine->AreEditorAnalyticsEnabled() && FEngineAnalytics::IsAvailable())
2307   Объявляет — const bool bIsAnimationSequence = false;
2308   Объявляет — const bool bIsWholeSequence = ExportSettings->ExportRange == EPerformanceExportRange::WholeSequence;
2309   Вызывает SendTelemetryForPerformanceExportRequest(bIsAnimationSequence, bIsWholeSequence)
```

<a id="sym-482509"></a>

## FMetaHumanPerformanceEditorToolkit::HandleImageReviewFocus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2313 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleImageReviewFocus()
```

AST · строки 2313–2319

```
2315 Если (ImageViewer.IsValid())
2317   Вызывает ImageViewer->ResetView()
```

<a id="sym-482510"></a>

## FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2321 · function

```
bool FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration()
```

AST · строки 2321–2436

```
2323 Вызывает check(Performance)
2324 Вызывает check(Performance->FootageCaptureData)
2326 Объявляет — bool bUserAccepted = false;
2328 Объявляет — TStrongObjectPtr<UMetaHumanCalibrationPickerOptions> Options(NewObject<UMetaHumanCalibrationPickerOptions>());
2330 Объявляет — FDetailsViewArgs DetailsViewArgs;
2331 Записывает в DetailsViewArgs.bLockable значение false
2332 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
2333 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
2334 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
2336 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
2337 Объявляет — TSharedPtr<IDetailsView> CalibrationDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
2338 Вызывает CalibrationDetailsView->SetObject(Options.Get(), true)
2340 Объявляет — TSharedRef<SWindow> PickerWindow = SNew(SWindow) .Title(LOCTEXT("CalibrationPickerTitle", "Camera Calibration Required")) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(500, 350));
2346 Объявляет — TWeakPtr<SWindow> WeakPickerWindow = PickerWindow;
2348 Вызывает PickerWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("CalibrationPickerMessage", "The footage has stereo RGB cameras but no depth sequences. " "Depth can be generated automatically from the stereo pair, but this " "requires a Camera Calibration asset.\n\n" "Please select a Camera Calibration to assign to the Capture Data:")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ CalibrationDetailsView->AsShared() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("CalibrationPickerContinue", "Continue Processing")) .HAlign(HAlign_Center) .IsEnabled_Lambda([&Options]() { return Options.IsValid() && IsValid(Options->CameraCalibration); }) .OnClicked_Lambda([&bUserAccepted, &WeakPickerWindow]() { bUserAccepted = true; if (TSharedPtr<SWindow> Window = WeakPickerWindow.Pin()) { Window->RequestDestroyWindow(); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("CalibrationPickerCancel", "Cancel")) .HAlign(HAlign_Center) .OnClicked_Lambda([&WeakPickerWindow]() { if (TSharedPtr<SWindow> Window = WeakPickerWindow.Pin()) { Window->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ] )
2420 Вызывает GEditor->EditorAddModalWindow(PickerWindow)
2422 Если (bUserAccepted && IsValid(Options->CameraCalibration))
2424   Объявляет — FScopedTransaction Transaction(LOCTEXT("AssignCalibrationForDepthGeneration", "Assign Camera Calibration for Depth Generation"));
2425   Вызывает Performance->FootageCaptureData->Modify()
2426   Вызывает Performance->FootageCaptureData->CameraCalibrations.Add(Options->CameraCalibration)
2429   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UFootageCaptureData::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UFootageCaptureData, CameraCalibrations)));
2430   Вызывает Performance->FootageCaptureData->PostEditChangeProperty(PropertyChangedEvent)
2432   Возвращает true
2435 Возвращает false
```

<a id="sym-482511"></a>

## FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration::__anon66de6d0a0d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2388 · function

```
FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration::__anon66de6d0a0d02()
```

Лямбда AST · строки 2388–2388

```
2388 Захват лямбды — [&Options]
2388 Возвращает Options.IsValid() && IsValid(Options->CameraCalibration)
```

<a id="sym-482512"></a>

## FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration::__anon66de6d0a0e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2390 · function

```
FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration::__anon66de6d0a0e02()
```

Лямбда AST · строки 2390–2397

```
2389 Захват лямбды — [&bUserAccepted, &WeakPickerWindow]
2391 Записывает в bUserAccepted значение true
2392 Если (TSharedPtr<SWindow> Window = WeakPickerWindow.Pin())
2394   Вызывает Window->RequestDestroyWindow()
2396 Возвращает FReply::Handled()
```

<a id="sym-482513"></a>

## FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration::__anon66de6d0a0f02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2408 · function

```
FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration::__anon66de6d0a0f02()
```

Лямбда AST · строки 2408–2414

```
2407 Захват лямбды — [&WeakPickerWindow]
2409 Если (TSharedPtr<SWindow> Window = WeakPickerWindow.Pin())
2411   Вызывает Window->RequestDestroyWindow()
2413 Возвращает FReply::Handled()
```

<a id="sym-482514"></a>

## FMetaHumanPerformanceEditorToolkit::DisplayWarningsBeforeProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2438 · function

```
bool FMetaHumanPerformanceEditorToolkit::DisplayWarningsBeforeProcessing(bool bInDeviceModelIsSet,bool bHasDepthData,bool bInConsistentRGBAndDepthCameras)
```

AST · строки 2438–2521

```
2440 Объявляет — FText PerformanceWarningMessage;
2442 Если (!bInDeviceModelIsSet)
2444   Записывает в PerformanceWarningMessage значение FText(LOCTEXT("PerformanceWarnUnknownDeviceModelDialog_Message", "The Device Model in the footage has not been set. Default settings will be used and processing quality may be affected."))
2447 Если (!bHasDepthData)
2452   Если (Performance->NeedsCalibrationForDepthGeneration())
2454     Если (!ShowCalibrationPickerForDepthGeneration())
2456       Возвращает false
2461   Иначе
2463     Объявляет — FText NoDepthMessage;
2464     Если (Performance->FootageCaptureData && Performance->FootageCaptureData->ImageSequences.Num() >= 2)
2466       Записывает в NoDepthMessage значение FText(LOCTEXT("NoDepthStereoDialog_Message", "No Depth image sequence was found in the selected Capture Data. " "Depth will be generated automatically from the stereo camera pair using the assigned calibration. " "These depth images are created temporarily in memory for each frame and are not saved to disk."))
2471     Иначе
2473       Записывает в NoDepthMessage значение FText(LOCTEXT("NoDepthDialog_Message", "No Depth image sequence was found in the selected Capture Data. " "You can continue processing, and depth images will be generated automatically as needed. " "These depth images are created temporarily in memory for each frame and are not saved to disk."))
2479     Если (PerformanceWarningMessage.ToString().Len() > 0)
2481       Записывает в PerformanceWarningMessage значение FText::FromString(PerformanceWarningMessage.ToString() + TEXT("\n\n") + NoDepthMessage.ToString())
2483     Иначе
2485       Записывает в PerformanceWarningMessage значение NoDepthMessage
2490 Если (bHasDepthData && !bInConsistentRGBAndDepthCameras)
2492   Объявляет — FText SlowDiagnosticsMessage = FText(LOCTEXT("SlowDiagnosticsDialog_Message", "Setting the camera view to the non-default view will result in very slow processing if Processing Diagnostics are enabled. Please set 'Skip Diagnostics' in the Details Panel to disable Processing Diagnostics."));
2494   Если (PerformanceWarningMessage.ToString().Len() > 0)
2496     Записывает в PerformanceWarningMessage значение FText::FromString(PerformanceWarningMessage.ToString() + TEXT("\n\n") + SlowDiagnosticsMessage.ToString())
2498   Иначе
2500     Записывает в PerformanceWarningMessage значение SlowDiagnosticsMessage
2504 Если (PerformanceWarningMessage.IsEmpty())
2506   Возвращает true
2509 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( PerformanceWarningMessage, LOCTEXT("PerformanceProcessingWarningDialog_Title", "Processing Info"), TEXT("PerformanceProcessingWarningDialog"));
2513 Записывает в Info.ConfirmText значение LOCTEXT("PerformanceProcessingWarningDialog_ConfirmText", "Continue Processing")
2514 Записывает в Info.CancelText значение LOCTEXT("PerformanceProcessingWarningDialog_CancelText", "Cancel")
2515 Записывает в Info.Image значение const_cast<FSlateBrush*>(FAppStyle::GetBrush("Icons.InfoWithColor"))
2517 Объявляет — FSuppressableWarningDialog ShouldRecordDialog(Info);
2518 Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldRecordDialog.ShowModal();
2520 Возвращает UserInput == FSuppressableWarningDialog::EResult::Cancel ? false : true
```

<a id="sym-482515"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2523 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked(int32 InSlotIndex,bool bInStore)
```

AST · строки 2523–2622

```
2525 Объявляет — UMetaHumanEditorSettings* Settings = GetMutableDefault<UMetaHumanEditorSettings>();
2527 Объявляет — TArray<TMap<FString, FString>*> ViewSetupSlots = { &Settings->PerformanceViewSetupSlot1, &Settings->PerformanceViewSetupSlot2, &Settings->PerformanceViewSetupSlot3, &Settings->PerformanceViewSetupSlot4 };
2529 Вызывает check(InSlotIndex >= 0 && InSlotIndex < ViewSetupSlots.Num())
2530 Объявляет — TMap<FString, FString>* ViewSetup = ViewSetupSlots[InSlotIndex];
2532 Объявляет — TSharedRef<FMetaHumanPerformanceViewportClient> PerformerViewportClient = GetMetaHumanPerformerViewportClient();
2534 Если (bInStore)
2536   Вызывает ViewSetup->Reset()
2539 Цикл — for (int32 SideIndex = 0; SideIndex < 2; ++SideIndex)
2541   Объявляет — FString SideName = SideIndex == 0 ? TEXT("A") : TEXT("B");
2542   Объявляет — EABImageViewMode SideViewMode = SideIndex == 0 ? EABImageViewMode::A : EABImageViewMode::B;
2544   Объявляет — auto Item = [&](const FString& InKey, TFunction<bool()> InIsVisible, TFunction<void()> InToggleVisibility) { if (bInStore) { ViewSetup->Add(InKey + SideName, InIsVisible() ? TEXT("true") : TEXT("false")); } else { FString* Value = ViewSetup->Find(InKey + SideName); if (Value && ((*Value == TEXT("true") && !InIsVisible()) || (*Value == TEXT("false") && InIsVisible()))) { InToggleVisibility(); } } };
2560   Вызывает Item("Footage", [&]() { return PerformerViewportClient->IsFootageVisible(SideViewMode); }, [&]() { PerformerViewportClient->ToggleFootageVisibility(SideViewMode); })
2561   Вызывает Item("SkeletalMesh", [&]() { return PerformerViewportClient->IsRigVisible(SideViewMode); }, [&]() { PerformerViewportClient->ToggleRigVisibility(SideViewMode); })
2562   Вызывает Item("DepthMesh", [&]() { return PerformerViewportClient->IsDepthMeshVisible(SideViewMode); }, [&]() { PerformerViewportClient->ToggleDepthMeshVisible(SideViewMode); })
2563   Вызывает Item("ControlRig", [&]() { return PerformerViewportClient->IsControlRigVisible(SideViewMode); }, [&]() { PerformerViewportClient->ToggleControlRigVisibility(SideViewMode); })
2564   Вызывает Item("Undistort", [&]() { return PerformerViewportClient->IsShowingUndistorted(SideViewMode); }, [&]() { PerformerViewportClient->ToggleDistortion(SideViewMode); })
2565   Вызывает Item("Curves", [&]() { return PerformerViewportClient->IsShowingCurves(SideViewMode); }, [&]() { PerformerViewportClient->ToggleShowCurves(SideViewMode); })
2566   Вызывает Item("ControlVertices", [&]() { return PerformerViewportClient->IsShowingControlVertices(SideViewMode); }, [&]() { PerformerViewportClient->ToggleShowControlVertices(SideViewMode); })
2569 Объявляет — TMap<EABImageViewMode, FString> ViewModeStrings{ { EABImageViewMode::A, TEXT("A") }, { EABImageViewMode::B, TEXT("B") }, { EABImageViewMode::ABSplit, TEXT("ABSplit") }, { EABImageViewMode::ABSide, TEXT("ABSide") } };
2574 Если (bInStore)
2576   Вызывает ViewSetup->Add(TEXT("ABViewMode"), ViewModeStrings[PerformerViewportClient->GetABViewMode()])
2578 Иначе
2580   Объявляет — FString* Value = ViewSetup->Find(TEXT("ABViewMode"));
2581   Если (Value)
2583     Объявляет — const EABImageViewMode* ViewMode = ViewModeStrings.FindKey(*Value);
2584     Если (ViewMode)
2586       Вызывает PerformerViewportClient->SetABViewMode(*ViewMode)
2591 Объявляет — TArray<FName> TabNames{ ImageReviewTabId, ControlRigTabId, DetailsTabID, TimelineTabId, ViewportTabID };
2593 Перебор — for (const FName& TabName : TabNames)
2595   Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(TabName);
2597   Если (bInStore)
2599     Вызывает ViewSetup->Add(TabName.ToString(), Tab.IsValid() ? TEXT("true") : TEXT("false"))
2601   Иначе
2603     Объявляет — FString* Value = ViewSetup->Find(TabName.ToString());
2604     Если (Value)
2606       Если (*Value == TEXT("true") && !Tab.IsValid())
2608         Вызывает TabManager->TryInvokeTab(TabName)
2610       Иначе
2610         Если (*Value == TEXT("false") && Tab.IsValid())
2612           Вызывает Tab->RequestCloseTab()
2618 Если (bInStore)
2620   Вызывает Settings->SaveConfig()
```

<a id="sym-482516"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1002

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2545 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1002(const FString& InKey, TFunction<bool()> InIsVisible, TFunction<void()> InToggleVisibility)
```

Лямбда AST · строки 2545–2558

```
2544 Захват лямбды — [&]
2546 Если (bInStore)
2548   Вызывает ViewSetup->Add(InKey + SideName, InIsVisible() ? TEXT("true") : TEXT("false"))
2550 Иначе
2552   Объявляет — FString* Value = ViewSetup->Find(InKey + SideName);
2553   Если (Value && ((*Value == TEXT("true") && !InIsVisible()) || (*Value == TEXT("false") && InIsVisible())))
2555     Вызывает InToggleVisibility()
```

<a id="sym-482517"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2560 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482517)

<a id="sym-482518"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2560 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482518)

<a id="sym-482519"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2561 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482519)

<a id="sym-482520"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2561 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1402()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482520)

<a id="sym-482521"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2562 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1502()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482521)

<a id="sym-482522"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2562 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1602()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482522)

<a id="sym-482523"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2563 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1702()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482523)

<a id="sym-482524"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2563 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1802()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482524)

<a id="sym-482525"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2564 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1902()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482525)

<a id="sym-482526"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2564 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1a02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482526)

<a id="sym-482527"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2565 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1b02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482527)

<a id="sym-482528"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2565 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1c02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482528)

<a id="sym-482529"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2566 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1d02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482529)

<a id="sym-482530"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2566 · function

```
FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked::__anon66de6d0a1e02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-482530)

<a id="sym-482531"></a>

## FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2624 · function

```
FText FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText() const
```

AST · строки 2624–2643

```
2626 Объявляет — const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get();
2627 Объявляет — FText Tooltip = Commands.StartProcessingShot->GetDescription();
2628 Если (Performance && !Performance->IsProcessing())
2630   Если (CanProcess())
2632     Возвращает Tooltip
2634   Иначе
2636     Возвращает FText::Format(LOCTEXT("StartProcessingShotDisabledButtonTooltip", "{0}\n{1}"), Tooltip, Performance->GetCannotProcessTooltipText())
2639 Иначе
2641   Возвращает FText::Format(LOCTEXT("StartProcessingShotDisabledAsProcessingButtonTooltip", "{0}\nTo enable this option, first cancel the processing of the current shot"), Tooltip)
```

<a id="sym-482532"></a>

## FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2645 · function

```
FText FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText() const
```

AST · строки 2645–2664

```
2647 Объявляет — const FMetaHumanPerformanceCommands& Commands = FMetaHumanPerformanceCommands::Get();
2648 Объявляет — FText Tooltip = Commands.CancelProcessingShot->GetDescription();
2649 Если (Performance && Performance->IsProcessing())
2651   Если (CanCancel())
2653     Возвращает Tooltip
2655   Иначе
2657     Возвращает FText::Format(LOCTEXT("CancelProcessingShotDisabledButtonTooltip", "{0}\nThis option is temporarily disabled."), Tooltip)
2660 Иначе
2662   Возвращает FText::Format(LOCTEXT("CancelProcessingShotDisabledNotProcessingButtonTooltip", "{0}\nThis option is enabled only when shot processing has already started"), Tooltip)
```

<a id="sym-482533"></a>

## FMetaHumanPerformanceEditorToolkit::HandleShowFramesAsTheyAreProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2666 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleShowFramesAsTheyAreProcessed()
```

AST · строки 2666–2676

```
2668 Если (bShowFramesAsTheyAreProcessed)
2670   Записывает в bShowFramesAsTheyAreProcessed значение false
2672 Иначе
2674   Записывает в bShowFramesAsTheyAreProcessed значение Performance->bShowFramesAsTheyAreProcessed
```

<a id="sym-482534"></a>

## FMetaHumanPerformanceEditorToolkit::SendTelemetryForPerformanceExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2678 · function

```
void FMetaHumanPerformanceEditorToolkit::SendTelemetryForPerformanceExportRequest(bool InIsAnimationSequence,bool InIsWholeSequence)
```

AST · строки 2678–2710

```
2693 Объявляет — TArray< FAnalyticsEventAttribute > EventAttributes;
2696 Объявляет — FString LevelOrAnimation = InIsAnimationSequence ? "animation" : "level";
2697 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SequenceType"), LevelOrAnimation))
2700 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PerformanceID"), Performance->GetHashedPerformanceAssetID()))
2702 Объявляет — FString WholeSequenceOrRange = InIsWholeSequence ? "whole" : "range";
2703 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ExportType"), WholeSequenceOrRange))
2704 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DataInputType"), UEnum::GetDisplayValueAsText(Performance->InputType).ToString()))
2706 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("NeutralPoseCalibrationEnabled"), Performance->bNeutralPoseCalibrationEnabled))
2708 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.MetaHumanPlugin.ExportAnimation"), EventAttributes)
```

<a id="sym-482535"></a>

## FMetaHumanPerformanceEditorToolkit::GetExcludedFrameInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2712 · function

```
void FMetaHumanPerformanceEditorToolkit::GetExcludedFrameInfo(FFrameRate & OutSourceRate,FFrameRangeMap & OutExcludedFramesMap,int32 & OutMediaStartFrame,TRange<FFrameNumber> & OutProcessingLimit) const
```

AST · строки 2712–2727

```
2714 Объявляет — const FFrameRate ProcessingFrameRate = Performance->GetFrameRate();
2715 Записывает в OutSourceRate значение ProcessingFrameRate.IsValid() ? ProcessingFrameRate : TimelineSequencer->GetRootDisplayRate()
2717 Вызывает OutExcludedFramesMap.Add(EFrameRangeType::UserExcluded, Performance->UserExcludedFrames)
2718 Вызывает OutExcludedFramesMap.Add(EFrameRangeType::ProcessingExcluded, Performance->ProcessingExcludedFrames)
2719 Если (Performance->InputType != EDataInputType::Audio)
2721   Вызывает OutExcludedFramesMap.Add(EFrameRangeType::CaptureExcluded, Performance->FootageCaptureData->CaptureExcludedFrames)
2724 Записывает в OutMediaStartFrame значение Performance->GetMediaStartFrame().Value
2726 Записывает в OutProcessingLimit значение Performance->GetProcessingLimitFrameRange()
```

<a id="sym-482536"></a>

## FMetaHumanPerformanceEditorToolkit::GetInterpolationMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2729 · function

```
ERichCurveInterpMode FMetaHumanPerformanceEditorToolkit::GetInterpolationMode(int32 InFrameNumber) const
```

AST · строки 2729–2732

```
2731 Возвращает Performance->GetExcludedFrame(InFrameNumber + 1) == EFrameRangeType::None ? ERichCurveInterpMode::RCIM_Constant : ERichCurveInterpMode::RCIM_Linear
```

<a id="sym-482537"></a>

## FMetaHumanPerformanceEditorToolkit::HandleBodyTrackerModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2734 · function

```
void FMetaHumanPerformanceEditorToolkit::HandleBodyTrackerModeChanged(EMetaHumanBodyTrackerMode InBodyTrackerMode)
```

AST · строки 2734–2775

```
2736 Если (Performance->InputType != EDataInputType::MonoFootage || InBodyTrackerMode == EMetaHumanBodyTrackerMode::None)
2738   Если (BodyDriverActor)
2740     Вызывает BodyDriverActor->Destroy()
2741     Записывает в BodyDriverActor значение nullptr
2743     Вызывает PreviewActor->SetActorRelativeLocation(FVector::ZeroVector)
2745     Вызывает PreviewScene->SetFloorOffset(InitialFloorOffset)
2748 Иначе
2750   Если (!BodyDriverActor && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
2752     Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
2754     Объявляет — FActorSpawnParameters SpawnParams;
2755     Записывает в SpawnParams.ObjectFlags значение RF_Transient
2756     Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
2757     Записывает в BodyDriverActor значение PreviewScene->GetWorld()->SpawnActor<AMetaHumanBodyDriverActorInterface>(BodyTracker.GetBodyDriverActorClass(), SpawnParams)
2759     Если (BodyDriverActor)
2761       Вызывает BodyDriverActor->AttachToActor(PreviewActor, FAttachmentTransformRules::KeepRelativeTransform)
2762       Вызывает BodyDriverActor->SetActorRelativeLocation(BodyDriverActor->GetDebugRelativeLocation())
2763       Вызывает BodyDriverActor->SetActorRelativeRotation(BodyDriverActor->GetDebugRelativeRotation())
2765       Вызывает PreviewActor->SetActorRelativeLocation(BodyDriverActor->GetCameraRelativeLocation())
2767       Вызывает PreviewScene->SetFloorOffset(-BodyDriverActor->GetCameraRelativeLocation().Z)
2769       Вызывает HandleSkeletonParamsChanged()
2774 Вызывает HandleSequencerGlobalTimeChanged()
```

<a id="sym-482538"></a>

## FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2777 · function

```
USkeletalMeshComponent * FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMeshComponent() const
```

AST · строки 2777–2803

```
2779 Объявляет — USkeletalMeshComponent* FaceSkeletalMeshComponent = nullptr;
2781 Если (VisualizationObjectComponent)
2783   Если (VisualizationObjectComponent->IsA(USkeletalMeshComponent::StaticClass()))
2785     Записывает в FaceSkeletalMeshComponent значение Cast<USkeletalMeshComponent>(VisualizationObjectComponent)
2787   Иначе
2789     Объявляет — TArray<USceneComponent*> Components;
2790     Вызывает VisualizationObjectComponent->GetChildrenComponents(true, Components)
2792     Перебор — for (USceneComponent* Component : Components)
2794       Если (Component->IsA(USkeletalMeshComponent::StaticClass()) && Component->GetName() == GetPossessableNameFace())
2796         Записывает в FaceSkeletalMeshComponent значение Cast<USkeletalMeshComponent>(Component)
2802 Возвращает FaceSkeletalMeshComponent
```

<a id="sym-482539"></a>

## FMetaHumanPerformanceEditorToolkit::GetBodySkeletalMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2805 · function

```
USkeletalMeshComponent * FMetaHumanPerformanceEditorToolkit::GetBodySkeletalMeshComponent() const
```

AST · строки 2805–2824

```
2807 Объявляет — USkeletalMeshComponent* BodySkeletalMeshComponent = nullptr;
2809 Если (VisualizationObjectComponent && !VisualizationObjectComponent->IsA(USkeletalMeshComponent::StaticClass()))
2811   Объявляет — TArray<USceneComponent*> Components;
2812   Вызывает VisualizationObjectComponent->GetChildrenComponents(true, Components)
2814   Перебор — for (USceneComponent* Component : Components)
2816     Если (Component->IsA(USkeletalMeshComponent::StaticClass()) && Component->GetName() == GetPossessableNameEffectiveBody())
2818       Записывает в BodySkeletalMeshComponent значение Cast<USkeletalMeshComponent>(Component)
2823 Возвращает BodySkeletalMeshComponent
```

<a id="sym-482540"></a>

## FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.cpp, строка 2826 · function

```
USkeletalMesh * FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMesh() const
```

AST · строки 2826–2837

```
2828 Объявляет — USkeletalMeshComponent* FaceSkeletalMeshComponent = GetFaceSkeletalMeshComponent();
2830 Если (FaceSkeletalMeshComponent)
2832   Возвращает FaceSkeletalMeshComponent->GetSkeletalMeshAsset()
2836 Возвращает nullptr
```

<a id="sym-482541"></a>

## FMetaHumanPerformanceEditorToolkit::FMetaHumanPerformanceEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 30 · prototype

```
FMetaHumanPerformanceEditorToolkit::FMetaHumanPerformanceEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0483.md#sym-482431)

<a id="sym-482542"></a>

## FMetaHumanPerformanceEditorToolkit::~FMetaHumanPerformanceEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 31 · prototype

```
FMetaHumanPerformanceEditorToolkit::~FMetaHumanPerformanceEditorToolkit()
```

[Разбор связанной реализации](symbols-0483.md#sym-482432)

<a id="sym-482543"></a>

## FMetaHumanPerformanceEditorToolkit::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 34 · prototype

```
void FMetaHumanPerformanceEditorToolkit::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0483.md#sym-482433)

Комментарий исходника

```
~Begin FMetaHumanToolkitBase interface
```

<a id="sym-482544"></a>

## FMetaHumanPerformanceEditorToolkit::GetToolkitFName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 35 · prototype

```
FName FMetaHumanPerformanceEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482434)

<a id="sym-482545"></a>

## FMetaHumanPerformanceEditorToolkit::GetBaseToolkitName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 36 · prototype

```
FText FMetaHumanPerformanceEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482435)

<a id="sym-482546"></a>

## FMetaHumanPerformanceEditorToolkit::GetToolkitToolTipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 37 · prototype

```
FText FMetaHumanPerformanceEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482436)

<a id="sym-482547"></a>

## FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabPrefix

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 38 · prototype

```
FString FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482437)

<a id="sym-482548"></a>

## FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabColorScale

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 39 · prototype

```
FLinearColor FMetaHumanPerformanceEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482438)

<a id="sym-482549"></a>

## FMetaHumanPerformanceEditorToolkit::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 40 · prototype

```
void FMetaHumanPerformanceEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0483.md#sym-482439)

<a id="sym-482550"></a>

## FMetaHumanPerformanceEditorToolkit::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 41 · prototype

```
void FMetaHumanPerformanceEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0483.md#sym-482440)

<a id="sym-482551"></a>

## FMetaHumanPerformanceEditorToolkit::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 42 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleUndoOrRedoTransaction(const class FTransaction * InTransaction)
```

[Разбор связанной реализации](symbols-0483.md#sym-482448)

<a id="sym-482552"></a>

## FMetaHumanPerformanceEditorToolkit::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 46 · prototype

```
void FMetaHumanPerformanceEditorToolkit::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0483.md#sym-482441)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-482553"></a>

## FMetaHumanPerformanceEditorToolkit::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 47 · prototype

```
FString FMetaHumanPerformanceEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482442)

<a id="sym-482554"></a>

## FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 53 · prototype

```
TSharedPtr<FEditorViewportClient> FMetaHumanPerformanceEditorToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482462)

Комментарий исходника

```
~Begin FMetaHumanToolkitBase interface
```

<a id="sym-482555"></a>

## FMetaHumanPerformanceEditorToolkit::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 54 · prototype

```
void FMetaHumanPerformanceEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0483.md#sym-482466)

<a id="sym-482556"></a>

## FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 55 · prototype

```
void FMetaHumanPerformanceEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0483.md#sym-482458)

<a id="sym-482557"></a>

## FMetaHumanPerformanceEditorToolkit::HandleGetViewABMenuContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 56 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleGetViewABMenuContents(EABImageViewMode InViewMode,class FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0483.md#sym-482492)

<a id="sym-482558"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSequencerMovieSceneDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 57 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleSequencerMovieSceneDataChanged(EMovieSceneDataChangeType InDataChangeType)
```

[Разбор связанной реализации](symbols-0483.md#sym-482493)

<a id="sym-482559"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSequencerGlobalTimeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 58 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleSequencerGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0483.md#sym-482494)

<a id="sym-482560"></a>

## FMetaHumanPerformanceEditorToolkit::HandleFootageDepthDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 59 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleFootageDepthDataChanged(float InNear,float InFar)
```

[Разбор связанной реализации](symbols-0483.md#sym-482483)

<a id="sym-482561"></a>

## FMetaHumanPerformanceEditorToolkit::InitToolMenuContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 63 · prototype

```
void FMetaHumanPerformanceEditorToolkit::InitToolMenuContext(struct FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0483.md#sym-482484)

Комментарий исходника

```
~ Begin FAssetEditorToolkit interface
```

<a id="sym-482562"></a>

## FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 74 · prototype

```
TSharedRef<SDockTab> FMetaHumanPerformanceEditorToolkit::SpawnImageReviewTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0483.md#sym-482455)

<a id="sym-482563"></a>

## FMetaHumanPerformanceEditorToolkit::SpawnControlRigTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 75 · prototype

```
TSharedRef<SDockTab> FMetaHumanPerformanceEditorToolkit::SpawnControlRigTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0483.md#sym-482457)

<a id="sym-482564"></a>

## FMetaHumanPerformanceEditorToolkit::InitPerformerViewport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 78 · prototype

```
void FMetaHumanPerformanceEditorToolkit::InitPerformerViewport()
```

[Разбор связанной реализации](symbols-0483.md#sym-482461)

Комментарий исходника

```
Initialization
```

<a id="sym-482565"></a>

## FMetaHumanPerformanceEditorToolkit::ExtendToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 79 · prototype

```
void FMetaHumanPerformanceEditorToolkit::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0483.md#sym-482468)

<a id="sym-482566"></a>

## FMetaHumanPerformanceEditorToolkit::ExtendMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 80 · prototype

```
void FMetaHumanPerformanceEditorToolkit::ExtendMenu()
```

[Разбор связанной реализации](symbols-0483.md#sym-482470)

<a id="sym-482567"></a>

## FMetaHumanPerformanceEditorToolkit::GetMetaHumanPerformerViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 83 · prototype

```
TSharedRef<class FMetaHumanPerformanceViewportClient> FMetaHumanPerformanceEditorToolkit::GetMetaHumanPerformerViewportClient() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482467)

Комментарий исходника

```
Get the viewport client as a FMetaHumanPerformerViewportClient
```

<a id="sym-482568"></a>

## FMetaHumanPerformanceEditorToolkit::HandleDataInputTypeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 94 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleDataInputTypeChanged(EDataInputType InDataInputType)
```

[Разбор связанной реализации](symbols-0483.md#sym-482471)

<a id="sym-482569"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 95 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleSourceDataChanged(class UFootageCaptureData * InFootageCaptureData,class USoundWave * InAudio,bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0483.md#sym-482472)

<a id="sym-482570"></a>

## FMetaHumanPerformanceEditorToolkit::HandleIdentityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 96 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleIdentityChanged(class UMetaHumanIdentity * InIdentity)
```

[Разбор связанной реализации](symbols-0483.md#sym-482473)

<a id="sym-482571"></a>

## FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 97 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleVisualizeObjectChanged(class UObject * InVisualizeObject)
```

[Разбор связанной реализации](symbols-0483.md#sym-482474)

<a id="sym-482572"></a>

## FMetaHumanPerformanceEditorToolkit::HandleSkeletonParamsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 98 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleSkeletonParamsChanged()
```

[Разбор связанной реализации](symbols-0483.md#sym-482478)

<a id="sym-482573"></a>

## FMetaHumanPerformanceEditorToolkit::HandleControlRigAssetReferenceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 99 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleControlRigAssetReferenceChanged(const FControlRigAssetStrongReference & InControlRigAssetReference)
```

[Разбор связанной реализации](symbols-0483.md#sym-482479)

<a id="sym-482574"></a>

## FMetaHumanPerformanceEditorToolkit::HandleHeadMovementModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 100 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleHeadMovementModeChanged(EPerformanceHeadMovementMode InHeadMovementMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482481)

<a id="sym-482575"></a>

## FMetaHumanPerformanceEditorToolkit::HandleHeadMovementReferenceFrameChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 101 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleHeadMovementReferenceFrameChanged(bool bInAutoChooseHeadMovementReferenceFrame,uint32 InHeadMovementReferenceFrame)
```

[Разбор связанной реализации](symbols-0483.md#sym-482480)

<a id="sym-482576"></a>

## FMetaHumanPerformanceEditorToolkit::HandleNeutralPoseCalibrationChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 102 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleNeutralPoseCalibrationChanged()
```

[Разбор связанной реализации](symbols-0483.md#sym-482482)

<a id="sym-482577"></a>

## FMetaHumanPerformanceEditorToolkit::HandleFrameRangeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 103 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleFrameRangeChanged(int32 InStartFrame,int32 InEndFrame)
```

[Разбор связанной реализации](symbols-0483.md#sym-482485)

<a id="sym-482578"></a>

## FMetaHumanPerformanceEditorToolkit::HandleRealtimeAudioChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 104 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleRealtimeAudioChanged(bool bInRealtimeAudio)
```

[Разбор связанной реализации](symbols-0483.md#sym-482486)

<a id="sym-482579"></a>

## FMetaHumanPerformanceEditorToolkit::HandleFrameProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 105 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleFrameProcessed(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0483.md#sym-482487)

<a id="sym-482580"></a>

## FMetaHumanPerformanceEditorToolkit::HandleStageProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 106 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleStageProcessingFinished(int32 InStageCompleted)
```

[Разбор связанной реализации](symbols-0483.md#sym-482488)

<a id="sym-482581"></a>

## FMetaHumanPerformanceEditorToolkit::HandleProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 107 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleProcessingFinished(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482489)

<a id="sym-482582"></a>

## FMetaHumanPerformanceEditorToolkit::HandleBodyTrackerModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 108 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleBodyTrackerModeChanged(EMetaHumanBodyTrackerMode InBodyTrackerMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482537)

<a id="sym-482583"></a>

## FMetaHumanPerformanceEditorToolkit::DeleteSequencerKeysInProcessingRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 110 · prototype

```
void FMetaHumanPerformanceEditorToolkit::DeleteSequencerKeysInProcessingRange()
```

[Разбор связанной реализации](symbols-0483.md#sym-482495)

<a id="sym-482584"></a>

## FMetaHumanPerformanceEditorToolkit::UpdateSequencerAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 111 · prototype

```
void FMetaHumanPerformanceEditorToolkit::UpdateSequencerAnimationData(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0483.md#sym-482496)

<a id="sym-482585"></a>

## FMetaHumanPerformanceEditorToolkit::UpdateControlRigHeadPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 112 · prototype

```
void FMetaHumanPerformanceEditorToolkit::UpdateControlRigHeadPose()
```

[Разбор связанной реализации](symbols-0483.md#sym-482490)

<a id="sym-482586"></a>

## FMetaHumanPerformanceEditorToolkit::UpdatePostProcessAnimBP

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 113 · prototype

```
void FMetaHumanPerformanceEditorToolkit::UpdatePostProcessAnimBP()
```

[Разбор связанной реализации](symbols-0483.md#sym-482491)

<a id="sym-482587"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameFace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 115 · prototype

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameFace() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482443)

<a id="sym-482588"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameEffectiveBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 116 · prototype

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameEffectiveBody() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482444)

<a id="sym-482589"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameRealBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 117 · prototype

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameRealBody() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482445)

<a id="sym-482590"></a>

## FMetaHumanPerformanceEditorToolkit::GetPossessableNameActor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 118 · prototype

```
FString FMetaHumanPerformanceEditorToolkit::GetPossessableNameActor() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482446)

<a id="sym-482591"></a>

## FMetaHumanPerformanceEditorToolkit::UpdateVisualizationObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 120 · prototype

```
void FMetaHumanPerformanceEditorToolkit::UpdateVisualizationObject(UObject * InVisualizeObject)
```

[Разбор связанной реализации](symbols-0483.md#sym-482447)

<a id="sym-482592"></a>

## FMetaHumanPerformanceEditorToolkit::HasPropertyChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 121 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::HasPropertyChanged(const class FTransaction * InTransaction,const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482449)

<a id="sym-482593"></a>

## FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 122 · prototype

```
void FMetaHumanPerformanceEditorToolkit::RebindSequencerPossessableObjects()
```

[Разбор связанной реализации](symbols-0483.md#sym-482451)

<a id="sym-482594"></a>

## FMetaHumanPerformanceEditorToolkit::GetFrameRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 125 · prototype

```
FFrameRate FMetaHumanPerformanceEditorToolkit::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482497)

Комментарий исходника

```
Movie info
```

<a id="sym-482595"></a>

## FMetaHumanPerformanceEditorToolkit::GetCurrentFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 126 · prototype

```
FFrameNumber FMetaHumanPerformanceEditorToolkit::GetCurrentFrameNumber() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482498)

<a id="sym-482596"></a>

## FMetaHumanPerformanceEditorToolkit::GetCurrentAnimationFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 127 · prototype

```
FFrameNumber FMetaHumanPerformanceEditorToolkit::GetCurrentAnimationFrameNumber() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482499)

<a id="sym-482597"></a>

## FMetaHumanPerformanceEditorToolkit::SetControlsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 129 · prototype

```
void FMetaHumanPerformanceEditorToolkit::SetControlsEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0483.md#sym-482500)

<a id="sym-482598"></a>

## FMetaHumanPerformanceEditorToolkit::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 132 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::CanProcess() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482501)

Комментарий исходника

```
Handle events from widgets in the editor
```

<a id="sym-482599"></a>

## FMetaHumanPerformanceEditorToolkit::CanCancel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 133 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::CanCancel() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482502)

<a id="sym-482600"></a>

## FMetaHumanPerformanceEditorToolkit::CanExportAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 134 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::CanExportAnimation() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482503)

<a id="sym-482601"></a>

## FMetaHumanPerformanceEditorToolkit::CanExportLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 135 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::CanExportLevelSequence() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482504)

<a id="sym-482602"></a>

## FMetaHumanPerformanceEditorToolkit::HandleProcessButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 136 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleProcessButtonClicked()
```

[Разбор связанной реализации](symbols-0483.md#sym-482505)

<a id="sym-482603"></a>

## FMetaHumanPerformanceEditorToolkit::HandleCancelButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 137 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0483.md#sym-482506)

<a id="sym-482604"></a>

## FMetaHumanPerformanceEditorToolkit::HandleExportAnimationClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 138 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleExportAnimationClicked()
```

[Разбор связанной реализации](symbols-0483.md#sym-482507)

<a id="sym-482605"></a>

## FMetaHumanPerformanceEditorToolkit::HandleExportLevelSequenceClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 139 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleExportLevelSequenceClicked()
```

[Разбор связанной реализации](symbols-0483.md#sym-482508)

<a id="sym-482606"></a>

## FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 140 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleViewSetupClicked(int32 InSlotIndexIndex,bool bInStore)
```

[Разбор связанной реализации](symbols-0483.md#sym-482515)

<a id="sym-482607"></a>

## FMetaHumanPerformanceEditorToolkit::HandleImageReviewFocus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 141 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleImageReviewFocus()
```

[Разбор связанной реализации](symbols-0483.md#sym-482509)

<a id="sym-482608"></a>

## FMetaHumanPerformanceEditorToolkit::HandleShowFramesAsTheyAreProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 142 · prototype

```
void FMetaHumanPerformanceEditorToolkit::HandleShowFramesAsTheyAreProcessed()
```

[Разбор связанной реализации](symbols-0483.md#sym-482533)

<a id="sym-482609"></a>

## FMetaHumanPerformanceEditorToolkit::DisplayWarningsBeforeProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 145 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::DisplayWarningsBeforeProcessing(bool bInDeviceModelIsSet,bool bHasDepthData,bool bInConsistentRGBAndDepthCameras)
```

[Разбор связанной реализации](symbols-0483.md#sym-482514)

Комментарий исходника

```
Creates a dialog warning if either bInDeviceModelIsSet, bHasDepthData, or bInConsistentRGBAndDepthCameras are false, returns whether the user agrees to continue
```

<a id="sym-482610"></a>

## FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 148 · prototype

```
bool FMetaHumanPerformanceEditorToolkit::ShowCalibrationPickerForDepthGeneration()
```

[Разбор связанной реализации](symbols-0483.md#sym-482510)

Комментарий исходника

```
Shows a dialog to pick a calibration asset when depth generation needs one. Returns true if user picked one and it was assigned.
```

<a id="sym-482611"></a>

## FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 182 · prototype

```
FText FMetaHumanPerformanceEditorToolkit::GetStartProcessingShotButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482531)

Комментарий исходника

```
A delegate for dynamic Start Processing Shot button tooltip
```

<a id="sym-482612"></a>

## FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 185 · prototype

```
FText FMetaHumanPerformanceEditorToolkit::GetCancelProcessingShotButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482532)

Комментарий исходника

```
A delegate for dynamic Cancel Processing Shot button tooltip
```

<a id="sym-482613"></a>

## FMetaHumanPerformanceEditorToolkit::SendTelemetryForPerformanceExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 192 · prototype

```
void FMetaHumanPerformanceEditorToolkit::SendTelemetryForPerformanceExportRequest(bool InIsAnimationSequence,bool InIsWholeSequence)
```

[Разбор связанной реализации](symbols-0483.md#sym-482534)

<a id="sym-482614"></a>

## FMetaHumanPerformanceEditorToolkit::GetExcludedFrameInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 194 · prototype

```
void FMetaHumanPerformanceEditorToolkit::GetExcludedFrameInfo(FFrameRate & OutSourceRate,FFrameRangeMap & OutExcludedFramesMap,int32 & OutMediaStartFrame,TRange<FFrameNumber> & OutProcessingLimit) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482535)

<a id="sym-482615"></a>

## FMetaHumanPerformanceEditorToolkit::GetInterpolationMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 195 · prototype

```
ERichCurveInterpMode FMetaHumanPerformanceEditorToolkit::GetInterpolationMode(int32 InFrameNumber) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482536)

<a id="sym-482616"></a>

## FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 197 · prototype

```
USkeletalMeshComponent * FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482538)

<a id="sym-482617"></a>

## FMetaHumanPerformanceEditorToolkit::GetBodySkeletalMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 198 · prototype

```
USkeletalMeshComponent * FMetaHumanPerformanceEditorToolkit::GetBodySkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482539)

<a id="sym-482618"></a>

## FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceEditorToolkit.h, строка 199 · prototype

```
class:USkeletalMesh * FMetaHumanPerformanceEditorToolkit::GetFaceSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482540)

<a id="sym-482619"></a>

## DeleteAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 115 · function

```
void DeleteAsset(UObject * InObject)
```

AST · строки 115–122

```
117 Если (InObject != nullptr)
119   Вызывает FAssetRegistryModule::AssetDeleted(InObject)
120   Вызывает InObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-482620"></a>

## Add3DTransformTrackToBinding

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 125 · function

```
void Add3DTransformTrackToBinding(UMovieScene * InMovieScene,FGuid InBinding,FTransform InTransform)
```

AST · строки 125–144

```
127 Объявляет — UMovieScene3DTransformTrack* TransformTrack = InMovieScene->AddTrack<UMovieScene3DTransformTrack>(InBinding);
128 Объявляет — UMovieSceneSection* TransformSection = TransformTrack->CreateNewSection();
129 Вызывает TransformSection->SectionRange.Value.SetUpperBound(TRangeBound<FFrameNumber>())
131 Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
132 Вызывает check(DoubleChannels.Num() == 9)
133 Вызывает DoubleChannels[0]->SetDefault(InTransform.GetLocation().X)
134 Вызывает DoubleChannels[1]->SetDefault(InTransform.GetLocation().Y)
135 Вызывает DoubleChannels[2]->SetDefault(InTransform.GetLocation().Z)
136 Вызывает DoubleChannels[3]->SetDefault(InTransform.GetRotation().Euler().X)
137 Вызывает DoubleChannels[4]->SetDefault(InTransform.GetRotation().Euler().Y)
138 Вызывает DoubleChannels[5]->SetDefault(InTransform.GetRotation().Euler().Z)
139 Вызывает DoubleChannels[6]->SetDefault(InTransform.GetScale3D().X)
140 Вызывает DoubleChannels[7]->SetDefault(InTransform.GetScale3D().Y)
141 Вызывает DoubleChannels[8]->SetDefault(InTransform.GetScale3D().Z)
143 Вызывает TransformTrack->AddSection(*TransformSection)
```

<a id="sym-482621"></a>

## AddFloatTrackToBinding

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 146 · function

```
void AddFloatTrackToBinding(UMovieScene * InMovieScene,FGuid InBinding,FName InPropertyName,const FString & InPropertyPath)
```

AST · строки 146–153

```
148 Объявляет — UMovieSceneFloatTrack* FloatTrack = InMovieScene->AddTrack<UMovieSceneFloatTrack>(InBinding);
149 Вызывает FloatTrack->SetPropertyNameAndPath(InPropertyName, InPropertyPath)
150 Объявляет — UMovieSceneSection* Section = FloatTrack->CreateNewSection();
151 Вызывает Section->SectionRange.Value.SetUpperBound(TRangeBound<FFrameNumber>())
152 Вызывает FloatTrack->AddSection(*Section)
```

<a id="sym-482622"></a>

## AreAllRichCurveKeysZero

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 156 · function

```
bool AreAllRichCurveKeysZero(const FRichCurve & InRichCurve)
```

AST · строки 156–166

```
158 Перебор — for (const FRichCurveKey& Key : InRichCurve.Keys)
160   Если (!FMath::IsNearlyZero(Key.Value))
162     Возвращает false
165 Возвращает true
```

<a id="sym-482623"></a>

## AreAllFloatChannelKeysDefault

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 169 · function

```
bool AreAllFloatChannelKeysDefault(const FMovieSceneFloatChannel * InFloatChannel)
```

AST · строки 169–186

```
171 Вызывает check(InFloatChannel)
173 Если (!InFloatChannel->GetDefault().IsSet())
175   Возвращает false
178 Перебор — for (const FMovieSceneFloatValue& KeyValue : InFloatChannel->GetValues())
180   Если (!FMath::IsNearlyEqual(KeyValue.Value, InFloatChannel->GetDefault().GetValue()))
182     Возвращает false
185 Возвращает true
```

<a id="sym-482624"></a>

## BindActorComponentToParentActorInLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 189 · function

```
FGuid BindActorComponentToParentActorInLevelSequence(ULevelSequence * InLevelSequence,T & InActorComponent,const FGuid & InParentActorBinding,UObject * ParentContext)
```

AST · строки 189–200

```
191 Объявляет — UMovieScene* MovieScene = InLevelSequence->GetMovieScene();
192 Объявляет — const FGuid ComponentGuid = MovieScene->AddPossessable(InActorComponent.GetName(), T::StaticClass());
193 Объявляет — FMovieScenePossessable* ComponentPossessable = MovieScene->FindPossessable(ComponentGuid);
195 Вызывает ComponentPossessable->SetParent(InParentActorBinding, MovieScene)
197 Вызывает InLevelSequence->BindPossessableObject(ComponentGuid, InActorComponent, ParentContext)
199 Возвращает ComponentGuid
```

<a id="sym-482625"></a>

## GetDefaultControlRigClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 202 · function

```
UClass * GetDefaultControlRigClass(USkeletalMeshComponent * InSkelMeshComponent)
```

AST · строки 202–213

```
204 Объявляет — UClass* ControlRigClass = nullptr;
205 Если (UObject* DefaultAnimatingRig = InSkelMeshComponent->GetDefaultAnimatingRig().LoadSynchronous())
207   Если (UControlRigBlueprint* ControlRigBlueprint = Cast<UControlRigBlueprint>(DefaultAnimatingRig))
209     Записывает в ControlRigClass значение ControlRigBlueprint->GetRigVMBlueprintGeneratedClass()
212 Возвращает ControlRigClass
```

<a id="sym-482626"></a>

## GetCaptureFootage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 215 · function

```
TObjectPtr<class UImgMediaSource> GetCaptureFootage(const UMetaHumanPerformance * InPerformance,bool InDepth)
```

AST · строки 215–239

```
217 Объявляет — TObjectPtr<class UImgMediaSource> Footage = nullptr;
219 Объявляет — const TArray<TObjectPtr<UImgMediaSource>>* CaptureFootage;
220 Если (InDepth)
222   Записывает в CaptureFootage значение &InPerformance->FootageCaptureData->DepthSequences
224 Иначе
226   Записывает в CaptureFootage значение &InPerformance->FootageCaptureData->ImageSequences
229 Если (InPerformance->FootageCaptureData)
231   Объявляет — int32 CameraViewIndex = InPerformance->FootageCaptureData->GetViewIndexByCameraName(InPerformance->Camera);
232   Если (CameraViewIndex >= 0 && CameraViewIndex < CaptureFootage->Num())
234     Записывает в Footage значение (*CaptureFootage)[CameraViewIndex]
238 Возвращает Footage
```

<a id="sym-482627"></a>

## CreateAssetWithDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 256 · function

```
T * CreateAssetWithDialog(const FString & InAssetName,const FString & InPackagePath,UFactory * InFactory,const FText & InDialogTitle,bool & bInOutUseExisting)
```

AST · строки 256–295

```
258 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
259 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение InDialogTitle
260 Записывает в SaveAssetDialogConfig.DefaultPath значение InPackagePath
261 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(T::StaticClass()->GetClassPathName())
262 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InAssetName
263 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
265 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")).Get();
266 Объявляет — const FString SaveObjectPath = ContentBrowserSingleton.CreateModalSaveAssetDialog(SaveAssetDialogConfig);
268 Если (!SaveObjectPath.IsEmpty())
270   Объявляет — T* TargetObject = LoadObject<T>(nullptr, *SaveObjectPath, nullptr, LOAD_NoWarn);
272   Если (TargetObject != nullptr && bInOutUseExisting)
274     Записывает в bInOutUseExisting значение false
275     Возвращает TargetObject
277   Иначе
279     Если (TargetObject != nullptr)
282       Вызывает DeleteAsset(TargetObject)
285     Записывает в bInOutUseExisting значение true
286     Объявляет — const FString TargetPackagePath = FPackageName::GetLongPackagePath(SaveObjectPath);
287     Объявляет — const FString TargetAssetName = FPaths::GetBaseFilename(SaveObjectPath);
289     Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
290     Возвращает Cast<T>(AssetTools.CreateAsset(TargetAssetName, TargetPackagePath, T::StaticClass(), InFactory))
294 Возвращает nullptr
```

<a id="sym-482628"></a>

## OnEnableRawBodyExport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 297 · function

```
void OnEnableRawBodyExport(IConsoleVariable * InConsoleVariable)
```

AST · строки 297–312

```
299 Объявляет — const bool bEnableRawBodyExport = InConsoleVariable->GetBool();
301 Объявляет — UEnum* EnumType = StaticEnum<EPerformanceExportSkeleton>();
302 Объявляет — const int32 TargetIndex = EnumType->GetIndexByValue(static_cast<int64>(EPerformanceExportSkeleton::Raw));
304 Если (bEnableRawBodyExport)
306   Вызывает EnumType->RemoveMetaData(TEXT("Hidden"), TargetIndex)
308 Иначе
310   Вызывает EnumType->SetMetaData(TEXT("Hidden"), TEXT(""), TargetIndex)
```

<a id="sym-482629"></a>

## FindMetaHumanBaseSkeleton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 314 · function

```
USkeleton * FindMetaHumanBaseSkeleton()
```

AST · строки 314–331

```
316 Объявляет — const FSoftObjectPath MetaHumanBaseSkeletonPath(TEXT("/Game/MetaHumans/Common/Female/Medium/NormalWeight/Body/metahuman_base_skel.metahuman_base_skel"));
318 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
321 Объявляет — const IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
323 Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(MetaHumanBaseSkeletonPath);
325 Если (!AssetData.IsValid())
327   Возвращает nullptr
330 Возвращает Cast<USkeleton>(AssetData.GetAsset())
```

<a id="sym-482630"></a>

## CollectBodyFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 338 · function

```
TMap<FString,TArray<FTransform>> CollectBodyFrames(const UMetaHumanPerformance * InPerformance,const TRange<FFrameNumber> & InExportFrameRange,const TMap<FString,FTransform> & InRefPoseMap,bool bInUseRefPoseForGaps,TFunctionRef<const TMap<FString,FTransform> * (const FFrameAnimationData &)> GetBoneTransforms,TArray<bool> & OutSolvedFlags)
```

AST · строки 338–418

```
346 Объявляет — const int32 NumExportFrames = InExportFrameRange.GetUpperBoundValue().Value - InExportFrameRange.GetLowerBoundValue().Value;
347 Объявляет — const int32 ProcessingLimitStart = InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value;
352 Объявляет — TSet<FString> TrackedBones;
353 Вызывает OutSolvedFlags.Reserve(NumExportFrames)
355 Цикл — for (int32 FrameIndex = InExportFrameRange.GetLowerBoundValue().Value; FrameIndex < InExportFrameRange.GetUpperBoundValue().Value; ++FrameIndex)
357   Объявляет — const FFrameAnimationData& FrameAnimData = InPerformance->AnimationData[FrameIndex - ProcessingLimitStart];
358   Объявляет — const TMap<FString, FTransform>* FrameTransforms = GetBoneTransforms(FrameAnimData);
359   Объявляет — const bool bIsSolved = FrameTransforms && !FrameTransforms->IsEmpty();
361   Вызывает OutSolvedFlags.Add(bIsSolved)
363   Если (bIsSolved && TrackedBones.IsEmpty())
365     Вызывает FrameTransforms->GetKeys(TrackedBones)
370 Если (TrackedBones.IsEmpty())
372   Возвращает {}
376 Объявляет — TMap<FString, TArray<FTransform>> Result;
377 Перебор — for (const FString& BoneName : TrackedBones)
379   Вызывает Result.Add(BoneName).Reserve(NumExportFrames)
382 Объявляет — TMap<FString, FTransform> LastSolvedFrame;
383 Объявляет — bool bHasSolvedFrame = false;
384 Объявляет — int32 FrameIdx = 0;
386 Цикл — for (int32 FrameIndex = InExportFrameRange.GetLowerBoundValue().Value; FrameIndex < InExportFrameRange.GetUpperBoundValue().Value; ++FrameIndex, ++FrameIdx)
388   Объявляет — const FFrameAnimationData& FrameAnimData = InPerformance->AnimationData[FrameIndex - ProcessingLimitStart];
389   Объявляет — const TMap<FString, FTransform>* FrameTransforms = GetBoneTransforms(FrameAnimData);
390   Объявляет — const bool bIsSolved = OutSolvedFlags[FrameIdx];
392   Если (bIsSolved)
394     Записывает в LastSolvedFrame значение *FrameTransforms
395     Записывает в bHasSolvedFrame значение true
398   Перебор — for (const FString& BoneName : TrackedBones)
400     Объявляет — const FTransform* Transform = nullptr;
402     Если (bIsSolved)
404       Записывает в Transform значение FrameTransforms->Find(BoneName)
406     Иначе
406       Если (bHasSolvedFrame && !bInUseRefPoseForGaps)
408         Записывает в Transform значение LastSolvedFrame.Find(BoneName)
412     Объявляет — const FTransform* RefPose = InRefPoseMap.Find(BoneName);
413     Вызывает Result[BoneName].Add(Transform ? *Transform : (RefPose ? *RefPose : FTransform::Identity))
417 Возвращает Result
```

<a id="sym-482631"></a>

## SMetaHumanPerformanceExportSettings::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 435 · function

```
SMetaHumanPerformanceExportSettings::SLATE_BEGIN_ARGS(SMetaHumanPerformanceExportSettings)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-482632"></a>

## SMetaHumanPerformanceExportSettings::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 436 · function

```
SMetaHumanPerformanceExportSettings::SLATE_ARGUMENT(TSet<FString>,AnimationCurves)
```

Границы Ctags · строки 436–503

```
444 Вызывает check(InArgs._Settings)
446 Записывает в AnimationCurves значение InArgs._AnimationCurves
447 Записывает в SettingsObject значение InArgs._Settings
448 Записывает в Performance значение InArgs._Performance
449 Записывает в ConditionalCreate значение InArgs._ConditionalCreate
451 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
452 Объявляет — FDetailsViewArgs DetailsViewArgs;
453 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
454 Записывает в DetailsViewArgs.bHideSelectionTip значение true
455 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
457 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SMetaHumanPerformanceExportSettings::PropertyIsReadOnly))
459 Вызывает DetailsView->SetObject(InArgs._Settings)
461 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView ] // Export/Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SMetaHumanPerformanceExportSettings::ExportClicked) .IsEnabled(this, &SMetaHumanPerformanceExportSettings::CanExport) .Text(LOCTEXT("ExportButton", "Create")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SMetaHumanPerformanceExportSettings::CancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
```

<a id="sym-482633"></a>

## SMetaHumanPerformanceExportSettings::CanExport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 505 · function

```
bool SMetaHumanPerformanceExportSettings::CanExport() const
```

AST · строки 505–522

```
507 Если (UMetaHumanPerformanceExportAnimationSettings* ExportAnimationSettings = Cast<UMetaHumanPerformanceExportAnimationSettings>(SettingsObject))
509   Если (!ExportAnimationSettings->bExportBody && !ExportAnimationSettings->bExportFace)
511     Возвращает false
514   Если (ExportAnimationSettings->bExportBody && ExportAnimationSettings->ExportSkeleton != EPerformanceExportSkeleton::ExistingSkeleton)
517     Возвращает true
521 Возвращает !ConditionalCreate.IsBound() || ConditionalCreate.Get()
```

<a id="sym-482634"></a>

## SMetaHumanPerformanceExportSettings::ExportClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 524 · function

```
FReply SMetaHumanPerformanceExportSettings::ExportClicked()
```

AST · строки 524–633

```
526 Если (UMetaHumanPerformanceExportAnimationSettings* ExportAnimationSettings = Cast<UMetaHumanPerformanceExportAnimationSettings>(SettingsObject))
528   Объявляет — TArray<FString> MissingCurves;
529   Если (!ExportAnimationSettings->IsTargetSkeletonCompatible(AnimationCurves, MissingCurves))
531     Если (ExportAnimationSettings->bExportBody && ExportAnimationSettings->bExportFace)
533       Вызывает MissingCurves.RemoveAll([](const FString& InMissingCurveName) { return InMissingCurveName.Contains(TEXT("CTRL_expressions_")); })
539     Если (!MissingCurves.IsEmpty())
541       Объявляет — FString MissingCurvesString;
542       Перебор — for (const FString& Curve : MissingCurves)
544         Обновляет MissingCurvesString операцией += с Curve + TEXT("\n")
547       Объявляет — FSuppressableWarningDialog::FSetupInfo Info( FText::Format(LOCTEXT("IncompatibleSkeletonsMessage", "The Animation Sequence that will be exported may not work with the selected target Skeleton due to the following missing curves:\n\n" "{0}" "\nDo you want to continue ?"), { FText::FromString(MissingCurvesString) }), LOCTEXT("IncompatibleSkeletonsTitle", "Target Skeleton may be incompatible"), TEXT("SuppressIncompatibleSkeletons"));
553       Записывает в Info.ConfirmText значение LOCTEXT("ShouldContinue_ConfirmText", "Yes")
554       Записывает в Info.CancelText значение LOCTEXT("ShouldContinue_CancelText", "No")
556       Объявляет — FSuppressableWarningDialog ShouldContinueWithExport { Info };
557       Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldContinueWithExport.ShowModal();
559       Если (UserInput == FSuppressableWarningDialog::Confirm || UserInput == FSuppressableWarningDialog::Suppressed)
561         Записывает в bExportClicked значение true
564     Иначе
566       Записывает в bExportClicked значение true
569   Иначе
571     Записывает в bExportClicked значение true
575   Если (bExportClicked && ExportAnimationSettings->bExportBody && ExportAnimationSettings->ExportSkeleton == EPerformanceExportSkeleton::ExistingSkeleton)
578     Объявляет — USkeleton* TargetSkeleton = ExportAnimationSettings->GetTargetSkeleton();
579     Если (TargetSkeleton)
582       Объявляет — TArray<FString> BodyBoneNames;
583       Перебор — for (const FFrameAnimationData& FrameData : Performance->AnimationData)
585         Если (!FrameData.BodyAnimationData.IsEmpty())
587           Вызывает FrameData.BodyAnimationData.GetKeys(BodyBoneNames)
588           Выходит из ближайшего цикла или switch — break;
592       Если (!BodyBoneNames.IsEmpty())
594         Объявляет — const FReferenceSkeleton& RefSkel = TargetSkeleton->GetReferenceSkeleton();
595         Объявляет — const bool bHasMissingBones = BodyBoneNames.ContainsByPredicate([&RefSkel](const FString& BoneName) { return RefSkel.FindBoneIndex(FName(*BoneName)) == INDEX_NONE; });
600         Если (bHasMissingBones)
602           Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("IncompatibleBodySkeletonMessage", "The selected target Skeleton is missing body bones expected by the body tracker.\n\n" "The exported body animation may not play correctly on this skeleton.\n\n" "Do you want to continue?"), LOCTEXT("IncompatibleBodySkeletonTitle", "Target Skeleton may be incompatible with body animation"), TEXT("SuppressIncompatibleBodySkeleton"));
609           Записывает в Info.ConfirmText значение LOCTEXT("BodyCompat_Yes", "Yes")
610           Записывает в Info.CancelText значение LOCTEXT("BodyCompat_No", "No")
612           Объявляет — FSuppressableWarningDialog Dialog { Info };
613           Если (Dialog.ShowModal() == FSuppressableWarningDialog::Cancel)
615             Записывает в bExportClicked значение false
622 Иначе
624   Записывает в bExportClicked значение true
627 Если (bExportClicked)
629   Вызывает CloseDialog()
632 Возвращает FReply::Handled()
```

<a id="sym-482635"></a>

## SMetaHumanPerformanceExportSettings::ExportClicked::__anon08dd54b00202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 534 · function

```
SMetaHumanPerformanceExportSettings::ExportClicked::__anon08dd54b00202(const FString& InMissingCurveName)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — []
535 Возвращает InMissingCurveName.Contains(TEXT("CTRL_expressions_"))
```

<a id="sym-482636"></a>

## SMetaHumanPerformanceExportSettings::ExportClicked::__anon08dd54b00302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 596 · function

```
SMetaHumanPerformanceExportSettings::ExportClicked::__anon08dd54b00302(const FString& BoneName)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — [&RefSkel]
597 Возвращает RefSkel.FindBoneIndex(FName(*BoneName)) == INDEX_NONE
```

<a id="sym-482637"></a>

## SMetaHumanPerformanceExportSettings::CancelClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 635 · function

```
FReply SMetaHumanPerformanceExportSettings::CancelClicked()
```

AST · строки 635–639

```
637 Вызывает CloseDialog()
638 Возвращает FReply::Handled()
```

<a id="sym-482638"></a>

## SMetaHumanPerformanceExportSettings::CloseDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 641 · function

```
void SMetaHumanPerformanceExportSettings::CloseDialog()
```

AST · строки 641–647

```
643 Если (ParentWindow.IsValid())
645   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-482639"></a>

## SMetaHumanPerformanceExportSettings::PropertyIsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 649 · function

```
bool SMetaHumanPerformanceExportSettings::PropertyIsReadOnly(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 649–696

```
651 Объявляет — const FProperty& Property = InPropertyAndParent.Property;
652 Объявляет — const FName& PropertyName = Property.GetFName();
654 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportAnimationSettings, bEnableHeadMovement))
656   Возвращает !UMetaHumanPerformanceExportUtils::CanExportHeadMovement(Performance)
658 Иначе
658   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bEnableControlRigHeadMovement))
660     Возвращает !UMetaHumanPerformanceExportUtils::CanExportHeadMovement(Performance)
662   Иначе
662     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bEnableMetaHumanHeadMovement))
664       Возвращает !UMetaHumanPerformanceExportUtils::CanExportHeadMovement(Performance)
666     Иначе
666       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bExportVideoTrack))
668         Возвращает !UMetaHumanPerformanceExportUtils::CanExportVideoTrack(Performance)
670       Иначе
670         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bExportDepthTrack))
672           Возвращает !UMetaHumanPerformanceExportUtils::CanExportDepthTrack(Performance)
674         Иначе
674           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bExportAudioTrack))
676             Возвращает !UMetaHumanPerformanceExportUtils::CanExportAudioTrack(Performance)
678           Иначе
678             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bExportIdentity))
680               Возвращает !UMetaHumanPerformanceExportUtils::CanExportIdentity(Performance)
682             Иначе
682               Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportLevelSequenceSettings, bApplyLensDistortion))
684                 Возвращает !UMetaHumanPerformanceExportUtils::CanExportLensDistortion(Performance)
686               Иначе
686                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportAnimationSettings, bExportFace))
688                   Возвращает !UMetaHumanPerformanceExportUtils::CanExportFaceAnimation(Performance)
690                 Иначе
690                   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanPerformanceExportAnimationSettings, bExportBody))
692                     Возвращает !UMetaHumanPerformanceExportUtils::CanExportBodyAnimation(Performance)
695 Возвращает false
```

<a id="sym-482640"></a>

## SMetaHumanPerformanceExportSettings::ShowSettingsDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 699 · function

```
bool SMetaHumanPerformanceExportSettings::ShowSettingsDialog(UObject * InSettingsObject,UMetaHumanPerformance * InPerformance=nullptr,const TSet<FString> & InAnimationCurves={},TAttribute<TObjectPtr<UObject>> InConditionalCreate=TAttribute<TObjectPtr<UObject>> ())
```

AST · строки 699–721

```
701 Объявляет — TSharedPtr<SMetaHumanPerformanceExportSettings> SettingsWidget;
703 Объявляет — TSharedRef<SWindow> SettingsWindow = SNew(SWindow) .Title(FText::Format(LOCTEXT("ExportSettingsWindowTitle", "Export {0} Sequence Settings"), InSettingsObject->IsA<UMetaHumanPerformanceExportAnimationSettings>() ? LOCTEXT("AnimationLabel", "Animation") : LOCTEXT("LevelLabel", "Level"))) .ClientSize(FVector2D{ 500.0, 700.0 }) .SupportsMinimize(false) .SupportsMaximize(false) [ SAssignNew(SettingsWidget, SMetaHumanPerformanceExportSettings) .Settings(InSettingsObject) .AnimationCurves(InAnimationCurves) .ConditionalCreate(InConditionalCreate) .Performance(InPerformance) ];
716 Записывает в SettingsWidget->ParentWindow значение SettingsWindow
718 Вызывает GEditor->EditorAddModalWindow(SettingsWindow)
720 Возвращает SettingsWidget->bExportClicked
```

<a id="sym-482641"></a>

## UMetaHumanPerformanceExportAnimationSettings::GetTargetSkeleton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 736 · function

```
USkeleton * UMetaHumanPerformanceExportAnimationSettings::GetTargetSkeleton() const
```

AST · строки 736–749

```
738 Если (USkeleton* Skeleton = Cast<USkeleton>(TargetSkeletonOrSkeletalMesh))
740   Возвращает Skeleton
743 Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(TargetSkeletonOrSkeletalMesh))
745   Возвращает SkeletalMesh->GetSkeleton()
748 Возвращает nullptr
```

<a id="sym-482642"></a>

## UMetaHumanPerformanceExportAnimationSettings::IsTargetSkeletonCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 751 · function

```
bool UMetaHumanPerformanceExportAnimationSettings::IsTargetSkeletonCompatible(const TSet<FString> & InCurves,TArray<FString> & OutMissingCurvesInSkeleton) const
```

AST · строки 751–777

```
753 Если (USkeleton* TargetSkeleton = GetTargetSkeleton())
755   Вызывает OutMissingCurvesInSkeleton.Empty()
758   Объявляет — TArray<FName> SkeletonCurveNames;
759   Вызывает TargetSkeleton->GetCurveMetaDataNames(SkeletonCurveNames)
762   Перебор — for (const FString& Curve : InCurves)
764     Если (!SkeletonCurveNames.Contains(FName{ Curve }))
766       Вызывает OutMissingCurvesInSkeleton.Add(Curve)
770   Если (!OutMissingCurvesInSkeleton.IsEmpty())
772     Возвращает false
776 Возвращает true
```

<a id="sym-482643"></a>

## UMetaHumanPerformanceExportAnimationSettings::IsBodyTrackerEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 779 · function

```
bool UMetaHumanPerformanceExportAnimationSettings::IsBodyTrackerEnabled() const
```

AST · строки 779–782

```
781 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName())
```

<a id="sym-482644"></a>

## UMetaHumanPerformanceExportAnimationSettings::ShouldFilterTargetAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 784 · function

```
bool UMetaHumanPerformanceExportAnimationSettings::ShouldFilterTargetAsset(const FAssetData & InAssetData) const
```

AST · строки 784–791

```
786 Объявляет — const bool bIsSkeleton = (InAssetData.AssetClassPath == USkeleton::StaticClass()->GetClassPathName());
787 Объявляет — const bool bFiltered = (bExportBody && bIsSkeleton);
790 Возвращает bFiltered
```

<a id="sym-482645"></a>

## UMetaHumanPerformanceExportUtils::GetExportAnimationSequenceSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 797 · function

```
UMetaHumanPerformanceExportAnimationSettings * UMetaHumanPerformanceExportUtils::GetExportAnimationSequenceSettings(const UMetaHumanPerformance * InPerformance)
```

AST · строки 797–844

```
799 Вызывает check(InPerformance)
801 Объявляет — UMetaHumanPerformanceExportAnimationSettings* ExportAnimationSettings = GetMutableDefault<UMetaHumanPerformanceExportAnimationSettings>();
803 Записывает в ExportAnimationSettings->PackagePath значение FPackageName::GetLongPackagePath(InPerformance->GetPathName())
804 Записывает в ExportAnimationSettings->AssetName значение TEXT("AS_") + FPackageName::GetShortName(InPerformance->GetName())
805 Записывает в ExportAnimationSettings->bAutoSaveAnimSequence значение true
806 Записывает в ExportAnimationSettings->bFortniteCompatibility значение true
807 Записывает в ExportAnimationSettings->ExportRange значение EPerformanceExportRange::ProcessingRange
808 Записывает в ExportAnimationSettings->bEnableHeadMovement значение CanExportHeadMovement(InPerformance) && InPerformance->HeadMovementMode != EPerformanceHeadMovementMode::Disabled
809 Записывает в ExportAnimationSettings->bExportFace значение CanExportFaceAnimation(InPerformance)
810 Записывает в ExportAnimationSettings->bExportBody значение CanExportBodyAnimation(InPerformance)
812 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
814   Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
815   Записывает в ExportAnimationSettings->BodyRetargeter значение LoadObject<UIKRetargeter>(nullptr, BodyTracker.GetMetaHumanRetargeterAssetPath())
821 Если (ExportAnimationSettings->bExportBody && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
823   Объявляет — const FString BodyMeshPath = TEXT("/MetaHumanBodyTracker/SKM_Body.SKM_Body");
825   Если (USkeletalMesh* BodyMesh = LoadObject<USkeletalMesh>(nullptr, *BodyMeshPath, nullptr, LOAD_NoWarn))
827     Записывает в ExportAnimationSettings->TargetSkeletonOrSkeletalMesh значение BodyMesh
830 Иначе
832   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
833   Объявляет — FString NewClassPath;
834   Записывает в NewClassPath значение ContentBrowserModule.Get().GetInitialPathToSaveAsset(FContentBrowserItemPath(NewClassPath, EContentBrowserPathType::Internal)).GetInternalPathString()
835   Объявляет — const FString MetaHumanPath = NewClassPath + TEXT("/MetaHumans/Common/Face/Face_Archetype_Skeleton.Face_Archetype_Skeleton");
837   Если (USkeleton* ArchetypeSkeleton = LoadObject<USkeleton>(nullptr, *MetaHumanPath, nullptr, LOAD_NoWarn))
839     Записывает в ExportAnimationSettings->TargetSkeletonOrSkeletalMesh значение ArchetypeSkeleton
843 Возвращает ExportAnimationSettings
```

<a id="sym-482646"></a>

## UMetaHumanPerformanceExportUtils::GetExportLevelSequenceSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 846 · function

```
UMetaHumanPerformanceExportLevelSequenceSettings * UMetaHumanPerformanceExportUtils::GetExportLevelSequenceSettings(const UMetaHumanPerformance * InPerformance)
```

AST · строки 846–883

```
848 Вызывает check(InPerformance)
850 Объявляет — UMetaHumanPerformanceExportLevelSequenceSettings* ExportLevelSequenceSettings = GetMutableDefault<UMetaHumanPerformanceExportLevelSequenceSettings>();
852 Записывает в ExportLevelSequenceSettings->PackagePath значение FPackageName::GetLongPackagePath(InPerformance->GetPathName())
853 Записывает в ExportLevelSequenceSettings->AssetName значение TEXT("LS_") + FPackageName::GetShortName(InPerformance->GetName())
854 Записывает в ExportLevelSequenceSettings->bExportCamera значение true
855 Записывает в ExportLevelSequenceSettings->bApplyLensDistortion значение false
856 Записывает в ExportLevelSequenceSettings->bMatchCameraAspectRatioToOriginalFootage значение false
857 Записывает в ExportLevelSequenceSettings->bExportDepthMesh значение false
858 Записывает в ExportLevelSequenceSettings->ExportRange значение EPerformanceExportRange::WholeSequence
859 Записывает в ExportLevelSequenceSettings->bKeepFrameRange значение true
861 Записывает в ExportLevelSequenceSettings->bExportVideoTrack значение CanExportVideoTrack(InPerformance)
862 Записывает в ExportLevelSequenceSettings->bExportDepthTrack значение CanExportDepthTrack(InPerformance)
863 Записывает в ExportLevelSequenceSettings->bExportAudioTrack значение CanExportAudioTrack(InPerformance)
864 Записывает в ExportLevelSequenceSettings->bExportIdentity значение CanExportIdentity(InPerformance)
866 Записывает в ExportLevelSequenceSettings->bExportImagePlane значение ExportLevelSequenceSettings->bExportVideoTrack
868 Если (ExportLevelSequenceSettings->bExportIdentity)
870   Записывает в ExportLevelSequenceSettings->bExportControlRigTrack значение InPerformance->ControlRigAssetReference.IsValid()
871   Записывает в ExportLevelSequenceSettings->bEnableControlRigHeadMovement значение CanExportHeadMovement(InPerformance) && InPerformance->HeadMovementMode == EPerformanceHeadMovementMode::ControlRig
872   Записывает в ExportLevelSequenceSettings->bExportTransformTrack значение InPerformance->HeadMovementMode == EPerformanceHeadMovementMode::TransformTrack
874 Иначе
876   Записывает в ExportLevelSequenceSettings->bExportControlRigTrack значение false
877   Записывает в ExportLevelSequenceSettings->bEnableControlRigHeadMovement значение false
880 Записывает в ExportLevelSequenceSettings->bEnableMetaHumanHeadMovement значение CanExportHeadMovement(InPerformance) && InPerformance->HeadMovementMode != EPerformanceHeadMovementMode::Disabled
882 Возвращает ExportLevelSequenceSettings
```

<a id="sym-482647"></a>

## UMetaHumanPerformanceExportUtils::ExportAnimationSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 885 · function

```
UAnimSequence * UMetaHumanPerformanceExportUtils::ExportAnimationSequence(UMetaHumanPerformance * InPerformance,UMetaHumanPerformanceExportAnimationSettings * InExportSettings)
```

AST с фрагментами · строки 885–1070

```
887 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::ExportAnimationSequence)
889 Если (InPerformance == nullptr)
891   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to export Animation Sequence. Performance is not valid")
892   Возвращает nullptr
896 Объявляет — const bool bHasUserExportSettings = InExportSettings != nullptr;
898 Если (InExportSettings == nullptr)
900   Записывает в InExportSettings значение GetExportAnimationSequenceSettings(InPerformance)
903 Если (InExportSettings->PackagePath.IsEmpty())
905   Записывает в InExportSettings->PackagePath значение FPackageName::GetLongPackagePath(InPerformance->GetPathName())
908 Если (InExportSettings->AssetName.IsEmpty() || !bHasUserExportSettings)
911   Записывает в InExportSettings->AssetName значение FString::Format(TEXT("AS_{0}"), { InPerformance->GetName() })
914 Объявляет — const FString PackagePath = InExportSettings->PackagePath;
915 Объявляет — const FString AssetName = InExportSettings->AssetName;
917 Объявляет — UAnimSequence* NewAnimSequence = nullptr;
919 Если (InExportSettings->bShowExportDialog)
921   Объявляет — bool bUseExisting = true;
922   Записывает в NewAnimSequence значение CreateAssetWithDialog<UAnimSequence>(AssetName, PackagePath, nullptr, LOCTEXT("SaveAssetDialogTitle", "Save Animation Sequence As"), bUseExisting)
924   Объявляет — const TSet<FString> AnimationCurves = InPerformance->GetAnimationCurveNames();
925   Если (NewAnimSequence != nullptr && !SMetaHumanPerformanceExportSettings::ShowSettingsDialog(InExportSettings, InPerformance, AnimationCurves, TAttribute<TObjectPtr<UObject>>::CreateLambda([InExportSettings] { return InExportSettings->TargetSkeletonOrSkeletalMesh; })))
927     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Export of Animation Sequence '%ls' has been cancelled", *NewAnimSequence->GetName())
928     Если (bUseExisting)
930       Вызывает DeleteAsset(NewAnimSequence)
933     Записывает в NewAnimSequence значение nullptr
936 Иначе
938   Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
939   Записывает в NewAnimSequence значение Cast<UAnimSequence>(AssetTools.CreateAsset(AssetName, PackagePath, UAnimSequence::StaticClass(), nullptr))
942 Если (NewAnimSequence != nullptr)
944   Записывает в InExportSettings->PackagePath значение FPackageName::GetLongPackagePath(NewAnimSequence->GetOutermost()->GetName())
945   Записывает в InExportSettings->AssetName значение NewAnimSequence->GetName()
947   Если (InExportSettings->bExportBody)
949     Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
950     Если (InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::PerformerSkeleton)
952       Если (!InExportSettings->SourceSkeletalMesh && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
954         Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
956         Перебор — for (const FFrameAnimationData& FrameAnimationData : InPerformance->AnimationData)
958           Если (!FrameAnimationData.RawBodyAnimationSMPLXShape.IsEmpty())
960             Записывает в InExportSettings->SourceSkeletalMesh значение BodyTracker.MakeMHSkeletalMesh(GetTransientPackage(), FrameAnimationData.RawBodyAnimationSMPLXShape)
961             Выходит из ближайшего цикла или switch — break;
967       Если (!InExportSettings->SourceSkeletalMesh)
969         Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Cannot export body animation to the Performer Skeleton: SourceSkeletalMesh is null. " "Populate InExportSettings->SourceSkeletalMesh before calling ExportAnimationSequence " "(the editor toolkit does this automatically from the body tracker actor).")
973         Возвращает nullptr
976       Записывает в SkeletalMesh значение InExportSettings->SourceSkeletalMesh
978     Иначе
978       Если (InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::Raw)
980         Если (!InExportSettings->SMPLSourceSkeletalMesh && IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanBodyTrackerInterface::GetModularFeatureName()))
982           Объявляет — IMetaHumanBodyTrackerInterface& BodyTracker = IModularFeatures::Get().GetModularFeature<IMetaHumanBodyTrackerInterface>(IMetaHumanBodyTrackerInterface::GetModularFeatureName());
984           Перебор — for (const FFrameAnimationData& FrameAnimationData : InPerformance->AnimationData)
986             Если (!FrameAnimationData.RawBodyAnimationSMPLXShape.IsEmpty())
988               Записывает в InExportSettings->SMPLSourceSkeletalMesh значение BodyTracker.MakeSMPLSkeletalMesh(GetTransientPackage(), FrameAnimationData.RawBodyAnimationSMPLXShape)
989               Выходит из ближайшего цикла или switch — break;
994         Если (!InExportSettings->SMPLSourceSkeletalMesh)
996           Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Cannot export Raw body animation: SMPLSourceSkeletalMesh is null. " "Populate InExportSettings->SMPLSourceSkeletalMesh before calling ExportAnimationSequence " "(the editor toolkit does this automatically from the body tracker actor).")
1000           Возвращает nullptr
1003         Записывает в SkeletalMesh значение InExportSettings->SMPLSourceSkeletalMesh
1006     Если (SkeletalMesh)
1008       Объявляет — FString SourceSkelMeshName = InExportSettings->AssetName;
1009       Вызывает SourceSkelMeshName.RemoveFromStart(TEXT("AS_"))
1010       Записывает в SourceSkelMeshName значение TEXT("SK_") + SourceSkelMeshName
1012       Объявляет — UPackage* Package = CreatePackage(*(InExportSettings->PackagePath + TEXT("/") + SourceSkelMeshName));
1014       Объявляет — USkeletalMesh* SourceSkeletalMeshCopy = DuplicateObject<USkeletalMesh>(SkeletalMesh, Package, *SourceSkelMeshName);
1015       Вызывает SourceSkeletalMeshCopy->SetFlags(RF_Public | RF_Standalone)
1016       Вызывает SourceSkeletalMeshCopy->Modify()
1018       Вызывает SourceSkeletalMeshCopy->MarkPackageDirty()
1020       Если (InExportSettings->bAutoSaveAnimSequence)
1022         Вызывает UEditorLoadingAndSavingUtils::SavePackages({ Package }, false)
1025       Записывает в InExportSettings->TargetSkeletonOrSkeletalMesh значение SourceSkeletalMeshCopy
1029   Объявляет — USkeletalMesh* TargetSkeletalMesh = Cast<USkeletalMesh>(InExportSettings->TargetSkeletonOrSkeletalMesh);
1030   Объявляет — USkeleton* TargetSkeleton = InExportSettings->GetTargetSkeleton();
1033   Если (TargetSkeletalMesh != nullptr)
1035     Записывает в TargetSkeleton значение TargetSkeletalMesh->GetSkeleton()
1038   Если (TargetSkeleton != nullptr)
1040     Вызывает NewAnimSequence->SetSkeleton(TargetSkeleton)
1041     Если (TargetSkeletalMesh != nullptr)
1043       Вызывает NewAnimSequence->SetPreviewMesh(TargetSkeletalMesh)
1045     Вызывает NewAnimSequence->GetController().InitializeModel()
1046     Вызывает NewAnimSequence->MarkPackageDirty()
1049     Вызывает InPerformance->CalculateReferenceFramePose()
1051     Если (InExportSettings->bExportBody && InExportSettings->ExportSkeleton != EPerformanceExportSkeleton::Raw)
1054       Вызывает PromptBodyCompatibilitySkeleton(TargetSkeleton)
1057     Вызывает RecordAnimationSequence({ NewAnimSequence }, InPerformance, InExportSettings)
1059   Иначе
1061     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to create Animation Sequence '%ls/%ls due to invalid target Skeleton'", *PackagePath, *AssetName)
1064 Иначе
1066   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to create Animation Sequence '%ls/%ls'", *PackagePath, *AssetName)
1069 Возвращает NewAnimSequence
```

<a id="sym-482648"></a>

## UMetaHumanPerformanceExportUtils::ExportAnimationSequence::__anon08dd54b00402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 925 · function

```
UMetaHumanPerformanceExportUtils::ExportAnimationSequence::__anon08dd54b00402
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — [InExportSettings]
925 Возвращает InExportSettings->TargetSkeletonOrSkeletalMesh
```

<a id="sym-482649"></a>

## GetComponentByNameOrClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 1073 · function

```
TComp * GetComponentByNameOrClass(AActor * InActor,const FName & InComponentName)
```

AST · строки 1073–1099

```
1075 Если (InActor != nullptr)
1077   Если (InComponentName != NAME_None)
1079     Объявляет — TInlineComponentArray<TComp*> Components;
1080     Вызывает InActor->GetComponents(Components)
1082     Объявляет — TComp** FoundComponent = Components.FindByPredicate([&InComponentName](const TComp* Comp) { return Comp->GetFName() == InComponentName; });
1087     Если (FoundComponent != nullptr)
1089       Возвращает *FoundComponent
1092   Иначе
1094     Возвращает InActor->FindComponentByClass<TComp>()
1098 Возвращает nullptr
```

<a id="sym-482650"></a>

## GetComponentByNameOrClass::__anon08dd54b00502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 1083 · function

```
GetComponentByNameOrClass::__anon08dd54b00502(const TComp* Comp)
```

Лямбда AST · строки 1083–1085

```
1082 Захват лямбды — [&InComponentName]
1084 Возвращает Comp->GetFName() == InComponentName
```

<a id="sym-482651"></a>

## UMetaHumanPerformanceExportUtils::BakeControlRigTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 1101 · function

```
void UMetaHumanPerformanceExportUtils::BakeControlRigTrack(const FBakeControlRigTrackParams & InParams)
```

AST с фрагментами · строки 1101–1242

```
1103 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::BakeControlRigTrack)
1105 Вызывает check(InParams.LevelSequence)
1106 Вызывает check(InParams.Performance)
1107 Вызывает check(InParams.ExportSettings)
1108 Вызывает check(InParams.ObjectToBind)
1109 Вызывает check(InParams.Binding.IsValid())
1111 Если (InParams.ControlRigClass)
1113   Объявляет — UMovieScene* MovieScene = InParams.LevelSequence->GetMovieScene();
1114   Объявляет — const int32 ProcessingLimitStartFrame = InParams.Performance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value;
1116   Если (UMovieSceneControlRigParameterTrack* ControlRigTrack = MovieScene->AddTrack<UMovieSceneControlRigParameterTrack>(InParams.Binding))
1118     Объявляет — FString ControlRigObjectName = InParams.ControlRigClass->GetName();
1119     Вызывает ControlRigObjectName.RemoveFromEnd(TEXT("_C"))
1121     Объявляет — UControlRig* ControlRig = NewObject<UControlRig>(ControlRigTrack, InParams.ControlRigClass, FName{ *ControlRigObjectName }, RF_Transactional);
1122     Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
1123     Вызывает ControlRig->GetObjectBinding()->BindToObject(InParams.ObjectToBind)
1124     Вызывает ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, ControlRig->GetObjectBinding()->GetBoundObject())
1125     Вызывает ControlRig->Initialize()
1126     Вызывает ControlRig->Evaluate_AnyThread()
1128     Вызывает ControlRigTrack->Modify()
1129     Вызывает ControlRigTrack->SetTrackName(FName{ *ControlRigObjectName })
1130     Вызывает ControlRigTrack->SetDisplayName(FText::FromString(ControlRigObjectName))
1132     Объявляет — constexpr bool bSequencerOwnsControlRig = true;
1133     Объявляет — UMovieSceneControlRigParameterSection* ControlRigSection = CastChecked<UMovieSceneControlRigParameterSection>(ControlRigTrack->CreateControlRigSection(0, ControlRig, bSequencerOwnsControlRig));
1134     Вызывает ControlRigSection->Modify()
1137     Объявляет — const TArray64<FFrameAnimationData>& AnimationData = InParams.Performance->AnimationData;
1138     Объявляет — const FTransform ReferenceTransform = InParams.Performance->CalculateReferenceFramePose();
1139     Цикл — for (int32 AnimationFrameIndex = 0; AnimationFrameIndex < AnimationData.Num(); ++AnimationFrameIndex)
1141       Если (AnimationData[AnimationFrameIndex].ContainsData(EFrameAnimationDataType::Face))
1143         Вызывает UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData(InParams.Performance, InParams.LevelSequence, AnimationFrameIndex + ProcessingLimitStartFrame, ControlRigSection, ReferenceTransform, InParams.Performance->GetExcludedFrame(AnimationFrameIndex + ProcessingLimitStartFrame + 1) == EFrameRangeType::None ? InParams.ExportSettings->CurveInterpolation.GetValue() : ERichCurveInterpMode::RCIM_Linear, ControlRig, FVector::ZeroVector)
1154     Вызывает UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled(ControlRigTrack, InParams.bEnableHeadMovementSwitch)
1156     Если (InParams.ExportSettings->ExportRange == EPerformanceExportRange::ProcessingRange && !InParams.ExportSettings->bKeepFrameRange)
1158       Вызывает ControlRigSection->MoveSection(-InParams.ProcessingRange.GetLowerBoundValue())
1161     Если (InParams.ExportSettings->bRemoveRedundantKeys)
1163       Объявляет — FKeyDataOptimizationParams OptimizationParams;
1164       Записывает в OptimizationParams.Tolerance значение UE_KINDA_SMALL_NUMBER
1166       Объявляет — TArray<FRigControlElement*> Controls;
1167       Вызывает ControlRig->GetControlsInOrder(Controls)
1168       Объявляет — URigHierarchy* RigHierarchy = ControlRig->GetHierarchy();
1169       Вызывает check(RigHierarchy)
1171       Объявляет — auto OptimizeFloatChannels = [&ControlRigSection, &OptimizationParams](int32 InStartChannelIndex, int32 InNumChannels) { for (int32 ChannelIndex = InStartChannelIndex; ChannelIndex < InStartChannelIndex + InNumChannels; ++ChannelIndex) { if (FMovieSceneFloatChannel* FloatChannel = ControlRigSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(ChannelIndex)) { FloatChannel->Optimize(OptimizationParams); if (AreAllFloatChannelKeysDefault(FloatChannel)) { // Redundant keys - remove all keys and just keep default float DefaultValue = FloatChannel->GetDefault().GetValue(); FloatChannel->Reset(); FloatChannel->SetDefault(DefaultValue); } } } };
1190       Перебор — for (FRigControlElement* ControlElement : Controls)
1192         Если (RigHierarchy->IsAnimatable(ControlElement))
1194           Если (FChannelMapInfo* ChannelIndexInfo = ControlRigSection->ControlChannelMap.Find(ControlElement->GetFName()))
1196             Объявляет — int32 ChannelIndex = ChannelIndexInfo->ChannelIndex;
1197             Выбор ветви — switch (ControlElement->Settings.ControlType)
1199               Ветка ERigControlType::Float
1201                 Вызывает OptimizeFloatChannels(ChannelIndex, 1)
1202                 Выходит из ближайшего цикла или switch — break;
1204               Ветка ERigControlType::Vector2D
1206                 Вызывает OptimizeFloatChannels(ChannelIndex, 2)
1207                 Выходит из ближайшего цикла или switch — break;
1209               Ветка ERigControlType::Position
1210               Ветка ERigControlType::Scale
1211               Ветка ERigControlType::Rotator
1213                 Вызывает OptimizeFloatChannels(ChannelIndex, 3)
1214                 Выходит из ближайшего цикла или switch — break;
1216               Ветка ERigControlType::TransformNoScale
1218                 Вызывает OptimizeFloatChannels(ChannelIndex, 6)
1219                 Выходит из ближайшего цикла или switch — break;
1221               Ветка ERigControlType::Transform
1222               Ветка ERigControlType::EulerTransform
1224                 Вызывает OptimizeFloatChannels(ChannelIndex, 9)
1225                 Выходит из ближайшего цикла или switch — break;
1233   Иначе
1235     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to add new Control Rig track in the Level Sequence '%ls'", *(InParams.LevelSequence->GetName()))
1238 Иначе
1240   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to obtain Control Rig Blueprint class '%ls'", *InParams.Performance->ControlRigAssetReference.GetName())
```

<a id="sym-482652"></a>

## UMetaHumanPerformanceExportUtils::BakeControlRigTrack::__anon08dd54b00602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 1172 · function

```
UMetaHumanPerformanceExportUtils::BakeControlRigTrack::__anon08dd54b00602(int32 InStartChannelIndex, int32 InNumChannels)
```

Лямбда AST · строки 1172–1188

```
1171 Захват лямбды — [&ControlRigSection, &OptimizationParams]
1173 Цикл — for (int32 ChannelIndex = InStartChannelIndex; ChannelIndex < InStartChannelIndex + InNumChannels; ++ChannelIndex)
1175   Если (FMovieSceneFloatChannel* FloatChannel = ControlRigSection->GetChannelProxy().GetChannel<FMovieSceneFloatChannel>(ChannelIndex))
1177     Вызывает FloatChannel->Optimize(OptimizationParams)
1179     Если (AreAllFloatChannelKeysDefault(FloatChannel))
1182       Объявляет — float DefaultValue = FloatChannel->GetDefault().GetValue();
1183       Вызывает FloatChannel->Reset()
1184       Вызывает FloatChannel->SetDefault(DefaultValue)
```

<a id="sym-482653"></a>

## UMetaHumanPerformanceExportUtils::ExportLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 1244 · function

```
ULevelSequence * UMetaHumanPerformanceExportUtils::ExportLevelSequence(UMetaHumanPerformance * InPerformance,UMetaHumanPerformanceExportLevelSequenceSettings * InExportSettings)
```

AST с фрагментами · строки 1244–2060

```
1246 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::ExportLevelSequence)
1248 Если (InPerformance == nullptr)
1250   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Invalid Performance passed to ExportLevelSequence")
1251   Возвращает nullptr
1255 Объявляет — const bool bHasUserExportSettings = InExportSettings != nullptr;
1257 Если (InExportSettings == nullptr)
1259   Записывает в InExportSettings значение GetExportLevelSequenceSettings(InPerformance)
1262 Если (InExportSettings->PackagePath.IsEmpty())
1264   Записывает в InExportSettings->PackagePath значение FPackageName::GetLongPackagePath(InPerformance->GetPathName())
1267 Если (InExportSettings->AssetName.IsEmpty() || !bHasUserExportSettings)
1270   Записывает в InExportSettings->AssetName значение TEXT("LS_") + FPackageName::GetShortName(InPerformance->GetName())
1273 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
1276 Объявляет — TArray<UFactory*> Factories = AssetTools.GetNewAssetFactories();
1277 Объявляет — UFactory** LevelSequenceFactory = Factories.FindByPredicate([](const UFactory* InFactory) { return InFactory->GetSupportedClass() == ULevelSequence::StaticClass(); });
1281 Вызывает check(LevelSequenceFactory && *LevelSequenceFactory)
1283 Объявляет — ULevelSequence* NewLevelSequence = nullptr;
1284 Если (InExportSettings->bShowExportDialog)
1286   Объявляет — bool bUseExisting = false;
1287   Записывает в NewLevelSequence значение CreateAssetWithDialog<ULevelSequence>(InExportSettings->AssetName, InExportSettings->PackagePath, *LevelSequenceFactory, LOCTEXT("SaveLevelSequenceAssetDialogTitle", "Save Level Sequence As"), bUseExisting)
1288   Если (NewLevelSequence == nullptr)
1290     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to create new Level Sequence named '%ls'", *(InExportSettings->PackagePath / InExportSettings->AssetName))
1291     Возвращает nullptr
1294   Если (!SMetaHumanPerformanceExportSettings::ShowSettingsDialog(InExportSettings, InPerformance))
1296     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Export of Level Sequence '%ls' has been cancelled", *NewLevelSequence->GetName())
1297     Если (bUseExisting)
1299       Вызывает DeleteAsset(NewLevelSequence)
1301     Возвращает nullptr
1304 Иначе
1306   Записывает в NewLevelSequence значение Cast<ULevelSequence>(AssetTools.CreateAsset(InExportSettings->AssetName, InExportSettings->PackagePath, ULevelSequence::StaticClass(), *LevelSequenceFactory))
1308   Если (NewLevelSequence == nullptr)
1310     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Failed to create new Level Sequence asset named '%ls'", *(InExportSettings->PackagePath / InExportSettings->AssetName))
1311     Возвращает nullptr
1315 Объявляет — UMovieScene* NewMovieScene = NewLevelSequence->GetMovieScene();
1316 Вызывает check(NewMovieScene)
1317 Объявляет — UMovieSceneSequence* MovieSceneSequence = Cast<UMovieSceneSequence>(NewLevelSequence);
1330 Объявляет — float AmountOfWork = 7.0f;
1331 Если (InExportSettings->bExportControlRigTrack)
1333   Обновляет AmountOfWork операцией += с 1.0f
1335 Если (InExportSettings->TargetMetaHumanClass != nullptr)
1337   Обновляет AmountOfWork операцией += с 2.0f
1340 Объявляет — FScopedSlowTask ExportLevelSequenceTask{ AmountOfWork, LOCTEXT("ExportLevelSequence", "Exporting Level Sequence...") };
1341 Вызывает ExportLevelSequenceTask.MakeDialog()
1343 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f)
1345 Объявляет — USkeletalMeshComponent* IdentityFaceComponent = nullptr;
1349 Объявляет — FTransform ReferenceFramePose = InPerformance->CalculateReferenceFramePose();
1351 Объявляет — FTransform OffsetTransform;
1352 Объявляет — FName NoseBoneName = "FACIAL_C_12IPV_NoseTip2";
1353 Объявляет — const float DefaultNoseHeight = 145.98f;
1354 Объявляет — float IdentityNosePositionZ = DefaultNoseHeight;
1355 Объявляет — float IdentityNosePositionY = 0.0;
1356 Если (CanExportIdentity(InPerformance))
1358   Объявляет — UMetaHumanIdentityFace* Face = InPerformance->Identity->FindPartOfClass<UMetaHumanIdentityFace>();
1359   Записывает в IdentityFaceComponent значение Face->RigComponent
1361   Объявляет — FVector IdentityNosePosition = UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(IdentityFaceComponent, NoseBoneName);
1362   Записывает в IdentityNosePositionZ значение IdentityNosePosition.Z
1363   Записывает в IdentityNosePositionY значение IdentityNosePosition.Y
1365   Объявляет — const FVector LocalOffset(0.0, 0.0, IdentityNosePositionZ);
1366   Вызывает OffsetTransform.SetTranslation( ReferenceFramePose.TransformVectorNoScale(LocalOffset) )
1370 Иначе
1372   Записывает в OffsetTransform значение FTransform{ FVector{ 0.0, 0.0, DefaultNoseHeight } }
1376 Если (ReferenceFramePose.Equals(FTransform::Identity))
1379   Вызывает ReferenceFramePose.SetTranslation(FVector(50.0, 0.0, -OffsetTransform.GetTranslation().Z))
1380   Вызывает ReferenceFramePose.SetRotation(FQuat(FRotator(0.0, 90.0, 0.0)))
1383 Объявляет — TObjectPtr<UFootageCaptureData> FootageCaptureData = InPerformance->FootageCaptureData;
1386 Объявляет — TObjectPtr<class UImgMediaSource> ImageSequence = GetCaptureFootage(InPerformance, false);
1387 Объявляет — TObjectPtr<class UImgMediaSource> DepthSequence = GetCaptureFootage(InPerformance, true);
1389 Объявляет — FTimecode ImageTimecode = FTimecode();
1390 Объявляет — FTimecode DepthTimecode = FTimecode();
1392 Если (ImageSequence)
1394   Записывает в ImageTimecode значение UImageSequenceTimecodeUtils::GetTimecode(ImageSequence)
1397 Если (DepthSequence)
1399   Записывает в DepthTimecode значение UImageSequenceTimecodeUtils::GetTimecode(DepthSequence)
1403 Объявляет — const FFrameRate SourceRate = (ImageSequence && ImageSequence->FrameRateOverride.IsValid()) ? ImageSequence->FrameRateOverride : NewMovieScene->GetDisplayRate();
1404 Объявляет — const FFrameRate TargetRate = NewMovieScene->GetTickResolution();
1405 Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges = InPerformance->GetMediaFrameRanges();
1406 Перебор — for (TPair<TWeakObjectPtr<UObject>, TRange<FFrameNumber>>& MediaFrameRangePair : MediaFrameRanges)
1408   Объявляет — TRange<FFrameNumber>& FrameRange = MediaFrameRangePair.Value;
1409   Вызывает FrameRange.SetLowerBoundValue(FFrameRate::TransformTime(FrameRange.GetLowerBoundValue(), SourceRate, TargetRate).FrameNumber)
1410   Вызывает FrameRange.SetUpperBoundValue(FFrameRate::TransformTime(FrameRange.GetUpperBoundValue(), SourceRate, TargetRate).FrameNumber)
1413 Объявляет — const TRange<FFrameNumber> ProcessingRange(FFrameRate::TransformTime(FFrameTime((int32)InPerformance->StartFrameToProcess), SourceRate, TargetRate).FrameNumber, FFrameRate::TransformTime(FFrameTime((int32)InPerformance->EndFrameToProcess), SourceRate, TargetRate).FrameNumber);
1416 Объявляет — const FFrameRate TickRate = NewMovieScene->GetTickResolution();
1417 Объявляет — TRange<FFrameNumber> PlaybackRange = ProcessingRange;
1418 Объявляет — TRange<FFrameNumber> ViewRange = ProcessingRange;
1419 Если (InExportSettings->ExportRange == EPerformanceExportRange::ProcessingRange)
1421   Если (!InExportSettings->bKeepFrameRange)
1423     Вызывает PlaybackRange.SetLowerBoundValue(0)
1424     Вызывает PlaybackRange.SetUpperBoundValue(ProcessingRange.GetUpperBoundValue() - ProcessingRange.GetLowerBoundValue())
1427   Записывает в ViewRange значение PlaybackRange
1429 Иначе
1429   Если (InExportSettings->ExportRange == EPerformanceExportRange::WholeSequence)
1431     Объявляет — const TRange<FFrameNumber>& ProcessingLimitRange = InPerformance->GetProcessingLimitFrameRange();
1432     Вызывает ViewRange.SetLowerBoundValue(FFrameRate::TransformTime(ProcessingLimitRange.GetLowerBoundValue(), SourceRate, TickRate).FrameNumber)
1433     Вызывает ViewRange.SetUpperBoundValue(FFrameRate::TransformTime(ProcessingLimitRange.GetUpperBoundValue(), SourceRate, TickRate).FrameNumber)
1436 Вызывает NewMovieScene->SetPlaybackRange(PlaybackRange)
1437 Вызывает NewMovieScene->SetDisplayRate(SourceRate)
1439 Объявляет — constexpr float ViewTimeOffset = 0.1f;
1440 Объявляет — FMovieSceneEditorData& EditorData = NewMovieScene->GetEditorData();
1441 Записывает в EditorData.ViewStart значение TickRate.AsSeconds(ViewRange.GetLowerBoundValue()) - ViewTimeOffset
1442 Записывает в EditorData.ViewEnd значение TickRate.AsSeconds(ViewRange.GetUpperBoundValue()) + ViewTimeOffset
1443 Записывает в EditorData.WorkStart значение EditorData.ViewStart
1444 Записывает в EditorData.WorkEnd значение EditorData.ViewEnd
1448 Объявляет — const FString NewLevelSequencerAssetsPackagePath = NewLevelSequence->GetOuter()->GetName() + TEXT("_Assets");
1451 Объявляет — UMetaHumanFootageComponent* TempFootageComponent = nullptr;
1454 Если (InExportSettings->bExportVideoTrack || InExportSettings->bExportImagePlane)
1456   Записывает в TempFootageComponent значение NewObject<UMetaHumanFootageComponent>(GetTransientPackage())
1457   Вызывает check(TempFootageComponent)
1459   Если (FootageCaptureData)
1461     Если (FootageCaptureData->CameraCalibrations.IsEmpty())
1463       Объявляет — int32 NumImageFrames = 0;
1464       Объявляет — FIntVector2 ImDims;
1465       Если (FImageSequenceUtils::GetImageSequenceInfoFromAsset(ImageSequence, ImDims, NumImageFrames))
1467         Вызывает TempFootageComponent->SetFootageResolution(FVector2D(ImDims[0], ImDims[1]))
1470     Иначе
1472       Вызывает TempFootageComponent->SetCameraCalibration(FootageCaptureData->CameraCalibrations[0])
1475   Вызывает TempFootageComponent->SetCamera(InPerformance->Camera)
1476   Вызывает TempFootageComponent->ShowColorChannel(EABImageViewMode::A)
1480 Объявляет — const int32 ProcessingLimitStartFrame = InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value;
1481 Объявляет — FFrameNumber ImageStartTime = FFrameRate::TransformTime(FFrameTime(ProcessingLimitStartFrame), SourceRate, TargetRate).FrameNumber;
1482 Объявляет — FFrameNumber ImageEndTime = FFrameRate::TransformTime(FFrameTime((int32)InPerformance->GetProcessingLimitFrameRange().GetUpperBoundValue().Value), SourceRate, TargetRate).FrameNumber;
1486 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("ExportTargetMetaHuman", "Exporting Target MetaHuman"))
1487 Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> TransientPlaybackState = MovieSceneHelpers::CreateTransientSharedPlaybackState(GEditor->GetEditorWorldContext().World(), MovieSceneSequence);
1489 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
1490 Записывает в CreateBindingParams.bSpawnable значение true
1491 Записывает в CreateBindingParams.bAllowCustomBinding значение true
1493 Если (InExportSettings->TargetMetaHumanClass != nullptr)
1495   Объявляет — const FGuid MetaHumanBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieSceneSequence, InExportSettings->TargetMetaHumanClass, CreateBindingParams);
1496   Вызывает check(MetaHumanBinding.IsValid())
1498   Вызывает check(MovieSceneHelpers::SupportsObjectTemplate(MovieSceneSequence, MetaHumanBinding, TransientPlaybackState))
1499   Объявляет — AActor* MetaHumanActor = CastChecked<AActor>(MovieSceneHelpers::GetObjectTemplate(MovieSceneSequence, MetaHumanBinding, TransientPlaybackState, 0));
1501   Если (MetaHumanActor)
1504     Объявляет — bool bInformEngineOfWorld = false;
1505     Объявляет — bool bAddToRoot = false;
1506     Объявляет — UWorld* TempWorld = UWorld::CreateWorld(EWorldType::Editor, bInformEngineOfWorld, MakeUniqueObjectName(GetTransientPackage(), UWorld::StaticClass(), TEXT("MetahumanExportUtilsSpawner")), GetTransientPackage(), bAddToRoot);
1507     Вызывает check(TempWorld)
1509     Объявляет — FActorSpawnParameters SpawnInfo;
1510     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1511     Записывает в SpawnInfo.bNoFail значение true
1512     Записывает в SpawnInfo.bTemporaryEditorActor значение true
1513     Записывает в SpawnInfo.ObjectFlags значение RF_Transactional | RF_Standalone
1515     Если (AActor* SpawnedMetaHuman = TempWorld->SpawnActor<AActor>(MetaHumanActor->GetClass(), SpawnInfo))
1518       Вызывает Add3DTransformTrackToBinding(NewMovieScene, MetaHumanBinding, ReferenceFramePose * OffsetTransform)
1521       Если (USkeletalMeshComponent* FaceComponent = GetComponentByNameOrClass<USkeletalMeshComponent>(SpawnedMetaHuman, MetaHumanFaceComponentName))
1524         Объявляет — FVector MHNosePosition = UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(FaceComponent, NoseBoneName);
1525         Объявляет — const FVector Offset(0.0, MHNosePosition.Y - IdentityNosePositionY, MHNosePosition.Z - IdentityNosePositionZ);
1526         Объявляет — FTransform MHNoseOffset;
1527         Вызывает MHNoseOffset.SetTranslation( ReferenceFramePose.TransformVectorNoScale(Offset) )
1532         Записывает в OffsetTransform значение OffsetTransform * MHNoseOffset
1534       Иначе
1536         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Unable to update offset transform. Failed to find '%ls' component in spawned class '%ls'", *MetaHumanFaceComponentName.ToString(), *InExportSettings->TargetMetaHumanClass->GetName())
1540       Вызывает SpawnedMetaHuman->Rename(nullptr, NewMovieScene)
1541       Вызывает MovieSceneHelpers::SetObjectTemplate(MovieSceneSequence, MetaHumanBinding, SpawnedMetaHuman, TransientPlaybackState)
1544       Если (USkeletalMeshComponent* FaceComponent = GetComponentByNameOrClass<USkeletalMeshComponent>(SpawnedMetaHuman, MetaHumanFaceComponentName))
1547         Объявляет — FGuid FaceComponentGuid = BindActorComponentToParentActorInLevelSequence<USkeletalMeshComponent>(NewLevelSequence, *FaceComponent, MetaHumanBinding, SpawnedMetaHuman);
1548         Вызывает check(FaceComponentGuid.IsValid())
1551         Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("BakeFaceControlRig", "Baking MetaHuman Face Control Rig"))
1553         Объявляет — UClass* FaceControlRigClass = GetDefaultControlRigClass(FaceComponent);
1554         Вызывает BakeControlRigTrack({ .Performance = InPerformance, .ExportSettings = InExportSettings, .ProcessingRange = ProcessingRange, .LevelSequence = NewLevelSequence, .ControlRigClass = FaceControlRigClass, .Binding = FaceComponentGuid, .ObjectToBind = FaceComponent, .bEnableHeadMovementSwitch = false })
1565       Иначе
1567         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to find '%ls' component in spawned class '%ls'", *MetaHumanFaceComponentName.ToString(), *InExportSettings->TargetMetaHumanClass->GetName())
1570       Если (USkeletalMeshComponent* BodyComponent = GetComponentByNameOrClass<USkeletalMeshComponent>(SpawnedMetaHuman, MetaHumanBodyComponentName))
1572         Объявляет — FGuid BodyComponentGuid = BindActorComponentToParentActorInLevelSequence<USkeletalMeshComponent>(NewLevelSequence, *BodyComponent, MetaHumanBinding, SpawnedMetaHuman);
1573         Вызывает check(BodyComponentGuid.IsValid())
1575         Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("BakeBodyControlRig", "Baking MetaHuman Body Control Rig"))
1577         Объявляет — UClass* BodyControlRigClass = GetDefaultControlRigClass(BodyComponent);
1578         Объявляет — bool bEnableHeadMovement = InExportSettings->bEnableMetaHumanHeadMovement && CanExportHeadMovement(InPerformance);
1580         Вызывает BakeControlRigTrack({ .Performance = InPerformance, .ExportSettings = InExportSettings, .ProcessingRange = ProcessingRange, .LevelSequence = NewLevelSequence, .ControlRigClass = BodyControlRigClass, .Binding = BodyComponentGuid, .ObjectToBind = BodyComponent, .bEnableHeadMovementSwitch = !!bEnableHeadMovement })
1591       Иначе
1593         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to find '%ls' component in spawned class '%ls'", *MetaHumanBodyComponentName.ToString(), *InExportSettings->TargetMetaHumanClass->GetName())
1596     Иначе
1598       Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to spawn Actor of class '%ls'", *InExportSettings->TargetMetaHumanClass->GetName())
1602     Вызывает TempWorld->ClearWorldComponents()
1603     Вызывает TempWorld->CleanupWorld()
1605   Иначе
1607     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to spawn Actor of class '%ls' in the Level", *InExportSettings->TargetMetaHumanClass->GetName())
1611 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("ExportIdentity", "Exporting MetaHuman Identity"))
1613 Если (InExportSettings->bExportIdentity)
1615   Если (CanExportIdentity(InPerformance))
1617     Объявляет — const FGuid IdentityActorBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieSceneSequence, ASkeletalMeshActor::StaticClass(), CreateBindingParams);
1618     Вызывает check(IdentityActorBinding.IsValid())
1620     Объявляет — FMovieScenePossessable* IdentityPossessable = NewMovieScene->FindPossessable(IdentityActorBinding);
1621     Вызывает check(IdentityPossessable)
1622     Вызывает IdentityPossessable->SetName(InPerformance->Identity->GetName())
1624     Вызывает check(MovieSceneHelpers::SupportsObjectTemplate(MovieSceneSequence, IdentityActorBinding, TransientPlaybackState))
1626     Объявляет — ASkeletalMeshActor* IdentityActor = CastChecked<ASkeletalMeshActor>(MovieSceneHelpers::GetObjectTemplate(MovieSceneSequence, IdentityActorBinding, TransientPlaybackState, 0));
1627     Вызывает check(IdentityActor)
1629     Вызывает IdentityActor->GetSkeletalMeshComponent()->SetSkeletalMesh(IdentityFaceComponent->GetSkeletalMeshAsset())
1630     Вызывает IdentityActor->GetSkeletalMeshComponent()->UpdateBounds()
1632     Вызывает Add3DTransformTrackToBinding(NewMovieScene, IdentityActorBinding, ReferenceFramePose * OffsetTransform)
1633     Вызывает NewMovieScene->AddTrack<UMovieSceneSkeletalAnimationTrack>(IdentityActorBinding)
1635     Если (InExportSettings->bExportControlRigTrack)
1637       Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("BakeIdentityControlRig", "Baking Identity Control Rig"))
1639       Объявляет — bool bEnableHeadMovement = InExportSettings->bEnableControlRigHeadMovement && CanExportHeadMovement(InPerformance);
1641       Если (UClass* IdentityControlRigClass = InPerformance->ControlRigAssetReference.GetRigClass())
1643         Вызывает BakeControlRigTrack({ .Performance = InPerformance, .ExportSettings = InExportSettings, .ProcessingRange = ProcessingRange, .LevelSequence = NewLevelSequence, .ControlRigClass = IdentityControlRigClass, .Binding = IdentityActorBinding, .ObjectToBind = IdentityActor, .bEnableHeadMovementSwitch = !!bEnableHeadMovement })
1656     Если (InExportSettings->bExportTransformTrack)
1658       Если (UMovieScene3DTransformTrack* TransformTrack = NewMovieScene->FindTrack<UMovieScene3DTransformTrack>(IdentityActorBinding))
1660         Вызывает check(!TransformTrack->GetAllSections().IsEmpty())
1662         Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(TransformTrack->GetAllSections()[0]);
1663         Вызывает check(TransformSection)
1666         Объявляет — const TArray64<FFrameAnimationData>& AnimationData = InPerformance->AnimationData;
1667         Цикл — for (int32 AnimationFrameIndex = 0; AnimationFrameIndex < AnimationData.Num(); ++AnimationFrameIndex)
1669           Если (AnimationData[AnimationFrameIndex].ContainsData(EFrameAnimationDataType::Face))
1671             Вызывает BakeTransformAnimationData(InPerformance, NewLevelSequence, AnimationFrameIndex + ProcessingLimitStartFrame, TransformSection, InPerformance->GetExcludedFrame(AnimationFrameIndex + ProcessingLimitStartFrame + 1) == EFrameRangeType::None ? InExportSettings->CurveInterpolation.GetValue() : ERichCurveInterpMode::RCIM_Linear, OffsetTransform)
1675         Если (InExportSettings->ExportRange == EPerformanceExportRange::ProcessingRange && !InExportSettings->bKeepFrameRange)
1677           Вызывает TransformSection->MoveSection(-ProcessingRange.GetLowerBoundValue())
1680       Иначе
1682         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to add new Transform track in the Level Sequence '%ls'", *InExportSettings->AssetName)
1686   Иначе
1688     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Export identity was set no valid identity was found in '%ls'. Skipping identity export", *InExportSettings->AssetName)
1692 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("ExportVideoTrack", "Exporting Video Track"))
1694 Если (InExportSettings->bExportVideoTrack)
1696   Если (CanExportVideoTrack(InPerformance))
1698     Если (UMovieSceneMediaTrack* NewVideoTrack = NewMovieScene->AddTrack<UMovieSceneMediaTrack>())
1700       Вызывает NewVideoTrack->SetDisplayName(LOCTEXT("VideoSequenceTrack", "Video"))
1704       Объявляет — UMovieSceneMediaSection* NewVideoSection = NewObject<UMovieSceneMediaSection>(NewVideoTrack, NAME_None, RF_Transactional);
1705       Записывает в NewVideoSection->TimecodeSource значение ImageTimecode
1706       Записывает в NewVideoSection->MediaSource значение ImageSequence
1708       Если (InExportSettings->ExportRange == EPerformanceExportRange::ProcessingRange)
1710         Вызывает NewVideoSection->SetRange(ProcessingRange)
1711         Записывает в NewVideoSection->StartFrameOffset значение ProcessingRange.GetLowerBoundValue() - ImageStartTime
1713         Если (!InExportSettings->bKeepFrameRange)
1715           Вызывает NewVideoSection->MoveSection(-ProcessingRange.GetLowerBoundValue())
1718       Иначе
1720         Если (TRange<FFrameNumber>* FoundVideoFrameRange = MediaFrameRanges.Find(ImageSequence))
1722           Вызывает NewVideoSection->SetRange(*FoundVideoFrameRange)
1724         Иначе
1726           Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to determine frame range for the video media track")
1730       Вызывает NewVideoTrack->AddSection(*NewVideoSection)
1732       Если (InExportSettings->bExportImagePlane)
1734         Объявляет — const FGuid FootageActorBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieSceneSequence, AStaticMeshActor::StaticClass(), CreateBindingParams);
1735         Вызывает check(FootageActorBinding.IsValid())
1737         Объявляет — FMovieScenePossessable* FootagePossessable = NewMovieScene->FindPossessable(FootageActorBinding);
1738         Вызывает check(FootagePossessable)
1739         Вызывает FootagePossessable->SetName(FString::Format(TEXT("{0} Video Plane"), { InPerformance->GetName() }))
1741         Вызывает check(MovieSceneHelpers::SupportsObjectTemplate(MovieSceneSequence, FootageActorBinding, TransientPlaybackState))
1743         Объявляет — AStaticMeshActor* FootagePlaneActor = CastChecked<AStaticMeshActor>(MovieSceneHelpers::GetObjectTemplate(MovieSceneSequence, FootageActorBinding, TransientPlaybackState, 0));
1744         Вызывает check(FootagePlaneActor)
1746         Объявляет — UStaticMesh* FootagePlaneMesh = LoadObject<UStaticMesh>(FootagePlaneActor, TEXT("/Engine/BasicShapes/Plane"));
1747         Вызывает FootagePlaneActor->GetStaticMeshComponent()->SetStaticMesh(FootagePlaneMesh)
1748         Вызывает FootagePlaneActor->GetStaticMeshComponent()->SetCollisionEnabled(ECollisionEnabled::NoCollision)
1749         Вызывает FootagePlaneActor->GetStaticMeshComponent()->UpdateBounds()
1751         Вызывает check(TempFootageComponent)
1752         Объявляет — const FTransform FootagePlaneTransform = TempFootageComponent->GetFootagePlaneComponent(EABImageViewMode::A)->GetComponentTransform();
1753         Вызывает Add3DTransformTrackToBinding(NewMovieScene, FootageActorBinding, FootagePlaneTransform * OffsetTransform)
1755         Объявляет — FString NewAssetName;
1756         Объявляет — FString NewPackageName;
1757         Вызывает AssetTools.CreateUniqueAssetName(NewLevelSequencerAssetsPackagePath + TEXT("/T_") + NewLevelSequence->GetName(), TEXT(""), NewPackageName, NewAssetName)
1758         Записывает в NewVideoSection->MediaTexture значение Cast<UMediaTexture>(AssetTools.CreateAsset(NewAssetName, NewLevelSequencerAssetsPackagePath, UMediaTexture::StaticClass(), nullptr))
1759         Вызывает NewVideoSection->MediaTexture->UpdateResource()
1761         Объявляет — UMaterial* DefaultMediaMaterial = LoadObject<UMaterial>(NewMovieScene, TEXT("/Script/Engine.Material'/" UE_PLUGIN_NAME "/Exporter/M_ImagePlaneMaterial.M_ImagePlaneMaterial'"));
1762         Вызывает AssetTools.CreateUniqueAssetName(NewLevelSequencerAssetsPackagePath + TEXT("/MI_") + NewLevelSequence->GetName(), TEXT(""), NewPackageName, NewAssetName)
1764         Объявляет — UMaterialInstanceConstantFactoryNew* MaterialFactory = NewObject<UMaterialInstanceConstantFactoryNew>();
1765         Записывает в MaterialFactory->InitialParent значение DefaultMediaMaterial
1767         Объявляет — UMaterialInstanceConstant* MediaMaterialInstance = Cast<UMaterialInstanceConstant>(AssetTools.CreateAsset(NewAssetName, NewLevelSequencerAssetsPackagePath, UMaterialInstanceConstant::StaticClass(), MaterialFactory));
1768         Вызывает MediaMaterialInstance->SetTextureParameterValueEditorOnly(FMaterialParameterInfo{ TEXT("MediaTexture") }, NewVideoSection->MediaTexture)
1769         Вызывает MediaMaterialInstance->PostEditChange()
1771         Вызывает FootagePlaneActor->GetStaticMeshComponent()->SetMaterial(0, MediaMaterialInstance)
1772         Вызывает FootagePlaneActor->PostEditChange()
1776   Иначе
1778     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Export video track was set no video sequence was found in '%ls'. Skipping video track export", (FootageCaptureData != nullptr) ? *FootageCaptureData->GetName() : TEXT("No Footage Capture Data"))
1782 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("ExportDepthTrack", "Exporting Depth Track"))
1784 Если (InExportSettings->bExportDepthTrack)
1786   Если (CanExportDepthTrack(InPerformance))
1788     Если (UMovieSceneMediaTrack* NewDepthTrack = NewMovieScene->AddTrack<UMovieSceneMediaTrack>())
1790       Вызывает NewDepthTrack->SetDisplayName(LOCTEXT("DepthSequenceTrack", "Depth"))
1794       Объявляет — UMovieSceneMediaSection* NewDepthSection = NewObject<UMovieSceneMediaSection>(NewDepthTrack, NAME_None, RF_Transactional);
1795       Записывает в NewDepthSection->TimecodeSource значение DepthTimecode
1796       Записывает в NewDepthSection->MediaSource значение DepthSequence
1798       Если (InExportSettings->ExportRange == EPerformanceExportRange::ProcessingRange)
1800         Вызывает NewDepthSection->SetRange(ProcessingRange)
1801         Записывает в NewDepthSection->StartFrameOffset значение ProcessingRange.GetLowerBoundValue() - ImageStartTime
1803         Если (!InExportSettings->bKeepFrameRange)
1805           Вызывает NewDepthSection->MoveSection(-ProcessingRange.GetLowerBoundValue())
1808       Иначе
1810         Если (TRange<FFrameNumber>* FoundDepthFrameRange = MediaFrameRanges.Find(DepthSequence))
1812           Вызывает NewDepthSection->SetRange(*FoundDepthFrameRange)
1814         Иначе
1816           Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to determine frame range for depth media track")
1820       Вызывает NewDepthTrack->AddSection(*NewDepthSection)
1822       Если (InExportSettings->bExportDepthMesh)
1824         Объявляет — const FGuid DepthMeshBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieSceneSequence, AActor::StaticClass(), CreateBindingParams);
1825         Вызывает check(DepthMeshBinding.IsValid())
1827         Объявляет — FMovieScenePossessable* DepthMeshPossessable = NewMovieScene->FindPossessable(DepthMeshBinding);
1828         Вызывает check(DepthMeshPossessable)
1829         Вызывает DepthMeshPossessable->SetName(FString::Format(TEXT("{0} Depth Mesh"), { InPerformance->GetName() }))
1831         Объявляет — AActor* DepthMeshActor = CastChecked<AActor>(MovieSceneHelpers::GetObjectTemplate(MovieSceneSequence, DepthMeshBinding, TransientPlaybackState, 0));
1832         Вызывает check(DepthMeshActor)
1834         Объявляет — USceneComponent* RootComponent = NewObject<USceneComponent>(DepthMeshActor, USceneComponent::GetDefaultSceneRootVariableName(), RF_Transactional);
1835         Записывает в RootComponent->Mobility значение EComponentMobility::Movable
1836         Вызывает DepthMeshActor->SetRootComponent(RootComponent)
1837         Вызывает DepthMeshActor->AddInstanceComponent(RootComponent)
1839         Объявляет — UMetaHumanDepthMeshComponent* DepthMeshComponent = NewObject<UMetaHumanDepthMeshComponent>(DepthMeshActor);
1840         Вызывает DepthMeshActor->AddInstanceComponent(DepthMeshComponent)
1841         Вызывает DepthMeshComponent->AttachToComponent(DepthMeshActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
1843         Объявляет — FString NewAssetName;
1844         Объявляет — FString NewPackageName;
1845         Вызывает AssetTools.CreateUniqueAssetName(NewLevelSequencerAssetsPackagePath + TEXT("/T_Depth_") + NewLevelSequence->GetName(), TEXT(""), NewPackageName, NewAssetName)
1846         Записывает в NewDepthSection->MediaTexture значение Cast<UMediaTexture>(AssetTools.CreateAsset(NewAssetName, NewLevelSequencerAssetsPackagePath, UMediaTexture::StaticClass(), nullptr))
1847         Вызывает NewDepthSection->MediaTexture->UpdateResource()
1849         Вызывает DepthMeshComponent->SetDepthTexture(NewDepthSection->MediaTexture)
1850         Вызывает DepthMeshComponent->SetDepthRange(10.0, 55.0)
1851         Вызывает DepthMeshComponent->SetCameraCalibration(FootageCaptureData->CameraCalibrations[0])
1852         Вызывает DepthMeshComponent->UpdateBounds()
1854         Вызывает Add3DTransformTrackToBinding(NewMovieScene, DepthMeshBinding, OffsetTransform)
1857     Иначе
1859       Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to add depth track in the exported Level Sequence '%ls'", *InExportSettings->AssetName)
1862   Иначе
1864     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Export depth track was set but no depth sequence was found in '%ls' Capture Data. Skipping depth track export", (FootageCaptureData != nullptr) ? *FootageCaptureData->GetName() : TEXT("No Footage Capture Data"))
1868 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("ExportAudioTrack", "Exporting Audio Track"))
1870 Если (InExportSettings->bExportAudioTrack)
1872   Если (CanExportAudioTrack(InPerformance))
1874     Если (UMovieSceneAudioTrack* NewAudioTrack = NewMovieScene->AddTrack<UMovieSceneAudioTrack>())
1876       Вызывает NewAudioTrack->SetDisplayName(LOCTEXT("AudioSequenceTrack", "Audio"))
1878       Объявляет — TObjectPtr<class USoundWave> AudioForProcessing = InPerformance->GetAudioForProcessing();
1879       Объявляет — UMovieSceneAudioSection* NewAudioSection = CastChecked<UMovieSceneAudioSection>(NewAudioTrack->AddNewSound(AudioForProcessing, 0));
1880       Записывает в NewAudioSection->TimecodeSource значение InPerformance->GetAudioMediaTimecode()
1882       Если (InExportSettings->ExportRange == EPerformanceExportRange::ProcessingRange)
1884         Вызывает NewAudioSection->SetRange(ProcessingRange)
1885         Вызывает NewAudioSection->SetStartOffset(ProcessingRange.GetLowerBoundValue())
1887         Если (!InExportSettings->bKeepFrameRange)
1889           Вызывает NewAudioSection->MoveSection(-ProcessingRange.GetLowerBoundValue())
1892       Иначе
1894         Если (TRange<FFrameNumber>* FoundAudioFrameRange = MediaFrameRanges.Find(AudioForProcessing))
1896           Вызывает NewAudioSection->SetRange(*FoundAudioFrameRange)
1898         Иначе
1900           Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to determine frame range for audio track")
1904     Иначе
1906       Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to add audio track in the exported Level Sequence '%ls'", *InExportSettings->AssetName)
1909   Иначе
1911     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to add audio track in the exported Level Sequence '%ls'", *InExportSettings->AssetName)
1915 Вызывает ExportLevelSequenceTask.EnterProgressFrame(1.0f, LOCTEXT("ExportCamera", "Exporting Camera"))
1917 Если (InExportSettings->bExportCamera)
1919   Объявляет — const FGuid CameraBinding = FSequencerUtilities::CreateOrReplaceBinding(nullptr, MovieSceneSequence, ACineCameraActor::StaticClass(), CreateBindingParams);
1920   Вызывает check(CameraBinding.IsValid())
1922   Объявляет — FMovieScenePossessable* CameraPossessable = NewMovieScene->FindPossessable(CameraBinding);
1923   Вызывает check(CameraPossessable)
1926   Вызывает CameraPossessable->SetName(FString::Format(TEXT("{0} Camera"), { InPerformance->GetName() }))
1928   Вызывает check(MovieSceneHelpers::SupportsObjectTemplate(MovieSceneSequence, CameraBinding, TransientPlaybackState))
1930   Объявляет — ACineCameraActor* CameraActor = CastChecked<ACineCameraActor>(MovieSceneHelpers::GetObjectTemplate(MovieSceneSequence, CameraBinding, TransientPlaybackState, 0));
1931   Вызывает check(CameraActor)
1933   Объявляет — FTransform InverseCameraExtrinsics = FTransform::Identity;
1934   Объявляет — TArray<FCameraCalibration> Calibrations;
1936   Если (FootageCaptureData && !FootageCaptureData->CameraCalibrations.IsEmpty())
1938     Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
1939     Вызывает FootageCaptureData->CameraCalibrations[0]->ConvertToTrackerNodeCameraModels(Calibrations, StereoReconstructionPairs)
1941     Объявляет — int32 CameraViewIndex = FootageCaptureData->CameraCalibrations[0]->GetCalibrationIndexByName(InPerformance->Camera);
1942     Записывает в InverseCameraExtrinsics значение FTransform(Calibrations[CameraViewIndex].Transform.Inverse())
1943     Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(InverseCameraExtrinsics)
1946   Объявляет — UCineCameraComponent* CameraComponent = CameraActor->GetCineCameraComponent();
1947   Вызывает check(CameraComponent)
1949   Объявляет — const FGuid CameraComponentGuid = NewMovieScene->AddPossessable(CameraComponent->GetName(), UCineCameraComponent::StaticClass());
1950   Вызывает check(CameraComponentGuid.IsValid())
1952   Объявляет — FMovieScenePossessable* CameraComponentPossessable = NewMovieScene->FindPossessable(CameraComponentGuid);
1953   Вызывает check(CameraComponentPossessable)
1955   Вызывает CameraComponentPossessable->SetParent(CameraBinding, NewMovieScene)
1956   Вызывает NewLevelSequence->BindPossessableObject(CameraComponentGuid, *CameraComponent, CameraActor)
1958   Вызывает Add3DTransformTrackToBinding(NewMovieScene, CameraComponentGuid, InverseCameraExtrinsics * OffsetTransform)
1960   Если (FootageCaptureData && TempFootageComponent)
1963     Если (InExportSettings->bMatchCameraAspectRatioToOriginalFootage)
1965       Объявляет — int32 CameraViewIndex = FootageCaptureData->CameraCalibrations[0]->GetCalibrationIndexByName(InPerformance->Camera);
1966       Объявляет — const FCameraCalibration& DistortionVals = Calibrations[CameraViewIndex];
1968       Объявляет — float ImageSizeY = DistortionVals.ImageSize.Y;
1969       Объявляет — float ImageSizeX = DistortionVals.ImageSize.X;
1970       Объявляет — float SensorHeight = CameraComponent->Filmback.SensorWidth * ImageSizeY / ImageSizeX;
1971       Записывает в CameraComponent->Filmback.SensorHeight значение SensorHeight
1974     Объявляет — const FVector2D ViewportSize{ CameraComponent->Filmback.SensorWidth, CameraComponent->Filmback.SensorHeight };
1975     Объявляет — float FieldOfView = 0.0f;
1976     Объявляет — FBox2D ScreenRect;
1977     Объявляет — FTransform Transform;
1978     Вызывает TempFootageComponent->GetFootageScreenRect(ViewportSize, FieldOfView, ScreenRect, Transform)
1979     Вызывает CameraComponent->SetFieldOfView(FieldOfView)
1982   Иначе
1984     Вызывает CameraComponent->SetCurrentFocalLength(10.0f)
1989   Записывает в CameraComponent->FocusSettings.ManualFocusDistance значение (InverseCameraExtrinsics * OffsetTransform * ReferenceFramePose).GetLocation().X
1992   Вызывает CameraComponent->SetCurrentAperture(CameraActor->GetCineCameraComponent()->LensSettings.MaxFStop)
1995   Объявляет — FVector2D PrincipalPointNormalized{ 0.5f, 0.5f };
1996   Если (FootageCaptureData && !FootageCaptureData->CameraCalibrations.IsEmpty())
1998     Объявляет — int32 CameraViewIndex = FootageCaptureData->CameraCalibrations[0]->GetCalibrationIndexByName(InPerformance->Camera);
1999     Объявляет — const FCameraCalibration& DistortionVals = Calibrations[CameraViewIndex];
2000     Записывает в PrincipalPointNormalized значение DistortionVals.PrincipalPoint / DistortionVals.ImageSize
2001     Записывает в CameraComponent->Filmback.SensorHorizontalOffset значение (0.5f - PrincipalPointNormalized.X) * CameraComponent->Filmback.SensorWidth
2002     Записывает в CameraComponent->Filmback.SensorVerticalOffset значение (PrincipalPointNormalized.Y - 0.5f) * CameraComponent->Filmback.SensorHeight
2006   Вызывает AddFloatTrackToBinding(NewMovieScene, CameraComponentGuid, "CurrentAperture", "CurrentAperture")
2007   Вызывает AddFloatTrackToBinding(NewMovieScene, CameraComponentGuid, "CurrentFocalLength", "CurrentFocalLength")
2008   Вызывает AddFloatTrackToBinding(NewMovieScene, CameraComponentGuid, "ManualFocusDistance", "FocusSettings.ManualFocusDistance")
2010   Объявляет — UMovieSceneTrack* CameraCutTrack = NewMovieScene->AddCameraCutTrack(UMovieSceneCameraCutTrack::StaticClass());
2011   Объявляет — UMovieSceneCameraCutSection* CameraCutSection = Cast<UMovieSceneCameraCutSection>(CameraCutTrack->CreateNewSection());
2012   Вызывает CameraCutSection->SetCameraGuid(CameraBinding)
2013   Вызывает CameraCutSection->SetRange(NewMovieScene->GetPlaybackRange())
2014   Вызывает CameraCutTrack->AddSection(*CameraCutSection)
2016   Если (InExportSettings->bApplyLensDistortion && CanExportLensDistortion(InPerformance))
2018     Объявляет — ULensComponent* LensComponent = NewObject<ULensComponent>(CameraActor, MakeUniqueObjectName(CameraActor, ULensComponent::StaticClass(), TEXT("Lens")));
2019     Вызывает CameraActor->AddInstanceComponent(LensComponent)
2021     Вызывает LensComponent->SetApplyDistortion(true)
2022     Вызывает LensComponent->SetDistortionSource(EDistortionSource::Manual)
2023     Вызывает LensComponent->SetLensModel(USphericalLensModel::StaticClass())
2025     Объявляет — int32 CameraViewIndex = FootageCaptureData->CameraCalibrations[0]->GetCalibrationIndexByName(InPerformance->Camera);
2026     Объявляет — const FCameraCalibration& DistortionVals = Calibrations[CameraViewIndex];
2027     Объявляет — FLensDistortionState ManualDistortion;
2028     Вызывает ManualDistortion.DistortionInfo.Parameters.Add(DistortionVals.K1)
2029     Вызывает ManualDistortion.DistortionInfo.Parameters.Add(DistortionVals.K2)
2030     Вызывает ManualDistortion.DistortionInfo.Parameters.Add(DistortionVals.K3)
2031     Вызывает ManualDistortion.DistortionInfo.Parameters.Add(DistortionVals.P1)
2032     Вызывает ManualDistortion.DistortionInfo.Parameters.Add(DistortionVals.P2)
2034     Записывает в ManualDistortion.ImageCenter.PrincipalPoint значение PrincipalPointNormalized
2035     Записывает в ManualDistortion.FocalLengthInfo.FxFy значение DistortionVals.FocalLength / DistortionVals.ImageSize
2037     Вызывает LensComponent->SetDistortionState(ManualDistortion)
2042 Если (InExportSettings->bShowExportDialog)
2044   Объявляет — const FText NotificationText = FText::Format(LOCTEXT("LevelSequenceExported", "'{0}' has been successfully exported"), FText::FromString(NewLevelSequence->GetName()));
2045   Объявляет — FNotificationInfo Info{ NotificationText };
2046   Записывает в Info.ExpireDuration значение 8.0f
2047   Записывает в Info.bUseLargeFont значение false
2048   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateWeakLambda(NewLevelSequence, [NewLevelSequence]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewLevelSequence); })
2052   Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewLevelSequence", "Open {0}"), FText::FromString(NewLevelSequence->GetName()))
2053   Если (TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info))
2055     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
2059 Возвращает NewLevelSequence
```

<a id="sym-482654"></a>

## UMetaHumanPerformanceExportUtils::ExportLevelSequence::__anon08dd54b00702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 1278 · function

```
UMetaHumanPerformanceExportUtils::ExportLevelSequence::__anon08dd54b00702(const UFactory* InFactory)
```

Лямбда AST · строки 1278–1280

```
1277 Захват лямбды — []
1279 Возвращает InFactory->GetSupportedClass() == ULevelSequence::StaticClass()
```

<a id="sym-482655"></a>

## UMetaHumanPerformanceExportUtils::ExportLevelSequence::__anon08dd54b00802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2049 · function

```
UMetaHumanPerformanceExportUtils::ExportLevelSequence::__anon08dd54b00802()
```

Лямбда AST · строки 2049–2051

```
2048 Захват лямбды — [NewLevelSequence]
2050 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewLevelSequence)
```

<a id="sym-482656"></a>

## UMetaHumanPerformanceExportUtils::GetBoneGlobalTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2062 · function

```
bool UMetaHumanPerformanceExportUtils::GetBoneGlobalTransform(const USkeleton * InSkeleton,const FName & InBoneName,FTransform & OutTransform)
```

AST · строки 2062–2090

```
2064 Вызывает check(InSkeleton)
2066 Объявляет — const FReferenceSkeleton& RefSkeleton = InSkeleton->GetReferenceSkeleton();
2067 Объявляет — const TArray<FTransform>& RefPoses = InSkeleton->GetRefLocalPoses();
2069 Объявляет — int32 CurrentBoneIndex = RefSkeleton.FindBoneIndex(InBoneName);
2071 Если (CurrentBoneIndex != INDEX_NONE)
2073   Записывает в OutTransform значение RefPoses[CurrentBoneIndex]
2076   Цикл с условием — while (CurrentBoneIndex != INDEX_NONE)
2078     Записывает в CurrentBoneIndex значение RefSkeleton.GetParentIndex(CurrentBoneIndex)
2080     Если (CurrentBoneIndex != INDEX_NONE)
2082       Обновляет OutTransform операцией *= с RefPoses[CurrentBoneIndex]
2086   Возвращает true
2089 Возвращает false
```

<a id="sym-482657"></a>

## UMetaHumanPerformanceExportUtils::RecordControlRigKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2092 · function

```
void UMetaHumanPerformanceExportUtils::RecordControlRigKeys(UMovieSceneControlRigParameterSection * InSection,FFrameNumber InFrameNumber,UControlRig * InControlRig,ERichCurveInterpMode InCurveInterpolation)
```

AST с фрагментами · строки 2092–2192

```
2094 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::RecordControlRigKeys)
2096 Объявляет — TArray<FRigControlElement*> Controls;
2097 Вызывает InControlRig->GetControlsInOrder(Controls)
2099 Объявляет — URigHierarchy* RigHierarchy = InControlRig->GetHierarchy();
2101 Объявляет — TArrayView<FMovieSceneFloatChannel*> FloatChannels = InSection->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>();
2103 Объявляет — auto AddVectorKeyToFloatChannels = [FloatChannels, InCurveInterpolation](int32& ChannelIndex, FFrameNumber FrameNumber, const FVector3f& Value) { FMovieSceneFloatValue FloatValue; FloatValue.InterpMode = InCurveInterpolation; FloatValue.Value = Value.X; FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, FloatValue); FloatValue.Value = Value.Y; FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, FloatValue); FloatValue.Value = Value.Z; FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, FloatValue); };
2118 Перебор — for (FRigControlElement* ControlElement : Controls)
2120   Если (RigHierarchy->IsAnimatable(ControlElement))
2122     Если (FChannelMapInfo* ChannelIndexInfo = InSection->ControlChannelMap.Find(ControlElement->GetFName()))
2124       Объявляет — int32 ChannelIndex = ChannelIndexInfo->ChannelIndex;
2126       Выбор ветви — switch (ControlElement->Settings.ControlType)
2128         Ветка ERigControlType::Float
2130           Объявляет — const float Val = RigHierarchy->GetControlValue(ControlElement, ERigControlValueType::Current).Get<float>();
2132           Объявляет — FMovieSceneFloatValue FloatValue;
2133           Записывает в FloatValue.InterpMode значение InCurveInterpolation
2134           Записывает в FloatValue.Value значение Val
2135           Вызывает FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(InFrameNumber, FloatValue)
2136           Выходит из ближайшего цикла или switch — break;
2139         Ветка ERigControlType::Vector2D
2141           Объявляет — const FVector3f Val = RigHierarchy->GetControlValue(ControlElement, ERigControlValueType::Current).Get<FVector3f>();
2143           Объявляет — FMovieSceneFloatValue FloatValue;
2144           Записывает в FloatValue.InterpMode значение InCurveInterpolation
2146           Записывает в FloatValue.Value значение Val.X
2147           Вызывает FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(InFrameNumber, FloatValue)
2149           Записывает в FloatValue.Value значение Val.Y
2150           Вызывает FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(InFrameNumber, FloatValue)
2151           Выходит из ближайшего цикла или switch — break;
2154         Ветка ERigControlType::Position
2155         Ветка ERigControlType::Scale
2156         Ветка ERigControlType::Rotator
2158           Объявляет — const FVector3f Val = RigHierarchy->GetControlValue(ControlElement, ERigControlValueType::Current).Get<FVector3f>();
2159           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, Val)
2160           Выходит из ближайшего цикла или switch — break;
2163         Ветка ERigControlType::Transform
2165           Объявляет — const FTransform Val = RigHierarchy->GetControlValue(ControlElement, ERigControlValueType::Current).Get<FRigControlValue::FTransform_Float>().ToTransform();
2166           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetTranslation()))
2167           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetRotation().Euler()))
2168           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetScale3D()))
2169           Выходит из ближайшего цикла или switch — break;
2172         Ветка ERigControlType::TransformNoScale
2174           Объявляет — const FTransform Val = RigHierarchy->GetControlValue(ControlElement, ERigControlValueType::Current).Get<FRigControlValue::FTransformNoScale_Float>().ToTransform();
2175           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetTranslation()))
2176           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetRotation().Euler()))
2177           Выходит из ближайшего цикла или switch — break;
2180         Ветка ERigControlType::EulerTransform
2182           Объявляет — const FTransform Val = RigHierarchy->GetControlValue(ControlElement, ERigControlValueType::Current).Get<FRigControlValue::FEulerTransform_Float>().ToTransform().ToFTransform();
2183           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetTranslation()))
2184           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetRotation().Euler()))
2185           Вызывает AddVectorKeyToFloatChannels(ChannelIndex, InFrameNumber, FVector3f(Val.GetScale3D()))
2186           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-482658"></a>

## UMetaHumanPerformanceExportUtils::RecordControlRigKeys::__anon08dd54b00902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2104 · function

```
UMetaHumanPerformanceExportUtils::RecordControlRigKeys::__anon08dd54b00902(int32& ChannelIndex, FFrameNumber FrameNumber, const FVector3f& Value)
```

Лямбда AST · строки 2104–2116

```
2103 Захват лямбды — [FloatChannels, InCurveInterpolation]
2105 Объявляет — FMovieSceneFloatValue FloatValue;
2106 Записывает в FloatValue.InterpMode значение InCurveInterpolation
2108 Записывает в FloatValue.Value значение Value.X
2109 Вызывает FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, FloatValue)
2111 Записывает в FloatValue.Value значение Value.Y
2112 Вызывает FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, FloatValue)
2114 Записывает в FloatValue.Value значение Value.Z
2115 Вызывает FloatChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, FloatValue)
```

<a id="sym-482659"></a>

## UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2194 · function

```
void UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData(UMetaHumanPerformance * InPerformance,UMovieSceneSequence * InSequence,int32 InFrameNumber,UMovieSceneControlRigParameterSection * InControlRigSection,const FTransform & InReferenceFrameRootPose,ERichCurveInterpMode InCurveInterpolation,UControlRig * InRecordControlRig,const FVector & InVisualizeMeshHeightOffset)
```

AST · строки 2194–2346

```
2198 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData)
2200 Вызывает check(InPerformance)
2201 Вызывает check(InSequence)
2202 Вызывает check(InControlRigSection)
2204 Объявляет — const FFrameRate FrameRate = InPerformance->GetFrameRate();
2205 Объявляет — const FFrameRate TickRate = InSequence->GetMovieScene()->GetTickResolution();
2206 Объявляет — const FFrameTime TransformedFrameTime = FFrameRate::TransformTime(FFrameNumber{ InFrameNumber }, FrameRate, TickRate);
2207 Объявляет — const FFrameNumber TransformedFrameNumber = TransformedFrameTime.GetFrame();
2209 Объявляет — FFrameAnimationData AnimationFrame = InPerformance->AnimationData[InFrameNumber - InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value];
2211 Если (!ApplyNeutralPoseCalibration(InPerformance, InFrameNumber, AnimationFrame))
2213   Завершает вызов без значения
2218 Объявляет — UControlRig* RecordControlRig = InRecordControlRig != nullptr ? InRecordControlRig : InControlRigSection->GetControlRig();
2219 Вызывает check(RecordControlRig)
2221 Если (!RecordControlRig->SupportsEvent(BackwardsSolveEventName))
2223   Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "ControlRig '%ls' doesn't support the Backwards Solve event. No keys will be recorded.", *RecordControlRig->GetName())
2224   Завершает вызов без значения
2227 Объявляет — URigHierarchy* RigHierarchy = RecordControlRig->GetHierarchy();
2228 Вызывает check(RigHierarchy)
2230 Объявляет — FTransform HeadPose;
2231 Если (AnimationFrame.Pose.IsValid())
2233   Если (InPerformance->InputType == EDataInputType::Audio && !InPerformance->bRealtimeAudio)
2235     Объявляет — FTransform HeadPoseAtHeadBone = InPerformance->AudioDrivenHeadPoseTransformInverse(AnimationFrame.Pose);
2236     Записывает в HeadPose значение HeadPoseAtHeadBone * FTransform(InVisualizeMeshHeightOffset)
2238   Иначе
2240     Объявляет — USkeletalMesh* PreviewSkelMesh = InPerformance->GetHeadMesh();
2241     Объявляет — FTransform HeadBoneInitialTransform;
2243     Если (!PreviewSkelMesh)
2245       Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Could not find Skeleton. Head Movement export will be disabled.")
2247     Иначе
2247       Если (GetBoneGlobalTransform(PreviewSkelMesh->GetSkeleton(), HeadBoneName, HeadBoneInitialTransform))
2249         Объявляет — const FTransform HeadBoneInitialTransformInverse = HeadBoneInitialTransform.Inverse();
2252         Объявляет — FTransform RootTransform = AnimationFrame.Pose * FTransform(InVisualizeMeshHeightOffset);
2256         Вызывает RootTransform.SetToRelativeTransform(InReferenceFrameRootPose)
2259         Записывает в HeadPose значение HeadBoneInitialTransform * RootTransform * HeadBoneInitialTransformInverse
2261       Иначе
2263         Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Could not find head bone in Skeleton '%ls'. Head Movement export will be disabled.", *PreviewSkelMesh->GetSkeleton()->GetName())
2268 Объявляет — const FVector Location = HeadPose.GetLocation();
2269 Объявляет — const FRotator Rotation = HeadPose.Rotator();
2273 Объявляет — const TArray<FRigElementKey> CurveKeys = RigHierarchy->GetCurveKeys();
2274 Перебор — for (const FRigElementKey& Curve : CurveKeys)
2276   Если (const float* Value = AnimationFrame.AnimationData.Find(Curve.Name.ToString()))
2278     Вызывает RigHierarchy->SetCurveValue(Curve, *Value)
2280   Иначе
2280     Если (Curve.Name == HeadRollCurveName)
2282       Вызывает RigHierarchy->SetCurveValue(Curve, Rotation.Roll)
2284     Иначе
2284       Если (Curve.Name == HeadPitchCurveName)
2286         Вызывает RigHierarchy->SetCurveValue(Curve, Rotation.Pitch)
2288       Иначе
2288         Если (Curve.Name == HeadYawCurveName)
2290           Вызывает RigHierarchy->SetCurveValue(Curve, Rotation.Yaw)
2292         Иначе
2292           Если (Curve.Name == HeadTranslationXCurveName)
2294             Вызывает RigHierarchy->SetCurveValue(Curve, Location.X)
2296           Иначе
2296             Если (Curve.Name == HeadTranslationYCurveName)
2298               Вызывает RigHierarchy->SetCurveValue(Curve, Location.Y)
2300             Иначе
2300               Если (Curve.Name == HeadTranslationZCurveName)
2302                 Вызывает RigHierarchy->SetCurveValue(Curve, Location.Z)
2306 Объявляет — const TArray<FRigElementKey> BoneKeys = RigHierarchy->GetBoneKeys();
2307 Перебор — for (const FRigElementKey& Bone : BoneKeys)
2309   Если (const FTransform* Value = AnimationFrame.BodyAnimationData.Find(Bone.Name.ToString()))
2311     Вызывает RigHierarchy->SetLocalTransform(Bone, *Value)
2326 Ветка препроцессора — #if WITH_EDITOR
2328   Объявляет — URigHierarchy* RigHierarchyToFlush = RecordControlRig->GetHierarchy();
2329   Объявляет — const int32 NumElements = RigHierarchyToFlush->Num();
2330   Цикл — for (int32 ElementIdx = 0; ElementIdx < NumElements; ++ElementIdx)
2332     Вызывает RigHierarchyToFlush->GetLocalTransformByIndex(ElementIdx, /*bInitial=*/false)
2333     Вызывает RigHierarchyToFlush->GetLocalTransformByIndex(ElementIdx, /*bInitial=*/true)
2334     Вызывает RigHierarchyToFlush->GetGlobalTransformByIndex(ElementIdx, /*bInitial=*/false)
2335     Вызывает RigHierarchyToFlush->GetGlobalTransformByIndex(ElementIdx, /*bInitial=*/true)
2342 Вызывает RecordControlRig->Execute(BackwardsSolveEventName)
2345 Вызывает RecordControlRigKeys(InControlRigSection, TransformedFrameNumber, RecordControlRig, InCurveInterpolation)
```

<a id="sym-482660"></a>

## UMetaHumanPerformanceExportUtils::BakeTransformAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2348 · function

```
void UMetaHumanPerformanceExportUtils::BakeTransformAnimationData(UMetaHumanPerformance * InPerformance,UMovieSceneSequence * InSequence,int32 InFrameNumber,UMovieScene3DTransformSection * InTransformSection,ERichCurveInterpMode InCurveInterpolation,const FTransform & InOffsetTransform,const FVector & InVisualizeMeshHeightOffset)
```

AST · строки 2348–2392

```
2350 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::BakeTransformAnimationData)
2352 Вызывает check(InPerformance)
2353 Вызывает check(InSequence)
2354 Вызывает check(InTransformSection)
2356 Объявляет — const FFrameRate FrameRate = InPerformance->GetFrameRate();
2357 Объявляет — const FFrameRate TickRate = InSequence->GetMovieScene()->GetTickResolution();
2358 Объявляет — const FFrameTime TransformedFrameTime = FFrameRate::TransformTime(FFrameNumber{ InFrameNumber }, FrameRate, TickRate);
2359 Объявляет — const FFrameNumber TransformedFrameNumber = TransformedFrameTime.GetFrame();
2361 Объявляет — const FFrameAnimationData& AnimationFrame = InPerformance->AnimationData[InFrameNumber - InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value];
2363 Если (AnimationFrame.Pose.IsValid())
2365   Объявляет — const FTransform Pose = FTransform(InVisualizeMeshHeightOffset) * AnimationFrame.Pose * InOffsetTransform;
2367   Объявляет — const FVector Location = Pose.GetLocation();
2368   Объявляет — const FVector Rotation = Pose.Rotator().Euler();
2369   Объявляет — const FVector Scale = Pose.GetScale3D();
2371   Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = InTransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
2372   Объявляет — auto AddVectorToDoubleChannels = [DoubleChannels, InCurveInterpolation](int32& ChannelIndex, FFrameNumber FrameNumber, const FVector& Value) { FMovieSceneDoubleValue DoubleValue; DoubleValue.InterpMode = InCurveInterpolation; DoubleValue.Value = Value.X; DoubleChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, DoubleValue); DoubleValue.Value = Value.Y; DoubleChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, DoubleValue); DoubleValue.Value = Value.Z; DoubleChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, DoubleValue); };
2387   Объявляет — int32 ChannelIndex = 0;
2388   Вызывает AddVectorToDoubleChannels(ChannelIndex, TransformedFrameNumber, Location)
2389   Вызывает AddVectorToDoubleChannels(ChannelIndex, TransformedFrameNumber, Rotation)
2390   Вызывает AddVectorToDoubleChannels(ChannelIndex, TransformedFrameNumber, Scale)
```

<a id="sym-482661"></a>

## UMetaHumanPerformanceExportUtils::BakeTransformAnimationData::__anon08dd54b00a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2373 · function

```
UMetaHumanPerformanceExportUtils::BakeTransformAnimationData::__anon08dd54b00a02(int32& ChannelIndex, FFrameNumber FrameNumber, const FVector& Value)
```

Лямбда AST · строки 2373–2385

```
2372 Захват лямбды — [DoubleChannels, InCurveInterpolation]
2374 Объявляет — FMovieSceneDoubleValue DoubleValue;
2375 Записывает в DoubleValue.InterpMode значение InCurveInterpolation
2377 Записывает в DoubleValue.Value значение Value.X
2378 Вызывает DoubleChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, DoubleValue)
2380 Записывает в DoubleValue.Value значение Value.Y
2381 Вызывает DoubleChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, DoubleValue)
2383 Записывает в DoubleValue.Value значение Value.Z
2384 Вызывает DoubleChannels[ChannelIndex++]->GetData().UpdateOrAddKey(FrameNumber, DoubleValue)
```

<a id="sym-482662"></a>

## UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2394 · function

```
void UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled(class UMovieSceneControlRigParameterTrack * InControlRigTrack,bool bInEnableHeadControl)
```

AST · строки 2394–2417

```
2396 Если (InControlRigTrack != nullptr)
2398   Вызывает check(!InControlRigTrack->GetAllSections().IsEmpty())
2399   Если (UMovieSceneControlRigParameterSection* ControlRigSection = Cast<UMovieSceneControlRigParameterSection>(InControlRigTrack->GetAllSections()[0]))
2401     Вызывает ControlRigSection->Modify()
2404     Объявляет — TMovieSceneChannelHandle<FMovieSceneIntegerChannel> HeadControlSwitchChannelHandle = ControlRigSection->GetChannelProxy().GetChannelByName<FMovieSceneIntegerChannel>(UMetaHumanPerformanceControlRigComponent::HeadIKSwitchControlName);
2405     Если (FMovieSceneIntegerChannel* HeadControlSwitchChannel = HeadControlSwitchChannelHandle.Get())
2408       Вызывает HeadControlSwitchChannel->Reset()
2409       Вызывает HeadControlSwitchChannel->SetDefault(bInEnableHeadControl ? 1 : 0)
2411     Иначе
2413       Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Could not find switch for head control '%ls' for Control Rig '%ls'", *UMetaHumanPerformanceControlRigComponent::HeadIKSwitchControlName.ToString(), *InControlRigTrack->GetControlRig()->GetName())
```

<a id="sym-482663"></a>

## UMetaHumanPerformanceExportUtils::RecordAnimationSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2419 · function

```
bool UMetaHumanPerformanceExportUtils::RecordAnimationSequence(const TArray<UObject * > & InNewAssets,UMetaHumanPerformance * InPerformance,UMetaHumanPerformanceExportAnimationSettings * InExportSettings)
```

AST · строки 2419–2936

```
2421 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(UMetaHumanPerformanceExportUtils::RecordAnimationSequence)
2423 Если (InNewAssets.IsEmpty())
2425   Возвращает false
2428 Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(InNewAssets[0]))
2430   Объявляет — IAnimationDataController& AnimationController = AnimSequence->GetController();
2432   Объявляет — const TRange<FFrameNumber> ExportFrameRange = InPerformance->GetExportFrameRange(InExportSettings->ExportRange);
2434   Объявляет — const FFrameRate FrameRate = InPerformance->GetFrameRate();
2436   Объявляет — const FFrameNumber AnimationLength = FMath::Max(0, ExportFrameRange.GetUpperBoundValue().Value - ExportFrameRange.GetLowerBoundValue().Value - 1);
2438   Объявляет — constexpr bool bShouldTransact = false;
2442   Вызывает AnimationController.OpenBracket(LOCTEXT("PerformerAnimation_Bracket", "Exporting MetaHuman Performance Animation"), bShouldTransact)
2445   Вызывает AnimationController.RemoveAllBoneTracks(bShouldTransact)
2446   Вызывает AnimationController.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float, bShouldTransact)
2447   Вызывает AnimationController.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform, bShouldTransact)
2448   Вызывает AnimationController.RemoveAllAttributes(bShouldTransact)
2451   Вызывает AnimationController.SetFrameRate(FrameRate, bShouldTransact)
2452   Вызывает AnimationController.SetNumberOfFrames(AnimationLength, bShouldTransact)
2455   Вызывает AnimationController.AddBoneCurve(RootBoneName, bShouldTransact)
2456   Вызывает AnimationController.SetBoneTrackKeys(RootBoneName, { FVector3f::ZeroVector }, { FQuat4f::Identity }, { FVector3f::OneVector }, bShouldTransact)
2458   Объявляет — UScriptStruct* IntScriptStruct = FIntegerAnimationAttribute::StaticStruct();
2459   Объявляет — UScriptStruct* FloatScriptStruct = FFloatAnimationAttribute::StaticStruct();
2461   Объявляет — TArray<FAnimationAttributeIdentifier> TimecodeAttributeIdentifiers;
2462   Вызывает TimecodeAttributeIdentifiers.Reserve(5)
2464   Перебор — for (const FName AttributeName : { TEXT("TCHour") , TEXT("TCMinute"), TEXT("TCSecond"), TEXT("TCFrame") })
2466     Объявляет — FAnimationAttributeIdentifier AttributeIdentifier = UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier(AnimSequence, AttributeName, RootBoneName, IntScriptStruct);
2467     Вызывает AnimationController.AddAttribute(AttributeIdentifier, bShouldTransact)
2469     Вызывает TimecodeAttributeIdentifiers.Add(AttributeIdentifier)
2472   Перебор — for (const FName AttributeName : { TEXT("TCRate") })
2474     Объявляет — FAnimationAttributeIdentifier AttributeIdentifier = UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier(AnimSequence, AttributeName, RootBoneName, FloatScriptStruct);
2475     Вызывает AnimationController.AddAttribute(AttributeIdentifier, bShouldTransact)
2477     Вызывает TimecodeAttributeIdentifiers.Add(AttributeIdentifier)
2480   Объявляет — FFrameRate TimecodeRate;
2481   Объявляет — FFrameNumber TimecodeFrame;
2483   Если (InPerformance->InputType == EDataInputType::Audio)
2485     Если (TObjectPtr<USoundWave> Audio = InPerformance->GetAudioForProcessing())
2487       Записывает в TimecodeRate значение InPerformance->GetAudioMediaTimecodeRate()
2488       Объявляет — const FTimecode Timecode = InPerformance->GetAudioMediaTimecode();
2489       Записывает в TimecodeFrame значение Timecode.ToFrameNumber(TimecodeRate)
2491       Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges = InPerformance->GetMediaFrameRanges();
2492       Если (TRange<FFrameNumber>* AudioFrameRange = MediaFrameRanges.Find(Audio))
2494         Объявляет — FFrameNumber TimecodeOrigin = ExportFrameRange.GetLowerBoundValue();
2495         Обновляет TimecodeFrame операцией += с TimecodeOrigin - AudioFrameRange->GetLowerBoundValue().Value
2497       Иначе
2499         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to determine frame range for soundwave asset. Timecode information will be incorrect.")
2503   Иначе
2503     Если (InPerformance->FootageCaptureData && !InPerformance->FootageCaptureData->ImageSequences.IsEmpty())
2505       Объявляет — const FTimecode Timecode = InPerformance->FootageCaptureData->GetEffectiveImageTimecode(0);
2506       Записывает в TimecodeRate значение InPerformance->FootageCaptureData->GetEffectiveImageTimecodeRate(0)
2507       Записывает в TimecodeFrame значение Timecode.ToFrameNumber(TimecodeRate)
2509       Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges = InPerformance->GetMediaFrameRanges();
2510       Если (TRange<FFrameNumber>* ImageSequenceFrameRange = MediaFrameRanges.Find(InPerformance->FootageCaptureData->ImageSequences[0]))
2512         Объявляет — FFrameNumber TimecodeOrigin = ExportFrameRange.GetLowerBoundValue();
2513         Обновляет TimecodeFrame операцией += с TimecodeOrigin - ImageSequenceFrameRange->GetLowerBoundValue().Value
2515       Иначе
2517         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to determine frame range for the image sequence. Timecode information will be incorrect.")
2521   Объявляет — const float TimecodeRateDecimal = TimecodeRate.AsDecimal();
2524   Объявляет — FTransform HeadBoneInitialTransform;
2525   Если (!GetBoneGlobalTransform(AnimSequence->GetSkeleton(), HeadBoneName, HeadBoneInitialTransform))
2527     Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Could not find head bone in Skeleton '%ls'. Head Movement export will be disabled.", *AnimSequence->GetSkeleton()->GetName())
2528     Записывает в InExportSettings->bEnableHeadMovement значение false
2531   Объявляет — const FTransform HeadBoneInitialTransformInverse = HeadBoneInitialTransform.Inverse();
2533   Объявляет — FTransform ReferenceFrameRootPose;
2534   Если (InPerformance->HeadMovementReferenceFrameCalculated == -1)
2536     Записывает в ReferenceFrameRootPose значение InPerformance->GetFirstValidAnimationPose()
2538   Иначе
2540     Записывает в ReferenceFrameRootPose значение InPerformance->AnimationData[InPerformance->HeadMovementReferenceFrameCalculated].Pose
2543   Объявляет — const float NumFrames = ExportFrameRange.GetUpperBoundValue().Value - ExportFrameRange.GetLowerBoundValue().Value;
2544   Объявляет — FScopedSlowTask RecordAnimationTask{ NumFrames, LOCTEXT("RecordingAnimSequence", "Recording Animation Sequence...") };
2545   Вызывает RecordAnimationTask.MakeDialog()
2548   Объявляет — TMap<FAnimationCurveIdentifier, TArray<FRichCurveKey>> AnimationCurveKeys;
2551   Объявляет — TSet<FString> AddedCurves;
2552   Цикл — for (int32 FrameIndex = ExportFrameRange.GetLowerBoundValue().Value; FrameIndex < ExportFrameRange.GetUpperBoundValue().Value; ++FrameIndex, ++TimecodeFrame)
2554     Вызывает RecordAnimationTask.EnterProgressFrame()
2556     Объявляет — const float FrameTime = (FrameIndex - ExportFrameRange.GetLowerBoundValue().Value) / FrameRate.AsDecimal();
2558     Объявляет — FTimecode Timecode = FTimecode::FromFrameNumber(TimecodeFrame, TimecodeRate);
2560     Вызывает AnimationController.SetAttributeKey(TimecodeAttributeIdentifiers[0], FrameTime, &Timecode.Hours, IntScriptStruct, bShouldTransact)
2561     Вызывает AnimationController.SetAttributeKey(TimecodeAttributeIdentifiers[1], FrameTime, &Timecode.Minutes, IntScriptStruct, bShouldTransact)
2562     Вызывает AnimationController.SetAttributeKey(TimecodeAttributeIdentifiers[2], FrameTime, &Timecode.Seconds, IntScriptStruct, bShouldTransact)
2563     Вызывает AnimationController.SetAttributeKey(TimecodeAttributeIdentifiers[3], FrameTime, &Timecode.Frames, IntScriptStruct, bShouldTransact)
2564     Вызывает AnimationController.SetAttributeKey(TimecodeAttributeIdentifiers[4], FrameTime, &TimecodeRateDecimal, FloatScriptStruct, bShouldTransact)
2566     Если (!InExportSettings->bExportFace)
2568       Переходит к следующей итерации — continue;
2571     Объявляет — FFrameAnimationData FrameAnimData = InPerformance->AnimationData[FrameIndex - InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value];
2572     Если (!FrameAnimData.ContainsData(EFrameAnimationDataType::Face))
2574       Переходит к следующей итерации — continue;
2577     Если (!ApplyNeutralPoseCalibration(InPerformance, FrameIndex, FrameAnimData))
2579       Вызывает AnimationController.CloseBracket(bShouldTransact)
2581       Возвращает false
2584     Объявляет — const ERichCurveInterpMode CurveInterpolation = InPerformance->GetExcludedFrame(FrameIndex + 1) == EFrameRangeType::None ? InExportSettings->CurveInterpolation.GetValue() : ERichCurveInterpMode::RCIM_Linear;
2586     Перебор — for (const TPair<FString, float>& Sample : FrameAnimData.AnimationData)
2588       Объявляет — FName SampleCurveName { Sample.Key };
2590       Объявляет — const FAnimationCurveIdentifier CurveId { SampleCurveName, ERawCurveTrackTypes::RCT_Float };
2592       Если (!AddedCurves.Contains(Sample.Key))
2594         Если (!AnimationController.AddCurve(CurveId, AACF_Editable, bShouldTransact))
2596           Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Failed to add animation curve '%ls' into '%ls'", *Sample.Key, *AnimSequence->GetName())
2597           Переходит к следующей итерации — continue;
2600         Вызывает AddedCurves.Add(Sample.Key)
2603       Вызывает AnimationCurveKeys.FindOrAdd(CurveId).Add(FRichCurveKey { FrameTime, Sample.Value, 0, 0, CurveInterpolation })
2608     Объявляет — FTransform HeadPose;
2610     Если (InPerformance->InputType == EDataInputType::Audio && !InPerformance->bRealtimeAudio)
2612       Записывает в HeadPose значение InPerformance->AudioDrivenHeadPoseTransformInverse(FrameAnimData.Pose)
2614     Иначе
2617       Объявляет — FTransform RootTransform = FrameAnimData.Pose;
2621       Вызывает RootTransform.SetToRelativeTransform(ReferenceFrameRootPose)
2624       Записывает в HeadPose значение HeadBoneInitialTransform * RootTransform * HeadBoneInitialTransformInverse
2628     Объявляет — TArray<FName> SkeletonCurveNames;
2629     Вызывает AnimSequence->GetSkeleton()->GetCurveMetaDataNames(SkeletonCurveNames)
2630     Объявляет — const bool bHasHeadYawCurve = SkeletonCurveNames.Contains(HeadYawCurveName);
2633     Объявляет — const bool bHasHeadPitchCurve = SkeletonCurveNames.Contains(HeadPitchCurveName);
2634     Объявляет — const bool bHasHeadRollCurve = SkeletonCurveNames.Contains(HeadRollCurveName);
2635     Объявляет — const bool bHasHeadLocationXCurve = SkeletonCurveNames.Contains(HeadTranslationXCurveName);
2636     Объявляет — const bool bHasHeadLocationYCurve = SkeletonCurveNames.Contains(HeadTranslationYCurveName);
2637     Объявляет — const bool bHasHeadLocationZCurve = SkeletonCurveNames.Contains(HeadTranslationZCurveName);
2638     Объявляет — const bool bHasHeadIKControlSwitchCurve = SkeletonCurveNames.Contains(HeadIKCurveSwitchName);
2640     Объявляет — const FAnimationCurveIdentifier HeadYawCurveId { HeadYawCurveName, ERawCurveTrackTypes::RCT_Float };
2641     Объявляет — const FAnimationCurveIdentifier HeadPitchCurveId { HeadPitchCurveName, ERawCurveTrackTypes::RCT_Float };
2642     Объявляет — const FAnimationCurveIdentifier HeadRollCurveId { HeadRollCurveName, ERawCurveTrackTypes::RCT_Float };
2643     Объявляет — const FAnimationCurveIdentifier HeadLocationXCurveId { HeadTranslationXCurveName, ERawCurveTrackTypes::RCT_Float };
2644     Объявляет — const FAnimationCurveIdentifier HeadLocationYCurveId { HeadTranslationYCurveName, ERawCurveTrackTypes::RCT_Float };
2645     Объявляет — const FAnimationCurveIdentifier HeadLocationZCurveId { HeadTranslationZCurveName, ERawCurveTrackTypes::RCT_Float };
2646     Объявляет — const FAnimationCurveIdentifier HeadIKControlCurveId { HeadIKCurveSwitchName, ERawCurveTrackTypes::RCT_Float };
2648     Если (!AddedCurves.Contains(HeadYawCurveName.ToString()) && bHasHeadYawCurve)
2650       Вызывает AddedCurves.Add(HeadYawCurveName.ToString())
2651       Вызывает AnimationController.AddCurve(HeadYawCurveId, AACF_Editable, bShouldTransact)
2653     Если (!AddedCurves.Contains(HeadPitchCurveName.ToString()) && bHasHeadPitchCurve)
2655       Вызывает AddedCurves.Add(HeadPitchCurveName.ToString())
2656       Вызывает AnimationController.AddCurve(HeadPitchCurveId, AACF_Editable, bShouldTransact)
2658     Если (!AddedCurves.Contains(HeadRollCurveName.ToString()) && bHasHeadRollCurve)
2660       Вызывает AddedCurves.Add(HeadRollCurveName.ToString())
2661       Вызывает AnimationController.AddCurve(HeadRollCurveId, AACF_Editable, bShouldTransact)
2663     Если (!AddedCurves.Contains(HeadTranslationXCurveName.ToString()) && bHasHeadLocationXCurve)
2665       Вызывает AddedCurves.Add(HeadTranslationXCurveName.ToString())
2666       Вызывает AnimationController.AddCurve(HeadLocationXCurveId, AACF_Editable, bShouldTransact)
2668     Если (!AddedCurves.Contains(HeadTranslationYCurveName.ToString()) && bHasHeadLocationYCurve)
2670       Вызывает AddedCurves.Add(HeadTranslationYCurveName.ToString())
2671       Вызывает AnimationController.AddCurve(HeadLocationYCurveId, AACF_Editable, bShouldTransact)
2673     Если (!AddedCurves.Contains(HeadTranslationZCurveName.ToString()) && bHasHeadLocationZCurve)
2675       Вызывает AddedCurves.Add(HeadTranslationZCurveName.ToString())
2676       Вызывает AnimationController.AddCurve(HeadLocationZCurveId, AACF_Editable, bShouldTransact)
2678     Если (!AddedCurves.Contains(HeadIKCurveSwitchName.ToString()) && bHasHeadIKControlSwitchCurve)
2680       Вызывает AddedCurves.Add(HeadIKCurveSwitchName.ToString())
2681       Вызывает AnimationController.AddCurve(HeadIKControlCurveId, AACF_Editable, bShouldTransact)
2684     Если (bHasHeadYawCurve && bHasHeadPitchCurve && bHasHeadRollCurve)
2686       Вызывает AnimationCurveKeys.FindOrAdd(HeadYawCurveId).Add(FRichCurveKey(FrameTime, HeadPose.Rotator().Yaw, 0, 0, CurveInterpolation))
2687       Вызывает AnimationCurveKeys.FindOrAdd(HeadPitchCurveId).Add(FRichCurveKey(FrameTime, HeadPose.Rotator().Pitch, 0, 0, CurveInterpolation))
2688       Вызывает AnimationCurveKeys.FindOrAdd(HeadRollCurveId).Add(FRichCurveKey(FrameTime, HeadPose.Rotator().Roll, 0, 0, CurveInterpolation))
2691     Если (bHasHeadLocationXCurve && bHasHeadLocationYCurve && bHasHeadLocationZCurve)
2693       Вызывает AnimationCurveKeys.FindOrAdd(HeadLocationXCurveId).Add(FRichCurveKey(FrameTime, HeadPose.GetLocation().X, 0, 0, CurveInterpolation))
2694       Вызывает AnimationCurveKeys.FindOrAdd(HeadLocationYCurveId).Add(FRichCurveKey(FrameTime, HeadPose.GetLocation().Y, 0, 0, CurveInterpolation))
2695       Вызывает AnimationCurveKeys.FindOrAdd(HeadLocationZCurveId).Add(FRichCurveKey(FrameTime, HeadPose.GetLocation().Z, 0, 0, CurveInterpolation))
2698     Если (bHasHeadIKControlSwitchCurve)
2700       Объявляет — bool bExportHeadMovement = InExportSettings->bEnableHeadMovement && CanExportHeadMovement(InPerformance);
2701       Вызывает AnimationCurveKeys.FindOrAdd(HeadIKControlCurveId).Add(FRichCurveKey(FrameTime, bExportHeadMovement ? 1.0f : 0.0f, 0, 0, CurveInterpolation))
2705   Перебор — for (TPair<FAnimationCurveIdentifier, TArray<FRichCurveKey>>& CurveKeysPair : AnimationCurveKeys)
2707     Вызывает AnimationController.SetCurveKeys(CurveKeysPair.Key, CurveKeysPair.Value, bShouldTransact)
2711   Вызывает AnimationController.RemoveAllBoneTracks(bShouldTransact)
2713   Вызывает AnimationController.AddBoneCurve(RootBoneName, bShouldTransact)
2716   Если (InExportSettings->bExportBody)
2720     Объявляет — USkeleton* BodySkeleton = nullptr;
2721     Если (InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::ExistingSkeleton)
2723       Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(InExportSettings->TargetSkeletonOrSkeletalMesh))
2725         Записывает в BodySkeleton значение SkelMesh->GetSkeleton()
2727       Иначе
2727         Если (USkeleton* Skeleton = Cast<USkeleton>(InExportSettings->TargetSkeletonOrSkeletalMesh))
2729           Записывает в BodySkeleton значение Skeleton
2732     Иначе
2732       Если (InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::Raw)
2734         Записывает в BodySkeleton значение InExportSettings->SMPLSourceSkeletalMesh ? InExportSettings->SMPLSourceSkeletalMesh->GetSkeleton() : nullptr
2736       Иначе
2738         Записывает в BodySkeleton значение InExportSettings->SourceSkeletalMesh ? InExportSettings->SourceSkeletalMesh->GetSkeleton() : nullptr
2742     Объявляет — TMap<FString, FTransform> RefPoseMap;
2743     Если (BodySkeleton)
2745       Объявляет — const FReferenceSkeleton& RefSkeleton = BodySkeleton->GetReferenceSkeleton();
2746       Объявляет — const TArray<FTransform>& RefPoses = BodySkeleton->GetRefLocalPoses();
2747       Цикл — for (int32 BoneIdx = 0; BoneIdx < RefSkeleton.GetNum(); ++BoneIdx)
2749         Вызывает RefPoseMap.Add(RefSkeleton.GetBoneName(BoneIdx).ToString(), RefPoses[BoneIdx])
2753     Если (RefPoseMap.IsEmpty())
2755       Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Cannot export body animation: failed to build reference pose (skeleton is null or has no bones).")
2756       Вызывает AnimationController.CloseBracket(bShouldTransact)
2757       Возвращает false
2760     Объявляет — const bool bUseRefPoseForUnsolved = (InExportSettings->BodyUnsolvedBehavior == EBodyUnsolvedFrameBehavior::NeutralPose);
2762     Объявляет — TMap<FString, TArray<FTransform>> BoneTransform;
2763     Объявляет — TArray<bool> SolvedFlags;
2765     Если (InExportSettings->SourceSkeletalMesh && InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::ExistingSkeleton)
2768       Объявляет — USkeletalMesh* TargetBodyMesh = Cast<USkeletalMesh>(InExportSettings->TargetSkeletonOrSkeletalMesh);
2770       Объявляет — FMetaHumanBodyAnimRetargeter Retargeter;
2772       Если (InExportSettings->BodyRetargeter && TargetBodyMesh && Retargeter.Initialize(InExportSettings->SourceSkeletalMesh, TargetBodyMesh, InExportSettings->BodyRetargeter))
2775         Объявляет — TMap<FString, FTransform> RetargetedFrame;
2776         Объявляет — const float RetargetDeltaTime = static_cast<float>(1.0 / FrameRate.AsDecimal());
2778         Записывает в BoneTransform значение CollectBodyFrames(InPerformance, ExportFrameRange, RefPoseMap, bUseRefPoseForUnsolved, [&Retargeter, &RetargetedFrame, RetargetDeltaTime](const FFrameAnimationData& FrameAnimData) -> const TMap<FString, FTransform>* { if (FrameAnimData.RawBodyAnimationSMPLXShape.IsEmpty()) { return nullptr; } RetargetedFrame.Reset(); Retargeter.RetargetFrame(FrameAnimData.BodyAnimationData, RetargetedFrame, RetargetDeltaTime); return &RetargetedFrame; }, SolvedFlags)
2790       Иначе
2792         Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Body retargeter failed to initialize.")
2793         Вызывает AnimationController.CloseBracket(bShouldTransact)
2795         Возвращает false
2798     Иначе
2798       Если (InExportSettings->SourceSkeletalMesh && InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::PerformerSkeleton)
2801         Записывает в BoneTransform значение CollectBodyFrames(InPerformance, ExportFrameRange, RefPoseMap, bUseRefPoseForUnsolved, [](const FFrameAnimationData& FrameAnimData) -> const TMap<FString, FTransform>* { return !FrameAnimData.RawBodyAnimationSMPLXShape.IsEmpty() ? &FrameAnimData.BodyAnimationData : nullptr; }, SolvedFlags)
2807       Иначе
2807         Если (InExportSettings->SMPLSourceSkeletalMesh && InExportSettings->ExportSkeleton == EPerformanceExportSkeleton::Raw)
2810           Записывает в BoneTransform значение CollectBodyFrames(InPerformance, ExportFrameRange, RefPoseMap, bUseRefPoseForUnsolved, [](const FFrameAnimationData& FrameAnimData) -> const TMap<FString, FTransform>* { return !FrameAnimData.RawBodyAnimationSMPLXShape.IsEmpty() ? &FrameAnimData.RawBodyAnimationSMPLXData : nullptr; }, SolvedFlags)
2818     Перебор — for (const TPair<FString, TArray<FTransform>>& BoneTransformPair : BoneTransform)
2820       Объявляет — TArray<FVector3f> Position;
2821       Объявляет — TArray<FQuat4f> Rotation;
2822       Объявляет — TArray<FVector3f> Scale;
2824       Перебор — for (const FTransform& Transform : BoneTransformPair.Value)
2826         Вызывает Position.Add(FVector3f(Transform.GetLocation()))
2827         Вызывает Rotation.Add(FQuat4f(Transform.GetRotation()))
2828         Вызывает Scale.Add(FVector3f::OneVector)
2831       Вызывает AnimationController.AddBoneCurve(FName(BoneTransformPair.Key), bShouldTransact)
2832       Вызывает AnimationController.SetBoneTrackKeys(FName(BoneTransformPair.Key), Position, Rotation, Scale, bShouldTransact)
2836     Объявляет — const FName SolvedCurveName(TEXT("BodyFrameSolved"));
2837     Объявляет — const FAnimationCurveIdentifier SolvedCurveId(SolvedCurveName, ERawCurveTrackTypes::RCT_Float);
2838     Вызывает AnimationController.AddCurve(SolvedCurveId, AACF_Metadata, bShouldTransact)
2840     Объявляет — TArray<FRichCurveKey> SolvedKeys;
2841     Вызывает SolvedKeys.Reserve(SolvedFlags.Num())
2842     Цикл — for (int32 Idx = 0; Idx < SolvedFlags.Num(); ++Idx)
2844       Объявляет — const float Time = static_cast<float>(Idx) / FrameRate.AsDecimal();
2845       Вызывает SolvedKeys.Emplace(Time, SolvedFlags[Idx] ? 1.0f : 0.0f, 0.f, 0.f, ERichCurveInterpMode::RCIM_Constant)
2848     Вызывает AnimationController.SetCurveKeys(SolvedCurveId, SolvedKeys, bShouldTransact)
2853   Если (InExportSettings->bFortniteCompatibility)
2855     Перебор — for (const FName MetaDataName : { TEXT("MHFDSVersion"), TEXT("DisableFaceOverride") })
2857       Объявляет — const FAnimationCurveIdentifier MetaDataCurveId(MetaDataName, ERawCurveTrackTypes::RCT_Float);
2858       Вызывает AnimationController.AddCurve(MetaDataCurveId, AACF_Metadata, bShouldTransact)
2859       Вызывает AnimationController.SetCurveKeys(MetaDataCurveId, { FRichCurveKey(0.f, 1.f) }, bShouldTransact)
2863   Если (InExportSettings->bRemoveRedundantCurveKeys)
2865     Если (const IAnimationDataModel* DataModel = AnimSequence->GetDataModel())
2867       Перебор — for (TPair<FAnimationCurveIdentifier, TArray<FRichCurveKey>>& CurveKeysPair : AnimationCurveKeys)
2869         Объявляет — FRichCurve CurveToReduce = DataModel->GetRichCurve(CurveKeysPair.Key);
2870         Вызывает CurveToReduce.RemoveRedundantAutoTangentKeys(UE_KINDA_SMALL_NUMBER)
2871         Если (AreAllRichCurveKeysZero(CurveToReduce))
2873           Вызывает CurveToReduce.Reset()
2875         Вызывает AnimationController.SetCurveKeys(CurveKeysPair.Key, CurveToReduce.GetConstRefOfKeys(), bShouldTransact)
2881   Вызывает AnimationController.NotifyPopulated()
2882   Вызывает AnimationController.CloseBracket(bShouldTransact)
2884   Если (InExportSettings->bExportBody)
2886     Объявляет — USkeletalMesh* TargetBodyMesh = Cast<USkeletalMesh>(InExportSettings->TargetSkeletonOrSkeletalMesh);
2887     Записывает в AnimSequence->RetargetSource значение NAME_None
2888     Вызывает AnimSequence->SetRetargetSourceAsset(TargetBodyMesh)
2891   Вызывает AnimSequence->MarkPackageDirty()
2894   Если (InExportSettings->bAutoSaveAnimSequence)
2896     Объявляет — UPackage* Package = AnimSequence->GetOutermost();
2897     Объявляет — const FString PackageName = Package->GetName();
2898     Объявляет — const FString PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
2900     Объявляет — FSavePackageArgs SaveArgs;
2901     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
2902     Записывает в SaveArgs.SaveFlags значение SAVE_NoError
2903     Вызывает UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs)
2907   Если (InExportSettings->bShowExportDialog && GEditor)
2909     Объявляет — const FText NotificationText = FText::Format(LOCTEXT("AnimationExported", "'{0}' has been successfully exported [{1} keys : {2} sec(s) @ {3} Hz]"), FText::FromString(AnimSequence->GetName()), FText::AsNumber(AnimSequence->GetDataModel()->GetNumberOfKeys()), FText::AsNumber(AnimSequence->GetPlayLength()), FText::AsNumber(1.0 / FrameRate.AsInterval()));
2916     Объявляет — FNotificationInfo Info{ NotificationText };
2917     Записывает в Info.ExpireDuration значение 8.0f
2918     Записывает в Info.bUseLargeFont значение false
2919     Записывает в Info.Hyperlink значение FSimpleDelegate::CreateWeakLambda(AnimSequence, [AnimSequence] { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence); })
2923     Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewAnimationHyperlink", "Open {0}"), FText::FromString(AnimSequence->GetName()))
2924     Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2925     Если (Notification.IsValid())
2927       Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
2932   Возвращает true
2935 Возвращает false
```

<a id="sym-482664"></a>

## UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2780 · function

```
const TMap<FString,FTransform> * UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00b02(const FFrameAnimationData& FrameAnimData)
```

Лямбда AST · строки 2780–2788

```
2779 Захват лямбды — [&Retargeter, &RetargetedFrame, RetargetDeltaTime]
2781 Если (FrameAnimData.RawBodyAnimationSMPLXShape.IsEmpty())
2783   Возвращает nullptr
2785 Вызывает RetargetedFrame.Reset()
2786 Вызывает Retargeter.RetargetFrame(FrameAnimData.BodyAnimationData, RetargetedFrame, RetargetDeltaTime)
2787 Возвращает &RetargetedFrame
```

<a id="sym-482665"></a>

## UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2803 · function

```
const TMap<FString,FTransform> * UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00c02(const FFrameAnimationData& FrameAnimData)
```

Лямбда AST · строки 2803–2805

```
2802 Захват лямбды — []
2804 Возвращает !FrameAnimData.RawBodyAnimationSMPLXShape.IsEmpty() ? &FrameAnimData.BodyAnimationData : nullptr
```

<a id="sym-482666"></a>

## UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2812 · function

```
const TMap<FString,FTransform> * UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00d02(const FFrameAnimationData& FrameAnimData)
```

Лямбда AST · строки 2812–2814

```
2811 Захват лямбды — []
2813 Возвращает !FrameAnimData.RawBodyAnimationSMPLXShape.IsEmpty() ? &FrameAnimData.RawBodyAnimationSMPLXData : nullptr
```

<a id="sym-482667"></a>

## UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2920 · function

```
UMetaHumanPerformanceExportUtils::RecordAnimationSequence::__anon08dd54b00e02
```

Лямбда AST · строки 2920–2922

```
2919 Захват лямбды — [AnimSequence]
2921 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence)
```

<a id="sym-482668"></a>

## UMetaHumanPerformanceExportUtils::PromptBodyCompatibilitySkeleton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2938 · function

```
void UMetaHumanPerformanceExportUtils::PromptBodyCompatibilitySkeleton(USkeleton * InBodySkeleton)
```

AST · строки 2938–2999

```
2940 Объявляет — USkeleton* MetaHumanBaseSkeleton = FindMetaHumanBaseSkeleton();
2941 Если (!MetaHumanBaseSkeleton)
2943   Завершает вызов без значения
2946 Если (MetaHumanBaseSkeleton == InBodySkeleton)
2948   Завершает вызов без значения
2951 Объявляет — const FSoftObjectPath ExportedPath = FSoftObjectPath(InBodySkeleton);
2953 Объявляет — const bool bAlreadyCompatible = MetaHumanBaseSkeleton->GetCompatibleSkeletons().ContainsByPredicate( [&ExportedPath](const TSoftObjectPtr<USkeleton>& Entry) { return Entry.ToSoftObjectPath() == ExportedPath; });
2959 Если (bAlreadyCompatible)
2961   Завершает вызов без значения
2964 Объявляет — const FText DialogText = FText::Format(LOCTEXT("AddMetaHumanCompatibilityMessage", "A MetaHuman base skeleton was detected in this project in '{0}'.\n\n" "Would you like to register the exported skeleton as compatible with it, " "so the resulting animation can be played on MetaHuman characters?"), FText::FromString(FSoftObjectPath(MetaHumanBaseSkeleton).ToString()));
2970 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( DialogText, LOCTEXT("AddMetaHumanCompatibilityTitle", "Add MetaHuman Skeleton Compatibility?"), TEXT("SuppressAddMetaHumanCompatibility"));
2975 Записывает в Info.ConfirmText значение LOCTEXT("AddCompat_Yes", "Yes, add compatibility")
2976 Записывает в Info.CancelText значение LOCTEXT("AddCompat_No", "No")
2977 Записывает в Info.CheckBoxText значение LOCTEXT("AddCompat_Suppress", "Don't ask again")
2978 Записывает в Info.DialogMode значение FSuppressableWarningDialog::EMode::PersistUserResponse
2979 Записывает в Info.WrapMessageAt значение 0.0f
2981 Объявляет — FSuppressableWarningDialog Dialog { Info };
2982 Объявляет — const FSuppressableWarningDialog::EResult Result = Dialog.ShowModal();
2984 Объявляет — const bool bAddCompatibility = (Result == FSuppressableWarningDialog::Confirm);
2987 Если (bAddCompatibility)
2989   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
2992   Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(MetaHumanBaseSkeleton);
2995   Вызывает EditableSkeleton->AddCompatibleSkeleton(InBodySkeleton)
2997   Вызывает UEditorAssetLibrary::SaveLoadedAsset(MetaHumanBaseSkeleton)
```

<a id="sym-482669"></a>

## UMetaHumanPerformanceExportUtils::PromptBodyCompatibilitySkeleton::__anon08dd54b00f02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 2955 · function

```
UMetaHumanPerformanceExportUtils::PromptBodyCompatibilitySkeleton::__anon08dd54b00f02(const TSoftObjectPtr<USkeleton>& Entry)
```

Лямбда AST · строки 2955–2957

```
2954 Захват лямбды — [&ExportedPath]
2956 Возвращает Entry.ToSoftObjectPath() == ExportedPath
```

<a id="sym-482670"></a>

## UMetaHumanPerformanceExportUtils::CanExportFaceAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3001 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportFaceAnimation(const class UMetaHumanPerformance * InPerformance)
```

Возвращает результат InPerformance->ContainsAnimationDataType с аргументами EFrameAnimationDataType::Face. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3001–3004

```
3003 Возвращает InPerformance->ContainsAnimationDataType(EFrameAnimationDataType::Face)
```

<a id="sym-482671"></a>

## UMetaHumanPerformanceExportUtils::CanExportBodyAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3006 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportBodyAnimation(const class UMetaHumanPerformance * InPerformance)
```

Возвращает результат InPerformance->ContainsAnimationDataType с аргументами EFrameAnimationDataType::Body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3006–3009

```
3008 Возвращает InPerformance->ContainsAnimationDataType(EFrameAnimationDataType::Body)
```

<a id="sym-482672"></a>

## UMetaHumanPerformanceExportUtils::CanExportHeadMovement

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3011 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportHeadMovement(const class UMetaHumanPerformance * InPerformance)
```

Возвращает результат InPerformance->HasValidAnimationPose без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3011–3014

```
3013 Возвращает InPerformance->HasValidAnimationPose()
```

<a id="sym-482673"></a>

## UMetaHumanPerformanceExportUtils::CanExportVideoTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3016 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportVideoTrack(const class UMetaHumanPerformance * InPerformance)
```

AST · строки 3016–3027

```
3018 Если (InPerformance->InputType == EDataInputType::DepthFootage || InPerformance->InputType == EDataInputType::MonoFootage)
3020   Если (TObjectPtr<class UImgMediaSource> ImageSequence = GetCaptureFootage(InPerformance, false))
3022     Возвращает ImageSequence != nullptr
3026 Возвращает false
```

<a id="sym-482674"></a>

## UMetaHumanPerformanceExportUtils::CanExportDepthTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3029 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportDepthTrack(const class UMetaHumanPerformance * InPerformance)
```

AST · строки 3029–3040

```
3031 Если (InPerformance->InputType == EDataInputType::DepthFootage)
3033   Если (TObjectPtr<class UImgMediaSource> DepthSequence = GetCaptureFootage(InPerformance, true))
3035     Возвращает DepthSequence != nullptr
3039 Возвращает false
```

<a id="sym-482675"></a>

## UMetaHumanPerformanceExportUtils::CanExportAudioTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3042 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportAudioTrack(const class UMetaHumanPerformance * InPerformance)
```

AST · строки 3042–3045

```
3044 Возвращает InPerformance->GetAudioForProcessing() != nullptr
```

<a id="sym-482676"></a>

## UMetaHumanPerformanceExportUtils::CanExportIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3047 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportIdentity(const class UMetaHumanPerformance * InPerformance)
```

AST · строки 3047–3059

```
3049 Если (InPerformance->InputType == EDataInputType::DepthFootage)
3051   Если (InPerformance->Identity != nullptr)
3053     Объявляет — UMetaHumanIdentityFace* Face = InPerformance->Identity->FindPartOfClass<UMetaHumanIdentityFace>();
3054     Возвращает Face->IsConformalRigValid()
3058 Возвращает false
```

<a id="sym-482677"></a>

## UMetaHumanPerformanceExportUtils::CanExportLensDistortion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3061 · function

```
bool UMetaHumanPerformanceExportUtils::CanExportLensDistortion(const class UMetaHumanPerformance * InPerformance)
```

AST · строки 3061–3069

```
3063 Если (InPerformance->InputType == EDataInputType::DepthFootage || InPerformance->InputType == EDataInputType::MonoFootage)
3065   Возвращает InPerformance->FootageCaptureData && !InPerformance->FootageCaptureData->CameraCalibrations.IsEmpty()
3068 Возвращает false
```

<a id="sym-482678"></a>

## UMetaHumanPerformanceExportUtils::ApplyNeutralPoseCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceExportUtils.cpp, строка 3071 · function

```
bool UMetaHumanPerformanceExportUtils::ApplyNeutralPoseCalibration(const UMetaHumanPerformance * InPerformance,const int32 InFrameNumber,FFrameAnimationData & InOutAnimationFrame)
```

AST · строки 3071–3130

```
3078 Если (InPerformance->bNeutralPoseCalibrationEnabled && !InPerformance->IsProcessing())
3080   Объявляет — const FFrameAnimationData& NeutralAnimationFrame = InPerformance->AnimationData[InPerformance->NeutralPoseCalibrationFrame - InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value];
3081   Если (!NeutralAnimationFrame.Pose.IsValid())
3083     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Neutral pose calibration frame %i is not a solved frame", InPerformance->NeutralPoseCalibrationFrame)
3084     Возвращает false
3087   Объявляет — TArray<float> NeutralVaues;
3088   Перебор — for (const FName& Curve : InPerformance->NeutralPoseCalibrationCurves)
3090     Если (const float* NeutralValue = NeutralAnimationFrame.AnimationData.Find(Curve.ToString()))
3092       Вызывает NeutralVaues.Add(*NeutralValue)
3094     Иначе
3096       Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Neutral pose calibration curve '%ls' not found in neutral pose calibration frame %i", *Curve.ToString(), InPerformance->NeutralPoseCalibrationFrame)
3097       Возвращает false
3101   Объявляет — FMetaHumanRealtimeCalibration NeutralPoseCalibration(InPerformance->NeutralPoseCalibrationCurves, NeutralVaues, InPerformance->NeutralPoseCalibrationAlpha);
3103   Объявляет — TArray<float> AnimationValues;
3104   Перебор — for (const FName& Curve : InPerformance->NeutralPoseCalibrationCurves)
3106     Если (const float* UnCalibratedValue = InOutAnimationFrame.AnimationData.Find(Curve.ToString()))
3108       Вызывает AnimationValues.Add(*UnCalibratedValue)
3110     Иначе
3112       Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Neutral pose calibration curve '%ls' not found in frame %i", *Curve.ToString(), InFrameNumber)
3113       Возвращает false
3117   Если (!NeutralPoseCalibration.ProcessFrame(InPerformance->NeutralPoseCalibrationCurves, AnimationValues))
3119     Вызывает UE_LOGF(LogMetaHumanPerformance, Warning, "Neutral pose calibration failed for frame %i", InFrameNumber)
3120     Возвращает false
3123   Цикл — for (int32 Index = 0; Index < InPerformance->NeutralPoseCalibrationCurves.Num(); ++Index)
3125     Записывает в InOutAnimationFrame.AnimationData[InPerformance->NeutralPoseCalibrationCurves[Index].ToString()] значение AnimationValues[Index]
3129 Возвращает true
```

<a id="sym-482679"></a>

## UMetaHumanPerformanceFactoryNew::UMetaHumanPerformanceFactoryNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceFactoryNew.cpp, строка 13 · function

```
UMetaHumanPerformanceFactoryNew::UMetaHumanPerformanceFactoryNew()
```

AST · строки 13–18

```
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
17 Записывает в SupportedClass значение UMetaHumanPerformance::StaticClass()
```

<a id="sym-482680"></a>

## UMetaHumanPerformanceFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceFactoryNew.cpp, строка 20 · function

```
UObject * UMetaHumanPerformanceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 20–23

```
22 Возвращает NewObject<UMetaHumanPerformance>(InParent, InClass, InName, InFlags)
```

<a id="sym-482681"></a>

## UMetaHumanPerformanceFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceFactoryNew.cpp, строка 25 · function

```
FText UMetaHumanPerformanceFactoryNew::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanPerformanceFactory_ToolTip", "MetaHuman Performance Asset\n" "\nProduces an Animation Sequence for MetaHuman Control Rig by tracking\n" "facial expressions in video - footage from a Capture Source, imported\n" "through Capture Manager, using a SkeletalMesh obtained through\n" "MetaHuman Identity asset toolkit.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–33

```
27 Возвращает LOCTEXT("MetaHumanPerformanceFactory_ToolTip", "MetaHuman Performance Asset\n" "\nProduces an Animation Sequence for MetaHuman Control Rig by tracking\n" "facial expressions in video - footage from a Capture Source, imported\n" "through Capture Manager, using a SkeletalMesh obtained through\n" "MetaHuman Identity asset toolkit.")
```

<a id="sym-482682"></a>

## UMetaHumanPerformanceFactoryNew::UMetaHumanPerformanceFactoryNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceFactoryNew.h, строка 20 · prototype

```
UMetaHumanPerformanceFactoryNew::UMetaHumanPerformanceFactoryNew()
```

[Разбор связанной реализации](symbols-0483.md#sym-482679)

<a id="sym-482683"></a>

## UMetaHumanPerformanceFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceFactoryNew.h, строка 23 · prototype

```
UObject * UMetaHumanPerformanceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0483.md#sym-482680)

Комментарий исходника

```
~Begin UFactory interface
```

<a id="sym-482684"></a>

## UMetaHumanPerformanceFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceFactoryNew.h, строка 24 · prototype

```
FText UMetaHumanPerformanceFactoryNew::GetToolTip() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482681)

<a id="sym-482685"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanPerformance)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-482686"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanPerformance,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-482687"></a>

## FMetaHumanPerformanceModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceModule.cpp, строка 15 · function

```
void FMetaHumanPerformanceModule::StartupModule()
```

AST · строки 15–29

```
17 Вызывает FMetaHumanPerformanceStyle::Register()
20 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
21 Записывает в MediaTrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMetaHumanPerformanceMediaTrackEditor>()
22 Записывает в AudioTrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMetaHumanPerformanceAudioTrackEditor>()
24 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Записывает в PerformanceClassName значение UMetaHumanPerformance::StaticClass()->GetFName()
26 Записывает в ExportLevelSequenceCustomizationClassName значение UMetaHumanPerformanceExportLevelSequenceSettings::StaticClass()->GetFName()
27 Вызывает PropertyEditorModule.RegisterCustomClassLayout(PerformanceClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanPerformanceCustomization::MakeInstance))
28 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ExportLevelSequenceCustomizationClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanSequenceExportCustomization::MakeInstance))
```

<a id="sym-482688"></a>

## FMetaHumanPerformanceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceModule.cpp, строка 31 · function

```
void FMetaHumanPerformanceModule::ShutdownModule()
```

AST · строки 31–49

```
34 Если (ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
36   Вызывает SequencerModulePtr->UnRegisterTrackEditor(MediaTrackEditorBindingHandle)
37   Вызывает SequencerModulePtr->UnRegisterTrackEditor(AudioTrackEditorBindingHandle)
40 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
42   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(PerformanceClassName)
44   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ExportLevelSequenceCustomizationClassName)
48 Вызывает FMetaHumanPerformanceStyle::Unregister()
```

<a id="sym-482689"></a>

## FMetaHumanPerformanceModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceModule.h, строка 13 · prototype

```
void FMetaHumanPerformanceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0483.md#sym-482687)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-482690"></a>

## FMetaHumanPerformanceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceModule.h, строка 14 · prototype

```
void FMetaHumanPerformanceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0483.md#sym-482688)

<a id="sym-482691"></a>

## UMetaHumanPerformanceViewportSettings::UMetaHumanPerformanceViewportSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceViewportSettings.cpp, строка 7 · function

```
UMetaHumanPerformanceViewportSettings::UMetaHumanPerformanceViewportSettings()
```

AST · строки 7–38

```
9 Объявляет — FMetaHumanViewportState& ViewAState = ViewportState[EABImageViewMode::A];
10 Записывает в ViewAState.bShowSkeletalMesh значение true
11 Записывает в ViewAState.bShowFootage значение true
12 Записывает в ViewAState.bShowDepthMesh значение false
13 Записывает в ViewAState.bShowUndistorted значение true
15 Объявляет — FMetaHumanViewportState& ViewBState = ViewportState[EABImageViewMode::B];
16 Записывает в ViewBState.bShowSkeletalMesh значение true
17 Записывает в ViewBState.bShowFootage значение false
18 Записывает в ViewBState.bShowDepthMesh значение false
19 Записывает в ViewBState.bShowUndistorted значение true
21 Записывает в CurrentViewMode значение EABImageViewMode::B
23 Записывает в CameraState.Location значение FVector::ZeroVector
24 Записывает в CameraState.LookAt значение FVector::ZeroVector
25 Записывает в CameraState.Rotation значение FRotator::ZeroRotator
27 Объявляет — FMetaHumanPerformanceViewportState PerformanceViewAState;
28 Записывает в PerformanceViewAState.bShowControlRig значение false
30 Объявляет — FMetaHumanPerformanceViewportState PerformanceViewBState;
31 Записывает в PerformanceViewBState.bShowControlRig значение false
33 Записывает в PerformanceViewportState значение { { EABImageViewMode::A, MoveTemp(PerformanceViewAState) }, { EABImageViewMode::B, MoveTemp(PerformanceViewBState) } }
```

<a id="sym-482692"></a>

## UMetaHumanPerformanceViewportSettings::IsControlRigVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceViewportSettings.cpp, строка 40 · function

```
bool UMetaHumanPerformanceViewportSettings::IsControlRigVisible(EABImageViewMode InView) const
```

AST · строки 40–57

```
42 Если (InView == EABImageViewMode::Current)
44   Если (IsShowingSingleView())
46     Возвращает IsControlRigVisible(CurrentViewMode)
48   Иначе
50     Возвращает IsControlRigVisible(EABImageViewMode::A) || IsControlRigVisible(EABImageViewMode::B)
53 Иначе
55   Возвращает PerformanceViewportState[InView].bShowControlRig
```

<a id="sym-482693"></a>

## UMetaHumanPerformanceViewportSettings::ToggleControlRigVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceViewportSettings.cpp, строка 59 · function

```
void UMetaHumanPerformanceViewportSettings::ToggleControlRigVisibility(EABImageViewMode InView)
```

AST · строки 59–66

```
61 Вызывает check(PerformanceViewportState.Contains(InView))
63 Записывает в PerformanceViewportState[InView].bShowControlRig значение ~PerformanceViewportState[InView].bShowControlRig
65 Вызывает NotifySettingsChanged()
```

<a id="sym-482694"></a>

## UMetaHumanPerformanceViewportSettings::UMetaHumanPerformanceViewportSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceViewportSettings.h, строка 31 · prototype

```
UMetaHumanPerformanceViewportSettings::UMetaHumanPerformanceViewportSettings()
```

[Разбор связанной реализации](symbols-0483.md#sym-482691)

<a id="sym-482695"></a>

## UMetaHumanPerformanceViewportSettings::IsControlRigVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceViewportSettings.h, строка 34 · prototype

```
bool UMetaHumanPerformanceViewportSettings::IsControlRigVisible(EABImageViewMode InView) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482692)

<a id="sym-482696"></a>

## UMetaHumanPerformanceViewportSettings::ToggleControlRigVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformanceViewportSettings.h, строка 37 · prototype

```
void UMetaHumanPerformanceViewportSettings::ToggleControlRigVisibility(EABImageViewMode InView)
```

[Разбор связанной реализации](symbols-0483.md#sym-482693)

<a id="sym-482697"></a>

## FMetaHumanPerformanceCommands::FMetaHumanPerformanceCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformerCommands.cpp, строка 9 · function

```
FMetaHumanPerformanceCommands::FMetaHumanPerformanceCommands()
```

AST · строки 9–14

```
10 Инициализирует — : TCommands<FMetaHumanPerformanceCommands>(TEXT("Performance"), LOCTEXT("FMetaHumanPerformerModule", "Performance Asset Editor"), NAME_None, FMetaHumanPerformanceStyle::Get().GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-482698"></a>

## FMetaHumanPerformanceCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformerCommands.cpp, строка 16 · function

```
void FMetaHumanPerformanceCommands::RegisterCommands()
```

AST · строки 16–42

```
18 Вызывает UI_COMMAND(StartProcessingShot, "Process", "Process the current shot to generate an animation", EUserInterfaceActionType::Button, FInputChord{})
19 Вызывает UI_COMMAND(CancelProcessingShot, "Cancel", "Cancel the processing of the current shot", EUserInterfaceActionType::Button, FInputChord{})
20 Вызывает UI_COMMAND(ExportAnimation, "Export Animation", "Bake an Animation Sequence for the current shot", EUserInterfaceActionType::Button, FInputChord{})
21 Вызывает UI_COMMAND(ExportLevelSequence, "Export Level Sequence", "Exports a Level Sequence that matches the sequence in this Performance. Not available when Body Tracking.", EUserInterfaceActionType::Button, FInputChord{})
22 Вызывает UI_COMMAND(ToggleRig, "Skeletal Mesh", "Toggle Skeletal Mesh visibility", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::Nine })
23 Вызывает UI_COMMAND(ToggleFootage, "Footage", "Toggle Footage visibility", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::Eight })
24 Вызывает UI_COMMAND(ToggleControlRigDisplay, "Control Rig", "Toggle the Control Rig display", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::C })
26 Вызывает ViewSetupStore.SetNum(4)
27 Вызывает ViewSetupRestore.SetNum(ViewSetupStore.Num())
29 Вызывает UI_COMMAND(ViewSetupStore[0], "View Setup 1 Store", "Save the view setup in slot 1", EUserInterfaceActionType::Button, FInputChord{ EKeys::One, EModifierKey::Shift | EModifierKey::Control })
30 Вызывает UI_COMMAND(ViewSetupRestore[0], "View Setup 1 Restore", "Restore the view setup in slot 1", EUserInterfaceActionType::Button, FInputChord{ EKeys::One, EModifierKey::Control })
32 Вызывает UI_COMMAND(ViewSetupStore[1], "View Setup 2 Store", "Save the view setup in slot 2", EUserInterfaceActionType::Button, FInputChord{ EKeys::Two, EModifierKey::Shift | EModifierKey::Control })
33 Вызывает UI_COMMAND(ViewSetupRestore[1], "View Setup 2 Restore", "Restore the view setup in slot 2", EUserInterfaceActionType::Button, FInputChord{ EKeys::Two, EModifierKey::Control })
35 Вызывает UI_COMMAND(ViewSetupStore[2], "View Setup 3 Store", "Save the view setup in slot 3", EUserInterfaceActionType::Button, FInputChord{ EKeys::Three, EModifierKey::Shift | EModifierKey::Control })
36 Вызывает UI_COMMAND(ViewSetupRestore[2], "View Setup 3 Restore", "Restore the view setup in slot 3", EUserInterfaceActionType::Button, FInputChord{ EKeys::Three, EModifierKey::Control })
38 Вызывает UI_COMMAND(ViewSetupStore[3], "View Setup 4 Store", "Save the view setup in slot 4", EUserInterfaceActionType::Button, FInputChord{ EKeys::Four, EModifierKey::Shift | EModifierKey::Control })
39 Вызывает UI_COMMAND(ViewSetupRestore[3], "View Setup 4 Restore", "Restore the view setup in slot 4", EUserInterfaceActionType::Button, FInputChord{ EKeys::Four, EModifierKey::Control })
41 Вызывает UI_COMMAND(ToggleShowFramesAsTheyAreProcessed, "Show frames as they are processed", "Toggle show frames as they are processed", EUserInterfaceActionType::Button, FInputChord{ EKeys::F, EModifierKey::Control })
```

<a id="sym-482699"></a>

## FMetaHumanPerformanceCommands::FMetaHumanPerformanceCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformerCommands.h, строка 12 · prototype

```
FMetaHumanPerformanceCommands::FMetaHumanPerformanceCommands()
```

[Разбор связанной реализации](symbols-0483.md#sym-482697)

<a id="sym-482700"></a>

## FMetaHumanPerformanceCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/MetaHumanPerformerCommands.h, строка 15 · prototype

```
void FMetaHumanPerformanceCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0483.md#sym-482698)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-482701"></a>

## FMetaHumanPerformanceAudioSection::FMetaHumanPerformanceAudioSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.cpp, строка 9 · function

```
FMetaHumanPerformanceAudioSection::FMetaHumanPerformanceAudioSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 9–14

```
10 Инициализирует — : FAudioSection{ InSection, InSequencer } , SequencerPtr(InSequencer) , Section(&InSection)
13 Пустое тело функции.
```

<a id="sym-482702"></a>

## FMetaHumanPerformanceAudioSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.cpp, строка 16 · function

```
bool FMetaHumanPerformanceAudioSection::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-482703"></a>

## FMetaHumanPerformanceAudioSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.cpp, строка 21 · function

```
bool FMetaHumanPerformanceAudioSection::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-482704"></a>

## FMetaHumanPerformanceAudioSection::OnPaintSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.cpp, строка 26 · function

```
int32 FMetaHumanPerformanceAudioSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 26–48

```
29 Объявляет — int32 LayerId = FAudioSection::OnPaintSection(InPainter);
31 Объявляет — const UMetaHumanPerformanceMovieSceneAudioSection* MHSection = CastChecked<UMetaHumanPerformanceMovieSceneAudioSection>(Section);
32 Объявляет — const UMetaHumanPerformance* Performance = MHSection->PerformanceShot;
34 Объявляет — TSharedPtr<ISequencer> ISequencer = SequencerPtr.Pin();
35 Если (ISequencer.IsValid() && Performance)
37   Записывает в LayerId значение MetaHumanSectionPainterHelper::PaintExcludedFrames(InPainter, LayerId, ISequencer.Get(), Section)
39   Записывает в LayerId значение MetaHumanPerformanceSectionPainterHelper::PaintAnimationResults(InPainter, LayerId, ISequencer.Get(), Section, Performance, true)
41   Если (Performance->IsProcessing() && Performance->InputType == EDataInputType::Audio)
43     Записывает в LayerId значение MetaHumanPerformanceSectionPainterHelper::PaintCurrentProcessingStage(InPainter, LayerId, ISequencer.Get(), Section, Performance)
47 Возвращает LayerId
```

<a id="sym-482705"></a>

## FMetaHumanPerformanceAudioSection::FMetaHumanPerformanceAudioSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.h, строка 11 · prototype

```
FMetaHumanPerformanceAudioSection::FMetaHumanPerformanceAudioSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482701)

<a id="sym-482706"></a>

## FMetaHumanPerformanceAudioSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.h, строка 14 · prototype

```
bool FMetaHumanPerformanceAudioSection::SectionIsResizable() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482702)

Комментарий исходника

```
ISequencerSectionInterface
```

<a id="sym-482707"></a>

## FMetaHumanPerformanceAudioSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.h, строка 15 · prototype

```
bool FMetaHumanPerformanceAudioSection::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482703)

<a id="sym-482708"></a>

## FMetaHumanPerformanceAudioSection::OnPaintSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioSection.h, строка 16 · prototype

```
int32 FMetaHumanPerformanceAudioSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482704)

<a id="sym-482709"></a>

## FMetaHumanPerformanceAudioTrackEditor::FMetaHumanPerformanceAudioTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 9 · function

```
FMetaHumanPerformanceAudioTrackEditor::FMetaHumanPerformanceAudioTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 9–12

```
10 Инициализирует — : FAudioTrackEditor{ InSequencer }
11 Пустое тело функции.
```

<a id="sym-482710"></a>

## FMetaHumanPerformanceAudioTrackEditor::SupportsSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 14 · function

```
bool FMetaHumanPerformanceAudioTrackEditor::SupportsSequence(class UMovieSceneSequence * InSequence) const
```

AST · строки 14–17

```
16 Возвращает InSequence && InSequence->IsA(UMetaHumanSceneSequence::StaticClass())
```

<a id="sym-482711"></a>

## FMetaHumanPerformanceAudioTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 19 · function

```
bool FMetaHumanPerformanceAudioTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 19–22

```
21 Возвращает TrackClass.Get() && TrackClass.Get()->IsChildOf(UMovieSceneAudioTrack::StaticClass())
```

<a id="sym-482712"></a>

## FMetaHumanPerformanceAudioTrackEditor::BuildAddTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 24 · function

```
void FMetaHumanPerformanceAudioTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-482713"></a>

## FMetaHumanPerformanceAudioTrackEditor::BuildOutlinerEditWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 28 · function

```
TSharedPtr<SWidget> FMetaHumanPerformanceAudioTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 28–31

```
30 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-482714"></a>

## FMetaHumanPerformanceAudioTrackEditor::BuildObjectBindingTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 33 · function

```
void FMetaHumanPerformanceAudioTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-482715"></a>

## FMetaHumanPerformanceAudioTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.cpp, строка 37 · function

```
TSharedRef<ISequencerSection> FMetaHumanPerformanceAudioTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 37–41

```
39 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
40 Возвращает MakeShareable(new FMetaHumanPerformanceAudioSection(SectionObject, GetSequencer()))
```

<a id="sym-482716"></a>

## FMetaHumanPerformanceAudioTrackEditor::CreateTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 16 · function

```
TSharedRef<ISequencerTrackEditor> FMetaHumanPerformanceAudioTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

Возвращает результат MakeShareable с аргументами new FMetaHumanPerformanceAudioTrackEditor{ InOwningSequencer } . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FMetaHumanPerformanceAudioTrackEditor{ InOwningSequencer } )
```

<a id="sym-482717"></a>

## FMetaHumanPerformanceAudioTrackEditor::GetAnimatedPropertyTypes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 25 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMetaHumanPerformanceAudioTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 25–28

```
27 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>{}
```

<a id="sym-482718"></a>

## FMetaHumanPerformanceAudioTrackEditor::FMetaHumanPerformanceAudioTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 30 · prototype

```
FMetaHumanPerformanceAudioTrackEditor::FMetaHumanPerformanceAudioTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482709)

<a id="sym-482719"></a>

## FMetaHumanPerformanceAudioTrackEditor::SupportsSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 33 · prototype

```
bool FMetaHumanPerformanceAudioTrackEditor::SupportsSequence(class UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482710)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-482720"></a>

## FMetaHumanPerformanceAudioTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 34 · prototype

```
bool FMetaHumanPerformanceAudioTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482711)

<a id="sym-482721"></a>

## FMetaHumanPerformanceAudioTrackEditor::BuildObjectBindingTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 35 · prototype

```
void FMetaHumanPerformanceAudioTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0483.md#sym-482714)

<a id="sym-482722"></a>

## FMetaHumanPerformanceAudioTrackEditor::BuildAddTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 36 · prototype

```
void FMetaHumanPerformanceAudioTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0483.md#sym-482712)

<a id="sym-482723"></a>

## FMetaHumanPerformanceAudioTrackEditor::BuildOutlinerEditWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 37 · prototype

```
TSharedPtr<SWidget> FMetaHumanPerformanceAudioTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0483.md#sym-482713)

<a id="sym-482724"></a>

## FMetaHumanPerformanceAudioTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceAudioTrackEditor.h, строка 38 · prototype

```
TSharedRef<ISequencerSection> FMetaHumanPerformanceAudioTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0483.md#sym-482715)

<a id="sym-482725"></a>

## FMetaHumanPerformanceMediaSection::FMetaHumanPerformanceMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.cpp, строка 12 · function

```
FMetaHumanPerformanceMediaSection::FMetaHumanPerformanceMediaSection(UMovieSceneMediaSection & InSection,TSharedPtr<class FTrackEditorThumbnailPool> InThumbnailPool,TSharedPtr<class ISequencer> InSequencer)
```

AST · строки 12–15

```
13 Инициализирует — : FMetaHumanMediaSection{ InSection, InThumbnailPool, InSequencer }
14 Пустое тело функции.
```

<a id="sym-482726"></a>

## FMetaHumanPerformanceMediaSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.cpp, строка 17 · function

```
bool FMetaHumanPerformanceMediaSection::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-482727"></a>

## FMetaHumanPerformanceMediaSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.cpp, строка 22 · function

```
bool FMetaHumanPerformanceMediaSection::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-482728"></a>

## FMetaHumanPerformanceMediaSection::OnPaintSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.cpp, строка 27 · function

```
int32 FMetaHumanPerformanceMediaSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 27–48

```
30 Объявляет — int32 LayerId = FMetaHumanMediaSection::OnPaintSection(InPainter);
32 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
33 Если (Sequencer.IsValid())
35   Объявляет — const UMetaHumanPerformanceMovieSceneMediaSection* MHSection = CastChecked<UMetaHumanPerformanceMovieSceneMediaSection>(Section);
36   Если (const UMetaHumanPerformance* Performance = MHSection->PerformanceShot)
38     Записывает в LayerId значение MetaHumanPerformanceSectionPainterHelper::PaintAnimationResults(InPainter, LayerId, Sequencer.Get(), Section, Performance, false)
40     Если (Performance->IsProcessing() && Performance->InputType != EDataInputType::Audio && !MHSection->bIsDepthTrack)
42       Записывает в LayerId значение MetaHumanPerformanceSectionPainterHelper::PaintCurrentProcessingStage(InPainter, LayerId, Sequencer.Get(), Section, Performance)
47 Возвращает LayerId
```

<a id="sym-482729"></a>

## MetaHumanPerformanceSectionPainterHelper::PaintAnimationResults

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.cpp, строка 73 · function

```
int32 MetaHumanPerformanceSectionPainterHelper::PaintAnimationResults(FSequencerSectionPainter & InPainter,int32 InLayerId,const ISequencer * InSequencer,const UMovieSceneSection * InSection,const UMetaHumanPerformance * InPerformance,bool bInPaintAudioSection)
```

AST · строки 73–162

```
75 Объявляет — int32 LayerId = InLayerId + 1;
77 Объявляет — const FSlateBrush* SingleFrameBrush = FAppStyle::Get().GetBrush("Sequencer.LayerBar.Background");
78 Объявляет — const FFrameRate ProcessingFrameRate = InPerformance->GetFrameRate();
79 Объявляет — const FFrameRate SourceRate = ProcessingFrameRate.IsValid() ? ProcessingFrameRate : InSequencer->GetRootDisplayRate();
81 Объявляет — const TRange<FFrameNumber> SectionRange = InSection->GetRange();
82 Объявляет — const FFrameNumber& SectionStartFrame = SectionRange.GetLowerBoundValue();
83 Объявляет — const FFrameNumber& SectionEndFrame = SectionRange.GetUpperBoundValue();
84 Объявляет — const FFrameNumber SectionLength = SectionEndFrame - SectionStartFrame;
86 Объявляет — const FFrameTime SectionStartFrameSourceRate = FFrameRate::TransformTime(SectionStartFrame, InSequencer->GetRootTickResolution(), SourceRate);
87 Объявляет — const int32 SectionStartFrameOffset = InPerformance->GetProcessingLimitFrameRange().GetLowerBoundValue().Value - SectionStartFrameSourceRate.GetFrame().Value;
89 Объявляет — const FGeometry& Geometry = InPainter.SectionGeometry;
90 Объявляет — const FPaintGeometry PaintGeometry = Geometry.ToPaintGeometry();
91 Объявляет — const FVector2f& PaintSize = PaintGeometry.GetLocalSize();
93 Объявляет — TArray<TTuple<int32, int32, FLinearColor>> PaintFrameRanges;
94 Объявляет — int32 StartFrame = SectionStartFrameOffset;
95 Объявляет — FLinearColor RangePaintColor;
96 Объявляет — bool bPaintingRange = false;
97 Объявляет — bool bContainsData = false;
99 Цикл — for (int32 FrameNumber = 0; FrameNumber < InPerformance->AnimationData.Num(); ++FrameNumber)
101   Объявляет — const FFrameAnimationData& AnimationData = InPerformance->AnimationData[FrameNumber];
102   Объявляет — bool bShouldPaint = bInPaintAudioSection ? (AnimationData.AudioProcessingMode != EAudioProcessingMode::Undefined) : (AnimationData.AudioProcessingMode != EAudioProcessingMode::FullFace);
103   Объявляет — FLinearColor PaintColor = bInPaintAudioSection ? UEColorGreen : AnimationQualityColors[AnimationData.AnimationQuality];
105   Если (FrameNumber == 0)
107     Записывает в bPaintingRange значение bShouldPaint
108     Записывает в RangePaintColor значение PaintColor
109     Записывает в bContainsData значение AnimationData.ContainsData(EFrameAnimationDataType::Any)
112   Объявляет — const int32 OffsetFrameNumber = FrameNumber + SectionStartFrameOffset;
114   Если (bShouldPaint != bPaintingRange || bContainsData != AnimationData.ContainsData(EFrameAnimationDataType::Any) || PaintColor != RangePaintColor)
117     Если (bPaintingRange && bContainsData)
118       Вызывает PaintFrameRanges.Add({StartFrame, OffsetFrameNumber, RangePaintColor})
121     Записывает в StartFrame значение OffsetFrameNumber
124   Записывает в bPaintingRange значение bShouldPaint
125   Записывает в bContainsData значение AnimationData.ContainsData(EFrameAnimationDataType::Any)
126   Записывает в RangePaintColor значение PaintColor
129 Объявляет — int32 EndFrame = InPerformance->AnimationData.Num() + SectionStartFrameOffset;
130 Если (bPaintingRange && bContainsData && (StartFrame != EndFrame))
132   Вызывает PaintFrameRanges.Add({StartFrame, EndFrame, RangePaintColor})
135 Перебор — for (const TTuple<int32, int32, FLinearColor>& PaintFrameRange : PaintFrameRanges)
137   Объявляет — FLinearColor Color = PaintFrameRange.Get<2>();
138   Объявляет — const FFrameTime StartFrameTime = FFrameRate::TransformTime(FFrameTime{ PaintFrameRange.Get<0>() }, SourceRate, InSequencer->GetRootTickResolution());
139   Объявляет — const FFrameTime EndFrameTime = FFrameRate::TransformTime(FFrameTime{ PaintFrameRange.Get<1>() }, SourceRate, InSequencer->GetRootTickResolution());
141   Объявляет — const float StartFramePosition = PaintSize.X * StartFrameTime.FrameNumber.Value / SectionLength.Value;
142   Объявляет — const float EndFramePosition = PaintSize.X * EndFrameTime.FrameNumber.Value / SectionLength.Value;
143   Объявляет — const float PaintFrameSize = EndFramePosition - StartFramePosition;
145   Объявляет — float FullHeight = PaintSize.Y;
146   Объявляет — float PegMarginHeight = FullHeight * 0.33f;
147   Объявляет — float ProgressIndicatorHeight = FullHeight * 0.47f;
148   Объявляет — float YOffset = PegMarginHeight * 1.1f;
150   Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry( FVector2f{ PaintFrameSize, ProgressIndicatorHeight}, FSlateLayoutTransform(FVector2f{ StartFramePosition, YOffset })), SingleFrameBrush, ESlateDrawEffect::InvertAlpha, Color )
161 Возвращает LayerId
```

<a id="sym-482730"></a>

## MetaHumanPerformanceSectionPainterHelper::PaintCurrentProcessingStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.cpp, строка 164 · function

```
int32 MetaHumanPerformanceSectionPainterHelper::PaintCurrentProcessingStage(FSequencerSectionPainter & InPainter,int32 InLayerId,const ISequencer * InSequencer,const UMovieSceneSection * InSection,const UMetaHumanPerformance * InPerformance)
```

AST · строки 164–216

```
166 Объявляет — int32 LayerId = InLayerId + 100;
168 Объявляет — int32 PipelineStage = (InPerformance->GetPipelineStage() + 1) + (InPerformance->GetPipelineFrameRange() * InPerformance->GetTotalPipelineStage());
169 Объявляет — int32 TotalPipelineStage = InPerformance->GetTotalPipelineStage() * InPerformance->GetPipelineFrameRanges();
171 Объявляет — const FString CustomText = FString::Printf(TEXT("Processing stage %d of %d"), PipelineStage, TotalPipelineStage);
174 Объявляет — const FSlateFontInfo FontInfo = FAppStyle::GetFontStyle("SmallFont");
175 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
176 Объявляет — const FVector2f TextSize = FontMeasure->Measure(CustomText, FontInfo);
177 Объявляет — FVector2D TextOffset(EForceInit::ForceInitToZero);
178 Объявляет — FMargin ContentPadding = FMargin(8.0f, 15.0f);
180 Объявляет — const float AvailableSectionHeight = InPainter.SectionGeometry.Size.Y - 9.0f;
181 Объявляет — float FontHeight = FontInfo.Size + 4.f;
183 Объявляет — constexpr float TextYOffsetFromTop = 13.0f;
185 Объявляет — const FVector2f SectionSize = InPainter.SectionGeometry.GetLocalSize();
187 Объявляет — FVector2D TopLeft = InPainter.SectionGeometry.AbsoluteToLocal(InPainter.SectionClippingRect.GetTopLeft());
188 Записывает в TextOffset.X значение SectionSize.X - TextSize.X - ContentPadding.Right
189 Обновляет TextOffset.Y операцией += с TextYOffsetFromTop
191 Объявляет — FColor TextColor(220, 220, 220);
192 Записывает в TextColor.A значение static_cast<uint8>(InPainter.GhostAlpha * 255)
194 Вызывает FSlateDrawElement::MakeText( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset + FVector2D(1.f, 1.f))), CustomText, FontInfo, ESlateDrawEffect::None, FLinearColor(0, 0, 0, .5f * InPainter.GhostAlpha) )
204 Вызывает FSlateDrawElement::MakeText( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), CustomText, FontInfo, ESlateDrawEffect::None, TextColor )
215 Возвращает InLayerId + 1
```

<a id="sym-482731"></a>

## FMetaHumanPerformanceMediaSection::FMetaHumanPerformanceMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.h, строка 16 · prototype

```
FMetaHumanPerformanceMediaSection::FMetaHumanPerformanceMediaSection(UMovieSceneMediaSection & InSection,TSharedPtr<class FTrackEditorThumbnailPool> InThumbnailPool,TSharedPtr<class ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482725)

<a id="sym-482732"></a>

## FMetaHumanPerformanceMediaSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.h, строка 19 · prototype

```
bool FMetaHumanPerformanceMediaSection::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482726)

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-482733"></a>

## FMetaHumanPerformanceMediaSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.h, строка 20 · prototype

```
bool FMetaHumanPerformanceMediaSection::SectionIsResizable() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482727)

<a id="sym-482734"></a>

## FMetaHumanPerformanceMediaSection::OnPaintSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.h, строка 21 · prototype

```
int32 FMetaHumanPerformanceMediaSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482728)

<a id="sym-482735"></a>

## MetaHumanPerformanceSectionPainterHelper::PaintAnimationResults

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.h, строка 27 · prototype

```
int32 MetaHumanPerformanceSectionPainterHelper::PaintAnimationResults(FSequencerSectionPainter & InPainter,int32 InLayerId,const ISequencer * InSequencer,const UMovieSceneSection * InSection,const UMetaHumanPerformance * InPerformance,bool bInPaintAudioSection)
```

[Разбор связанной реализации](symbols-0483.md#sym-482729)

<a id="sym-482736"></a>

## MetaHumanPerformanceSectionPainterHelper::PaintCurrentProcessingStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaSection.h, строка 28 · prototype

```
int32 MetaHumanPerformanceSectionPainterHelper::PaintCurrentProcessingStage(FSequencerSectionPainter & InPainter,int32 InLayerId,const ISequencer * InSequencer,const UMovieSceneSection * InSection,const UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482730)

<a id="sym-482737"></a>

## FMetaHumanPerformanceMediaTrackEditor::FMetaHumanPerformanceMediaTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.cpp, строка 10 · function

```
FMetaHumanPerformanceMediaTrackEditor::FMetaHumanPerformanceMediaTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 10–13

```
11 Инициализирует — : FMetaHumanMediaTrackEditor{ InSequencer }
12 Пустое тело функции.
```

<a id="sym-482738"></a>

## FMetaHumanPerformanceMediaTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.cpp, строка 15 · function

```
bool FMetaHumanPerformanceMediaTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 15–18

```
17 Возвращает TrackClass.Get() && TrackClass.Get()->IsChildOf(UMetaHumanPerformanceMovieSceneMediaTrack::StaticClass())
```

<a id="sym-482739"></a>

## FMetaHumanPerformanceMediaTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.cpp, строка 20 · function

```
TSharedRef<ISequencerSection> FMetaHumanPerformanceMediaTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack &,FGuid)
```

AST · строки 20–25

```
22 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
23 Объявляет — UMetaHumanPerformanceMovieSceneMediaSection* MovieSceneMediaSection = CastChecked<UMetaHumanPerformanceMovieSceneMediaSection>(&SectionObject);
24 Возвращает MakeShared<FMetaHumanPerformanceMediaSection>(*MovieSceneMediaSection, GetThumbnailPool(), GetSequencer())
```

<a id="sym-482740"></a>

## FMetaHumanPerformanceMediaTrackEditor::CreateTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.h, строка 21 · function

```
TSharedRef<ISequencerTrackEditor> FMetaHumanPerformanceMediaTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

AST · строки 21–24

```
23 Возвращает MakeShared<FMetaHumanPerformanceMediaTrackEditor>(InOwningSequencer)
```

<a id="sym-482741"></a>

## FMetaHumanPerformanceMediaTrackEditor::FMetaHumanPerformanceMediaTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.h, строка 26 · prototype

```
FMetaHumanPerformanceMediaTrackEditor::FMetaHumanPerformanceMediaTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482737)

<a id="sym-482742"></a>

## FMetaHumanPerformanceMediaTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.h, строка 29 · prototype

```
bool FMetaHumanPerformanceMediaTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482738)

Комментарий исходника

```
~ FMovieSceneTrackEditor interface
```

<a id="sym-482743"></a>

## FMetaHumanPerformanceMediaTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMediaTrackEditor.h, строка 30 · prototype

```
TSharedRef<ISequencerSection> FMetaHumanPerformanceMediaTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0483.md#sym-482739)

<a id="sym-482744"></a>

## UMetaHumanPerformanceMovieSceneAudioSection::UMetaHumanPerformanceMovieSceneAudioSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneAudioSection.cpp, строка 8 · function

```
UMetaHumanPerformanceMovieSceneAudioSection::UMetaHumanPerformanceMovieSceneAudioSection(const FObjectInitializer & InObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super{ InObjectInitializer }
10 Пустое тело функции.
```

<a id="sym-482745"></a>

## UMetaHumanPerformanceMovieSceneAudioSection::UMetaHumanPerformanceMovieSceneAudioSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneAudioSection.h, строка 19 · prototype

```
UMetaHumanPerformanceMovieSceneAudioSection::UMetaHumanPerformanceMovieSceneAudioSection(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482744)

<a id="sym-482746"></a>

## UMetaHumanPerformanceMovieSceneAudioTrack::UMetaHumanPerformanceMovieSceneAudioTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneAudioTrack.cpp, строка 9 · function

```
UMetaHumanPerformanceMovieSceneAudioTrack::UMetaHumanPerformanceMovieSceneAudioTrack(const FObjectInitializer & InObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super{ InObjectInitializer }
13 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::None()
```

<a id="sym-482747"></a>

## UMetaHumanPerformanceMovieSceneAudioTrack::CreateNewSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneAudioTrack.cpp, строка 16 · function

```
UMovieSceneSection * UMetaHumanPerformanceMovieSceneAudioTrack::CreateNewSection()
```

AST · строки 16–19

```
18 Возвращает NewObject<UMetaHumanPerformanceMovieSceneAudioSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-482748"></a>

## UMetaHumanPerformanceMovieSceneAudioTrack::UMetaHumanPerformanceMovieSceneAudioTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneAudioTrack.h, строка 20 · prototype

```
UMetaHumanPerformanceMovieSceneAudioTrack::UMetaHumanPerformanceMovieSceneAudioTrack(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482746)

<a id="sym-482749"></a>

## UMetaHumanPerformanceMovieSceneAudioTrack::CreateNewSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneAudioTrack.h, строка 23 · prototype

```
UMovieSceneSection * UMetaHumanPerformanceMovieSceneAudioTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0483.md#sym-482747)

Комментарий исходника

```
~ UMovieSceneTrack interface
```

<a id="sym-482750"></a>

## UMetaHumanPerformanceMovieSceneMediaSection::UMetaHumanPerformanceMovieSceneMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaSection.cpp, строка 8 · function

```
UMetaHumanPerformanceMovieSceneMediaSection::UMetaHumanPerformanceMovieSceneMediaSection(const FObjectInitializer & InObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super{ InObjectInitializer }
10 Пустое тело функции.
```

<a id="sym-482751"></a>

## UMetaHumanPerformanceMovieSceneMediaSection::UMetaHumanPerformanceMovieSceneMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaSection.h, строка 19 · prototype

```
UMetaHumanPerformanceMovieSceneMediaSection::UMetaHumanPerformanceMovieSceneMediaSection(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482750)

<a id="sym-482752"></a>

## UMetaHumanPerformanceMovieSceneMediaTrack::UMetaHumanPerformanceMovieSceneMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaTrack.cpp, строка 9 · function

```
UMetaHumanPerformanceMovieSceneMediaTrack::UMetaHumanPerformanceMovieSceneMediaTrack(const FObjectInitializer & InObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super{ InObjectInitializer }
11 Пустое тело функции.
```

<a id="sym-482753"></a>

## UMetaHumanPerformanceMovieSceneMediaTrack::AddNewMediaSourceOnRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaTrack.cpp, строка 14 · function

```
UMovieSceneSection * UMetaHumanPerformanceMovieSceneMediaTrack::AddNewMediaSourceOnRow(UMediaSource & MediaSource,FFrameNumber Time,int32 RowIndex)
```

AST · строки 14–32

```
16 Объявляет — const float DefaultMediaSectionDuration = 1.0f;
17 Объявляет — FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
18 Объявляет — FFrameTime DurationToUse = DefaultMediaSectionDuration * TickResolution;
21 Объявляет — UMetaHumanPerformanceMovieSceneMediaSection* NewSection = NewObject<UMetaHumanPerformanceMovieSceneMediaSection>(this, NAME_None, RF_Transactional);
22 Вызывает check(NewSection)
24 Вызывает NewSection->InitialPlacementOnRow(GetAllSections(), Time, DurationToUse.FrameNumber.Value, RowIndex)
25 Вызывает NewSection->SetMediaSource(&MediaSource)
27 Вызывает AddSection(*NewSection)
29 Вызывает NewSection->AddChannelToMovieSceneSection()
31 Возвращает NewSection
```

<a id="sym-482754"></a>

## UMetaHumanPerformanceMovieSceneMediaTrack::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaTrack.cpp, строка 34 · function

```
bool UMetaHumanPerformanceMovieSceneMediaTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 34–37

```
36 Возвращает SectionClass == UMetaHumanPerformanceMovieSceneMediaSection::StaticClass()
```

<a id="sym-482755"></a>

## UMetaHumanPerformanceMovieSceneMediaTrack::UMetaHumanPerformanceMovieSceneMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaTrack.h, строка 19 · prototype

```
UMetaHumanPerformanceMovieSceneMediaTrack::UMetaHumanPerformanceMovieSceneMediaTrack(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482752)

<a id="sym-482756"></a>

## UMetaHumanPerformanceMovieSceneMediaTrack::AddNewMediaSourceOnRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaTrack.h, строка 22 · prototype

```
UMovieSceneSection * UMetaHumanPerformanceMovieSceneMediaTrack::AddNewMediaSourceOnRow(UMediaSource & MediaSource,FFrameNumber Time,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0483.md#sym-482753)

Комментарий исходника

```
~ UMovieSceneMediaTrack interface
```

<a id="sym-482757"></a>

## UMetaHumanPerformanceMovieSceneMediaTrack::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceMovieSceneMediaTrack.h, строка 23 · prototype

```
bool UMetaHumanPerformanceMovieSceneMediaTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482754)

<a id="sym-482758"></a>

## FMetaHumanPerformancePlaybackContext::GetPlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformancePlaybackContext.cpp, строка 6 · function

```
UObject * FMetaHumanPerformancePlaybackContext::GetPlaybackContext() const
```

AST · строки 6–18

```
8 Объявляет — UWorld* Context = WeakCurrentContext.Get();
9 Если (Context != nullptr)
11   Возвращает Context
14 Записывает в Context значение ComputePlaybackContext()
15 Вызывает check(Context)
16 Записывает в WeakCurrentContext значение Context
17 Возвращает Context
```

<a id="sym-482759"></a>

## FMetaHumanPerformancePlaybackContext::ComputePlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformancePlaybackContext.cpp, строка 20 · function

```
UWorld * FMetaHumanPerformancePlaybackContext::ComputePlaybackContext() const
```

AST · строки 20–43

```
22 Объявляет — UWorld* EditorWorld = nullptr;
24 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
26   Если (Context.WorldType == EWorldType::PIE)
28     Объявляет — UWorld* ThisWorld = Context.World();
29     Если (ThisWorld)
31       Записывает в EditorWorld значение ThisWorld
32       Выходит из ближайшего цикла или switch — break;
35   Иначе
35     Если (Context.WorldType == EWorldType::Editor)
37       Записывает в EditorWorld значение Context.World()
41 Вызывает check(EditorWorld)
42 Возвращает EditorWorld
```

<a id="sym-482760"></a>

## FMetaHumanPerformancePlaybackContext::GetPlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformancePlaybackContext.h, строка 12 · prototype

```
UObject * FMetaHumanPerformancePlaybackContext::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482758)

<a id="sym-482761"></a>

## FMetaHumanPerformancePlaybackContext::ComputePlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformancePlaybackContext.h, строка 15 · prototype

```
class:UWorld * FMetaHumanPerformancePlaybackContext::ComputePlaybackContext() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482759)

<a id="sym-482762"></a>

## UMetaHumanPerformanceSequence::UMetaHumanPerformanceSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 15 · function

```
UMetaHumanPerformanceSequence::UMetaHumanPerformanceSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super{ ObjectInitializer } , MovieScene{ nullptr }
18 Пустое тело функции.
```

<a id="sym-482763"></a>

## UMetaHumanPerformanceSequence::BindPossessableObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 21 · function

```
void UMetaHumanPerformanceSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 21–27

```
23 Если (Context != nullptr)
25   Вызывает Bindings.Emplace(ObjectId, &PossessedObject)
```

<a id="sym-482764"></a>

## UMetaHumanPerformanceSequence::CanPossessObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 29 · function

```
bool UMetaHumanPerformanceSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

AST · строки 29–32

```
31 Возвращает Object.IsA<AActor>() || Object.IsA<UActorComponent>() || Object.IsA<UAnimInstance>()
```

<a id="sym-482765"></a>

## UMetaHumanPerformanceSequence::LocateBoundObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 34 · function

```
void UMetaHumanPerformanceSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 34–40

```
36 Если (Context != nullptr && Bindings.Contains(ObjectId))
38   Вызывает OutObjects.Add(Bindings[ObjectId])
```

<a id="sym-482766"></a>

## UMetaHumanPerformanceSequence::GetMovieScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 42 · function

```
UMovieScene * UMetaHumanPerformanceSequence::GetMovieScene() const
```

AST · строки 42–46

```
44 Вызывает checkf(MovieScene != nullptr, TEXT("Invalid MovieScene"))
45 Возвращает MovieScene
```

<a id="sym-482767"></a>

## UMetaHumanPerformanceSequence::GetParentObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 48 · function

```
UObject * UMetaHumanPerformanceSequence::GetParentObject(UObject * Object) const
```

AST · строки 48–64

```
50 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
52   Возвращает Component->GetOwner()
55 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Object))
57   Если (AnimInstance->GetWorld())
59     Возвращает AnimInstance->GetOwningComponent()
63 Возвращает nullptr
```

<a id="sym-482768"></a>

## UMetaHumanPerformanceSequence::UnbindPossessableObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 66 · function

```
void UMetaHumanPerformanceSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

AST · строки 66–72

```
68 Если (Bindings.Contains(ObjectId))
70   Вызывает Bindings.Remove(ObjectId)
```

<a id="sym-482769"></a>

## UMetaHumanPerformanceSequence::UnbindObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 74 · function

```
void UMetaHumanPerformanceSequence::UnbindObjects(const FGuid &,const TArray<UObject * > &,UObject *)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-482770"></a>

## UMetaHumanPerformanceSequence::UnbindInvalidObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 78 · function

```
void UMetaHumanPerformanceSequence::UnbindInvalidObjects(const FGuid &,UObject *)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-482771"></a>

## UMetaHumanPerformanceSequence::GetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 84 · function

```
FText UMetaHumanPerformanceSequence::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHumanPerformanceSequence", "DisplayName", "MetaHuman Performance Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает NSLOCTEXT("MetaHumanPerformanceSequence", "DisplayName", "MetaHuman Performance Sequence")
```

<a id="sym-482772"></a>

## UMetaHumanPerformanceSequence::IsTrackSupportedImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.cpp, строка 89 · function

```
ETrackSupport UMetaHumanPerformanceSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 89–99

```
91 Если (InTrackClass == UMetaHumanPerformanceMovieSceneMediaTrack::StaticClass() || InTrackClass == UMetaHumanPerformanceMovieSceneAudioTrack::StaticClass() || InTrackClass == UMovieSceneSkeletalAnimationTrack::StaticClass())
95   Возвращает ETrackSupport::Supported
98 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-482773"></a>

## UMetaHumanPerformanceSequence::UMetaHumanPerformanceSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 18 · prototype

```
UMetaHumanPerformanceSequence::UMetaHumanPerformanceSequence(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0483.md#sym-482762)

<a id="sym-482774"></a>

## UMetaHumanPerformanceSequence::BindPossessableObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 21 · prototype

```
void UMetaHumanPerformanceSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0483.md#sym-482763)

Комментарий исходника

```
~ UMovieSceneSequence interface
```

<a id="sym-482775"></a>

## UMetaHumanPerformanceSequence::CanPossessObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 22 · prototype

```
bool UMetaHumanPerformanceSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482764)

<a id="sym-482776"></a>

## UMetaHumanPerformanceSequence::LocateBoundObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 23 · prototype

```
void UMetaHumanPerformanceSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482765)

<a id="sym-482777"></a>

## UMetaHumanPerformanceSequence::GetMovieScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 24 · prototype

```
UMovieScene * UMetaHumanPerformanceSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482766)

<a id="sym-482778"></a>

## UMetaHumanPerformanceSequence::GetParentObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 25 · prototype

```
UObject * UMetaHumanPerformanceSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482767)

<a id="sym-482779"></a>

## UMetaHumanPerformanceSequence::UnbindPossessableObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 26 · prototype

```
void UMetaHumanPerformanceSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0483.md#sym-482768)

<a id="sym-482780"></a>

## UMetaHumanPerformanceSequence::UnbindObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 27 · prototype

```
void UMetaHumanPerformanceSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

[Разбор связанной реализации](symbols-0483.md#sym-482769)

<a id="sym-482781"></a>

## UMetaHumanPerformanceSequence::UnbindInvalidObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 28 · prototype

```
void UMetaHumanPerformanceSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

[Разбор связанной реализации](symbols-0483.md#sym-482770)

<a id="sym-482782"></a>

## UMetaHumanPerformanceSequence::GetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 31 · prototype

```
FText UMetaHumanPerformanceSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482771)

<a id="sym-482783"></a>

## UMetaHumanPerformanceSequence::IsTrackSupportedImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Sequencer/MetaHumanPerformanceSequence.h, строка 32 · prototype

```
ETrackSupport UMetaHumanPerformanceSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482772)

<a id="sym-482784"></a>

## UContourDataComparisonHelper::ComparePerformanceContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Tests/ContourDataComparisonHelper.h, строка 16 · prototype

```
bool UContourDataComparisonHelper::ComparePerformanceContourData(const UMetaHumanPerformance * InOriginal,const UMetaHumanPerformance * InNew)
```

[Разбор связанной реализации](symbols-0483.md#sym-482785)

<a id="sym-482785"></a>

## UContourDataComparisonHelper::ComparePerformanceContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Tests/MetaHumanPerformanceTests.cpp, строка 26 · function

```
bool UContourDataComparisonHelper::ComparePerformanceContourData(const UMetaHumanPerformance * InOriginal,const UMetaHumanPerformance * InNew)
```

AST · строки 26–124

```
28 Объявляет — bool bMatch = true;
30 Если (!InOriginal || !InNew)
32   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Invalid performance asset was specified for contour data comparison")
33   Возвращает false
36 Если (InOriginal->ContourTrackingResults.Num() != InNew->ContourTrackingResults.Num())
38   Вызывает UE_LOGF(LogMetaHumanPerformance, Error, "Mismatch in number of frames for contour data")
39   Возвращает false
42 Объявляет — const TArray64<FFrameTrackingContourData>& NewContours = InNew->ContourTrackingResults;
46 Объявляет — uint32 FirstValidFrame = 0;
47 Перебор — for (const FFrameTrackingContourData& OriginalFrameContourData : InOriginal->ContourTrackingResults)
49   Объявляет — bool bGoldDataFrameProcessed = OriginalFrameContourData.ContainsData();
50   Объявляет — bool bGeneratedDataFrameProcessed = NewContours[FirstValidFrame].ContainsData();
51   Если (bGoldDataFrameProcessed && bGeneratedDataFrameProcessed)
53     Объявляет — bool bSchemesMatch = true;
54     Объявляет — FString MismatchedCurves;
55     Перебор — for (const TPair<FString, FTrackingContour>& PerCurveData : OriginalFrameContourData.TrackingContours)
57       Объявляет — bool bCurveNameMatches = NewContours[FirstValidFrame].TrackingContours.Contains(PerCurveData.Key);
58       Обновляет bSchemesMatch операцией &= с bCurveNameMatches
59       Если (!bCurveNameMatches)
61         Обновляет MismatchedCurves операцией += с FString(" " + PerCurveData.Key)
65     Если (!bSchemesMatch)
67       Вызывает UE_LOGF(LogTemp, Error, "A mismatch for following contour names:%ls", *MismatchedCurves)
68       Возвращает false
72     Выходит из ближайшего цикла или switch — break;
74   Иначе
74     Если (bGoldDataFrameProcessed != bGeneratedDataFrameProcessed)
76       Вызывает UE_LOGF(LogTemp, Error, "A mismatch in contour data presence between gold and test data for frame %d", FirstValidFrame)
77       Возвращает false
80   Операция — ++FirstValidFrame
85 Объявляет — uint32 FrameNum = 0;
86 Перебор — for (const FFrameTrackingContourData& OriginalFrameContourData : InOriginal->ContourTrackingResults)
88   Если (OriginalFrameContourData.ContainsData() != NewContours[FrameNum].ContainsData())
90     Вызывает UE_LOGF(LogTemp, Error, "Contour data presence mismatch for frame %i", FrameNum)
91     Записывает в bMatch значение false
94   Объявляет — const TMap<FString, FTrackingContour>& NewFrameContours = NewContours[FrameNum].TrackingContours;
95   Перебор — for (const TPair<FString, FTrackingContour>& PerCurveData : OriginalFrameContourData.TrackingContours)
97     Объявляет — bool bDensePointsMatch = true;
98     Объявляет — double MaximumCurveDelta = 0.0;
100     Цикл — for (int32 CurvePoint = 0; CurvePoint < PerCurveData.Value.DensePoints.Num(); ++CurvePoint)
102       Объявляет — const FVector2D& Original = PerCurveData.Value.DensePoints[CurvePoint];
103       Объявляет — const FVector2D& New = NewFrameContours[PerCurveData.Key].DensePoints[CurvePoint];
105       Если (!Original.Equals(New, ContourComparisonTolerance))
107         Объявляет — double CurrentDelta = FVector2D::Distance(Original, New);
108         Записывает в MaximumCurveDelta значение CurrentDelta > MaximumCurveDelta ? CurrentDelta : MaximumCurveDelta
109         Записывает в bDensePointsMatch значение false
113     Если (!bDensePointsMatch)
115       Вызывает UE_LOGF(LogTemp, Error, "Contour data mismatch for frame %i curve %ls. Maximum point delta for this curve was %f", FrameNum, *PerCurveData.Key, MaximumCurveDelta)
116       Записывает в bMatch значение false
120   Операция — ++FrameNum
123 Возвращает bMatch
```

<a id="sym-482786"></a>

## FMetaHumanPerformanceExportAnimationSequenceTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Tests/MetaHumanPerformanceTests.cpp, строка 131 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetaHumanPerformanceExportAnimationSequenceTest,"MetaHuman.Performance.Export Animation Sequence",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetaHumanPerformanceExportAnimationSequenceTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 131–265

```
133 Объявляет — USkeleton* FaceArchetypeSkeleton = LoadObject<USkeleton>(GetTransientPackage(), TEXT("/Script/Engine.Skeleton'/" UE_PLUGIN_NAME "/IdentityTemplate/Face_Archetype_Skeleton.Face_Archetype_Skeleton'"));
134 Вызывает UTEST_NOT_NULL("Face_Archetype_Skeleton should be valid", FaceArchetypeSkeleton)
136 Объявляет — UMetaHumanPerformance* Performance = NewObject<UMetaHumanPerformance>(GetTransientPackage(), NAME_None, RF_Transient);
137 Вызывает UTEST_NOT_NULL("Failed to create Performance object", Performance)
139 Объявляет — constexpr int32 NumFrames = 100;
140 Записывает в Performance->StartFrameToProcess значение 0
141 Записывает в Performance->EndFrameToProcess значение NumFrames
142 Вызывает Performance->AnimationData.AddDefaulted(NumFrames)
143 Объявляет — const FFrameRate FrameRate = Performance->GetFrameRate();
146 Объявляет — TArray<float> ReferenceTimes, ReferenceValues;
147 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
149   Объявляет — const float DebugCurveValue = static_cast<float>(FrameIndex) / static_cast<float>(NumFrames);
151   Вызывает ReferenceTimes.Add(FrameIndex / FrameRate.AsDecimal())
152   Вызывает ReferenceValues.Add(DebugCurveValue)
154   Объявляет — FFrameAnimationData FrameData;
155   Вызывает FrameData.Pose.SetLocation(FVector(DebugCurveValue))
156   Вызывает FrameData.Pose.SetRotation(FRotator::MakeFromEuler(FVector(DebugCurveValue)).Quaternion())
157   Вызывает FrameData.Pose.SetScale3D(FVector{ 1.0 })
159   Вызывает FaceArchetypeSkeleton->ForEachCurveMetaData([&FrameData, DebugCurveValue](const FName& InCurveName, const FCurveMetaData& InMetaData) { const FString CurveNameStr = InCurveName.ToString(); if (CurveNameStr.StartsWith(TEXT("CTRL_"))) { FrameData.AnimationData.FindOrAdd(CurveNameStr) = DebugCurveValue; } })
168   Записывает в Performance->AnimationData[FrameIndex] значение MoveTemp(FrameData)
171 Объявляет — UMetaHumanPerformanceExportAnimationSettings* ExportAnimSettings = NewObject<UMetaHumanPerformanceExportAnimationSettings>();
172 Записывает в ExportAnimSettings->bAutoSaveAnimSequence значение false
173 Записывает в ExportAnimSettings->bShowExportDialog значение false
174 Записывает в ExportAnimSettings->TargetSkeletonOrSkeletalMesh значение FaceArchetypeSkeleton
175 Записывает в ExportAnimSettings->ExportRange значение EPerformanceExportRange::ProcessingRange
176 Записывает в ExportAnimSettings->bRemoveRedundantCurveKeys значение false
179 Объявляет — UAnimSequence* ExportedAnimSequence = UMetaHumanPerformanceExportUtils::ExportAnimationSequence(Performance, ExportAnimSettings);
182 Операция — ON_SCOPE_EXIT { // Wait for any in-flight async compression tasks to complete before cleanup, // otherwise GC can collect the AnimSequence while compression is still running UE::Anim::IAnimSequenceCompilingManager::FinishCompilation(MakeArrayView(&ExportedAnimSequence, 1))
189 Вызывает FAssetRegistryModule::AssetDeleted(ExportedAnimSequence)
192 Вызывает ExportedAnimSequence->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
194 Вызывает ExportedAnimSequence->MarkAsGarbage()
195 Вызывает ObjectTools::DeleteAssets({ ExportedAnimSequence }, false)
```

<a id="sym-482787"></a>

## FMetaHumanPerformanceExportAnimationSequenceTest::RunTest::__anonea898cb20102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Tests/MetaHumanPerformanceTests.cpp, строка 160 · function

```
FMetaHumanPerformanceExportAnimationSequenceTest::RunTest::__anonea898cb20102(const FName& InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 160–166

```
159 Захват лямбды — [&FrameData, DebugCurveValue]
161 Объявляет — const FString CurveNameStr = InCurveName.ToString();
162 Если (CurveNameStr.StartsWith(TEXT("CTRL_")))
164   Записывает в FrameData.AnimationData.FindOrAdd(CurveNameStr) значение DebugCurveValue
```

<a id="sym-482788"></a>

## UMetaHumanPerformanceControlRigComponent::SetControlRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 13 · function

```
void UMetaHumanPerformanceControlRigComponent::SetControlRig(UControlRig * InControlRig)
```

AST · строки 13–22

```
15 Записывает в ControlRig значение InControlRig
17 Если (IsRegistered())
19   Вызывает DestroyControlRigShapes()
20   Вызывает SpawnControlRigShapes()
```

<a id="sym-482789"></a>

## UMetaHumanPerformanceControlRigComponent::UpdateControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 24 · function

```
void UMetaHumanPerformanceControlRigComponent::UpdateControlRigShapes()
```

AST · строки 24–55

```
26 Если (ControlRig != nullptr)
28   Объявляет — FTransform ParentActorTransform = FTransform::Identity;
29   Если (AActor* ParentActor = GetAttachParentActor())
31     Записывает в ParentActorTransform значение ParentActor->GetActorTransform()
34   Объявляет — FTransform ParentComponentTransform = FTransform::Identity;
35   Если (USceneComponent* ParentComponent = GetAttachParent())
37     Записывает в ParentComponentTransform значение ParentComponent->GetComponentTransform()
40   Объявляет — const bool bIsComponentVisible = IsVisible();
42   Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
44     Объявляет — const FTransform Transform = ControlRig->GetControlGlobalTransform(ShapeActor->ControlName);
45     Вызывает ShapeActor->SetActorTransform(Transform * ParentComponentTransform * ParentActorTransform)
47     Если (FRigControlElement* ControlElement = ControlRig->FindControl(ShapeActor->ControlName))
49       Объявляет — const bool bIsVisible = ControlElement->Settings.IsVisible() && bIsComponentVisible;
50       Вызывает ShapeActor->SetShapeColor(ShapeActor->OverrideColor.A < SMALL_NUMBER ? ControlElement->Settings.ShapeColor : ShapeActor->OverrideColor)
51       Вызывает ShapeActor->SetIsTemporarilyHiddenInEditor(!bIsVisible)
```

<a id="sym-482790"></a>

## UMetaHumanPerformanceControlRigComponent::DestroyControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 57 · function

```
void UMetaHumanPerformanceControlRigComponent::DestroyControlRigShapes()
```

AST · строки 57–64

```
59 Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
61   Вызывает ShapeActor->Destroy()
63 Вызывает ShapeActors.Empty()
```

<a id="sym-482791"></a>

## UMetaHumanPerformanceControlRigComponent::GetShapesBoundingBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 66 · function

```
FBox UMetaHumanPerformanceControlRigComponent::GetShapesBoundingBox() const
```

AST · строки 66–81

```
68 Объявляет — FBox ControlRigShapesBoundingBox{ ForceInit };
70 Перебор — for (AControlRigShapeActor* ShapeActor : ShapeActors)
72   Объявляет — constexpr bool bNonColliding = true;
73   Объявляет — constexpr bool bIncludeChildren = true;
74   Если (!ShapeActor->IsHiddenEd())
76     Обновляет ControlRigShapesBoundingBox операцией += с ShapeActor->GetComponentsBoundingBox(bNonColliding, bIncludeChildren)
80 Возвращает ControlRigShapesBoundingBox
```

<a id="sym-482792"></a>

## UMetaHumanPerformanceControlRigComponent::OnRegister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 83 · function

```
void UMetaHumanPerformanceControlRigComponent::OnRegister()
```

AST · строки 83–91

```
85 Вызывает Super::OnRegister()
87 Если (ControlRig != nullptr)
89   Вызывает SpawnControlRigShapes()
```

<a id="sym-482793"></a>

## UMetaHumanPerformanceControlRigComponent::OnUnregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 93 · function

```
void UMetaHumanPerformanceControlRigComponent::OnUnregister()
```

AST · строки 93–98

```
95 Вызывает Super::OnUnregister()
97 Вызывает DestroyControlRigShapes()
```

<a id="sym-482794"></a>

## UMetaHumanPerformanceControlRigComponent::OnComponentDestroyed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 100 · function

```
void UMetaHumanPerformanceControlRigComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

AST · строки 100–105

```
102 Вызывает Super::OnComponentDestroyed(bInDestroyingHierarchy)
104 Вызывает DestroyControlRigShapes()
```

<a id="sym-482795"></a>

## UMetaHumanPerformanceControlRigComponent::OnVisibilityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 107 · function

```
void UMetaHumanPerformanceControlRigComponent::OnVisibilityChanged()
```

AST · строки 107–112

```
109 Вызывает Super::OnVisibilityChanged()
111 Вызывает UpdateControlRigShapes()
```

<a id="sym-482796"></a>

## UMetaHumanPerformanceControlRigComponent::SpawnControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.cpp, строка 114 · function

```
void UMetaHumanPerformanceControlRigComponent::SpawnControlRigShapes()
```

AST · строки 114–169

```
116 Если (ControlRig != nullptr)
119   Вызывает DestroyControlRigShapes()
121   Объявляет — const TArray<FRigControlElement*> Controls = ControlRig->AvailableControls();
122   Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>> ShapeLibraries = ControlRig->GetShapeLibraries();
123   Перебор — for (FRigControlElement* ControlElement : Controls)
125     Если (!ControlElement->Settings.SupportsShape())
127       Переходит к следующей итерации — continue;
131     Если (ControlElement->GetName() == HeadIKControlName || ControlElement->GetName() == HeadIKSwitchControlName)
133       Переходит к следующей итерации — continue;
136     Объявляет — FControlShapeActorCreationParam Param;
137     Записывает в Param.ManipObj значение ControlRig
138     Записывает в Param.ControlRigIndex значение 0
139     Записывает в Param.ControlRig значение ControlRig
140     Записывает в Param.ControlName значение ControlElement->GetFName()
141     Записывает в Param.ShapeName значение ControlElement->Settings.ShapeName
142     Записывает в Param.SpawnTransform значение ControlRig->GetControlGlobalTransform(ControlElement->GetFName())
143     Записывает в Param.ShapeTransform значение ControlRig->GetHierarchy()->GetControlShapeTransform(ControlElement, ERigTransformType::CurrentLocal)
144     Объявляет — constexpr bool bRespectVisibility = false;
145     Записывает в Param.bSelectable значение ControlElement->Settings.IsSelectable(bRespectVisibility)
147     Если (const FControlRigShapeDefinition* ShapeDef = UControlRigShapeLibrary::GetShapeByName(ControlElement->Settings.ShapeName, ShapeLibraries, {}))
149       Записывает в Param.MeshTransform значение ShapeDef->Transform
150       Записывает в Param.Proxy значение ShapeDef->GetShapeProxy()
151       Записывает в Param.Material значение ShapeDef->Library->DefaultMaterial
152       Записывает в Param.ColorParameterName значение ShapeDef->Library->MaterialColorParameter
155     Записывает в Param.Color значение ControlElement->Settings.ShapeColor
157     Если (AControlRigShapeActor* ShapeActor = FControlRigShapeHelper::CreateDefaultShapeActor(GetWorld(), Param))
159       Вызывает ShapeActors.Add(ShapeActor)
163   Если (!ShapeActors.IsEmpty())
166     Вызывает UpdateControlRigShapes()
```

<a id="sym-482797"></a>

## UMetaHumanPerformanceControlRigComponent::SetControlRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 22 · prototype

```
void UMetaHumanPerformanceControlRigComponent::SetControlRig(class UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0483.md#sym-482788)

Комментарий исходника

```
Sets which control rig to use
```

<a id="sym-482798"></a>

## UMetaHumanPerformanceControlRigComponent::UpdateControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 25 · prototype

```
void UMetaHumanPerformanceControlRigComponent::UpdateControlRigShapes()
```

[Разбор связанной реализации](symbols-0483.md#sym-482789)

Комментарий исходника

```
Updates the transform of all control rig shapes
```

<a id="sym-482799"></a>

## UMetaHumanPerformanceControlRigComponent::GetShapesBoundingBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 28 · prototype

```
FBox UMetaHumanPerformanceControlRigComponent::GetShapesBoundingBox() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482791)

Комментарий исходника

```
Get the bounding box of all visible control rig shapes
```

<a id="sym-482800"></a>

## UMetaHumanPerformanceControlRigComponent::OnRegister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 33 · prototype

```
void UMetaHumanPerformanceControlRigComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0483.md#sym-482792)

Комментарий исходника

```
~Begin UActorComponent Interface
```

<a id="sym-482801"></a>

## UMetaHumanPerformanceControlRigComponent::OnUnregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 34 · prototype

```
void UMetaHumanPerformanceControlRigComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0483.md#sym-482793)

<a id="sym-482802"></a>

## UMetaHumanPerformanceControlRigComponent::OnComponentDestroyed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 35 · prototype

```
void UMetaHumanPerformanceControlRigComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0483.md#sym-482794)

<a id="sym-482803"></a>

## UMetaHumanPerformanceControlRigComponent::OnVisibilityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 54 · prototype

```
void UMetaHumanPerformanceControlRigComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-0483.md#sym-482795)

Комментарий исходника

```
Applies the visibility to all control rig shape actors we are managing
```

<a id="sym-482804"></a>

## UMetaHumanPerformanceControlRigComponent::SpawnControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 59 · prototype

```
void UMetaHumanPerformanceControlRigComponent::SpawnControlRigShapes()
```

[Разбор связанной реализации](symbols-0483.md#sym-482796)

Комментарий исходника

```
Spawn all control rig shapes
```

<a id="sym-482805"></a>

## UMetaHumanPerformanceControlRigComponent::DestroyControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigComponent.h, строка 62 · prototype

```
void UMetaHumanPerformanceControlRigComponent::DestroyControlRigShapes()
```

[Разбор связанной реализации](symbols-0483.md#sym-482790)

Комментарий исходника

```
Destroy all control rig shape actors
```

<a id="sym-482806"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::FMetaHumanPerformance2DScrollBehaviorTarget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 12 · function

```
FMetaHumanPerformance2DScrollBehaviorTarget::FMetaHumanPerformance2DScrollBehaviorTarget(FMetaHumanPerformanceControlRigViewportClient * InViewportClient)
```

AST · строки 12–16

```
13 Инициализирует — : ViewportClient{ InViewportClient }
15 Вызывает check(InViewportClient)
```

<a id="sym-482807"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::CanBeginClickDragSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 18 · function

```
FInputRayHit FMetaHumanPerformance2DScrollBehaviorTarget::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 18–26

```
21 Если (InPressPos.WorldRay.Direction.Y * InPressPos.WorldRay.Origin.Y < 0)
23   Возвращает FInputRayHit{ static_cast<float>(-InPressPos.WorldRay.Origin.Y / InPressPos.WorldRay.Direction.Y) }
25 Возвращает FInputRayHit()
```

<a id="sym-482808"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnClickPress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 28 · function

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnClickPress(const FInputDeviceRay & InPressPos)
```

AST · строки 28–40

```
30 Если (ensure(InPressPos.WorldRay.Direction.Y * InPressPos.WorldRay.Origin.Y < 0))
33   Объявляет — const double DistanceToPlane = -InPressPos.WorldRay.Origin.Y / InPressPos.WorldRay.Direction.Y;
34   Записывает в DragStart значение FVector(InPressPos.WorldRay.Origin.X + DistanceToPlane * InPressPos.WorldRay.Direction.X, 0, InPressPos.WorldRay.Origin.Z + DistanceToPlane * InPressPos.WorldRay.Direction.Z)
38   Записывает в OriginalCameraLocation значение ViewportClient->GetViewLocation()
```

<a id="sym-482809"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnClickDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 43 · function

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnClickDrag(const FInputDeviceRay & InDragPos)
```

AST · строки 43–61

```
45 Если (ensure(InDragPos.WorldRay.Direction.Y * InDragPos.WorldRay.Origin.Y < 0))
50   Объявляет — const double DistanceToPlane = -OriginalCameraLocation.Y / InDragPos.WorldRay.Direction.Y;
51   Объявляет — const FVector DragEnd = FVector(OriginalCameraLocation.X + DistanceToPlane * InDragPos.WorldRay.Direction.X, 0, OriginalCameraLocation.Z + DistanceToPlane * InDragPos.WorldRay.Direction.Z);
57   Объявляет — const FVector CameraDisplacement = DragStart - DragEnd;
58   Вызывает check(CameraDisplacement.Y == 0)
59   Вызывает ViewportClient->SetViewLocation(OriginalCameraLocation + CameraDisplacement)
```

<a id="sym-482810"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnClickRelease

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 63 · function

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnClickRelease(const FInputDeviceRay & InReleasePos)
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-482811"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnTerminateDragSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 67 · function

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnTerminateDragSequence()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-482812"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 74 · function

```
FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget(FMetaHumanPerformanceControlRigViewportClient * InViewportClient)
```

AST · строки 74–81

```
75 Инициализирует — : ViewportClient{ InViewportClient }
77 Вызывает check(InViewportClient)
79 Объявляет — constexpr double DefaultZoomAmount = 20;
80 Вызывает SetZoomAmount(DefaultZoomAmount)
```

<a id="sym-482813"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 83 · function

```
FInputRayHit FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel(const FInputDeviceRay & InCurrentPos)
```

AST · строки 83–89

```
86 Объявляет — FInputRayHit InputRayHit;
87 Записывает в InputRayHit.bHit значение true
88 Возвращает InputRayHit
```

<a id="sym-482814"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 91 · function

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp(const FInputDeviceRay & InCurrentPos)
```

AST · строки 91–107

```
93 Объявляет — const FVector OriginalLocation = ViewportClient->GetViewLocation();
94 Объявляет — const double DistanceToPlane = -OriginalLocation.Y / InCurrentPos.WorldRay.Direction.Y;
96 Объявляет — const FVector NewLocation = OriginalLocation + (ZoomInProportion * DistanceToPlane * InCurrentPos.WorldRay.Direction);
98 Вызывает ViewportClient->OverrideFarClipPlane(static_cast<float>(NewLocation.Y - CameraFarPlaneWorldY))
99 Вызывает ViewportClient->OverrideNearClipPlane(static_cast<float>(NewLocation.Y * (1.0 - CameraNearPlaneProportionY)))
103 Если (NewLocation.Y > ViewportClient->GetNearClipPlane() && NewLocation.Y > ZoomInLimit)
105   Вызывает ViewportClient->SetViewLocation(NewLocation)
```

<a id="sym-482815"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 109 · function

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown(const FInputDeviceRay & InCurrentPos)
```

AST · строки 109–122

```
111 Объявляет — const FVector OriginalLocation = ViewportClient->GetViewLocation();
112 Объявляет — const double DistanceToPlane = -OriginalLocation.Y / InCurrentPos.WorldRay.Direction.Y;
113 Объявляет — const FVector NewLocation = OriginalLocation - (ZoomOutProportion * DistanceToPlane * InCurrentPos.WorldRay.Direction);
115 Вызывает ViewportClient->OverrideFarClipPlane(static_cast<float>(NewLocation.Y - CameraFarPlaneWorldY))
116 Вызывает ViewportClient->OverrideNearClipPlane(static_cast<float>(NewLocation.Y * (1.0 - CameraNearPlaneProportionY)))
118 Если (NewLocation.Y < ZoomOutLimit)
120   Вызывает ViewportClient->SetViewLocation(NewLocation)
```

<a id="sym-482816"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomAmount

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 124 · function

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomAmount(double InPercentZoomIn)
```

AST · строки 124–133

```
126 Вызывает check(InPercentZoomIn < 100 && InPercentZoomIn >= 0)
128 Записывает в ZoomInProportion значение InPercentZoomIn / 100
132 Записывает в ZoomOutProportion значение ZoomInProportion / (1.0 - ZoomInProportion)
```

<a id="sym-482817"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomLimits

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 135 · function

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomLimits(double InZoomInLimit,double InZoomOutLimit)
```

AST · строки 135–139

```
137 Записывает в ZoomInLimit значение InZoomInLimit
138 Записывает в ZoomOutLimit значение InZoomOutLimit
```

<a id="sym-482818"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 141 · function

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldY(double InCameraFarPlaneWorldYIn)
```

Выполняет присваивание CameraFarPlaneWorldY из InCameraFarPlaneWorldYIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в CameraFarPlaneWorldY значение InCameraFarPlaneWorldYIn
```

<a id="sym-482819"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 146 · function

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionY(double InCameraNearPlaneProportionY)
```

Выполняет присваивание CameraNearPlaneProportionY из InCameraNearPlaneProportionY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в CameraNearPlaneProportionY значение InCameraNearPlaneProportionY
```

<a id="sym-482820"></a>

## FMetaHumanPerformanceControlRigViewportClient::FMetaHumanPerformanceControlRigViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 154 · function

```
FMetaHumanPerformanceControlRigViewportClient::FMetaHumanPerformanceControlRigViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene)
```

AST · строки 154–215

```
155 Инициализирует — : FEditorViewportClient{ InModeTools, InPreviewScene }
157 Вызывает ShowWidget(false)
158 Вызывает OverrideNearClipPlane(KINDA_SMALL_NUMBER)
162 Записывает в bDrawAxes значение false
164 Вызывает EngineShowFlags.SetAntiAliasing(false)
165 Вызывает EngineShowFlags.SetTemporalAA(false)
166 Вызывает EngineShowFlags.SetOpaqueCompositeEditorPrimitives(true)
167 Вызывает EngineShowFlags.SetDisableOcclusionQueries(true)
168 Вызывает EngineShowFlags.DisableAdvancedFeatures()
171 Записывает в ExposureSettings.bFixed значение true
174 Объявляет — FEditorCameraController* CameraControllerPtr = GetCameraController();
175 Записывает в CameraController->GetConfig().MovementAccelerationRate значение 0.0
176 Записывает в CameraController->GetConfig().RotationAccelerationRate значение 0.0
177 Записывает в CameraController->GetConfig().FOVAccelerationRate значение 0.0
180 Вызывает SetViewLocation(FVector(0, 10, 0))
181 Вызывает SetViewRotation(FRotator(0, -90, 0))
185 Объявляет — constexpr int DefaultViewportBehaviourPriority = 150;
187 Объявляет — constexpr double CameraFarPlane = -10.0;
188 Объявляет — constexpr double CameraNearPlaneProportionY = 0.8;
189 Объявляет — constexpr double CameraZoomMin = 0.001;
190 Объявляет — constexpr double CameraZoomMax = 10000.0;
193 Записывает в ZoomBehaviourTarget значение MakeUnique<FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget>(this)
194 Вызывает ZoomBehaviourTarget->SetCameraFarPlaneWorldY(CameraFarPlane)
195 Вызывает ZoomBehaviourTarget->SetCameraNearPlaneProportionY(CameraNearPlaneProportionY)
196 Вызывает ZoomBehaviourTarget->SetZoomLimits(CameraZoomMin, CameraZoomMax)
198 Записывает в ScrollBehaviorTarget значение MakeUnique<FMetaHumanPerformance2DScrollBehaviorTarget>(this)
200 Объявляет — UClickDragInputBehavior* ScrollBehavior = NewObject<UClickDragInputBehavior>();
201 Вызывает ScrollBehavior->Initialize(ScrollBehaviorTarget.Get())
202 Вызывает ScrollBehavior->SetDefaultPriority(DefaultViewportBehaviourPriority)
203 Вызывает ScrollBehavior->SetUseRightMouseButton()
205 Объявляет — UMouseWheelInputBehavior* ZoomBehaviour = NewObject<UMouseWheelInputBehavior>();
206 Вызывает ZoomBehaviour->Initialize(ZoomBehaviourTarget.Get())
207 Вызывает ZoomBehaviour->SetDefaultPriority(DefaultViewportBehaviourPriority)
209 Записывает в BehaviorSet значение NewObject<UInputBehaviorSet>()
210 Вызывает BehaviorSet->Add(ZoomBehaviour)
211 Вызывает BehaviorSet->Add(ScrollBehavior)
214 Вызывает ModeTools->GetInteractiveToolsContext()->InputRouter->RegisterSource(this)
```

<a id="sym-482821"></a>

## FMetaHumanPerformanceControlRigViewportClient::InputKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 217 · function

```
bool FMetaHumanPerformanceControlRigViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 217–225

```
219 Если (bDisableInput)
221   Возвращает true
224 Возвращает ModeTools->InputKey(this, InEventArgs.Viewport, InEventArgs.Key, InEventArgs.Event)
```

<a id="sym-482822"></a>

## FMetaHumanPerformanceControlRigViewportClient::ShouldOrbitCamera

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 227 · function

```
bool FMetaHumanPerformanceControlRigViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–231

```
230 Возвращает false
```

<a id="sym-482823"></a>

## FMetaHumanPerformanceControlRigViewportClient::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 233 · function

```
FString FMetaHumanPerformanceControlRigViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetaHumanPerformanceControlRigViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает TEXT("FMetaHumanPerformanceControlRigViewportClient")
```

<a id="sym-482824"></a>

## FMetaHumanPerformanceControlRigViewportClient::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 238 · function

```
void FMetaHumanPerformanceControlRigViewportClient::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 238–244

```
240 Если (BehaviorSet != nullptr)
242   Вызывает InCollector.AddReferencedObject(BehaviorSet)
```

<a id="sym-482825"></a>

## FMetaHumanPerformanceControlRigViewportClient::GetInputBehaviors

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.cpp, строка 246 · function

```
const UInputBehaviorSet * FMetaHumanPerformanceControlRigViewportClient::GetInputBehaviors() const
```

AST · строки 246–249

```
248 Возвращает BehaviorSet
```

<a id="sym-482826"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::FMetaHumanPerformance2DScrollBehaviorTarget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 23 · prototype

```
FMetaHumanPerformance2DScrollBehaviorTarget::FMetaHumanPerformance2DScrollBehaviorTarget(class FMetaHumanPerformanceControlRigViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0483.md#sym-482806)

<a id="sym-482827"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::CanBeginClickDragSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 26 · prototype

```
FInputRayHit FMetaHumanPerformance2DScrollBehaviorTarget::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482807)

Комментарий исходника

```
~Begin IClickDragBehaviorTarget
```

<a id="sym-482828"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnClickPress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 27 · prototype

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnClickPress(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482808)

<a id="sym-482829"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnClickDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 28 · prototype

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnClickDrag(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482809)

<a id="sym-482830"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnClickRelease

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 29 · prototype

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnClickRelease(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482810)

<a id="sym-482831"></a>

## FMetaHumanPerformance2DScrollBehaviorTarget::OnTerminateDragSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 30 · prototype

```
void FMetaHumanPerformance2DScrollBehaviorTarget::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0483.md#sym-482811)

<a id="sym-482832"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 52 · prototype

```
FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget(class FMetaHumanPerformanceControlRigViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0483.md#sym-482812)

<a id="sym-482833"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 55 · prototype

```
FInputRayHit FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel(const FInputDeviceRay & InCurrentPos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482813)

Комментарий исходника

```
~Begin IMouseWheelBehaviorTarget
```

<a id="sym-482834"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 56 · prototype

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp(const FInputDeviceRay & InCurrentPos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482814)

<a id="sym-482835"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 57 · prototype

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown(const FInputDeviceRay & InCurrentPos)
```

[Разбор связанной реализации](symbols-0483.md#sym-482815)

<a id="sym-482836"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomAmount

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 67 · prototype

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomAmount(double InPercentZoom)
```

[Разбор связанной реализации](symbols-0483.md#sym-482816)

Комментарий исходника

```
@param PercentZoomIn How much to move forward on each mouse wheel forward scroll. For instance,
 passing 20 here will decrease the distance to the XZ plane by 20% each time. The zoom out amount
 will be set in such a way that it undoes the same effect. For instance if 20 was passed here,
 zoom out amount will be 25% since zooming in by 20% and then out by 25% of the result gets you
 back to where you were.
```

<a id="sym-482837"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomLimits

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 68 · prototype

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetZoomLimits(double InZoomInLimit,double InZoomOutLimit)
```

[Разбор связанной реализации](symbols-0483.md#sym-482817)

<a id="sym-482838"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 70 · prototype

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldY(double InCameraFarPlaneWorldY)
```

[Разбор связанной реализации](symbols-0483.md#sym-482818)

<a id="sym-482839"></a>

## FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 71 · prototype

```
void FMetaHumanPerformance2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionY(double InCameraFarPlaneProportionY)
```

[Разбор связанной реализации](symbols-0483.md#sym-482819)

<a id="sym-482840"></a>

## FMetaHumanPerformanceControlRigViewportClient::FMetaHumanPerformanceControlRigViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 97 · prototype

```
FMetaHumanPerformanceControlRigViewportClient::FMetaHumanPerformanceControlRigViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene)
```

[Разбор связанной реализации](symbols-0483.md#sym-482820)

<a id="sym-482841"></a>

## FMetaHumanPerformanceControlRigViewportClient::InputKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 100 · prototype

```
bool FMetaHumanPerformanceControlRigViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0483.md#sym-482821)

Комментарий исходника

```
~Begin FMetaHumanEditorViewportClient interface
```

<a id="sym-482842"></a>

## FMetaHumanPerformanceControlRigViewportClient::ShouldOrbitCamera

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 101 · prototype

```
bool FMetaHumanPerformanceControlRigViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482822)

<a id="sym-482843"></a>

## FMetaHumanPerformanceControlRigViewportClient::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 105 · prototype

```
FString FMetaHumanPerformanceControlRigViewportClient::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482823)

Комментарий исходника

```
~Begin FGCObject
```

<a id="sym-482844"></a>

## FMetaHumanPerformanceControlRigViewportClient::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 106 · prototype

```
void FMetaHumanPerformanceControlRigViewportClient::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0483.md#sym-482824)

<a id="sym-482845"></a>

## FMetaHumanPerformanceControlRigViewportClient::GetInputBehaviors

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportClient.h, строка 110 · prototype

```
const UInputBehaviorSet * FMetaHumanPerformanceControlRigViewportClient::GetInputBehaviors() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482825)

Комментарий исходника

```
~Begin IInputBehaviorSource
```

<a id="sym-482846"></a>

## FMetaHumanPerformanceControlRigViewportManager::FMetaHumanPerformanceControlRigViewportManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 14 · function

```
FMetaHumanPerformanceControlRigViewportManager::FMetaHumanPerformanceControlRigViewportManager()
```

AST · строки 14–32

```
17 Записывает в PreviewScene значение MakeUnique<FPreviewScene>(FPreviewScene::ConstructionValues{})
19 Записывает в EditorModeManager значение MakeShared<FAssetEditorModeManager>()
20 Вызывает EditorModeManager->SetPreviewScene(PreviewScene.Get())
22 Записывает в ViewportTabContent значение MakeShared<FEditorViewportTabContent>()
23 Записывает в ViewportClient значение MakeShared<FMetaHumanPerformanceControlRigViewportClient>(EditorModeManager.Get(), PreviewScene.Get())
24 Записывает в ViewportDelegate значение [this](FAssetEditorViewportConstructionArgs InArgs) { return SNew(SAssetEditorViewport, InArgs) .EditorViewportClient(ViewportClient); }
30 Записывает в ControlRigComponent значение NewObject<UMetaHumanPerformanceControlRigComponent>()
31 Вызывает PreviewScene->AddComponent(ControlRigComponent, FTransform::Identity)
```

<a id="sym-482847"></a>

## FMetaHumanPerformanceControlRigViewportManager::FMetaHumanPerformanceControlRigViewportManager::__anon35af3c080102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 25 · function

```
FMetaHumanPerformanceControlRigViewportManager::FMetaHumanPerformanceControlRigViewportManager::__anon35af3c080102(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [this]
26 Возвращает SNew(SAssetEditorViewport, InArgs) .EditorViewportClient(ViewportClient)
```

<a id="sym-482848"></a>

## FMetaHumanPerformanceControlRigViewportManager::SetControlRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 34 · function

```
void FMetaHumanPerformanceControlRigViewportManager::SetControlRig(UControlRig * InControlRig)
```

AST · строки 34–54

```
36 Вызывает check(ControlRigComponent)
40 Вызывает ControlRigComponent->SetControlRig(InControlRig)
42 Если (InControlRig != nullptr)
44   Объявляет — const FBox ControlRigShapesBoundingBox = ControlRigComponent->GetShapesBoundingBox();
47   Объявляет — FVector Center, Extents;
48   Вызывает ControlRigShapesBoundingBox.GetCenterAndExtents(Center, Extents)
50   Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(ViewportClient->ViewFOV / 2.0f);
51   Объявляет — const float CameraOffsetY = Extents.GetMax() / FMath::Tan(HalfFOVRadians);
52   Вызывает ViewportClient->SetViewLocation(FVector{ Center.X, CameraOffsetY, Center.Z })
```

<a id="sym-482849"></a>

## FMetaHumanPerformanceControlRigViewportManager::SetFaceBoardShapeColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 56 · function

```
void FMetaHumanPerformanceControlRigViewportManager::SetFaceBoardShapeColor(FLinearColor InColor)
```

AST · строки 56–87

```
59 Если (ControlRigComponent->ControlRig != nullptr)
61   Если (ControlRigOnExecuteDelegateHandle.IsValid())
63     Вызывает ControlRigComponent->ControlRig->OnExecuted_AnyThread().Remove(ControlRigOnExecuteDelegateHandle)
65   Записывает в ControlRigOnExecuteDelegateHandle значение ControlRigComponent->ControlRig->OnExecuted_AnyThread().AddLambda([this, InColor](class URigVMHost*, const FName& InEventName) { if (ControlRigComponent && ControlRigComponent->ControlRig) { if (InEventName == TEXT("Construction")) { URigHierarchy* Hierarchy = ControlRigComponent->ControlRig->GetHierarchy(); if (Hierarchy) { FRigElementKey Key = FRigElementKey("MH_FACIAL_BOARD", ERigElementType::Control); FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Key); if (ControlElement) { ControlElement->Settings.ShapeColor = InColor; Hierarchy->Notify(ERigHierarchyNotification::ControlSettingChanged, ControlElement); } } } } } )
```

<a id="sym-482850"></a>

## FMetaHumanPerformanceControlRigViewportManager::SetFaceBoardShapeColor::__anon35af3c080202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 66 · function

```
FMetaHumanPerformanceControlRigViewportManager::SetFaceBoardShapeColor::__anon35af3c080202(class URigVMHost*, const FName& InEventName)
```

Лямбда AST · строки 66–84

```
65 Захват лямбды — [this, InColor]
67 Если (ControlRigComponent && ControlRigComponent->ControlRig)
69   Если (InEventName == TEXT("Construction"))
71     Объявляет — URigHierarchy* Hierarchy = ControlRigComponent->ControlRig->GetHierarchy();
72     Если (Hierarchy)
74       Объявляет — FRigElementKey Key = FRigElementKey("MH_FACIAL_BOARD", ERigElementType::Control);
75       Объявляет — FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Key);
76       Если (ControlElement)
78         Записывает в ControlElement->Settings.ShapeColor значение InColor
79         Вызывает Hierarchy->Notify(ERigHierarchyNotification::ControlSettingChanged, ControlElement)
```

<a id="sym-482851"></a>

## FMetaHumanPerformanceControlRigViewportManager::UpdateControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 89 · function

```
void FMetaHumanPerformanceControlRigViewportManager::UpdateControlRigShapes()
```

AST · строки 89–93

```
91 Вызывает check(ControlRigComponent)
92 Вызывает ControlRigComponent->UpdateControlRigShapes()
```

<a id="sym-482852"></a>

## FMetaHumanPerformanceControlRigViewportManager::InitializeControlRigTabContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.cpp, строка 95 · function

```
void FMetaHumanPerformanceControlRigViewportManager::InitializeControlRigTabContents(TSharedRef<SDockTab> InControlRigTab)
```

AST · строки 95–100

```
97 Вызывает check(ViewportTabContent)
98 Объявляет — const FString LayoutId = TEXT("ControlRigViewport");
99 Вызывает ViewportTabContent->Initialize(ViewportDelegate, InControlRigTab, LayoutId)
```

<a id="sym-482853"></a>

## FMetaHumanPerformanceControlRigViewportManager::FMetaHumanPerformanceControlRigViewportManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.h, строка 16 · prototype

```
FMetaHumanPerformanceControlRigViewportManager::FMetaHumanPerformanceControlRigViewportManager()
```

[Разбор связанной реализации](symbols-0483.md#sym-482846)

Комментарий исходника

```
Performs the initializations for things required to drive the control rig viewport
```

<a id="sym-482854"></a>

## FMetaHumanPerformanceControlRigViewportManager::SetControlRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.h, строка 19 · prototype

```
void FMetaHumanPerformanceControlRigViewportManager::SetControlRig(class UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0483.md#sym-482848)

Комментарий исходника

```
Sets which control rig to use
```

<a id="sym-482855"></a>

## FMetaHumanPerformanceControlRigViewportManager::SetFaceBoardShapeColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.h, строка 21 · prototype

```
void FMetaHumanPerformanceControlRigViewportManager::SetFaceBoardShapeColor(struct FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0483.md#sym-482849)

<a id="sym-482856"></a>

## FMetaHumanPerformanceControlRigViewportManager::UpdateControlRigShapes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.h, строка 24 · prototype

```
void FMetaHumanPerformanceControlRigViewportManager::UpdateControlRigShapes()
```

[Разбор связанной реализации](symbols-0483.md#sym-482851)

Комментарий исходника

```
Updates the control rig shapes based on the current values from the actual control rig used to drive the animation
```

<a id="sym-482857"></a>

## FMetaHumanPerformanceControlRigViewportManager::InitializeControlRigTabContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceControlRigViewportManager.h, строка 27 · prototype

```
void FMetaHumanPerformanceControlRigViewportManager::InitializeControlRigTabContents(TSharedRef<class SDockTab> InControlRigTab)
```

[Разбор связанной реализации](symbols-0483.md#sym-482852)

Комментарий исходника

```
Initializes the viewport tab contents to display the preview scene where the control rig shapes will be rendered
```

<a id="sym-482858"></a>

## FMetaHumanPerformanceStyle::FMetaHumanPerformanceStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.cpp, строка 8 · function

```
FMetaHumanPerformanceStyle::FMetaHumanPerformanceStyle()
```

AST · строки 8–38

```
9 Инициализирует — : FSlateStyleSet{ TEXT("MetaHumanPerformanceStyle") }
11 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
12 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
13 Объявляет — const FVector2D Thumb64x64(64.0f, 64.0f);
15 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir())
20 Вызывает Set("Performance.Toolbar.StartProcessingShot", new IMAGE_BRUSH_SVG("Icons/PerformanceProcessAll_20", Icon20x20))
21 Вызывает Set("Performance.Toolbar.CancelProcessingShot", new IMAGE_BRUSH_SVG("Icons/PerformanceCancelProcessing_20", Icon20x20))
22 Вызывает Set("Performance.Toolbar.ExportAnimation", new IMAGE_BRUSH_SVG("Icons/PerformanceExportAnimation_20", Icon20x20))
23 Вызывает Set("Performance.Toolbar.ExportLevelSequence", new IMAGE_BRUSH_SVG("Icons/PerformanceExportLevelSequence_20", Icon20x20))
26 Вызывает Set("Performance.StartProcessingShot", new IMAGE_BRUSH_SVG("Icons/PerformanceProcessAll_16", Icon16x16))
27 Вызывает Set("Performance.CancelProcessingShot", new IMAGE_BRUSH_SVG("Icons/PerformanceCancelProcessing_16", Icon16x16))
28 Вызывает Set("Performance.ExportAnimationProcessingRange", new IMAGE_BRUSH_SVG("Icons/PerformanceExportAnimationProcessingRange_16", Icon16x16))
29 Вызывает Set("Performance.ExportAnimationWholeSequence", new IMAGE_BRUSH_SVG("Icons/PerformanceExportAnimationWholeSequence_16", Icon16x16))
30 Вызывает Set("Performance.ExportAnimation", new IMAGE_BRUSH_SVG("Icons/PerformanceExportAnimation_16", Icon16x16))
31 Вызывает Set("Performance.ExportLevelSequence", new IMAGE_BRUSH_SVG("Icons/PerformanceExportLevelSequence_16", Icon16x16))
33 Вызывает Set("Performance.Tabs.ImageReview", new IMAGE_BRUSH_SVG("Icons/PerformanceTabImageReview_16", Icon16x16))
34 Вызывает Set("Performance.Tabs.ControlRig", new IMAGE_BRUSH_SVG("Icons/PerformanceTabControlRig_16", Icon16x16))
36 Вызывает Set("ClassThumbnail.MetaHumanPerformance", new IMAGE_BRUSH_SVG("Icons/AssetMetaHumanPerformance_64", Thumb64x64))
37 Вызывает Set("ClassIcon.MetaHumanPerformance", new IMAGE_BRUSH_SVG("Icons/AssetMetaHumanPerformance_16", Icon16x16))
```

<a id="sym-482859"></a>

## FMetaHumanPerformanceStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.cpp, строка 40 · function

```
void FMetaHumanPerformanceStyle::Register()
```

AST · строки 40–43

```
42 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-482860"></a>

## FMetaHumanPerformanceStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.cpp, строка 45 · function

```
void FMetaHumanPerformanceStyle::Unregister()
```

AST · строки 45–48

```
47 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-482861"></a>

## FMetaHumanPerformanceStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.cpp, строка 50 · function

```
FMetaHumanPerformanceStyle & FMetaHumanPerformanceStyle::Get()
```

Границы Ctags · строки 50–54

```
52 Объявляет — static FMetaHumanPerformanceStyle Inst;
53 Возвращает Inst
```

<a id="sym-482862"></a>

## FMetaHumanPerformanceStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.h, строка 11 · prototype

```
FMetaHumanPerformanceStyle & FMetaHumanPerformanceStyle::Get()
```

[Разбор связанной реализации](symbols-0483.md#sym-482861)

<a id="sym-482863"></a>

## FMetaHumanPerformanceStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.h, строка 13 · prototype

```
void FMetaHumanPerformanceStyle::Register()
```

[Разбор связанной реализации](symbols-0483.md#sym-482859)

<a id="sym-482864"></a>

## FMetaHumanPerformanceStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.h, строка 14 · prototype

```
void FMetaHumanPerformanceStyle::Unregister()
```

[Разбор связанной реализации](symbols-0483.md#sym-482860)

<a id="sym-482865"></a>

## FMetaHumanPerformanceStyle::FMetaHumanPerformanceStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceStyle.h, строка 17 · prototype

```
FMetaHumanPerformanceStyle::FMetaHumanPerformanceStyle()
```

[Разбор связанной реализации](symbols-0483.md#sym-482858)

<a id="sym-482866"></a>

## FMetaHumanPerformanceViewportClient::FMetaHumanPerformanceViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 14 · function

```
FMetaHumanPerformanceViewportClient::FMetaHumanPerformanceViewportClient(FPreviewScene * InPreviewScene,class UMetaHumanPerformance * InPerformance)
```

AST · строки 14–51

```
15 Инициализирует — : FMetaHumanEditorViewportClient{ InPreviewScene, InPerformance->ViewportSettings } , Performance{ InPerformance }
18 Вызывает check(Performance)
19 Вызывает check(Performance->ViewportSettings)
21 Вызывает OnGetAllPrimitiveComponentsDelegate.BindLambda([this] { TArray<UPrimitiveComponent*> Components; if (RigComponent.IsBound() && RigComponent.Get() != nullptr) { Components.Add(RigComponent.Get()); } if (FootageComponent.IsBound() && FootageComponent.Get() != nullptr) { Components.Add(FootageComponent.Get()); } if (ControlRigComponent.IsBound() && ControlRigComponent.Get() != nullptr) { // See the comment on GetHiddenComponentsForView for why this is necessary for (AControlRigShapeActor* ShapeActor : ControlRigComponent.Get()->ShapeActors) { if (UPrimitiveComponent* Primitive = ShapeActor->ProxyComponent.Get()) { Components.Add(Primitive); } } Components.Add(ControlRigComponent.Get()); } return Components; })
```

<a id="sym-482867"></a>

## FMetaHumanPerformanceViewportClient::FMetaHumanPerformanceViewportClient::__anon603443c90102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 22 · function

```
FMetaHumanPerformanceViewportClient::FMetaHumanPerformanceViewportClient::__anon603443c90102
```

Лямбда AST · строки 22–50

```
21 Захват лямбды — [this]
23 Объявляет — TArray<UPrimitiveComponent*> Components;
25 Если (RigComponent.IsBound() && RigComponent.Get() != nullptr)
27   Вызывает Components.Add(RigComponent.Get())
30 Если (FootageComponent.IsBound() && FootageComponent.Get() != nullptr)
32   Вызывает Components.Add(FootageComponent.Get())
35 Если (ControlRigComponent.IsBound() && ControlRigComponent.Get() != nullptr)
38   Перебор — for (AControlRigShapeActor* ShapeActor : ControlRigComponent.Get()->ShapeActors)
40     Если (UPrimitiveComponent* Primitive = ShapeActor->ProxyComponent.Get())
42       Вызывает Components.Add(Primitive)
46   Вызывает Components.Add(ControlRigComponent.Get())
49 Возвращает Components
```

<a id="sym-482868"></a>

## FMetaHumanPerformanceViewportClient::GetHiddenComponentsForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 53 · function

```
TArray<UPrimitiveComponent * > FMetaHumanPerformanceViewportClient::GetHiddenComponentsForView(EABImageViewMode InViewMode) const
```

AST · строки 53–93

```
55 Объявляет — TArray<UPrimitiveComponent*> HiddenComponents;
57 Если (!IsRigVisible(InViewMode))
59   Если (RigComponent.IsBound() && RigComponent.Get() != nullptr)
61     Вызывает HiddenComponents.Add(RigComponent.Get())
65 Если (!IsFootageVisible(InViewMode))
67   Если (FootageComponent.IsBound() && FootageComponent.Get() != nullptr)
69     Вызывает HiddenComponents.Add(FootageComponent.Get())
73 Если (!IsControlRigVisible(InViewMode))
75   Если (ControlRigComponent.IsBound() && ControlRigComponent.Get() != nullptr)
80     Перебор — for (AControlRigShapeActor* ShapeActor : ControlRigComponent.Get()->ShapeActors)
82       Если (UPrimitiveComponent* Primitive = ShapeActor->ProxyComponent.Get())
84         Вызывает HiddenComponents.Add(Primitive)
88     Вызывает HiddenComponents.Add(ControlRigComponent.Get())
92 Возвращает HiddenComponents
```

<a id="sym-482869"></a>

## FMetaHumanPerformanceViewportClient::UpdateABVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 95 · function

```
void FMetaHumanPerformanceViewportClient::UpdateABVisibility(bool bInSetViewpoint)
```

AST · строки 95–111

```
97 Вызывает FMetaHumanEditorViewportClient::UpdateABVisibility(bInSetViewpoint)
99 Если (FootageComponent.IsBound() && FootageComponent.Get() != nullptr)
101   Перебор — for (EABImageViewMode ViewMode : { EABImageViewMode::A, EABImageViewMode::B })
103     Если (IsFootageVisible(ViewMode))
105       Вызывает FootageComponent.Get()->ShowColorChannel(ViewMode)
108     Вызывает FootageComponent.Get()->SetUndistortionEnabled(ViewMode, IsShowingUndistorted(ViewMode))
```

<a id="sym-482870"></a>

## FMetaHumanPerformanceViewportClient::ShouldShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 113 · function

```
bool FMetaHumanPerformanceViewportClient::ShouldShowCurves(EABImageViewMode InViewMode) const
```

AST · строки 113–116

```
115 Возвращает FMetaHumanEditorViewportClient::ShouldShowCurves(InViewMode) && IsFootageVisible(InViewMode)
```

<a id="sym-482871"></a>

## FMetaHumanPerformanceViewportClient::ShouldShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 118 · function

```
bool FMetaHumanPerformanceViewportClient::ShouldShowControlVertices(EABImageViewMode InViewMode) const
```

AST · строки 118–121

```
120 Возвращает FMetaHumanEditorViewportClient::ShouldShowControlVertices(InViewMode) && IsFootageVisible(InViewMode)
```

<a id="sym-482872"></a>

## FMetaHumanPerformanceViewportClient::FocusViewportOnSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 123 · function

```
void FMetaHumanPerformanceViewportClient::FocusViewportOnSelection()
```

AST · строки 123–153

```
125 Если (IsFootageVisible(EABImageViewMode::Current))
127   Вызывает RefreshTrackerImageViewer()
129 Иначе
131   Вызывает CameraController->ResetVelocity()
133   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
134   Вызывает ViewTransform.SetLookAt(FVector::ZeroVector)
136   Если (RigComponent.IsBound())
138     Если (USkeletalMeshComponent* SkeletalMeshComponent = RigComponent.Get())
140       Вызывает SkeletalMeshComponent->UpdateBounds()
141       Объявляет — const FVector Center = SkeletalMeshComponent->Bounds.GetBox().GetCenter();
142       Вызывает ViewTransform.SetLookAt(FVector{ Center.X, 0.0, 0.0 })
146   Вызывает ViewTransform.SetLocation(FVector::ZeroVector)
147   Вызывает ViewTransform.SetRotation(FRotator::ZeroRotator)
149   Вызывает StoreCameraStateInViewportSettings()
152 Вызывает UpdateABVisibility()
```

<a id="sym-482873"></a>

## FMetaHumanPerformanceViewportClient::IsControlRigVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 155 · function

```
bool FMetaHumanPerformanceViewportClient::IsControlRigVisible(EABImageViewMode InViewMode) const
```

Возвращает результат Performance->ViewportSettings->IsControlRigVisible с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Performance->ViewportSettings->IsControlRigVisible(InViewMode)
```

<a id="sym-482874"></a>

## FMetaHumanPerformanceViewportClient::ToggleControlRigVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 160 · function

```
void FMetaHumanPerformanceViewportClient::ToggleControlRigVisibility(EABImageViewMode InViewMode)
```

Передаёт управление Performance->ViewportSettings->ToggleControlRigVisibility с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Performance->ViewportSettings->ToggleControlRigVisibility(InViewMode)
```

<a id="sym-482875"></a>

## FMetaHumanPerformanceViewportClient::SetRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 165 · function

```
void FMetaHumanPerformanceViewportClient::SetRigComponent(TAttribute<USkeletalMeshComponent * > InRigComponent)
```

Выполняет присваивание RigComponent из InRigComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в RigComponent значение InRigComponent
```

<a id="sym-482876"></a>

## FMetaHumanPerformanceViewportClient::SetFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 170 · function

```
void FMetaHumanPerformanceViewportClient::SetFootageComponent(TAttribute<UMetaHumanFootageComponent * > InFootageComponent)
```

Выполняет присваивание FootageComponent из InFootageComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в FootageComponent значение InFootageComponent
```

<a id="sym-482877"></a>

## FMetaHumanPerformanceViewportClient::SetControlRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.cpp, строка 175 · function

```
void FMetaHumanPerformanceViewportClient::SetControlRigComponent(TAttribute<UMetaHumanPerformanceControlRigComponent * > InControlRigComponent)
```

Выполняет присваивание ControlRigComponent из InControlRigComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в ControlRigComponent значение InControlRigComponent
```

<a id="sym-482878"></a>

## FMetaHumanPerformanceViewportClient::FMetaHumanPerformanceViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 11 · prototype

```
FMetaHumanPerformanceViewportClient::FMetaHumanPerformanceViewportClient(FPreviewScene * InPreviewScene,class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482866)

<a id="sym-482879"></a>

## FMetaHumanPerformanceViewportClient::GetHiddenComponentsForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 14 · prototype

```
TArray<class UPrimitiveComponent * > FMetaHumanPerformanceViewportClient::GetHiddenComponentsForView(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482868)

Комментарий исходника

```
~Begin FMetaHumanEditorViewportClient interface
```

<a id="sym-482880"></a>

## FMetaHumanPerformanceViewportClient::UpdateABVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 15 · prototype

```
void FMetaHumanPerformanceViewportClient::UpdateABVisibility(bool bInSetViewpoint=true)
```

[Разбор связанной реализации](symbols-0483.md#sym-482869)

<a id="sym-482881"></a>

## FMetaHumanPerformanceViewportClient::ShouldShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 16 · prototype

```
bool FMetaHumanPerformanceViewportClient::ShouldShowCurves(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482870)

<a id="sym-482882"></a>

## FMetaHumanPerformanceViewportClient::ShouldShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 17 · prototype

```
bool FMetaHumanPerformanceViewportClient::ShouldShowControlVertices(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482871)

<a id="sym-482883"></a>

## FMetaHumanPerformanceViewportClient::FocusViewportOnSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 18 · prototype

```
void FMetaHumanPerformanceViewportClient::FocusViewportOnSelection()
```

[Разбор связанной реализации](symbols-0483.md#sym-482872)

<a id="sym-482884"></a>

## FMetaHumanPerformanceViewportClient::IsControlRigVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 21 · prototype

```
bool FMetaHumanPerformanceViewportClient::IsControlRigVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482873)

<a id="sym-482885"></a>

## FMetaHumanPerformanceViewportClient::ToggleControlRigVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 22 · prototype

```
void FMetaHumanPerformanceViewportClient::ToggleControlRigVisibility(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0483.md#sym-482874)

<a id="sym-482886"></a>

## FMetaHumanPerformanceViewportClient::SetRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 24 · prototype

```
void FMetaHumanPerformanceViewportClient::SetRigComponent(TAttribute<class USkeletalMeshComponent * > InRigComponent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482875)

<a id="sym-482887"></a>

## FMetaHumanPerformanceViewportClient::SetFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 25 · prototype

```
void FMetaHumanPerformanceViewportClient::SetFootageComponent(TAttribute<class UMetaHumanFootageComponent * > InFootageComponent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482876)

<a id="sym-482888"></a>

## FMetaHumanPerformanceViewportClient::SetControlRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/UI/MetaHumanPerformanceViewportClient.h, строка 26 · prototype

```
void FMetaHumanPerformanceViewportClient::SetControlRigComponent(TAttribute<class UMetaHumanPerformanceControlRigComponent * > InControlRigComponent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482877)

<a id="sym-482889"></a>

## FMetaHumanPerformanceNotifier::FImpl::FImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 24 · prototype

```
FMetaHumanPerformanceNotifier::FImpl::FImpl(UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482905)

<a id="sym-482890"></a>

## FMetaHumanPerformanceNotifier::FImpl::~FImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 25 · prototype

```
FMetaHumanPerformanceNotifier::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0483.md#sym-482906)

<a id="sym-482891"></a>

## FMetaHumanPerformanceNotifier::FImpl::Bind

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 27 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::Bind()
```

[Разбор связанной реализации](symbols-0483.md#sym-482907)

<a id="sym-482892"></a>

## FMetaHumanPerformanceNotifier::FImpl::Unbind

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 28 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::Unbind()
```

[Разбор связанной реализации](symbols-0483.md#sym-482908)

<a id="sym-482893"></a>

## FMetaHumanPerformanceNotifier::FImpl::StartShowing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 30 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::StartShowing()
```

[Разбор связанной реализации](symbols-0483.md#sym-482910)

<a id="sym-482894"></a>

## FMetaHumanPerformanceNotifier::FImpl::HandleFrameProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 35 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::HandleFrameProcessed(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0483.md#sym-482911)

Комментарий исходника

```
Delegate handlers
```

<a id="sym-482895"></a>

## FMetaHumanPerformanceNotifier::FImpl::HandleStageFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 36 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::HandleStageFinished(int32 InStageCompleted)
```

[Разбор связанной реализации](symbols-0483.md#sym-482913)

<a id="sym-482896"></a>

## FMetaHumanPerformanceNotifier::FImpl::HandleProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 37 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::HandleProcessingFinished(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482914)

<a id="sym-482897"></a>

## FMetaHumanPerformanceNotifier::FImpl::UpdateProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 40 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::UpdateProgress(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0483.md#sym-482912)

Комментарий исходника

```
Notification helpers
```

<a id="sym-482898"></a>

## FMetaHumanPerformanceNotifier::FImpl::FinishSuccess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 41 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::FinishSuccess(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0483.md#sym-482915)

<a id="sym-482899"></a>

## FMetaHumanPerformanceNotifier::FImpl::FinishFailure

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 42 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::FinishFailure(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0483.md#sym-482916)

<a id="sym-482900"></a>

## FMetaHumanPerformanceNotifier::FImpl::UpdateLocalValues

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 44 · prototype

```
void FMetaHumanPerformanceNotifier::FImpl::UpdateLocalValues()
```

[Разбор связанной реализации](symbols-0483.md#sym-482909)

<a id="sym-482901"></a>

## FMetaHumanPerformanceNotifier::Attach

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 66 · function

```
TSharedRef<FMetaHumanPerformanceNotifier> FMetaHumanPerformanceNotifier::Attach(UMetaHumanPerformance * InPerformance)
```

AST · строки 66–72

```
68 Объявляет — TSharedRef<FMetaHumanPerformanceNotifier> Notifier = MakeShared<FMetaHumanPerformanceNotifier>(InPerformance, FPrivateToken());
69 Вызывает Notifier->Impl->Bind()
71 Возвращает Notifier
```

<a id="sym-482902"></a>

## FMetaHumanPerformanceNotifier::FMetaHumanPerformanceNotifier

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 74 · function

```
FMetaHumanPerformanceNotifier::FMetaHumanPerformanceNotifier(UMetaHumanPerformance * InPerformance,FPrivateToken)
```

AST · строки 74–77

```
75 Инициализирует — : Impl(MakePimpl<FImpl>(InPerformance))
76 Пустое тело функции.
```

<a id="sym-482903"></a>

## FMetaHumanPerformanceNotifier::~FMetaHumanPerformanceNotifier

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 79 · prototype

```
FMetaHumanPerformanceNotifier::~FMetaHumanPerformanceNotifier()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-482904"></a>

## FMetaHumanPerformanceNotifier::StartShowing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 81 · function

```
void FMetaHumanPerformanceNotifier::StartShowing()
```

Передаёт управление Impl->StartShowing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Impl->StartShowing()
```

<a id="sym-482905"></a>

## FMetaHumanPerformanceNotifier::FImpl::FImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 86 · function

```
FMetaHumanPerformanceNotifier::FImpl::FImpl(UMetaHumanPerformance * InPerformance)
```

Границы Ctags · строки 86–90

```
89 Пустое тело функции.
```

<a id="sym-482906"></a>

## FMetaHumanPerformanceNotifier::FImpl::~FImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 92 · function

```
FMetaHumanPerformanceNotifier::FImpl::~FImpl()
```

Границы Ctags · строки 92–103

```
94 Вызывает Unbind()
96 Если (ActiveItem.IsValid() && ActiveItem->GetCompletionState() == SNotificationItem::CS_Pending)
98   Вызывает ActiveItem->SetText(LOCTEXT("Cancelled", "MetaHuman Performance processing cancelled."))
99   Вызывает ActiveItem->SetCompletionState(SNotificationItem::CS_Fail)
100   Вызывает ActiveItem->ExpireAndFadeout()
101   Вызывает ActiveItem.Reset()
```

<a id="sym-482907"></a>

## FMetaHumanPerformanceNotifier::FImpl::Bind

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 105 · function

```
void FMetaHumanPerformanceNotifier::FImpl::Bind()
```

Границы Ctags · строки 105–116

```
107 Объявляет — UMetaHumanPerformance* Performance = PerformanceWeak.Get();
108 Если (!Performance)
110   Завершает вызов без значения
113 Записывает в FrameProcessedHandle значение Performance->OnFrameProcessed().AddRaw(this, &FMetaHumanPerformanceNotifier::FImpl::HandleFrameProcessed)
114 Записывает в StageFinishedHandle значение Performance->OnStageProcessingFinished().AddRaw(this, &FMetaHumanPerformanceNotifier::FImpl::HandleStageFinished)
115 Записывает в ProcessingFinishedHandle значение Performance->OnProcessingFinished().AddRaw(this, &FMetaHumanPerformanceNotifier::FImpl::HandleProcessingFinished)
```

<a id="sym-482908"></a>

## FMetaHumanPerformanceNotifier::FImpl::Unbind

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 118 · function

```
void FMetaHumanPerformanceNotifier::FImpl::Unbind()
```

Границы Ctags · строки 118–141

```
120 Объявляет — UMetaHumanPerformance* Performance = PerformanceWeak.Get();
121 Если (!Performance)
123   Завершает вызов без значения
126 Если (FrameProcessedHandle.IsValid())
128   Вызывает Performance->OnFrameProcessed().Remove(FrameProcessedHandle)
129   Вызывает FrameProcessedHandle.Reset()
131 Если (StageFinishedHandle.IsValid())
133   Вызывает Performance->OnStageProcessingFinished().Remove(StageFinishedHandle)
134   Вызывает StageFinishedHandle.Reset()
136 Если (ProcessingFinishedHandle.IsValid())
138   Вызывает Performance->OnProcessingFinished().Remove(ProcessingFinishedHandle)
139   Вызывает ProcessingFinishedHandle.Reset()
```

<a id="sym-482909"></a>

## FMetaHumanPerformanceNotifier::FImpl::UpdateLocalValues

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 143 · function

```
void FMetaHumanPerformanceNotifier::FImpl::UpdateLocalValues()
```

Границы Ctags · строки 143–153

```
145 Объявляет — const UMetaHumanPerformance* Performance = PerformanceWeak.Get();
146 Если (!Performance)
148   Завершает вызов без значения
151 Записывает в CachedFrameRangeIndex значение Performance->GetPipelineFrameRange()
152 Записывает в CurrentPipelineStage значение Performance->GetPipelineStage() + 1 + (CachedFrameRangeIndex * Performance->GetTotalPipelineStage())
```

<a id="sym-482910"></a>

## FMetaHumanPerformanceNotifier::FImpl::StartShowing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 155 · function

```
void FMetaHumanPerformanceNotifier::FImpl::StartShowing()
```

Границы Ctags · строки 155–187

```
157 Объявляет — FNotificationInfo Info(LOCTEXT("Starting", "Starting MetaHuman Performance pipeline..."));
158 Записывает в Info.bFireAndForget значение false
159 Записывает в Info.bUseSuccessFailIcons значение true
160 Записывает в Info.bUseThrobber значение true
161 Записывает в Info.bUseLargeFont значение false
162 Записывает в Info.FadeOutDuration значение 1.0f
163 Записывает в Info.ExpireDuration значение 4.0f
165 Записывает в ActiveItem значение FSlateNotificationManager::Get().AddNotification(Info)
166 Если (ActiveItem.IsValid())
168   Вызывает ActiveItem->SetCompletionState(SNotificationItem::CS_Pending)
171 Объявляет — UMetaHumanPerformance* Performance = PerformanceWeak.Get();
172 Если (!Performance)
174   Завершает вызов без значения
177 Записывает в CachedFrameRanges значение Performance->GetPipelineFrameRangesArray()
178 Записывает в CachedFrameRangeIndex значение Performance->GetPipelineFrameRange()
180 Записывает в CurrentPipelineStage значение Performance->GetPipelineStage() + 1
181 Записывает в TotalPipelineStages значение Performance->GetTotalPipelineStage() * Performance->GetPipelineFrameRanges()
183 Если (ActiveItem.IsValid())
185   Вызывает ActiveItem->SetText(FText::Format(LOCTEXT("StageStarted", "Processing stage {0} / {1}"), CurrentPipelineStage, TotalPipelineStages))
```

<a id="sym-482911"></a>

## FMetaHumanPerformanceNotifier::FImpl::HandleFrameProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 189 · function

```
void FMetaHumanPerformanceNotifier::FImpl::HandleFrameProcessed(int32 InFrameNumber)
```

Границы Ctags · строки 189–194

```
191 Вызывает check(IsInGameThread())
193 Вызывает UpdateProgress(InFrameNumber)
```

<a id="sym-482912"></a>

## FMetaHumanPerformanceNotifier::FImpl::UpdateProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 196 · function

```
void FMetaHumanPerformanceNotifier::FImpl::UpdateProgress(int32 InFrameNumber)
```

Границы Ctags · строки 196–233

```
198 Если (!ActiveItem.IsValid())
200   Завершает вызов без значения
203 Если (bShouldUpdateLocals)
205   Вызывает UpdateLocalValues()
207   Вызывает ActiveItem->SetText(FText::Format(LOCTEXT("StageStarted", "Processing stage {0} / {1}"), CurrentPipelineStage, TotalPipelineStages))
209   Записывает в bShouldUpdateLocals значение false
212 Если (!CachedFrameRanges.IsValidIndex(CachedFrameRangeIndex))
214   Завершает вызов без значения
217 Объявляет — const FFrameRange& CurrentFrameRange = CachedFrameRanges[CachedFrameRangeIndex];
219 Объявляет — const double Now = FPlatformTime::Seconds();
220 Если ((Now - LastUpdateTime) < UpdateThrottleSeconds)
222   Завершает вызов без значения
225 Записывает в LastUpdateTime значение Now
227 Объявляет — FText SubText;
228 Записывает в SubText значение FText::Format(LOCTEXT("ProgressFmt", "Processing frame {0} / {1}..."), FText::AsNumber(InFrameNumber), FText::AsNumber(CurrentFrameRange.EndFrame - 1))
232 Вызывает ActiveItem->SetSubText(SubText)
```

<a id="sym-482913"></a>

## FMetaHumanPerformanceNotifier::FImpl::HandleStageFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 235 · function

```
void FMetaHumanPerformanceNotifier::FImpl::HandleStageFinished(int32 InStageCompleted)
```

Границы Ctags · строки 235–241

```
237 Вызывает check(IsInGameThread())
239 Записывает в bShouldUpdateLocals значение true
240 Записывает в LastUpdateTime значение 0.0
```

<a id="sym-482914"></a>

## FMetaHumanPerformanceNotifier::FImpl::HandleProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 243 · function

```
void FMetaHumanPerformanceNotifier::FImpl::HandleProcessingFinished(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Границы Ctags · строки 243–270

```
246 Вызывает check(IsInGameThread())
248 Объявляет — using UE::MetaHuman::Pipeline::EPipelineExitStatus;
250 Объявляет — const double ElapsedSeconds = FPlatformTime::Seconds() - StartTime;
251 Объявляет — const FText ElapsedText = FText::AsNumber(FMath::RoundToInt(ElapsedSeconds));
253 Объявляет — const EPipelineExitStatus Status = InPipelineData.IsValid() ? InPipelineData->GetExitStatus() : EPipelineExitStatus::Unknown;
255 Если (Status == EPipelineExitStatus::Ok)
257   Вызывает FinishSuccess(FText::Format(LOCTEXT("DoneOk", "MetaHuman Performance processed in {0}s."), ElapsedText))
259 Иначе
259   Если (Status == EPipelineExitStatus::Aborted)
261     Вызывает FinishFailure(LOCTEXT("DoneAborted", "MetaHuman Performance processing was cancelled."))
263   Иначе
265     Вызывает FinishFailure(FText::Format(LOCTEXT("DoneFailedFmt", "MetaHuman Performance processing failed (status {0})."), FText::AsNumber(static_cast<int32>(Status))))
269 Вызывает Unbind()
```

<a id="sym-482915"></a>

## FMetaHumanPerformanceNotifier::FImpl::FinishSuccess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 272 · function

```
void FMetaHumanPerformanceNotifier::FImpl::FinishSuccess(const FText & InMessage)
```

Границы Ctags · строки 272–284

```
274 Если (!ActiveItem.IsValid())
276   Завершает вызов без значения
279 Вызывает ActiveItem->SetText(InMessage)
280 Вызывает ActiveItem->SetSubText(FText::GetEmpty())
281 Вызывает ActiveItem->SetCompletionState(SNotificationItem::CS_Success)
282 Вызывает ActiveItem->ExpireAndFadeout()
283 Вызывает ActiveItem.Reset()
```

<a id="sym-482916"></a>

## FMetaHumanPerformanceNotifier::FImpl::FinishFailure

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 286 · function

```
void FMetaHumanPerformanceNotifier::FImpl::FinishFailure(const FText & InMessage)
```

Границы Ctags · строки 286–304

```
288 Если (!ActiveItem.IsValid())
290   Завершает вызов без значения
293 Вызывает ActiveItem->SetText(InMessage)
295 Вызывает ActiveItem->SetHyperlink(FSimpleDelegate::CreateLambda([]() { FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog"); OutputLogModule.FocusOutputLog(); }), LOCTEXT("OpenOutputLog", "Open Output Log"))
301 Вызывает ActiveItem->SetCompletionState(SNotificationItem::CS_Fail)
302 Вызывает ActiveItem->ExpireAndFadeout()
303 Вызывает ActiveItem.Reset()
```

<a id="sym-482917"></a>

## FMetaHumanPerformanceNotifier::FImpl::FinishFailure::__anonafed6a7d0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.cpp, строка 296 · function

```
FMetaHumanPerformanceNotifier::FImpl::FinishFailure::__anonafed6a7d0102()
```

Лямбда AST · строки 296–299

```
295 Захват лямбды — []
297 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog");
298 Вызывает OutputLogModule.FocusOutputLog()
```

<a id="sym-482918"></a>

## FMetaHumanPerformanceNotifier::FPrivateToken::FPrivateToken

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 15 · prototype

```
FMetaHumanPerformanceNotifier::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-482919"></a>

## FMetaHumanPerformanceNotifier::Attach

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 19 · prototype

```
TSharedRef<FMetaHumanPerformanceNotifier> FMetaHumanPerformanceNotifier::Attach(UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482901)

<a id="sym-482920"></a>

## FMetaHumanPerformanceNotifier::FMetaHumanPerformanceNotifier

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 21 · prototype

```
FMetaHumanPerformanceNotifier::FMetaHumanPerformanceNotifier(UMetaHumanPerformance * InPerformance,FPrivateToken)
```

[Разбор связанной реализации](symbols-0483.md#sym-482902)

<a id="sym-482921"></a>

## FMetaHumanPerformanceNotifier::~FMetaHumanPerformanceNotifier

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 22 · prototype

```
FMetaHumanPerformanceNotifier::~FMetaHumanPerformanceNotifier()
```

[Разбор связанной реализации](symbols-0483.md#sym-482903)

<a id="sym-482922"></a>

## FMetaHumanPerformanceNotifier::FMetaHumanPerformanceNotifier

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 24 · prototype

```
FMetaHumanPerformanceNotifier::FMetaHumanPerformanceNotifier(const FMetaHumanPerformanceNotifier &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-482923"></a>

## FMetaHumanPerformanceNotifier::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 25 · prototype

```
FMetaHumanPerformanceNotifier & FMetaHumanPerformanceNotifier::operator =(const FMetaHumanPerformanceNotifier &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-482924"></a>

## FMetaHumanPerformanceNotifier::StartShowing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Private/Utils/MetaHumanPerformanceNotifier.h, строка 27 · prototype

```
void FMetaHumanPerformanceNotifier::StartShowing()
```

[Разбор связанной реализации](symbols-0483.md#sym-482904)

<a id="sym-482925"></a>

## UMetaHumanPerformance::UMetaHumanPerformance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 87 · prototype

```
UMetaHumanPerformance::UMetaHumanPerformance()
```

[Разбор связанной реализации](symbols-0483.md#sym-482330)

<a id="sym-482926"></a>

## UMetaHumanPerformance::BeginDestroy

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 90 · prototype

```
void UMetaHumanPerformance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0483.md#sym-482331)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-482927"></a>

## UMetaHumanPerformance::PreEditChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 91 · prototype

```
void UMetaHumanPerformance::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0483.md#sym-482333)

<a id="sym-482928"></a>

## UMetaHumanPerformance::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 92 · prototype

```
void UMetaHumanPerformance::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0483.md#sym-482349)

<a id="sym-482929"></a>

## UMetaHumanPerformance::PostEditUndo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 93 · prototype

```
void UMetaHumanPerformance::PostEditUndo()
```

[Разбор связанной реализации](symbols-0483.md#sym-482350)

<a id="sym-482930"></a>

## UMetaHumanPerformance::PostInitProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 94 · prototype

```
void UMetaHumanPerformance::PostInitProperties()
```

[Разбор связанной реализации](symbols-0483.md#sym-482351)

<a id="sym-482931"></a>

## UMetaHumanPerformance::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 95 · prototype

```
void UMetaHumanPerformance::PostLoad()
```

[Разбор связанной реализации](symbols-0483.md#sym-482352)

<a id="sym-482932"></a>

## UMetaHumanPerformance::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 96 · prototype

```
void UMetaHumanPerformance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0483.md#sym-482353)

<a id="sym-482933"></a>

## UMetaHumanPerformance::CanEditChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 98 · prototype

```
bool UMetaHumanPerformance::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482407)

<a id="sym-482934"></a>

## UMetaHumanPerformance::GetPrimaryAssetId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 100 · prototype

```
FPrimaryAssetId UMetaHumanPerformance::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482332)

<a id="sym-482935"></a>

## UMetaHumanPerformance::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 103 · prototype

```
UMetaHumanPerformance::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnProcessingFinishedDynamic)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessingFinishedDynamic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-482936"></a>

## UMetaHumanPerformance::CanExportAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 110 · prototype

```
bool UMetaHumanPerformance::CanExportAnimation() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482354)

<a id="sym-482937"></a>

## UMetaHumanPerformance::ExportAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 118 · prototype

```
void UMetaHumanPerformance::ExportAnimation(EPerformanceExportRange InExportRange)
```

[Разбор связанной реализации](symbols-0483.md#sym-482355)

Комментарий исходника

```
(DEPRECATED: use UMetaHumanPerformanceExportUtils::ExportAnimation instead)
Export an animation sequence targeting the face skeleton. This will ask the user where to place the new animation sequence
```

<a id="sym-482938"></a>

## UMetaHumanPerformance::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 121 · prototype

```
bool UMetaHumanPerformance::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482381)

<a id="sym-482939"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 125 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDataInputTypeChanged,EDataInputType InProcessingType)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataInputTypeChanged,EDataInputType InProcessingType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482940"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 126 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSourceDataChanged,class UFootageCaptureData * InFootageCaptureData,class USoundWave * InAudio,bool InResetRanges)
```

Явное объявление · строки 126–126

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSourceDataChanged,class UFootageCaptureData * InFootageCaptureData,class USoundWave * InAudio,bool InResetRanges). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-482941"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 127 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnIdentityChanged,class UMetaHumanIdentity * InIdentity)
```

Явное объявление · строки 127–127

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIdentityChanged,class UMetaHumanIdentity * InIdentity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482942"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 128 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisualizeMeshChanged,class USkeletalMesh * InVisualizeMesh)
```

Явное объявление · строки 128–128

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisualizeMeshChanged,class USkeletalMesh * InVisualizeMesh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482943"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 129 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisualizeObjectChanged,class UObject * InVisualizeObject)
```

Явное объявление · строки 129–129

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisualizeObjectChanged,class UObject * InVisualizeObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482944"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 130 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE(FOnSkeletonParamsChanged)
```

Явное объявление · строки 130–130

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSkeletonParamsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-482945"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 131 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_FourParams(FOnDepthChanged,float InDepthDataNear,float InDepthDataFar,float InDepthMeshNear,float InDepthMeshFar)
```

Явное объявление · строки 131–131

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDepthChanged,float InDepthDataNear,float InDepthDataFar,float InDepthMeshNear,float InDepthMeshFar). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-482946"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 132 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFrameRangeChanged,int32 InStartFrame,int32 InEndFrame)
```

Явное объявление · строки 132–132

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameRangeChanged,int32 InStartFrame,int32 InEndFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-482947"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 133 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRealtimeAudioChanged,bool bInRealtimeAudio)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRealtimeAudioChanged,bool bInRealtimeAudio). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482948"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 134 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFrameProcessed,int32 InFrame)
```

Явное объявление · строки 134–134

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameProcessed,int32 InFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482949"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 135 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnProcessingFinished,TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Явное объявление · строки 135–135

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessingFinished,TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482950"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 136 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE(FOnStage1ProcessingFinished)
```

Явное объявление · строки 136–136

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStage1ProcessingFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-482951"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 137 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStageProcessingFinished,int32 InCurrentStage)
```

Явное объявление · строки 137–137

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageProcessingFinished,int32 InCurrentStage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482952"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 138 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnControlRigClassChanged,TSubclassOf<class UControlRig> InControlRigClass)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControlRigClassChanged,TSubclassOf<class UControlRig> InControlRigClass). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482953"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 139 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnControlRigAssetReferenceChanged,const FControlRigAssetStrongReference & InControlRigAssetReference)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControlRigAssetReferenceChanged,const FControlRigAssetStrongReference & InControlRigAssetReference). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482954"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 140 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHeadMovementModeChanged,EPerformanceHeadMovementMode InHeadMovementMode)
```

Явное объявление · строки 140–140

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHeadMovementModeChanged,EPerformanceHeadMovementMode InHeadMovementMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482955"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 141 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnHeadMovementReferenceFrameChanged,bool bInAutoChooseHeadMovementReferenceFrame,uint32 InHeadMovementReferenceFrame)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHeadMovementReferenceFrameChanged,bool bInAutoChooseHeadMovementReferenceFrame,uint32 InHeadMovementReferenceFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-482956"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 142 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE(FOnNeutralPoseCalibrationChanged)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNeutralPoseCalibrationChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-482957"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 143 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE(FOnExcludedFramesChanged)
```

Явное объявление · строки 143–143

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExcludedFramesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-482958"></a>

## UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 144 · prototype

```
UMetaHumanPerformance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBodyTrackerModeChanged,EMetaHumanBodyTrackerMode InBodyTrackerMode)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBodyTrackerModeChanged,EMetaHumanBodyTrackerMode InBodyTrackerMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-482959"></a>

## UMetaHumanPerformance::DECLARE_DELEGATE_RetVal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 145 · prototype

```
UMetaHumanPerformance::DECLARE_DELEGATE_RetVal(USkeletalMesh *,FOnGetHeadMesh)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (USkeletalMesh *,FOnGetHeadMesh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-482960"></a>

## UMetaHumanPerformance::OnDataInputTypeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 147 · function

```
FOnDataInputTypeChanged & UMetaHumanPerformance::OnDataInputTypeChanged()
```

Границы Ctags · строки 147–147

```
147 Возвращает OnDataInputTypeChangedDelegate
```

<a id="sym-482961"></a>

## UMetaHumanPerformance::OnSourceDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 148 · function

```
FOnSourceDataChanged & UMetaHumanPerformance::OnSourceDataChanged()
```

Границы Ctags · строки 148–148

```
148 Возвращает OnSourceDataChangedDelegate
```

<a id="sym-482962"></a>

## UMetaHumanPerformance::OnIdentityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 149 · function

```
FOnIdentityChanged & UMetaHumanPerformance::OnIdentityChanged()
```

Границы Ctags · строки 149–149

```
149 Возвращает OnIdentityChangedDelegate
```

<a id="sym-482963"></a>

## UMetaHumanPerformance::OnVisualizeMeshChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 151 · function

```
FOnVisualizeMeshChanged & UMetaHumanPerformance::OnVisualizeMeshChanged()
```

Границы Ctags · строки 151–151

```
151 Возвращает OnVisualizeMeshChangedDelegate
```

<a id="sym-482964"></a>

## UMetaHumanPerformance::OnVisualizeObjectChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 152 · function

```
FOnVisualizeObjectChanged & UMetaHumanPerformance::OnVisualizeObjectChanged()
```

Границы Ctags · строки 152–152

```
152 Возвращает OnVisualizeObjectChangedDelegate
```

<a id="sym-482965"></a>

## UMetaHumanPerformance::OnSkeletonParamsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 153 · function

```
FOnSkeletonParamsChanged & UMetaHumanPerformance::OnSkeletonParamsChanged()
```

Границы Ctags · строки 153–153

```
153 Возвращает OnSkeletonParamsChangedDelegate
```

<a id="sym-482966"></a>

## UMetaHumanPerformance::OnFrameRangeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 154 · function

```
FOnFrameRangeChanged & UMetaHumanPerformance::OnFrameRangeChanged()
```

Границы Ctags · строки 154–154

```
154 Возвращает OnFrameRangeChangedDelegate
```

<a id="sym-482967"></a>

## UMetaHumanPerformance::OnRealtimeAudioChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 155 · function

```
FOnRealtimeAudioChanged & UMetaHumanPerformance::OnRealtimeAudioChanged()
```

Границы Ctags · строки 155–155

```
155 Возвращает OnRealtimeAudioChangedDelegate
```

<a id="sym-482968"></a>

## UMetaHumanPerformance::OnFrameProcessed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 156 · function

```
FOnFrameProcessed & UMetaHumanPerformance::OnFrameProcessed()
```

Границы Ctags · строки 156–156

```
156 Возвращает OnFrameProcessedDelegate
```

<a id="sym-482969"></a>

## UMetaHumanPerformance::OnProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 157 · function

```
FOnProcessingFinished & UMetaHumanPerformance::OnProcessingFinished()
```

Границы Ctags · строки 157–157

```
157 Возвращает OnProcessingFinishedDelegate
```

<a id="sym-482970"></a>

## UMetaHumanPerformance::OnStage1ProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 159 · function

```
FOnStage1ProcessingFinished & UMetaHumanPerformance::OnStage1ProcessingFinished()
```

Границы Ctags · строки 159–159

```
159 Возвращает OnStage1ProcessingFinishedDelegate
```

<a id="sym-482971"></a>

## UMetaHumanPerformance::OnStageProcessingFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 160 · function

```
FOnStageProcessingFinished & UMetaHumanPerformance::OnStageProcessingFinished()
```

Границы Ctags · строки 160–160

```
160 Возвращает OnStageProcessingFinishedDelegate
```

<a id="sym-482972"></a>

## UMetaHumanPerformance::OnControlRigClassChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 162 · function

```
FOnControlRigClassChanged & UMetaHumanPerformance::OnControlRigClassChanged()
```

Границы Ctags · строки 162–162

```
162 Возвращает OnControlRigClassChangedDelegate
```

<a id="sym-482973"></a>

## UMetaHumanPerformance::OnControlRigAssetReferenceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 163 · function

```
FOnControlRigAssetReferenceChanged & UMetaHumanPerformance::OnControlRigAssetReferenceChanged()
```

Границы Ctags · строки 163–163

```
163 Возвращает OnControlRigAssetReferenceChangedDelegate
```

<a id="sym-482974"></a>

## UMetaHumanPerformance::OnHeadMovementModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 164 · function

```
FOnHeadMovementModeChanged & UMetaHumanPerformance::OnHeadMovementModeChanged()
```

Границы Ctags · строки 164–164

```
164 Возвращает OnHeadMovementModeChangedDelegate
```

<a id="sym-482975"></a>

## UMetaHumanPerformance::OnHeadMovementReferenceFrameChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 165 · function

```
FOnHeadMovementReferenceFrameChanged & UMetaHumanPerformance::OnHeadMovementReferenceFrameChanged()
```

Границы Ctags · строки 165–165

```
165 Возвращает OnHeadMovementReferenceFrameChangedDelegate
```

<a id="sym-482976"></a>

## UMetaHumanPerformance::OnNeutralPoseCalibrationChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 166 · function

```
FOnNeutralPoseCalibrationChanged & UMetaHumanPerformance::OnNeutralPoseCalibrationChanged()
```

Границы Ctags · строки 166–166

```
166 Возвращает OnNeutralPoseCalibrationChangedDelegate
```

<a id="sym-482977"></a>

## UMetaHumanPerformance::OnExcludedFramesChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 167 · function

```
FOnExcludedFramesChanged & UMetaHumanPerformance::OnExcludedFramesChanged()
```

Границы Ctags · строки 167–167

```
167 Возвращает OnExcludedFramesChangedDelegate
```

<a id="sym-482978"></a>

## UMetaHumanPerformance::OnBodyTrackerModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 168 · function

```
FOnBodyTrackerModeChanged & UMetaHumanPerformance::OnBodyTrackerModeChanged()
```

Границы Ctags · строки 168–168

```
168 Возвращает OnBodyTrackerModeChangedDelegate
```

<a id="sym-482979"></a>

## UMetaHumanPerformance::OnGetCurrentFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 169 · function

```
FFrameRangeArrayBuilder::FOnGetCurrentFrame & UMetaHumanPerformance::OnGetCurrentFrame()
```

Границы Ctags · строки 169–169

```
169 Возвращает OnGetCurrentFrameDelegate
```

<a id="sym-482980"></a>

## UMetaHumanPerformance::OnGetHeadMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 170 · function

```
FOnGetHeadMesh & UMetaHumanPerformance::OnGetHeadMesh()
```

Границы Ctags · строки 170–170

```
170 Возвращает OnGetHeadMeshDelegate
```

<a id="sym-482981"></a>

## UMetaHumanPerformance::GetFrameRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 172 · prototype

```
FFrameRate UMetaHumanPerformance::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482356)

<a id="sym-482982"></a>

## UMetaHumanPerformance::GetHashedPerformanceAssetID

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 174 · prototype

```
FString UMetaHumanPerformance::GetHashedPerformanceAssetID()
```

[Разбор связанной реализации](symbols-0483.md#sym-482368)

<a id="sym-482983"></a>

## UMetaHumanPerformance::GetAudioForProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 192 · prototype

```
TObjectPtr<class USoundWave> UMetaHumanPerformance::GetAudioForProcessing() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482369)

Комментарий исходника

```
Getter for audio to use for processing. Either audio in FootageCaptureData or overridden by Audio
```

<a id="sym-482984"></a>

## UMetaHumanPerformance::GetAudioMediaTimecode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 195 · prototype

```
FTimecode UMetaHumanPerformance::GetAudioMediaTimecode() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482370)

Комментарий исходника

```
Getter for timecode from audio media
```

<a id="sym-482985"></a>

## UMetaHumanPerformance::GetAudioMediaTimecodeRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 198 · prototype

```
FFrameRate UMetaHumanPerformance::GetAudioMediaTimecodeRate() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482371)

Комментарий исходника

```
Getter for timecode rate from audio media
```

<a id="sym-482986"></a>

## UMetaHumanPerformance::StartPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 486 · prototype

```
EStartPipelineErrorType UMetaHumanPerformance::StartPipeline(bool bInIsScriptedProcessing=true)
```

[Разбор связанной реализации](symbols-0483.md#sym-482360)

Комментарий исходника

```
Export options
```

<a id="sym-482987"></a>

## UMetaHumanPerformance::CancelPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 489 · prototype

```
void UMetaHumanPerformance::CancelPipeline()
```

[Разбор связанной реализации](symbols-0483.md#sym-482374)

<a id="sym-482988"></a>

## UMetaHumanPerformance::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 492 · prototype

```
bool UMetaHumanPerformance::IsProcessing() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482375)

<a id="sym-482989"></a>

## UMetaHumanPerformance::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 495 · prototype

```
bool UMetaHumanPerformance::CanProcess() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482376)

<a id="sym-482990"></a>

## UMetaHumanPerformance::SetFootageCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 499 · prototype

```
void UMetaHumanPerformance::SetFootageCaptureData(UFootageCaptureData * InFootageCaptureData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482339)

Комментарий исходника

```
Sets the footage capture data. If the footage has an invalid frame rate, the assignment is rejected and FootageCaptureData is set to nullptr.
```

<a id="sym-482991"></a>

## UMetaHumanPerformance::SetInputType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 503 · prototype

```
void UMetaHumanPerformance::SetInputType(EDataInputType InInputType)
```

[Разбор связанной реализации](symbols-0483.md#sym-482341)

Комментарий исходника

```
Sets the data input type for processing. Clears stale processing state from the previous mode. If the new type requires footage and the current footage has an invalid frame rate, FootageCaptureData is set to nullptr.
```

<a id="sym-482992"></a>

## UMetaHumanPerformance::SetAudio

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 507 · prototype

```
void UMetaHumanPerformance::SetAudio(USoundWave * InAudio)
```

[Разбор связанной реализации](symbols-0483.md#sym-482342)

Комментарий исходника

```
Sets the audio source. The value is always stored, but processing state is only updated when InputType is Audio.
```

<a id="sym-482993"></a>

## UMetaHumanPerformance::SetIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 511 · prototype

```
void UMetaHumanPerformance::SetIdentity(UMetaHumanIdentity * InIdentity)
```

[Разбор связанной реализации](symbols-0483.md#sym-482343)

Комментарий исходника

```
Sets the MetaHuman Identity for this performance. Resets any existing processed output.
```

<a id="sym-482994"></a>

## UMetaHumanPerformance::SetProcessingRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 520 · prototype

```
void UMetaHumanPerformance::SetProcessingRange(int32 InStartFrame,int32 InEndFrame)
```

[Разбор связанной реализации](symbols-0483.md#sym-482344)

Комментарий исходника

```
Sets the processing range. Clamped to the active mode's frame limits, or
held and applied later if no source data is loaded yet. If the request
has no overlap with the limits, snaps to the full extent. Negative
values are treated as zero.
```

<a id="sym-482995"></a>

## UMetaHumanPerformance::SetControlRigAssetReference

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 524 · prototype

```
void UMetaHumanPerformance::SetControlRigAssetReference(const FControlRigAssetStrongReference & InControlRigAssetReference)
```

[Разбор связанной реализации](symbols-0483.md#sym-482345)

Комментарий исходника

```
Sets the Control Rig asset reference directly. Passing an invalid reference loads the default Control Rig.
```

<a id="sym-482996"></a>

## UMetaHumanPerformance::SetDepthDistanceRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 528 · prototype

```
void UMetaHumanPerformance::SetDepthDistanceRange(float InMinDistance,float InMaxDistance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482346)

Комментарий исходника

```
Negatives clamped to zero; MinDistance clamped to not exceed MaxDistance.
```

<a id="sym-482997"></a>

## UMetaHumanPerformance::SetBlockingProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 531 · prototype

```
void UMetaHumanPerformance::SetBlockingProcessing(bool bInBlockingProcessing)
```

[Разбор связанной реализации](symbols-0483.md#sym-482378)

<a id="sym-482998"></a>

## UMetaHumanPerformance::SetBodyTracking

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 534 · prototype

```
void UMetaHumanPerformance::SetBodyTracking(bool bInBodyTracking)
```

[Разбор связанной реализации](symbols-0483.md#sym-482379)

<a id="sym-482999"></a>

## UMetaHumanPerformance::ContainsAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 552 · prototype

```
bool UMetaHumanPerformance::ContainsAnimationData() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482385)

Комментарий исходника

```
Returns true if there is at least one animation frame with valid data, false otherwise
```

<a id="sym-483000"></a>

## UMetaHumanPerformance::ContainsAnimationDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 555 · prototype

```
bool UMetaHumanPerformance::ContainsAnimationDataType(EFrameAnimationDataType InDataType) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482386)

