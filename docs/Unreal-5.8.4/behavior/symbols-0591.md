# Записи 590001–591000

[По модулям](README.md) · [Предыдущий том](symbols-0590.md) · [Следующий том](symbols-0592.md)

<a id="sym-590001"></a>

## UARLiveLinkRetargetAsset::PostEditChangeProperty

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARLiveLinkRetargetAsset.h, строка 53 · prototype

```
void UARLiveLinkRetargetAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589980)

<a id="sym-590002"></a>

## UARLiveLinkRetargetAsset::BuildPoseFromAnimationData

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARLiveLinkRetargetAsset.h, строка 56 · prototype

```
void UARLiveLinkRetargetAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-0590.md#sym-589981)

<a id="sym-590003"></a>

## UARLiveLinkRetargetAsset::GetRemappedBoneName

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARLiveLinkRetargetAsset.h, строка 58 · prototype

```
FName UARLiveLinkRetargetAsset::GetRemappedBoneName(FName BoneName) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589982)

<a id="sym-590004"></a>

## IARLiveLinkRetargetingLogic::GetModularFeatureName

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARLiveLinkRetargetAsset.h, строка 66 · function

```
const FName & IARLiveLinkRetargetingLogic::GetModularFeatureName()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FName FeatureName = FName(TEXT("ARLiveLinkRetargetingLogic"));
69 Возвращает FeatureName
```

<a id="sym-590005"></a>

## IARLiveLinkRetargetingLogic::BuildPoseFromAnimationData

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARLiveLinkRetargetAsset.h, строка 72 · prototype

```
void IARLiveLinkRetargetingLogic::BuildPoseFromAnimationData(const UARLiveLinkRetargetAsset & SourceAsset,float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590006"></a>

## AARPassthroughManager::GetPassthroughMaterialUpdateComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARPassthroughManager.h, строка 24 · prototype

```
UPassthroughMaterialUpdateComponent * AARPassthroughManager::GetPassthroughMaterialUpdateComponent() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589988)

<a id="sym-590007"></a>

## AARPassthroughManager::BeginPlay

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARPassthroughManager.h, строка 27 · prototype

```
void AARPassthroughManager::BeginPlay()
```

[Разбор связанной реализации](symbols-0590.md#sym-589984)

<a id="sym-590008"></a>

## AARPassthroughManager::OnSpawnARActor

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARPassthroughManager.h, строка 34 · prototype

```
void AARPassthroughManager::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589985)

<a id="sym-590009"></a>

## AARPassthroughManager::OnMRMeshCreated

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARPassthroughManager.h, строка 35 · prototype

```
void AARPassthroughManager::OnMRMeshCreated(UMRMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589986)

<a id="sym-590010"></a>

## AARPassthroughManager::OnMRMeshDestroyed

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARPassthroughManager.h, строка 36 · prototype

```
void AARPassthroughManager::OnMRMeshDestroyed(UMRMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589987)

<a id="sym-590011"></a>

## FARUtilitiesModule::StartupModule

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilities.h, строка 13 · prototype

```
void FARUtilitiesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589989)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-590012"></a>

## FARUtilitiesModule::ShutdownModule

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilities.h, строка 14 · prototype

```
void FARUtilitiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589990)

<a id="sym-590013"></a>

## UARUtilitiesFunctionLibrary::GetUVOffset

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilitiesFunctionLibrary.h, строка 20 · prototype

```
FVector2D UARUtilitiesFunctionLibrary::GetUVOffset(const FVector2D & ViewSize,const FVector2D & TextureSize)
```

[Разбор связанной реализации](symbols-0590.md#sym-589991)

Комментарий исходника

```
Return the UV offset by trying to fit a specific texture size onto the view (cropping)
```

<a id="sym-590014"></a>

## UARUtilitiesFunctionLibrary::GetPassthroughCameraUVs

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilitiesFunctionLibrary.h, строка 23 · prototype

```
void UARUtilitiesFunctionLibrary::GetPassthroughCameraUVs(TArray<FVector2D> & OutUVs,const FVector2D & UVOffset)
```

[Разбор связанной реализации](symbols-0590.md#sym-589992)

Комментарий исходника

```
Fill out quad vertices in OutUVs using the specified UV offset
```

<a id="sym-590015"></a>

## UARUtilitiesFunctionLibrary::UpdateCameraTextureParam

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilitiesFunctionLibrary.h, строка 31 · prototype

```
void UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(UMaterialInstanceDynamic * MaterialInstance,UTexture * CameraTexture,float ColorScale=1.f)
```

[Разбор связанной реализации](symbols-0590.md#sym-589993)

Комментарий исходника

```
Update material texture parameter using pre-defined names:
For regular texture: CameraTexture
For external texture: ExternalCameraTexture
```

<a id="sym-590016"></a>

## UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilitiesFunctionLibrary.h, строка 39 · prototype

```
void UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture(UMaterialInstanceDynamic * MaterialInstance,UTexture * SceneDepthTexture,float DepthToMeterScale=1.f)
```

[Разбор связанной реализации](symbols-0590.md#sym-589994)

Комментарий исходника

```
Update material texture parameter using pre-defined names:
Scene depth texture: SceneDepthTexture
Depth to meter scale: DepthToMeterScale
```

<a id="sym-590017"></a>

## UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/ARUtilitiesFunctionLibrary.h, строка 46 · prototype

```
void UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale(UMaterialInstanceDynamic * MaterialInstance,float WorldToMeterScale=100.f)
```

[Разбор связанной реализации](symbols-0590.md#sym-589995)

Комментарий исходника

```
Update material texture parameter using pre-defined names:
World to meter scale: WorldToMeterScale
```

<a id="sym-590018"></a>

## UPassthroughMaterialUpdateComponent::UPassthroughMaterialUpdateComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/PassthroughMaterialUpdateComponent.h, строка 24 · prototype

```
UPassthroughMaterialUpdateComponent::UPassthroughMaterialUpdateComponent()
```

[Разбор связанной реализации](symbols-0590.md#sym-589996)

<a id="sym-590019"></a>

## UPassthroughMaterialUpdateComponent::TickComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/PassthroughMaterialUpdateComponent.h, строка 26 · prototype

```
void UPassthroughMaterialUpdateComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0590.md#sym-589997)

<a id="sym-590020"></a>

## UPassthroughMaterialUpdateComponent::AddAffectedComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/PassthroughMaterialUpdateComponent.h, строка 30 · prototype

```
void UPassthroughMaterialUpdateComponent::AddAffectedComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589998)

Комментарий исходника

```
Add a component to be affected by the passthrough rendering
```

<a id="sym-590021"></a>

## UPassthroughMaterialUpdateComponent::RemoveAffectedComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/PassthroughMaterialUpdateComponent.h, строка 34 · prototype

```
void UPassthroughMaterialUpdateComponent::RemoveAffectedComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589999)

Комментарий исходника

```
Remove the component from passthrough rendering
```

<a id="sym-590022"></a>

## UPassthroughMaterialUpdateComponent::SetPassthroughDebugColor

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Public/PassthroughMaterialUpdateComponent.h, строка 38 · prototype

```
void UPassthroughMaterialUpdateComponent::SetPassthroughDebugColor(FLinearColor NewDebugColor)
```

[Разбор связанной реализации](symbols-0590.md#sym-590000)

Комментарий исходника

```
Update the passthrough debug color
```

<a id="sym-590023"></a>

## GetInputUV

Plugins/Runtime/AR/AppleAR/AppleARKit/Shaders/Private/ColorSpaceConversion.usf, строка 23 · function

```
float2 GetInputUV(float2 OutputUV)
```

AST · строки 23–45

```
25 Если (DeviceOrientation == 0)
28   Возвращает float2(OutputUV.y, 1.0 - OutputUV.x)
30 Иначе
30   Если (DeviceOrientation == 1)
33     Возвращает float2(1.0 - OutputUV.y, OutputUV.x)
35   Иначе
35     Если (DeviceOrientation == 2)
38       Возвращает float2(1.0 - OutputUV.x, 1.0 - OutputUV.y)
40     Иначе
43       Возвращает OutputUV
```

<a id="sym-590024"></a>

## dispatch_get_main_queue

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitCoachingOverlay.cpp, строка 25 · prototype

```
dispatch_sync (,^{ CoachingOverlay = ; CoachingOverlay.translatesAutoresizingMaskIntoConstraints = false; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-590025"></a>

## dispatch_get_main_queue

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitCoachingOverlay.cpp, строка 46 · prototype

```
dispatch_async (,^{ [CoachingOverlayCopy removeFromSuperview]; [CoachingOverlayCopy release]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-590026"></a>

## dispatch_get_main_queue

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitCoachingOverlay.cpp, строка 70 · prototype

```
dispatch_async (,^{ [RootView addSubview: CoachingOverlay]; [CoachingOverlay.centerXAnchor constraintEqualToAnchor: RootView.centerXAnchor].active = YES; [CoachingOverlay.centerYAnchor constraintEqualToAnchor: RootView.centerYAnchor].active = YES; [CoachingOverlay.widthAnchor constraintEqualToAnchor: RootView.widthAnchor].active = YES; [CoachingOverlay.heightAnchor constraintEqualToAnchor: RootView.heightAnchor].active = YES; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-590027"></a>

## GetErrorString

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 28 · function

```
FString GetErrorString(NSError * Error)
```

AST · строки 28–36

```
30 Объявляет — FString ErrorString;
31 Если (Error)
33   Записывает в ErrorString значение Error.localizedDescription
35 Возвращает MoveTemp(ErrorString)
```

<a id="sym-590028"></a>

## FAppleARKitConversion::ToGeoTrackingState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 40 · function

```
EARGeoTrackingState FAppleARKitConversion::ToGeoTrackingState(ARGeoTrackingState InState)
```

AST · строки 40–56

```
42 Объявляет — static const TMap<int32, EARGeoTrackingState> Mapping = { { (int32)ARGeoTrackingStateInitializing, EARGeoTrackingState::Initializing }, { (int32)ARGeoTrackingStateLocalized, EARGeoTrackingState::Localized }, { (int32)ARGeoTrackingStateLocalizing, EARGeoTrackingState::Localizing }, { (int32)ARGeoTrackingStateNotAvailable, EARGeoTrackingState::NotAvailable }, };
50 Если (auto Record = Mapping.Find((int32)InState))
52   Возвращает *Record
55 Возвращает EARGeoTrackingState::NotAvailable
```

<a id="sym-590029"></a>

## FAppleARKitConversion::ToGeoTrackingStateReason

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 58 · function

```
EARGeoTrackingStateReason FAppleARKitConversion::ToGeoTrackingStateReason(ARGeoTrackingStateReason InReason)
```

AST · строки 58–79

```
60 Объявляет — static const TMap<int32, EARGeoTrackingStateReason> Mapping = { { (int32)ARGeoTrackingStateReasonNone, EARGeoTrackingStateReason::None }, { (int32)ARGeoTrackingStateReasonNotAvailableAtLocation, EARGeoTrackingStateReason::NotAvailableAtLocation }, { (int32)ARGeoTrackingStateReasonNeedLocationPermissions, EARGeoTrackingStateReason::NeedLocationPermissions }, { (int32)ARGeoTrackingStateReasonDevicePointedTooLow, EARGeoTrackingStateReason::DevicePointedTooLow }, { (int32)ARGeoTrackingStateReasonWorldTrackingUnstable, EARGeoTrackingStateReason::WorldTrackingUnstable }, { (int32)ARGeoTrackingStateReasonWaitingForLocation, EARGeoTrackingStateReason::WaitingForLocation }, { (int32)ARGeoTrackingStateReasonGeoDataNotLoaded, EARGeoTrackingStateReason::GeoDataNotLoaded }, { (int32)ARGeoTrackingStateReasonVisualLocalizationFailed, EARGeoTrackingStateReason::VisualLocalizationFailed }, { (int32)ARGeoTrackingStateReasonWaitingForAvailabilityCheck, EARGeoTrackingStateReason::WaitingForAvailabilityCheck }, };
73 Если (auto Record = Mapping.Find((int32)InReason))
75   Возвращает *Record
78 Возвращает EARGeoTrackingStateReason::NotAvailableAtLocation
```

<a id="sym-590030"></a>

## FAppleARKitConversion::ToGeoTrackingAccuracy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 81 · function

```
EARGeoTrackingAccuracy FAppleARKitConversion::ToGeoTrackingAccuracy(ARGeoTrackingAccuracy InAccuracy)
```

AST · строки 81–97

```
83 Объявляет — static const TMap<int32, EARGeoTrackingAccuracy> Mapping = { { (int32)ARGeoTrackingAccuracyUndetermined, EARGeoTrackingAccuracy::Undetermined }, { (int32)ARGeoTrackingAccuracyLow, EARGeoTrackingAccuracy::Low }, { (int32)ARGeoTrackingAccuracyMedium, EARGeoTrackingAccuracy::Medium }, { (int32)ARGeoTrackingAccuracyHigh, EARGeoTrackingAccuracy::High }, };
91 Если (auto Record = Mapping.Find((int32)InAccuracy))
93   Возвращает *Record
96 Возвращает EARGeoTrackingAccuracy::Undetermined
```

<a id="sym-590031"></a>

## FAppleARKitConversion::ToAltitudeSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 99 · function

```
EARAltitudeSource FAppleARKitConversion::ToAltitudeSource(ARAltitudeSource InSource)
```

AST · строки 99–115

```
101 Объявляет — static const TMap<int32, EARAltitudeSource> Mapping = { { (int32)ARAltitudeSourcePrecise, EARAltitudeSource::Precise }, { (int32)ARAltitudeSourceCoarse, EARAltitudeSource::Coarse }, { (int32)ARAltitudeSourceUserDefined, EARAltitudeSource::UserDefined }, { (int32)ARAltitudeSourceUnknown, EARAltitudeSource::Unknown }, };
109 Если (auto Record = Mapping.Find((int32)InSource))
111   Возвращает *Record
114 Возвращает EARAltitudeSource::Unknown
```

<a id="sym-590032"></a>

## GetARSupportInterface

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 119 · function

```
FARSupportInterface * GetARSupportInterface()
```

AST · строки 119–126

```
121 Если (auto Implementation = IModularFeatures::Get().GetModularFeatureImplementation(FARSupportInterface::GetModularFeatureName(), 0))
123   Возвращает static_cast<FARSupportInterface*>(Implementation)
125 Возвращает nullptr
```

<a id="sym-590033"></a>

## GetCurrentFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 129 · function

```
ARFrame * GetCurrentFrame()
```

AST · строки 129–136

```
131 Если (auto ARSupport = GetARSupportInterface())
133   Возвращает static_cast<ARFrame*>(ARSupport->GetGameThreadARFrameRawPointer())
135 Возвращает nullptr
```

<a id="sym-590034"></a>

## GetCurrentSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 139 · function

```
ARSession * GetCurrentSession()
```

AST · строки 139–146

```
141 Если (auto ARSupport = GetARSupportInterface())
143   Возвращает static_cast<ARSession*>(ARSupport->GetARSessionRawPointer())
145 Возвращает nullptr
```

<a id="sym-590035"></a>

## UARKitGeoTrackingSupport::CheckGeoTrackingAvailability

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 149 · function

```
TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARKitGeoTrackingSupport::CheckGeoTrackingAvailability(FString & OutError)
```

AST с фрагментами · строки 149–180

```
151 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
152   Если (FAppleARKitAvailability::SupportsARKit40())
154     Если (ARGeoTrackingConfiguration.isSupported)
156       Объявляет — auto Task = MakeShared<FCheckGeoTrackingAvailabilityAsyncTask, ESPMode::ThreadSafe>();
157       Фрагмент с неоднозначным синтаксисом — [ARGeoTrackingConfiguration checkAvailabilityWithCompletionHandler: ^(BOOL isAvailable, NSError* Error)
159       Объявляет — const auto ErrorString = GetErrorString(Error);
160       Вызывает AsyncTask(ENamedThreads::GameThread, [isAvailable, ErrorString, Task] { if (ErrorString.Len()) { Task->FinishWithError(ErrorString); } else { Task->FinishWithAvailability(isAvailable); } })
171       Фрагмент с неоднозначным синтаксисом — ]
171       Операция — ;
173       Возвращает Task
178 Записывает в OutError значение TEXT("Geo tracking is not supported")
179 Возвращает nullptr
```

<a id="sym-590036"></a>

## UARKitGeoTrackingSupport::CheckGeoTrackingAvailability::__anon8b851d380102

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 161 · function

```
UARKitGeoTrackingSupport::CheckGeoTrackingAvailability::__anon8b851d380102
```

Лямбда AST · строки 161–170

```
160 Захват лямбды — [isAvailable, ErrorString, Task]
162 Если (ErrorString.Len())
164   Вызывает Task->FinishWithError(ErrorString)
166 Иначе
168   Вызывает Task->FinishWithAvailability(isAvailable)
```

<a id="sym-590037"></a>

## UARKitGeoTrackingSupport::CheckGeoTrackingAvailability

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 182 · function

```
TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARKitGeoTrackingSupport::CheckGeoTrackingAvailability(float Longitude,float Latitude,FString & OutError)
```

AST с фрагментами · строки 182–214

```
184 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
185   Если (FAppleARKitAvailability::SupportsARKit40())
187     Если (ARGeoTrackingConfiguration.isSupported)
189       Объявляет — auto Task = MakeShared<FCheckGeoTrackingAvailabilityAsyncTask, ESPMode::ThreadSafe>();
190       Фрагмент с неоднозначным синтаксисом — [ARGeoTrackingConfiguration checkAvailabilityAtCoordinate: CLLocationCoordinate2DMake(Latitude, Longitude) completionHandler: ^(BOOL isAvailable, NSError* Error) { const auto ErrorString = GetErrorString(Error); AsyncTask(ENamedThreads::GameThread, [isAvailable, ErrorString, Task] { if (ErrorString.Len()) { Task->FinishWithError(ErrorString); } else { Task->FinishWithAvailability(isAvailable); } }); }]
205       Операция — ;
207       Возвращает Task
212 Записывает в OutError значение TEXT("Geo tracking is not supported")
213 Возвращает nullptr
```

<a id="sym-590038"></a>

## UARKitGeoTrackingSupport::CheckGeoTrackingAvailability::__anon8b851d380202

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 195 · function

```
UARKitGeoTrackingSupport::CheckGeoTrackingAvailability::__anon8b851d380202
```

Лямбда AST · строки 195–204

```
194 Захват лямбды — [isAvailable, ErrorString, Task]
196 Если (ErrorString.Len())
198   Вызывает Task->FinishWithError(ErrorString)
200 Иначе
202   Вызывает Task->FinishWithAvailability(isAvailable)
```

<a id="sym-590039"></a>

## UARKitGeoTrackingSupport::GetGeoTrackingState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 216 · function

```
EARGeoTrackingState UARKitGeoTrackingSupport::GetGeoTrackingState() const
```

AST · строки 216–231

```
218 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
219   Если (FAppleARKitAvailability::SupportsARKit40())
221     Если (auto Frame = GetCurrentFrame())
223       Если (Frame.geoTrackingStatus)
225         Возвращает FAppleARKitConversion::ToGeoTrackingState(Frame.geoTrackingStatus.state)
230 Возвращает EARGeoTrackingState::NotAvailable
```

<a id="sym-590040"></a>

## UARKitGeoTrackingSupport::GetGeoTrackingStateReason

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 233 · function

```
EARGeoTrackingStateReason UARKitGeoTrackingSupport::GetGeoTrackingStateReason() const
```

AST · строки 233–248

```
235 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
236   Если (FAppleARKitAvailability::SupportsARKit40())
238     Если (auto Frame = GetCurrentFrame())
240       Если (Frame.geoTrackingStatus)
242         Возвращает FAppleARKitConversion::ToGeoTrackingStateReason(Frame.geoTrackingStatus.stateReason)
247 Возвращает EARGeoTrackingStateReason::NotAvailableAtLocation
```

<a id="sym-590041"></a>

## UARKitGeoTrackingSupport::GetGeoTrackingAccuracy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 250 · function

```
EARGeoTrackingAccuracy UARKitGeoTrackingSupport::GetGeoTrackingAccuracy() const
```

AST · строки 250–265

```
252 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
253   Если (FAppleARKitAvailability::SupportsARKit40())
255     Если (auto Frame = GetCurrentFrame())
257       Если (Frame.geoTrackingStatus)
259         Возвращает FAppleARKitConversion::ToGeoTrackingAccuracy(Frame.geoTrackingStatus.accuracy)
264 Возвращает EARGeoTrackingAccuracy::Undetermined
```

<a id="sym-590042"></a>

## UARKitGeoTrackingSupport::AddGeoAnchorAtLocation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 267 · function

```
bool UARKitGeoTrackingSupport::AddGeoAnchorAtLocation(float Longitude,float Latitude,FString OptionalAnchorName)
```

AST с фрагментами · строки 267–297

```
269 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
270   Если (FAppleARKitAvailability::SupportsARKit40())
272     Если (GetGeoTrackingState() == EARGeoTrackingState::Localized || GIgnoreGeoTrackingState)
274       Если (auto Session = GetCurrentSession())
276         Объявляет — ARGeoAnchor* Anchor = nullptr;
277         Если (OptionalAnchorName.Len())
279           Обновляет Anchor операцией = [[ARGeoAnchor alloc] initWithName: с OptionalAnchorName.GetNSString()
280           Операция — coordinate: CLLocationCoordinate2DMake(Latitude, Longitude)];
282         Иначе
284           Обновляет Anchor операцией = [[ARGeoAnchor alloc] initWithCoordinate: с CLLocationCoordinate2DMake(Latitude, Longitude)
286         Фрагмент с неоднозначным синтаксисом — [Session addAnchor: Anchor]
286         Операция — ;
287         Возвращает true
290     Иначе
292       Вызывает UE_LOGF(LogAppleARKit, Warning, "Geo Anchor can only be added when the Geo tracking state is Localized!")
296 Возвращает false
```

<a id="sym-590043"></a>

## UARKitGeoTrackingSupport::AddGeoAnchorAtLocationWithAltitude

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 299 · function

```
bool UARKitGeoTrackingSupport::AddGeoAnchorAtLocationWithAltitude(float Longitude,float Latitude,float AltitudeMeters,FString OptionalAnchorName)
```

AST с фрагментами · строки 299–331

```
301 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
302   Если (FAppleARKitAvailability::SupportsARKit40())
304     Если (GetGeoTrackingState() == EARGeoTrackingState::Localized || GIgnoreGeoTrackingState)
306       Если (auto Session = GetCurrentSession())
308         Объявляет — ARGeoAnchor* Anchor = nullptr;
309         Если (OptionalAnchorName.Len())
311           Обновляет Anchor операцией = [[ARGeoAnchor alloc] initWithName: с OptionalAnchorName.GetNSString()
312           Операция — coordinate: CLLocationCoordinate2DMake(Latitude, Longitude)
313           Операция — altitude: AltitudeMeters];
315         Иначе
317           Обновляет Anchor операцией = [[ARGeoAnchor alloc] initWithCoordinate: с CLLocationCoordinate2DMake(Latitude, Longitude)
318           Операция — altitude: AltitudeMeters];
320         Фрагмент с неоднозначным синтаксисом — [Session addAnchor: Anchor]
320         Операция — ;
321         Возвращает true
324     Иначе
326       Вызывает UE_LOGF(LogAppleARKit, Warning, "Geo Anchor can only be added when the Geo tracking state is Localized!")
330 Возвращает false
```

<a id="sym-590044"></a>

## UARKitGeoTrackingSupport::GetGeoLocationAtWorldPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 333 · function

```
TSharedPtr<FGetGeoLocationAsyncTask,ESPMode::ThreadSafe> UARKitGeoTrackingSupport::GetGeoLocationAtWorldPosition(const FVector & WorldPosition,FString & OutError)
```

AST с фрагментами · строки 333–396

```
335 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
336   Если (FAppleARKitAvailability::SupportsARKit40())
338     Если (ARGeoTrackingConfiguration.isSupported)
340       Если (GetGeoTrackingState() == EARGeoTrackingState::Localized || GIgnoreGeoTrackingState)
342         Объявляет — auto ARSupport = GetARSupportInterface();
343         Объявляет — auto Session = GetCurrentSession();
345         Если (ARSupport && Session)
347           Объявляет — const auto& AlignmentTransform = ARSupport->GetAlignmentTransform();
348           Объявляет — auto TrackingToWorldTransform = FTransform::Identity;
349           Если (auto TrackingSystem = ARSupport->GetXRTrackingSystem())
351             Записывает в TrackingToWorldTransform значение TrackingSystem->GetTrackingToWorldTransform()
353           Объявляет — const auto LocalToWorldTransform = AlignmentTransform * TrackingToWorldTransform;
354           Объявляет — const auto LocalPosition = LocalToWorldTransform.InverseTransformPosition(WorldPosition);
355           Объявляет — const auto ARKitPosition = FAppleARKitConversion::ToARKitVector(LocalPosition);
357           Объявляет — auto Task = MakeShared<FGetGeoLocationAsyncTask, ESPMode::ThreadSafe>();
359           Фрагмент с неоднозначным синтаксисом — [Session getGeoLocationForPoint: ARKitPosition completionHandler: ^(CLLocationCoordinate2D Coordinate, CLLocationDistance Altitude, NSError* Error)
362           Объявляет — const auto ErrorString = GetErrorString(Error);
363           Вызывает AsyncTask(ENamedThreads::GameThread, [Coordinate, Altitude, ErrorString, Task] { if (ErrorString.Len()) { Task->FinishWithError(ErrorString); } else { Task->FinishWithGeoLocation(Coordinate.longitude, Coordinate.latitude, Altitude); } })
374           Фрагмент с неоднозначным синтаксисом — ]
374           Операция — ;
376           Возвращает Task
378         Иначе
380           Записывает в OutError значение TEXT("Failed to get AR session")
383       Иначе
385         Записывает в OutError значение TEXT("Geo tracking state is not localized")
391 Если (!OutError.Len())
393   Записывает в OutError значение TEXT("Geo tracking is not supported")
395 Возвращает nullptr
```

<a id="sym-590045"></a>

## UARKitGeoTrackingSupport::GetGeoLocationAtWorldPosition::__anon8b851d380302

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.cpp, строка 364 · function

```
UARKitGeoTrackingSupport::GetGeoLocationAtWorldPosition::__anon8b851d380302
```

Лямбда AST · строки 364–373

```
363 Захват лямбды — [Coordinate, Altitude, ErrorString, Task]
365 Если (ErrorString.Len())
367   Вызывает Task->FinishWithError(ErrorString)
369 Иначе
371   Вызывает Task->FinishWithGeoLocation(Coordinate.longitude, Coordinate.latitude, Altitude)
```

<a id="sym-590046"></a>

## UARKitGeoTrackingSupport::CheckGeoTrackingAvailability

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 16 · prototype

```
TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARKitGeoTrackingSupport::CheckGeoTrackingAvailability(FString & OutError)
```

[Разбор связанной реализации](symbols-0591.md#sym-590035)

<a id="sym-590047"></a>

## UARKitGeoTrackingSupport::CheckGeoTrackingAvailability

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 17 · prototype

```
TSharedPtr<FCheckGeoTrackingAvailabilityAsyncTask,ESPMode::ThreadSafe> UARKitGeoTrackingSupport::CheckGeoTrackingAvailability(float Longitude,float Latitude,FString & OutError)
```

[Разбор связанной реализации](symbols-0591.md#sym-590037)

<a id="sym-590048"></a>

## UARKitGeoTrackingSupport::GetGeoLocationAtWorldPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 18 · prototype

```
TSharedPtr<FGetGeoLocationAsyncTask,ESPMode::ThreadSafe> UARKitGeoTrackingSupport::GetGeoLocationAtWorldPosition(const FVector & WorldPosition,FString & OutError)
```

[Разбор связанной реализации](symbols-0591.md#sym-590044)

<a id="sym-590049"></a>

## UARKitGeoTrackingSupport::GetGeoTrackingState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 20 · prototype

```
EARGeoTrackingState UARKitGeoTrackingSupport::GetGeoTrackingState() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590039)

<a id="sym-590050"></a>

## UARKitGeoTrackingSupport::GetGeoTrackingStateReason

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 21 · prototype

```
EARGeoTrackingStateReason UARKitGeoTrackingSupport::GetGeoTrackingStateReason() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590040)

<a id="sym-590051"></a>

## UARKitGeoTrackingSupport::GetGeoTrackingAccuracy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 22 · prototype

```
EARGeoTrackingAccuracy UARKitGeoTrackingSupport::GetGeoTrackingAccuracy() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590041)

<a id="sym-590052"></a>

## UARKitGeoTrackingSupport::AddGeoAnchorAtLocation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 24 · prototype

```
bool UARKitGeoTrackingSupport::AddGeoAnchorAtLocation(float Longitude,float Latitude,FString OptionalAnchorName)
```

[Разбор связанной реализации](symbols-0591.md#sym-590042)

<a id="sym-590053"></a>

## UARKitGeoTrackingSupport::AddGeoAnchorAtLocationWithAltitude

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitGeoTrackingSupport.h, строка 25 · prototype

```
bool UARKitGeoTrackingSupport::AddGeoAnchorAtLocationWithAltitude(float Longitude,float Latitude,float AltitudeMeters,FString OptionalAnchorName)
```

[Разбор связанной реализации](symbols-0591.md#sym-590043)

<a id="sym-590054"></a>

## UARKitMeshGeometry::GetObjectClassificationAtLocation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitTrackables.cpp, строка 10 · function

```
bool UARKitMeshGeometry::GetObjectClassificationAtLocation(const FVector & InWorldLocation,EARObjectClassification & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff)
```

AST · строки 10–32

```
12 Ветка препроцессора — #if SUPPORTS_ARKIT_3_5
13   Если (auto ARKitSystem = FAppleARKitModule::GetARKitSystem())
15     Объявляет — FGuid MyGuid;
16     Если (ARKitSystem->GetGuidForGeometry(this, MyGuid))
18       Если (auto MeshData = FARKitMeshData::GetMeshData(MyGuid))
20         Объявляет — uint8 Classification = 0;
21         Если (MeshData->GetClassificationAtLocation(InWorldLocation, GetLocalToWorldTransform(), Classification, OutClassificationLocation, MaxLocationDiff))
23           Записывает в OutClassification значение FAppleARKitConversion::ToEARObjectClassification((ARMeshClassification)Classification)
24           Возвращает true
31 Возвращает false
```

<a id="sym-590055"></a>

## UARKitMeshGeometry::GetObjectClassificationAtLocation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ARKitTrackables.h, строка 16 · prototype

```
bool UARKitMeshGeometry::GetObjectClassificationAtLocation(const FVector & InWorldLocation,EARObjectClassification & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff=10.f)
```

[Разбор связанной реализации](symbols-0591.md#sym-590054)

<a id="sym-590056"></a>

## FAppleARKitCamera::FAppleARKitCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 17 · function

```
FAppleARKitCamera::FAppleARKitCamera(ARCamera * InARCamera)
```

AST · строки 17–78

```
20 Вызывает check( InARCamera )
23 Записывает в FocalLength.X значение InARCamera.intrinsics.columns[0][0]
24 Записывает в FocalLength.Y значение InARCamera.intrinsics.columns[1][1]
25 Записывает в PrincipalPoint.X значение InARCamera.intrinsics.columns[2][0]
26 Записывает в PrincipalPoint.Y значение InARCamera.intrinsics.columns[2][1]
27 Записывает в ImageResolution.X значение InARCamera.imageResolution.width
28 Записывает в ImageResolution.Y значение InARCamera.imageResolution.height
31 Выбор ветви — switch(InARCamera.trackingState)
33   Ветка default
34   Ветка ARTrackingStateNotAvailable
35     Записывает в TrackingQuality значение EARTrackingQuality::NotTracking
36     Выходит из ближайшего цикла или switch — break;
38   Ветка ARTrackingStateLimited
39     Записывает в TrackingQuality значение EARTrackingQuality::OrientationOnly
40     Выходит из ближайшего цикла или switch — break;
42   Ветка ARTrackingStateNormal
43     Записывает в TrackingQuality значение EARTrackingQuality::OrientationAndPosition
44     Выходит из ближайшего цикла или switch — break;
48 Выбор ветви — switch (InARCamera.trackingStateReason)
50   Ветка default
51   Ветка ARTrackingStateReasonNone
52     Записывает в TrackingQualityReason значение EARTrackingQualityReason::None
53     Выходит из ближайшего цикла или switch — break;
55   Ветка ARTrackingStateReasonInitializing
56     Записывает в TrackingQualityReason значение EARTrackingQualityReason::Initializing
57     Выходит из ближайшего цикла или switch — break;
59   Ветка ARTrackingStateReasonRelocalizing
60     Записывает в TrackingQualityReason значение EARTrackingQualityReason::Relocalizing
61     Выходит из ближайшего цикла или switch — break;
63   Ветка ARTrackingStateReasonExcessiveMotion
64     Записывает в TrackingQualityReason значение EARTrackingQualityReason::ExcessiveMotion
65     Выходит из ближайшего цикла или switch — break;
67   Ветка ARTrackingStateReasonInsufficientFeatures
68     Записывает в TrackingQualityReason значение EARTrackingQualityReason::InsufficientFeatures
69     Выходит из ближайшего цикла или switch — break;
74 Записывает в Transform значение FAppleARKitConversion::ToFTransform( InARCamera.transform )
75 Записывает в Translation значение Transform.GetTranslation()
76 Записывает в Orientation значение Transform.GetRotation()
```

<a id="sym-590057"></a>

## FAppleARKitCamera::GetAspectRatio

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 82 · function

```
float FAppleARKitCamera::GetAspectRatio() const
```

AST · строки 82–85

```
84 Возвращает ImageResolution.X / ImageResolution.Y
```

<a id="sym-590058"></a>

## FAppleARKitCamera::GetHorizontalFieldOfView

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 87 · function

```
float FAppleARKitCamera::GetHorizontalFieldOfView() const
```

AST · строки 87–92

```
89 Возвращает (FocalLength.X > 0.0f) ? FMath::RadiansToDegrees( 2.0f * FMath::Atan( ( ImageResolution.X / 2.0f ) / FocalLength.X ) ) : 0.0f
```

<a id="sym-590059"></a>

## FAppleARKitCamera::GetVerticalFieldOfView

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 94 · function

```
float FAppleARKitCamera::GetVerticalFieldOfView() const
```

AST · строки 94–99

```
96 Возвращает (FocalLength.Y > 0.0f) ? FMath::RadiansToDegrees( 2.0f * FMath::Atan( ( ImageResolution.Y / 2.0f ) / FocalLength.Y ) ) : 0.0f
```

<a id="sym-590060"></a>

## FAppleARKitCamera::GetHorizontalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 101 · function

```
float FAppleARKitCamera::GetHorizontalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode) const
```

AST · строки 101–108

```
104 Объявляет — FVector2D ViewportSize;
105 Вызывает GEngine->GameViewport->GetViewportSize( ViewportSize )
107 Возвращает GetHorizontalFieldOfViewForScreen( BackgroundFitMode, ViewportSize.X, ViewportSize.Y )
```

<a id="sym-590061"></a>

## FAppleARKitCamera::GetVerticalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 110 · function

```
float FAppleARKitCamera::GetVerticalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode) const
```

AST · строки 110–117

```
113 Объявляет — FVector2D ViewportSize;
114 Вызывает GEngine->GameViewport->GetViewportSize( ViewportSize )
116 Возвращает GetVerticalFieldOfViewForScreen( BackgroundFitMode, ViewportSize.X, ViewportSize.Y )
```

<a id="sym-590062"></a>

## FAppleARKitCamera::GetHorizontalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 119 · function

```
float FAppleARKitCamera::GetHorizontalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode,float ScreenWidth,float ScreenHeight) const
```

AST · строки 119–174

```
122 Если ( FocalLength.X <= 0.0f )
124   Возвращает 0.0f
128 Объявляет — float ScreenAspectRatio = ScreenWidth / ScreenHeight;
129 Объявляет — float CameraAspectRatio = GetAspectRatio();
130 Если (FMath::IsNearlyEqual(ScreenAspectRatio, CameraAspectRatio))
132   Возвращает GetHorizontalFieldOfView()
136 Выбор ветви — switch ( BackgroundFitMode )
139   Ветка EAppleARKitBackgroundFitMode::Fit
142     Возвращает GetHorizontalFieldOfView()
145   Ветка EAppleARKitBackgroundFitMode::Fill
148     Если ( ScreenAspectRatio > CameraAspectRatio )
152       Возвращает GetHorizontalFieldOfView()
155     Иначе
161       Объявляет — const float CroppedImageWidth = ImageResolution.Y * ScreenAspectRatio;
162       Возвращает FMath::RadiansToDegrees( 2.0f * FMath::Atan( ( CroppedImageWidth / 2.0f ) / FocalLength.X ) )
166   Ветка EAppleARKitBackgroundFitMode::Stretch
168     Возвращает GetHorizontalFieldOfView()
173 Возвращает GetHorizontalFieldOfView()
```

<a id="sym-590063"></a>

## FAppleARKitCamera::GetVerticalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 176 · function

```
float FAppleARKitCamera::GetVerticalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode,float ScreenWidth,float ScreenHeight) const
```

AST · строки 176–230

```
179 Если ( FocalLength.Y <= 0.0f )
181   Возвращает 0.0f
185 Объявляет — float ScreenAspectRatio = ScreenWidth / ScreenHeight;
186 Объявляет — float CameraAspectRatio = 1.0f / GetAspectRatio();
187 Если (FMath::IsNearlyEqual(ScreenAspectRatio, CameraAspectRatio))
189   Возвращает GetVerticalFieldOfView()
193 Выбор ветви — switch ( BackgroundFitMode )
196   Ветка EAppleARKitBackgroundFitMode::Fit
198     Возвращает GetVerticalFieldOfView()
201   Ветка EAppleARKitBackgroundFitMode::Fill
204     Если ( ScreenAspectRatio > CameraAspectRatio )
208       Возвращает GetVerticalFieldOfView()
211     Иначе
217       Объявляет — const float CroppedImageWidth = ImageResolution.X * ScreenAspectRatio;
218       Возвращает FMath::RadiansToDegrees( 2.0f * FMath::Atan( ( CroppedImageWidth / 2.0f ) / FocalLength.Y ) )
222   Ветка EAppleARKitBackgroundFitMode::Stretch
224     Возвращает GetVerticalFieldOfView()
229 Возвращает GetVerticalFieldOfView()
```

<a id="sym-590064"></a>

## FAppleARKitCamera::GetViewProjectionMatrix

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 232 · function

```
void FAppleARKitCamera::GetViewProjectionMatrix(EDeviceScreenOrientation DeviceOrientation,FSceneViewProjectionData & InOutProjectionData) const
```

AST · строки 232–251

```
235 Объявляет — FVector2D ViewportSize;
236 Вызывает GEngine->GameViewport->GetViewportSize( ViewportSize )
238 Объявляет — float FOV = 0.0f;
239 Если (DeviceOrientation == EDeviceScreenOrientation::Portrait || DeviceOrientation == EDeviceScreenOrientation::PortraitUpsideDown)
242   Записывает в FOV значение GetVerticalFieldOfViewForScreen(EAppleARKitBackgroundFitMode::Fill)
244 Иначе
247   Записывает в FOV значение GetHorizontalFieldOfViewForScreen(EAppleARKitBackgroundFitMode::Fill)
250 Записывает в InOutProjectionData.ProjectionMatrix значение FReversedZPerspectiveMatrix(FMath::DegreesToRadians(FOV) * 0.5f, ViewportSize.X, ViewportSize.Y, 10.0f)
```

<a id="sym-590065"></a>

## FAppleARKitCamera::GetImageCoordinateForScreenPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.cpp, строка 254 · function

```
FVector2D FAppleARKitCamera::GetImageCoordinateForScreenPosition(FVector2D ScreenPosition,EAppleARKitBackgroundFitMode BackgroundFitMode,float ScreenWidth,float ScreenHeight) const
```

AST · строки 254–301

```
256 Объявляет — const bool bIsInPortraitMode = ScreenWidth < ScreenHeight;
259 Объявляет — float ScreenAspectRatio = ScreenWidth / ScreenHeight;
260 Объявляет — float CameraAspectRatio = bIsInPortraitMode ? 1.0f / GetAspectRatio() : GetAspectRatio();
261 Если (FMath::IsNearlyEqual(ScreenAspectRatio, CameraAspectRatio))
264   Возвращает FVector2D(ScreenPosition.X / ScreenWidth, ScreenPosition.Y / ScreenHeight)
268 Выбор ветви — switch ( BackgroundFitMode )
270   Ветка EAppleARKitBackgroundFitMode::Fill
273     Если ( ScreenAspectRatio > CameraAspectRatio )
279       Объявляет — float ImageOnScreenHeight = ScreenWidth / CameraAspectRatio;
280       Возвращает FVector2D( ScreenPosition.X / ScreenWidth, ( ( ImageOnScreenHeight - ScreenHeight ) / 2.0f + ScreenPosition.Y ) / ImageOnScreenHeight )
285     Иначе
291       Объявляет — float ImageOnScreenWidth = ScreenHeight * CameraAspectRatio;
292       Возвращает FVector2D( ( ( ImageOnScreenWidth - ScreenWidth ) / 2.0f + ScreenPosition.X ) / ImageOnScreenWidth, ScreenPosition.Y / ScreenHeight )
300 Возвращает FVector2D( ScreenPosition.X / ScreenWidth, ScreenPosition.Y / ScreenHeight )
```

<a id="sym-590066"></a>

## FAppleARKitCamera::FAppleARKitCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 45 · function

```
FAppleARKitCamera::FAppleARKitCamera()
```

AST · строки 45–53

```
46 Инициализирует — : TrackingQuality(EARTrackingQuality::NotTracking) , TrackingQualityReason(EARTrackingQualityReason::None) , Orientation(ForceInit) , Translation(ForceInitToZero) , ImageResolution(ForceInitToZero) , FocalLength(ForceInitToZero) , PrincipalPoint(ForceInitToZero)
53 Пустое тело функции.
```

<a id="sym-590067"></a>

## FAppleARKitCamera::FAppleARKitCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 61 · prototype

```
FAppleARKitCamera::FAppleARKitCamera(ARCamera * InARCamera)
```

[Разбор связанной реализации](symbols-0591.md#sym-590056)

Комментарий исходника

```
This is a conversion copy-constructor that takes a raw ARCamera and fills this structs members
with the UE-ified versions of ARCamera's properties.
```

<a id="sym-590068"></a>

## FAppleARKitCamera::GetAspectRatio

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 110 · prototype

```
float FAppleARKitCamera::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590057)

Комментарий исходника

```
Returns the ImageResolution aspect ration (Width / Height)
```

<a id="sym-590069"></a>

## FAppleARKitCamera::GetHorizontalFieldOfView

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 113 · prototype

```
float FAppleARKitCamera::GetHorizontalFieldOfView() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590058)

Комментарий исходника

```
Returns the horizonal FOV of the camera on this frame in degrees.
```

<a id="sym-590070"></a>

## FAppleARKitCamera::GetVerticalFieldOfView

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 116 · prototype

```
float FAppleARKitCamera::GetVerticalFieldOfView() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590059)

Комментарий исходника

```
Returns the vertical FOV of the camera on this frame in degrees.
```

<a id="sym-590071"></a>

## FAppleARKitCamera::GetHorizontalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 119 · prototype

```
float FAppleARKitCamera::GetHorizontalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590060)

Комментарий исходника

```
Returns the effective horizontal field of view for the screen dimensions and fit mode in those dimensions
```

<a id="sym-590072"></a>

## FAppleARKitCamera::GetVerticalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 122 · prototype

```
float FAppleARKitCamera::GetVerticalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590061)

Комментарий исходника

```
Returns the effective horizontal field of view for the screen when a device is in portrait mode
```

<a id="sym-590073"></a>

## FAppleARKitCamera::GetHorizontalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 125 · prototype

```
float FAppleARKitCamera::GetHorizontalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode,float ScreenWidth,float ScreenHeight) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590062)

Комментарий исходника

```
Returns the effective horizontal field of view for the screen dimensions and fit mode in those dimensions
```

<a id="sym-590074"></a>

## FAppleARKitCamera::GetVerticalFieldOfViewForScreen

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 128 · prototype

```
float FAppleARKitCamera::GetVerticalFieldOfViewForScreen(EAppleARKitBackgroundFitMode BackgroundFitMode,float ScreenWidth,float ScreenHeight) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590063)

Комментарий исходника

```
Returns the effective vertical field of view for the screen dimensions and fit mode in those dimensions
```

<a id="sym-590075"></a>

## FAppleARKitCamera::GetViewProjectionMatrix

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 131 · prototype

```
void FAppleARKitCamera::GetViewProjectionMatrix(EDeviceScreenOrientation DeviceOrientation,FSceneViewProjectionData & InOutProjectionData) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590064)

Комментарий исходника

```
Returns the Projection Matrix we need to render our virtual content with.
```

<a id="sym-590076"></a>

## FAppleARKitCamera::GetImageCoordinateForScreenPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 136 · function

```
FVector2D FAppleARKitCamera::GetImageCoordinateForScreenPosition(FVector2D ScreenPosition,EAppleARKitBackgroundFitMode BackgroundFitMode) const
```

AST · строки 136–143

```
139 Объявляет — FVector2D ViewportSize;
140 Вызывает GEngine->GameViewport->GetViewportSize( ViewportSize )
142 Возвращает GetImageCoordinateForScreenPosition( ScreenPosition, BackgroundFitMode, ViewportSize.X, ViewportSize.Y )
```

<a id="sym-590077"></a>

## FAppleARKitCamera::GetImageCoordinateForScreenPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitCamera.h, строка 146 · prototype

```
FVector2D FAppleARKitCamera::GetImageCoordinateForScreenPosition(FVector2D ScreenPosition,EAppleARKitBackgroundFitMode BackgroundFitMode,float ScreenWidth,float ScreenHeight) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590065)

Комментарий исходника

```
For the given screen position, returns the normalised capture image coordinates accounting for the fit mode of the image on screen
```

<a id="sym-590078"></a>

## GetEnumValueAsString

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 14 · function

```
FString GetEnumValueAsString(const TCHAR * PathName,TEnum Value)
```

AST · строки 14–22

```
16 Если (const UEnum* EnumClass = FindObject<UEnum>(nullptr, PathName, EFindObjectFlags::ExactClass))
18   Возвращает EnumClass->GetNameByValue((int64)Value).ToString()
21 Возвращает FString("Invalid")
```

<a id="sym-590079"></a>

## GetFaceARSupport

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 24 · function

```
IAppleARKitFaceSupport * GetFaceARSupport()
```

AST · строки 24–28

```
26 Объявляет — auto Implementation = static_cast<IAppleARKitFaceSupport*>(IModularFeatures::Get().GetModularFeatureImplementation(IAppleARKitFaceSupport::GetModularFeatureName(), 0));
27 Возвращает Implementation
```

<a id="sym-590080"></a>

## FAppleARKitConversion::ToARWorldAlignment

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 31 · function

```
ARWorldAlignment FAppleARKitConversion::ToARWorldAlignment(const EARWorldAlignment & InWorldAlignment)
```

AST · строки 31–44

```
33 Выбор ветви — switch ( InWorldAlignment )
35   Ветка EARWorldAlignment::Gravity
36     Возвращает ARWorldAlignmentGravity
38   Ветка EARWorldAlignment::GravityAndHeading
39     Возвращает ARWorldAlignmentGravityAndHeading
41   Ветка EARWorldAlignment::Camera
42     Возвращает ARWorldAlignmentCamera
43 Операция — ;
```

<a id="sym-590081"></a>

## GetAspectRatio

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 50 · function

```
float GetAspectRatio(float Width,float Height)
```

AST · строки 50–60

```
52 Если (Width > Height)
54   Возвращает Width / Height
56 Иначе
58   Возвращает Height / Width
```

<a id="sym-590082"></a>

## FAppleARKitConversion::ToARVideoFormat

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 62 · function

```
ARVideoFormat * FAppleARKitConversion::ToARVideoFormat(const FARVideoFormat & DesiredFormat,NSArray<ARVideoFormat * > * Formats,bool bUseOptimalFormat)
```

AST с фрагментами · строки 62–112

```
64 Если (Formats != nullptr)
66   Фрагмент с неоднозначным синтаксисом — for (ARVideoFormat* Format in Formats) { if (Format != nullptr && DesiredFormat.FPS == Format.framesPerSecond && DesiredFormat.Width == Format.imageResolution.width && DesiredFormat.Height == Format.imageResolution.height) { return Format; } } if (bUseOptimalFormat) { auto View = [IOSAppDelegate GetDelegate].IOSView; auto Frame = [View frame]; const auto FrameAspectRatio = GetAspectRatio(Frame.size.width, Frame.size.height); ARVideoFormat* BestFormat = nullptr; float BestAspectRatioDiff = FLT_MAX; float BestImageWidth = -1.f; for (ARVideoFormat* Format in Formats) { if (!Format) { continue; } // This is the diff between the format aspect ratio and the desired aspect ratio const auto AspectRatioDiff = FMath::Abs(GetAspectRatio(Format.imageResolution.width, Format.imageResolution.height) - FrameAspectRatio); if ((AspectRatioDiff < BestAspectRatioDiff) || // Pick the format if it matches the desired one better (AspectRatioDiff == BestAspectRatioDiff && Format.imageResolution.width > BestImageWidth)) // Or if it provides better image quality { BestAspectRatioDiff = AspectRatioDiff; BestFormat = Format; BestImageWidth = Format.imageResolution.width; } } if (BestFormat) { UE_LOGF(LogAppleARKit, Log, "Selected optimal video format (%.0f x %.0f) to match screen size (%.0f x %.0f)", BestFormat.imageResolution.width, BestFormat.imageResolution.height, Frame.size.width, Frame.size.height); return BestFormat; } } } return nullptr;
```

<a id="sym-590083"></a>

## FAppleARKitConversion::FromARVideoFormat

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 114 · function

```
FARVideoFormat FAppleARKitConversion::FromARVideoFormat(ARVideoFormat * Format)
```

AST · строки 114–124

```
116 Объявляет — FARVideoFormat ConvertedFormat;
117 Если (Format != nullptr)
119   Записывает в ConvertedFormat.FPS значение Format.framesPerSecond
120   Записывает в ConvertedFormat.Width значение Format.imageResolution.width
121   Записывает в ConvertedFormat.Height значение Format.imageResolution.height
123 Возвращает ConvertedFormat
```

<a id="sym-590084"></a>

## FAppleARKitConversion::FromARVideoFormatArray

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 126 · function

```
TArray<FARVideoFormat> FAppleARKitConversion::FromARVideoFormatArray(NSArray<ARVideoFormat * > * Formats)
```

AST с фрагментами · строки 126–140

```
128 Объявляет — TArray<FARVideoFormat> ConvertedArray;
129 Если (Formats != nullptr)
131   Фрагмент с неоднозначным синтаксисом — for (ARVideoFormat* Format in Formats) { if (Format != nullptr) { ConvertedArray.Add(FromARVideoFormat(Format)); } }
139 Возвращает ConvertedArray
```

<a id="sym-590085"></a>

## FAppleARKitConversion::InitImageDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 142 · function

```
NSSet * FAppleARKitConversion::InitImageDetection(UARSessionConfig * SessionConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages)
```

AST с фрагментами · строки 142–189

```
144 Объявляет — const TArray<UARCandidateImage*>& ConfigCandidateImages = SessionConfig->GetCandidateImageList();
145 Если (!ConfigCandidateImages.Num())
147   Возвращает nullptr
150 Объявляет — NSMutableSet* ConvertedImageSet = [[NSMutableSet new] autorelease];
151 Перебор — for (UARCandidateImage* Candidate : ConfigCandidateImages)
153   Если (Candidate != nullptr && Candidate->GetCandidateTexture() != nullptr)
156     Если (Candidate->GetPhysicalWidth() <= 0.f || Candidate->GetPhysicalHeight() <= 0.f)
158       Вызывает UE_LOGF(LogAppleARKit, Error, "Unable to process candidate image (%ls - %ls) due to an invalid physical size (%f,%f)", *Candidate->GetFriendlyName(), *Candidate->GetName(), Candidate->GetPhysicalWidth(), Candidate->GetPhysicalHeight())
160       Переходит к следующей итерации — continue;
164     Вызывает CandidateImages.Add(Candidate->GetFriendlyName(), Candidate)
166     Объявляет — CGImageRef ConvertedImage = nullptr;
168     Объявляет — CGImageRef* FoundImage = ConvertedCandidateImages.Find(Candidate->GetFriendlyName());
169     Если (FoundImage != nullptr)
171       Записывает в ConvertedImage значение *FoundImage
173     Иначе
175       Записывает в ConvertedImage значение IAppleImageUtilsPlugin::Get().UTexture2DToCGImage(Candidate->GetCandidateTexture())
177       Вызывает ConvertedCandidateImages.Add(Candidate->GetFriendlyName(), ConvertedImage)
179     Если (ConvertedImage != nullptr)
181       Объявляет — float ImageWidth = (float)Candidate->GetPhysicalWidth() / 100.f;
182       Объявляет — ARReferenceImage* ReferenceImage = [[[ARReferenceImage alloc] initWithCGImage: ConvertedImage orientation: kCGImagePropertyOrientationUp physicalWidth: ImageWidth] autorelease];
183       Записывает в ReferenceImage.name значение Candidate->GetFriendlyName().GetNSString()
184       Фрагмент с неоднозначным синтаксисом — [ConvertedImageSet addObject: ReferenceImage]
184       Операция — ;
188 Возвращает ConvertedImageSet
```

<a id="sym-590086"></a>

## FAppleARKitConversion::InitImageDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 193 · function

```
void FAppleARKitConversion::InitImageDetection(UARSessionConfig * SessionConfig,ARImageTrackingConfiguration * ImageConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages)
```

AST · строки 193–197

```
195 Записывает в ImageConfig.trackingImages значение InitImageDetection(SessionConfig, CandidateImages, ConvertedCandidateImages)
196 Записывает в ImageConfig.maximumNumberOfTrackedImages значение SessionConfig->GetMaxNumSimultaneousImagesTracked()
```

<a id="sym-590087"></a>

## FAppleARKitConversion::ToAREnvironmentTexturing

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 199 · function

```
AREnvironmentTexturing FAppleARKitConversion::ToAREnvironmentTexturing(EAREnvironmentCaptureProbeType CaptureType)
```

AST · строки 199–213

```
201 Выбор ветви — switch (CaptureType)
203   Ветка EAREnvironmentCaptureProbeType::Manual
205     Возвращает AREnvironmentTexturingManual
207   Ветка EAREnvironmentCaptureProbeType::Automatic
209     Возвращает AREnvironmentTexturingAutomatic
212 Возвращает AREnvironmentTexturingNone
```

<a id="sym-590088"></a>

## FAppleARKitConversion::ToARWorldMap

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 215 · function

```
ARWorldMap * FAppleARKitConversion::ToARWorldMap(const TArray<uint8> & WorldMapData,TOptional<FTransform> & InAlignmentTransform)
```

AST с фрагментами · строки 215–263

```
217 Объявляет — uint8* Buffer = (uint8*)WorldMapData.GetData();
218 Объявляет — FARWorldSaveHeader InHeader(Buffer);
221 Если (InHeader.Magic != AR_SAVE_WORLD_KEY || InHeader.Version > (uint8)EARSaveWorldVersions::Latest)
223   Вызывает UE_LOGF(LogAppleARKit, Log, "Failed to load the world map data from the session object due to incompatible versions: magic (0x%x), ver(%d)", InHeader.Magic, (uint32)InHeader.Version)
224   Возвращает nullptr
227 Объявляет — uint32 HeaderAndAlignmentSize = 0;
228 Объявляет — auto AlignmentTransform = FTransform::Identity;
230 Если (InHeader.Version >= (uint8)EARSaveWorldVersions::Latest)
232   Записывает в AlignmentTransform значение *(FTransform*)(Buffer + AR_SAVE_WORLD_HEADER_SIZE)
233   Записывает в HeaderAndAlignmentSize значение AR_SAVE_WORLD_HEADER_SIZE + sizeof(FTransform)
235 Иначе
237   Записывает в HeaderAndAlignmentSize значение AR_SAVE_WORLD_HEADER_SIZE
241 Объявляет — uint8* CompressedData = Buffer + HeaderAndAlignmentSize;
242 Объявляет — uint32 CompressedSize = WorldMapData.Num() - HeaderAndAlignmentSize;
243 Объявляет — uint32 UncompressedSize = InHeader.UncompressedSize;
244 Объявляет — TArray<uint8> UncompressedData;
245 Вызывает UncompressedData.AddUninitialized(UncompressedSize)
246 Если (!FCompression::UncompressMemory(NAME_Zlib, UncompressedData.GetData(), UncompressedSize, CompressedData, CompressedSize))
248   Вызывает UE_LOGF(LogAppleARKit, Log, "Failed to load the world map data from the session object due to a decompression error")
249   Возвращает nullptr
253 Объявляет — NSData* WorldNSData = [NSData dataWithBytesNoCopy: UncompressedData.GetData() length: UncompressedData.Num()
253 Операция — freeWhenDone: NO];
254 Объявляет — NSError* ErrorObj = nullptr;
255 Объявляет — ARWorldMap* WorldMap = [NSKeyedUnarchiver unarchivedObjectOfClass: ARWorldMap.class fromData: WorldNSData error: &ErrorObj];
256 Если (ErrorObj != nullptr)
258   Объявляет — FString Error = [ErrorObj localizedDescription]; UE_LOGF(LogAppleARKit, Log, "Failed to load the world map data from the session object with error string (%ls)", *Error);
261 Записывает в InAlignmentTransform значение AlignmentTransform
262 Возвращает WorldMap
```

<a id="sym-590089"></a>

## FAppleARKitConversion::ToARReferenceObjectSet

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 265 · function

```
NSSet * FAppleARKitConversion::ToARReferenceObjectSet(const TArray<UARCandidateObject * > & CandidateObjects,TMap<FString,UARCandidateObject * > & CandidateObjectMap)
```

AST с фрагментами · строки 265–301

```
267 Вызывает CandidateObjectMap.Empty()
269 Если (CandidateObjects.Num() == 0)
271   Возвращает nullptr
274 Объявляет — NSMutableSet* ConvertedObjectSet = [[NSMutableSet new] autorelease];
275 Перебор — for (UARCandidateObject* Candidate : CandidateObjects)
277   Если (Candidate != nullptr && Candidate->GetCandidateObjectData().Num() > 0)
279     Объявляет — NSData* CandidateData = [NSData dataWithBytesNoCopy: (uint8*)Candidate->GetCandidateObjectData().GetData()
279     Операция — length: Candidate->GetCandidateObjectData().Num()
279     Операция — freeWhenDone: NO];
280     Объявляет — NSError* ErrorObj = nullptr;
281     Объявляет — ARReferenceObject* RefObject = [NSKeyedUnarchiver unarchivedObjectOfClass: ARReferenceObject.class fromData: CandidateData error: &ErrorObj];
282     Если (RefObject != nullptr)
286       Вызывает CandidateObjectMap.Add(Candidate->GetFriendlyName(), Candidate)
287       Записывает в RefObject.name значение Candidate->GetFriendlyName().GetNSString()
288       Фрагмент с неоднозначным синтаксисом — [ConvertedObjectSet addObject: RefObject]
288       Операция — ;
290     Иначе
292       Вызывает UE_LOGF(LogAppleARKit, Log, "Failed to convert to ARReferenceObject (%ls)", *Candidate->GetFriendlyName())
295   Иначе
297     Вызывает UE_LOGF(LogAppleARKit, Log, "Missing candidate object data for ARCandidateObject (%ls)", Candidate != nullptr ? *Candidate->GetFriendlyName() : TEXT("null"))
300 Возвращает ConvertedObjectSet
```

<a id="sym-590090"></a>

## FAppleARKitConversion::GetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 305 · function

```
NSArray<ARVideoFormat * > * FAppleARKitConversion::GetSupportedVideoFormats(EARSessionType SessionType)
```

AST · строки 305–351

```
307 Если (FAppleARKitAvailability::SupportsARKit15())
309   Выбор ветви — switch (SessionType)
311     Ветка EARSessionType::Orientation
312       Возвращает AROrientationTrackingConfiguration.supportedVideoFormats
314     Ветка EARSessionType::World
315       Возвращает ARWorldTrackingConfiguration.supportedVideoFormats
317     Ветка EARSessionType::Face
318       Если (auto Implementation = GetFaceARSupport())
320         Возвращает Implementation->GetSupportedVideoFormats()
322       Выходит из ближайшего цикла или switch — break;
324     Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
325       Ветка EARSessionType::Image
326         Если (FAppleARKitAvailability::SupportsARKit20())
328           Возвращает ARImageTrackingConfiguration.supportedVideoFormats
330         Выходит из ближайшего цикла или switch — break;
332       Ветка EARSessionType::ObjectScanning
333         Если (FAppleARKitAvailability::SupportsARKit20())
335           Возвращает ARObjectScanningConfiguration.supportedVideoFormats
337         Выходит из ближайшего цикла или switch — break;
340     Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
341       Ветка EARSessionType::PoseTracking
342         Если (FAppleARKitAvailability::SupportsARKit30())
344           Возвращает ARBodyTrackingConfiguration.supportedVideoFormats
346         Выходит из ближайшего цикла или switch — break;
350 Возвращает nullptr
```

<a id="sym-590091"></a>

## ConfigureAutoFocus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 355 · function

```
void ConfigureAutoFocus(UARSessionConfig * SessionConfig,T * ARConfig)
```

AST · строки 355–363

```
357 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
358   Если (FAppleARKitAvailability::SupportsARKit15())
360     Записывает в ARConfig.autoFocusEnabled значение SessionConfig->ShouldEnableAutoFocus()
```

<a id="sym-590092"></a>

## ConfigurePlaneDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 366 · function

```
void ConfigurePlaneDetection(UARSessionConfig * SessionConfig,T * ARConfig)
```

AST · строки 366–382

```
368 Записывает в ARConfig.planeDetection значение ARPlaneDetectionNone
369 Если (EnumHasAnyFlags(EARPlaneDetectionMode::HorizontalPlaneDetection, SessionConfig->GetPlaneDetectionMode()))
371   Обновляет ARConfig.planeDetection операцией |= с ARPlaneDetectionHorizontal
373 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
374   Если (FAppleARKitAvailability::SupportsARKit15())
376     Если (EnumHasAnyFlags(EARPlaneDetectionMode::VerticalPlaneDetection, SessionConfig->GetPlaneDetectionMode()))
378       Обновляет ARConfig.planeDetection операцией |= с ARPlaneDetectionVertical
```

<a id="sym-590093"></a>

## ConfigureEnvironmentTexturing

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 385 · function

```
void ConfigureEnvironmentTexturing(UARSessionConfig * SessionConfig,T * ARConfig)
```

AST · строки 385–403

```
387 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
388   Если (FAppleARKitAvailability::SupportsARKit20())
390     Записывает в ARConfig.environmentTexturing значение FAppleARKitConversion::ToAREnvironmentTexturing(SessionConfig->GetEnvironmentCaptureProbeType())
394 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
395   Если (FAppleARKitAvailability::SupportsARKit30())
400     Записывает в ARConfig.wantsHDREnvironmentTextures значение NO
```

<a id="sym-590094"></a>

## ConfigureInitialWorldMap

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 406 · function

```
void ConfigureInitialWorldMap(UARSessionConfig * SessionConfig,T * ARConfig,TOptional<FTransform> & InitialAlignmentTransform)
```

AST с фрагментами · строки 406–420

```
408 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
409   Если (FAppleARKitAvailability::SupportsARKit20())
412     Если (SessionConfig->GetWorldMapData().Num() > 0)
414       Объявляет — ARWorldMap* WorldMap = FAppleARKitConversion::ToARWorldMap(SessionConfig->GetWorldMapData(), InitialAlignmentTransform);
415       Записывает в ARConfig.initialWorldMap значение WorldMap
416       Фрагмент с неоднозначным синтаксисом — [WorldMap release]
416       Операция — ;
```

<a id="sym-590095"></a>

## ConfigureObjectDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 423 · function

```
void ConfigureObjectDetection(UARSessionConfig * SessionConfig,T * ARConfig,TMap<FString,UARCandidateObject * > & CandidateObjects)
```

AST · строки 423–432

```
425 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
426   Если (FAppleARKitAvailability::SupportsARKit20())
429     Записывает в ARConfig.detectionObjects значение FAppleARKitConversion::ToARReferenceObjectSet(SessionConfig->GetCandidateObjectList(), CandidateObjects)
```

<a id="sym-590096"></a>

## ConfigureImageDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 435 · function

```
void ConfigureImageDetection(UARSessionConfig * SessionConfig,T * ARConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages)
```

AST · строки 435–457

```
437 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
438   Если (FAppleARKitAvailability::SupportsARKit15())
440     Записывает в ARConfig.detectionImages значение FAppleARKitConversion::InitImageDetection(SessionConfig, CandidateImages, ConvertedCandidateImages)
444 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
445   Если (FAppleARKitAvailability::SupportsARKit20())
447     Записывает в ARConfig.maximumNumberOfTrackedImages значение SessionConfig->GetMaxNumSimultaneousImagesTracked()
451 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
452   Если (FAppleARKitAvailability::SupportsARKit30())
454     Записывает в ARConfig.automaticImageScaleEstimationEnabled значение SessionConfig->bUseAutomaticImageScaleEstimation
```

<a id="sym-590097"></a>

## FAppleARKitConversion::ToARConfiguration

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 459 · function

```
ARConfiguration * FAppleARKitConversion::ToARConfiguration(UARSessionConfig * SessionConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages,TMap<FString,UARCandidateObject * > & CandidateObjects,TOptional<FTransform> & InitialAlignmentTransform)
```

AST с фрагментами · строки 459–611

```
461 Объявляет — EARSessionType SessionType = SessionConfig->GetSessionType();
462 Объявляет — ARConfiguration* SessionConfiguration = nullptr;
463 Выбор ветви — switch (SessionType)
465   Ветка EARSessionType::Orientation
467     Если (AROrientationTrackingConfiguration.isSupported == FALSE)
469       Возвращает nullptr
471     Объявляет — AROrientationTrackingConfiguration* OrientationTrackingConfiguration = [AROrientationTrackingConfiguration new]; ConfigureAutoFocus(SessionConfig, OrientationTrackingConfiguration);
473     Записывает в SessionConfiguration значение OrientationTrackingConfiguration
474     Выходит из ближайшего цикла или switch — break;
477   Ветка EARSessionType::World
479     Если (ARWorldTrackingConfiguration.isSupported == FALSE)
481       Возвращает nullptr
483     Объявляет — ARWorldTrackingConfiguration* WorldTrackingConfiguration = [ARWorldTrackingConfiguration new]; ConfigureAutoFocus(SessionConfig, WorldTrackingConfiguration);
485     Вызывает ConfigurePlaneDetection(SessionConfig, WorldTrackingConfiguration)
486     Вызывает ConfigureImageDetection(SessionConfig, WorldTrackingConfiguration, CandidateImages, ConvertedCandidateImages)
487     Вызывает ConfigureEnvironmentTexturing(SessionConfig, WorldTrackingConfiguration)
488     Вызывает ConfigureInitialWorldMap(SessionConfig, WorldTrackingConfiguration, InitialAlignmentTransform)
489     Вызывает ConfigureObjectDetection(SessionConfig, WorldTrackingConfiguration, CandidateObjects)
491     Ветка препроцессора — #if SUPPORTS_ARKIT_3_5
492       Если (FAppleARKitAvailability::SupportsARKit35())
495         Объявляет — const auto SceneReconstructionMethod = SessionConfig->GetSceneReconstructionMethod();
496         Если (SceneReconstructionMethod != EARSceneReconstruction::None)
498           Если (IsSceneReconstructionSupported(EARSessionType::World, SceneReconstructionMethod))
500             Объявляет — static const TMap<EARSceneReconstruction, ARSceneReconstruction> Mapping = { { EARSceneReconstruction::MeshOnly, ARSceneReconstructionMesh }, { EARSceneReconstruction::MeshWithClassification, ARSceneReconstructionMeshWithClassification } };
506             Записывает в WorldTrackingConfiguration.sceneReconstruction значение Mapping[SceneReconstructionMethod]
511     Записывает в SessionConfiguration значение WorldTrackingConfiguration
512     Выходит из ближайшего цикла или switch — break;
515   Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
516     Ветка EARSessionType::Image
518       Если (FAppleARKitAvailability::SupportsARKit20())
520         Если (ARImageTrackingConfiguration.isSupported == FALSE)
522           Возвращает nullptr
524         Объявляет — ARImageTrackingConfiguration* ImageTrackingConfiguration = [ARImageTrackingConfiguration new]; ConfigureAutoFocus(SessionConfig, ImageTrackingConfiguration);
528         Вызывает InitImageDetection(SessionConfig, ImageTrackingConfiguration, CandidateImages, ConvertedCandidateImages)
529         Записывает в SessionConfiguration значение ImageTrackingConfiguration
531       Выходит из ближайшего цикла или switch — break;
534     Ветка EARSessionType::ObjectScanning
536       Если (FAppleARKitAvailability::SupportsARKit20())
538         Если (ARObjectScanningConfiguration.isSupported == FALSE)
540           Возвращает nullptr
542         Объявляет — ARObjectScanningConfiguration* ObjectScanningConfiguration = [ARObjectScanningConfiguration new]; ConfigureAutoFocus(SessionConfig, ObjectScanningConfiguration);
544         Вызывает ConfigurePlaneDetection(SessionConfig, ObjectScanningConfiguration)
545         Записывает в SessionConfiguration значение ObjectScanningConfiguration
547       Выходит из ближайшего цикла или switch — break;
551   Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
552     Ветка EARSessionType::PoseTracking
554       Если (FAppleARKitAvailability::SupportsARKit30())
556         Если (ARBodyTrackingConfiguration.isSupported == FALSE)
558           Возвращает nullptr
561         Объявляет — ARBodyTrackingConfiguration* BodyTrackingConfiguration = [ARBodyTrackingConfiguration new]; ConfigureAutoFocus(SessionConfig, BodyTrackingConfiguration);
563         Вызывает ConfigurePlaneDetection(SessionConfig, BodyTrackingConfiguration)
564         Вызывает ConfigureImageDetection(SessionConfig, BodyTrackingConfiguration, CandidateImages, ConvertedCandidateImages)
565         Вызывает ConfigureEnvironmentTexturing(SessionConfig, BodyTrackingConfiguration)
566         Вызывает ConfigureInitialWorldMap(SessionConfig, BodyTrackingConfiguration, InitialAlignmentTransform)
567         Записывает в SessionConfiguration значение BodyTrackingConfiguration
569       Выходит из ближайшего цикла или switch — break;
573   Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
574     Ветка EARSessionType::GeoTracking
576       Если (FAppleARKitAvailability::SupportsARKit40())
578         Если (ARGeoTrackingConfiguration.isSupported == FALSE)
580           Возвращает nullptr
583         Объявляет — ARGeoTrackingConfiguration* GeoTrackingConfiguration = [ARGeoTrackingConfiguration new]; ConfigurePlaneDetection(SessionConfig, GeoTrackingConfiguration);
585         Вызывает ConfigureImageDetection(SessionConfig, GeoTrackingConfiguration, CandidateImages, ConvertedCandidateImages)
586         Вызывает ConfigureEnvironmentTexturing(SessionConfig, GeoTrackingConfiguration)
587         Записывает в SessionConfiguration значение GeoTrackingConfiguration
589       Выходит из ближайшего цикла или switch — break;
594 Если (SessionConfiguration != nullptr)
597   Записывает в SessionConfiguration.lightEstimationEnabled значение SessionConfig->GetLightEstimationMode() != EARLightEstimationMode::None
598   Записывает в SessionConfiguration.providesAudioData значение NO
599   Записывает в SessionConfiguration.worldAlignment значение FAppleARKitConversion::ToARWorldAlignment(SessionConfig->GetWorldAlignment())
601   Если (auto SupportedFormats = FAppleARKitConversion::GetSupportedVideoFormats(SessionType))
603     Если (auto VideoFormat = FAppleARKitConversion::ToARVideoFormat(SessionConfig->GetDesiredVideoFormat(), SupportedFormats, SessionConfig->ShouldUseOptimalVideoFormat()))
605       Записывает в SessionConfiguration.videoFormat значение VideoFormat
610 Возвращает SessionConfiguration
```

<a id="sym-590098"></a>

## FAppleARKitConversion::ConfigureSessionTrackingFeatures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 613 · function

```
void FAppleARKitConversion::ConfigureSessionTrackingFeatures(UARSessionConfig * SessionConfig,ARConfiguration * SessionConfiguration)
```

AST · строки 613–636

```
615 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
617   Если (FAppleARKitAvailability::SupportsARKit30())
619     Объявляет — EARSessionType SessionType = SessionConfig->GetSessionType();
620     Объявляет — const EARSessionTrackingFeature SessionTrackingFeature = SessionConfig->GetEnabledSessionTrackingFeature();
621     Если (SessionTrackingFeature != EARSessionTrackingFeature::None)
623       Если (IsSessionTrackingFeatureSupported(SessionType, SessionTrackingFeature))
625         Записывает в SessionConfiguration.frameSemantics значение ToARFrameSemantics(SessionTrackingFeature)
627       Иначе
629         Вызывает UE_LOGF(LogAppleARKit, Error, "Session type [%ls] doesn't support the required session feature: [%ls]!", *GetEnumValueAsString<>(TEXT("/Script/AugmentedReality.EARSessionType"), SessionType), *GetEnumValueAsString<>(TEXT("/Script/AugmentedReality.EARSessionTrackingFeature"), SessionTrackingFeature))
```

<a id="sym-590099"></a>

## FAppleARKitConversion::IsSessionTrackingFeatureSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 638 · function

```
bool FAppleARKitConversion::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature)
```

AST с фрагментами · строки 638–688

```
640 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
641   Если (FAppleARKitAvailability::SupportsARKit30())
643     Объявляет — const ARFrameSemantics Semantics = ToARFrameSemantics(SessionTrackingFeature);
644     Если (Semantics != ARFrameSemanticNone)
646       Выбор ветви — switch (SessionType)
648         Ветка EARSessionType::Orientation
649           Возвращает [AROrientationTrackingConfiguration supportsFrameSemantics: Semantics]
651         Ветка EARSessionType::World
652           Возвращает [ARWorldTrackingConfiguration supportsFrameSemantics: Semantics]
654         Ветка EARSessionType::Face
656           Объявляет — static TMap<EARSessionTrackingFeature, bool> SupportFlags;
658           Если (!SupportFlags.Contains(SessionTrackingFeature))
660             Вызывает SupportFlags.Add(SessionTrackingFeature, false)
662             Если (auto Implementation = GetFaceARSupport())
664               Если (Implementation->IsARFrameSemanticsSupported(Semantics))
666                 Записывает в SupportFlags[SessionTrackingFeature] значение true
671           Возвращает SupportFlags[SessionTrackingFeature]
674         Ветка EARSessionType::Image
675           Возвращает [ARImageTrackingConfiguration supportsFrameSemantics: Semantics]
677         Ветка EARSessionType::ObjectScanning
678           Возвращает [ARObjectScanningConfiguration supportsFrameSemantics: Semantics]
680         Ветка EARSessionType::PoseTracking
681           Возвращает [ARBodyTrackingConfiguration supportsFrameSemantics: Semantics]
687 Возвращает false
```

<a id="sym-590100"></a>

## FAppleARKitConversion::IsSceneReconstructionSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 690 · function

```
bool FAppleARKitConversion::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod)
```

AST с фрагментами · строки 690–712

```
692 Ветка препроцессора — #if SUPPORTS_ARKIT_3_5
693   Если (FAppleARKitAvailability::SupportsARKit35())
695     Если (SessionType == EARSessionType::World)
697       Выбор ветви — switch (SceneReconstructionMethod)
699         Ветка EARSceneReconstruction::None
700           Возвращает true
702         Ветка EARSceneReconstruction::MeshOnly
703           Возвращает [ARWorldTrackingConfiguration supportsSceneReconstruction: ARSceneReconstructionMesh]
705         Ветка EARSceneReconstruction::MeshWithClassification
706           Возвращает [ARWorldTrackingConfiguration supportsSceneReconstruction: ARSceneReconstructionMeshWithClassification]
711 Возвращает false
```

<a id="sym-590101"></a>

## FAppleARKitConversion::ToARFrameSemantics

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 715 · function

```
ARFrameSemantics FAppleARKitConversion::ToARFrameSemantics(EARSessionTrackingFeature SessionTrackingFeature)
```

AST с фрагментами · строки 715–734

```
717 Объявляет — static const TMap<EARSessionTrackingFeature, ARFrameSemantics> SessionTrackingFeatureToFrameSemantics = { { EARSessionTrackingFeature::None, ARFrameSemanticNone }, { EARSessionTrackingFeature::PoseDetection2D, ARFrameSemanticBodyDetection }, { EARSessionTrackingFeature::PersonSegmentation, ARFrameSemanticPersonSegmentation }, { EARSessionTrackingFeature::PersonSegmentationWithDepth, ARFrameSemanticPersonSegmentationWithDepth }, #if SUPPORTS_ARKIT_4_0 { EARSessionTrackingFeature::SceneDepth, ARFrameSemanticSceneDepth }, { EARSessionTrackingFeature::SmoothedSceneDepth, ARFrameSemanticSmoothedSceneDepth }, #endif };
729 Если (auto Record = SessionTrackingFeatureToFrameSemantics.Find(SessionTrackingFeature))
731   Возвращает *Record
733 Возвращает ARFrameSemanticNone
```

<a id="sym-590102"></a>

## FAppleARKitConversion::ToSkeletonDefinition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 736 · function

```
void FAppleARKitConversion::ToSkeletonDefinition(const ARSkeletonDefinition * InARSkeleton,FARSkeletonDefinition & OutSkeletonDefinition)
```

AST · строки 736–753

```
738 Вызывает check(InARSkeleton)
742 Объявляет — const int NumJoints = InARSkeleton.jointCount;
744 Записывает в OutSkeletonDefinition.NumJoints значение NumJoints
745 Вызывает OutSkeletonDefinition.JointNames.AddUninitialized(NumJoints)
746 Вызывает OutSkeletonDefinition.ParentIndices.AddUninitialized(NumJoints)
748 Цикл — for (int Index = 0; Index < NumJoints; ++Index)
750   Записывает в OutSkeletonDefinition.JointNames[Index] значение *FString(InARSkeleton.jointNames[Index])
751   Записывает в OutSkeletonDefinition.ParentIndices[Index] значение InARSkeleton.parentIndices[Index].intValue
```

<a id="sym-590103"></a>

## FAppleARKitConversion::ToARPose2D

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 755 · function

```
FARPose2D FAppleARKitConversion::ToARPose2D(const ARBody2D * InARPose2D)
```

AST с фрагментами · строки 755–810

```
757 Вызывает check(InARPose2D)
759 Объявляет — const EDeviceScreenOrientation ScreenOrientation = FPlatformMisc::GetDeviceOrientation();
761 Объявляет — FARPose2D Pose2D;
762 Если (FAppleARKitAvailability::SupportsARKit30())
764   Объявляет — const ARSkeleton2D* Skeleton2D = InARPose2D.skeleton;
765   Вызывает ToSkeletonDefinition(Skeleton2D.definition, Pose2D.SkeletonDefinition)
766   Объявляет — const int NumJoints = Pose2D.SkeletonDefinition.NumJoints;
768   Вызывает Pose2D.JointLocations.AddUninitialized(NumJoints)
769   Вызывает Pose2D.IsJointTracked.AddUninitialized(NumJoints)
771   Цикл — for (int Index = 0; Index < NumJoints; ++Index)
773     Объявляет — const bool bIsTracked = [Skeleton2D isJointTracked: Index]; Pose2D.IsJointTracked[Index] = bIsTracked;
776     Если (bIsTracked)
778       Объявляет — FVector2D OriginalLandmark(Skeleton2D.jointLandmarks[Index][0], Skeleton2D.jointLandmarks[Index][1]);
780       Выбор ветви — switch (ScreenOrientation)
782         Ветка EDeviceScreenOrientation::Portrait
783           Записывает в Pose2D.JointLocations[Index] значение FVector2D(1.f - OriginalLandmark.Y, OriginalLandmark.X)
784           Выходит из ближайшего цикла или switch — break;
786         Ветка EDeviceScreenOrientation::PortraitUpsideDown
787           Записывает в Pose2D.JointLocations[Index] значение FVector2D(OriginalLandmark.Y, OriginalLandmark.X)
788           Выходит из ближайшего цикла или switch — break;
790         Ветка EDeviceScreenOrientation::LandscapeLeft
791           Записывает в Pose2D.JointLocations[Index] значение FVector2D(1.f - OriginalLandmark.X, 1.f - OriginalLandmark.Y)
792           Выходит из ближайшего цикла или switch — break;
794         Ветка EDeviceScreenOrientation::LandscapeRight
795           Записывает в Pose2D.JointLocations[Index] значение OriginalLandmark
796           Выходит из ближайшего цикла или switch — break;
798         Ветка default
799           Записывает в Pose2D.JointLocations[Index] значение OriginalLandmark
802     Иначе
804       Записывает в Pose2D.JointLocations[Index] значение FVector2D::ZeroVector
809 Возвращает Pose2D
```

<a id="sym-590104"></a>

## FAppleARKitConversion::ToARPose3D

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 812 · function

```
FARPose3D FAppleARKitConversion::ToARPose3D(const ARSkeleton3D * Skeleton3D,bool bIdentityForUntracked)
```

AST с фрагментами · строки 812–842

```
814 Вызывает check(Skeleton3D)
816 Объявляет — FARPose3D Pose3D;
817 Если (FAppleARKitAvailability::SupportsARKit30())
819   Вызывает ToSkeletonDefinition(Skeleton3D.definition, Pose3D.SkeletonDefinition)
820   Объявляет — const int NumJoints = Pose3D.SkeletonDefinition.NumJoints;
822   Вызывает Pose3D.JointTransforms.AddUninitialized(NumJoints)
823   Вызывает Pose3D.IsJointTracked.AddUninitialized(NumJoints)
824   Записывает в Pose3D.JointTransformSpace значение EARJointTransformSpace::Model
826   Цикл — for (int Index = 0; Index < NumJoints; ++Index)
828     Объявляет — const bool bIsTracked = [Skeleton3D isJointTracked: Index]; Pose3D.IsJointTracked[Index] = bIsTracked;
830     Если (bIsTracked || !bIdentityForUntracked)
832       Записывает в Pose3D.JointTransforms[Index] значение ToFTransform(Skeleton3D.jointModelTransforms[Index])
834     Иначе
836       Записывает в Pose3D.JointTransforms[Index] значение FTransform::Identity
841 Возвращает Pose3D
```

<a id="sym-590105"></a>

## FAppleARKitConversion::ToARPose3D

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitConversion.cpp, строка 844 · function

```
FARPose3D FAppleARKitConversion::ToARPose3D(const ARBodyAnchor * InARBodyAnchor)
```

AST · строки 844–855

```
846 Вызывает check(InARBodyAnchor)
848 Объявляет — FARPose3D Pose3D;
849 Если (FAppleARKitAvailability::SupportsARKit30())
851   Записывает в Pose3D значение ToARPose3D(InARBodyAnchor.skeleton, true)
854 Возвращает Pose3D
```

<a id="sym-590106"></a>

## ToEARWorldMappingState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.cpp, строка 11 · function

```
EARWorldMappingState ToEARWorldMappingState(ARWorldMappingStatus MapStatus)
```

AST · строки 11–24

```
13 Выбор ветви — switch (MapStatus)
16   Ветка ARWorldMappingStatusLimited
17   Ветка ARWorldMappingStatusExtending
18     Возвращает EARWorldMappingState::StillMappingNotRelocalizable
20   Ветка ARWorldMappingStatusMapped
21     Возвращает EARWorldMappingState::Mapped
23 Возвращает EARWorldMappingState::NotAvailable
```

<a id="sym-590107"></a>

## FAppleARKitFrame::FAppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.cpp, строка 28 · function

```
FAppleARKitFrame::FAppleARKitFrame(ARFrame * InARFrame,const FVector2D MinCameraUV,const FVector2D MaxCameraUV,CVMetalTextureCacheRef MetalTextureCache)
```

AST с фрагментами · строки 28–133

```
29 Инициализирует — : Camera( InARFrame.camera ) , LightEstimate( InARFrame.lightEstimate ) , WorldMappingState(EARWorldMappingState::NotAvailable)
34 Вызывает check( InARFrame )
37 Записывает в Timestamp значение InARFrame.timestamp
39 Записывает в CameraImage значение nullptr
40 Записывает в CameraDepth значение nullptr
42 Если ( InARFrame.capturedImage )
44   Записывает в CameraImage значение InARFrame.capturedImage
45   Вызывает CFRetain(CameraImage)
48   Записывает в CapturedYImageSize.X значение CVPixelBufferGetWidthOfPlane( InARFrame.capturedImage, 0 )
49   Записывает в CapturedYImageSize.Y значение CVPixelBufferGetHeightOfPlane( InARFrame.capturedImage, 0 )
50   Записывает в CapturedCbCrImageSize.X значение CVPixelBufferGetWidthOfPlane( InARFrame.capturedImage, 1 )
51   Записывает в CapturedCbCrImageSize.Y значение CVPixelBufferGetHeightOfPlane( InARFrame.capturedImage, 1 )
58   Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(nullptr, MetalTextureCache, InARFrame.capturedImage, nullptr, MTLPixelFormatR8Unorm, CapturedYImageSize.X, CapturedYImageSize.Y, /*PlaneIndex*/0, &CapturedYImage);
59   Вызывает check( Result == kCVReturnSuccess )
60   Вызывает check( CapturedYImage )
61   Вызывает check( CFGetRetainCount(CapturedYImage) == 1)
63   Записывает в Result значение CVMetalTextureCacheCreateTextureFromImage(nullptr, MetalTextureCache, InARFrame.capturedImage, nullptr, MTLPixelFormatRG8Unorm, CapturedCbCrImageSize.X, CapturedCbCrImageSize.Y, /*PlaneIndex*/1, &CapturedCbCrImage)
64   Вызывает check( Result == kCVReturnSuccess )
65   Вызывает check( CapturedCbCrImage )
66   Вызывает check( CFGetRetainCount(CapturedCbCrImage) == 1)
69 Если (InARFrame.capturedDepthData)
71   Записывает в CameraDepth значение InARFrame.capturedDepthData
72   Вызывает CFRetain(CameraDepth)
75 Записывает в NativeFrame значение InARFrame
76 Фрагмент с неоднозначным синтаксисом — [NativeFrame retain]
76 Операция — ;
78 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
79   Если (FAppleARKitAvailability::SupportsARKit20())
81     Записывает в WorldMappingState значение ToEARWorldMappingState(InARFrame.worldMappingStatus)
85 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
86   Если (FAppleARKitAvailability::SupportsARKit30())
88     Если (InARFrame.detectedBody)
90       Записывает в Tracked2DPose значение FAppleARKitConversion::ToARPose2D(InARFrame.detectedBody)
93       Объявляет — const FVector2D UVSize = MaxCameraUV - MinCameraUV;
94       Цикл — for (int Index = 0; Index < Tracked2DPose.JointLocations.Num(); ++Index)
96         Если (Tracked2DPose.IsJointTracked[Index])
98           Объявляет — FVector2D& JointLocation = Tracked2DPose.JointLocations[Index];
99           Записывает в JointLocation значение (JointLocation - MinCameraUV) / UVSize
104     Если (InARFrame.segmentationBuffer)
106       Записывает в SegmentationBuffer значение InARFrame.segmentationBuffer
107       Вызывает CFRetain(SegmentationBuffer)
110     Если (InARFrame.estimatedDepthData)
112       Записывает в EstimatedDepthData значение InARFrame.estimatedDepthData
113       Вызывает CFRetain(EstimatedDepthData)
118 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
119   Если (FAppleARKitAvailability::SupportsARKit40())
121     Если (InARFrame.smoothedSceneDepth)
123       Записывает в SceneDepth значение InARFrame.smoothedSceneDepth
125     Иначе
127       Записывает в SceneDepth значение InARFrame.sceneDepth
130     Фрагмент с неоднозначным синтаксисом — [SceneDepth retain]
130     Операция — ;
```

<a id="sym-590108"></a>

## ReleaseAndClear

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.cpp, строка 136 · function

```
void ReleaseAndClear(T & Ref)
```

AST · строки 136–143

```
138 Если (Ref)
140   Вызывает CFRelease(Ref)
141   Записывает в Ref значение nullptr
```

<a id="sym-590109"></a>

## FAppleARKitFrame::ReleaseResources

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.cpp, строка 145 · function

```
void FAppleARKitFrame::ReleaseResources()
```

AST с фрагментами · строки 145–167

```
147 Вызывает ReleaseAndClear(CapturedYImage)
148 Вызывает ReleaseAndClear(CapturedCbCrImage)
149 Вызывает ReleaseAndClear(CameraImage)
150 Вызывает ReleaseAndClear(CameraDepth)
152 Фрагмент с неоднозначным синтаксисом — [NativeFrame release]
152 Операция — ;
153 Записывает в NativeFrame значение nullptr
155 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
156   Вызывает ReleaseAndClear(SegmentationBuffer)
157   Вызывает ReleaseAndClear(EstimatedDepthData)
160 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
161   Если (FAppleARKitAvailability::SupportsARKit40())
163     Фрагмент с неоднозначным синтаксисом — [SceneDepth release]
163     Операция — ;
164     Записывает в SceneDepth значение nullptr
```

<a id="sym-590110"></a>

## FAppleARKitFrame::~FAppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.cpp, строка 169 · function

```
FAppleARKitFrame::~FAppleARKitFrame()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает ReleaseResources()
```

<a id="sym-590111"></a>

## FAppleARKitFrame::operator =

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.cpp, строка 175 · function

```
FAppleARKitFrame & FAppleARKitFrame::operator =(const FAppleARKitFrame & Other)
```

Границы Ctags с фрагментами · строки 175–200

```
177 Если (&Other == this)
179   Возвращает *this
182 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
183   Вызывает ReleaseResources()
185   Записывает в NativeFrame значение Other.NativeFrame
186   Фрагмент с неоднозначным синтаксисом — [NativeFrame retain]
186   Операция — ;
190 Записывает в Timestamp значение Other.Timestamp
191 Записывает в CapturedYImageSize значение Other.CapturedYImageSize
192 Записывает в CapturedCbCrImageSize значение Other.CapturedCbCrImageSize
193 Записывает в Camera значение Other.Camera
194 Записывает в LightEstimate значение Other.LightEstimate
195 Записывает в WorldMappingState значение Other.WorldMappingState
197 Записывает в Tracked2DPose значение Other.Tracked2DPose
199 Возвращает *this
```

<a id="sym-590112"></a>

## FAppleARKitFrame::FAppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.h, строка 21 · prototype

```
FAppleARKitFrame::FAppleARKitFrame()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-590113"></a>

## FAppleARKitFrame::FAppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.h, строка 22 · prototype

```
FAppleARKitFrame::FAppleARKitFrame(const FAppleARKitFrame & Other)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-590114"></a>

## FAppleARKitFrame::operator =

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.h, строка 27 · prototype

```
FAppleARKitFrame & FAppleARKitFrame::operator =(const FAppleARKitFrame & Other)
```

[Разбор связанной реализации](symbols-0591.md#sym-590111)

Комментарий исходника

```
Assignment operator. CapturedImage is skipped as we don't need / want to retain access to the image buffer.
```

<a id="sym-590115"></a>

## FAppleARKitFrame::FAppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.h, строка 38 · prototype

```
FAppleARKitFrame::FAppleARKitFrame(ARFrame * InARFrame,const FVector2D MinCameraUV,const FVector2D MaxCameraUV,CVMetalTextureCacheRef MetalTextureCache)
```

[Разбор связанной реализации](symbols-0591.md#sym-590107)

Комментарий исходника

```
This is a conversion copy-constructor that takes a raw ARFrame and fills this structs members
with the UE-ified versions of ARFrames properties.

@param InARFrame 		- The frame to convert / copy
@param MinCameraUV 		- The minimum (top left) UV used to render the passthrough camera
@param MaxCameraUV 		- The maximum (bottom right) UV used to render the passthrough camera
```

<a id="sym-590116"></a>

## FAppleARKitFrame::~FAppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.h, строка 41 · prototype

```
FAppleARKitFrame::~FAppleARKitFrame()
```

[Разбор связанной реализации](symbols-0591.md#sym-590110)

Комментарий исходника

```
Destructor. Calls CFRelease on CapturedImage
```

<a id="sym-590117"></a>

## FAppleARKitFrame::ReleaseResources

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitFrame.h, строка 43 · prototype

```
void FAppleARKitFrame::ReleaseResources()
```

[Разбор связанной реализации](symbols-0591.md#sym-590109)

<a id="sym-590118"></a>

## FAppleARKitLightEstimate::FAppleARKitLightEstimate

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitLightEstimate.cpp, строка 9 · function

```
FAppleARKitLightEstimate::FAppleARKitLightEstimate(ARLightEstimate * InARLightEstimate)
```

AST · строки 9–15

```
10 Инициализирует — : bIsValid( InARLightEstimate != nullptr ) , AmbientIntensity( InARLightEstimate != nullptr ? InARLightEstimate.ambientIntensity : 0.0f ) , AmbientColorTemperatureKelvin( InARLightEstimate != nullptr ? InARLightEstimate.ambientColorTemperature : 0.0f )
13 Пустое тело функции.
```

<a id="sym-590119"></a>

## FAppleARKitLightEstimate::FAppleARKitLightEstimate

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitLightEstimate.h, строка 27 · function

```
FAppleARKitLightEstimate::FAppleARKitLightEstimate()
```

AST · строки 27–31

```
28 Инициализирует — : bIsValid(false) , AmbientIntensity(0.f) , AmbientColorTemperatureKelvin(0.f)
31 Пустое тело функции.
```

<a id="sym-590120"></a>

## FAppleARKitLightEstimate::FAppleARKitLightEstimate

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitLightEstimate.h, строка 39 · prototype

```
FAppleARKitLightEstimate::FAppleARKitLightEstimate(ARLightEstimate * InARLightEstimate)
```

[Разбор связанной реализации](symbols-0591.md#sym-590118)

Комментарий исходника

```
This is a conversion copy-constructor that takes a raw ARLightEstimate and fills this structs 
members with the UE-ified versions of ARLightEstimate's properties.
```

<a id="sym-590121"></a>

## FARKitMeshData::~FARKitMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 17 · function

```
FARKitMeshData::~FARKitMeshData()
```

AST с фрагментами · строки 17–27

```
19 Ветка препроцессора — #if SUPPORTS_ARKIT_3_5
20   Объявляет — FScopeLock ScopeLock(&PendingMeshLock);
21   Если (FAppleARKitAvailability::SupportsARKit35() && PendingMeshGeometry)
23     Фрагмент с неоднозначным синтаксисом — [PendingMeshGeometry release]
23     Операция — ;
24     Записывает в PendingMeshGeometry значение nullptr
```

<a id="sym-590122"></a>

## FARKitMeshData::ClearAllMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 29 · function

```
void FARKitMeshData::ClearAllMeshData()
```

AST · строки 29–33

```
31 Объявляет — FScopeLock ScopeLock(&GlobalLock);
32 Записывает в CachedMeshData значение {}
```

<a id="sym-590123"></a>

## FARKitMeshData::RemoveMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 35 · function

```
void FARKitMeshData::RemoveMeshData(const FGuid & InGuid)
```

AST · строки 35–39

```
37 Объявляет — FScopeLock ScopeLock(&GlobalLock);
38 Вызывает CachedMeshData.Remove(InGuid)
```

<a id="sym-590124"></a>

## FARKitMeshData::UpdateMRMesh

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 41 · function

```
void FARKitMeshData::UpdateMRMesh(const FTransform & MeshTransform,MeshDataPtr MeshData,UMRMeshComponent * InMeshComponent)
```

AST · строки 41–63

```
43 Если (!InMeshComponent)
45   Завершает вызов без значения
48 Ветка препроцессора — #if SUPPORTS_ARKIT_3_5
49   Вызывает MeshData->UpdateMeshData()
51 Вызывает InMeshComponent->SetRelativeTransform(MeshTransform)
53 Вызывает ((IMRMesh*)InMeshComponent)->SendBrickData({ MeshData, 0, MeshData->Vertices, MeshData->DummyUVData, MeshData->TangentData, MeshData->DummyColorData, MeshData->Indices, MeshData->BoundingBox.TransformBy(MeshTransform) })
```

<a id="sym-590125"></a>

## FARKitMeshData::GetMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 65 · function

```
FARKitMeshData::MeshDataPtr FARKitMeshData::GetMeshData(const FGuid & InGuid)
```

AST · строки 65–73

```
67 Если (auto Record = CachedMeshData.Find(InGuid))
69   Возвращает *Record
72 Возвращает nullptr
```

<a id="sym-590126"></a>

## FARKitMeshData::GetClassificationAtLocation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 75 · function

```
bool FARKitMeshData::GetClassificationAtLocation(const FVector & InWorldLocation,const FTransform & InLocalToWorldTransform,uint8 & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff)
```

AST · строки 75–108

```
77 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetClassification)
79 Если (!Classifications.Num())
81   Возвращает false
84 Объявляет — const auto LocalLocation = InLocalToWorldTransform.InverseTransformPosition(InWorldLocation);
85 Если (!BoundingBox.IsInside(LocalLocation))
87   Возвращает false
90 Вызывает check(Classifications.Num() * 3 == Indices.Num())
91 Объявляет — const auto DistanceSquared = MaxLocationDiff * MaxLocationDiff;
93 Цикл — for (auto FaceIndex = 0; FaceIndex < Classifications.Num(); ++FaceIndex)
95   Объявляет — const auto& Vert0 = Vertices[Indices[3 * FaceIndex]];
96   Объявляет — const auto& Vert1 = Vertices[Indices[3 * FaceIndex + 1]];
97   Объявляет — const auto& Vert2 = Vertices[Indices[3 * FaceIndex + 2]];
98   Объявляет — const auto Center = (Vert0 + Vert1 + Vert2) / 3.f;
99   Если (((FVector)Center - LocalLocation).SizeSquared() < DistanceSquared)
101     Записывает в OutClassification значение Classifications[FaceIndex]
102     Записывает в OutClassificationLocation значение InLocalToWorldTransform.TransformPosition((FVector)Center)
103     Возвращает true
107 Возвращает false
```

<a id="sym-590127"></a>

## FARKitMeshData::CacheMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 111 · function

```
TSharedPtr<FARKitMeshData,ESPMode::ThreadSafe> FARKitMeshData::CacheMeshData(const FGuid & InGuid,ARMeshAnchor * InMeshAnchor)
```

AST · строки 111–127

```
113 Если (!FAppleARKitAvailability::SupportsARKit35() || !InMeshAnchor)
115   Возвращает nullptr
118 Объявляет — FScopeLock ScopeLock(&GlobalLock);
119 Если (!CachedMeshData.Contains(InGuid))
121   Вызывает CachedMeshData.Add(InGuid, MakeShared<FARKitMeshData, ESPMode::ThreadSafe>())
124 Объявляет — MeshDataPtr MeshData = CachedMeshData[InGuid];
125 Вызывает MeshData->UpdateMeshData(InMeshAnchor)
126 Возвращает MeshData
```

<a id="sym-590128"></a>

## MergeBoxWith

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 129 · function

```
void MergeBoxWith(FBox & Box,const FVector & Location)
```

AST · строки 129–141

```
131 Если (!Box.IsValid)
133   Записывает в Box.Min значение Box.Max = Location
134   Записывает в Box.IsValid значение true
136 Иначе
138   Записывает в Box.Min значение Box.Min.ComponentMin(Location)
139   Записывает в Box.Max значение Box.Max.ComponentMax(Location)
```

<a id="sym-590129"></a>

## FARKitMeshData::UpdateMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 143 · function

```
void FARKitMeshData::UpdateMeshData()
```

AST с фрагментами · строки 143–304

```
145 Если (!FAppleARKitAvailability::SupportsARKit35())
147   Завершает вызов без значения
150 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateMeshData)
153 Вызывает check(IsInGameThread())
155 Объявляет — ARMeshGeometry* GeometryCopy = nullptr;
157 Объявляет — FScopeLock ScopeLock(&PendingMeshLock);
158 Записывает в GeometryCopy значение PendingMeshGeometry
159 Записывает в PendingMeshGeometry значение nullptr
163 Если (!GeometryCopy)
165   Завершает вызов без значения
168 Вызывает BoundingBox.Init()
171 Объявляет — auto bHasInvalidData = true;
172 Тело цикла — do
176   Объявляет — ARGeometrySource* InVertices = GeometryCopy.vertices;
177   Объявляет — const auto NumVertices = InVertices.count;
178   Если (InVertices.componentsPerVector == 3 && InVertices.format == MTLVertexFormatFloat3 && InVertices.stride == sizeof(FVector) && InVertices.buffer && InVertices.buffer.contents)
184     Вызывает Vertices.SetNumUninitialized(NumVertices)
185     Объявляет — const float* SourceVertices = (const float*)InVertices.buffer.contents;
186     Цикл — for (auto Index = 0; Index < NumVertices; ++Index, SourceVertices += 3)
189       Записывает в Vertices[Index] значение FVector3f(-SourceVertices[2], SourceVertices[0], SourceVertices[1]) * FAppleARKitConversion::ToUEScale()
190       Вызывает MergeBoxWith(BoundingBox, static_cast<FVector>(Vertices[Index]))
193   Иначе
195     Вызывает UE_LOGF(LogAppleARKit, Error, "Mesh anchor contains incorrectly formatted vertex data!")
196     Выходит из ближайшего цикла или switch — break;
202   Объявляет — ARGeometryElement* InFaces = GeometryCopy.faces;
203   Если (InFaces.indexCountPerPrimitive == 3 && InFaces.bytesPerIndex == sizeof(uint32) && InFaces.primitiveType == ARGeometryPrimitiveTypeTriangle && InFaces.buffer && InFaces.buffer.contents)
209     Объявляет — const auto NumIndices = InFaces.count * 3;
210     Вызывает Indices.SetNumUninitialized(NumIndices)
211     Вызывает FMemory::Memcpy(Indices.GetData(), InFaces.buffer.contents, sizeof(uint32) * NumIndices)
213   Иначе
215     Вызывает UE_LOGF(LogAppleARKit, Error, "Mesh anchor contains incorrectly formatted index data!")
216     Выходит из ближайшего цикла или switch — break;
221   Ветка препроцессора — #if USE_ARKIT_NORMALS
225     Объявляет — ARGeometrySource* InNormals = GeometryCopy.normals;
226     Объявляет — const auto NumVertices = InNormals.count;
227     Если (InNormals.componentsPerVector == 3 && InNormals.format == MTLVertexFormatFloat3 && InNormals.stride == sizeof(FVector) && InNormals.buffer && InNormals.buffer.contents)
233       Вызывает TangentData.SetNumUninitialized(NumVertices * 2)
234       Объявляет — const float* SourceNormals = (const float*)InNormals.buffer.contents;
235       Объявляет — const auto MeshCenter = BoundingBox.GetCenter();
236       Цикл — for (auto Index = 0; Index < NumVertices; ++Index, SourceNormals += 3)
239         Объявляет — const FVector Normal(-SourceNormals[2], SourceNormals[0], SourceNormals[1]);
242         Объявляет — const auto Cross = (MeshCenter - Vertices[Index]) ^ Normal;
243         Объявляет — auto Tangent = (Normal ^ Cross);
244         Вызывает Tangent.Normalize()
245         Записывает в TangentData[2 * Index + 0] значение FPackedNormal(Tangent)
246         Записывает в TangentData[2 * Index + 1] значение FPackedNormal(Normal)
249     Иначе
251       Вызывает UE_LOGF(LogAppleARKit, Error, "Mesh anchor contains incorrectly formatted normal data!")
252       Выходит из ближайшего цикла или switch — break;
255     Ветка препроцессора — #else // USE_ARKIT_NORMALS
258       Объявляет — TArray<FVector> LwcVertices;
259       Вызывает LwcVertices.SetNumUninitialized(Vertices.Num())
260       Цикл — for (int32 i = 0; i < Vertices.Num(); ++i)
262         Записывает в LwcVertices[i] значение FVector(Vertices[i].X, Vertices[i].Y, Vertices[i].Z)
265       Вызывает FAccumulatedNormal::CalculateVertexNormals(AccumulatedNormals, LwcVertices, Indices, TangentData, BoundingBox.GetCenter(), 100.f)
272   Если (ARGeometrySource* InClassification = GeometryCopy.classification)
274     Объявляет — const auto NumFaces = InClassification.count;
275     Если (InClassification.componentsPerVector == 1 && InClassification.format == MTLVertexFormatUChar && InClassification.stride == sizeof(uint8) && InClassification.buffer && InClassification.buffer.contents)
281       Вызывает Classifications.SetNumUninitialized(NumFaces)
282       Вызывает FMemory::Memcpy(Classifications.GetData(), InClassification.buffer.contents, sizeof(uint8) * NumFaces)
284     Иначе
286       Вызывает UE_LOGF(LogAppleARKit, Error, "Mesh anchor contains incorrectly formatted classification data!")
287       Выходит из ближайшего цикла или switch — break;
292   Вызывает DummyUVData.SetNumZeroed(Vertices.Num())
293   Вызывает DummyColorData.SetNumZeroed(Vertices.Num())
294   Записывает в bHasInvalidData значение false
172 Условие продолжения — (false)
298 Если (bHasInvalidData)
300   Вызывает ClearData()
303 Фрагмент с неоднозначным синтаксисом — [GeometryCopy release]
303 Операция — ;
```

<a id="sym-590130"></a>

## FARKitMeshData::ClearData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 306 · function

```
void FARKitMeshData::ClearData()
```

AST · строки 306–314

```
308 Записывает в Vertices значение {}
309 Записывает в TangentData значение {}
310 Записывает в Indices значение {}
311 Записывает в Classifications значение {}
312 Записывает в DummyUVData значение {}
313 Записывает в DummyColorData значение {}
```

<a id="sym-590131"></a>

## FARKitMeshData::UpdateMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitMeshData.cpp, строка 316 · function

```
void FARKitMeshData::UpdateMeshData(ARMeshAnchor * InMeshAnchor)
```

AST с фрагментами · строки 316–333

```
318 Если (!FAppleARKitAvailability::SupportsARKit35() || !InMeshAnchor)
320   Завершает вызов без значения
323 Объявляет — FScopeLock ScopeLock(&PendingMeshLock);
325 Если (PendingMeshGeometry)
327   Фрагмент с неоднозначным синтаксисом — [PendingMeshGeometry release]
327   Операция — ;
328   Записывает в PendingMeshGeometry значение nullptr
331 Записывает в PendingMeshGeometry значение InMeshAnchor.geometry
332 Фрагмент с неоднозначным синтаксисом — [PendingMeshGeometry retain]
332 Операция — ;
```

<a id="sym-590132"></a>

## FAppleARKitModule::CreateTrackingSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 24 · function

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FAppleARKitModule::CreateTrackingSystem()
```

AST · строки 24–35

```
26 Ветка препроцессора — #if PLATFORM_IOS
27   Объявляет — auto NewARKitSystem = AppleARKitSupport::CreateAppleARKitSystem();
28   Вызывает NewARKitSystem->GetARCompositionComponent()->InitializeARSystem()
29   Записывает в FAppleARKitARKitSystemPtr значение NewARKitSystem
30   Вызывает FGenericCrashContext::SetEngineData(TEXT("XR"), TEXT("XR AppleARKit"))
31   Возвращает NewARKitSystem
32   Ветка препроцессора — #else
33     Возвращает TSharedPtr<class IXRTrackingSystem, ESPMode::ThreadSafe>()
```

<a id="sym-590133"></a>

## FAppleARKitModule::GetARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 37 · function

```
TSharedPtr<class FAppleARKitSystem,ESPMode::ThreadSafe> FAppleARKitModule::GetARKitSystem()
```

Возвращает результат FAppleARKitARKitSystemPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FAppleARKitARKitSystemPtr.Pin()
```

<a id="sym-590134"></a>

## FAppleARKitModule::GetModuleKeyName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 42 · function

```
FString FAppleARKitModule::GetModuleKeyName() const
```

AST · строки 42–46

```
44 Объявляет — static const FString ModuleKeyName(TEXT("AppleARKit"));
45 Возвращает ModuleKeyName
```

<a id="sym-590135"></a>

## FAppleARKitModule::StartupModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 48 · function

```
void FAppleARKitModule::StartupModule()
```

AST · строки 48–61

```
50 Вызывает ensureMsgf(FModuleManager::Get().LoadModule("AugmentedReality"), TEXT("ARKit depends on the AugmentedReality module."))
51 Вызывает IHeadMountedDisplayModule::StartupModule()
53 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FAppleARKitModule::PreExit)
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAppleARKitModule::PostEngineInit)
59 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("AppleARKit"))->GetBaseDir(), TEXT("Shaders"));
60 Вызывает AddShaderSourceDirectoryMapping(TEXT("/AppleARKit"), PluginShaderDir)
```

<a id="sym-590136"></a>

## FAppleARKitModule::PreExit

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 63 · function

```
void FAppleARKitModule::PreExit()
```

AST · строки 63–73

```
65 Ветка препроцессора — #if WITH_EDITOR
66   Вызывает UnregisterSettings()
68 Если (FAppleARKitARKitSystemPtr.IsValid())
70   Вызывает FAppleARKitARKitSystemPtr.Pin()->Shutdown()
72 Вызывает FAppleARKitARKitSystemPtr.Reset()
```

<a id="sym-590137"></a>

## FAppleARKitModule::ShutdownModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 75 · function

```
void FAppleARKitModule::ShutdownModule()
```

Передаёт управление IHeadMountedDisplayModule::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает IHeadMountedDisplayModule::ShutdownModule()
```

<a id="sym-590138"></a>

## FAppleARKitModule::PostEngineInit

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 81 · function

```
void FAppleARKitModule::PostEngineInit()
```

Передаёт управление RegisterSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает RegisterSettings()
```

<a id="sym-590139"></a>

## FAppleARKitModule::RegisterSettings

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 86 · function

```
void FAppleARKitModule::RegisterSettings()
```

AST · строки 86–100

```
89 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
91 Если (SettingsModule != nullptr)
93   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Apple ARKit", LOCTEXT("ARKitSettingsName", "Apple ARKit"), LOCTEXT("ARKitSettingsDescription", "Configure the Apple ARKit plug-in."), GetMutableDefault<UAppleARKitSettings>() )
```

<a id="sym-590140"></a>

## FAppleARKitModule::UnregisterSettings

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 102 · function

```
void FAppleARKitModule::UnregisterSettings()
```

AST · строки 102–109

```
104 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
105 Если (SettingsModule)
107   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Apple ARKit")
```

<a id="sym-590141"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 113 · prototype

```
IMPLEMENT_MODULE(FAppleARKitModule,AppleARKit)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-590142"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.cpp, строка 115 · prototype

```
DEFINE_LOG_CATEGORY(LogAppleARKit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-590143"></a>

## FAppleARKitModule::CreateTrackingSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 13 · prototype

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FAppleARKitModule::CreateTrackingSystem()
```

[Разбор связанной реализации](symbols-0591.md#sym-590132)

<a id="sym-590144"></a>

## FAppleARKitModule::GetARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 15 · prototype

```
TSharedPtr<class FAppleARKitSystem,ESPMode::ThreadSafe> FAppleARKitModule::GetARKitSystem()
```

[Разбор связанной реализации](symbols-0591.md#sym-590133)

<a id="sym-590145"></a>

## FAppleARKitModule::GetModuleKeyName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 17 · prototype

```
FString FAppleARKitModule::GetModuleKeyName() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590134)

<a id="sym-590146"></a>

## FAppleARKitModule::StartupModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 19 · prototype

```
void FAppleARKitModule::StartupModule()
```

[Разбор связанной реализации](symbols-0591.md#sym-590135)

<a id="sym-590147"></a>

## FAppleARKitModule::ShutdownModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 21 · prototype

```
void FAppleARKitModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0591.md#sym-590137)

<a id="sym-590148"></a>

## FAppleARKitModule::PreExit

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 23 · prototype

```
void FAppleARKitModule::PreExit()
```

[Разбор связанной реализации](symbols-0591.md#sym-590136)

<a id="sym-590149"></a>

## FAppleARKitModule::PostEngineInit

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 26 · prototype

```
void FAppleARKitModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0591.md#sym-590138)

<a id="sym-590150"></a>

## FAppleARKitModule::RegisterSettings

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 27 · prototype

```
void FAppleARKitModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0591.md#sym-590139)

<a id="sym-590151"></a>

## FAppleARKitModule::UnregisterSettings

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 28 · prototype

```
void FAppleARKitModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0591.md#sym-590140)

<a id="sym-590152"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitModule.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAppleARKit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-590153"></a>

## CFRelease

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSessionDelegate.cpp, строка 40 · prototype

```
CFRelease(_metalTextureCache)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-0591.md#sym-590108)

<a id="sym-590154"></a>

## CFRetain

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSessionDelegate.cpp, строка 46 · prototype

```
CFRetain(_metalTextureCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-590155"></a>

## __anond9c07e7e0102

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSessionDelegate.cpp, строка 64 · function

```
__anond9c07e7e0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [self, Camera]
65 Объявляет — FScopeLock ScopeLock(&CameraUVsLock);
66 Вызывает Camera->GetPassthroughCameraUVs_RenderThread(PassthroughCameraUVs)
```

<a id="sym-590156"></a>

## ENQUEUE_RENDER_COMMAND

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSessionDelegate.cpp, строка 63 · prototype

```
ENQUEUE_RENDER_COMMAND(UpdateCameraUVsCommand)
```

[Одноимённые определения макроса](macros.md#macro-506)

<a id="sym-590157"></a>

## AppleARKitFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSessionDelegate.cpp, строка 82 · prototype

```
TSharedPtr<FAppleARKitFrame,ESPMode::ThreadSafe> AppleARKitFrame(new FAppleARKitFrame (frame,MinCameraUV,MaxCameraUV,_metalTextureCache))
```

Комментарий исходника

```
Bundle results into FAppleARKitFrame
```

<a id="sym-590158"></a>

## SetThreadPriority

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 86 · function

```
void SetThreadPriority(int32 Priority)
```

AST · строки 86–99

```
88 Объявляет — struct sched_param Sched;
89 Вызывает FMemory::Memzero(&Sched, sizeof(struct sched_param))
92 Объявляет — int32 CurrentPolicy = SCHED_RR;
93 Вызывает pthread_getschedparam(pthread_self(), &CurrentPolicy, &Sched)
96 Объявляет — int32 Policy = SCHED_FIFO;
97 Записывает в Sched.sched_priority значение Priority
98 Вызывает pthread_setschedparam(pthread_self(), Policy, &Sched)
```

<a id="sym-590159"></a>

## SetThreadPriority

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 101 · function

```
void SetThreadPriority(int32 Priority)
```

AST · строки 101–104

```
102 Пустое тело функции.
```

<a id="sym-590160"></a>

## FAppleARKitXRCamera::FAppleARKitXRCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 114 · function

```
FAppleARKitXRCamera::FAppleARKitXRCamera(const FAutoRegister & AutoRegister,FAppleARKitSystem & InTrackingSystem,int32 InDeviceId)
```

AST · строки 114–117

```
115 Инициализирует — : FDefaultXRCamera( AutoRegister, &InTrackingSystem, InDeviceId ) , ARKitSystem( InTrackingSystem )
117 Пустое тело функции.
```

<a id="sym-590161"></a>

## FAppleARKitXRCamera::AdjustThreadPriority

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 119 · function

```
void FAppleARKitXRCamera::AdjustThreadPriority(int32 NewPriority)
```

Передаёт управление ThreadPriority.Set с аргументами NewPriority. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает ThreadPriority.Set(NewPriority)
```

<a id="sym-590162"></a>

## FAppleARKitXRCamera::GetOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 124 · function

```
FAppleARKitVideoOverlay & FAppleARKitXRCamera::GetOverlay()
```

Границы Ctags · строки 124–124

```
124 Возвращает VideoOverlay
```

<a id="sym-590163"></a>

## FAppleARKitXRCamera::OverrideFOV

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 128 · function

```
void FAppleARKitXRCamera::OverrideFOV(float & InOutFOV)
```

AST · строки 128–146

```
131 Вызывает ensure(IsInGameThread())
132 Объявляет — const bool bShouldOverrideFOV = ARKitSystem.GetARCompositionComponent()->GetSessionConfig().ShouldRenderCameraOverlay();
133 Если (bShouldOverrideFOV && ARKitSystem.GameThreadFrame.IsValid())
135   Если (ARKitSystem.DeviceOrientation == EDeviceScreenOrientation::Portrait || ARKitSystem.DeviceOrientation == EDeviceScreenOrientation::PortraitUpsideDown)
138     Записывает в InOutFOV значение ARKitSystem.GameThreadFrame->Camera.GetVerticalFieldOfViewForScreen(EAppleARKitBackgroundFitMode::Fill)
140   Иначе
143     Записывает в InOutFOV значение ARKitSystem.GameThreadFrame->Camera.GetHorizontalFieldOfViewForScreen(EAppleARKitBackgroundFitMode::Fill)
```

<a id="sym-590164"></a>

## FAppleARKitXRCamera::SetupView

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 148 · function

```
void FAppleARKitXRCamera::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

Передаёт управление FDefaultXRCamera::SetupView с аргументами InViewFamily, InView. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает FDefaultXRCamera::SetupView(InViewFamily, InView)
```

<a id="sym-590165"></a>

## FAppleARKitXRCamera::SetupViewProjectionMatrix

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 153 · function

```
void FAppleARKitXRCamera::SetupViewProjectionMatrix(FSceneViewProjectionData & InOutProjectionData)
```

AST · строки 153–159

```
155 Если (ARKitSystem.GameThreadFrame.IsValid())
157   Вызывает ARKitSystem.GameThreadFrame->Camera.GetViewProjectionMatrix(ARKitSystem.DeviceOrientation, InOutProjectionData)
```

<a id="sym-590166"></a>

## FAppleARKitXRCamera::BeginRenderViewFamily

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 161 · function

```
void FAppleARKitXRCamera::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

Передаёт управление FDefaultXRCamera::BeginRenderViewFamily с аргументами InViewFamily. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает FDefaultXRCamera::BeginRenderViewFamily(InViewFamily)
```

<a id="sym-590167"></a>

## FAppleARKitXRCamera::PreRenderView_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 166 · function

```
void FAppleARKitXRCamera::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 166–175

```
169 Если (LastThreadPriority.GetValue() != ThreadPriority.GetValue())
171   Вызывает SetThreadPriority(ThreadPriority.GetValue())
172   Вызывает LastThreadPriority.Set(ThreadPriority.GetValue())
174 Вызывает FDefaultXRCamera::PreRenderView_RenderThread(GraphBuilder, InView)
```

<a id="sym-590168"></a>

## FAppleARKitXRCamera::PreRenderViewFamily_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 177 · function

```
void FAppleARKitXRCamera::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 177–186

```
181 Объявляет — FScopeLock ScopeLock(&ARKitSystem.FrameLock);
182 Записывает в ARKitSystem.RenderThreadFrame значение ARKitSystem.LastReceivedFrame
185 Вызывает FDefaultXRCamera::PreRenderViewFamily_RenderThread(GraphBuilder, InViewFamily)
```

<a id="sym-590169"></a>

## FAppleARKitXRCamera::SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 189 · function

```
FPostBasePassViewExtensionParameters, FAppleARKitXRCamera::SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSceneTextureUniformParameters,SceneTextures)
```

Границы Ctags · строки 189–206

```
195 Если (ARKitSystem.RenderThreadFrame.IsValid())
197   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FPostBasePassViewExtensionParameters>();
198   Записывает в PassParameters->RenderTargets значение RenderTargets
199   Записывает в PassParameters->SceneTextures значение SceneTextures
201   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("RenderVideoOverlay_RenderThread"), PassParameters, ERDGPassFlags::Raster, [this, &InView](FRHICommandListImmediate& RHICmdList) { VideoOverlay.RenderVideoOverlay_RenderThread(RHICmdList, InView, *ARKitSystem.RenderThreadFrame, ARKitSystem.GetWorldToMetersScale()); })
```

<a id="sym-590170"></a>

## FAppleARKitXRCamera::SHADER_PARAMETER_RDG_UNIFORM_BUFFER::__anon9d0326a40102

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 202 · function

```
FAppleARKitXRCamera::SHADER_PARAMETER_RDG_UNIFORM_BUFFER::__anon9d0326a40102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [this, &InView]
203 Вызывает VideoOverlay.RenderVideoOverlay_RenderThread(RHICmdList, InView, *ARKitSystem.RenderThreadFrame, ARKitSystem.GetWorldToMetersScale())
```

<a id="sym-590171"></a>

## FAppleARKitXRCamera::PostRenderBasePassMobile_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 208 · function

```
void FAppleARKitXRCamera::PostRenderBasePassMobile_RenderThread(FRHICommandList & RHICmdList,FSceneView & InView)
```

AST · строки 208–214

```
210 Если (ARKitSystem.RenderThreadFrame.IsValid())
212   Вызывает VideoOverlay.RenderVideoOverlay_RenderThread(RHICmdList, InView, *ARKitSystem.RenderThreadFrame, ARKitSystem.GetWorldToMetersScale())
```

<a id="sym-590172"></a>

## FAppleARKitXRCamera::GetPassthroughCameraUVs_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 216 · function

```
bool FAppleARKitXRCamera::GetPassthroughCameraUVs_RenderThread(TArray<FVector2D> & OutUVs)
```

Возвращает результат VideoOverlay.GetPassthroughCameraUVs_RenderThread с аргументами OutUVs, ARKitSystem.DeviceOrientation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает VideoOverlay.GetPassthroughCameraUVs_RenderThread(OutUVs, ARKitSystem.DeviceOrientation)
```

<a id="sym-590173"></a>

## FAppleARKitXRCamera::IsActiveThisFrame_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 221 · function

```
bool FAppleARKitXRCamera::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 221–240

```
225 Вызывает FDefaultXRCamera::IsActiveThisFrame_Internal(Context)
229 Объявляет — const bool bRenderOverlay = ARKitSystem.OnGetARSessionStatus().Status == EARSessionStatus::Running && ARKitSystem.GetARCompositionComponent()->GetSessionConfig().ShouldRenderCameraOverlay();
233 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
234   Если (FAppleARKitAvailability::SupportsARKit10())
236     Возвращает bRenderOverlay
239 Возвращает false
```

<a id="sym-590174"></a>

## FAppleARKitSystem::FAppleARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 256 · function

```
FAppleARKitSystem::FAppleARKitSystem()
```

AST · строки 256–273

```
257 Инициализирует — : FXRTrackingSystemBase(this) , DeviceOrientation(EDeviceScreenOrientation::Unknown) , DerivedTrackingToUnrealRotation(FRotator::ZeroRotator) , LightEstimate(nullptr) , CameraDepth(nullptr) , LastTrackedGeometry_DebugId(0) , PoseTrackingARLiveLink(nullptr) , TimecodeProvider(nullptr)
267 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
268   Вызывает IAppleImageUtilsPlugin::Load()
271 Записывает в SpawnARActorDelegateHandle значение UARLifeCycleComponent::OnSpawnARActorDelegate.AddRaw(this, &FAppleARKitSystem::OnSpawnARActor)
272 Вызывает IModularFeatures::Get().RegisterModularFeature(UARKitGeoTrackingSupport::GetModularFeatureName(), GetMutableDefault<UARKitGeoTrackingSupport>())
```

<a id="sym-590175"></a>

## FAppleARKitSystem::~FAppleARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 275 · function

```
FAppleARKitSystem::~FAppleARKitSystem()
```

AST · строки 275–279

```
277 Вызывает IModularFeatures::Get().UnregisterModularFeature(UARKitGeoTrackingSupport::GetModularFeatureName(), GetMutableDefault<UARKitGeoTrackingSupport>())
278 Вызывает UARLifeCycleComponent::OnSpawnARActorDelegate.Remove(SpawnARActorDelegateHandle)
```

<a id="sym-590176"></a>

## FAppleARKitSystem::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 281 · function

```
void FAppleARKitSystem::Shutdown()
```

AST с фрагментами · строки 281–305

```
283 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
284   Если (Session != nullptr)
286     Записывает в FaceARSupport значение nullptr
287     Записывает в PoseTrackingARLiveLink значение nullptr
288     Фрагмент с неоднозначным синтаксисом — [Session pause]
288     Операция — ;
289     Записывает в Session.delegate значение nullptr
290     Фрагмент с неоднозначным синтаксисом — [Session release]
290     Операция — ;
291     Записывает в Session значение nullptr
295 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
296   Фрагмент с неоднозначным синтаксисом — [CoachingOverlay release]
296   Операция — ;
297   Записывает в CoachingOverlay значение nullptr
300 Записывает в CameraDepth значение nullptr
301 Записывает в CameraImage значение nullptr
303 Записывает в SceneDepthMap значение nullptr
304 Записывает в SceneDepthConfidenceMap значение nullptr
```

<a id="sym-590177"></a>

## FAppleARKitSystem::IsARAvailable

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 307 · function

```
bool FAppleARKitSystem::IsARAvailable() const
```

AST · строки 307–314

```
309 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
310   Возвращает FAppleARKitAvailability::SupportsARKit10()
311   Ветка препроцессора — #else
312     Возвращает false
```

<a id="sym-590178"></a>

## GetModularInterface

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 317 · function

```
T * GetModularInterface()
```

AST · строки 317–324

```
319 Если (auto Implementation = IModularFeatures::Get().GetModularFeatureImplementation(T::GetModularFeatureName(), 0))
321   Возвращает static_cast<T*>(Implementation)
323 Возвращает nullptr
```

<a id="sym-590179"></a>

## FAppleARKitSystem::CheckForFaceARSupport

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 326 · function

```
void FAppleARKitSystem::CheckForFaceARSupport(UARSessionConfig * InSessionConfig)
```

AST · строки 326–338

```
328 Если (InSessionConfig->GetSessionType() != EARSessionType::Face)
331   Записывает в FaceARSupport значение nullptr
332   Завершает вызов без значения
336 Записывает в FaceARSupport значение GetModularInterface<IAppleARKitFaceSupport>()
337 Вызывает ensureAlwaysMsgf(FaceARSupport, TEXT("Face AR session has been requested but the face ar plugin is not enabled"))
```

<a id="sym-590180"></a>

## FAppleARKitSystem::CheckForPoseTrackingARLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 340 · function

```
void FAppleARKitSystem::CheckForPoseTrackingARLiveLink(UARSessionConfig * InSessionConfig)
```

AST · строки 340–353

```
342 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
343   Если (InSessionConfig->GetSessionType() != EARSessionType::PoseTracking)
346     Записывает в PoseTrackingARLiveLink значение nullptr
347     Завершает вызов без значения
350   Записывает в PoseTrackingARLiveLink значение GetModularInterface<IAppleARKitPoseTrackingLiveLink>()
351   Вызывает ensureAlwaysMsgf(PoseTrackingARLiveLink, TEXT("Body Tracking AR session has been requested but the body tracking ar plugin is not enabled"))
```

<a id="sym-590181"></a>

## FAppleARKitSystem::GetSystemName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 355 · function

```
FName FAppleARKitSystem::GetSystemName() const
```

AST · строки 355–359

```
357 Объявляет — static const FName AppleARKitSystemName(TEXT("AppleARKit"));
358 Возвращает AppleARKitSystemName
```

<a id="sym-590182"></a>

## FAppleARKitSystem::GetXRSystemFlags

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 361 · function

```
int32 FAppleARKitSystem::GetXRSystemFlags() const
```

AST · строки 361–364

```
363 Возвращает EXRSystemFlags::IsAR | EXRSystemFlags::IsTablet
```

<a id="sym-590183"></a>

## FAppleARKitSystem::GetCurrentPose

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 367 · function

```
bool FAppleARKitSystem::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 367–391

```
369 Если (DeviceId == IXRTrackingSystem::HMDDeviceId && GameThreadFrame.IsValid() && IsHeadTrackingAllowed())
376   Объявляет — FTransform CurrentTransform(GameThreadFrame->Camera.Orientation, GameThreadFrame->Camera.Translation);
377   Записывает в CurrentTransform значение FTransform(DerivedTrackingToUnrealRotation) * CurrentTransform
378   Обновляет CurrentTransform операцией *= с GetARCompositionComponent()->GetAlignmentTransform()
382   Записывает в OutOrientation значение CurrentTransform.GetRotation()
383   Записывает в OutPosition значение CurrentTransform.GetLocation()
385   Возвращает true
387 Иначе
389   Возвращает false
```

<a id="sym-590184"></a>

## FAppleARKitSystem::GetVersionString

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 393 · function

```
FString FAppleARKitSystem::GetVersionString() const
```

Возвращает результат TEXT с аргументами "AppleARKit - V1.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает TEXT("AppleARKit - V1.0")
```

<a id="sym-590185"></a>

## FAppleARKitSystem::EnumerateTrackedDevices

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 399 · function

```
bool FAppleARKitSystem::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 399–408

```
401 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
403   Объявляет — static const int32 DeviceId = IXRTrackingSystem::HMDDeviceId;
404   Вызывает OutDevices.Add(DeviceId)
405   Возвращает true
407 Возвращает false
```

<a id="sym-590186"></a>

## FAppleARKitSystem::CalcTrackingToWorldRotation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 410 · function

```
void FAppleARKitSystem::CalcTrackingToWorldRotation()
```

AST · строки 410–459

```
413 Записывает в DerivedTrackingToUnrealRotation значение FRotator::ZeroRotator
415 Объявляет — const EARWorldAlignment WorldAlignment = GetARCompositionComponent()->GetSessionConfig().GetWorldAlignment();
416 Если (WorldAlignment == EARWorldAlignment::Gravity || WorldAlignment == EARWorldAlignment::GravityAndHeading)
418   Выбор ветви — switch (DeviceOrientation)
420     Ветка EDeviceScreenOrientation::Portrait
421       Записывает в DerivedTrackingToUnrealRotation значение FRotator(0.0f, 0.0f, -90.0f)
422       Выходит из ближайшего цикла или switch — break;
424     Ветка EDeviceScreenOrientation::PortraitUpsideDown
425       Записывает в DerivedTrackingToUnrealRotation значение FRotator(0.0f, 0.0f, 90.0f)
426       Выходит из ближайшего цикла или switch — break;
428     Ветка default
429     Ветка EDeviceScreenOrientation::LandscapeRight
430       Выходит из ближайшего цикла или switch — break;
432     Ветка EDeviceScreenOrientation::LandscapeLeft
433       Записывает в DerivedTrackingToUnrealRotation значение FRotator(0.0f, 0.0f, 180.0f)
434       Выходит из ближайшего цикла или switch — break;
438 Иначе
440   Выбор ветви — switch (DeviceOrientation)
442     Ветка EDeviceScreenOrientation::Portrait
443       Записывает в DerivedTrackingToUnrealRotation значение FRotator(0.0f, 0.0f, 90.0f)
444       Выходит из ближайшего цикла или switch — break;
446     Ветка EDeviceScreenOrientation::PortraitUpsideDown
447       Записывает в DerivedTrackingToUnrealRotation значение FRotator(0.0f, 0.0f, -90.0f)
448       Выходит из ближайшего цикла или switch — break;
450     Ветка default
451     Ветка EDeviceScreenOrientation::LandscapeLeft
452       Записывает в DerivedTrackingToUnrealRotation значение FRotator(0.0f, 0.0f, -180.0f)
453       Выходит из ближайшего цикла или switch — break;
455     Ветка EDeviceScreenOrientation::LandscapeRight
456       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-590187"></a>

## UpdateCameraImageFromPixelBuffer

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 462 · function

```
void UpdateCameraImageFromPixelBuffer(UAppleARKitTextureCameraImage * & CameraImage,CVPixelBufferRef Buffer,EARTextureType TextureType,double Timestamp,EPixelFormat PixelFormat,const CFStringRef ColorSpace=kCGColorSpaceGenericRGBLinear,FImageBlurParams BlurParam={})
```

AST · строки 462–475

```
464 Если (!Buffer)
466   Завершает вызов без значения
469 Если (!CameraImage)
471   Записывает в CameraImage значение UARTexture::CreateARTexture<UAppleARKitTextureCameraImage>(TextureType)
474 Вызывает CameraImage->UpdateCameraImage(Timestamp, Buffer, PixelFormat, ColorSpace, BlurParam)
```

<a id="sym-590188"></a>

## FAppleARKitSystem::UpdateFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 478 · function

```
void FAppleARKitSystem::UpdateFrame()
```

AST · строки 478–513

```
480 Объявляет — FScopeLock ScopeLock( &FrameLock );
482 Если (!GameThreadFrame.IsValid() || !LastReceivedFrame.IsValid() || GameThreadFrame->Timestamp < LastReceivedFrame->Timestamp)
485   Записывает в GameThreadFrame значение LastReceivedFrame
486   Если (GameThreadFrame.IsValid())
488     Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
489       Если (GameThreadFrame->CameraDepth != nullptr)
492         Вызывает CameraDepth->Init(FPlatformTime::Seconds(), GameThreadFrame->CameraDepth)
496     Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
497       Если (FAppleARKitAvailability::SupportsARKit40() && GameThreadFrame->SceneDepth)
499         Объявляет — FImageBlurParams BlurParam = { SceneDepthBufferBlurAmount, SceneDepthBufferSizeScale };
500         Вызывает UpdateCameraImageFromPixelBuffer(MutableView(SceneDepthMap), GameThreadFrame->SceneDepth.depthMap, EARTextureType::SceneDepthMap, GameThreadFrame->Timestamp, PF_R32_FLOAT, kCGColorSpaceGenericRGBLinear, BlurParam)
503         Вызывает UpdateCameraImageFromPixelBuffer(MutableView(SceneDepthConfidenceMap), GameThreadFrame->SceneDepth.confidenceMap, EARTextureType::SceneDepthConfidenceMap, GameThreadFrame->Timestamp, PF_G8, kCGColorSpaceSRGB, BlurParam)
505         Если (FAppleARKitXRCamera* Camera = GetARKitXRCamera())
507           Вызывает Camera->GetOverlay().UpdateSceneDepthTextures(SceneDepthMap, SceneDepthConfidenceMap)
```

<a id="sym-590189"></a>

## FAppleARKitSystem::ResetOrientationAndPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 515 · function

```
void FAppleARKitSystem::ResetOrientationAndPosition(float Yaw)
```

AST · строки 515–518

```
516 Пустое тело функции.
```

<a id="sym-590190"></a>

## FAppleARKitSystem::IsHeadTrackingAllowed

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 520 · function

```
bool FAppleARKitSystem::IsHeadTrackingAllowed() const
```

AST · строки 520–540

```
524 Объявляет — const bool bEnableCameraTracking = OnGetARSessionStatus().Status == EARSessionStatus::Running && GetARCompositionComponent()->GetSessionConfig().ShouldEnableCameraTracking();
528 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
529   Если (FAppleARKitAvailability::SupportsARKit10())
531     Возвращает bEnableCameraTracking
533   Иначе
535     Возвращает false
537   Ветка препроцессора — #else
538     Возвращает false
```

<a id="sym-590191"></a>

## FAppleARKitSystem::GetXRCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 542 · function

```
TSharedPtr<class IXRCamera,ESPMode::ThreadSafe> FAppleARKitSystem::GetXRCamera(int32 DeviceId)
```

AST · строки 542–552

```
545 Если (!XRCamera.IsValid() && IsInGameThread())
547   Объявляет — TSharedRef<FAppleARKitXRCamera, ESPMode::ThreadSafe> NewCamera = FSceneViewExtensions::NewExtension<FAppleARKitXRCamera>(*this, DeviceId);
548   Записывает в XRCamera значение NewCamera
551 Возвращает XRCamera
```

<a id="sym-590192"></a>

## FAppleARKitSystem::GetARKitXRCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 554 · function

```
FAppleARKitXRCamera * FAppleARKitSystem::GetARKitXRCamera()
```

AST · строки 554–557

```
556 Возвращает (FAppleARKitXRCamera*)GetXRCamera(0).Get()
```

<a id="sym-590193"></a>

## FAppleARKitSystem::GetWorldToMetersScale

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 559 · function

```
float FAppleARKitSystem::GetWorldToMetersScale() const
```

AST · строки 559–563

```
562 Возвращает 100.0f
```

<a id="sym-590194"></a>

## FAppleARKitSystem::OnBeginRendering_GameThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 565 · function

```
void FAppleARKitSystem::OnBeginRendering_GameThread(FSceneViewFamily & InViewFamily)
```

Передаёт управление UpdateFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает UpdateFrame()
```

<a id="sym-590195"></a>

## FAppleARKitSystem::OnStartGameFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 570 · function

```
bool FAppleARKitSystem::OnStartGameFrame(FWorldContext & WorldContext)
```

AST · строки 570–592

```
572 Вызывает FXRTrackingSystemBase::OnStartGameFrame(WorldContext)
574 Вызывает RefreshTrackingToWorldTransform(WorldContext)
576 Если (GameThreadFrame.IsValid())
578   Если (GameThreadFrame->LightEstimate.bIsValid)
580     Объявляет — UARBasicLightEstimate* NewLightEstimate = NewObject<UARBasicLightEstimate>();
581     Вызывает NewLightEstimate->SetLightEstimate( GameThreadFrame->LightEstimate.AmbientIntensity, GameThreadFrame->LightEstimate.AmbientColorTemperatureKelvin)
582     Записывает в LightEstimate значение NewLightEstimate
584   Иначе
586     Записывает в LightEstimate значение nullptr
591 Возвращает true
```

<a id="sym-590196"></a>

## FAppleARKitSystem::GetARSessionRawPointer

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 594 · function

```
void * FAppleARKitSystem::GetARSessionRawPointer()
```

AST · строки 594–601

```
596 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
597   Возвращает static_cast<void*>(Session)
599 Вызывает ensureAlwaysMsgf(false, TEXT("FAppleARKitSystem::GetARSessionRawPointer is unimplemented on current platform."))
600 Возвращает nullptr
```

<a id="sym-590197"></a>

## FAppleARKitSystem::GetGameThreadARFrameRawPointer

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 603 · function

```
void * FAppleARKitSystem::GetGameThreadARFrameRawPointer()
```

AST · строки 603–617

```
605 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
606   Если (GameThreadFrame.IsValid())
608     Возвращает GameThreadFrame->NativeFrame
610   Иначе
612     Возвращает nullptr
615 Вызывает ensureAlwaysMsgf(false, TEXT("FAppleARKitSystem::GetARGameThreadFrameRawPointer is unimplemented on current platform."))
616 Возвращает nullptr
```

<a id="sym-590198"></a>

## FAppleARKitSystem::OnARSystemInitialized

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 625 · function

```
void FAppleARKitSystem::OnARSystemInitialized()
```

Передаёт управление FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.AddThreadSafeSP с аргументами this, &FAppleARKitSystem::OrientationChanged. Сам вызов записан как отдельная инструкция.

AST · строки 625–629

```
628 Вызывает FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.AddThreadSafeSP(this, &FAppleARKitSystem::OrientationChanged)
```

<a id="sym-590199"></a>

## FAppleARKitSystem::OnGetTrackingQuality

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 631 · function

```
EARTrackingQuality FAppleARKitSystem::OnGetTrackingQuality() const
```

AST · строки 631–636

```
633 Возвращает GameThreadFrame.IsValid() ? GameThreadFrame->Camera.TrackingQuality : EARTrackingQuality::NotTracking
```

<a id="sym-590200"></a>

## FAppleARKitSystem::OnGetTrackingQualityReason

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 638 · function

```
EARTrackingQualityReason FAppleARKitSystem::OnGetTrackingQualityReason() const
```

AST · строки 638–643

```
640 Возвращает GameThreadFrame.IsValid() ? GameThreadFrame->Camera.TrackingQualityReason : EARTrackingQualityReason::None
```

<a id="sym-590201"></a>

## FAppleARKitSystem::OnStartARSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 645 · function

```
void FAppleARKitSystem::OnStartARSession(UARSessionConfig * SessionConfig)
```

Передаёт управление Run с аргументами SessionConfig. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает Run(SessionConfig)
```

<a id="sym-590202"></a>

## FAppleARKitSystem::OnPauseARSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 650 · function

```
void FAppleARKitSystem::OnPauseARSession()
```

AST · строки 650–653

```
652 Вызывает ensureAlwaysMsgf(false, TEXT("FAppleARKitSystem::OnPauseARSession() is unimplemented."))
```

<a id="sym-590203"></a>

## FAppleARKitSystem::OnStopARSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 655 · function

```
void FAppleARKitSystem::OnStopARSession()
```

AST · строки 655–659

```
657 Вызывает Pause()
658 Вызывает ClearTrackedGeometries()
```

<a id="sym-590204"></a>

## FAppleARKitSystem::OnGetARSessionStatus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 661 · function

```
FARSessionStatus FAppleARKitSystem::OnGetARSessionStatus() const
```

AST · строки 661–666

```
663 Возвращает IsRunning() ? FARSessionStatus(EARSessionStatus::Running) : FARSessionStatus(EARSessionStatus::NotStarted)
```

<a id="sym-590205"></a>

## FAppleARKitSystem::OnSetAlignmentTransform

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 668 · function

```
void FAppleARKitSystem::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

AST · строки 668–684

```
670 Объявляет — const FTransform& NewAlignmentTransform = InAlignmentTransform;
673 Цикл — for (auto GeoIt= TrackedGeometryGroups.CreateIterator(); GeoIt; ++GeoIt)
675   Вызывает check(GeoIt.Value().TrackedGeometry)
676   Вызывает GeoIt.Value().TrackedGeometry->UpdateAlignmentTransform(NewAlignmentTransform)
680 Перебор — for (UARPin* Pin : Pins)
682   Вызывает Pin->UpdateAlignmentTransform(NewAlignmentTransform)
```

<a id="sym-590206"></a>

## IsHitInRange

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 686 · function

```
bool IsHitInRange(float UnrealHitDistance)
```

AST · строки 686–690

```
689 Возвращает 20.0f < UnrealHitDistance && UnrealHitDistance < 500.0f
```

<a id="sym-590207"></a>

## FindGeometryFromAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 694 · function

```
UARTrackedGeometry * FindGeometryFromAnchor(ARAnchor * InAnchor,TMap<FGuid,FTrackedGeometryGroup> & Geometries)
```

AST · строки 694–707

```
696 Если (InAnchor != NULL)
698   Объявляет — const FGuid AnchorGUID = FAppleARKitConversion::ToFGuid( InAnchor.identifier );
699   Объявляет — FTrackedGeometryGroup* Result = Geometries.Find(AnchorGUID);
700   Если (Result != nullptr)
702     Возвращает Result->TrackedGeometry
706 Возвращает nullptr
```

<a id="sym-590208"></a>

## FAppleARKitSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 711 · function

```
TArray<FARTraceResult> FAppleARKitSystem::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

AST с фрагментами · строки 711–827

```
713 Объявляет — const float WorldToMetersScale = GetWorldToMetersScale();
714 Объявляет — TArray<FARTraceResult> Results;
717 Если (IsRunning())
719   Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
721     Объявляет — TSharedPtr<FARSupportInterface , ESPMode::ThreadSafe> This = GetARCompositionComponent();
723     Фрагмент с неоднозначным синтаксисом — @
723     Операция — autoreleasepool { // Perform a hit test on the Session's last frame ARFrame* HitTestFrame = Session.currentFrame
727     Если (HitTestFrame)
729       Вызывает Results.Reserve(8)
732       Объявляет — FVector2D NormalizedImagePosition = FAppleARKitCamera( HitTestFrame.camera ).GetImageCoordinateForScreenPosition( ScreenCoord, EAppleARKitBackgroundFitMode::Fill );
733       Выбор ветви — switch (DeviceOrientation)
735         Ветка EDeviceScreenOrientation::Portrait
736           Записывает в NormalizedImagePosition значение FVector2D( NormalizedImagePosition.Y, 1.0f - NormalizedImagePosition.X )
737           Выходит из ближайшего цикла или switch — break;
739         Ветка EDeviceScreenOrientation::PortraitUpsideDown
740           Записывает в NormalizedImagePosition значение FVector2D( 1.0f - NormalizedImagePosition.Y, NormalizedImagePosition.X )
741           Выходит из ближайшего цикла или switch — break;
743         Ветка default
744         Ветка EDeviceScreenOrientation::LandscapeRight
745           Выходит из ближайшего цикла или switch — break;
747         Ветка EDeviceScreenOrientation::LandscapeLeft
748           Записывает в NormalizedImagePosition значение FVector2D(1.0f, 1.0f) - NormalizedImagePosition
749           Выходит из ближайшего цикла или switch — break;
750       Операция — ;
755       Если (!!(TraceChannels & EARLineTraceChannels::PlaneUsingExtent) || !!(TraceChannels & EARLineTraceChannels::PlaneUsingBoundaryPolygon))
758         Объявляет — ARRaycastQuery* RaycastQuery = [HitTestFrame raycastQueryFromPoint: CGPointMake(NormalizedImagePosition.X, NormalizedImagePosition.Y) allowingTarget: ARRaycastTarget::ARRaycastTargetExistingPlaneGeometry alignment: ARRaycastTargetAlignment::ARRaycastTargetAlignmentAny]; NSArray< ARRaycastResult* >* PlaneHitTestResults = [Session raycast: RaycastQuery]; for (ARRaycastResult* HitTestResult in PlaneHitTestResults ) { FVector CameraPos = FAppleARKitConversion::ToFTransform(HitTestFrame.camera.transform).GetTranslation(); FVector IntersectionPos = FAppleARKitConversion::ToFTransform(HitTestResult.worldTransform).GetTranslation(); const float UnrealHitDistance = FVector::Dist(CameraPos, IntersectionPos); if ( IsHitInRange( UnrealHitDistance ) ) { // Hit result has passed and above filtering, add it to the list // Convert to Unreal's Hit Test result format Results.Add(FARTraceResult(This, UnrealHitDistance, EARLineTraceChannels::PlaneUsingExtent, FAppleARKitConversion::ToFTransform(HitTestResult.worldTransform), FindGeometryFromAnchor(HitTestResult.anchor, TrackedGeometryGroups))); } }
775       Если (!!(TraceChannels & EARLineTraceChannels::GroundPlane))
777         Объявляет — ARRaycastQuery* RaycastQuery = [HitTestFrame raycastQueryFromPoint : CGPointMake(NormalizedImagePosition.X, NormalizedImagePosition.Y) allowingTarget : ARRaycastTarget::ARRaycastTargetExistingPlaneInfinite alignment : ARRaycastTargetAlignment::ARRaycastTargetAlignmentHorizontal]; NSArray< ARRaycastResult* >* PlaneHitTestResults = [Session raycast : RaycastQuery]; for (ARRaycastResult* HitTestResult in PlaneHitTestResults ) { FVector CameraPos = FAppleARKitConversion::ToFTransform(HitTestFrame.camera.transform).GetTranslation(); FVector IntersectionPos = FAppleARKitConversion::ToFTransform(HitTestResult.worldTransform).GetTranslation(); const float UnrealHitDistance = FVector::Dist(CameraPos, IntersectionPos); if ( IsHitInRange( UnrealHitDistance ) ) { // Hit result has passed and above filtering, add it to the list // Convert to Unreal's Hit Test result format Results.Add(FARTraceResult(This, UnrealHitDistance, EARLineTraceChannels::GroundPlane, FAppleARKitConversion::ToFTransform(HitTestResult.worldTransform), FindGeometryFromAnchor(HitTestResult.anchor, TrackedGeometryGroups))); } }
794       Если (!!(TraceChannels & EARLineTraceChannels::FeaturePoint))
798         Объявляет — ARRaycastQuery* RaycastQuery = [HitTestFrame raycastQueryFromPoint : CGPointMake(NormalizedImagePosition.X, NormalizedImagePosition.Y) allowingTarget : ARRaycastTarget::ARRaycastTargetEstimatedPlane alignment : ARRaycastTargetAlignment::ARRaycastTargetAlignmentAny]; NSArray< ARRaycastResult* >*PlaneHitTestResults = [Session raycast : RaycastQuery]; for (ARRaycastResult* HitTestResult in PlaneHitTestResults) { FVector CameraPos = FAppleARKitConversion::ToFTransform(HitTestFrame.camera.transform).GetTranslation(); FVector IntersectionPos = FAppleARKitConversion::ToFTransform(HitTestResult.worldTransform).GetTranslation(); const float UnrealHitDistance = FVector::Dist(CameraPos, IntersectionPos); if ( IsHitInRange( UnrealHitDistance ) ) { // Hit result has passed and above filtering, add it to the list // Convert to Unreal's Hit Test result format Results.Add( FARTraceResult( This, UnrealHitDistance, EARLineTraceChannels::FeaturePoint, FAppleARKitConversion::ToFTransform( HitTestResult.worldTransform ), FindGeometryFromAnchor(HitTestResult.anchor, TrackedGeometryGroups) ) ); } }
814     Фрагмент с неоднозначным синтаксисом — }
818 Если (Results.Num() > 1)
820   Вызывает Results.Sort([](const FARTraceResult& A, const FARTraceResult& B) { return A.GetDistanceFromCamera() < B.GetDistanceFromCamera(); })
826 Возвращает Results
```

<a id="sym-590209"></a>

## FAppleARKitSystem::OnLineTraceTrackedObjects::__anon9d0326a40202

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 821 · function

```
FAppleARKitSystem::OnLineTraceTrackedObjects::__anon9d0326a40202(const FARTraceResult& A, const FARTraceResult& B)
```

Лямбда AST · строки 821–823

```
820 Захват лямбды — []
822 Возвращает A.GetDistanceFromCamera() < B.GetDistanceFromCamera()
```

<a id="sym-590210"></a>

## FAppleARKitSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 829 · function

```
TArray<FARTraceResult> FAppleARKitSystem::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

AST с фрагментами · строки 829–834

```
831 Операция — UE_LOGF(LogAppleARKit, Warning, "FAppleARKitSystem::OnLineTraceTrackedObjects(Start, End, TraceChannels) is currently unsupported.  No results will be returned.") TArray<FARTraceResult> EmptyResults
833 Возвращает EmptyResults
```

<a id="sym-590211"></a>

## FAppleARKitSystem::OnGetAllTrackedGeometries

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 836 · function

```
TArray<UARTrackedGeometry * > FAppleARKitSystem::OnGetAllTrackedGeometries() const
```

AST · строки 836–847

```
838 Объявляет — TArray<UARTrackedGeometry*> Geometries;
841 Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateConstIterator(); GeoIt; ++GeoIt)
843   Вызывает Geometries.Add(GeoIt.Value().TrackedGeometry)
846 Возвращает Geometries
```

<a id="sym-590212"></a>

## FAppleARKitSystem::OnGetAllPins

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 849 · function

```
TArray<UARPin * > FAppleARKitSystem::OnGetAllPins() const
```

Возвращает результат ObjectPtrDecay с аргументами Pins. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает ObjectPtrDecay(Pins)
```

<a id="sym-590213"></a>

## FAppleARKitSystem::OnGetARTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 854 · function

```
UARTexture * FAppleARKitSystem::OnGetARTexture(EARTextureType TextureType) const
```

AST · строки 854–880

```
856 Объявляет — auto Camera = static_cast<FAppleARKitXRCamera*>(XRCamera.Get());
858 Выбор ветви — switch (TextureType)
860   Ветка EARTextureType::CameraImage
861     Возвращает CameraImage
863   Ветка EARTextureType::CameraDepth
864     Возвращает CameraDepth
866   Ветка EARTextureType::PersonSegmentationImage
867     Возвращает Camera ? Camera->GetOverlay().GetOcclusionMatteTexture() : nullptr
869   Ветка EARTextureType::PersonSegmentationDepth
870     Возвращает Camera ? Camera->GetOverlay().GetOcclusionDepthTexture() : nullptr
872   Ветка EARTextureType::SceneDepthMap
873     Возвращает SceneDepthMap
875   Ветка EARTextureType::SceneDepthConfidenceMap
876     Возвращает SceneDepthConfidenceMap
879 Возвращает nullptr
```

<a id="sym-590214"></a>

## FAppleARKitSystem::OnGetCurrentLightEstimate

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 882 · function

```
UARLightEstimate * FAppleARKitSystem::OnGetCurrentLightEstimate() const
```

AST · строки 882–885

```
884 Возвращает LightEstimate
```

<a id="sym-590215"></a>

## FAppleARKitSystem::FindARPinByComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 887 · function

```
UARPin * FAppleARKitSystem::FindARPinByComponent(const USceneComponent * Component) const
```

AST · строки 887–890

```
889 Возвращает ARKitUtil::PinFromComponent(Component, ObjectPtrDecay(Pins))
```

<a id="sym-590216"></a>

## FAppleARKitSystem::OnPinComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 892 · function

```
UARPin * FAppleARKitSystem::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,const FName DebugName)
```

AST с фрагментами · строки 892–955

```
894 Если ( ensureMsgf(ComponentToPin != nullptr, TEXT("Cannot pin component.")) )
896   Если (UARPin* FindResult = ARKitUtil::PinFromComponent(ComponentToPin, ObjectPtrDecay(Pins)))
898     Вызывает UE_LOGF(LogAppleARKit, Warning, "Component %ls is already pinned. Unpin it first.", *ComponentToPin->GetReadableName())
899     Вызывает OnRemovePin(FindResult)
905   Объявляет — const FTransform& TrackingToAlignedTracking = GetARCompositionComponent()->GetAlignmentTransform();
906   Объявляет — const FTransform PinToTrackingTransform = PinToWorldTransform.GetRelativeTransform(GetTrackingToWorldTransform()).GetRelativeTransform(TrackingToAlignedTracking);
909   Объявляет — UARTrackedGeometry* GeometryToPinTo = TrackedGeometry;
910   Объявляет — void* NativeResource = nullptr;
911   Если (GeometryToPinTo == nullptr)
913     Объявляет — double UpdateTimestamp = FPlatformTime::Seconds();
915     Записывает в GeometryToPinTo значение NewObject<UARTrackedPoint>()
916     Вызывает GeometryToPinTo->UpdateTrackedGeometry(GetARCompositionComponent().ToSharedRef(), 0, FPlatformTime::Seconds(), PinToTrackingTransform, GetARCompositionComponent()->GetAlignmentTransform())
918     Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
919       Если (FAppleARKitAvailability::SupportsARKit10())
921         Объявляет — const auto TrackingToWorldTransform = GetTrackingToWorldTransform();
922         Объявляет — const auto AnchorTransform = PinToWorldTransform * TrackingToWorldTransform.Inverse() * TrackingToAlignedTracking.Inverse();
923         Объявляет — auto Anchor = [[ARAnchor alloc] initWithTransform: FAppleARKitConversion::ToARKitMatrix(AnchorTransform)];
924         Объявляет — auto AnchorGUID = FAppleARKitConversion::ToFGuid(Anchor.identifier);
926         Объявляет — FTrackedGeometryGroup TrackedGeometryGroup(GeometryToPinTo);
927         Вызывает TrackedGeometryGroups.Add(AnchorGUID, TrackedGeometryGroup)
930         Объявляет — FScopeLock ScopeLock(&AnchorsLock);
931         Вызывает AllAnchors.Add(AnchorGUID, Anchor)
934         Записывает в NativeResource значение static_cast<void*>(Anchor)
939   Объявляет — UARPin* NewPin = NewObject<UARPin>();
940   Вызывает NewPin->InitARPin(GetARCompositionComponent().ToSharedRef(), ComponentToPin, PinToTrackingTransform, GeometryToPinTo, DebugName)
942   Если (NativeResource != nullptr)
944     Вызывает NewPin->SetNativeResource(NativeResource)
947   Вызывает Pins.Add(NewPin)
949   Возвращает NewPin
951 Иначе
953   Возвращает nullptr
```

<a id="sym-590217"></a>

## FAppleARKitSystem::OnRemovePin

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 957 · function

```
void FAppleARKitSystem::OnRemovePin(UARPin * PinToRemove)
```

AST с фрагментами · строки 957–980

```
959 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
962   Объявляет — ARAnchor* Anchor = static_cast<ARAnchor*>(PinToRemove->GetNativeResource());
963   Если (Anchor)
965     Объявляет — FScopeLock ScopeLock(&AnchorsLock);
967     Объявляет — const auto Guid = FAppleARKitConversion::ToFGuid(Anchor.identifier);
968     Если (auto Record = AllAnchors.Find(Guid))
970       Объявляет — ARAnchor* SavedAnchor = *Record;
971       Вызывает check(SavedAnchor == Anchor)
972       Фрагмент с неоднозначным синтаксисом — [SavedAnchor release]
972       Операция — ;
973       Вызывает AllAnchors.Remove(Guid)
979 Вызывает Pins.RemoveSingleSwap(PinToRemove)
```

<a id="sym-590218"></a>

## FAppleARKitSystem::OnIsTrackingTypeSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 982 · function

```
bool FAppleARKitSystem::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

AST · строки 982–1032

```
984 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
985   Выбор ветви — switch (SessionType)
987     Ветка EARSessionType::Orientation
989       Возвращает AROrientationTrackingConfiguration.isSupported == TRUE
991     Ветка EARSessionType::World
993       Возвращает ARWorldTrackingConfiguration.isSupported == TRUE
995     Ветка EARSessionType::Face
997       Если (auto Implementation = GetModularInterface<IAppleARKitFaceSupport>())
999         Возвращает Implementation->DoesSupportFaceAR()
1001       Возвращает false
1004     Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
1005       Ветка EARSessionType::Image
1007         Возвращает ARImageTrackingConfiguration.isSupported == TRUE
1009       Ветка EARSessionType::ObjectScanning
1011         Возвращает ARObjectScanningConfiguration.isSupported == TRUE
1015     Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
1016       Ветка EARSessionType::PoseTracking
1018         Возвращает ARBodyTrackingConfiguration.isSupported == TRUE
1022     Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
1023       Ветка EARSessionType::GeoTracking
1025         Возвращает ARGeoTrackingConfiguration.isSupported == TRUE
1031 Возвращает false
```

<a id="sym-590219"></a>

## FAppleARKitSystem::OnAddManualEnvironmentCaptureProbe

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1034 · function

```
bool FAppleARKitSystem::OnAddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

AST с фрагментами · строки 1034–1053

```
1036 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
1037   Если (Session != nullptr)
1039     Если (FAppleARKitAvailability::SupportsARKit20())
1043       Объявляет — simd_float4x4 AnchorMatrix = FAppleARKitConversion::ToARKitMatrix(FTransform(Location));
1044       Объявляет — simd_float3 AnchorExtent = FAppleARKitConversion::ToARKitVector(Extent * 2.f);
1045       Объявляет — AREnvironmentProbeAnchor* ARProbe = [[AREnvironmentProbeAnchor alloc] initWithTransform: AnchorMatrix extent: AnchorExtent]; [Session addAnchor: ARProbe]; [ARProbe release];
1049     Возвращает true
1052 Возвращает false
```

<a id="sym-590220"></a>

## FAppleARKitSystem::OnGetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1055 · function

```
TArray<FARVideoFormat> FAppleARKitSystem::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

AST · строки 1055–1064

```
1057 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
1058   Если (FAppleARKitAvailability::SupportsARKit15())
1060     Возвращает FAppleARKitConversion::FromARVideoFormatArray(FAppleARKitConversion::GetSupportedVideoFormats(SessionType))
1063 Возвращает TArray<FARVideoFormat>()
```

<a id="sym-590221"></a>

## FAppleARKitSystem::OnGetPointCloud

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1066 · function

```
TArray<FVector> FAppleARKitSystem::OnGetPointCloud() const
```

AST · строки 1066–1088

```
1068 Объявляет — TArray<FVector> PointCloud;
1070 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1071   Если (GameThreadFrame.IsValid())
1073     Объявляет — ARFrame* InARFrame = (ARFrame*)GameThreadFrame->NativeFrame;
1074     Объявляет — ARPointCloud* InARPointCloud = InARFrame.rawFeaturePoints;
1075     Если (InARPointCloud != nullptr)
1077       Объявляет — const int32 Count = InARPointCloud.count;
1078       Вызывает PointCloud.Empty(Count)
1079       Вызывает PointCloud.AddUninitialized(Count)
1080       Цикл — for (int32 Index = 0; Index < Count; Index++)
1082         Записывает в PointCloud[Index] значение FAppleARKitConversion::ToFVector(InARPointCloud.points[Index])
1087 Возвращает PointCloud
```

<a id="sym-590222"></a>

## FAppleARKitGetWorldMapObjectAsyncTask::Run

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1096 · function

```
void FAppleARKitGetWorldMapObjectAsyncTask::Run()
```

AST с фрагментами · строки 1096–1110

```
1098 Фрагмент с неоднозначным синтаксисом — [Session getCurrentWorldMapWithCompletionHandler: ^(ARWorldMap* worldMap, NSError* error)
1100 Записывает в WorldMap значение worldMap
1101 Фрагмент с неоднозначным синтаксисом — [WorldMap retain]
1101 Операция — ;
1102 Объявляет — bool bWasSuccessful = error == nullptr;
1103 Объявляет — FString ErrorString;
1104 Если (error != nullptr)
1106   Операция — ErrorString
1106   Фрагмент с неоднозначным синтаксисом — = [error localizedDescription]
1108 Вызывает OnWorldMapAcquired(bWasSuccessful, ErrorString)
1109 Фрагмент с неоднозначным синтаксисом — ]
1109 Операция — ;
```

<a id="sym-590223"></a>

## FAppleARKitGetWorldMapObjectAsyncTask::FAppleARKitGetWorldMapObjectAsyncTask

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1113 · function

```
FAppleARKitGetWorldMapObjectAsyncTask::FAppleARKitGetWorldMapObjectAsyncTask(ARSession * InSession)
```

AST · строки 1113–1117

```
1113 Инициализирует — : Session(InSession)
1116 Вызывает CFRetain(Session)
```

<a id="sym-590224"></a>

## FAppleARKitGetWorldMapObjectAsyncTask::Release

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1119 · function

```
void FAppleARKitGetWorldMapObjectAsyncTask::Release()
```

AST с фрагментами · строки 1119–1131

```
1121 Если (Session != nullptr)
1123   Фрагмент с неоднозначным синтаксисом — [Session release]
1123   Операция — ;
1124   Записывает в Session значение nullptr
1126 Если (WorldMap != nullptr)
1128   Фрагмент с неоднозначным синтаксисом — [WorldMap release]
1128   Операция — ;
1129   Записывает в WorldMap значение nullptr
```

<a id="sym-590225"></a>

## FAppleARKitGetWorldMapObjectAsyncTask::OnWorldMapAcquired

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1134 · prototype

```
void FAppleARKitGetWorldMapObjectAsyncTask::OnWorldMapAcquired(bool bWasSuccessful,FString ErrorString)
```

Явное объявление · строки 1134–1134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590226"></a>

## FAppleARKitGetCandidateObjectAsyncTask::FAppleARKitGetCandidateObjectAsyncTask

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1148 · function

```
FAppleARKitGetCandidateObjectAsyncTask::FAppleARKitGetCandidateObjectAsyncTask(ARSession * InSession,FVector InLocation,FVector InExtent)
```

AST с фрагментами · строки 1148–1155

```
1148 Инициализирует — : Location(InLocation) , Extent(InExtent) , ReferenceObject(nullptr) , Session(InSession)
1154 Фрагмент с неоднозначным синтаксисом — [Session retain]
1154 Операция — ;
```

<a id="sym-590227"></a>

## FAppleARKitGetCandidateObjectAsyncTask::GetCandidateObject

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1158 · function

```
UARCandidateObject * FAppleARKitGetCandidateObjectAsyncTask::GetCandidateObject()
```

AST с фрагментами · строки 1158–1181

```
1160 Если (ReferenceObject != nullptr)
1162   Объявляет — UARCandidateObject* CandidateObject = NewObject<UARCandidateObject>();
1164   Объявляет — FVector RefObjCenter = FAppleARKitConversion::ToFVector(ReferenceObject.center);
1165   Объявляет — FVector RefObjExtent = 0.5f * FAppleARKitConversion::ToFVector(ReferenceObject.extent);
1166   Объявляет — FBox BoundingBox(RefObjCenter, RefObjExtent);
1167   Вызывает CandidateObject->SetBoundingBox(BoundingBox)
1170   Объявляет — NSError* ErrorObj = nullptr;
1171   Объявляет — NSData* RefObjData = [NSKeyedArchiver archivedDataWithRootObject: ReferenceObject requiringSecureCoding: YES error: &ErrorObj];
1172   Объявляет — uint32 SavedSize = RefObjData.length;
1173   Объявляет — TArray<uint8> RawBytes;
1174   Вызывает RawBytes.AddUninitialized(SavedSize)
1175   Вызывает FPlatformMemory::Memcpy(RawBytes.GetData(), [RefObjData bytes], SavedSize)
1176   Вызывает CandidateObject->SetCandidateObjectData(RawBytes)
1178   Возвращает CandidateObject
1180 Возвращает nullptr
```

<a id="sym-590228"></a>

## FAppleARKitGetCandidateObjectAsyncTask::~FAppleARKitGetCandidateObjectAsyncTask

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1183 · function

```
FAppleARKitGetCandidateObjectAsyncTask::~FAppleARKitGetCandidateObjectAsyncTask()
```

AST с фрагментами · строки 1183–1190

```
1185 Фрагмент с неоднозначным синтаксисом — [Session release]
1185 Операция — ;
1186 Если (ReferenceObject != nullptr)
1188   Вызывает CFRelease(ReferenceObject)
```

<a id="sym-590229"></a>

## FAppleARKitGetCandidateObjectAsyncTask::Run

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1192 · function

```
void FAppleARKitGetCandidateObjectAsyncTask::Run()
```

AST с фрагментами · строки 1192–1212

```
1194 Объявляет — simd_float4x4 ARMatrix = FAppleARKitConversion::ToARKitMatrix(FTransform(Location));
1195 Объявляет — simd_float3 Center = 0.f;
1196 Объявляет — simd_float3 ARExtent = FAppleARKitConversion::ToARKitVector(Extent * 2.f);
1198 Фрагмент с неоднозначным синтаксисом — [Session createReferenceObjectWithTransform: ARMatrix center: Center extent: ARExtent completionHandler: ^(ARReferenceObject* refObject, NSError* error) { ReferenceObject = refObject
1201 Операция — ;
1202 Вызывает CFRetain(ReferenceObject)
1203 Объявляет — bool bWasSuccessful = error == nullptr;
1204 Записывает в bHadError значение error != nullptr
1205 Объявляет — FString ErrorString;
1206 Если (error != nullptr)
1208   Операция — ErrorString
1208   Фрагмент с неоднозначным синтаксисом — = [error localizedDescription]
1210 Записывает в bIsDone значение true
```

<a id="sym-590230"></a>

## FAppleARKitSaveWorldAsyncTask::FAppleARKitSaveWorldAsyncTask

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1228 · function

```
FAppleARKitSaveWorldAsyncTask::FAppleARKitSaveWorldAsyncTask(ARSession * InSession,const FTransform & InAlignmentTransform)
```

AST · строки 1228–1232

```
1228 Инициализирует — : FAppleARKitGetWorldMapObjectAsyncTask(InSession), AlignmentTransform(InAlignmentTransform)
1231 Пустое тело функции.
```

<a id="sym-590231"></a>

## FAppleARKitSaveWorldAsyncTask::~FAppleARKitSaveWorldAsyncTask

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1234 · function

```
FAppleARKitSaveWorldAsyncTask::~FAppleARKitSaveWorldAsyncTask()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1234–1237

```
1236 Вызывает Release()
```

<a id="sym-590232"></a>

## FAppleARKitSaveWorldAsyncTask::OnWorldMapAcquired

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1239 · function

```
void FAppleARKitSaveWorldAsyncTask::OnWorldMapAcquired(bool bWasSuccessful,FString ErrorString)
```

AST с фрагментами · строки 1239–1291

```
1241 Если (bWasSuccessful)
1243   Объявляет — NSError* ErrorObj = nullptr;
1244   Объявляет — NSData* WorldNSData = [NSKeyedArchiver archivedDataWithRootObject: WorldMap requiringSecureCoding: YES error: &ErrorObj];
1245   Если (ErrorObj == nullptr)
1253     Объявляет — const auto UncompressedSize = WorldNSData.length;
1254     Объявляет — const auto HeaderAndTransformSize = AR_SAVE_WORLD_HEADER_SIZE + sizeof(FTransform);
1255     Объявляет — TArray<uint8> CompressedData;
1256     Вызывает CompressedData.AddUninitialized(HeaderAndTransformSize + UncompressedSize)
1257     Объявляет — uint8* Buffer = (uint8*)CompressedData.GetData();
1260     Объявляет — FARWorldSaveHeader& Header = *(FARWorldSaveHeader*)Buffer;
1261     Записывает в Header значение FARWorldSaveHeader()
1262     Записывает в Header.UncompressedSize значение UncompressedSize
1265     Записывает в *(FTransform*)(Buffer + AR_SAVE_WORLD_HEADER_SIZE) значение AlignmentTransform
1268     Объявляет — uint8* CompressInto = Buffer + HeaderAndTransformSize;
1269     Объявляет — int32 CompressedSize = UncompressedSize;
1270     Объявляет — uint8* UncompressedData = (uint8*)[WorldNSData bytes]; verify(FCompression::CompressMemory(NAME_Zlib, CompressInto, CompressedSize, UncompressedData, UncompressedSize));
1274     Объявляет — int32 CompressedSizePlusHeader = HeaderAndTransformSize + CompressedSize;
1275     Вызывает WorldData.AddUninitialized(CompressedSizePlusHeader)
1276     Вызывает FPlatformMemory::Memcpy(WorldData.GetData(), CompressedData.GetData(), CompressedSizePlusHeader)
1278   Иначе
1280     Обновляет Error операцией = [ErrorObj localizedDescription]; с bHadError = true
1284 Иначе
1286   Записывает в Error значение ErrorString
1287   Записывает в bHadError значение true
1290 Записывает в bIsDone значение true
```

<a id="sym-590233"></a>

## FAppleARKitSystem::OnGetCandidateObject

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1298 · function

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FAppleARKitSystem::OnGetCandidateObject(FVector Location,FVector Extent) const
```

AST · строки 1298–1312

```
1300 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
1301   Если (Session != nullptr)
1303     Если (FAppleARKitAvailability::SupportsARKit20())
1305       Объявляет — TSharedPtr<FAppleARKitGetCandidateObjectAsyncTask, ESPMode::ThreadSafe> Task = MakeShared<FAppleARKitGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>(Session, Location, Extent);
1306       Вызывает Task->Run()
1307       Возвращает Task
1311 Возвращает MakeShared<FARErrorGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>(TEXT("GetCandidateObject - requires a valid, running ARKit 2.0 session"))
```

<a id="sym-590234"></a>

## FAppleARKitSystem::OnSaveWorld

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1314 · function

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FAppleARKitSystem::OnSaveWorld() const
```

AST · строки 1314–1329

```
1316 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
1317   Если (Session != nullptr)
1319     Если (FAppleARKitAvailability::SupportsARKit20())
1321       Объявляет — const auto AlignmentTransform = GetARCompositionComponent()->GetAlignmentTransform();
1322       Объявляет — TSharedPtr<FAppleARKitSaveWorldAsyncTask, ESPMode::ThreadSafe> Task = MakeShared<FAppleARKitSaveWorldAsyncTask, ESPMode::ThreadSafe>(Session, AlignmentTransform);
1323       Вызывает Task->Run()
1324       Возвращает Task
1328 Возвращает MakeShared<FARErrorSaveWorldAsyncTask, ESPMode::ThreadSafe>(TEXT("SaveWorld - requires a valid, running ARKit 2.0 session"))
```

<a id="sym-590235"></a>

## FAppleARKitSystem::OnGetWorldMappingStatus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1331 · function

```
EARWorldMappingState FAppleARKitSystem::OnGetWorldMappingStatus() const
```

AST · строки 1331–1338

```
1333 Если (GameThreadFrame.IsValid())
1335   Возвращает GameThreadFrame->WorldMappingState
1337 Возвращает EARWorldMappingState::NotAvailable
```

<a id="sym-590236"></a>

## FAppleARKitSystem::AddReferencedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1341 · function

```
void FAppleARKitSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1341–1388

```
1343 Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateIterator(); GeoIt; ++GeoIt)
1345   Объявляет — FTrackedGeometryGroup& TrackedGeometryGroup = GeoIt.Value();
1347   Вызывает Collector.AddReferencedObject(TrackedGeometryGroup.TrackedGeometry)
1348   Вызывает Collector.AddReferencedObject(TrackedGeometryGroup.ARActor)
1349   Вызывает Collector.AddReferencedObject(TrackedGeometryGroup.ARComponent)
1352 Если (Pins.Num())
1354   Вызывает Collector.AddReferencedObjects(Pins)
1356 Если (CameraImage)
1358   Вызывает Collector.AddReferencedObject(CameraImage)
1360 Если (CameraDepth)
1362   Вызывает Collector.AddReferencedObject(CameraDepth)
1364 Если (CandidateImages.Num())
1366   Вызывает Collector.AddReferencedObjects(CandidateImages)
1368 Если (CandidateObjects.Num())
1370   Вызывает Collector.AddReferencedObjects(CandidateObjects)
1372 Если (TimecodeProvider)
1374   Вызывает Collector.AddReferencedObject(TimecodeProvider)
1376 Если (SceneDepthMap)
1378   Вызывает Collector.AddReferencedObject(SceneDepthMap)
1380 Если (SceneDepthConfidenceMap)
1382   Вызывает Collector.AddReferencedObject(SceneDepthConfidenceMap)
1384 Если (LightEstimate)
1386   Вызывает Collector.AddReferencedObject(LightEstimate)
```

<a id="sym-590237"></a>

## FAppleARKitSystem::SetDeviceOrientationAndDerivedTracking

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1390 · function

```
void FAppleARKitSystem::SetDeviceOrientationAndDerivedTracking(EDeviceScreenOrientation InOrientation)
```

AST · строки 1390–1404

```
1392 Вызывает ensureAlwaysMsgf(InOrientation != EDeviceScreenOrientation::Unknown, TEXT("statusBarOrientation should only ever return valid orientations"))
1393 Если (InOrientation == EDeviceScreenOrientation::Unknown)
1396   Записывает в InOrientation значение EDeviceScreenOrientation::LandscapeLeft
1401 Записывает в DeviceOrientation значение InOrientation
1402 Вызывает CalcTrackingToWorldRotation()
```

<a id="sym-590238"></a>

## FAppleARKitSystem::ClearTrackedGeometries

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1406 · function

```
void FAppleARKitSystem::ClearTrackedGeometries()
```

AST с фрагментами · строки 1406–1432

```
1408 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1409   Объявляет — TArray<FGuid> Keys;
1410   Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateIterator(); GeoIt; ++GeoIt)
1412     Вызывает Keys.Add(GeoIt.Key())
1415   Перебор — for (const FGuid& Key : Keys)
1417     Вызывает SessionDidRemoveAnchors_Internal(Key)
1422   Объявляет — FScopeLock ScopeLock(&AnchorsLock);
1423   Перебор — for (auto Itr : AllAnchors)
1425     Фрагмент с неоднозначным синтаксисом — [Itr.Value release]
1425     Операция — ;
1427   Записывает в AllAnchors значение {}
1431 Вызывает FARKitMeshData::ClearAllMeshData()
```

<a id="sym-590239"></a>

## FAppleARKitSystem::SetupCameraTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1434 · function

```
void FAppleARKitSystem::SetupCameraTextures()
```

AST · строки 1434–1451

```
1436 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1437   Если (CameraImage == nullptr)
1439     Записывает в CameraImage значение NewObject<UAppleARKitCameraVideoTexture>()
1440     Вызывает CameraImage->Init()
1441     Объявляет — FAppleARKitXRCamera* Camera = GetARKitXRCamera();
1442     Вызывает check(Camera)
1443     Вызывает Camera->GetOverlay().SetOverlayTexture(CameraImage)
1446   Если (CameraDepth == nullptr)
1448     Записывает в CameraDepth значение NewObject<UAppleARKitTextureCameraDepth>()
```

<a id="sym-590240"></a>

## FAppleARKitSystem::TryCreateTrackedGeometry

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1453 · function

```
UARTrackedGeometry * FAppleARKitSystem::TryCreateTrackedGeometry(TSharedRef<FAppleARKitAnchorData> AnchorData)
```

AST · строки 1453–1575

```
1455 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1456   Объявляет — double UpdateTimestamp = FPlatformTime::Seconds();
1458   Объявляет — const TSharedPtr<FARSupportInterface , ESPMode::ThreadSafe>& ARComponent = GetARCompositionComponent();
1459   Объявляет — const UARSessionConfig& SessionConfig = ARComponent->GetSessionConfig();
1460   Объявляет — const FTransform& AlignmentTransform = ARComponent->GetAlignmentTransform();
1461   Объявляет — const auto AnchorWorldTransform = AnchorData->Transform * AlignmentTransform * GetTrackingToWorldTransform();
1463   Объявляет — FString NewAnchorDebugName;
1464   Объявляет — UARTrackedGeometry* NewGeometry = nullptr;
1465   Объявляет — UClass* ARComponentClass = nullptr;
1467   Выбор ветви — switch (AnchorData->AnchorType)
1469     Ветка EAppleAnchorType::Anchor
1471       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("ANCHOR-%02d"), LastTrackedGeometry_DebugId++)
1472       Записывает в NewGeometry значение NewObject<UARTrackedPoint>()
1473       Вызывает NewGeometry->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform)
1474       Записывает в ARComponentClass значение SessionConfig.GetPointComponentClass()
1475       Выходит из ближайшего цикла или switch — break;
1477     Ветка EAppleAnchorType::PlaneAnchor
1479       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("PLN-%02d"), LastTrackedGeometry_DebugId++)
1480       Объявляет — UARPlaneGeometry* NewGeo = NewObject<UARPlaneGeometry>();
1481       Вызывает NewGeo->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->Center, AnchorData->Extent, AnchorData->BoundaryVerts, nullptr)
1482       Вызывает NewGeo->SetOrientation(AnchorData->Orientation)
1483       Вызывает NewGeo->SetObjectClassification(AnchorData->ObjectClassification)
1484       Записывает в NewGeometry значение NewGeo
1485       Записывает в ARComponentClass значение SessionConfig.GetPlaneComponentClass()
1486       Выходит из ближайшего цикла или switch — break;
1488     Ветка EAppleAnchorType::FaceAnchor
1490       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("FACE-%02d"), LastTrackedGeometry_DebugId++)
1491       Объявляет — UARFaceGeometry* NewGeo = NewObject<UARFaceGeometry>();
1492       Вызывает NewGeo->UpdateFaceGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->BlendShapes, AnchorData->FaceVerts, AnchorData->FaceIndices, AnchorData->FaceUVData, AnchorData->LeftEyeTransform, AnchorData->RightEyeTransform, AnchorData->LookAtTarget)
1493       Записывает в NewGeometry значение NewGeo
1494       Записывает в ARComponentClass значение SessionConfig.GetFaceComponentClass()
1495       Выходит из ближайшего цикла или switch — break;
1497     Ветка EAppleAnchorType::ImageAnchor
1499       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("IMG-%02d"), LastTrackedGeometry_DebugId++)
1500       Объявляет — UARTrackedImage* NewImage = NewObject<UARTrackedImage>();
1501       Объявляет — auto* CandidateImage = CandidateImages.Find(AnchorData->DetectedAnchorName);
1502       Вызывает ensure(CandidateImage != nullptr)
1503       Объявляет — FVector2D PhysicalSize((*CandidateImage)->GetPhysicalWidth(), (*CandidateImage)->GetPhysicalHeight());
1504       Вызывает NewImage->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, PhysicalSize, *CandidateImage)
1505       Записывает в NewGeometry значение NewImage
1506       Записывает в ARComponentClass значение SessionConfig.GetImageComponentClass()
1507       Выходит из ближайшего цикла или switch — break;
1509     Ветка EAppleAnchorType::EnvironmentProbeAnchor
1511       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("ENV-%02d"), LastTrackedGeometry_DebugId++)
1512       Объявляет — UAppleARKitEnvironmentCaptureProbe* NewProbe = NewObject<UAppleARKitEnvironmentCaptureProbe>();
1513       Вызывает NewProbe->UpdateEnvironmentCapture(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->Extent, AnchorData->ProbeTexture)
1514       Записывает в NewGeometry значение NewProbe
1515       Записывает в ARComponentClass значение SessionConfig.GetEnvironmentProbeComponentClass()
1516       Выходит из ближайшего цикла или switch — break;
1518     Ветка EAppleAnchorType::ObjectAnchor
1520       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("OBJ-%02d"), LastTrackedGeometry_DebugId++)
1521       Объявляет — UARTrackedObject* NewTrackedObject = NewObject<UARTrackedObject>();
1522       Объявляет — auto* CandidateObject = CandidateObjects.Find(AnchorData->DetectedAnchorName);
1523       Вызывает ensure(CandidateObject != nullptr)
1524       Вызывает NewTrackedObject->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, GetARCompositionComponent()->GetAlignmentTransform(), *CandidateObject)
1525       Записывает в NewGeometry значение NewTrackedObject
1526       Записывает в ARComponentClass значение SessionConfig.GetObjectComponentClass()
1527       Выходит из ближайшего цикла или switch — break;
1529     Ветка EAppleAnchorType::PoseAnchor
1531       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("POSE-%02d"), LastTrackedGeometry_DebugId++)
1532       Объявляет — UARTrackedPose* NewTrackedPose = NewObject<UARTrackedPose>();
1533       Вызывает NewTrackedPose->UpdateTrackedPose(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->TrackedPose)
1534       Записывает в NewGeometry значение NewTrackedPose
1535       Записывает в ARComponentClass значение SessionConfig.GetPoseComponentClass()
1536       Выходит из ближайшего цикла или switch — break;
1538     Ветка EAppleAnchorType::MeshAnchor
1540       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("MESH-%02d"), LastTrackedGeometry_DebugId++)
1541       Объявляет — UARMeshGeometry* NewGeo = NewObject<UARKitMeshGeometry>();
1542       Вызывает NewGeo->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform)
1544       Записывает в NewGeometry значение NewGeo
1545       Записывает в ARComponentClass значение SessionConfig.GetMeshComponentClass()
1546       Выходит из ближайшего цикла или switch — break;
1548     Ветка EAppleAnchorType::GeoAnchor
1550       Записывает в NewAnchorDebugName значение FString::Printf(TEXT("GEO-%02d"), LastTrackedGeometry_DebugId++)
1551       Объявляет — UARGeoAnchor* NewGeo = NewObject<UARGeoAnchor>();
1552       Вызывает NewGeo->UpdateGeoAnchor(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->Longitude, AnchorData->Latitude, AnchorData->AltitudeMeters, AnchorData->AltitudeSource)
1555       Записывает в NewGeometry значение NewGeo
1556       Записывает в ARComponentClass значение SessionConfig.GetGeoAnchorComponentClass()
1557       Выходит из ближайшего цикла или switch — break;
1560   Вызывает check(NewGeometry != nullptr)
1562   Вызывает NewGeometry->SetTrackingState(AnchorData->bIsTracked ? EARTrackingState::Tracking : EARTrackingState::NotTracking)
1563   Записывает в NewGeometry->UniqueId значение AnchorData->AnchorGUID
1564   Вызывает NewGeometry->SetDebugName( FName(*NewAnchorDebugName) )
1565   Вызывает NewGeometry->SetName(AnchorData->AnchorName)
1567   Объявляет — FTrackedGeometryGroup TrackedGeometryGroup(NewGeometry);
1568   Вызывает TrackedGeometryGroups.Add(AnchorData->AnchorGUID, TrackedGeometryGroup)
1570   Вызывает AARActor::RequestSpawnARActor(AnchorData->AnchorGUID, ARComponentClass)
1571   Возвращает NewGeometry
1572   Ветка препроцессора — #else
1573     Возвращает nullptr
```

<a id="sym-590241"></a>

## FAppleARKitSystem::OnSpawnARActor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1577 · function

```
void FAppleARKitSystem::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

AST · строки 1577–1600

```
1579 Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackedGeometryGroups.Find(NativeID);
1580 Если (TrackedGeometryGroup != nullptr)
1583   Вызывает check(TrackedGeometryGroup->ARActor == nullptr)
1584   Вызывает check(TrackedGeometryGroup->ARComponent == nullptr)
1586   Вызывает check(NewARActor)
1587   Вызывает check(NewARComponent)
1589   Записывает в TrackedGeometryGroup->ARActor значение NewARActor
1590   Записывает в TrackedGeometryGroup->ARComponent значение NewARComponent
1593   Вызывает TrackedGeometryGroup->ARComponent->Update(TrackedGeometryGroup->TrackedGeometry)
1594   Вызывает TriggerOnTrackableAddedDelegates(TrackedGeometryGroup->TrackedGeometry)
1596 Иначе
1598   Вызывает UE_LOGF(LogAppleARKit, Warning, "AR NativeID not found.  Make sure to set this on the ARComponent!")
```

<a id="sym-590242"></a>

## FAppleARKitSystem::Run

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1602 · function

```
bool FAppleARKitSystem::Run(UARSessionConfig * SessionConfig)
```

AST с фрагментами · строки 1602–1779

```
1604 Записывает в TimecodeProvider значение UAppleARKitSettings::GetTimecodeProvider()
1606 Вызывает SetupCameraTextures()
1610 Объявляет — FScopeLock ScopeLock(&FrameLock);
1611 Записывает в GameThreadFrame значение TSharedPtr<FAppleARKitFrame, ESPMode::ThreadSafe>()
1612 Записывает в LastReceivedFrame значение TSharedPtr<FAppleARKitFrame, ESPMode::ThreadSafe>()
1615 Объявляет — bool bPersonOcclusionEnabled = false;
1616 Объявляет — bool bSceneDepthEnabled = false;
1619 Объявляет — TOptional<FTransform> InitialAlignmentTransform;
1621 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1623   Записывает в FAppleARKitAnchorData::bGenerateGeometry значение SessionConfig->bGenerateMeshDataFromTrackedGeometry
1625   Если (FAppleARKitAvailability::SupportsARKit10())
1627     Объявляет — ARSessionRunOptions options = 0;
1629     Объявляет — ARConfiguration* Configuration = nullptr;
1630     Вызывает CheckForFaceARSupport(SessionConfig)
1631     Вызывает CheckForPoseTrackingARLiveLink(SessionConfig)
1632     Если (FaceARSupport != nullptr && SessionConfig->GetSessionType() == EARSessionType::Face)
1634       Записывает в Configuration значение FaceARSupport->ToARConfiguration(SessionConfig, TimecodeProvider)
1636     Иначе
1638       Записывает в Configuration значение FAppleARKitConversion::ToARConfiguration(SessionConfig, MutableView(CandidateImages), ConvertedCandidateImages, MutableView(CandidateObjects), InitialAlignmentTransform)
1642     Если (Configuration == nullptr)
1644       Вызывает UE_LOGF(LogAppleARKit, Error, "The requested session type is not supported by this device")
1645       Возвращает false
1649     Вызывает FAppleARKitConversion::ConfigureSessionTrackingFeatures(SessionConfig, Configuration)
1652     Если (Delegate == nullptr)
1654       Операция — Delegate
1654       Фрагмент с неоднозначным синтаксисом — = [[FAppleARKitSessionDelegate alloc] initWithAppleARKitSystem:this]
1658     Если (IsMetalPlatform(GMaxRHIShaderPlatform))
1660       Объявляет — id<MTLDevice> Device = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
1661       Вызывает check(Device)
1663       Объявляет — CVReturn Return = CVMetalTextureCacheCreate(nullptr, nullptr, (__bridge id<MTLDevice>)Device, nullptr, &MetalTextureCache);
1664       Вызывает check(Return == kCVReturnSuccess)
1665       Вызывает check(MetalTextureCache)
1668       Фрагмент с неоднозначным синтаксисом — [Delegate setMetalTextureCache : MetalTextureCache]
1668       Операция — ;
1671     Если (Session == nullptr)
1674       Обновляет Session операцией = [ARSession new]; с Session.delegate = Delegate
1676       Записывает в Session.delegateQueue значение dispatch_get_global_queue(QOS_CLASS_USER_INTERACTIVE, 0)
1678     Иначе
1681       Если (SessionConfig->ShouldResetCameraTracking())
1683         Обновляет options операцией |= с ARSessionRunOptionResetTracking
1685       Если (SessionConfig->ShouldResetTrackedObjects())
1687         Обновляет options операцией |= с ARSessionRunOptionRemoveExistingAnchors
1689         Вызывает ClearTrackedGeometries()
1693     Ветка препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS
1695       Если (GetMutableDefault<UAppleARKitSettings>()->ShouldAdjustThreadPriorities())
1697         Объявляет — int32 GameOverride = GetMutableDefault<UAppleARKitSettings>()->GetGameThreadPriorityOverride();
1698         Объявляет — int32 RenderOverride = GetMutableDefault<UAppleARKitSettings>()->GetRenderThreadPriorityOverride();
1699         Вызывает SetThreadPriority(GameOverride)
1700         Если (XRCamera.IsValid())
1702           Объявляет — FAppleARKitXRCamera* Camera = (FAppleARKitXRCamera*)XRCamera.Get();
1703           Вызывает Camera->AdjustThreadPriority(RenderOverride)
1706         Вызывает UE_LOGF(LogAppleARKit, Log, "Overriding thread priorities: Game Thread (%d), Render Thread (%d)", GameOverride, RenderOverride)
1710     Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
1711       Если (FAppleARKitAvailability::SupportsARKit30())
1713         Если (Configuration.frameSemantics == ARFrameSemanticPersonSegmentation || Configuration.frameSemantics == ARFrameSemanticPersonSegmentationWithDepth)
1715           Записывает в bPersonOcclusionEnabled значение true
1719       Если (Session && SessionConfig->bUseStandardOnboardingUX)
1721         Если (!CoachingOverlay)
1723           Операция — CoachingOverlay
1723           Фрагмент с неоднозначным синтаксисом — = [[FARKitCoachingOverlay alloc] initWithAppleARKitSystem: this]
1726         Фрагмент с неоднозначным синтаксисом — [CoachingOverlay setARSession: Session]; [CoachingOverlay addToRootView]
1727         Операция — ;
1731     Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
1732       Если (FAppleARKitAvailability::SupportsARKit40())
1734         Если (Configuration.frameSemantics == ARFrameSemanticSceneDepth || Configuration.frameSemantics == ARFrameSemanticSmoothedSceneDepth)
1736           Записывает в bSceneDepthEnabled значение true
1741     Вызывает UE_LOGF(LogAppleARKit, Log, "Starting session: %p with options %lld", this, options)
1744     Фрагмент с неоднозначным синтаксисом — [Session runWithConfiguration : Configuration options : options]
1744     Операция — ;
1749 Если (FAppleARKitXRCamera* Camera = GetARKitXRCamera())
1751   Если (SessionConfig->bUsePersonSegmentationForOcclusion && bPersonOcclusionEnabled)
1753     Вызывает Camera->GetOverlay().SetOcclusionType(EARKitOcclusionType::PersonSegmentation)
1755   Иначе
1755     Если (SessionConfig->bUseSceneDepthForOcclusion && bSceneDepthEnabled)
1757       Вызывает Camera->GetOverlay().SetOcclusionType(EARKitOcclusionType::SceneDepth)
1763 Объявляет — EDeviceScreenOrientation ScreenOrientation = FPlatformMisc::GetDeviceOrientation();
1764 Вызывает SetDeviceOrientationAndDerivedTracking(ScreenOrientation)
1769 Записывает в bIsRunning значение true
1771 Вызывает GetARCompositionComponent()->OnARSessionStarted.Broadcast()
1774 Если (InitialAlignmentTransform)
1776   Вызывает UARBlueprintLibrary::SetAlignmentTransform(InitialAlignmentTransform.GetValue())
1778 Возвращает true
```

<a id="sym-590243"></a>

## FAppleARKitSystem::IsRunning

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1781 · function

```
bool FAppleARKitSystem::IsRunning() const
```

AST · строки 1781–1784

```
1783 Возвращает bIsRunning
```

<a id="sym-590244"></a>

## FAppleARKitSystem::Pause

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1786 · function

```
bool FAppleARKitSystem::Pause()
```

AST с фрагментами · строки 1786–1845

```
1789 Если (!IsRunning())
1791   Возвращает true
1794 Вызывает UE_LOGF(LogAppleARKit, Log, "Stopping session: %p", this)
1796 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1797   Если (FAppleARKitAvailability::SupportsARKit10())
1800     Фрагмент с неоднозначным синтаксисом — [Session pause]
1800     Операция — ;
1803     Если (MetalTextureCache)
1806       Фрагмент с неоднозначным синтаксисом — [Delegate setMetalTextureCache:nullptr]
1806       Операция — ;
1808       Вызывает CFRelease(MetalTextureCache)
1809       Записывает в MetalTextureCache значение nullptr
1812     Если (CVarReleaseSessionWhenStopped.GetValueOnAnyThread())
1814       Фрагмент с неоднозначным синтаксисом — [Session release]
1814       Операция — ;
1815       Записывает в Session значение nullptr
1819   Ветка препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS
1821     Если (GetMutableDefault<UAppleARKitSettings>()->ShouldAdjustThreadPriorities())
1823       Вызывает SetThreadPriority(GAME_THREAD_PRIORITY)
1824       Если (XRCamera.IsValid())
1826         Объявляет — FAppleARKitXRCamera* Camera = (FAppleARKitXRCamera*)XRCamera.Get();
1827         Вызывает Camera->AdjustThreadPriority(RENDER_THREAD_PRIORITY)
1830       Вызывает UE_LOGF(LogAppleARKit, Log, "Restoring thread priorities: Game Thread (%d), Render Thread (%d)", GAME_THREAD_PRIORITY, RENDER_THREAD_PRIORITY)
1836 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
1837   Фрагмент с неоднозначным синтаксисом — [CoachingOverlay release]
1837   Операция — ;
1838   Записывает в CoachingOverlay значение nullptr
1842 Записывает в bIsRunning значение false
1844 Возвращает true
```

<a id="sym-590245"></a>

## FAppleARKitSystem::OrientationChanged

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1847 · function

```
void FAppleARKitSystem::OrientationChanged(const int32 NewOrientationRaw)
```

AST · строки 1847–1851

```
1849 Объявляет — const EDeviceScreenOrientation NewOrientation = static_cast<EDeviceScreenOrientation>(NewOrientationRaw);
1850 Вызывает SetDeviceOrientationAndDerivedTracking(NewOrientation)
```

<a id="sym-590246"></a>

## FAppleARKitSystem::SessionDidUpdateFrame_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1853 · function

```
void FAppleARKitSystem::SessionDidUpdateFrame_DelegateThread(TSharedPtr<FAppleARKitFrame,ESPMode::ThreadSafe> Frame)
```

AST с фрагментами · строки 1853–1878

```
1855 Ветка препроцессора — #if STATS && SUPPORTS_ARKIT_1_0
1856   Объявляет — const auto DelayMS = ([[NSProcessInfo processInfo] systemUptime] - Frame->Timestamp) * 1000.0;
1857   Вызывает SET_FLOAT_STAT(STAT_ARKitFrameToDelegateDelay, DelayMS)
1861 Объявляет — auto UpdateFrameTask = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP( this, &FAppleARKitSystem::SessionDidUpdateFrame_Internal, Frame.ToSharedRef() );
1862 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(UpdateFrameTask, GET_STATID(STAT_FAppleARKitSystem_SessionUpdateFrame), nullptr, ENamedThreads::GameThread)
1865 Вызывает UpdateARKitPerfStats()
1866 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1867   Если (GetMutableDefault<UAppleARKitSettings>()->ShouldWriteCameraImagePerFrame())
1869     Вызывает WriteCameraImageToDisk(Frame->CameraImage)
1872   Если (CameraImage)
1874     Вызывает CameraImage->UpdateFrame(*Frame.Get())
```

<a id="sym-590247"></a>

## FAppleARKitSystem::SessionDidFailWithError_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1880 · function

```
void FAppleARKitSystem::SessionDidFailWithError_DelegateThread(const FString & Error)
```

Передаёт управление UE_LOGF с аргументами LogAppleARKit, Warning, "Session failed with error: %ls", *Error. Сам вызов записан как отдельная инструкция.

AST · строки 1880–1883

```
1882 Вызывает UE_LOGF(LogAppleARKit, Warning, "Session failed with error: %ls", *Error)
```

<a id="sym-590248"></a>

## MakePlaneAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1891 · function

```
TSharedPtr<FAppleARKitAnchorData> MakePlaneAnchor(ARPlaneAnchor * PlaneAnchor)
```

AST · строки 1891–1959

```
1893 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(PlaneAnchor.identifier), FAppleARKitConversion::ToFTransform(PlaneAnchor.transform), FAppleARKitConversion::ToFVector(PlaneAnchor.center), // @todo use World Settings WorldToMetersScale 0.5f * FAppleARKitConversion::ToFVector(PlaneAnchor.extent).GetAbs(), FAppleARKitConversion::ToEARPlaneOrientation(PlaneAnchor.alignment) );
1902 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
1903   Если (FAppleARKitAvailability::SupportsARKit15())
1905     Объявляет — const int32 NumBoundaryVerts = PlaneAnchor.geometry.boundaryVertexCount;
1906     Вызывает NewAnchor->BoundaryVerts.Reset(NumBoundaryVerts)
1907     Цикл — for (int32 i = 0; i < NumBoundaryVerts; ++i)
1909       Объявляет — const vector_float3& Vert = PlaneAnchor.geometry.boundaryVertices[i];
1910       Вызывает NewAnchor->BoundaryVerts.Add(FAppleARKitConversion::ToFVector(Vert))
1914 Если (FAppleARKitAnchorData::bGenerateGeometry)
1916   Если (NewAnchor->BoundaryVerts.Num())
1919     Записывает в NewAnchor->Vertices значение NewAnchor->BoundaryVerts
1920     Объявляет — const auto NumPolygons = NewAnchor->BoundaryVerts.Num();
1921     Вызывает NewAnchor->Indices.Reset(3 * NumPolygons)
1922     Цикл — for (auto Index = 0; Index < NumPolygons; ++Index)
1924       Вызывает NewAnchor->Indices.Add(0)
1925       Вызывает NewAnchor->Indices.Add((Index + 1) % NumPolygons)
1926       Вызывает NewAnchor->Indices.Add((Index + 2) % NumPolygons)
1929   Иначе
1932     Вызывает NewAnchor->Vertices.Reset(4)
1933     Вызывает NewAnchor->Vertices.Add(NewAnchor->Center + NewAnchor->Extent)
1934     Вызывает NewAnchor->Vertices.Add(NewAnchor->Center + FVector(NewAnchor->Extent.X, -NewAnchor->Extent.Y, NewAnchor->Extent.Z))
1935     Вызывает NewAnchor->Vertices.Add(NewAnchor->Center + FVector(-NewAnchor->Extent.X, -NewAnchor->Extent.Y, NewAnchor->Extent.Z))
1936     Вызывает NewAnchor->Vertices.Add(NewAnchor->Center + FVector(-NewAnchor->Extent.X, NewAnchor->Extent.Y, NewAnchor->Extent.Z))
1939     Вызывает NewAnchor->Indices.Reset(6)
1940     Вызывает NewAnchor->Indices.Add(0)
1941     Вызывает NewAnchor->Indices.Add(1)
1942     Вызывает NewAnchor->Indices.Add(2)
1943     Вызывает NewAnchor->Indices.Add(2)
1944     Вызывает NewAnchor->Indices.Add(3)
1945     Вызывает NewAnchor->Indices.Add(0)
1949 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
1950   Если (FAppleARKitAvailability::SupportsARKit20())
1952     Записывает в NewAnchor->ObjectClassification значение FAppleARKitConversion::ToEARObjectClassification(PlaneAnchor.classification)
1954   Ветка препроцессора — #else
1955     Записывает в NewAnchor->ObjectClassification значение EARObjectClassification::Unknown
1958 Возвращает NewAnchor
```

<a id="sym-590249"></a>

## MakeImageAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 1962 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeImageAnchor(ARImageAnchor * ImageAnchor)
```

AST · строки 1962–1997

```
1964 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(ImageAnchor.identifier), FAppleARKitConversion::ToFTransform(ImageAnchor.transform), EAppleAnchorType::ImageAnchor, FString(ImageAnchor.referenceImage.name) );
1971 Записывает в NewAnchor->bIsTracked значение ImageAnchor.isTracked
1973 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
1974   Если (FAppleARKitAnchorData::bGenerateGeometry)
1976     Объявляет — FVector Extent(ImageAnchor.referenceImage.physicalSize.width, ImageAnchor.referenceImage.physicalSize.height, 0.f);
1978     Обновляет Extent операцией *= с 50.f
1980     Вызывает NewAnchor->Vertices.Reset(4)
1981     Вызывает NewAnchor->Vertices.Add(Extent)
1982     Вызывает NewAnchor->Vertices.Add(FVector(Extent.X, -Extent.Y, Extent.Z))
1983     Вызывает NewAnchor->Vertices.Add(FVector(-Extent.X, -Extent.Y, Extent.Z))
1984     Вызывает NewAnchor->Vertices.Add(FVector(-Extent.X, Extent.Y, Extent.Z))
1987     Вызывает NewAnchor->Indices.Reset(6)
1988     Вызывает NewAnchor->Indices.Add(0)
1989     Вызывает NewAnchor->Indices.Add(1)
1990     Вызывает NewAnchor->Indices.Add(2)
1991     Вызывает NewAnchor->Indices.Add(2)
1992     Вызывает NewAnchor->Indices.Add(3)
1993     Вызывает NewAnchor->Indices.Add(0)
1996 Возвращает NewAnchor
```

<a id="sym-590250"></a>

## MakeProbeAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2001 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeProbeAnchor(AREnvironmentProbeAnchor * ProbeAnchor)
```

AST · строки 2001–2010

```
2003 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(ProbeAnchor.identifier), FAppleARKitConversion::ToFTransform(ProbeAnchor.transform), 0.5f * FAppleARKitConversion::ToFVector(ProbeAnchor.extent).GetAbs(), ProbeAnchor.environmentTexture );
2009 Возвращает NewAnchor
```

<a id="sym-590251"></a>

## MakeObjectAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2012 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeObjectAnchor(ARObjectAnchor * ObjectAnchor)
```

AST · строки 2012–2021

```
2014 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(ObjectAnchor.identifier), FAppleARKitConversion::ToFTransform(ObjectAnchor.transform), EAppleAnchorType::ObjectAnchor, FString(ObjectAnchor.referenceObject.name) );
2020 Возвращает NewAnchor
```

<a id="sym-590252"></a>

## MakeBodyAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2025 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeBodyAnchor(ARBodyAnchor * BodyAnchor)
```

AST · строки 2025–2041

```
2027 Если (!FAppleARKitAnchorData::BodyRefPose)
2029   Записывает в FAppleARKitAnchorData::BodyRefPose значение MakeShared<FARPose3D>(FAppleARKitConversion::ToARPose3D(BodyAnchor.skeleton.definition.neutralBodySkeleton3D, false))
2032 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(BodyAnchor.identifier), FAppleARKitConversion::ToFTransform(BodyAnchor.transform), FAppleARKitConversion::ToARPose3D(BodyAnchor) );
2038 Записывает в NewAnchor->bIsTracked значение BodyAnchor.isTracked
2040 Возвращает NewAnchor
```

<a id="sym-590253"></a>

## MakeMeshAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2045 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeMeshAnchor(ARMeshAnchor * MeshAnchor)
```

AST · строки 2045–2051

```
2047 Объявляет — const auto Guid = FAppleARKitConversion::ToFGuid(MeshAnchor.identifier);
2048 Объявляет — auto MeshData = FARKitMeshData::CacheMeshData(Guid, MeshAnchor);
2049 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>(Guid, FAppleARKitConversion::ToFTransform(MeshAnchor.transform), MeshData);
2050 Возвращает NewAnchor
```

<a id="sym-590254"></a>

## MakeGeoAnchor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2055 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeGeoAnchor(ARGeoAnchor * GeoAnchor)
```

AST · строки 2055–2069

```
2057 Объявляет — auto NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(GeoAnchor.identifier), FAppleARKitConversion::ToFTransform(GeoAnchor.transform), GeoAnchor.coordinate.longitude, GeoAnchor.coordinate.latitude, GeoAnchor.altitude, FAppleARKitConversion::ToAltitudeSource(GeoAnchor.altitudeSource) );
2066 Записывает в NewAnchor->bIsTracked значение GeoAnchor.isTracked
2068 Возвращает NewAnchor
```

<a id="sym-590255"></a>

## MakeAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2072 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeAnchorData(ARAnchor * Anchor,double Timestamp,uint32 FrameNumber)
```

AST с фрагментами · строки 2072–2153

```
2074 Объявляет — TSharedPtr<FAppleARKitAnchorData> NewAnchor;
2077 Фрагмент с неоднозначным синтаксисом — if ([Anchor isKindOfClass:[ARPlaneAnchor class]]) { ARPlaneAnchor* PlaneAnchor = (ARPlaneAnchor*)Anchor; NewAnchor = MakePlaneAnchor(PlaneAnchor); }
2083 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
2085   Вложенное определение — else if (FAppleARKitAvailability::SupportsARKit15() && [Anchor isKindOfClass:[ARImageAnchor class]])
2092 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
2094   Вложенное определение — else if (FAppleARKitAvailability::SupportsARKit20() && [Anchor isKindOfClass:[AREnvironmentProbeAnchor class]])
2101   Вложенное определение — else if (FAppleARKitAvailability::SupportsARKit20() && [Anchor isKindOfClass:[ARObjectAnchor class]])
2108 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
2110   Вложенное определение — else if (FAppleARKitAvailability::SupportsARKit30() && [Anchor isKindOfClass:[ARBodyAnchor class]])
2117 Ветка препроцессора — #if SUPPORTS_ARKIT_3_5
2119   Вложенное определение — else if (FAppleARKitAvailability::SupportsARKit35() && [Anchor isKindOfClass:[ARMeshAnchor class]])
2126 Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
2128   Вложенное определение — else if (FAppleARKitAvailability::SupportsARKit40() && [Anchor isKindOfClass:[ARGeoAnchor class]])
2135 Операция — else { NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(Anchor.identifier), FAppleARKitConversion::ToFTransform(Anchor.transform))
```

<a id="sym-590256"></a>

## FAppleARKitSystem::OnTryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2156 · function

```
bool FAppleARKitSystem::OnTryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InAnchorName,UARPin * & OutAnchor)
```

AST с фрагментами · строки 2156–2218

```
2158 Записывает в OutAnchor значение nullptr
2159 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
2160   Если (!FAppleARKitAvailability::SupportsARKit10())
2162     Возвращает false
2165   Если (!Session || !InNativeResource)
2168     Возвращает false
2171   Объявляет — ARAnchor* Anchor = static_cast<ARAnchor*>(InNativeResource);
2172   Объявляет — FGuid AnchorGUID = FAppleARKitConversion::ToFGuid(Anchor.identifier);
2175   Объявляет — FScopeLock ScopeLock(&AnchorsLock);
2176   Если (!AllAnchors.Contains(AnchorGUID))
2178     Вызывает AllAnchors.Add(AnchorGUID, Anchor)
2182   Если (!TrackedGeometryGroups.Contains(AnchorGUID))
2184     Объявляет — double Timestamp = FPlatformTime::Seconds();
2185     Объявляет — uint32 FrameNumber = TimecodeProvider->GetTimecode().Frames;
2186     Объявляет — auto AnchorData = MakeAnchorData(Anchor, Timestamp, FrameNumber);
2187     Если (!TryCreateTrackedGeometry(AnchorData.ToSharedRef()))
2189       Возвращает false
2193   Объявляет — UARTrackedGeometry* TrackedGeometry = TrackedGeometryGroups[AnchorGUID].TrackedGeometry;
2194   Перебор — for (auto Pin : Pins)
2196     Если (Pin->GetTrackedGeometry() == TrackedGeometry)
2198       Записывает в OutAnchor значение Pin
2199       Возвращает true
2203   Объявляет — UARPin* NewPin = NewObject<UARPin>();
2205   Вызывает NewPin->InitARPin(GetARCompositionComponent().ToSharedRef(), nullptr, TrackedGeometry->GetLocalToTrackingTransform(), TrackedGeometry, FName{ InAnchorName })
2208   Фрагмент с неоднозначным синтаксисом — [Anchor retain]
2208   Операция — ;
2209   Вызывает NewPin->SetNativeResource(InNativeResource)
2211   Вызывает Pins.Add(NewPin)
2212   Записывает в OutAnchor значение NewPin
2213   Возвращает true
2214   Ветка препроцессора — #else
2215     Вызывает UE_LOGF(LogAppleARKit, Error, "Failed to create or get ARPin for native resource, ARKit is not supported on the current device platform.")
2216     Возвращает false
```

<a id="sym-590257"></a>

## FAppleARKitSystem::SessionDidAddAnchors_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2221 · function

```
void FAppleARKitSystem::SessionDidAddAnchors_DelegateThread(NSArray<ARAnchor * > * anchors)
```

AST с фрагментами · строки 2221–2265

```
2225 Объявляет — FScopeLock ScopeLock(&AnchorsLock);
2226 Перебор — for (ARAnchor* Anchor : anchors)
2228   Объявляет — const auto Guid = FAppleARKitConversion::ToFGuid(Anchor.identifier);
2229   Если (!AllAnchors.Contains(Guid))
2231     Фрагмент с неоднозначным синтаксисом — [Anchor retain]
2231     Операция — ;
2232     Вызывает AllAnchors.Add(Guid, Anchor)
2238 Если (FaceARSupport != nullptr)
2240   Объявляет — const FRotator& AdjustBy = GetARCompositionComponent()->GetSessionConfig().GetWorldAlignment() == EARWorldAlignment::Camera ? DerivedTrackingToUnrealRotation : FRotator::ZeroRotator;
2241   Объявляет — const EARFaceTrackingUpdate UpdateSetting = GetARCompositionComponent()->GetSessionConfig().GetFaceTrackingUpdate();
2243   Объявляет — const TArray<TSharedPtr<FAppleARKitAnchorData>> AnchorList = FaceARSupport->MakeAnchorData(anchors, AdjustBy, UpdateSetting);
2244   Перебор — for (TSharedPtr<FAppleARKitAnchorData> NewAnchorData : AnchorList)
2246     Объявляет — auto AddAnchorTask = FSimpleDelegateGraphTask::FDelegate::CreateSP(this, &FAppleARKitSystem::SessionDidAddAnchors_Internal, NewAnchorData.ToSharedRef());
2247     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(AddAnchorTask, GET_STATID(STAT_FAppleARKitSystem_SessionDidAddAnchors), nullptr, ENamedThreads::GameThread)
2249   Завершает вызов без значения
2253 Объявляет — double Timestamp = FPlatformTime::Seconds();
2254 Объявляет — uint32 FrameNumber = TimecodeProvider->GetTimecode().Frames;
2256 Фрагмент с неоднозначным синтаксисом — for (ARAnchor* anchor in anchors) { TSharedPtr<FAppleARKitAnchorData> NewAnchorData = MakeAnchorData(anchor, Timestamp, FrameNumber); if (ensure(NewAnchorData.IsValid())) { auto AddAnchorTask = FSimpleDelegateGraphTask::FDelegate::CreateSP(this, &FAppleARKitSystem::SessionDidAddAnchors_Internal, NewAnchorData.ToSharedRef()); FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(AddAnchorTask, GET_STATID(STAT_FAppleARKitSystem_SessionDidAddAnchors), nullptr, ENamedThreads::GameThread); } }
```

<a id="sym-590258"></a>

## FAppleARKitSystem::SessionDidUpdateAnchors_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2267 · function

```
void FAppleARKitSystem::SessionDidUpdateAnchors_DelegateThread(NSArray<ARAnchor * > * anchors)
```

AST с фрагментами · строки 2267–2298

```
2270 Если (FaceARSupport != nullptr)
2272   Объявляет — double UpdateTimestamp = FPlatformTime::Seconds();
2273   Объявляет — const FRotator& AdjustBy = GetARCompositionComponent()->GetSessionConfig().GetWorldAlignment() == EARWorldAlignment::Camera ? DerivedTrackingToUnrealRotation : FRotator::ZeroRotator;
2274   Объявляет — const EARFaceTrackingUpdate UpdateSetting = GetARCompositionComponent()->GetSessionConfig().GetFaceTrackingUpdate();
2276   Объявляет — const TArray<TSharedPtr<FAppleARKitAnchorData>> AnchorList = FaceARSupport->MakeAnchorData(anchors, AdjustBy, UpdateSetting);
2277   Перебор — for (TSharedPtr<FAppleARKitAnchorData> NewAnchorData : AnchorList)
2279     Объявляет — auto UpdateAnchorTask = FSimpleDelegateGraphTask::FDelegate::CreateSP(this, &FAppleARKitSystem::SessionDidUpdateAnchors_Internal, NewAnchorData.ToSharedRef());
2280     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(UpdateAnchorTask, GET_STATID(STAT_FAppleARKitSystem_SessionDidUpdateAnchors), nullptr, ENamedThreads::GameThread)
2282   Завершает вызов без значения
2286 Объявляет — double Timestamp = FPlatformTime::Seconds();
2287 Объявляет — uint32 FrameNumber = TimecodeProvider->GetTimecode().Frames;
2289 Фрагмент с неоднозначным синтаксисом — for (ARAnchor* anchor in anchors) { TSharedPtr<FAppleARKitAnchorData> NewAnchorData = MakeAnchorData(anchor, Timestamp, FrameNumber); if (ensure(NewAnchorData.IsValid())) { auto UpdateAnchorTask = FSimpleDelegateGraphTask::FDelegate::CreateSP(this, &FAppleARKitSystem::SessionDidUpdateAnchors_Internal, NewAnchorData.ToSharedRef()); FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(UpdateAnchorTask, GET_STATID(STAT_FAppleARKitSystem_SessionDidUpdateAnchors), nullptr, ENamedThreads::GameThread); } }
```

<a id="sym-590259"></a>

## FAppleARKitSystem::SessionDidRemoveAnchors_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2300 · function

```
void FAppleARKitSystem::SessionDidRemoveAnchors_DelegateThread(NSArray<ARAnchor * > * anchors)
```

AST с фрагментами · строки 2300–2326

```
2304 Объявляет — FScopeLock ScopeLock(&AnchorsLock);
2305 Перебор — for (ARAnchor* Anchor : anchors)
2307   Объявляет — const auto Guid = FAppleARKitConversion::ToFGuid(Anchor.identifier);
2308   Если (auto Record = AllAnchors.Find(Guid))
2310     Объявляет — ARAnchor* SavedAnchor = *Record;
2311     Фрагмент с неоднозначным синтаксисом — [SavedAnchor release]
2311     Операция — ;
2312     Вызывает AllAnchors.Remove(Guid)
2318 Фрагмент с неоднозначным синтаксисом — for (ARAnchor* anchor in anchors) { // Convert to FGuid const FGuid AnchorGuid = FAppleARKitConversion::ToFGuid( anchor.identifier ); auto RemoveAnchorTask = FSimpleDelegateGraphTask::FDelegate::CreateSP(this, &FAppleARKitSystem::SessionDidRemoveAnchors_Internal, AnchorGuid); FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(RemoveAnchorTask, GET_STATID(STAT_FAppleARKitSystem_SessionDidRemoveAnchors), nullptr, ENamedThreads::GameThread); }
```

<a id="sym-590260"></a>

## FAppleARKitSystem::SessionDidAddAnchors_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2328 · function

```
void FAppleARKitSystem::SessionDidAddAnchors_Internal(TSharedRef<FAppleARKitAnchorData> AnchorData)
```

AST · строки 2328–2357

```
2330 Объявляет — const TSharedPtr<FARSupportInterface , ESPMode::ThreadSafe>& ARComponent = GetARCompositionComponent();
2331 Объявляет — const UARSessionConfig& SessionConfig = ARComponent->GetSessionConfig();
2334 Если (TrackedGeometryGroups.Contains(AnchorData->AnchorGUID))
2336   Завершает вызов без значения
2340 Если (!SessionConfig.ShouldEnableCameraTracking())
2342   Вызывает UpdateFrame()
2346 Если (FaceARSupport != nullptr && AnchorData->AnchorType == EAppleAnchorType::FaceAnchor)
2348   Вызывает FaceARSupport->PublishLiveLinkData(GetSessionGuid(), AnchorData)
2351 Если (PoseTrackingARLiveLink != nullptr && AnchorData->AnchorType == EAppleAnchorType::PoseAnchor)
2353   Вызывает PoseTrackingARLiveLink->PublishLiveLinkData(AnchorData)
2356 Вызывает TryCreateTrackedGeometry(AnchorData)
```

<a id="sym-590261"></a>

## FAppleARKitSystem::SessionDidUpdateAnchors_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2359 · function

```
void FAppleARKitSystem::SessionDidUpdateAnchors_Internal(TSharedRef<FAppleARKitAnchorData> AnchorData)
```

AST · строки 2359–2490

```
2361 Объявляет — double UpdateTimestamp = FPlatformTime::Seconds();
2363 Объявляет — const TSharedPtr<FARSupportInterface , ESPMode::ThreadSafe>& ARComponent = GetARCompositionComponent();
2364 Объявляет — const FTransform& AlignmentTransform = ARComponent->GetAlignmentTransform();
2365 Объявляет — const auto AnchorWorldTransform = AnchorData->Transform * AlignmentTransform * GetTrackingToWorldTransform();
2368 Если (!ARComponent->GetSessionConfig().ShouldEnableCameraTracking())
2370   Вызывает UpdateFrame()
2374 Если (FaceARSupport != nullptr && AnchorData->AnchorType == EAppleAnchorType::FaceAnchor)
2376   Вызывает FaceARSupport->PublishLiveLinkData(GetSessionGuid(), AnchorData)
2379 Если (PoseTrackingARLiveLink != nullptr && AnchorData->AnchorType == EAppleAnchorType::PoseAnchor)
2381   Вызывает PoseTrackingARLiveLink->PublishLiveLinkData(AnchorData)
2384 Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackedGeometryGroups.Find(AnchorData->AnchorGUID);
2385 Если (TrackedGeometryGroup != nullptr)
2387   Объявляет — UARTrackedGeometry* FoundGeometry = TrackedGeometryGroup->TrackedGeometry;
2388   Объявляет — TArray<UARPin*> PinsToUpdate = ARKitUtil::PinsFromGeometry(FoundGeometry, Pins);
2392   Объявляет — const FTransform Anchor_LocalToTrackingTransform_PreUpdate = FoundGeometry->GetLocalToTrackingTransform_NoAlignment();
2393   Объявляет — const FTransform& Anchor_LocalToTrackingTransform_PostUpdate = AnchorData->Transform;
2395   Объявляет — const FTransform AnchorDeltaTransform = Anchor_LocalToTrackingTransform_PreUpdate.GetRelativeTransform(Anchor_LocalToTrackingTransform_PostUpdate);
2397   Перебор — for (UARPin* Pin : PinsToUpdate)
2399     Объявляет — const FTransform Pin_LocalToTrackingTransform_PostUpdate = Pin->GetLocalToTrackingTransform_NoAlignment() * AnchorDeltaTransform;
2400     Вызывает Pin->OnTransformUpdated(Pin_LocalToTrackingTransform_PostUpdate)
2403   Вызывает FoundGeometry->SetTrackingState(AnchorData->bIsTracked ? EARTrackingState::Tracking : EARTrackingState::NotTracking)
2405   Выбор ветви — switch (AnchorData->AnchorType)
2407     Ветка EAppleAnchorType::Anchor
2409       Вызывает FoundGeometry->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform)
2410       Выходит из ближайшего цикла или switch — break;
2412     Ветка EAppleAnchorType::PlaneAnchor
2414       Если (UARPlaneGeometry* PlaneGeo = Cast<UARPlaneGeometry>(FoundGeometry))
2416         Вызывает PlaneGeo->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->Center, AnchorData->Extent, AnchorData->BoundaryVerts, nullptr)
2417         Вызывает PlaneGeo->SetOrientation(AnchorData->Orientation)
2418         Вызывает PlaneGeo->SetObjectClassification(AnchorData->ObjectClassification)
2420       Выходит из ближайшего цикла или switch — break;
2422     Ветка EAppleAnchorType::FaceAnchor
2424       Если (UARFaceGeometry* FaceGeo = Cast<UARFaceGeometry>(FoundGeometry))
2426         Вызывает FaceGeo->UpdateFaceGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->BlendShapes, AnchorData->FaceVerts, AnchorData->FaceIndices, AnchorData->FaceUVData, AnchorData->LeftEyeTransform, AnchorData->RightEyeTransform, AnchorData->LookAtTarget)
2428       Выходит из ближайшего цикла или switch — break;
2430     Ветка EAppleAnchorType::ImageAnchor
2432       Если (UARTrackedImage* ImageAnchor = Cast<UARTrackedImage>(FoundGeometry))
2434         Объявляет — auto* CandidateImage = CandidateImages.Find(AnchorData->DetectedAnchorName);
2435         Вызывает ensure(CandidateImage != nullptr)
2436         Объявляет — FVector2D PhysicalSize((*CandidateImage)->GetPhysicalWidth(), (*CandidateImage)->GetPhysicalHeight());
2437         Вызывает ImageAnchor->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, PhysicalSize, *CandidateImage)
2439       Выходит из ближайшего цикла или switch — break;
2441     Ветка EAppleAnchorType::EnvironmentProbeAnchor
2443       Если (UAppleARKitEnvironmentCaptureProbe* ProbeAnchor = Cast<UAppleARKitEnvironmentCaptureProbe>(FoundGeometry))
2446         Вызывает ProbeAnchor->UpdateEnvironmentCapture(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->Extent, AnchorData->ProbeTexture)
2448       Выходит из ближайшего цикла или switch — break;
2450     Ветка EAppleAnchorType::PoseAnchor
2452       Если (UARTrackedPose* TrackedPose = Cast<UARTrackedPose>(FoundGeometry))
2454         Вызывает TrackedPose->UpdateTrackedPose(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->TrackedPose)
2456       Выходит из ближайшего цикла или switch — break;
2458     Ветка EAppleAnchorType::MeshAnchor
2460       Если (UARMeshGeometry* MeshGeometry = Cast<UARMeshGeometry>(FoundGeometry))
2462         Вызывает MeshGeometry->UpdateTrackedGeometry(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform)
2464         Объявляет — UMRMeshComponent* MRMesh = MeshGeometry->GetUnderlyingMesh();
2465         Если (MRMesh && AnchorData->MeshData)
2467           Вызывает FARKitMeshData::UpdateMRMesh(AnchorWorldTransform, AnchorData->MeshData, MRMesh)
2470       Выходит из ближайшего цикла или switch — break;
2472     Ветка EAppleAnchorType::GeoAnchor
2474       Если (UARGeoAnchor* GeoAnchor = Cast<UARGeoAnchor>(FoundGeometry))
2476         Вызывает GeoAnchor->UpdateGeoAnchor(ARComponent.ToSharedRef(), AnchorData->FrameNumber, AnchorData->Timestamp, AnchorData->Transform, AlignmentTransform, AnchorData->Longitude, AnchorData->Latitude, AnchorData->AltitudeMeters, AnchorData->AltitudeSource)
2479       Выходит из ближайшего цикла или switch — break;
2484   Если (TrackedGeometryGroup->ARComponent)
2486     Вызывает TrackedGeometryGroup->ARComponent->Update(TrackedGeometryGroup->TrackedGeometry)
2487     Вызывает TriggerOnTrackableUpdatedDelegates(FoundGeometry)
```

<a id="sym-590262"></a>

## FAppleARKitSystem::SessionDidRemoveAnchors_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2492 · function

```
void FAppleARKitSystem::SessionDidRemoveAnchors_Internal(FGuid AnchorGuid)
```

AST · строки 2492–2529

```
2494 Объявляет — const TSharedPtr<FARSupportInterface , ESPMode::ThreadSafe>& ARComponent = GetARCompositionComponent();
2497 Если (!ARComponent->GetSessionConfig().ShouldEnableCameraTracking())
2499   Вызывает UpdateFrame()
2504 Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackedGeometryGroups.Find(AnchorGuid);
2506 Если (TrackedGeometryGroup != nullptr)
2508   Объявляет — UARTrackedGeometry* TrackedGeometryBeingRemoved = TrackedGeometryGroup->TrackedGeometry;
2509   Если (TrackedGeometryGroup->ARComponent)
2511     Вызывает TrackedGeometryGroup->ARComponent->Remove(TrackedGeometryBeingRemoved)
2512     Вызывает AARActor::RequestDestroyARActor(TrackedGeometryGroup->ARActor)
2515   Вызывает TrackedGeometryBeingRemoved->UpdateTrackingState(EARTrackingState::StoppedTracking)
2517   Объявляет — TArray<UARPin*> ARPinsBeingOrphaned = ARKitUtil::PinsFromGeometry(TrackedGeometryBeingRemoved, Pins);
2518   Перебор — for(UARPin* PinBeingOrphaned : ARPinsBeingOrphaned)
2520     Вызывает PinBeingOrphaned->OnTrackingStateChanged(EARTrackingState::StoppedTracking)
2523   Вызывает TriggerOnTrackableRemovedDelegates(TrackedGeometryBeingRemoved)
2527 Вызывает TrackedGeometryGroups.Remove(AnchorGuid)
2528 Вызывает FARKitMeshData::RemoveMeshData(AnchorGuid)
```

<a id="sym-590263"></a>

## FAppleARKitSystem::SessionDidUpdateFrame_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2533 · function

```
void FAppleARKitSystem::SessionDidUpdateFrame_Internal(TSharedRef<FAppleARKitFrame,ESPMode::ThreadSafe> Frame)
```

AST · строки 2533–2537

```
2535 Записывает в LastReceivedFrame значение Frame
2536 Вызывает UpdateFrame()
```

<a id="sym-590264"></a>

## FARKitThreadTimes::FARKitThreadTimes

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2546 · function

```
FARKitThreadTimes::FARKitThreadTimes()
```

AST · строки 2546–2557

```
2546 Инициализирует — : LastTotal(0) , NewTotal(0)
2550 Вызывает ThreadNames.Add(TEXT("com.apple.CoreMotion"))
2551 Вызывает ThreadNames.Add(TEXT("com.apple.arkit"))
2552 Вызывает ThreadNames.Add(TEXT("FilteringFrameDownsampleNodeWorkQueue"))
2553 Вызывает ThreadNames.Add(TEXT("FeatureDetectorNodeWorkQueue"))
2554 Вызывает ThreadNames.Add(TEXT("SurfaceDetectionNode"))
2555 Вызывает ThreadNames.Add(TEXT("VIOEngineNode"))
2556 Вызывает ThreadNames.Add(TEXT("ImageDetectionQueue"))
```

<a id="sym-590265"></a>

## FARKitThreadTimes::IsARKitThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2559 · function

```
bool FARKitThreadTimes::IsARKitThread(const FString & Name)
```

AST · строки 2559–2574

```
2561 Если (Name.Len() == 0)
2563   Возвращает false
2566 Цикл — for (int32 Index = 0; Index < ThreadNames.Num(); Index++)
2568   Если (Name.StartsWith(ThreadNames[Index]))
2570     Возвращает true
2573 Возвращает false
```

<a id="sym-590266"></a>

## FARKitThreadTimes::FrameReset

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2576 · function

```
void FARKitThreadTimes::FrameReset()
```

AST · строки 2576–2580

```
2578 Записывает в LastTotal значение NewTotal
2579 Записывает в NewTotal значение 0
```

<a id="sym-590267"></a>

## FAppleARKitSystem::UpdateARKitPerfStats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2584 · function

```
void FAppleARKitSystem::UpdateARKitPerfStats()
```

AST · строки 2584–2628

```
2586 Ветка препроцессора — #if STATS && SUPPORTS_ARKIT_1_0
2587   Объявляет — static FARKitThreadTimes ARKitThreadTimes;
2589   Вызывает SCOPE_CYCLE_COUNTER(STAT_FAppleARKitSystem_UpdateARKitPerf)
2590   Вызывает ARKitThreadTimes.FrameReset()
2592   Объявляет — thread_array_t ThreadArray;
2593   Объявляет — mach_msg_type_number_t ThreadCount;
2594   Если (task_threads(mach_task_self(), &ThreadArray, &ThreadCount) != KERN_SUCCESS)
2596     Завершает вызов без значения
2599   Цикл — for (int32 Index = 0; Index < (int32)ThreadCount; Index++)
2601     Объявляет — mach_msg_type_number_t ThreadInfoCount = THREAD_BASIC_INFO_COUNT;
2602     Объявляет — mach_msg_type_number_t ExtThreadInfoCount = THREAD_EXTENDED_INFO_COUNT;
2603     Объявляет — thread_info_data_t ThreadInfo;
2604     Объявляет — thread_extended_info_data_t ExtThreadInfo;
2606     Если (thread_info(ThreadArray[Index], THREAD_BASIC_INFO, (thread_info_t)ThreadInfo, &ThreadInfoCount) != KERN_SUCCESS)
2608       Переходит к следующей итерации — continue;
2611     Если (thread_info(ThreadArray[Index], THREAD_EXTENDED_INFO, (thread_info_t)&ExtThreadInfo, &ExtThreadInfoCount) != KERN_SUCCESS)
2613       Переходит к следующей итерации — continue;
2615     Объявляет — thread_basic_info_t BasicInfo = (thread_basic_info_t)ThreadInfo;
2616     Объявляет — FString ThreadName(ExtThreadInfo.pth_name);
2617     Если (ARKitThreadTimes.IsARKitThread(ThreadName))
2620       Объявляет — int32 ScaledPercent = FMath::RoundToInt((float)BasicInfo->cpu_usage / (float)TH_USAGE_SCALE * 100.f);
2621       Обновляет ARKitThreadTimes.NewTotal операцией += с ScaledPercent
2625   Вызывает vm_deallocate(mach_task_self(), (vm_offset_t)ThreadArray, ThreadCount * sizeof(thread_t))
2626   Вызывает SET_DWORD_STAT(STAT_ARKitThreads, ARKitThreadTimes.NewTotal)
```

<a id="sym-590268"></a>

## FAppleARKitSystem::WriteCameraImageToDisk

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2631 · function

```
void FAppleARKitSystem::WriteCameraImageToDisk(CVPixelBufferRef PixelBuffer)
```

AST с фрагментами · строки 2631–2658

```
2633 Вызывает CFRetain(PixelBuffer)
2634 Объявляет — int32 ImageQuality = GetMutableDefault<UAppleARKitSettings>()->GetWrittenCameraImageQuality();
2635 Объявляет — float ImageScale = GetMutableDefault<UAppleARKitSettings>()->GetWrittenCameraImageScale();
2636 Объявляет — ETextureRotationDirection ImageRotation = GetMutableDefault<UAppleARKitSettings>()->GetWrittenCameraImageRotation();
2637 Объявляет — FTimecode Timecode = TimecodeProvider->GetTimecode();
2638 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [PixelBuffer, ImageQuality, ImageScale, ImageRotation, Timecode]() { CIImage* SourceImage = [[CIImage alloc] initWithCVPixelBuffer: PixelBuffer]; TArray<uint8> JpegBytes; IAppleImageUtilsPlugin::Get().ConvertToJPEG(SourceImage, JpegBytes, ImageQuality, true, true, ImageScale, ImageRotation); [SourceImage release]; // Build a unique file name FDateTime DateTime = FDateTime::UtcNow(); static FString UserDir = FPlatformProcess::UserDir(); const FString& FaceDir = GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingLogDir(); const TCHAR* SubDir = FaceDir.Len() > 0 ? *FaceDir : TEXT("CameraImages"); FString FileName = FString::Printf(TEXT("%s%s/Image_%d-%d-%d-%d-%d-%d-%d.jpeg"), *UserDir, SubDir, DateTime.GetYear(), DateTime.GetMonth(), DateTime.GetDay(), Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames); // Write the jpeg to disk if (!FFileHelper::SaveArrayToFile(JpegBytes, *FileName)) { UE_LOGF(LogAppleARKit, Error, "Failed to save JPEG to file name '%ls'", *FileName); } CFRelease(PixelBuffer); })
```

<a id="sym-590269"></a>

## FAppleARKitSystem::WriteCameraImageToDisk::__anon9d0326a40302

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2639 · function

```
FAppleARKitSystem::WriteCameraImageToDisk::__anon9d0326a40302()
```

Лямбда AST с фрагментами · строки 2639–2657

```
2638 Захват лямбды — [PixelBuffer, ImageQuality, ImageScale, ImageRotation, Timecode]
2640 Объявляет — CIImage* SourceImage = [[CIImage alloc] initWithCVPixelBuffer: PixelBuffer]; TArray<uint8> JpegBytes;
2642 Вызывает IAppleImageUtilsPlugin::Get().ConvertToJPEG(SourceImage, JpegBytes, ImageQuality, true, true, ImageScale, ImageRotation)
2643 Фрагмент с неоднозначным синтаксисом — [SourceImage release]
2643 Операция — ;
2645 Объявляет — FDateTime DateTime = FDateTime::UtcNow();
2646 Объявляет — static FString UserDir = FPlatformProcess::UserDir();
2647 Объявляет — const FString& FaceDir = GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingLogDir();
2648 Объявляет — const TCHAR* SubDir = FaceDir.Len() > 0 ? *FaceDir : TEXT("CameraImages");
2649 Объявляет — FString FileName = FString::Printf(TEXT("%s%s/Image_%d-%d-%d-%d-%d-%d-%d.jpeg"), *UserDir, SubDir, DateTime.GetYear(), DateTime.GetMonth(), DateTime.GetDay(), Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames);
2652 Если (!FFileHelper::SaveArrayToFile(JpegBytes, *FileName))
2654   Вызывает UE_LOGF(LogAppleARKit, Error, "Failed to save JPEG to file name '%ls'", *FileName)
2656 Вызывает CFRelease(PixelBuffer)
```

<a id="sym-590270"></a>

## FAppleARKitSystem::OnIsSessionTrackingFeatureSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2661 · function

```
bool FAppleARKitSystem::OnIsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

Возвращает результат FAppleARKitConversion::IsSessionTrackingFeatureSupported с аргументами SessionType, SessionTrackingFeature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2661–2664

```
2663 Возвращает FAppleARKitConversion::IsSessionTrackingFeatureSupported(SessionType, SessionTrackingFeature)
```

<a id="sym-590271"></a>

## FAppleARKitSystem::OnGetTracked2DPose

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2666 · function

```
TArray<FARPose2D> FAppleARKitSystem::OnGetTracked2DPose() const
```

AST · строки 2666–2674

```
2668 Если (GameThreadFrame && GameThreadFrame->Tracked2DPose.SkeletonDefinition.NumJoints > 0)
2670   Возвращает { GameThreadFrame->Tracked2DPose }
2673 Возвращает {}
```

<a id="sym-590272"></a>

## FAppleARKitSystem::OnIsSceneReconstructionSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2676 · function

```
bool FAppleARKitSystem::OnIsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod) const
```

Возвращает результат FAppleARKitConversion::IsSceneReconstructionSupported с аргументами SessionType, SceneReconstructionMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2676–2679

```
2678 Возвращает FAppleARKitConversion::IsSceneReconstructionSupported(SessionType, SceneReconstructionMethod)
```

<a id="sym-590273"></a>

## FAppleARKitSystem::OnAddTrackedPointWithName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2681 · function

```
bool FAppleARKitSystem::OnAddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

AST с фрагментами · строки 2681–2709

```
2683 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
2684   Если (FAppleARKitAvailability::SupportsARKit20() && Session)
2686     Если (bDeletePointsWithSameName)
2688       Объявляет — FScopeLock ScopeLock(&AnchorsLock);
2689       Перебор — for (auto Itr : AllAnchors)
2691         Объявляет — auto Anchor = Itr.Value;
2692         Если (FString(Anchor.name) == PointName)
2694           Фрагмент с неоднозначным синтаксисом — [Session removeAnchor: Anchor]
2694           Операция — ;
2699     Объявляет — const TSharedPtr<FARSupportInterface , ESPMode::ThreadSafe>& ARComponent = GetARCompositionComponent();
2700     Объявляет — const FTransform& AlignmentTransform = ARComponent->GetAlignmentTransform();
2701     Объявляет — const auto TrackingToWorldTransform = GetTrackingToWorldTransform();
2702     Объявляет — const auto AnchorTransform = WorldTransform * TrackingToWorldTransform.Inverse() * AlignmentTransform.Inverse();
2703     Объявляет — auto Anchor = [[ARAnchor alloc] initWithName: PointName.GetNSString()
2703     Операция — transform: FAppleARKitConversion::ToARKitMatrix(AnchorTransform)];
2704     Фрагмент с неоднозначным синтаксисом — [Session addAnchor: Anchor]
2704     Операция — ;
2705     Возвращает true
2708 Возвращает false
```

<a id="sym-590274"></a>

## FAppleARKitSystem::OnGetNumberOfTrackedFacesSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2711 · function

```
int32 FAppleARKitSystem::OnGetNumberOfTrackedFacesSupported() const
```

AST · строки 2711–2718

```
2713 Если (auto Implementation = GetModularInterface<IAppleARKitFaceSupport>())
2715   Возвращает Implementation->GetNumberOfTrackedFacesSupported()
2717 Возвращает 0
```

<a id="sym-590275"></a>

## FAppleARKitSystem::OnGetCameraIntrinsics

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2720 · function

```
bool FAppleARKitSystem::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

AST · строки 2720–2730

```
2722 Если (GameThreadFrame)
2724   Записывает в OutCameraIntrinsics.ImageResolution значение { (int32)GameThreadFrame->Camera.ImageResolution.X, (int32)GameThreadFrame->Camera.ImageResolution.Y }
2725   Записывает в OutCameraIntrinsics.FocalLength значение GameThreadFrame->Camera.FocalLength
2726   Записывает в OutCameraIntrinsics.PrincipalPoint значение GameThreadFrame->Camera.PrincipalPoint
2727   Возвращает true
2729 Возвращает false
```

<a id="sym-590276"></a>

## FAppleARKitSystem::GetGuidForGeometry

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2732 · function

```
bool FAppleARKitSystem::GetGuidForGeometry(UARTrackedGeometry * InGeometry,FGuid & OutGuid) const
```

AST · строки 2732–2746

```
2734 Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateConstIterator(); GeoIt; ++GeoIt)
2736   Объявляет — const FTrackedGeometryGroup& TrackedGeometryGroup = GeoIt.Value();
2738   Если (TrackedGeometryGroup.TrackedGeometry == InGeometry)
2740     Записывает в OutGuid значение GeoIt.Key()
2741     Возвращает true
2745 Возвращает false
```

<a id="sym-590277"></a>

## FAppleARKitSystem::GetSessionGuid

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2748 · function

```
FGuid FAppleARKitSystem::GetSessionGuid() const
```

AST · строки 2748–2758

```
2750 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
2751   Если (FAppleARKitAvailability::SupportsARKit30() && Session)
2753     Возвращает FAppleARKitConversion::ToFGuid(Session.identifier)
2757 Возвращает {}
```

<a id="sym-590278"></a>

## AppleARKitSupport::CreateAppleARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2762 · function

```
TSharedPtr<class FAppleARKitSystem,ESPMode::ThreadSafe> AppleARKitSupport::CreateAppleARKitSystem()
```

AST · строки 2762–2773

```
2764 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
2766   Если (FAppleARKitAvailability::SupportsARKit10())
2768     Объявляет — auto NewARKitSystem = MakeShared<FAppleARKitSystem, ESPMode::ThreadSafe>();
2769     Возвращает NewARKitSystem
2772 Возвращает TSharedPtr<class FAppleARKitSystem, ESPMode::ThreadSafe>()
```

<a id="sym-590279"></a>

## UAppleARKitSettings::GetTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2776 · function

```
UTimecodeProvider * UAppleARKitSettings::GetTimecodeProvider()
```

AST · строки 2776–2795

```
2778 Объявляет — const FString& ProviderName = GetDefault<UAppleARKitSettings>()->ARKitTimecodeProvider;
2779 Объявляет — UTimecodeProvider* TimecodeProvider = FindObject<UTimecodeProvider>(GEngine, *ProviderName);
2780 Если (TimecodeProvider == nullptr)
2783   Объявляет — UClass* Class = LoadClass<UTimecodeProvider>(nullptr, *ProviderName);
2784   Если (Class != nullptr)
2786     Записывает в TimecodeProvider значение NewObject<UTimecodeProvider>(GEngine, Class)
2790 Если (TimecodeProvider == nullptr)
2792   Записывает в TimecodeProvider значение NewObject<UTimecodeProvider>(GEngine, UAppleARKitTimecodeProvider::StaticClass())
2794 Возвращает TimecodeProvider
```

<a id="sym-590280"></a>

## UAppleARKitSettings::CreateFaceTrackingLogDir

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2797 · function

```
void UAppleARKitSettings::CreateFaceTrackingLogDir()
```

AST · строки 2797–2806

```
2799 Объявляет — const FString& FaceDir = GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingLogDir();
2800 Объявляет — const TCHAR* SubDir = FaceDir.Len() > 0 ? *FaceDir : TEXT("FaceTracking");
2801 Объявляет — const FString UserDir = FPlatformProcess::UserDir();
2802 Если (!IFileManager::Get().DirectoryExists(*(UserDir / SubDir)))
2804   Вызывает IFileManager::Get().MakeDirectory(*(UserDir / SubDir))
```

<a id="sym-590281"></a>

## UAppleARKitSettings::CreateImageLogDir

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2808 · function

```
void UAppleARKitSettings::CreateImageLogDir()
```

AST · строки 2808–2817

```
2810 Объявляет — const FString& FaceDir = GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingLogDir();
2811 Объявляет — const TCHAR* SubDir = FaceDir.Len() > 0 ? *FaceDir : TEXT("CameraImages");
2812 Объявляет — const FString UserDir = FPlatformProcess::UserDir();
2813 Если (!IFileManager::Get().DirectoryExists(*(UserDir / SubDir)))
2815   Вызывает IFileManager::Get().MakeDirectory(*(UserDir / SubDir))
```

<a id="sym-590282"></a>

## UAppleARKitSettings::GetFaceTrackingLogDir

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2819 · function

```
FString UAppleARKitSettings::GetFaceTrackingLogDir()
```

AST · строки 2819–2823

```
2821 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2822 Возвращает FaceTrackingLogDir
```

<a id="sym-590283"></a>

## UAppleARKitSettings::IsLiveLinkEnabledForFaceTracking

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2825 · function

```
bool UAppleARKitSettings::IsLiveLinkEnabledForFaceTracking()
```

AST · строки 2825–2829

```
2827 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2828 Возвращает LivelinkTrackingTypes.Contains(ELivelinkTrackingType::FaceTracking)
```

<a id="sym-590284"></a>

## UAppleARKitSettings::IsLiveLinkEnabledForPoseTracking

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2831 · function

```
bool UAppleARKitSettings::IsLiveLinkEnabledForPoseTracking()
```

AST · строки 2831–2835

```
2833 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2834 Возвращает LivelinkTrackingTypes.Contains(ELivelinkTrackingType::PoseTracking)
```

<a id="sym-590285"></a>

## UAppleARKitSettings::IsFaceTrackingLoggingEnabled

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2837 · function

```
bool UAppleARKitSettings::IsFaceTrackingLoggingEnabled()
```

AST · строки 2837–2841

```
2839 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2840 Возвращает bFaceTrackingLogData
```

<a id="sym-590286"></a>

## UAppleARKitSettings::ShouldFaceTrackingLogPerFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2843 · function

```
bool UAppleARKitSettings::ShouldFaceTrackingLogPerFrame()
```

AST · строки 2843–2847

```
2845 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2846 Возвращает bFaceTrackingWriteEachFrame
```

<a id="sym-590287"></a>

## UAppleARKitSettings::GetFaceTrackingFileWriterType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2849 · function

```
EARFaceTrackingFileWriterType UAppleARKitSettings::GetFaceTrackingFileWriterType()
```

AST · строки 2849–2853

```
2851 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2852 Возвращает FaceTrackingFileWriterType
```

<a id="sym-590288"></a>

## UAppleARKitSettings::ShouldWriteCameraImagePerFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2855 · function

```
bool UAppleARKitSettings::ShouldWriteCameraImagePerFrame()
```

AST · строки 2855–2859

```
2857 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2858 Возвращает bShouldWriteCameraImagePerFrame
```

<a id="sym-590289"></a>

## UAppleARKitSettings::GetWrittenCameraImageScale

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2861 · function

```
float UAppleARKitSettings::GetWrittenCameraImageScale()
```

AST · строки 2861–2865

```
2863 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2864 Возвращает WrittenCameraImageScale
```

<a id="sym-590290"></a>

## UAppleARKitSettings::GetWrittenCameraImageQuality

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2867 · function

```
int32 UAppleARKitSettings::GetWrittenCameraImageQuality()
```

AST · строки 2867–2871

```
2869 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2870 Возвращает WrittenCameraImageQuality
```

<a id="sym-590291"></a>

## UAppleARKitSettings::GetWrittenCameraImageRotation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2873 · function

```
ETextureRotationDirection UAppleARKitSettings::GetWrittenCameraImageRotation()
```

AST · строки 2873–2877

```
2875 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2876 Возвращает WrittenCameraImageRotation
```

<a id="sym-590292"></a>

## UAppleARKitSettings::GetLiveLinkPublishingPort

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2879 · function

```
int32 UAppleARKitSettings::GetLiveLinkPublishingPort()
```

AST · строки 2879–2883

```
2881 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2882 Возвращает LiveLinkPublishingPort
```

<a id="sym-590293"></a>

## UAppleARKitSettings::GetFaceTrackingLiveLinkSubjectName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2885 · function

```
FName UAppleARKitSettings::GetFaceTrackingLiveLinkSubjectName()
```

AST · строки 2885–2889

```
2887 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2888 Возвращает DefaultFaceTrackingLiveLinkSubjectName
```

<a id="sym-590294"></a>

## UAppleARKitSettings::GetPoseTrackingLiveLinkSubjectName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2891 · function

```
FName UAppleARKitSettings::GetPoseTrackingLiveLinkSubjectName()
```

AST · строки 2891–2895

```
2893 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2894 Возвращает DefaultPoseTrackingLiveLinkSubjectName
```

<a id="sym-590295"></a>

## UAppleARKitSettings::GetFaceTrackingDirection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2897 · function

```
EARFaceTrackingDirection UAppleARKitSettings::GetFaceTrackingDirection()
```

AST · строки 2897–2901

```
2899 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2900 Возвращает DefaultFaceTrackingDirection
```

<a id="sym-590296"></a>

## UAppleARKitSettings::ShouldAdjustThreadPriorities

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2903 · function

```
bool UAppleARKitSettings::ShouldAdjustThreadPriorities()
```

AST · строки 2903–2907

```
2905 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2906 Возвращает bAdjustThreadPrioritiesDuringARSession
```

<a id="sym-590297"></a>

## UAppleARKitSettings::GetGameThreadPriorityOverride

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2909 · function

```
int32 UAppleARKitSettings::GetGameThreadPriorityOverride()
```

AST · строки 2909–2913

```
2911 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2912 Возвращает GameThreadPriorityOverride
```

<a id="sym-590298"></a>

## UAppleARKitSettings::GetRenderThreadPriorityOverride

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2915 · function

```
int32 UAppleARKitSettings::GetRenderThreadPriorityOverride()
```

AST · строки 2915–2919

```
2917 Объявляет — FScopeLock ScopeLock(&CriticalSection);
2918 Возвращает RenderThreadPriorityOverride
```

<a id="sym-590299"></a>

## UAppleARKitSettings::Exec_Runtime

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2921 · function

```
bool UAppleARKitSettings::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2921–2971

```
2923 Если (FParse::Command(&Cmd, TEXT("ARKitSettings")))
2925   Объявляет — FScopeLock ScopeLock(&CriticalSection);
2927   Если (FParse::Command(&Cmd, TEXT("StartFileWriting")))
2929     Вызывает UAppleARKitSettings::CreateFaceTrackingLogDir()
2930     Записывает в bFaceTrackingLogData значение true
2931     Записывает в bShouldWriteCameraImagePerFrame значение true
2932     Возвращает true
2934   Иначе
2934     Если (FParse::Command(&Cmd, TEXT("StopFileWriting")))
2936       Записывает в bFaceTrackingLogData значение false
2937       Записывает в bShouldWriteCameraImagePerFrame значение false
2938       Возвращает true
2940     Иначе
2940       Если (FParse::Command(&Cmd, TEXT("StartCameraFileWriting")))
2942         Записывает в bShouldWriteCameraImagePerFrame значение true
2943         Возвращает true
2945       Иначе
2945         Если (FParse::Command(&Cmd, TEXT("StopCameraFileWriting")))
2947           Записывает в bShouldWriteCameraImagePerFrame значение false
2948           Возвращает true
2950         Иначе
2950           Если (FParse::Command(&Cmd, TEXT("SavePerFrame")))
2952             Записывает в bFaceTrackingWriteEachFrame значение true
2953             Возвращает true
2955           Иначе
2955             Если (FParse::Command(&Cmd, TEXT("SaveOnDemand")))
2957               Записывает в bFaceTrackingWriteEachFrame значение false
2958               Возвращает true
2960             Иначе
2960               Если (FParse::Value(Cmd, TEXT("FaceLogDir="), FaceTrackingLogDir))
2962                 Вызывает UAppleARKitSettings::CreateFaceTrackingLogDir()
2963                 Возвращает true
2965               Иначе
2965                 Если (FParse::Value(Cmd, TEXT("LiveLinkSubjectName="), DefaultFaceTrackingLiveLinkSubjectName))
2967                   Возвращает true
2970 Возвращает false
```

<a id="sym-590300"></a>

## MeshARTestingExec

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 2975 · function

```
bool MeshARTestingExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2975–3013

```
2977 Объявляет — bool bHandled = false;
2979 Если (FParse::Command(&Cmd, TEXT("ARKIT")))
2981   Если (FParse::Command(&Cmd, TEXT("MRMESH")))
2983     Объявляет — AAROriginActor* OriginActor = AAROriginActor::GetOriginActor();
2984     Объявляет — UMRMeshComponent* NewComp = NewObject<UMRMeshComponent>(OriginActor);
2985     Вызывает NewComp->RegisterComponent()
2986     Вызывает NewComp->SetUseWireframe(true)
2988     Объявляет — FTransform Transform = FTransform::Identity;
2989     Объявляет — TArray<FVector> Vertices;
2990     Объявляет — TArray<MRMESH_INDEX_TYPE> Indices;
2992     Вызывает Vertices.Reset(4)
2993     Вызывает Vertices.Add(FVector(100.f, 100.f, 0.f))
2994     Вызывает Vertices.Add(FVector(100.f, -100.f, 0.f))
2995     Вызывает Vertices.Add(FVector(-100.f, -100.f, 0.f))
2996     Вызывает Vertices.Add(FVector(-100.f, 100.f, 0.f))
2998     Вызывает Indices.Reset(6)
2999     Вызывает Indices.Add(0)
3000     Вызывает Indices.Add(1)
3001     Вызывает Indices.Add(2)
3002     Вызывает Indices.Add(2)
3003     Вызывает Indices.Add(3)
3004     Вызывает Indices.Add(0)
3006     Вызывает NewComp->UpdateMesh(Transform.GetLocation(), Transform.GetRotation(), Transform.GetScale3D(), Vertices, Indices)
3008     Возвращает true
3012 Возвращает false
```

<a id="sym-590301"></a>

## MeshARTestingExecRegistration

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.cpp, строка 3015 · prototype

```
FStaticSelfRegisteringExec MeshARTestingExecRegistration(MeshARTestingExec)
```

Реализация для этой записи пока не установлена.

<a id="sym-590302"></a>

## FAppleARKitSystem::FAppleARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 36 · prototype

```
FAppleARKitSystem::FAppleARKitSystem()
```

[Разбор связанной реализации](symbols-0591.md#sym-590174)

<a id="sym-590303"></a>

## FAppleARKitSystem::~FAppleARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 37 · prototype

```
FAppleARKitSystem::~FAppleARKitSystem()
```

[Разбор связанной реализации](symbols-0591.md#sym-590175)

<a id="sym-590304"></a>

## FAppleARKitSystem::GetSystemName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 40 · prototype

```
FName FAppleARKitSystem::GetSystemName() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590181)

Комментарий исходника

```
~ IXRTrackingSystem
```

<a id="sym-590305"></a>

## FAppleARKitSystem::GetXRSystemFlags

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 41 · prototype

```
int32 FAppleARKitSystem::GetXRSystemFlags() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590182)

<a id="sym-590306"></a>

## FAppleARKitSystem::GetCurrentPose

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 42 · prototype

```
bool FAppleARKitSystem::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0591.md#sym-590183)

<a id="sym-590307"></a>

## FAppleARKitSystem::GetVersionString

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 43 · prototype

```
FString FAppleARKitSystem::GetVersionString() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590184)

<a id="sym-590308"></a>

## FAppleARKitSystem::EnumerateTrackedDevices

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 44 · prototype

```
bool FAppleARKitSystem::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

[Разбор связанной реализации](symbols-0591.md#sym-590185)

<a id="sym-590309"></a>

## FAppleARKitSystem::ResetOrientationAndPosition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 45 · prototype

```
void FAppleARKitSystem::ResetOrientationAndPosition(float Yaw)
```

[Разбор связанной реализации](symbols-0591.md#sym-590189)

<a id="sym-590310"></a>

## FAppleARKitSystem::IsHeadTrackingAllowed

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 46 · prototype

```
bool FAppleARKitSystem::IsHeadTrackingAllowed() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590190)

<a id="sym-590311"></a>

## FAppleARKitSystem::GetXRCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 47 · prototype

```
TSharedPtr<class IXRCamera,ESPMode::ThreadSafe> FAppleARKitSystem::GetXRCamera(int32 DeviceId)
```

[Разбор связанной реализации](symbols-0591.md#sym-590191)

<a id="sym-590312"></a>

## FAppleARKitSystem::GetWorldToMetersScale

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 48 · prototype

```
float FAppleARKitSystem::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590193)

<a id="sym-590313"></a>

## FAppleARKitSystem::OnBeginRendering_GameThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 49 · prototype

```
void FAppleARKitSystem::OnBeginRendering_GameThread(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0591.md#sym-590194)

<a id="sym-590314"></a>

## FAppleARKitSystem::OnStartGameFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 50 · prototype

```
bool FAppleARKitSystem::OnStartGameFrame(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0591.md#sym-590195)

<a id="sym-590315"></a>

## FAppleARKitSystem::GetARSessionRawPointer

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 53 · prototype

```
void * FAppleARKitSystem::GetARSessionRawPointer()
```

[Разбор связанной реализации](symbols-0591.md#sym-590196)

<a id="sym-590316"></a>

## FAppleARKitSystem::GetGameThreadARFrameRawPointer

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 54 · prototype

```
void * FAppleARKitSystem::GetGameThreadARFrameRawPointer()
```

[Разбор связанной реализации](symbols-0591.md#sym-590197)

<a id="sym-590317"></a>

## FAppleARKitSystem::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 57 · prototype

```
void FAppleARKitSystem::Shutdown()
```

[Разбор связанной реализации](symbols-0591.md#sym-590176)

Комментарий исходника

```
So the module can shut down the ar services cleanly
```

<a id="sym-590318"></a>

## FAppleARKitSystem::GetGuidForGeometry

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 59 · prototype

```
bool FAppleARKitSystem::GetGuidForGeometry(UARTrackedGeometry * InGeometry,FGuid & OutGuid) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590276)

<a id="sym-590319"></a>

## FAppleARKitSystem::AddReferencedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 63 · prototype

```
void FAppleARKitSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0591.md#sym-590236)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-590320"></a>

## FAppleARKitSystem::GetReferencerName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 64 · function

```
FString FAppleARKitSystem::GetReferencerName() const
```

AST · строки 64–64

```
64 Возвращает "AppleARKitSystem"
```

<a id="sym-590321"></a>

## FAppleARKitSystem::IsARAvailable

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 69 · prototype

```
bool FAppleARKitSystem::IsARAvailable() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590177)

Комментарий исходника

```
Returns true/false based on whether AR features are available
```

<a id="sym-590322"></a>

## FAppleARKitSystem::OnARSystemInitialized

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 70 · prototype

```
void FAppleARKitSystem::OnARSystemInitialized()
```

[Разбор связанной реализации](symbols-0591.md#sym-590198)

<a id="sym-590323"></a>

## FAppleARKitSystem::OnGetTrackingQuality

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 71 · prototype

```
EARTrackingQuality FAppleARKitSystem::OnGetTrackingQuality() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590199)

<a id="sym-590324"></a>

## FAppleARKitSystem::OnGetTrackingQualityReason

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 72 · prototype

```
EARTrackingQualityReason FAppleARKitSystem::OnGetTrackingQualityReason() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590200)

<a id="sym-590325"></a>

## FAppleARKitSystem::OnStartARSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 73 · prototype

```
void FAppleARKitSystem::OnStartARSession(UARSessionConfig * SessionConfig)
```

[Разбор связанной реализации](symbols-0591.md#sym-590201)

<a id="sym-590326"></a>

## FAppleARKitSystem::OnPauseARSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 74 · prototype

```
void FAppleARKitSystem::OnPauseARSession()
```

[Разбор связанной реализации](symbols-0591.md#sym-590202)

<a id="sym-590327"></a>

## FAppleARKitSystem::OnStopARSession

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 75 · prototype

```
void FAppleARKitSystem::OnStopARSession()
```

[Разбор связанной реализации](symbols-0591.md#sym-590203)

<a id="sym-590328"></a>

## FAppleARKitSystem::OnGetARSessionStatus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 76 · prototype

```
FARSessionStatus FAppleARKitSystem::OnGetARSessionStatus() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590204)

<a id="sym-590329"></a>

## FAppleARKitSystem::OnSetAlignmentTransform

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 77 · prototype

```
void FAppleARKitSystem::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-0591.md#sym-590205)

<a id="sym-590330"></a>

## FAppleARKitSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 78 · prototype

```
TArray<FARTraceResult> FAppleARKitSystem::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-0591.md#sym-590208)

<a id="sym-590331"></a>

## FAppleARKitSystem::OnLineTraceTrackedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 79 · prototype

```
TArray<FARTraceResult> FAppleARKitSystem::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-0591.md#sym-590210)

<a id="sym-590332"></a>

## FAppleARKitSystem::OnGetAllTrackedGeometries

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 80 · prototype

```
TArray<UARTrackedGeometry * > FAppleARKitSystem::OnGetAllTrackedGeometries() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590211)

<a id="sym-590333"></a>

## FAppleARKitSystem::OnGetAllPins

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 81 · prototype

```
TArray<UARPin * > FAppleARKitSystem::OnGetAllPins() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590212)

<a id="sym-590334"></a>

## FAppleARKitSystem::OnIsTrackingTypeSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 82 · prototype

```
bool FAppleARKitSystem::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590218)

<a id="sym-590335"></a>

## FAppleARKitSystem::OnGetCurrentLightEstimate

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 83 · prototype

```
UARLightEstimate * FAppleARKitSystem::OnGetCurrentLightEstimate() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590214)

<a id="sym-590336"></a>

## FAppleARKitSystem::FindARPinByComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 84 · prototype

```
UARPin * FAppleARKitSystem::FindARPinByComponent(const USceneComponent * Component) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590215)

<a id="sym-590337"></a>

## FAppleARKitSystem::OnPinComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 85 · prototype

```
UARPin * FAppleARKitSystem::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-0591.md#sym-590216)

<a id="sym-590338"></a>

## FAppleARKitSystem::OnRemovePin

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 86 · prototype

```
void FAppleARKitSystem::OnRemovePin(UARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0591.md#sym-590217)

<a id="sym-590339"></a>

## FAppleARKitSystem::OnTryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 87 · prototype

```
bool FAppleARKitSystem::OnTryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InAnchorName,UARPin * & OutAnchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590256)

<a id="sym-590340"></a>

## FAppleARKitSystem::OnGetARTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 88 · prototype

```
UARTexture * FAppleARKitSystem::OnGetARTexture(EARTextureType TextureType) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590213)

<a id="sym-590341"></a>

## FAppleARKitSystem::OnAddManualEnvironmentCaptureProbe

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 89 · prototype

```
bool FAppleARKitSystem::OnAddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

[Разбор связанной реализации](symbols-0591.md#sym-590219)

<a id="sym-590342"></a>

## FAppleARKitSystem::OnGetCandidateObject

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 90 · prototype

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FAppleARKitSystem::OnGetCandidateObject(FVector Location,FVector Extent) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590233)

<a id="sym-590343"></a>

## FAppleARKitSystem::OnSaveWorld

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 91 · prototype

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FAppleARKitSystem::OnSaveWorld() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590234)

<a id="sym-590344"></a>

## FAppleARKitSystem::OnGetWorldMappingStatus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 92 · prototype

```
EARWorldMappingState FAppleARKitSystem::OnGetWorldMappingStatus() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590235)

<a id="sym-590345"></a>

## FAppleARKitSystem::OnGetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 93 · prototype

```
TArray<FARVideoFormat> FAppleARKitSystem::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590220)

<a id="sym-590346"></a>

## FAppleARKitSystem::OnGetPointCloud

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 94 · prototype

```
TArray<FVector> FAppleARKitSystem::OnGetPointCloud() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590221)

<a id="sym-590347"></a>

## FAppleARKitSystem::OnAddRuntimeCandidateImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 95 · function

```
bool FAppleARKitSystem::OnAddRuntimeCandidateImage(UARSessionConfig * SessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-590348"></a>

## FAppleARKitSystem::OnIsSessionTrackingFeatureSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 97 · prototype

```
bool FAppleARKitSystem::OnIsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590270)

<a id="sym-590349"></a>

## FAppleARKitSystem::OnGetTracked2DPose

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 98 · prototype

```
TArray<FARPose2D> FAppleARKitSystem::OnGetTracked2DPose() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590271)

<a id="sym-590350"></a>

## FAppleARKitSystem::OnIsSceneReconstructionSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 99 · prototype

```
bool FAppleARKitSystem::OnIsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590272)

<a id="sym-590351"></a>

## FAppleARKitSystem::OnAddTrackedPointWithName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 100 · prototype

```
bool FAppleARKitSystem::OnAddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

[Разбор связанной реализации](symbols-0591.md#sym-590273)

<a id="sym-590352"></a>

## FAppleARKitSystem::OnGetNumberOfTrackedFacesSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 101 · prototype

```
int32 FAppleARKitSystem::OnGetNumberOfTrackedFacesSupported() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590274)

<a id="sym-590353"></a>

## FAppleARKitSystem::OnGetCameraIntrinsics

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 102 · prototype

```
bool FAppleARKitSystem::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590275)

<a id="sym-590354"></a>

## FAppleARKitSystem::Run

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 106 · prototype

```
bool FAppleARKitSystem::Run(UARSessionConfig * SessionConfig)
```

[Разбор связанной реализации](symbols-0591.md#sym-590242)

<a id="sym-590355"></a>

## FAppleARKitSystem::IsRunning

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 107 · prototype

```
bool FAppleARKitSystem::IsRunning() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590243)

<a id="sym-590356"></a>

## FAppleARKitSystem::Pause

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 108 · prototype

```
bool FAppleARKitSystem::Pause()
```

[Разбор связанной реализации](symbols-0591.md#sym-590244)

<a id="sym-590357"></a>

## FAppleARKitSystem::OrientationChanged

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 109 · prototype

```
void FAppleARKitSystem::OrientationChanged(const int32 NewOrientation)
```

[Разбор связанной реализации](symbols-0591.md#sym-590245)

<a id="sym-590358"></a>

## FAppleARKitSystem::UpdateFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 110 · prototype

```
void FAppleARKitSystem::UpdateFrame()
```

[Разбор связанной реализации](symbols-0591.md#sym-590188)

<a id="sym-590359"></a>

## FAppleARKitSystem::CalcTrackingToWorldRotation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 111 · prototype

```
void FAppleARKitSystem::CalcTrackingToWorldRotation()
```

[Разбор связанной реализации](symbols-0591.md#sym-590186)

<a id="sym-590360"></a>

## FAppleARKitSystem::WriteCameraImageToDisk

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 114 · prototype

```
void FAppleARKitSystem::WriteCameraImageToDisk(CVPixelBufferRef PixelBuffer)
```

[Разбор связанной реализации](symbols-0591.md#sym-590268)

Комментарий исходника

```
Asynchronously writes a JPEG to disk
```

<a id="sym-590361"></a>

## FAppleARKitSystem::GetARKitXRCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 116 · prototype

```
class:FAppleARKitXRCamera * FAppleARKitSystem::GetARKitXRCamera()
```

[Разбор связанной реализации](symbols-0591.md#sym-590192)

<a id="sym-590362"></a>

## FAppleARKitSystem::SessionDidUpdateFrame_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 120 · prototype

```
void FAppleARKitSystem::SessionDidUpdateFrame_DelegateThread(TSharedPtr<FAppleARKitFrame,ESPMode::ThreadSafe> Frame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590246)

Комментарий исходника

```
Session delegate callbacks
```

<a id="sym-590363"></a>

## FAppleARKitSystem::SessionDidFailWithError_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 121 · prototype

```
void FAppleARKitSystem::SessionDidFailWithError_DelegateThread(const FString & Error)
```

[Разбор связанной реализации](symbols-0591.md#sym-590247)

<a id="sym-590364"></a>

## FAppleARKitSystem::SessionDidAddAnchors_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 123 · prototype

```
void FAppleARKitSystem::SessionDidAddAnchors_DelegateThread(NSArray<ARAnchor * > * anchors)
```

[Разбор связанной реализации](symbols-0591.md#sym-590257)

<a id="sym-590365"></a>

## FAppleARKitSystem::SessionDidUpdateAnchors_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 124 · prototype

```
void FAppleARKitSystem::SessionDidUpdateAnchors_DelegateThread(NSArray<ARAnchor * > * anchors)
```

[Разбор связанной реализации](symbols-0591.md#sym-590258)

<a id="sym-590366"></a>

## FAppleARKitSystem::SessionDidRemoveAnchors_DelegateThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 125 · prototype

```
void FAppleARKitSystem::SessionDidRemoveAnchors_DelegateThread(NSArray<ARAnchor * > * anchors)
```

[Разбор связанной реализации](symbols-0591.md#sym-590259)

<a id="sym-590367"></a>

## FAppleARKitSystem::SessionDidAddAnchors_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 127 · prototype

```
void FAppleARKitSystem::SessionDidAddAnchors_Internal(TSharedRef<FAppleARKitAnchorData> AnchorData)
```

[Разбор связанной реализации](symbols-0591.md#sym-590260)

<a id="sym-590368"></a>

## FAppleARKitSystem::SessionDidUpdateAnchors_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 128 · prototype

```
void FAppleARKitSystem::SessionDidUpdateAnchors_Internal(TSharedRef<FAppleARKitAnchorData> AnchorData)
```

[Разбор связанной реализации](symbols-0591.md#sym-590261)

<a id="sym-590369"></a>

## FAppleARKitSystem::SessionDidRemoveAnchors_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 129 · prototype

```
void FAppleARKitSystem::SessionDidRemoveAnchors_Internal(FGuid AnchorGuid)
```

[Разбор связанной реализации](symbols-0591.md#sym-590262)

<a id="sym-590370"></a>

## FAppleARKitSystem::SessionDidUpdateFrame_Internal

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 131 · prototype

```
void FAppleARKitSystem::SessionDidUpdateFrame_Internal(TSharedRef<FAppleARKitFrame,ESPMode::ThreadSafe> Frame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590263)

<a id="sym-590371"></a>

## FAppleARKitSystem::ClearTrackedGeometries

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 133 · prototype

```
void FAppleARKitSystem::ClearTrackedGeometries()
```

[Разбор связанной реализации](symbols-0591.md#sym-590238)

Комментарий исходника

```
Removes all tracked geometries, marking them as not tracked and sending the delegate event
```

<a id="sym-590372"></a>

## FAppleARKitSystem::SetDeviceOrientationAndDerivedTracking

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 141 · prototype

```
void FAppleARKitSystem::SetDeviceOrientationAndDerivedTracking(EDeviceScreenOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0591.md#sym-590237)

<a id="sym-590373"></a>

## FAppleARKitSystem::CheckForFaceARSupport

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 144 · prototype

```
void FAppleARKitSystem::CheckForFaceARSupport(UARSessionConfig * InSessionConfig)
```

[Разбор связанной реализации](symbols-0591.md#sym-590179)

Комментарий исходника

```
Creates or clears the face ar support object if face ar has been requested
```

<a id="sym-590374"></a>

## FAppleARKitSystem::CheckForPoseTrackingARLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 147 · prototype

```
void FAppleARKitSystem::CheckForPoseTrackingARLiveLink(UARSessionConfig * InSessionConfig)
```

[Разбор связанной реализации](symbols-0591.md#sym-590180)

Комментарий исходника

```
Creates or clears the pose tracking ar support object if face ar has been requested
```

<a id="sym-590375"></a>

## FAppleARKitSystem::UpdateARKitPerfStats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 150 · prototype

```
void FAppleARKitSystem::UpdateARKitPerfStats()
```

[Разбор связанной реализации](symbols-0591.md#sym-590267)

Комментарий исходника

```
Updates the ARKit perf counters
```

<a id="sym-590376"></a>

## FAppleARKitSystem::SetupCameraTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 153 · prototype

```
void FAppleARKitSystem::SetupCameraTextures()
```

[Разбор связанной реализации](symbols-0591.md#sym-590239)

Комментарий исходника

```
Inits the textures and sets the texture on the overlay
```

<a id="sym-590377"></a>

## FAppleARKitSystem::TryCreateTrackedGeometry

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 155 · prototype

```
UARTrackedGeometry * FAppleARKitSystem::TryCreateTrackedGeometry(TSharedRef<FAppleARKitAnchorData> AnchorData)
```

[Разбор связанной реализации](symbols-0591.md#sym-590240)

<a id="sym-590378"></a>

## FAppleARKitSystem::OnSpawnARActor

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 157 · prototype

```
void FAppleARKitSystem::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

[Разбор связанной реализации](symbols-0591.md#sym-590241)

<a id="sym-590379"></a>

## FAppleARKitSystem::GetSessionGuid

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 159 · prototype

```
FGuid FAppleARKitSystem::GetSessionGuid() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590277)

<a id="sym-590380"></a>

## AppleARKitSupport::CreateAppleARKitSystem

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitSystem.h, строка 236 · prototype

```
TSharedPtr<class FAppleARKitSystem,ESPMode::ThreadSafe> AppleARKitSupport::CreateAppleARKitSystem()
```

[Разбор связанной реализации](symbols-0591.md#sym-590278)

<a id="sym-590381"></a>

## InRenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 33 · function

```
bool InRenderThread()
```

AST · строки 33–41

```
35 Если (GIsThreadedRendering)
37   Возвращает IsInActualRenderingThread()
40 Возвращает false
```

<a id="sym-590382"></a>

## FAppleImageFilter::FAppleImageFilter

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 47 · function

```
FAppleImageFilter::FAppleImageFilter(id<MTLDevice> MetalDevice)
```

AST с фрагментами · строки 47–51

```
49 Вызывает check(MetalDevice)
50 Операция — CommandQueue
```

<a id="sym-590383"></a>

## FAppleImageFilter::~FAppleImageFilter

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 53 · function

```
FAppleImageFilter::~FAppleImageFilter()
```

AST с фрагментами · строки 53–66

```
55 Если (CommandQueue)
57   Фрагмент с неоднозначным синтаксисом — [CommandQueue release]
57   Операция — ;
58   Записывает в CommandQueue значение nullptr
61 Если (GaussianBlur)
63   Фрагмент с неоднозначным синтаксисом — [GaussianBlur release]
63   Операция — ;
64   Записывает в GaussianBlur значение nullptr
```

<a id="sym-590384"></a>

## FAppleImageFilter::GetScaledImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 68 · function

```
CIImage * FAppleImageFilter::GetScaledImage(CIImage * InImage,float SizeScale)
```

AST с фрагментами · строки 68–83

```
70 Вызывает SCOPE_CYCLE_COUNTER(STAT_ScaleImage)
72 Если (!InImage || SizeScale == 1.f)
74   Возвращает InImage
77 Объявляет — const auto AspectRatio = 1.f;
78 Объявляет — CIFilter* ScaleFilter = [CIFilter filterWithName: @"CILanczosScaleTransform"];
79 Фрагмент с неоднозначным синтаксисом — [ScaleFilter setValue: InImage forKey: kCIInputImageKey]; [ScaleFilter setValue: @(SizeScale) forKey: kCIInputScaleKey]; [ScaleFilter setValue: @(AspectRatio) forKey: kCIInputAspectRatioKey]
81 Операция — ;
82 Возвращает ScaleFilter.outputImage
```

<a id="sym-590385"></a>

## FAppleImageFilter::ApplyGaussianBlur

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 85 · function

```
id<MTLTexture> FAppleImageFilter::ApplyGaussianBlur(id<MTLTexture> InTexture,float Sigma,bool bWaitUntilCompleted)
```

AST с фрагментами · строки 85–119

```
87 Вызывает SCOPE_CYCLE_COUNTER(STAT_BlurImage)
89 Если (!InTexture)
91   Возвращает nullptr
94 Если (GaussianBlur && GaussianBlur.sigma != Sigma)
96   Фрагмент с неоднозначным синтаксисом — [GaussianBlur release]
96   Операция — ;
97   Записывает в GaussianBlur значение nullptr
100 Если (!GaussianBlur)
102   Обновляет GaussianBlur операцией = [[MPSImageGaussianBlur alloc] initWithDevice: с CommandQueue.device
102   Операция — sigma: Sigma];
105 Если (!GaussianBlur)
107   Возвращает nullptr
110 Объявляет — auto ProcessedTexture = InTexture;
111 Объявляет — id<MTLCommandBuffer> CommandBuffer = [CommandQueue commandBuffer]; [GaussianBlur encodeToCommandBuffer: CommandBuffer inPlaceTexture: &ProcessedTexture fallbackCopyAllocator: nil]; [CommandBuffer commit]; if (bWaitUntilCompleted) { [CommandBuffer waitUntilCompleted]; }
118 Возвращает ProcessedTexture
```

<a id="sym-590386"></a>

## FARKitTextureResource::FARKitTextureResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 130 · function

```
FARKitTextureResource::FARKitTextureResource(UTexture * InOwner)
```

AST · строки 130–134

```
131 Инициализирует — : Owner(InOwner)
133 Записывает в bSRGB значение InOwner->SRGB
```

<a id="sym-590387"></a>

## FARKitTextureResource::~FARKitTextureResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 136 · function

```
FARKitTextureResource::~FARKitTextureResource()
```

AST · строки 136–147

```
138 Ветка препроцессора — #if PLATFORM_APPLE
139   Если (ImageContext)
141     Вызывает CFRelease(ImageContext)
142     Записывает в ImageContext значение nullptr
145   Записывает в ImageFilter значение nullptr
```

<a id="sym-590388"></a>

## FARKitTextureResource::GetSizeX

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 150 · function

```
uint32 FARKitTextureResource::GetSizeX() const
```

AST · строки 150–150

```
150 Возвращает Size.X
```

<a id="sym-590389"></a>

## FARKitTextureResource::GetSizeY

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 153 · function

```
uint32 FARKitTextureResource::GetSizeY() const
```

AST · строки 153–153

```
153 Возвращает Size.Y
```

<a id="sym-590390"></a>

## FARKitTextureResource::InitRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 155 · function

```
void FARKitTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 155–170

```
157 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
158 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
161 Записывает в Size.X значение Size.Y = 1
163 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FARKitTextureResource"), Size, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource);
167 Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
169 Вызывает OnTextureUpdated(RHICmdList)
```

<a id="sym-590391"></a>

## FARKitTextureResource::ReleaseRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 172 · function

```
void FARKitTextureResource::ReleaseRHI()
```

AST · строки 172–176

```
174 Вызывает RHIClearTextureReference(Owner->TextureReference.TextureReferenceRHI)
175 Вызывает FTextureResource::ReleaseRHI()
```

<a id="sym-590392"></a>

## FARKitTextureResource::UpdateCameraImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 179 · function

```
void FARKitTextureResource::UpdateCameraImage(CVPixelBufferRef CameraImage,EPixelFormat PixelFormat,const CFStringRef ColorSpace,FImageBlurParams BlurParams)
```

AST · строки 179–192

```
181 Если (!CameraImage)
183   Завершает вызов без значения
185 Вызывает CFRetain(CameraImage)
186 Вызывает ENQUEUE_RENDER_COMMAND(UpdateCameraImage) ([this, CameraImage, PixelFormat, ColorSpace, BlurParams](FRHICommandListImmediate& RHICmdList) { UpdateCameraImage_RenderThread(RHICmdList, CameraImage, PixelFormat, ColorSpace, BlurParams); CFRelease(CameraImage); })
```

<a id="sym-590393"></a>

## FARKitTextureResource::UpdateCameraImage::__anon8a9ad0a30102

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 188 · function

```
FARKitTextureResource::UpdateCameraImage::__anon8a9ad0a30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — [this, CameraImage, PixelFormat, ColorSpace, BlurParams]
189 Вызывает UpdateCameraImage_RenderThread(RHICmdList, CameraImage, PixelFormat, ColorSpace, BlurParams)
190 Вызывает CFRelease(CameraImage)
```

<a id="sym-590394"></a>

## FARKitTextureResource::UpdateMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 194 · function

```
void FARKitTextureResource::UpdateMetalTexture(id<MTLTexture> MetalTexture,EPixelFormat PixelFormat,const CFStringRef ColorSpace)
```

AST · строки 194–208

```
196 Если (!MetalTexture)
198   Завершает вызов без значения
201 Вызывает CFRetain(MetalTexture)
202 Вызывает ENQUEUE_RENDER_COMMAND(UpdateMetalTextureResource) ([this, MetalTexture, PixelFormat, ColorSpace](FRHICommandListImmediate& RHICmdList) { UpdateMetalTexture_RenderThread(RHICmdList, MetalTexture, PixelFormat, ColorSpace); CFRelease(MetalTexture); })
```

<a id="sym-590395"></a>

## FARKitTextureResource::UpdateMetalTexture::__anon8a9ad0a30202

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 204 · function

```
FARKitTextureResource::UpdateMetalTexture::__anon8a9ad0a30202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 204–207

```
203 Захват лямбды — [this, MetalTexture, PixelFormat, ColorSpace]
205 Вызывает UpdateMetalTexture_RenderThread(RHICmdList, MetalTexture, PixelFormat, ColorSpace)
206 Вызывает CFRelease(MetalTexture)
```

<a id="sym-590396"></a>

## FARKitTextureResource::ConditionalRecreateTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 211 · function

```
void FARKitTextureResource::ConditionalRecreateTexture(FRHICommandListImmediate & RHICmdList,uint32 Width,uint32 Height,EPixelFormat PixelFormat)
```

AST · строки 211–229

```
213 Если (Size.X != Width || Size.Y != Height)
215   Записывает в Size.X значение Width
216   Записывает в Size.Y значение Height
219   Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, nullptr)
220   Вызывает TextureRHI.SafeRelease()
223   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FARKitTextureResource"), Size, PixelFormat) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV);
227   Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-590397"></a>

## FARKitTextureResource::UpdateCameraImage_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 231 · function

```
void FARKitTextureResource::UpdateCameraImage_RenderThread(FRHICommandListImmediate & RHICmdList,CVPixelBufferRef CameraImage,EPixelFormat PixelFormat,const CFStringRef ColorSpace,FImageBlurParams BlurParams)
```

AST с фрагментами · строки 231–287

```
233 Операция — SCOPED_AUTORELEASE_POOL
234 Объявляет — CGColorSpaceRef ColorSpaceRef = CGColorSpaceCreateWithName(ColorSpace);
235 Объявляет — CIImage* Image = [[CIImage alloc] initWithCVPixelBuffer: CameraImage];
238 Объявляет — static const TMap<EDeviceScreenOrientation, CGImagePropertyOrientation> OrientationMapping = { { EDeviceScreenOrientation::Portrait, kCGImagePropertyOrientationRightMirrored }, { EDeviceScreenOrientation::LandscapeLeft, kCGImagePropertyOrientationUpMirrored }, { EDeviceScreenOrientation::PortraitUpsideDown, kCGImagePropertyOrientationLeftMirrored }, { EDeviceScreenOrientation::LandscapeRight, kCGImagePropertyOrientationDownMirrored }, };
246 Объявляет — auto ImageOrientation = kCGImagePropertyOrientationUp;
247 Если (auto Record = OrientationMapping.Find(FPlatformMisc::GetDeviceOrientation()))
249   Записывает в ImageOrientation значение *Record
252 Объявляет — CIImage* RotatedImage = [Image imageByApplyingOrientation: ImageOrientation];
254 Если (BlurParams.GaussianBlurSigma > 0.f)
256   Записывает в RotatedImage значение FAppleImageFilter::GetScaledImage(RotatedImage, BlurParams.ImageSizeScale)
260 Объявляет — CGRect ImageExtent = RotatedImage.extent;
263 Вызывает ConditionalRecreateTexture(RHICmdList, ImageExtent.size.width, ImageExtent.size.height, PixelFormat)
266 Объявляет — id<MTLTexture> UnderlyingMetalTexture = (id<MTLTexture>)TextureRHI->GetNativeResource();
268 Фрагмент с неоднозначным синтаксисом — [GetImageContext()
268 Операция — render: RotatedImage toMTLTexture: UnderlyingMetalTexture commandBuffer: nil bounds: ImageExtent colorSpace: ColorSpaceRef];
271 Фрагмент с неоднозначным синтаксисом — [Image release]
271 Операция — ;
272 Вызывает CGColorSpaceRelease(ColorSpaceRef)
274 Если (BlurParams.GaussianBlurSigma > 0.f)
276   Если (!ImageFilter)
278     Объявляет — id<MTLDevice> MetalDevice = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
279     Записывает в ImageFilter значение MakeShared<FAppleImageFilter, ESPMode::ThreadSafe>(MetalDevice)
282   Объявляет — auto ProcessedTexture = ImageFilter->ApplyGaussianBlur(UnderlyingMetalTexture, BlurParams.GaussianBlurSigma, false /* bWaitUntilCompleted */);
283   Вызывает ensure(ProcessedTexture == UnderlyingMetalTexture)
286 Вызывает OnTextureUpdated(RHICmdList)
```

<a id="sym-590398"></a>

## FARKitTextureResource::UpdateMetalTexture_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 289 · function

```
void FARKitTextureResource::UpdateMetalTexture_RenderThread(FRHICommandListImmediate & RHICmdList,id<MTLTexture> MetalTexture,EPixelFormat PixelFormat,const CFStringRef ColorSpace)
```

AST с фрагментами · строки 289–336

```
291 Операция — SCOPED_AUTORELEASE_POOL
293 Объявляет — CGColorSpaceRef ColorSpaceRef = CGColorSpaceCreateWithName(ColorSpace);
294 Объявляет — CIImage* Image = [[CIImage alloc] initWithMTLTexture: MetalTexture options: nil];
297 Объявляет — static const TMap<EDeviceScreenOrientation, CGImagePropertyOrientation> OrientationMapping = { { EDeviceScreenOrientation::Portrait, kCGImagePropertyOrientationLeft }, { EDeviceScreenOrientation::LandscapeLeft, kCGImagePropertyOrientationDown }, { EDeviceScreenOrientation::PortraitUpsideDown, kCGImagePropertyOrientationRight }, { EDeviceScreenOrientation::LandscapeRight, kCGImagePropertyOrientationUp }, };
305 Объявляет — auto ImageOrientation = kCGImagePropertyOrientationUp;
306 Если (auto Record = OrientationMapping.Find(FPlatformMisc::GetDeviceOrientation()))
308   Записывает в ImageOrientation значение *Record
311 Объявляет — CIImage* RotatedImage = [Image imageByApplyingOrientation: ImageOrientation];
314 Объявляет — CGRect ImageExtent = RotatedImage.extent;
316 Объявляет — FIntPoint DesiredSize(ImageExtent.size.width, ImageExtent.size.height);
318 Если (!TextureRHI || DesiredSize != Size)
320   Вызывает ConditionalRecreateTexture(RHICmdList, DesiredSize.X, DesiredSize.Y, PixelFormat)
323 Если (TextureRHI)
326   Объявляет — id<MTLTexture> UnderlyingMetalTexture = (id<MTLTexture>)TextureRHI->GetNativeResource();
328   Фрагмент с неоднозначным синтаксисом — [GetImageContext()
328   Операция — render: RotatedImage toMTLTexture: UnderlyingMetalTexture commandBuffer: nil bounds: ImageExtent colorSpace: ColorSpaceRef];
332 Фрагмент с неоднозначным синтаксисом — [Image release]
332 Операция — ;
333 Вызывает CGColorSpaceRelease(ColorSpaceRef)
335 Вызывает OnTextureUpdated(RHICmdList)
```

<a id="sym-590399"></a>

## FARKitTextureResource::GetImageContext

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 338 · function

```
CIContext * FARKitTextureResource::GetImageContext()
```

AST с фрагментами · строки 338–346

```
340 Если (!ImageContext)
342   Обновляет ImageContext операцией = [CIContext context]; с CFRetain(ImageContext)
345 Возвращает ImageContext
```

<a id="sym-590400"></a>

## FARKitTextureResource::OnTextureUpdated

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 350 · function

```
void FARKitTextureResource::OnTextureUpdated(FRHICommandListBase & RHICmdList)
```

AST · строки 350–354

```
352 Вызывает RHICmdList.BindDebugLabelName(TextureRHI, *Owner->GetName())
353 Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, TextureRHI)
```

<a id="sym-590401"></a>

## UAppleARKitTextureCameraImage::UAppleARKitTextureCameraImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 370 · function

```
UAppleARKitTextureCameraImage::UAppleARKitTextureCameraImage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 370–375

```
371 Инициализирует — : Super(ObjectInitializer)
373 Записывает в ExternalTextureGuid значение FGuid::NewGuid()
374 Записывает в SRGB значение false
```

<a id="sym-590402"></a>

## UAppleARKitTextureCameraImage::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 377 · function

```
FTextureResource * UAppleARKitTextureCameraImage::CreateResource()
```

AST · строки 377–380

```
379 Возвращает new FARKitTextureResource(this)
```

<a id="sym-590403"></a>

## UAppleARKitTextureCameraImage::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 382 · function

```
void UAppleARKitTextureCameraImage::BeginDestroy()
```

AST · строки 382–392

```
384 Ветка препроцессора — #if PLATFORM_APPLE
385   Если (CameraImage != nullptr)
387     Вызывает CFRelease(CameraImage)
388     Записывает в CameraImage значение nullptr
391 Вызывает Super::BeginDestroy()
```

<a id="sym-590404"></a>

## UAppleARKitTextureCameraImage::UpdateCameraImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 395 · function

```
void UAppleARKitTextureCameraImage::UpdateCameraImage(float InTimestamp,CVPixelBufferRef InCameraImage,EPixelFormat InPixelFormat,const CFStringRef ColorSpace,FImageBlurParams BlurParams)
```

AST · строки 395–424

```
397 Вызывает check(IsInGameThread())
399 Если (CameraImage)
401   Вызывает CFRelease(CameraImage)
402   Записывает в CameraImage значение nullptr
405 Записывает в CameraImage значение InCameraImage
406 Если (CameraImage)
408   Вызывает CFRetain(CameraImage)
409   Записывает в Size.X значение CVPixelBufferGetWidth(CameraImage)
410   Записывает в Size.Y значение CVPixelBufferGetHeight(CameraImage)
413 Записывает в Timestamp значение InTimestamp
415 Если (!GetResource())
417   Вызывает UpdateResource()
420 Если (auto MyResource = static_cast<FARKitTextureResource*>(GetResource()))
422   Вызывает MyResource->UpdateCameraImage(CameraImage, InPixelFormat, ColorSpace, BlurParams)
```

<a id="sym-590405"></a>

## UAppleARKitTextureCameraDepth::UAppleARKitTextureCameraDepth

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 427 · function

```
UAppleARKitTextureCameraDepth::UAppleARKitTextureCameraDepth(const FObjectInitializer & ObjectInitializer)
```

AST · строки 427–431

```
428 Инициализирует — : Super(ObjectInitializer)
430 Записывает в ExternalTextureGuid значение FGuid::NewGuid()
```

<a id="sym-590406"></a>

## UAppleARKitTextureCameraDepth::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 433 · function

```
FTextureResource * UAppleARKitTextureCameraDepth::CreateResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 433–437

```
436 Возвращает nullptr
```

<a id="sym-590407"></a>

## UAppleARKitTextureCameraDepth::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 439 · function

```
void UAppleARKitTextureCameraDepth::BeginDestroy()
```

AST · строки 439–449

```
441 Ветка препроцессора — #if PLATFORM_APPLE
442   Если (CameraDepth != nullptr)
444     Вызывает CFRelease(CameraDepth)
445     Записывает в CameraDepth значение nullptr
448 Вызывает Super::BeginDestroy()
```

<a id="sym-590408"></a>

## UAppleARKitTextureCameraDepth::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 453 · function

```
void UAppleARKitTextureCameraDepth::Init(float InTimestamp,AVDepthData * InCameraDepth)
```

Выполняет присваивание Timestamp из InTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–457

```
456 Записывает в Timestamp значение InTimestamp
```

<a id="sym-590409"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::UAppleARKitEnvironmentCaptureProbeTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 461 · function

```
UAppleARKitEnvironmentCaptureProbeTexture::UAppleARKitEnvironmentCaptureProbeTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 461–466

```
462 Инициализирует — : Super(ObjectInitializer)
464 Записывает в ExternalTextureGuid значение FGuid::NewGuid()
465 Записывает в SRGB значение false
```

<a id="sym-590410"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 469 · function

```
void UAppleARKitEnvironmentCaptureProbeTexture::Init(float InTimestamp,id<MTLTexture> InEnvironmentTexture)
```

AST · строки 469–507

```
471 Если (GetResource() == nullptr)
473   Вызывает UpdateResource()
478 Если (MetalTexture == InEnvironmentTexture)
480   Завершает вызов без значения
484 Если (MetalTexture != nullptr)
486   Вызывает CFRelease(MetalTexture)
487   Записывает в MetalTexture значение nullptr
490 Если (InEnvironmentTexture != nullptr)
492   Записывает в Timestamp значение InTimestamp
493   Записывает в MetalTexture значение InEnvironmentTexture
494   Вызывает CFRetain(MetalTexture)
495   Записывает в Size.X значение MetalTexture.width
496   Записывает в Size.Y значение MetalTexture.height
499 Если (GetResource() != nullptr)
501   Вызывает ENQUEUE_RENDER_COMMAND(UpdateEnvironmentCapture)( [InResource = GetResource()](FRHICommandListImmediate& RHICmdList) { InResource->InitRHI(RHICmdList); })
```

<a id="sym-590411"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::Init::__anon8a9ad0a30302

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 503 · function

```
UAppleARKitEnvironmentCaptureProbeTexture::Init::__anon8a9ad0a30302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 503–505

```
502 Захват лямбды — [InResource = GetResource()]
504 Вызывает InResource->InitRHI(RHICmdList)
```

<a id="sym-590412"></a>

## FARMetalResource::FARMetalResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 513 · function

```
FARMetalResource::FARMetalResource(UAppleARKitEnvironmentCaptureProbeTexture * InOwner)
```

AST · строки 513–518

```
514 Инициализирует — : Owner(InOwner)
516 Записывает в bGreyScaleFormat значение false
517 Записывает в bSRGB значение InOwner->SRGB
```

<a id="sym-590413"></a>

## FARMetalResource::~FARMetalResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 520 · function

```
FARMetalResource::~FARMetalResource()
```

AST · строки 520–527

```
522 Если (ImageContext)
524   Вызывает CFRelease(ImageContext)
525   Записывает в ImageContext значение nullptr
```

<a id="sym-590414"></a>

## FARMetalResource::InitRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 532 · function

```
void FARMetalResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 532–579

```
534 Объявляет — const FString TextureName = Owner->GetName();
536 Объявляет — id<MTLTexture> MetalTexture = Owner->GetMetalTexture();
537 Если (MetalTexture != nullptr)
539   Записывает в Size.X значение Size.Y = Owner->Size.X
541   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::CreateCube(*TextureName, Size.X, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::SRGB);
545   Записывает в EnvCubemapTextureRHIRef значение RHICmdList.CreateTexture(Desc)
556   Вызывает CopyCubeFace(MetalTexture, EnvCubemapTextureRHIRef, kCGImagePropertyOrientationDownMirrored, 0, 2)
557   Вызывает CopyCubeFace(MetalTexture, EnvCubemapTextureRHIRef, kCGImagePropertyOrientationUpMirrored, 1, 3)
558   Вызывает CopyCubeFace(MetalTexture, EnvCubemapTextureRHIRef, kCGImagePropertyOrientationLeftMirrored, 2, 4)
559   Вызывает CopyCubeFace(MetalTexture, EnvCubemapTextureRHIRef, kCGImagePropertyOrientationLeftMirrored, 3, 5)
560   Вызывает CopyCubeFace(MetalTexture, EnvCubemapTextureRHIRef, kCGImagePropertyOrientationLeftMirrored, 4, 1)
561   Вызывает CopyCubeFace(MetalTexture, EnvCubemapTextureRHIRef, kCGImagePropertyOrientationRightMirrored, 5, 0)
563 Иначе
565   Записывает в Size.X значение Size.Y = 1
567   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::CreateCube(*TextureName, Size.X, PF_B8G8R8A8);
570   Записывает в EnvCubemapTextureRHIRef значение RHICmdList.CreateTexture(Desc)
574 Записывает в TextureRHI значение EnvCubemapTextureRHIRef
575 Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, TextureRHI)
577 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
578 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
```

<a id="sym-590415"></a>

## FARMetalResource::CopyCubeFace

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 581 · function

```
void FARMetalResource::CopyCubeFace(id<MTLTexture> MetalTexture,FTextureRHIRef Cubemap,uint32 Rotation,int32 MetalCubeIndex,int32 OurCubeIndex)
```

AST с фрагментами · строки 581–612

```
584 Объявляет — id<MTLTexture> CubeFaceMetalTexture = [MetalTexture newTextureViewWithPixelFormat: MTLPixelFormatBGRA8Unorm textureType: MTLTextureType2D levels: NSMakeRange(0, 1)
584 Операция — slices: NSMakeRange(MetalCubeIndex, 1)];
585 Объявляет — CIImage* CubefaceImage = [[CIImage alloc] initWithMTLTexture: CubeFaceMetalTexture options: nil];
586 Объявляет — CIImage* RotatedCubefaceImage = [CubefaceImage imageByApplyingOrientation: Rotation]; CIImage* ImageTransform = nullptr;
588 Если (Rotation != kCGImagePropertyOrientationUp)
590   Записывает в ImageTransform значение RotatedCubefaceImage
592 Иначе
595   Записывает в ImageTransform значение CubefaceImage
599 Объявляет — id<MTLTexture> UnderlyingMetalTexture = (id<MTLTexture>)Cubemap->GetNativeResource();
600 Объявляет — id<MTLTexture> OurCubeFaceMetalTexture = [UnderlyingMetalTexture newTextureViewWithPixelFormat: MTLPixelFormatBGRA8Unorm textureType: MTLTextureType2D levels: NSMakeRange(0, 1)
600 Операция — slices: NSMakeRange(OurCubeIndex, 1)];
602 Если (!ImageContext)
604   Обновляет ImageContext операцией = [CIContext context]; с CFRetain(ImageContext)
607 Фрагмент с неоднозначным синтаксисом — [ImageContext render: RotatedCubefaceImage toMTLTexture: OurCubeFaceMetalTexture commandBuffer: nil bounds: CubefaceImage.extent colorSpace: CubefaceImage.colorSpace]; [CubefaceImage release]; [CubeFaceMetalTexture release]; [OurCubeFaceMetalTexture release]
611 Операция — ;
```

<a id="sym-590416"></a>

## FARMetalResource::ReleaseRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 614 · function

```
void FARMetalResource::ReleaseRHI()
```

AST · строки 614–620

```
616 Вызывает RHIClearTextureReference(Owner->TextureReference.TextureReferenceRHI)
617 Вызывает EnvCubemapTextureRHIRef.SafeRelease()
618 Вызывает FTextureResource::ReleaseRHI()
619 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(Owner->ExternalTextureGuid)
```

<a id="sym-590417"></a>

## FARMetalResource::GetSizeX

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 623 · function

```
uint32 FARMetalResource::GetSizeX() const
```

AST · строки 623–626

```
625 Возвращает Size.X
```

<a id="sym-590418"></a>

## FARMetalResource::GetSizeY

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 629 · function

```
uint32 FARMetalResource::GetSizeY() const
```

AST · строки 629–632

```
631 Возвращает Size.Y
```

<a id="sym-590419"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 646 · function

```
FTextureResource * UAppleARKitEnvironmentCaptureProbeTexture::CreateResource()
```

AST · строки 646–653

```
648 Ветка препроцессора — #if PLATFORM_APPLE
649   Возвращает new FARMetalResource(this)
650   Ветка препроцессора — #else
651     Возвращает nullptr
```

<a id="sym-590420"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 655 · function

```
void UAppleARKitEnvironmentCaptureProbeTexture::BeginDestroy()
```

AST · строки 655–665

```
657 Ветка препроцессора — #if PLATFORM_APPLE
658   Если (MetalTexture != nullptr)
660     Вызывает CFRelease(MetalTexture)
661     Записывает в MetalTexture значение nullptr
664 Вызывает Super::BeginDestroy()
```

<a id="sym-590421"></a>

## UAppleARKitOcclusionTexture::UAppleARKitOcclusionTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 667 · function

```
UAppleARKitOcclusionTexture::UAppleARKitOcclusionTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 667–671

```
668 Инициализирует — : Super(ObjectInitializer)
670 Записывает в SRGB значение false
```

<a id="sym-590422"></a>

## UAppleARKitOcclusionTexture::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 673 · function

```
void UAppleARKitOcclusionTexture::BeginDestroy()
```

AST · строки 673–684

```
675 Ветка препроцессора — #if PLATFORM_APPLE
676   Если (MetalTexture)
678     Вызывает CFRelease(MetalTexture)
679     Записывает в MetalTexture значение nullptr
683 Вызывает Super::BeginDestroy()
```

<a id="sym-590423"></a>

## UAppleARKitOcclusionTexture::SetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 687 · function

```
void UAppleARKitOcclusionTexture::SetMetalTexture(float InTimestamp,id<MTLTexture> InMetalTexture,EPixelFormat PixelFormat,const CFStringRef ColorSpace)
```

AST · строки 687–720

```
690 Объявляет — FScopeLock ScopeLock(&MetalTextureLock);
691 Записывает в Timestamp значение InTimestamp
693 Если (MetalTexture != InMetalTexture)
695   Если (MetalTexture)
697     Вызывает CFRelease(MetalTexture)
698     Записывает в MetalTexture значение nullptr
701   Записывает в MetalTexture значение InMetalTexture
703   Если (MetalTexture)
705     Вызывает CFRetain(MetalTexture)
706     Записывает в Size значение FVector2f(MetalTexture.width, MetalTexture.height)
711 Если (GetResource() == nullptr)
713   Вызывает UpdateResource()
716 Если (auto MyResource = static_cast<FARKitTextureResource*>(GetResource()))
718   Вызывает MyResource->UpdateMetalTexture(InMetalTexture, PixelFormat, ColorSpace)
```

<a id="sym-590424"></a>

## UAppleARKitOcclusionTexture::GetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 722 · function

```
id<MTLTexture> UAppleARKitOcclusionTexture::GetMetalTexture() const
```

AST · строки 722–726

```
724 Объявляет — FScopeLock ScopeLock(&MetalTextureLock);
725 Возвращает MetalTexture
```

<a id="sym-590425"></a>

## UAppleARKitOcclusionTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 728 · function

```
FTextureResource * UAppleARKitOcclusionTexture::CreateResource()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_APPLE
```

AST · строки 728–731

```
730 Возвращает new FARKitTextureResource(this)
```

<a id="sym-590426"></a>

## UAppleARKitOcclusionTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 735 · function

```
FTextureResource * UAppleARKitOcclusionTexture::CreateResource()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_APPLE → #else // PLATFORM_APPLE
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 735–738

```
737 Возвращает nullptr
```

<a id="sym-590427"></a>

## FComputeShaderYCbCrToRGB::DECLARE_GLOBAL_SHADER

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 746 · prototype

```
FComputeShaderYCbCrToRGB::DECLARE_GLOBAL_SHADER(FComputeShaderYCbCrToRGB)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-590428"></a>

## FComputeShaderYCbCrToRGB::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 747 · prototype

```
FComputeShaderYCbCrToRGB::SHADER_USE_PARAMETER_STRUCT(FComputeShaderYCbCrToRGB,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-590429"></a>

## FComputeShaderYCbCrToRGB::ShouldCompilePermutation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 760 · function

```
bool FComputeShaderYCbCrToRGB::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 760–763

```
762 Возвращает true
```

<a id="sym-590430"></a>

## FComputeShaderYCbCrToRGB::ModifyCompilationEnvironment

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 765 · function

```
void FComputeShaderYCbCrToRGB::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 765–770

```
767 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
769 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE"), FComputeShaderUtils::kGolden2DGroupSize)
```

<a id="sym-590431"></a>

## FARKitCameraVideoResource::FARKitCameraVideoResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 778 · function

```
FARKitCameraVideoResource::FARKitCameraVideoResource(UAppleARKitCameraVideoTexture * InOwner)
```

AST · строки 778–782

```
779 Инициализирует — : Owner(InOwner)
781 Записывает в bSRGB значение InOwner->SRGB
```

<a id="sym-590432"></a>

## FARKitCameraVideoResource::~FARKitCameraVideoResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 784 · function

```
FARKitCameraVideoResource::~FARKitCameraVideoResource()
```

AST · строки 784–786

```
785 Пустое тело функции.
```

<a id="sym-590433"></a>

## FARKitCameraVideoResource::InitRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 788 · function

```
void FARKitCameraVideoResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 788–805

```
790 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
791 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
794 Записывает в Size.X значение Size.Y = 1
796 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DecodedTextureRef"), Size, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource);
800 Объявляет — FScopeLock ScopeLock(&DecodedTextureLock);
801 Записывает в DecodedTextureRef значение RHICmdList.CreateTexture(Desc)
804 Вызывает UpdateTextureRHI(RHICmdList)
```

<a id="sym-590434"></a>

## FARKitCameraVideoResource::ReleaseRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 807 · function

```
void FARKitCameraVideoResource::ReleaseRHI()
```

AST · строки 807–812

```
809 Вызывает RHIClearTextureReference(Owner->TextureReference.TextureReferenceRHI)
810 Вызывает DecodedTextureRef.SafeRelease()
811 Вызывает FTextureResource::ReleaseRHI()
```

<a id="sym-590435"></a>

## FARKitCameraVideoResource::GetSizeX

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 815 · function

```
uint32 FARKitCameraVideoResource::GetSizeX() const
```

AST · строки 815–818

```
817 Возвращает Size.X
```

<a id="sym-590436"></a>

## FARKitCameraVideoResource::GetSizeY

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 821 · function

```
uint32 FARKitCameraVideoResource::GetSizeY() const
```

AST · строки 821–824

```
823 Возвращает Size.Y
```

<a id="sym-590437"></a>

## FARKitCameraVideoResource::UpdateTextureRHI

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 826 · function

```
void FARKitCameraVideoResource::UpdateTextureRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 826–831

```
828 Записывает в TextureRHI значение DecodedTextureRef
829 Вызывает RHICmdList.BindDebugLabelName(TextureRHI, *Owner->GetName())
830 Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, TextureRHI)
```

<a id="sym-590438"></a>

## FARKitCameraVideoResource::UpdateVideoTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 834 · function

```
void FARKitCameraVideoResource::UpdateVideoTexture(FRHICommandListImmediate & RHICmdList,CVMetalTextureRef CapturedYImage,FIntPoint CapturedYImageSize,CVMetalTextureRef CapturedCbCrImage,FIntPoint CapturedCbCrImageSize,EDeviceScreenOrientation DeviceOrientation)
```

AST · строки 834–949

```
838 Если (!InRenderThread())
840   Вызывает CFRelease(CapturedYImage)
841   Записывает в CapturedYImage значение nullptr
842   Вызывает CFRelease(CapturedCbCrImage)
843   Записывает в CapturedCbCrImage значение nullptr
844   Завершает вызов без значения
848 Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
850 Записывает в VideoTextureY значение MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, CapturedYImage)
851 Вызывает CFRelease(CapturedYImage)
853 Записывает в VideoTextureCbCr значение MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, CapturedCbCrImage)
854 Вызывает CFRelease(CapturedCbCrImage)
857 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(ARKitPassthroughCameraExternalTextureYGuid)
858 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(ARKitPassthroughCameraExternalTextureCbCrGuid)
860 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap);
861 Объявляет — FSamplerStateRHIRef SamplerStateRHI = RHICreateSamplerState(SamplerStateInitializer);
863 Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(ARKitPassthroughCameraExternalTextureYGuid, VideoTextureY, SamplerStateRHI)
864 Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(ARKitPassthroughCameraExternalTextureCbCrGuid, VideoTextureCbCr, SamplerStateRHI)
867 Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
869 Записывает в CapturedYImage значение nullptr
870 Записывает в CapturedCbCrImage значение nullptr
873 Объявляет — auto OutputSize = CapturedYImageSize;
874 Если (DeviceOrientation == EDeviceScreenOrientation::Portrait || DeviceOrientation == EDeviceScreenOrientation::PortraitUpsideDown)
877   Записывает в OutputSize значение { CapturedYImageSize.Y, CapturedYImageSize.X }
881 Если (!DecodedTextureRef || Size != OutputSize)
883   Записывает в Size значение OutputSize
885   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FARKitCameraVideoResource_DecodedTexture"), Size, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV);
889   Объявляет — FScopeLock ScopeLock(&DecodedTextureLock);
890   Записывает в DecodedTextureRef значение RHICmdList.CreateTexture(Desc)
893   Записывает в DecodedTextureUAV значение nullptr
896 Если (!DecodedTextureUAV)
898   Записывает в DecodedTextureUAV значение RHICmdList.CreateUnorderedAccessView(DecodedTextureRef, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(DecodedTextureRef))
903 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
904 Объявляет — FComputeShaderYCbCrToRGB::FParameters* PassParameters = GraphBuilder.AllocParameters<FComputeShaderYCbCrToRGB::FParameters>();
905 Записывает в PassParameters->OutputTexture значение DecodedTextureUAV
906 Записывает в PassParameters->OutputTextureSize значение FVector2f(Size)
908 Записывает в PassParameters->InputTextureY значение VideoTextureY
909 Записывает в PassParameters->InputTextureYSize значение FVector2f(CapturedYImageSize)
912 Объявляет — static const TMap<EDeviceScreenOrientation, int> DeviceOrientationIds = { { EDeviceScreenOrientation::Portrait , 0 }, { EDeviceScreenOrientation::PortraitUpsideDown , 1 }, { EDeviceScreenOrientation::LandscapeLeft , 2 }, { EDeviceScreenOrientation::LandscapeRight , 3 }, };
920 Если (auto Record = DeviceOrientationIds.Find(DeviceOrientation))
922   Записывает в PassParameters->DeviceOrientation значение *Record
924 Иначе
926   Записывает в PassParameters->DeviceOrientation значение 3
929 Записывает в PassParameters->InputTextureCbCr значение VideoTextureCbCr
930 Записывает в PassParameters->InputTextureCbCrSize значение FVector2f(CapturedCbCrImageSize)
932 Объявляет — TShaderMapRef<FComputeShaderYCbCrToRGB> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
934 Объявляет — const auto GroupSize = FComputeShaderUtils::kGolden2DGroupSize;
935 Вызывает check(GroupSize * GroupSize <= GetMaxWorkGroupInvocations())
937 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ARKit Video Texture Conversion"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(Size, GroupSize) )
945 Вызывает GraphBuilder.Execute()
948 Вызывает UpdateTextureRHI(RHICmdList)
```

<a id="sym-590439"></a>

## FARKitCameraVideoResource::GetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 951 · function

```
id<MTLTexture> FARKitCameraVideoResource::GetMetalTexture()
```

AST · строки 951–960

```
953 Объявляет — FScopeLock ScopeLock(&DecodedTextureLock);
954 Если (DecodedTextureRef)
956   Возвращает (id<MTLTexture>)DecodedTextureRef->GetNativeResource()
959 Возвращает nullptr
```

<a id="sym-590440"></a>

## UAppleARKitCameraVideoTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 981 · function

```
FTextureResource * UAppleARKitCameraVideoTexture::CreateResource()
```

AST · строки 981–984

```
983 Возвращает new FARKitCameraVideoResource(this)
```

<a id="sym-590441"></a>

## UAppleARKitCameraVideoTexture::UAppleARKitCameraVideoTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 986 · function

```
UAppleARKitCameraVideoTexture::UAppleARKitCameraVideoTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 986–990

```
987 Инициализирует — : Super(ObjectInitializer)
989 Записывает в SRGB значение false
```

<a id="sym-590442"></a>

## UAppleARKitCameraVideoTexture::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 992 · function

```
void UAppleARKitCameraVideoTexture::Init()
```

AST · строки 992–998

```
994 Если (!GetResource())
996   Вызывает UpdateResource()
```

<a id="sym-590443"></a>

## UAppleARKitCameraVideoTexture::UpdateFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 1000 · function

```
void UAppleARKitCameraVideoTexture::UpdateFrame(const FAppleARKitFrame & InFrame)
```

AST с фрагментами · строки 1000–1032

```
1002 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
1003   Если ((InFrame.CapturedYImage && InFrame.CapturedCbCrImage) && (InFrame.CapturedYImageSize.GetMin() > 0) && (InFrame.CapturedCbCrImageSize.GetMin() > 0))
1007     Объявляет — CVMetalTextureRef CapturedYImageCopy = InFrame.CapturedYImage;
1008     Объявляет — CVMetalTextureRef CapturedCbCrImageCopy = InFrame.CapturedCbCrImage;
1009     Вызывает CFRetain(CapturedYImageCopy)
1010     Вызывает CFRetain(CapturedCbCrImageCopy)
1011     Объявляет — const FIntPoint CapturedYImageSize = InFrame.CapturedYImageSize;
1012     Объявляет — const FIntPoint CapturedCbCrImageSize = InFrame.CapturedCbCrImageSize;
1013     Объявляет — const EDeviceScreenOrientation DeviceOrientation = FPlatformMisc::GetDeviceOrientation();
1015     Записывает в Size значение CapturedYImageSize
1017     Вызывает ENQUEUE_RENDER_COMMAND(UpdateVideoTexture)( [this, CapturedYImageCopy, CapturedCbCrImageCopy, CapturedYImageSize, CapturedCbCrImageSize, DeviceOrientation](FRHICommandListImmediate& RHICmdList) { FARKitCameraVideoResource* VideoResource = static_cast<FARKitCameraVideoResource*>(GetResource()); if (VideoResource != nullptr) { VideoResource->UpdateVideoTexture(RHICmdList, CapturedYImageCopy, CapturedYImageSize, CapturedCbCrImageCopy, CapturedCbCrImageSize, DeviceOrientation); } })
1027   Фрагмент с неоднозначным синтаксисом — else
1030 Записывает в Size значение FVector2f::ZeroVector
```

<a id="sym-590444"></a>

## UAppleARKitCameraVideoTexture::UpdateFrame::__anon8a9ad0a30402

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 1019 · function

```
UAppleARKitCameraVideoTexture::UpdateFrame::__anon8a9ad0a30402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1019–1025

```
1018 Захват лямбды — [this, CapturedYImageCopy, CapturedCbCrImageCopy, CapturedYImageSize, CapturedCbCrImageSize, DeviceOrientation]
1020 Объявляет — FARKitCameraVideoResource* VideoResource = static_cast<FARKitCameraVideoResource*>(GetResource());
1021 Если (VideoResource != nullptr)
1023   Вызывает VideoResource->UpdateVideoTexture(RHICmdList, CapturedYImageCopy, CapturedYImageSize, CapturedCbCrImageCopy, CapturedCbCrImageSize, DeviceOrientation)
```

<a id="sym-590445"></a>

## UAppleARKitCameraVideoTexture::GetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTextures.cpp, строка 1035 · function

```
id<MTLTexture> UAppleARKitCameraVideoTexture::GetMetalTexture() const
```

AST · строки 1035–1042

```
1037 Если (auto MyResource = (FARKitCameraVideoResource*)GetResource())
1039   Возвращает MyResource->GetMetalTexture()
1041 Возвращает nullptr
```

<a id="sym-590446"></a>

## UAppleARKitTimecodeProvider::UAppleARKitTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.cpp, строка 7 · function

```
UAppleARKitTimecodeProvider::UAppleARKitTimecodeProvider()
```

AST · строки 7–10

```
8 Инициализирует — : FrameRate(60, 1)
9 Пустое тело функции.
```

<a id="sym-590447"></a>

## UAppleARKitTimecodeProvider::Initialize

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.cpp, строка 12 · function

```
bool UAppleARKitTimecodeProvider::Initialize(class UEngine *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–15

```
14 Возвращает true
```

<a id="sym-590448"></a>

## UAppleARKitTimecodeProvider::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.cpp, строка 17 · function

```
void UAppleARKitTimecodeProvider::Shutdown(class UEngine *)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-590449"></a>

## UAppleARKitTimecodeProvider::GetQualifiedFrameTime

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.cpp, строка 21 · function

```
FQualifiedFrameTime UAppleARKitTimecodeProvider::GetQualifiedFrameTime() const
```

AST · строки 21–26

```
24 Объявляет — FTimecode Timecode = FTimecode(FPlatformTime::Seconds(), FrameRate, true);
25 Возвращает FQualifiedFrameTime(Timecode, FrameRate)
```

<a id="sym-590450"></a>

## UAppleARKitTimecodeProvider::GetSynchronizationState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.cpp, строка 28 · function

```
ETimecodeProviderSynchronizationState UAppleARKitTimecodeProvider::GetSynchronizationState() const
```

AST · строки 28–31

```
30 Возвращает ETimecodeProviderSynchronizationState::Synchronized
```

<a id="sym-590451"></a>

## UAppleARKitTimecodeProvider::UAppleARKitTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.h, строка 19 · prototype

```
UAppleARKitTimecodeProvider::UAppleARKitTimecodeProvider()
```

[Разбор связанной реализации](symbols-0591.md#sym-590446)

<a id="sym-590452"></a>

## UAppleARKitTimecodeProvider::GetQualifiedFrameTime

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.h, строка 22 · prototype

```
FQualifiedFrameTime UAppleARKitTimecodeProvider::GetQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590449)

Комментарий исходника

```
~UTimecodeProvider
```

<a id="sym-590453"></a>

## UAppleARKitTimecodeProvider::GetSynchronizationState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.h, строка 23 · prototype

```
ETimecodeProviderSynchronizationState UAppleARKitTimecodeProvider::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590450)

<a id="sym-590454"></a>

## UAppleARKitTimecodeProvider::Initialize

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.h, строка 24 · prototype

```
bool UAppleARKitTimecodeProvider::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0591.md#sym-590447)

<a id="sym-590455"></a>

## UAppleARKitTimecodeProvider::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTimecodeProvider.h, строка 25 · prototype

```
void UAppleARKitTimecodeProvider::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0591.md#sym-590448)

<a id="sym-590456"></a>

## UAppleARKitEnvironmentCaptureProbe::UAppleARKitEnvironmentCaptureProbe

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTrackable.cpp, строка 10 · function

```
UAppleARKitEnvironmentCaptureProbe::UAppleARKitEnvironmentCaptureProbe()
```

AST · строки 10–19

```
11 Инициализирует — : Super() , ARKitEnvironmentTexture(nullptr)
14 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
15   Записывает в ARKitEnvironmentTexture значение NewObject<UAppleARKitEnvironmentCaptureProbeTexture>()
17   Записывает в EnvironmentCaptureTexture значение ARKitEnvironmentTexture
```

<a id="sym-590457"></a>

## UAppleARKitEnvironmentCaptureProbe::UpdateEnvironmentCapture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTrackable.cpp, строка 22 · function

```
void UAppleARKitEnvironmentCaptureProbe::UpdateEnvironmentCapture(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double InTimestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector InExtent,id<MTLTexture> InMetalTexture)
```

AST · строки 22–28

```
24 Вызывает Super::UpdateEnvironmentCapture(InTrackingSystem, FrameNumber, InTimestamp, InLocalToTrackingTransform, InAlignmentTransform, InExtent)
26 Вызывает check(ARKitEnvironmentTexture != nullptr)
27 Вызывает ARKitEnvironmentTexture->Init(InTimestamp, InMetalTexture)
```

<a id="sym-590458"></a>

## UAppleARKitEnvironmentCaptureProbe::UAppleARKitEnvironmentCaptureProbe

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTrackable.h, строка 24 · prototype

```
UAppleARKitEnvironmentCaptureProbe::UAppleARKitEnvironmentCaptureProbe()
```

[Разбор связанной реализации](symbols-0591.md#sym-590456)

<a id="sym-590459"></a>

## UAppleARKitEnvironmentCaptureProbe::UpdateEnvironmentCapture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitTrackable.h, строка 28 · prototype

```
void UAppleARKitEnvironmentCaptureProbe::UpdateEnvironmentCapture(const TSharedRef<FARSupportInterface,ESPMode::ThreadSafe> & InTrackingSystem,uint32 FrameNumber,double Timestamp,const FTransform & InLocalToTrackingTransform,const FTransform & InAlignmentTransform,FVector InExtent,id<MTLTexture> InMetalTexture)
```

[Разбор связанной реализации](symbols-0591.md#sym-590457)

Комментарий исходника

```
Updates the current capture with the new metal texture. This will trigger a render resource update if the textures have changed
```

<a id="sym-590460"></a>

## FAppleARKitVideoOverlay::FAppleARKitVideoOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 84 · function

```
FAppleARKitVideoOverlay::FAppleARKitVideoOverlay()
```

AST · строки 84–108

```
85 Инициализирует — : MID_CameraOverlay(nullptr)
87 Объявляет — auto MaterialLoader = GetDefault<UARKitCameraOverlayMaterialLoader>();
89 Записывает в MID_CameraOverlay значение UMaterialInstanceDynamic::Create(MaterialLoader->DefaultCameraOverlayMaterial, GetTransientPackage())
90 Вызывает check(MID_CameraOverlay)
92 Записывает в MID_DepthOcclusionOverlay значение UMaterialInstanceDynamic::Create(MaterialLoader->DepthOcclusionOverlayMaterial, GetTransientPackage())
93 Вызывает check(MID_DepthOcclusionOverlay)
95 Записывает в MID_MatteOcclusionOverlay значение UMaterialInstanceDynamic::Create(MaterialLoader->MatteOcclusionOverlayMaterial, GetTransientPackage())
96 Вызывает check(MID_MatteOcclusionOverlay)
98 Записывает в MID_SceneDepthOcclusion значение UMaterialInstanceDynamic::Create(MaterialLoader->SceneDepthOcclusionMaterial, GetTransientPackage())
99 Вызывает check(MID_SceneDepthOcclusion)
101 Записывает в MID_SceneDepthColoration значение UMaterialInstanceDynamic::Create(MaterialLoader->SceneDepthColorationMaterial, GetTransientPackage())
102 Вызывает check(MID_SceneDepthColoration)
104 Вызывает CVarDebugOverlayMode->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* CVar) { UpdateDebugOverlay(); }))
```

<a id="sym-590461"></a>

## FAppleARKitVideoOverlay::FAppleARKitVideoOverlay::__anon3d87f1d80102

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 105 · function

```
FAppleARKitVideoOverlay::FAppleARKitVideoOverlay::__anon3d87f1d80102(IConsoleVariable* CVar)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Вызывает UpdateDebugOverlay()
```

<a id="sym-590462"></a>

## FAppleARKitVideoOverlay::~FAppleARKitVideoOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 110 · function

```
FAppleARKitVideoOverlay::~FAppleARKitVideoOverlay()
```

AST с фрагментами · строки 110–128

```
112 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
113   Если (CommandQueue)
115     Фрагмент с неоднозначным синтаксисом — [CommandQueue release]
115     Операция — ;
116     Записывает в CommandQueue значение nullptr
119   Если (MatteGenerator)
121     Фрагмент с неоднозначным синтаксисом — [MatteGenerator release]
121     Операция — ;
122     Записывает в MatteGenerator значение nullptr
127 Вызывает CVarDebugOverlayMode->SetOnChangedCallback({})
```

<a id="sym-590463"></a>

## TPostProcessMaterialShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 143 · prototype

```
TPostProcessMaterialShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE(TPostProcessMaterialShader,FMaterialShader)
```

[Одноимённые определения макроса](macros.md#macro-1796)

<a id="sym-590464"></a>

## TPostProcessMaterialShader::ShouldCompilePermutation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 145 · function

```
bool TPostProcessMaterialShader::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 145–155

```
147 Если (bIsMobileRenderer)
149   Возвращает Parameters.MaterialParameters.MaterialDomain == MD_PostProcess && IsMobilePlatform(Parameters.Platform)
151 Иначе
153   Возвращает Parameters.MaterialParameters.MaterialDomain == MD_PostProcess && !IsMobilePlatform(Parameters.Platform)
```

<a id="sym-590465"></a>

## TPostProcessMaterialShader::ModifyCompilationEnvironment

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 157 · function

```
void TPostProcessMaterialShader::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 157–166

```
159 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
160 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_MATERIAL"), 1)
161 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_MATERIAL_BEFORE_TONEMAP"), (Parameters.MaterialParameters.BlendableLocation != BL_SceneColorAfterTonemapping) ? 1 : 0)
162 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_PASSTHROUGH"), 1)
164 Объявляет — const bool bMobileForceDepthRead = MobileUsesFullDepthPrepass(Parameters.Platform);
165 Вызывает OutEnvironment.SetDefine(TEXT("FORCE_DEPTH_TEXTURE_READS"), bMobileForceDepthRead ? 1u : 0u)
```

<a id="sym-590466"></a>

## TARKitCameraOverlayVS::DECLARE_SHADER_TYPE

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 175 · prototype

```
TARKitCameraOverlayVS::DECLARE_SHADER_TYPE(TARKitCameraOverlayVS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-590467"></a>

## TARKitCameraOverlayVS::ModifyCompilationEnvironment

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 177 · function

```
void TARKitCameraOverlayVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 177–184

```
179 Вызывает TPostProcessMaterialShader<bIsMobileRenderer>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
180 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_PASSTHROUGH"), 1)
182 Объявляет — const bool bMobileForceDepthRead = MobileUsesFullDepthPrepass(Parameters.Platform);
183 Вызывает OutEnvironment.SetDefine(TEXT("FORCE_DEPTH_TEXTURE_READS"), bMobileForceDepthRead ? 1u : 0u)
```

<a id="sym-590468"></a>

## TARKitCameraOverlayVS::TARKitCameraOverlayVS

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 186 · prototype

```
TARKitCameraOverlayVS::TARKitCameraOverlayVS()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-590469"></a>

## TARKitCameraOverlayVS::TARKitCameraOverlayVS

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 187 · function

```
TARKitCameraOverlayVS::TARKitCameraOverlayVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 187–189

```
188 Инициализирует — : TPostProcessMaterialShader<bIsMobileRenderer>(Initializer)
189 Пустое тело функции.
```

<a id="sym-590470"></a>

## TARKitCameraOverlayVS::SetParameters

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 191 · function

```
void TARKitCameraOverlayVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 191–195

```
193 Вызывает UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, this, View)
194 Вызывает TPostProcessMaterialShader<bIsMobileRenderer>::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
```

<a id="sym-590471"></a>

## TARKitCameraOverlayPS::DECLARE_SHADER_TYPE

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 209 · prototype

```
TARKitCameraOverlayPS::DECLARE_SHADER_TYPE(TARKitCameraOverlayPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-590472"></a>

## TARKitCameraOverlayPS::ModifyCompilationEnvironment

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 211 · function

```
void TARKitCameraOverlayPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 211–215

```
213 Вызывает TPostProcessMaterialShader<bIsMobileRenderer>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
214 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_MOBILE_HDR"), IsMobileHDR() ? 1 : 0)
```

<a id="sym-590473"></a>

## TARKitCameraOverlayPS::TARKitCameraOverlayPS

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 217 · prototype

```
TARKitCameraOverlayPS::TARKitCameraOverlayPS()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-590474"></a>

## TARKitCameraOverlayPS::TARKitCameraOverlayPS

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 218 · function

```
TARKitCameraOverlayPS::TARKitCameraOverlayPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 218–220

```
219 Инициализирует — : TPostProcessMaterialShader<bIsMobileRenderer>(Initializer)
220 Пустое тело функции.
```

<a id="sym-590475"></a>

## TARKitCameraOverlayPS::SetParameters

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 222 · function

```
void TARKitCameraOverlayPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FMaterialRenderProxy * MaterialProxy,const FMaterial & Material)
```

AST · строки 222–226

```
224 Вызывает TPostProcessMaterialShader<bIsMobileRenderer>::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
225 Вызывает TPostProcessMaterialShader<bIsMobileRenderer>::SetParameters(BatchedParameters, MaterialProxy, Material, View)
```

<a id="sym-590476"></a>

## FAppleARKitVideoOverlay::UpdateVideoTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 235 · function

```
void FAppleARKitVideoOverlay::UpdateVideoTextures(const FAppleARKitFrame & Frame)
```

AST · строки 235–237

```
236 Пустое тело функции.
```

<a id="sym-590477"></a>

## FAppleARKitVideoOverlay::UpdateOcclusionTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 239 · function

```
void FAppleARKitVideoOverlay::UpdateOcclusionTextures(const FAppleARKitFrame & Frame)
```

AST с фрагментами · строки 239–288

```
241 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
242   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateOcclusionTextures)
244   Если (FAppleARKitAvailability::SupportsARKit30())
246     Объявляет — ARFrame* NativeFrame = (ARFrame*)Frame.NativeFrame;
247     Если (OcclusionType == EARKitOcclusionType::PersonSegmentation && NativeFrame && (NativeFrame.segmentationBuffer || NativeFrame.estimatedDepthData))
250       Объявляет — id<MTLDevice> Device = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
251       Вызывает check(Device)
253       Если (!MatteGenerator)
256         Операция — MatteGenerator = [[ARMatteGenerator alloc] initWithDevice: Device matteResolution: ARMatteResolutionFull];
260       Если (!CommandQueue)
262         Операция — CommandQueue
262         Фрагмент с неоднозначным синтаксисом — = [Device newCommandQueue]
265       Объявляет — id<MTLCommandBuffer> CommandBuffer = [CommandQueue commandBuffer]; id<MTLTexture> MatteTexture = nullptr;
267       Объявляет — id<MTLTexture> DepthTexture = nullptr;
269       Операция — MatteTexture = [MatteGenerator generateMatteFromFrame: NativeFrame commandBuffer: CommandBuffer];
270       Операция — DepthTexture = [MatteGenerator generateDilatedDepthFromFrame: NativeFrame commandBuffer: CommandBuffer];
272       Если (MatteTexture && OcclusionMatteTexture)
275         Вызывает OcclusionMatteTexture->SetMetalTexture(Frame.Timestamp, MatteTexture, PF_G8, kCGColorSpaceSRGB)
278       Если (DepthTexture && OcclusionDepthTexture)
280         Вызывает OcclusionDepthTexture->SetMetalTexture(Frame.Timestamp, DepthTexture, PF_R16F, kCGColorSpaceGenericRGBLinear)
281         Записывает в bOcclusionDepthTextureRecentlyUpdated значение true
284       Фрагмент с неоднозначным синтаксисом — [CommandBuffer commit]
284       Операция — ;
```

<a id="sym-590478"></a>

## FAppleARKitVideoOverlay::RenderVideoOverlayWithMaterial

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 290 · function

```
void FAppleARKitVideoOverlay::RenderVideoOverlayWithMaterial(FRHICommandList & RHICmdList,const FSceneView & InView,struct FAppleARKitFrame & Frame,UMaterialInstanceDynamic * RenderingOverlayMaterial,const bool bRenderingOcclusion)
```

AST · строки 290–434

```
292 Если (RenderingOverlayMaterial == nullptr || !RenderingOverlayMaterial->IsValidLowLevel())
294   Завершает вызов без значения
297 Ветка препроцессора — #if STATS && PLATFORM_IOS
303 Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, RenderVideoOverlay_Occlusion , bRenderingOcclusion, TEXT("VideoOverlay (Occlusion)"))
304 Вызывает SCOPED_CONDITIONAL_DRAW_EVENTF(RHICmdList, RenderVideoOverlay_Background, !bRenderingOcclusion, TEXT("VideoOverlay (Background)"))
306 Если (!OverlayVertexBufferRHI)
309   Объявляет — const FFilterVertex Vertices[] = { { FVector4f(0.0f, 1.0f, 0.0f, 1.0f), FVector2f(0.0f, 1.0f) }, { FVector4f(0.0f, 0.0f, 0.0f, 1.0f), FVector2f(0.0f, 0.0f) }, { FVector4f(1.0f, 1.0f, 0.0f, 1.0f), FVector2f(1.0f, 1.0f) }, { FVector4f(1.0f, 0.0f, 0.0f, 1.0f), FVector2f(1.0f, 0.0f) }, };
317   Записывает в OverlayVertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("VideoOverlayVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Vertices))
320   Объявляет — const FVector2D ViewSize(InView.UnconstrainedViewRect.Max.X, InView.UnconstrainedViewRect.Max.Y);
321   Объявляет — const FVector2D CameraSize = Frame.Camera.ImageResolution;
322   Цикл — for (auto Index = 0; Index < UE_ARRAY_COUNT(UVOffsets); ++Index)
324     Если (Index == VERTEX_BUFFER_INDEX_LANDSCAPE)
327       Объявляет — const auto ViewSizeLandscape = ViewSize.X > ViewSize.Y ? ViewSize : FVector2D(ViewSize.Y, ViewSize.X);
328       Объявляет — const auto TextureSizeLandscape = CameraSize.X > CameraSize.Y ? CameraSize : FVector2D(CameraSize.Y, CameraSize.X);
329       Записывает в UVOffsets[Index] значение UARUtilitiesFunctionLibrary::GetUVOffset(ViewSizeLandscape, TextureSizeLandscape)
331     Иначе
334       Объявляет — const auto ViewSizePortrait = ViewSize.X < ViewSize.Y ? ViewSize : FVector2D(ViewSize.Y, ViewSize.X);
335       Объявляет — const auto TextureSizePortrait = CameraSize.X < CameraSize.Y ? CameraSize : FVector2D(CameraSize.Y, CameraSize.X);
336       Записывает в UVOffsets[Index] значение UARUtilitiesFunctionLibrary::GetUVOffset(ViewSizePortrait, TextureSizePortrait)
341 Если (!IndexBufferRHI)
344   Объявляет — const uint16 Indices[] = { 0, 1, 2, 2, 1, 3 };
346   Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("VideoOverlayIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
349 Объявляет — const auto FeatureLevel = InView.GetFeatureLevel();
350 Объявляет — IRendererModule& RendererModule = GetRendererModule();
352 Объявляет — const FMaterialRenderProxy* MaterialProxy = RenderingOverlayMaterial->GetRenderProxy();
353 Объявляет — const FMaterial& CameraMaterial = MaterialProxy->GetMaterialWithFallback(FeatureLevel, MaterialProxy);
354 Объявляет — const FMaterialShaderMap* const MaterialShaderMap = CameraMaterial.GetRenderingThreadShaderMap();
357 Если (MaterialProxy->UniformExpressionCache[FeatureLevel].CachedUniformExpressionShaderMap == nullptr)
359   Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions(RHICmdList)
362 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
363 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
365 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
366 Если (bRenderingOcclusion)
368   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
369   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
371 Иначе
374   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB>::GetRHI()
375   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
377 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
378 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
380 Объявляет — const bool bIsMobileRenderer = FeatureLevel <= ERHIFeatureLevel::ES3_1;
381 Объявляет — TShaderRef<FMaterialShader> VertexShader;
382 Объявляет — TShaderRef<FMaterialShader> PixelShader;
383 Если (bIsMobileRenderer)
385   Записывает в VertexShader значение MaterialShaderMap->GetShader<FARKitCameraOverlayMobileVS>()
386   Вызывает check(VertexShader.IsValid())
387   Записывает в PixelShader значение MaterialShaderMap->GetShader<FARKitCameraOverlayMobilePS>()
388   Вызывает check(PixelShader.IsValid())
389   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
390   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
392 Иначе
394   Записывает в VertexShader значение MaterialShaderMap->GetShader<FARKitCameraOverlayVS>()
395   Вызывает check(VertexShader.IsValid())
396   Записывает в PixelShader значение MaterialShaderMap->GetShader<FARKitCameraOverlayPS>()
397   Вызывает check(PixelShader.IsValid())
398   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
399   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
402 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
404 Если (bIsMobileRenderer)
406   Объявляет — TShaderRef<FARKitCameraOverlayMobileVS> VertexShaderPtr(static_cast<FARKitCameraOverlayMobileVS*>(VertexShader.GetShader()), *MaterialShaderMap);
407   Объявляет — TShaderRef<FARKitCameraOverlayMobilePS> PixelShaderPtr(static_cast<FARKitCameraOverlayMobilePS*>(PixelShader.GetShader()), *MaterialShaderMap);
409   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShaderPtr, InView)
410   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShaderPtr, InView, MaterialProxy, CameraMaterial)
412 Иначе
414   Объявляет — TShaderRef<FARKitCameraOverlayVS> VertexShaderPtr(static_cast<FARKitCameraOverlayVS*>(VertexShader.GetShader()), *MaterialShaderMap);
415   Объявляет — TShaderRef<FARKitCameraOverlayPS> PixelShaderPtr(static_cast<FARKitCameraOverlayPS*>(PixelShader.GetShader()), *MaterialShaderMap);
417   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShaderPtr, InView)
418   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShaderPtr, InView, MaterialProxy, CameraMaterial)
421 Если (OverlayVertexBufferRHI && IndexBufferRHI)
423   Вызывает RHICmdList.SetStreamSource(0, OverlayVertexBufferRHI, 0)
424   Вызывает RHICmdList.DrawIndexedPrimitive( IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ 1 )
```

<a id="sym-590479"></a>

## FAppleARKitVideoOverlay::RenderVideoOverlay_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 436 · function

```
void FAppleARKitVideoOverlay::RenderVideoOverlay_RenderThread(FRHICommandList & RHICmdList,const FSceneView & InView,FAppleARKitFrame & Frame,const float WorldToMeterScale)
```

AST · строки 436–472

```
438 Вызывает UpdateVideoTextures(Frame)
439 Вызывает UpdateOcclusionTextures(Frame)
441 Объявляет — auto OverlayMaterial = MID_CameraOverlay;
443 Ветка препроцессора — #if ALLOWS_DEBUG_OVERLAY
444   Если (GDebugOverlayMode == (int32)EDebugOverlayMode::SceneDepthColoration && OcclusionType == EARKitOcclusionType::SceneDepth)
446     Записывает в OverlayMaterial значение MID_SceneDepthColoration
450 Вызывает RenderVideoOverlayWithMaterial(RHICmdList, InView, Frame, OverlayMaterial, false)
452 Ветка препроцессора — #if ALLOWS_DEBUG_OVERLAY
453   Если (GDebugOverlayMode)
456     Завершает вызов без значения
460 Если (OcclusionType == EARKitOcclusionType::PersonSegmentation)
462   Объявляет — UMaterialInstanceDynamic* OcclusionMaterial = bOcclusionDepthTextureRecentlyUpdated ? MID_DepthOcclusionOverlay : MID_MatteOcclusionOverlay;
463   Вызывает UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale(OcclusionMaterial, WorldToMeterScale)
464   Вызывает RenderVideoOverlayWithMaterial(RHICmdList, InView, Frame, OcclusionMaterial, true)
465   Записывает в bOcclusionDepthTextureRecentlyUpdated значение false
467 Иначе
467   Если (OcclusionType == EARKitOcclusionType::SceneDepth)
469     Вызывает UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale(MID_SceneDepthOcclusion, WorldToMeterScale)
470     Вызывает RenderVideoOverlayWithMaterial(RHICmdList, InView, Frame, MID_SceneDepthOcclusion, true)
```

<a id="sym-590480"></a>

## FAppleARKitVideoOverlay::GetPassthroughCameraUVs_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 474 · function

```
bool FAppleARKitVideoOverlay::GetPassthroughCameraUVs_RenderThread(TArray<FVector2D> & OutUVs,const EDeviceScreenOrientation DeviceOrientation)
```

AST · строки 474–480

```
476 Объявляет — const auto bLandscape = (DeviceOrientation == EDeviceScreenOrientation::LandscapeLeft) || (DeviceOrientation == EDeviceScreenOrientation::LandscapeRight);
477 Объявляет — const auto& UVOffset = bLandscape ? UVOffsets[VERTEX_BUFFER_INDEX_LANDSCAPE] : UVOffsets[VERTEX_BUFFER_INDEX_PORTRAIT];
478 Вызывает UARUtilitiesFunctionLibrary::GetPassthroughCameraUVs(OutUVs, UVOffset)
479 Возвращает true
```

<a id="sym-590481"></a>

## FAppleARKitVideoOverlay::AddReferencedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 482 · function

```
void FAppleARKitVideoOverlay::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 482–497

```
485 Вызывает Collector.AddReferencedObject(MID_CameraOverlay)
486 Вызывает Collector.AddReferencedObject(MID_DepthOcclusionOverlay)
487 Вызывает Collector.AddReferencedObject(MID_MatteOcclusionOverlay)
488 Вызывает Collector.AddReferencedObject(MID_SceneDepthOcclusion)
489 Вызывает Collector.AddReferencedObject(MID_SceneDepthColoration)
492 Вызывает Collector.AddReferencedObject(OcclusionMatteTexture)
493 Вызывает Collector.AddReferencedObject(OcclusionDepthTexture)
494 Вызывает Collector.AddReferencedObject(CameraTexture)
495 Вызывает Collector.AddReferencedObject(SceneDepthTexture)
496 Вызывает Collector.AddReferencedObject(SceneDepthConfidenceTexture)
```

<a id="sym-590482"></a>

## FAppleARKitVideoOverlay::SetOverlayTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 499 · function

```
void FAppleARKitVideoOverlay::SetOverlayTexture(UARTextureCameraImage * InCameraImage)
```

AST · строки 499–508

```
501 Записывает в CameraTexture значение InCameraImage
502 Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(MID_CameraOverlay, InCameraImage)
503 Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(MID_DepthOcclusionOverlay, InCameraImage)
504 Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(MID_MatteOcclusionOverlay, InCameraImage)
505 Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(MID_SceneDepthOcclusion, InCameraImage)
507 Вызывает UpdateDebugOverlay()
```

<a id="sym-590483"></a>

## FAppleARKitVideoOverlay::UpdateSceneDepthTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 510 · function

```
void FAppleARKitVideoOverlay::UpdateSceneDepthTextures(UTexture * InSceneDepthTexture,UTexture * InDepthConfidenceTexture)
```

AST · строки 510–529

```
512 Если (MID_SceneDepthOcclusion)
514   Объявляет — static const FName DepthConfidenceTextureParamName(TEXT("DepthConfidenceTexture"));
516   Вызывает UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture(MID_SceneDepthOcclusion, InSceneDepthTexture)
517   Вызывает MID_SceneDepthOcclusion->SetTextureParameterValue(DepthConfidenceTextureParamName, InDepthConfidenceTexture)
520 Если (MID_SceneDepthColoration)
522   Вызывает UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture(MID_SceneDepthColoration, InSceneDepthTexture)
525 Записывает в SceneDepthTexture значение InSceneDepthTexture
526 Записывает в SceneDepthConfidenceTexture значение InDepthConfidenceTexture
528 Вызывает UpdateDebugOverlay()
```

<a id="sym-590484"></a>

## FAppleARKitVideoOverlay::SetOcclusionType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 531 · function

```
void FAppleARKitVideoOverlay::SetOcclusionType(EARKitOcclusionType InOcclusionType)
```

AST · строки 531–560

```
533 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
534   Записывает в OcclusionType значение InOcclusionType
536   Если (OcclusionType == EARKitOcclusionType::PersonSegmentation)
538     Записывает в OcclusionMatteTexture значение UARTexture::CreateARTexture<UAppleARKitOcclusionTexture>(EARTextureType::PersonSegmentationImage)
539     Вызывает OcclusionMatteTexture->UpdateResource()
541     Записывает в OcclusionDepthTexture значение UARTexture::CreateARTexture<UAppleARKitOcclusionTexture>(EARTextureType::PersonSegmentationDepth)
542     Вызывает OcclusionDepthTexture->UpdateResource()
544   Иначе
546     Записывает в OcclusionMatteTexture значение OcclusionDepthTexture = nullptr
549   Объявляет — static const FName MatteTextureParamName(TEXT("OcclusionMatteTexture"));
550   Объявляет — static const FName DepthTextureParamName(TEXT("OcclusionDepthTexture"));
552   Вызывает MID_DepthOcclusionOverlay->SetTextureParameterValue(MatteTextureParamName, OcclusionMatteTexture)
553   Вызывает MID_DepthOcclusionOverlay->SetTextureParameterValue(DepthTextureParamName, OcclusionDepthTexture)
555   Вызывает MID_MatteOcclusionOverlay->SetTextureParameterValue(MatteTextureParamName, OcclusionMatteTexture)
556   Вызывает MID_MatteOcclusionOverlay->SetTextureParameterValue(DepthTextureParamName, OcclusionDepthTexture)
558   Вызывает UpdateDebugOverlay()
```

<a id="sym-590485"></a>

## FAppleARKitVideoOverlay::UpdateDebugOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.cpp, строка 562 · function

```
void FAppleARKitVideoOverlay::UpdateDebugOverlay()
```

AST · строки 562–603

```
564 Ветка препроцессора — #if ALLOWS_DEBUG_OVERLAY
565   Если (MID_CameraOverlay)
567     Объявляет — UTexture* OverlayTexture = nullptr;
568     Объявляет — float ColorScale = 1.f;
569     Выбор ветви — switch (GDebugOverlayMode)
571       Ветка (int32)EDebugOverlayMode::None
572         Записывает в OverlayTexture значение CameraTexture
573         Выходит из ближайшего цикла или switch — break;
575       Ветка (int32)EDebugOverlayMode::PersonSegmentationMatte
576         Записывает в OverlayTexture значение OcclusionMatteTexture
577         Выходит из ближайшего цикла или switch — break;
579       Ветка (int32)EDebugOverlayMode::PersonSegmentationDepth
580         Записывает в OverlayTexture значение OcclusionDepthTexture
581         Выходит из ближайшего цикла или switch — break;
583       Ветка (int32)EDebugOverlayMode::SceneDepthMap
584         Записывает в OverlayTexture значение SceneDepthTexture
585         Выходит из ближайшего цикла или switch — break;
587       Ветка (int32)EDebugOverlayMode::SceneDepthConfidence
588         Записывает в OverlayTexture значение SceneDepthConfidenceTexture
591       Ветка препроцессора — #if SUPPORTS_ARKIT_4_0
592         Записывает в ColorScale значение 255.f / (float)ARConfidenceLevelHigh
594       Выходит из ближайшего цикла или switch — break;
597     Если (OverlayTexture)
599       Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(MID_CameraOverlay, OverlayTexture, ColorScale)
```

<a id="sym-590486"></a>

## UARKitCameraOverlayMaterialLoader::UARKitCameraOverlayMaterialLoader

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 52 · function

```
UARKitCameraOverlayMaterialLoader::UARKitCameraOverlayMaterialLoader()
```

AST · строки 52–68

```
54 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultOverlayMaterialRef(*OverlayMaterialPath);
55 Записывает в DefaultCameraOverlayMaterial значение DefaultOverlayMaterialRef.Object
57 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DepthOcclusionOverlayMaterialRef(*DepthOcclusionOverlayMaterialPath);
58 Записывает в DepthOcclusionOverlayMaterial значение DepthOcclusionOverlayMaterialRef.Object
60 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MatteOcclusionOverlayMaterialRef(*MatteOcclusionOverlayMaterialPath);
61 Записывает в MatteOcclusionOverlayMaterial значение MatteOcclusionOverlayMaterialRef.Object
63 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> SceneDepthOcclusionMaterialRef(*SceneDepthOcclusionMaterialPath);
64 Записывает в SceneDepthOcclusionMaterial значение SceneDepthOcclusionMaterialRef.Object
66 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> SceneDepthColorationMaterialRef(*SceneDepthColorationMaterialPath);
67 Записывает в SceneDepthColorationMaterial значение SceneDepthColorationMaterialRef.Object
```

<a id="sym-590487"></a>

## FAppleARKitVideoOverlay::FAppleARKitVideoOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 80 · prototype

```
FAppleARKitVideoOverlay::FAppleARKitVideoOverlay()
```

[Разбор связанной реализации](symbols-0591.md#sym-590460)

<a id="sym-590488"></a>

## FAppleARKitVideoOverlay::~FAppleARKitVideoOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 81 · prototype

```
FAppleARKitVideoOverlay::~FAppleARKitVideoOverlay()
```

[Разбор связанной реализации](symbols-0591.md#sym-590462)

<a id="sym-590489"></a>

## FAppleARKitVideoOverlay::SetCameraTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 83 · prototype

```
void FAppleARKitVideoOverlay::SetCameraTexture(UARTextureCameraImage * InCameraImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-590490"></a>

## FAppleARKitVideoOverlay::RenderVideoOverlay_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 85 · prototype

```
void FAppleARKitVideoOverlay::RenderVideoOverlay_RenderThread(FRHICommandList & RHICmdList,const FSceneView & InView,struct FAppleARKitFrame & Frame,const float WorldToMeterScale)
```

[Разбор связанной реализации](symbols-0591.md#sym-590479)

<a id="sym-590491"></a>

## FAppleARKitVideoOverlay::GetPassthroughCameraUVs_RenderThread

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 86 · prototype

```
bool FAppleARKitVideoOverlay::GetPassthroughCameraUVs_RenderThread(TArray<FVector2D> & OutUVs,const EDeviceScreenOrientation DeviceOrientation)
```

[Разбор связанной реализации](symbols-0591.md#sym-590480)

<a id="sym-590492"></a>

## FAppleARKitVideoOverlay::SetOverlayTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 88 · prototype

```
void FAppleARKitVideoOverlay::SetOverlayTexture(UARTextureCameraImage * InCameraImage)
```

[Разбор связанной реализации](symbols-0591.md#sym-590482)

<a id="sym-590493"></a>

## FAppleARKitVideoOverlay::SetOcclusionType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 89 · prototype

```
void FAppleARKitVideoOverlay::SetOcclusionType(EARKitOcclusionType InOcclusionType)
```

[Разбор связанной реализации](symbols-0591.md#sym-590484)

<a id="sym-590494"></a>

## FAppleARKitVideoOverlay::UpdateSceneDepthTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 91 · prototype

```
void FAppleARKitVideoOverlay::UpdateSceneDepthTextures(UTexture * SceneDepthTexture,UTexture * DepthConfidenceTexture)
```

[Разбор связанной реализации](symbols-0591.md#sym-590483)

<a id="sym-590495"></a>

## FAppleARKitVideoOverlay::GetOcclusionMatteTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 93 · function

```
UAppleARKitOcclusionTexture * FAppleARKitVideoOverlay::GetOcclusionMatteTexture() const
```

AST · строки 93–93

```
93 Возвращает OcclusionMatteTexture
```

<a id="sym-590496"></a>

## FAppleARKitVideoOverlay::GetOcclusionDepthTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 94 · function

```
UAppleARKitOcclusionTexture * FAppleARKitVideoOverlay::GetOcclusionDepthTexture() const
```

AST · строки 94–94

```
94 Возвращает OcclusionDepthTexture
```

<a id="sym-590497"></a>

## FAppleARKitVideoOverlay::AddReferencedObjects

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 98 · prototype

```
void FAppleARKitVideoOverlay::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0591.md#sym-590481)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-590498"></a>

## FAppleARKitVideoOverlay::GetReferencerName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 99 · function

```
FString FAppleARKitVideoOverlay::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAppleARKitVideoOverlay". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает TEXT("FAppleARKitVideoOverlay")
```

<a id="sym-590499"></a>

## FAppleARKitVideoOverlay::RenderVideoOverlayWithMaterial

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 105 · prototype

```
void FAppleARKitVideoOverlay::RenderVideoOverlayWithMaterial(FRHICommandList & RHICmdList,const FSceneView & InView,struct FAppleARKitFrame & Frame,UMaterialInstanceDynamic * RenderingOverlayMaterial,const bool bRenderingOcclusion)
```

[Разбор связанной реализации](symbols-0591.md#sym-590478)

<a id="sym-590500"></a>

## FAppleARKitVideoOverlay::UpdateOcclusionTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 106 · prototype

```
void FAppleARKitVideoOverlay::UpdateOcclusionTextures(const FAppleARKitFrame & Frame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590477)

<a id="sym-590501"></a>

## FAppleARKitVideoOverlay::UpdateVideoTextures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 107 · prototype

```
void FAppleARKitVideoOverlay::UpdateVideoTextures(const FAppleARKitFrame & Frame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590476)

<a id="sym-590502"></a>

## FAppleARKitVideoOverlay::UpdateDebugOverlay

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/AppleARKitVideoOverlay.h, строка 109 · prototype

```
void FAppleARKitVideoOverlay::UpdateDebugOverlay()
```

[Разбор связанной реализации](symbols-0591.md#sym-590485)

<a id="sym-590503"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::UDEPRECATED_MaterialExpressionARKitPassthroughCamera

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.cpp, строка 7 · function

```
UDEPRECATED_MaterialExpressionARKitPassthroughCamera::UDEPRECATED_MaterialExpressionARKitPassthroughCamera(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-590504"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::Compile

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.cpp, строка 12 · function

```
int32 UDEPRECATED_MaterialExpressionARKitPassthroughCamera::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 12–18

```
14 Возвращает Compiler->TextureSample( Compiler->ExternalTexture((TextureType == TextureY) ? ARKitPassthroughCameraExternalTextureYGuid : ARKitPassthroughCameraExternalTextureCbCrGuid), Coordinates.GetTracedInput().Expression ? Coordinates.Compile(Compiler) : Compiler->TextureCoordinate(ConstCoordinate, false, false), EMaterialSamplerType::SAMPLERTYPE_Color)
```

<a id="sym-590505"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::CompilePreview

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.cpp, строка 20 · function

```
int32 UDEPRECATED_MaterialExpressionARKitPassthroughCamera::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 20–23

```
22 Возвращает INDEX_NONE
```

<a id="sym-590506"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::GetCaption

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.cpp, строка 25 · function

```
void UDEPRECATED_MaterialExpressionARKitPassthroughCamera::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 25–28

```
27 Вызывает OutCaptions.Add(TEXT("DEPRECATED, USE UARBlueprintLibrary::GetARTexture - ARKit Passthrough Camera"))
```

<a id="sym-590507"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::Compile

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.h, строка 37 · prototype

```
int32 UDEPRECATED_MaterialExpressionARKitPassthroughCamera::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0591.md#sym-590504)

Комментарий исходника

```
~ UMaterialExpression
```

<a id="sym-590508"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::CompilePreview

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.h, строка 38 · prototype

```
int32 UDEPRECATED_MaterialExpressionARKitPassthroughCamera::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0591.md#sym-590505)

<a id="sym-590509"></a>

## UDEPRECATED_MaterialExpressionARKitPassthroughCamera::GetCaption

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Private/ExternalTextureMaterialExpression.h, строка 39 · prototype

```
void UDEPRECATED_MaterialExpressionARKitPassthroughCamera::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590506)

<a id="sym-590510"></a>

## FAppleARKitAvailability::SupportsARKit15

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitAvailability.h, строка 95 · function

```
bool FAppleARKitAvailability::SupportsARKit15()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-590511"></a>

## FAppleARKitAvailability::SupportsARKit20

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitAvailability.h, строка 102 · function

```
bool FAppleARKitAvailability::SupportsARKit20()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-590512"></a>

## FAppleARKitAvailability::SupportsARKit30

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitAvailability.h, строка 109 · function

```
bool FAppleARKitAvailability::SupportsARKit30()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-590513"></a>

## FAppleARKitAvailability::SupportsARKit35

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitAvailability.h, строка 116 · function

```
bool FAppleARKitAvailability::SupportsARKit35()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-590514"></a>

## FAppleARKitAvailability::SupportsARKit40

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitAvailability.h, строка 123 · function

```
bool FAppleARKitAvailability::SupportsARKit40()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-590515"></a>

## FARWorldSaveHeader::FARWorldSaveHeader

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 38 · function

```
FARWorldSaveHeader::FARWorldSaveHeader()
```

AST · строки 38–44

```
38 Инициализирует — : Magic(AR_SAVE_WORLD_KEY), UncompressedSize(0), Version((uint8)EARSaveWorldVersions::Latest)
42 Пустое тело функции.
```

<a id="sym-590516"></a>

## FARWorldSaveHeader::FARWorldSaveHeader

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 46 · function

```
FARWorldSaveHeader::FARWorldSaveHeader(uint8 * Header)
```

AST · строки 46–52

```
48 Объявляет — const FARWorldSaveHeader& Other = *(FARWorldSaveHeader*)Header;
49 Записывает в Magic значение Other.Magic
50 Записывает в UncompressedSize значение Other.UncompressedSize
51 Записывает в Version значение Other.Version
```

<a id="sym-590517"></a>

## FAppleARKitConversion::ToUEScale

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 59 · function

```
float FAppleARKitConversion::ToUEScale()
```

AST · строки 59–62

```
61 Возвращает 100.f
```

<a id="sym-590518"></a>

## FAppleARKitConversion::ToARKitScale

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 64 · function

```
float FAppleARKitConversion::ToARKitScale()
```

AST · строки 64–67

```
66 Возвращает 0.01f
```

<a id="sym-590519"></a>

## FAppleARKitConversion::ToFTransform

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 76 · function

```
FTransform FAppleARKitConversion::ToFTransform(const matrix_float4x4 & RawYUpMatrix,const FRotator & AdjustBy=FRotator::ZeroRotator)
```

AST · строки 76–101

```
79 Объявляет — FMatrix RawYUpFMatrix( FPlane(RawYUpMatrix.columns[0][0], RawYUpMatrix.columns[0][1], RawYUpMatrix.columns[0][2], RawYUpMatrix.columns[0][3]), FPlane(RawYUpMatrix.columns[1][0], RawYUpMatrix.columns[1][1], RawYUpMatrix.columns[1][2], RawYUpMatrix.columns[1][3]), FPlane(RawYUpMatrix.columns[2][0], RawYUpMatrix.columns[2][1], RawYUpMatrix.columns[2][2], RawYUpMatrix.columns[2][3]), FPlane(RawYUpMatrix.columns[3][0], RawYUpMatrix.columns[3][1], RawYUpMatrix.columns[3][2], RawYUpMatrix.columns[3][3]));
87 Вызывает RawYUpFMatrix.RemoveScaling(UE_KINDA_SMALL_NUMBER / 100.0f)
90 Объявляет — FVector Translation = FVector( -RawYUpFMatrix.M[3][2], RawYUpFMatrix.M[3][0], RawYUpFMatrix.M[3][1] ) * ToUEScale();
93 Объявляет — FQuat RawRotation( RawYUpFMatrix );
94 Объявляет — FQuat Rotation( -RawRotation.Z, RawRotation.X, RawRotation.Y, -RawRotation.W );
95 Если (!AdjustBy.IsNearlyZero())
97   Записывает в Rotation значение FQuat(AdjustBy) * Rotation
100 Возвращает FTransform( Rotation, Translation )
```

<a id="sym-590520"></a>

## FAppleARKitConversion::ToARKitMatrix

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 109 · function

```
matrix_float4x4 FAppleARKitConversion::ToARKitMatrix(const FTransform & InTransform,float WorldToMetersScale=100.0f)
```

AST · строки 109–135

```
111 Если (!ensure(WorldToMetersScale != 0.f))
113   Записывает в WorldToMetersScale значение 100.f
116 Объявляет — matrix_float4x4 RetVal;
118 Объявляет — const FVector Translation = InTransform.GetLocation() / WorldToMetersScale;
119 Объявляет — const FQuat UnrealRotation = InTransform.GetRotation();
120 Объявляет — const FQuat ARKitRotation = FQuat(UnrealRotation.Y, UnrealRotation.Z, -UnrealRotation.X, UnrealRotation.W);
122 Объявляет — const FMatrix UnrealRotationMatrix = FRotationMatrix::Make(ARKitRotation);
124 Записывает в RetVal.columns[0][0] значение UnrealRotationMatrix.M[0][0]
124 Записывает в RetVal.columns[0][1] значение UnrealRotationMatrix.M[0][1]
124 Записывает в RetVal.columns[0][2] значение -UnrealRotationMatrix.M[0][2]
124 Записывает в RetVal.columns[0][3] значение UnrealRotationMatrix.M[0][3]
125 Записывает в RetVal.columns[1][0] значение UnrealRotationMatrix.M[1][0]
125 Записывает в RetVal.columns[1][1] значение UnrealRotationMatrix.M[1][1]
125 Записывает в RetVal.columns[1][2] значение UnrealRotationMatrix.M[1][2]
125 Записывает в RetVal.columns[1][3] значение UnrealRotationMatrix.M[1][3]
126 Записывает в RetVal.columns[2][0] значение -UnrealRotationMatrix.M[2][0]
126 Записывает в RetVal.columns[2][1] значение UnrealRotationMatrix.M[2][1]
126 Записывает в RetVal.columns[2][2] значение UnrealRotationMatrix.M[2][2]
126 Записывает в RetVal.columns[2][3] значение UnrealRotationMatrix.M[2][3]
127 Записывает в RetVal.columns[3][0] значение UnrealRotationMatrix.M[3][0]
127 Записывает в RetVal.columns[3][1] значение UnrealRotationMatrix.M[3][1]
127 Записывает в RetVal.columns[3][2] значение UnrealRotationMatrix.M[3][2]
127 Записывает в RetVal.columns[3][3] значение UnrealRotationMatrix.M[3][3]
130 Записывает в RetVal.columns[3][2] значение -Translation.X
131 Записывает в RetVal.columns[3][0] значение Translation.Y
132 Записывает в RetVal.columns[3][1] значение Translation.Z
134 Возвращает RetVal
```

<a id="sym-590521"></a>

## FAppleARKitConversion::ToFVector

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 141 · function

```
FVector FAppleARKitConversion::ToFVector(const vector_float3 & RawYUpVector)
```

AST · строки 141–144

```
143 Возвращает FVector( -RawYUpVector.z, RawYUpVector.x, RawYUpVector.y ) * ToUEScale()
```

<a id="sym-590522"></a>

## FAppleARKitConversion::ToARKitVector

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 150 · function

```
vector_float3 FAppleARKitConversion::ToARKitVector(const FVector & InFVector,float WorldToMetersScale=100.0f)
```

AST · строки 150–163

```
152 Если (!ensure(WorldToMetersScale != 0.f))
154   Записывает в WorldToMetersScale значение 100.f
157 Объявляет — vector_float3 RetVal;
158 Записывает в RetVal.x значение InFVector.Y
159 Записывает в RetVal.y значение InFVector.Z
160 Записывает в RetVal.z значение -InFVector.X
162 Возвращает RetVal / WorldToMetersScale
```

<a id="sym-590523"></a>

## FAppleARKitConversion::ToFGuid

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 165 · function

```
FGuid FAppleARKitConversion::ToFGuid(uuid_t UUID)
```

AST · строки 165–170

```
167 Объявляет — const uint32* Components = reinterpret_cast<const uint32*>(UUID);
168 Объявляет — FGuid AsGUID(Components[0], Components[1], Components[2], Components[3]);
169 Возвращает AsGUID
```

<a id="sym-590524"></a>

## FAppleARKitConversion::ToFGuid

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 172 · function

```
FGuid FAppleARKitConversion::ToFGuid(NSUUID * Identifier)
```

AST с фрагментами · строки 172–180

```
175 Объявляет — uuid_t UUID;
176 Фрагмент с неоднозначным синтаксисом — [Identifier getUUIDBytes:UUID]
176 Операция — ;
179 Возвращает ToFGuid( UUID )
```

<a id="sym-590525"></a>

## FAppleARKitConversion::ToARWorldAlignment

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 182 · prototype

```
ARWorldAlignment FAppleARKitConversion::ToARWorldAlignment(const EARWorldAlignment & InWorldAlignment)
```

[Разбор связанной реализации](symbols-0591.md#sym-590080)

<a id="sym-590526"></a>

## FAppleARKitConversion::ToEARPlaneOrientation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 187 · function

```
EARPlaneOrientation FAppleARKitConversion::ToEARPlaneOrientation(ARPlaneAnchorAlignment Alignment)
```

AST · строки 187–195

```
189 Объявляет — EARPlaneOrientation RetVal = EARPlaneOrientation::Horizontal;
190 Если (Alignment == ARPlaneAnchorAlignmentVertical)
192   Записывает в RetVal значение EARPlaneOrientation::Vertical
194 Возвращает RetVal
```

<a id="sym-590527"></a>

## FAppleARKitConversion::ToEARObjectClassification

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 198 · function

```
EARObjectClassification FAppleARKitConversion::ToEARObjectClassification(ARPlaneClassification Classification)
```

AST · строки 198–228

```
200 Выбор ветви — switch(Classification)
202   Ветка ARPlaneClassificationWall
204     Возвращает EARObjectClassification::Wall
207   Ветка ARPlaneClassificationFloor
209     Возвращает EARObjectClassification::Floor
212   Ветка ARPlaneClassificationCeiling
214     Возвращает EARObjectClassification::Ceiling
217   Ветка ARPlaneClassificationTable
219     Возвращает EARObjectClassification::Table
222   Ветка ARPlaneClassificationSeat
224     Возвращает EARObjectClassification::Seat
227 Возвращает EARObjectClassification::Unknown
```

<a id="sym-590528"></a>

## FAppleARKitConversion::ToEARObjectClassification

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 232 · function

```
EARObjectClassification FAppleARKitConversion::ToEARObjectClassification(ARMeshClassification Classification)
```

AST · строки 232–278

```
234 Выбор ветви — switch (Classification)
236   Ветка ARMeshClassificationCeiling
238     Возвращает EARObjectClassification::Ceiling
241   Ветка ARMeshClassificationDoor
243     Возвращает EARObjectClassification::Door
246   Ветка ARMeshClassificationFloor
248     Возвращает EARObjectClassification::Floor
251   Ветка ARMeshClassificationNone
253     Возвращает EARObjectClassification::Unknown
256   Ветка ARMeshClassificationSeat
258     Возвращает EARObjectClassification::Seat
261   Ветка ARMeshClassificationTable
263     Возвращает EARObjectClassification::Table
266   Ветка ARMeshClassificationWall
268     Возвращает EARObjectClassification::Wall
271   Ветка ARMeshClassificationWindow
273     Возвращает EARObjectClassification::Window
277 Возвращает EARObjectClassification::Unknown
```

<a id="sym-590529"></a>

## FAppleARKitConversion::ToARVideoFormat

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 285 · prototype

```
ARVideoFormat * FAppleARKitConversion::ToARVideoFormat(const FARVideoFormat & DesiredFormat,NSArray<ARVideoFormat * > * Formats,bool bUseOptimalFormat)
```

[Разбор связанной реализации](symbols-0591.md#sym-590082)

<a id="sym-590530"></a>

## FAppleARKitConversion::FromARVideoFormat

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 287 · prototype

```
FARVideoFormat FAppleARKitConversion::FromARVideoFormat(ARVideoFormat * Format)
```

[Разбор связанной реализации](symbols-0591.md#sym-590083)

<a id="sym-590531"></a>

## FAppleARKitConversion::FromARVideoFormatArray

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 289 · prototype

```
TArray<FARVideoFormat> FAppleARKitConversion::FromARVideoFormatArray(NSArray<ARVideoFormat * > * Formats)
```

[Разбор связанной реализации](symbols-0591.md#sym-590084)

<a id="sym-590532"></a>

## FAppleARKitConversion::InitImageDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 291 · prototype

```
NSSet * FAppleARKitConversion::InitImageDetection(UARSessionConfig * SessionConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages)
```

[Разбор связанной реализации](symbols-0591.md#sym-590085)

<a id="sym-590533"></a>

## FAppleARKitConversion::GetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 293 · prototype

```
NSArray<ARVideoFormat * > * FAppleARKitConversion::GetSupportedVideoFormats(EARSessionType SessionType)
```

[Разбор связанной реализации](symbols-0591.md#sym-590090)

<a id="sym-590534"></a>

## FAppleARKitConversion::InitImageDetection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 297 · prototype

```
void FAppleARKitConversion::InitImageDetection(UARSessionConfig * SessionConfig,ARImageTrackingConfiguration * ImageConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages)
```

[Разбор связанной реализации](symbols-0591.md#sym-590086)

<a id="sym-590535"></a>

## FAppleARKitConversion::ToAREnvironmentTexturing

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 299 · prototype

```
AREnvironmentTexturing FAppleARKitConversion::ToAREnvironmentTexturing(EAREnvironmentCaptureProbeType CaptureType)
```

[Разбор связанной реализации](symbols-0591.md#sym-590087)

<a id="sym-590536"></a>

## FAppleARKitConversion::ToARWorldMap

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 301 · prototype

```
ARWorldMap * FAppleARKitConversion::ToARWorldMap(const TArray<uint8> & WorldMapData,TOptional<FTransform> & AlignmentTransform)
```

[Разбор связанной реализации](symbols-0591.md#sym-590088)

<a id="sym-590537"></a>

## FAppleARKitConversion::ToARReferenceObjectSet

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 303 · prototype

```
NSSet * FAppleARKitConversion::ToARReferenceObjectSet(const TArray<UARCandidateObject * > & CandidateObjects,TMap<FString,UARCandidateObject * > & CandidateObjectMap)
```

[Разбор связанной реализации](symbols-0591.md#sym-590089)

<a id="sym-590538"></a>

## FAppleARKitConversion::ToARConfiguration

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 306 · prototype

```
ARConfiguration * FAppleARKitConversion::ToARConfiguration(UARSessionConfig * SessionConfig,TMap<FString,UARCandidateImage * > & CandidateImages,TMap<FString,CGImageRef> & ConvertedCandidateImages,TMap<FString,UARCandidateObject * > & CandidateObjects,TOptional<FTransform> & InitialAlignmentTransform)
```

[Разбор связанной реализации](symbols-0591.md#sym-590097)

<a id="sym-590539"></a>

## FAppleARKitConversion::ConfigureSessionTrackingFeatures

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 308 · prototype

```
void FAppleARKitConversion::ConfigureSessionTrackingFeatures(UARSessionConfig * SessionConfig,ARConfiguration * SessionConfiguration)
```

[Разбор связанной реализации](symbols-0591.md#sym-590098)

<a id="sym-590540"></a>

## FAppleARKitConversion::IsSessionTrackingFeatureSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 315 · prototype

```
bool FAppleARKitConversion::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature)
```

[Разбор связанной реализации](symbols-0591.md#sym-590099)

Комментарий исходника

```
Helper function to check if a particular session feature is supported with the specified session type
```

<a id="sym-590541"></a>

## FAppleARKitConversion::IsSceneReconstructionSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 316 · prototype

```
bool FAppleARKitConversion::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod)
```

[Разбор связанной реализации](symbols-0591.md#sym-590100)

<a id="sym-590542"></a>

## FAppleARKitConversion::IsSessionTrackingFeatureSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 318 · function

```
bool FAppleARKitConversion::IsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 318–318

```
318 Возвращает false
```

<a id="sym-590543"></a>

## FAppleARKitConversion::IsSceneReconstructionSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 319 · function

```
bool FAppleARKitConversion::IsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 319–319

```
319 Возвращает false
```

<a id="sym-590544"></a>

## FAppleARKitConversion::ToGeoTrackingState

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 323 · prototype

```
EARGeoTrackingState FAppleARKitConversion::ToGeoTrackingState(ARGeoTrackingState InState)
```

[Разбор связанной реализации](symbols-0591.md#sym-590028)

<a id="sym-590545"></a>

## FAppleARKitConversion::ToGeoTrackingStateReason

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 324 · prototype

```
EARGeoTrackingStateReason FAppleARKitConversion::ToGeoTrackingStateReason(ARGeoTrackingStateReason InReason)
```

[Разбор связанной реализации](symbols-0591.md#sym-590029)

<a id="sym-590546"></a>

## FAppleARKitConversion::ToGeoTrackingAccuracy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 325 · prototype

```
EARGeoTrackingAccuracy FAppleARKitConversion::ToGeoTrackingAccuracy(ARGeoTrackingAccuracy InAccuracy)
```

[Разбор связанной реализации](symbols-0591.md#sym-590030)

<a id="sym-590547"></a>

## FAppleARKitConversion::ToAltitudeSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 326 · prototype

```
EARAltitudeSource FAppleARKitConversion::ToAltitudeSource(ARAltitudeSource InSource)
```

[Разбор связанной реализации](symbols-0591.md#sym-590031)

<a id="sym-590548"></a>

## FAppleARKitConversion::ToARFrameSemantics

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 330 · prototype

```
ARFrameSemantics FAppleARKitConversion::ToARFrameSemantics(EARSessionTrackingFeature SessionTrackingFeature)
```

[Разбор связанной реализации](symbols-0591.md#sym-590101)

<a id="sym-590549"></a>

## FAppleARKitConversion::ToARPose2D

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 331 · prototype

```
FARPose2D FAppleARKitConversion::ToARPose2D(const ARBody2D * InARPose2D)
```

[Разбор связанной реализации](symbols-0591.md#sym-590103)

<a id="sym-590550"></a>

## FAppleARKitConversion::ToARPose3D

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 332 · prototype

```
FARPose3D FAppleARKitConversion::ToARPose3D(const ARBodyAnchor * InARBodyAnchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590105)

<a id="sym-590551"></a>

## FAppleARKitConversion::ToARPose3D

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 333 · prototype

```
FARPose3D FAppleARKitConversion::ToARPose3D(const ARSkeleton3D * InSkeleton3D,bool bIdentityForUntracked)
```

[Разбор связанной реализации](symbols-0591.md#sym-590104)

<a id="sym-590552"></a>

## FAppleARKitConversion::ToSkeletonDefinition

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 336 · prototype

```
void FAppleARKitConversion::ToSkeletonDefinition(const ARSkeletonDefinition * InARSkeleton,FARSkeletonDefinition & OutSkeletonDefinition)
```

[Разбор связанной реализации](symbols-0591.md#sym-590102)

<a id="sym-590553"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 357 · prototype

```
FAppleARKitAnchorData::FAppleARKitAnchorData()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-590554"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 360 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform)
```

AST · строки 360–366

```
361 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::Anchor ) , AnchorGUID( InAnchorGuid ) , bIsTracked(false)
365 Пустое тело функции.
```

<a id="sym-590555"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 369 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,FVector InCenter,FVector InExtent,EARPlaneOrientation InOrientation)
```

AST · строки 369–377

```
370 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::PlaneAnchor ) , AnchorGUID( InAnchorGuid ) , Center(InCenter) , Extent(InExtent) , Orientation(InOrientation)
376 Пустое тело функции.
```

<a id="sym-590556"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 380 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,FARBlendShapeMap InBlendShapes,TArray<FVector> InFaceVerts,TArray<FVector2D> InFaceUVData,FTransform InLeftEyeTransform,FTransform InRightEyeTransform,FVector InLookAtTarget,const FTimecode & InTimecode,uint32 InFrameRate)
```

AST · строки 380–393

```
381 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::FaceAnchor ) , AnchorGUID( InAnchorGuid ) , BlendShapes( MoveTemp(InBlendShapes) ) , FaceVerts( MoveTemp(InFaceVerts) ) , FaceUVData( MoveTemp(InFaceUVData) ) , LeftEyeTransform( InLeftEyeTransform ) , RightEyeTransform( InRightEyeTransform ) , LookAtTarget( InLookAtTarget ) , Timecode( InTimecode ) , FrameRate( InFrameRate )
392 Пустое тело функции.
```

<a id="sym-590557"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 396 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,EAppleAnchorType InAnchorType,FString InDetectedAnchorName)
```

AST · строки 396–402

```
397 Инициализирует — : Transform( InTransform ) , AnchorType( InAnchorType ) , AnchorGUID( InAnchorGuid ) , DetectedAnchorName( MoveTemp(InDetectedAnchorName) )
401 Пустое тело функции.
```

<a id="sym-590558"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 405 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,FVector InExtent,id<MTLTexture> InProbeTexture)
```

AST · строки 405–412

```
406 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::EnvironmentProbeAnchor ) , AnchorGUID( InAnchorGuid ) , Extent(InExtent) , ProbeTexture(InProbeTexture)
411 Пустое тело функции.
```

<a id="sym-590559"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 415 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,FARPose3D InTrackedPose)
```

AST · строки 415–421

```
416 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::PoseAnchor ) , AnchorGUID( InAnchorGuid ) , TrackedPose( MoveTemp(InTrackedPose) )
420 Пустое тело функции.
```

<a id="sym-590560"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 424 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,FARKitMeshData::MeshDataPtr InMeshData)
```

AST · строки 424–430

```
425 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::MeshAnchor ) , AnchorGUID( InAnchorGuid ) , MeshData( InMeshData )
429 Пустое тело функции.
```

<a id="sym-590561"></a>

## FAppleARKitAnchorData::FAppleARKitAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 433 · function

```
FAppleARKitAnchorData::FAppleARKitAnchorData(FGuid InAnchorGuid,FTransform InTransform,float InLongitude,float InLatitude,float InAltitudeMeters,EARAltitudeSource InAltitudeSource)
```

AST · строки 433–442

```
434 Инициализирует — : Transform( InTransform ) , AnchorType( EAppleAnchorType::GeoAnchor ) , AnchorGUID( InAnchorGuid ) , Longitude( InLongitude ) , Latitude( InLatitude ) , AltitudeMeters( InAltitudeMeters ) , AltitudeSource( InAltitudeSource )
441 Пустое тело функции.
```

<a id="sym-590562"></a>

## ARKitUtil::PinFromComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 498 · function

```
UARPin * ARKitUtil::PinFromComponent(const USceneComponent * Component,const TArray<UARPin * > & InPins)
```

AST · строки 498–509

```
500 Перебор — for (UARPin* Pin : InPins)
502   Если (Pin->GetPinnedComponent() == Component)
504     Возвращает Pin
508 Возвращает nullptr
```

<a id="sym-590563"></a>

## ARKitUtil::PinsFromGeometry

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitConversion.h, строка 511 · function

```
TArray<UARPin * > ARKitUtil::PinsFromGeometry(const UARTrackedGeometry * Geometry,const TArray<UARPin * > & InPins)
```

AST · строки 511–523

```
513 Объявляет — TArray<UARPin*> OutPins;
514 Перебор — for (UARPin* Pin : InPins)
516   Если (Pin->GetTrackedGeometry() == Geometry)
518     Вызывает OutPins.Add(Pin)
522 Возвращает OutPins
```

<a id="sym-590564"></a>

## IAppleARKitFaceSupport::MakeAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 36 · function

```
TArray<TSharedPtr<FAppleARKitAnchorData>> IAppleARKitFaceSupport::MakeAnchorData(NSArray<ARAnchor * > * NewAnchors,const FRotator & AdjustBy,EARFaceTrackingUpdate UpdateSetting)
```

AST · строки 36–36

```
36 Возвращает TArray<TSharedPtr<FAppleARKitAnchorData>>()
```

<a id="sym-590565"></a>

## IAppleARKitFaceSupport::PublishLiveLinkData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 47 · function

```
void IAppleARKitFaceSupport::PublishLiveLinkData(const FGuid & SessionGuid,TSharedPtr<FAppleARKitAnchorData> Anchor)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-590566"></a>

## IAppleARKitFaceSupport::ToARConfiguration

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 55 · function

```
ARConfiguration * IAppleARKitFaceSupport::ToARConfiguration(UARSessionConfig * SessionConfig,UTimecodeProvider * InProvider)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-590567"></a>

## IAppleARKitFaceSupport::DoesSupportFaceAR

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 60 · function

```
bool IAppleARKitFaceSupport::DoesSupportFaceAR()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-590568"></a>

## IAppleARKitFaceSupport::GetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 66 · function

```
NSArray<ARVideoFormat * > * IAppleARKitFaceSupport::GetSupportedVideoFormats() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-590569"></a>

## IAppleARKitFaceSupport::IsARFrameSemanticsSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 73 · function

```
bool IAppleARKitFaceSupport::IsARFrameSemanticsSupported(ARFrameSemantics InSemantics) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-590570"></a>

## IAppleARKitFaceSupport::GetNumberOfTrackedFacesSupported

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 77 · prototype

```
int32 IAppleARKitFaceSupport::GetNumberOfTrackedFacesSupported() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590571"></a>

## IAppleARKitFaceSupport::GetModularFeatureName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitFaceSupport.h, строка 79 · function

```
FName IAppleARKitFaceSupport::GetModularFeatureName()
```

AST · строки 79–83

```
81 Объявляет — static FName FeatureName = FName(TEXT("AppleARKitFaceSupport"));
82 Возвращает FeatureName
```

<a id="sym-590572"></a>

## FARKitMeshData::~FARKitMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 19 · prototype

```
FARKitMeshData::~FARKitMeshData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590121)

<a id="sym-590573"></a>

## FARKitMeshData::ClearAllMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 24 · prototype

```
void FARKitMeshData::ClearAllMeshData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590122)

Комментарий исходника

```
Clears the cached data for all the mesh anchors
```

<a id="sym-590574"></a>

## FARKitMeshData::RemoveMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 27 · prototype

```
void FARKitMeshData::RemoveMeshData(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0591.md#sym-590123)

Комментарий исходника

```
Removes the cached data for a particular mesh anchor, identified by the GUID
```

<a id="sym-590575"></a>

## FARKitMeshData::UpdateMRMesh

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 30 · prototype

```
void FARKitMeshData::UpdateMRMesh(const FTransform & MeshTransform,MeshDataPtr MeshData,UMRMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-0591.md#sym-590124)

Комментарий исходника

```
Updates a MR mesh with the data cached in a particular mesh data object
```

<a id="sym-590576"></a>

## FARKitMeshData::GetMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 33 · prototype

```
MeshDataPtr FARKitMeshData::GetMeshData(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0591.md#sym-590125)

Комментарий исходника

```
Returns the cached data for a particular mesh anchor, identified by the GUID
```

<a id="sym-590577"></a>

## FARKitMeshData::GetClassificationAtLocation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 39 · prototype

```
bool FARKitMeshData::GetClassificationAtLocation(const FVector & InWorldLocation,const FTransform & InLocalToWorldTransform,uint8 & OutClassification,FVector & OutClassificationLocation,float MaxLocationDiff)
```

[Разбор связанной реализации](symbols-0591.md#sym-590126)

Комментарий исходника

```
Gets the object classification for a location in the world space
See UARBlueprintLibrary::GetObjectClassificationAtLocation
```

<a id="sym-590578"></a>

## FARKitMeshData::CacheMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 43 · prototype

```
TSharedPtr<FARKitMeshData,ESPMode::ThreadSafe> FARKitMeshData::CacheMeshData(const FGuid & InGuid,ARMeshAnchor * InMeshAnchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590127)

Комментарий исходника

```
Grabs the data from the incoming mesh anchor and cache it in a data object
```

<a id="sym-590579"></a>

## FARKitMeshData::UpdateMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 46 · prototype

```
void FARKitMeshData::UpdateMeshData(ARMeshAnchor * InMeshAnchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590131)

<a id="sym-590580"></a>

## FARKitMeshData::UpdateMeshData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 47 · prototype

```
void FARKitMeshData::UpdateMeshData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590129)

<a id="sym-590581"></a>

## FARKitMeshData::ClearData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitMeshData.h, строка 48 · prototype

```
void FARKitMeshData::ClearData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590130)

<a id="sym-590582"></a>

## IAppleARKitPoseTrackingLiveLink::PublishLiveLinkData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitPoseTrackingLiveLink.h, строка 28 · function

```
void IAppleARKitPoseTrackingLiveLink::PublishLiveLinkData(TSharedPtr<FAppleARKitAnchorData> Anchor)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-590583"></a>

## IAppleARKitPoseTrackingLiveLink::GetRefPoseTransforms

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitPoseTrackingLiveLink.h, строка 30 · function

```
const TArray<FTransform> * IAppleARKitPoseTrackingLiveLink::GetRefPoseTransforms() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-590584"></a>

## IAppleARKitPoseTrackingLiveLink::GetModularFeatureName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitPoseTrackingLiveLink.h, строка 31 · function

```
FName IAppleARKitPoseTrackingLiveLink::GetModularFeatureName()
```

AST · строки 31–35

```
33 Объявляет — static FName FeatureName = FName(TEXT("AppleARKitPoseTrackingLiveLink"));
34 Возвращает FeatureName
```

<a id="sym-590585"></a>

## UAppleARKitSettings::UAppleARKitSettings

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 43 · function

```
UAppleARKitSettings::UAppleARKitSettings()
```

AST · строки 43–60

```
44 Инициализирует — : bRequireARKitSupport(true) , bFaceTrackingLogData(false) , bFaceTrackingWriteEachFrame(false) , FaceTrackingFileWriterType(EARFaceTrackingFileWriterType::None) , bShouldWriteCameraImagePerFrame(false) , WrittenCameraImageScale(1.f) , WrittenCameraImageQuality(85) , LiveLinkPublishingPort(11111) , DefaultFaceTrackingLiveLinkSubjectName(FName("iPhoneXFaceAR")) , DefaultPoseTrackingLiveLinkSubjectName(FName("PoseTracking")) , DefaultFaceTrackingDirection(EARFaceTrackingDirection::FaceRelative) , bAdjustThreadPrioritiesDuringARSession(false) , GameThreadPriorityOverride(47) , RenderThreadPriorityOverride(45) , ARKitTimecodeProvider(TEXT("/Script/AppleARKit.AppleARKitTimecodeProvider"))
59 Пустое тело функции.
```

<a id="sym-590586"></a>

## UAppleARKitSettings::GetTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 63 · prototype

```
UTimecodeProvider * UAppleARKitSettings::GetTimecodeProvider()
```

[Разбор связанной реализации](symbols-0591.md#sym-590279)

<a id="sym-590587"></a>

## UAppleARKitSettings::CreateFaceTrackingLogDir

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 64 · prototype

```
void UAppleARKitSettings::CreateFaceTrackingLogDir()
```

[Разбор связанной реализации](symbols-0591.md#sym-590280)

<a id="sym-590588"></a>

## UAppleARKitSettings::CreateImageLogDir

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 65 · prototype

```
void UAppleARKitSettings::CreateImageLogDir()
```

[Разбор связанной реализации](symbols-0591.md#sym-590281)

<a id="sym-590589"></a>

## UAppleARKitSettings::GetFaceTrackingLogDir

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 68 · prototype

```
FString UAppleARKitSettings::GetFaceTrackingLogDir()
```

[Разбор связанной реализации](symbols-0591.md#sym-590282)

Комментарий исходника

```
Accessors to the properties
```

<a id="sym-590590"></a>

## UAppleARKitSettings::IsLiveLinkEnabledForFaceTracking

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 69 · prototype

```
bool UAppleARKitSettings::IsLiveLinkEnabledForFaceTracking()
```

[Разбор связанной реализации](symbols-0591.md#sym-590283)

<a id="sym-590591"></a>

## UAppleARKitSettings::IsLiveLinkEnabledForPoseTracking

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 70 · prototype

```
bool UAppleARKitSettings::IsLiveLinkEnabledForPoseTracking()
```

[Разбор связанной реализации](symbols-0591.md#sym-590284)

<a id="sym-590592"></a>

## UAppleARKitSettings::IsFaceTrackingLoggingEnabled

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 71 · prototype

```
bool UAppleARKitSettings::IsFaceTrackingLoggingEnabled()
```

[Разбор связанной реализации](symbols-0591.md#sym-590285)

<a id="sym-590593"></a>

## UAppleARKitSettings::ShouldFaceTrackingLogPerFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 72 · prototype

```
bool UAppleARKitSettings::ShouldFaceTrackingLogPerFrame()
```

[Разбор связанной реализации](symbols-0591.md#sym-590286)

<a id="sym-590594"></a>

## UAppleARKitSettings::GetFaceTrackingFileWriterType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 73 · prototype

```
EARFaceTrackingFileWriterType UAppleARKitSettings::GetFaceTrackingFileWriterType()
```

[Разбор связанной реализации](symbols-0591.md#sym-590287)

<a id="sym-590595"></a>

## UAppleARKitSettings::ShouldWriteCameraImagePerFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 74 · prototype

```
bool UAppleARKitSettings::ShouldWriteCameraImagePerFrame()
```

[Разбор связанной реализации](symbols-0591.md#sym-590288)

<a id="sym-590596"></a>

## UAppleARKitSettings::GetWrittenCameraImageScale

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 75 · prototype

```
float UAppleARKitSettings::GetWrittenCameraImageScale()
```

[Разбор связанной реализации](symbols-0591.md#sym-590289)

<a id="sym-590597"></a>

## UAppleARKitSettings::GetWrittenCameraImageQuality

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 76 · prototype

```
int32 UAppleARKitSettings::GetWrittenCameraImageQuality()
```

[Разбор связанной реализации](symbols-0591.md#sym-590290)

<a id="sym-590598"></a>

## UAppleARKitSettings::GetWrittenCameraImageRotation

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 77 · prototype

```
ETextureRotationDirection UAppleARKitSettings::GetWrittenCameraImageRotation()
```

[Разбор связанной реализации](symbols-0591.md#sym-590291)

<a id="sym-590599"></a>

## UAppleARKitSettings::GetLiveLinkPublishingPort

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 78 · prototype

```
int32 UAppleARKitSettings::GetLiveLinkPublishingPort()
```

[Разбор связанной реализации](symbols-0591.md#sym-590292)

<a id="sym-590600"></a>

## UAppleARKitSettings::GetFaceTrackingLiveLinkSubjectName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 79 · prototype

```
FName UAppleARKitSettings::GetFaceTrackingLiveLinkSubjectName()
```

[Разбор связанной реализации](symbols-0591.md#sym-590293)

<a id="sym-590601"></a>

## UAppleARKitSettings::GetPoseTrackingLiveLinkSubjectName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 80 · prototype

```
FName UAppleARKitSettings::GetPoseTrackingLiveLinkSubjectName()
```

[Разбор связанной реализации](symbols-0591.md#sym-590294)

<a id="sym-590602"></a>

## UAppleARKitSettings::GetFaceTrackingDirection

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 81 · prototype

```
EARFaceTrackingDirection UAppleARKitSettings::GetFaceTrackingDirection()
```

[Разбор связанной реализации](symbols-0591.md#sym-590295)

<a id="sym-590603"></a>

## UAppleARKitSettings::ShouldAdjustThreadPriorities

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 82 · prototype

```
bool UAppleARKitSettings::ShouldAdjustThreadPriorities()
```

[Разбор связанной реализации](symbols-0591.md#sym-590296)

<a id="sym-590604"></a>

## UAppleARKitSettings::GetGameThreadPriorityOverride

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 83 · prototype

```
int32 UAppleARKitSettings::GetGameThreadPriorityOverride()
```

[Разбор связанной реализации](symbols-0591.md#sym-590297)

<a id="sym-590605"></a>

## UAppleARKitSettings::GetRenderThreadPriorityOverride

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 84 · prototype

```
int32 UAppleARKitSettings::GetRenderThreadPriorityOverride()
```

[Разбор связанной реализации](symbols-0591.md#sym-590298)

<a id="sym-590606"></a>

## UAppleARKitSettings::Exec_Runtime

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitSettings.h, строка 88 · prototype

```
bool UAppleARKitSettings::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0591.md#sym-590299)

Комментарий исходника

```
~ FSelfRegisteringExec
```

<a id="sym-590607"></a>

## UAppleARKitTextureCameraImage::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 41 · prototype

```
void UAppleARKitTextureCameraImage::BeginDestroy()
```

[Разбор связанной реализации](symbols-0591.md#sym-590403)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-590608"></a>

## UAppleARKitTextureCameraImage::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 42 · prototype

```
FTextureResource * UAppleARKitTextureCameraImage::CreateResource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590402)

<a id="sym-590609"></a>

## UAppleARKitTextureCameraImage::GetMaterialType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 43 · function

```
EMaterialValueType UAppleARKitTextureCameraImage::GetMaterialType() const
```

AST · строки 43–43

```
43 Возвращает MCT_Texture2D
```

<a id="sym-590610"></a>

## UAppleARKitTextureCameraImage::GetTextureType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 46 · function

```
EAppleTextureType UAppleARKitTextureCameraImage::GetTextureType() const
```

AST · строки 46–46

```
46 Возвращает EAppleTextureType::PixelBuffer
```

<a id="sym-590611"></a>

## UAppleARKitTextureCameraImage::UpdateCameraImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 49 · prototype

```
void UAppleARKitTextureCameraImage::UpdateCameraImage(float InTimestamp,CVPixelBufferRef InCameraImage,EPixelFormat InPixelFormat,const CFStringRef ColorSpace=kCGColorSpaceGenericRGBLinear,FImageBlurParams BlurParams={})
```

[Разбор связанной реализации](symbols-0591.md#sym-590404)

<a id="sym-590612"></a>

## UAppleARKitTextureCameraImage::GetCameraImage

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 52 · function

```
CVPixelBufferRef UAppleARKitTextureCameraImage::GetCameraImage() const
```

AST · строки 52–52

```
52 Возвращает CameraImage
```

<a id="sym-590613"></a>

## UAppleARKitTextureCameraImage::GetPixelBuffer

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 55 · function

```
CVPixelBufferRef UAppleARKitTextureCameraImage::GetPixelBuffer() const
```

AST · строки 55–55

```
55 Возвращает CameraImage
```

<a id="sym-590614"></a>

## UAppleARKitTextureCameraDepth::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 72 · prototype

```
void UAppleARKitTextureCameraDepth::BeginDestroy()
```

[Разбор связанной реализации](symbols-0591.md#sym-590407)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-590615"></a>

## UAppleARKitTextureCameraDepth::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 73 · prototype

```
FTextureResource * UAppleARKitTextureCameraDepth::CreateResource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590406)

<a id="sym-590616"></a>

## UAppleARKitTextureCameraDepth::GetMaterialType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 74 · function

```
EMaterialValueType UAppleARKitTextureCameraDepth::GetMaterialType() const
```

AST · строки 74–74

```
74 Возвращает MCT_TextureExternal
```

<a id="sym-590617"></a>

## UAppleARKitTextureCameraDepth::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 79 · prototype

```
void UAppleARKitTextureCameraDepth::Init(float InTimestamp,AVDepthData * InCameraDepth)
```

[Разбор связанной реализации](symbols-0591.md#sym-590408)

Комментарий исходника

```
Sets any initialization data
```

<a id="sym-590618"></a>

## UAppleARKitTextureCameraDepth::GetCameraDepth

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 84 · function

```
AVDepthData * UAppleARKitTextureCameraDepth::GetCameraDepth()
```

AST · строки 84–84

```
84 Возвращает CameraDepth
```

<a id="sym-590619"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 102 · prototype

```
void UAppleARKitEnvironmentCaptureProbeTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0591.md#sym-590420)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-590620"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 103 · prototype

```
FTextureResource * UAppleARKitEnvironmentCaptureProbeTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590419)

<a id="sym-590621"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::GetMaterialType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 104 · function

```
EMaterialValueType UAppleARKitEnvironmentCaptureProbeTexture::GetMaterialType() const
```

AST · строки 104–104

```
104 Возвращает MCT_TextureExternal
```

<a id="sym-590622"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::GetTextureType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 107 · function

```
EAppleTextureType UAppleARKitEnvironmentCaptureProbeTexture::GetTextureType() const
```

AST · строки 107–107

```
107 Возвращает EAppleTextureType::MetalTexture
```

<a id="sym-590623"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 111 · prototype

```
void UAppleARKitEnvironmentCaptureProbeTexture::Init(float InTimestamp,id<MTLTexture> InEnvironmentTexture)
```

[Разбор связанной реализации](symbols-0591.md#sym-590410)

Комментарий исходника

```
Sets any initialization data
```

<a id="sym-590624"></a>

## UAppleARKitEnvironmentCaptureProbeTexture::GetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 114 · function

```
id<MTLTexture> UAppleARKitEnvironmentCaptureProbeTexture::GetMetalTexture() const
```

AST · строки 114–114

```
114 Возвращает MetalTexture
```

<a id="sym-590625"></a>

## UAppleARKitOcclusionTexture::BeginDestroy

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 132 · prototype

```
void UAppleARKitOcclusionTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0591.md#sym-590422)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-590626"></a>

## UAppleARKitOcclusionTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 133 · prototype

```
FTextureResource * UAppleARKitOcclusionTexture::CreateResource()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0591.md#sym-590425) · [вариант 2](symbols-0591.md#sym-590426)

<a id="sym-590627"></a>

## UAppleARKitOcclusionTexture::GetMaterialType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 134 · function

```
EMaterialValueType UAppleARKitOcclusionTexture::GetMaterialType() const
```

AST · строки 134–134

```
134 Возвращает MCT_Texture2D
```

<a id="sym-590628"></a>

## UAppleARKitOcclusionTexture::GetTextureType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 137 · function

```
EAppleTextureType UAppleARKitOcclusionTexture::GetTextureType() const
```

AST · строки 137–137

```
137 Возвращает EAppleTextureType::MetalTexture
```

<a id="sym-590629"></a>

## UAppleARKitOcclusionTexture::SetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 140 · prototype

```
void UAppleARKitOcclusionTexture::SetMetalTexture(float InTimestamp,id<MTLTexture> InMetalTexture,EPixelFormat PixelFormat,const CFStringRef ColorSpace=kCGColorSpaceGenericRGBLinear)
```

[Разбор связанной реализации](symbols-0591.md#sym-590423)

<a id="sym-590630"></a>

## UAppleARKitOcclusionTexture::GetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 143 · prototype

```
id<MTLTexture> UAppleARKitOcclusionTexture::GetMetalTexture() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590424)

Комментарий исходника

```
IAppleImageInterface interface implementation
```

<a id="sym-590631"></a>

## UAppleARKitCameraVideoTexture::CreateResource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 160 · prototype

```
FTextureResource * UAppleARKitCameraVideoTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590440)

Комментарий исходника

```
UTexture interface implementation
```

<a id="sym-590632"></a>

## UAppleARKitCameraVideoTexture::GetMaterialType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 161 · function

```
EMaterialValueType UAppleARKitCameraVideoTexture::GetMaterialType() const
```

AST · строки 161–161

```
161 Возвращает MCT_Texture2D
```

<a id="sym-590633"></a>

## UAppleARKitCameraVideoTexture::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 164 · prototype

```
void UAppleARKitCameraVideoTexture::Init()
```

[Разбор связанной реализации](symbols-0591.md#sym-590442)

<a id="sym-590634"></a>

## UAppleARKitCameraVideoTexture::UpdateFrame

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 165 · prototype

```
void UAppleARKitCameraVideoTexture::UpdateFrame(const FAppleARKitFrame & InFrame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590443)

<a id="sym-590635"></a>

## UAppleARKitCameraVideoTexture::GetTextureType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 167 · function

```
EAppleTextureType UAppleARKitCameraVideoTexture::GetTextureType() const
```

AST · строки 167–167

```
167 Возвращает EAppleTextureType::MetalTexture
```

<a id="sym-590636"></a>

## UAppleARKitCameraVideoTexture::GetMetalTexture

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/Public/AppleARKitTextures.h, строка 170 · prototype

```
id<MTLTexture> UAppleARKitCameraVideoTexture::GetMetalTexture() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590445)

<a id="sym-590637"></a>

## FAppleARKitPoseTrackingLiveLink::FAppleARKitPoseTrackingLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.cpp, строка 9 · function

```
FAppleARKitPoseTrackingLiveLink::FAppleARKitPoseTrackingLiveLink()
```

AST · строки 9–12

```
9 Инициализирует — : LocalDeviceId(FName(*FPlatformMisc::GetDeviceId()))
11 Пустое тело функции.
```

<a id="sym-590638"></a>

## FAppleARKitPoseTrackingLiveLink::~FAppleARKitPoseTrackingLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.cpp, строка 14 · function

```
FAppleARKitPoseTrackingLiveLink::~FAppleARKitPoseTrackingLiveLink()
```

AST · строки 14–18

```
17 Вызывает check(IsEngineExitRequested())
```

<a id="sym-590639"></a>

## FAppleARKitPoseTrackingLiveLink::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.cpp, строка 20 · function

```
void FAppleARKitPoseTrackingLiveLink::Init()
```

AST · строки 20–23

```
22 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-590640"></a>

## FAppleARKitPoseTrackingLiveLink::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.cpp, строка 25 · function

```
void FAppleARKitPoseTrackingLiveLink::Shutdown()
```

AST · строки 25–28

```
27 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-590641"></a>

## FAppleARKitPoseTrackingLiveLink::PublishLiveLinkData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.cpp, строка 31 · function

```
void FAppleARKitPoseTrackingLiveLink::PublishLiveLinkData(TSharedPtr<FAppleARKitAnchorData> Anchor)
```

AST · строки 31–49

```
33 Объявляет — static bool bNeedsInit = true;
34 Если (bNeedsInit)
36   Записывает в bNeedsInit значение false
38   Если (GetMutableDefault<UAppleARKitSettings>()->IsLiveLinkEnabledForPoseTracking())
40     Записывает в LiveLinkSource значение FAppleARKitPoseTrackingLiveLinkSourceFactory::CreateLiveLinkSource()
44 Если (LiveLinkSource.IsValid())
46   Записывает в PoseTrackingLiveLinkSubjectName значение GetMutableDefault<UAppleARKitSettings>()->GetPoseTrackingLiveLinkSubjectName()
47   Вызывает LiveLinkSource->UpdateLiveLink(PoseTrackingLiveLinkSubjectName, Anchor->Timecode, Anchor->FrameRate, Anchor->TrackedPose, *FAppleARKitAnchorData::BodyRefPose, LocalDeviceId)
```

<a id="sym-590642"></a>

## FAppleARKitPoseTrackingLiveLink::GetRefPoseTransforms

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.cpp, строка 52 · function

```
const TArray<FTransform> * FAppleARKitPoseTrackingLiveLink::GetRefPoseTransforms() const
```

AST · строки 52–60

```
54 Если (LiveLinkSource.IsValid())
56   Возвращает LiveLinkSource->GetRefPoseTransforms()
59 Возвращает nullptr
```

<a id="sym-590643"></a>

## FAppleARKitPoseTrackingLiveLink::FAppleARKitPoseTrackingLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.h, строка 16 · prototype

```
FAppleARKitPoseTrackingLiveLink::FAppleARKitPoseTrackingLiveLink()
```

[Разбор связанной реализации](symbols-0591.md#sym-590637)

<a id="sym-590644"></a>

## FAppleARKitPoseTrackingLiveLink::~FAppleARKitPoseTrackingLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.h, строка 17 · prototype

```
FAppleARKitPoseTrackingLiveLink::~FAppleARKitPoseTrackingLiveLink()
```

[Разбор связанной реализации](symbols-0591.md#sym-590638)

<a id="sym-590645"></a>

## FAppleARKitPoseTrackingLiveLink::Init

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.h, строка 19 · prototype

```
void FAppleARKitPoseTrackingLiveLink::Init()
```

[Разбор связанной реализации](symbols-0591.md#sym-590639)

<a id="sym-590646"></a>

## FAppleARKitPoseTrackingLiveLink::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.h, строка 20 · prototype

```
void FAppleARKitPoseTrackingLiveLink::Shutdown()
```

[Разбор связанной реализации](symbols-0591.md#sym-590640)

<a id="sym-590647"></a>

## FAppleARKitPoseTrackingLiveLink::PublishLiveLinkData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.h, строка 25 · prototype

```
void FAppleARKitPoseTrackingLiveLink::PublishLiveLinkData(TSharedPtr<FAppleARKitAnchorData> Anchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590641)

Комментарий исходника

```
~IAppleARKitPoseTrackingLiveLink
```

<a id="sym-590648"></a>

## FAppleARKitPoseTrackingLiveLink::GetRefPoseTransforms

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkImpl.h, строка 31 · prototype

```
const TArray<FTransform> * FAppleARKitPoseTrackingLiveLink::GetRefPoseTransforms() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590642)

Комментарий исходника

```
~IAppleARKitPoseTrackingLiveLink
```

<a id="sym-590649"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FAppleARKitPoseTrackingLiveLinkModule,AppleARKitPoseTrackingLiveLink)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-590650"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogAppleARKitPoseTracking)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-590651"></a>

## FAppleARKitPoseTrackingLiveLinkModule::StartupModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 19 · function

```
void FAppleARKitPoseTrackingLiveLinkModule::StartupModule()
```

AST · строки 19–31

```
21 Вызывает ensureMsgf(FModuleManager::Get().LoadModule("AppleARKit"), TEXT("ARKitPoseTrackingLiveLink depends on the AppleARKit module."))
23 Записывает в PoseTrackingLiveLinkInstance значение MakeShared<FAppleARKitPoseTrackingLiveLink, ESPMode::ThreadSafe>()
24 Вызывает PoseTrackingLiveLinkInstance->Init()
26 Объявляет — FQuat AppleForward = FVector(-1, 0, 0).ToOrientationQuat();
27 Объявляет — FQuat MeshForward = FVector(0, 1, 0).ToOrientationQuat();
27 Операция — ;
28 Объявляет — const auto AppleSpaceToMeshSpace = FTransform(AppleForward).Inverse() * FTransform(MeshForward);
30 Вызывает IModularFeatures::Get().RegisterModularFeature(IARLiveLinkRetargetingLogic::GetModularFeatureName(), this)
```

<a id="sym-590652"></a>

## FAppleARKitPoseTrackingLiveLinkModule::ShutdownModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 33 · function

```
void FAppleARKitPoseTrackingLiveLinkModule::ShutdownModule()
```

AST · строки 33–39

```
35 Вызывает IModularFeatures::Get().UnregisterModularFeature(IARLiveLinkRetargetingLogic::GetModularFeatureName(), this)
37 Вызывает PoseTrackingLiveLinkInstance->Shutdown()
38 Записывает в PoseTrackingLiveLinkInstance значение nullptr
```

<a id="sym-590653"></a>

## GetRefMeshBoneToComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 41 · function

```
FTransform GetRefMeshBoneToComponent(const FCompactPose & OutPose,int BoneIndex)
```

AST · строки 41–59

```
43 Объявляет — FTransform Transform = FTransform::Identity;
44 Цикл с условием — while (BoneIndex >= 0)
46   Объявляет — FCompactPoseBoneIndex CPIndex = OutPose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(BoneIndex));
47   Если (CPIndex != INDEX_NONE)
49     Обновляет Transform операцией *= с OutPose.GetRefPose(CPIndex)
50     Записывает в BoneIndex значение OutPose.GetBoneContainer().GetParentBoneIndex(BoneIndex)
52   Иначе
54     Выходит из ближайшего цикла или switch — break;
58 Возвращает Transform
```

<a id="sym-590654"></a>

## GetAppleBoneToComponentTransform

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 61 · function

```
FTransform GetAppleBoneToComponentTransform(const TArray<int> & ParentIndices,const TArray<FTransform> & Transforms,int BoneIndex)
```

AST · строки 61–73

```
63 Объявляет — FTransform BoneToComponent = FTransform::Identity;
65 Объявляет — int Index = BoneIndex;
66 Цикл с условием — while (Index >= 0)
68   Обновляет BoneToComponent операцией *= с Transforms[Index]
69   Записывает в Index значение ParentIndices[Index]
72 Возвращает BoneToComponent
```

<a id="sym-590655"></a>

## GetAppleBoneToComponentTransformFromFrameData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 75 · function

```
FTransform GetAppleBoneToComponentTransformFromFrameData(const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,int BoneIndex)
```

AST · строки 75–78

```
77 Возвращает GetAppleBoneToComponentTransform(InSkeletonData->GetBoneParents(), InFrameData->Transforms, BoneIndex)
```

<a id="sym-590656"></a>

## GetAppleBoneToComponentTransformFromRefSkeleton

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 80 · function

```
FTransform GetAppleBoneToComponentTransformFromRefSkeleton(const FLiveLinkSkeletonStaticData * InSkeletonData,int BoneIndex)
```

AST · строки 80–93

```
82 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
83 Если (ModularFeatures.IsModularFeatureAvailable(IAppleARKitPoseTrackingLiveLink::GetModularFeatureName()))
85   Объявляет — IAppleARKitPoseTrackingLiveLink* BodyTrackLiveLink = &IModularFeatures::Get().GetModularFeature<IAppleARKitPoseTrackingLiveLink>(IAppleARKitPoseTrackingLiveLink::GetModularFeatureName());
86   Если (auto RefTransforms = BodyTrackLiveLink->GetRefPoseTransforms())
88     Возвращает GetAppleBoneToComponentTransform(InSkeletonData->GetBoneParents(), *RefTransforms, BoneIndex)
92 Возвращает FTransform::Identity
```

<a id="sym-590657"></a>

## FAppleARKitPoseTrackingLiveLinkModule::BuildPoseFromAnimationData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.cpp, строка 95 · function

```
void FAppleARKitPoseTrackingLiveLinkModule::BuildPoseFromAnimationData(const UARLiveLinkRetargetAsset & SourceAsset,float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

AST · строки 95–171

```
98 Вызывает check(InSkeletonData)
99 Вызывает check(InFrameData)
102 Объявляет — const TArray<FName>& AppleARKitBoneNames = InSkeletonData->GetBoneNames();
104 Объявляет — TArray<FName, TMemStackAllocator<>> MeshBoneNames;
105 Вызывает MeshBoneNames.Reserve(AppleARKitBoneNames.Num())
107 Объявляет — TArray<FTransform> MeshBoneToComponents;
108 Объявляет — const auto MeshBoneNum = OutPose.GetBoneContainer().GetReferenceSkeleton().GetNum();
109 Вызывает MeshBoneToComponents.Reserve(MeshBoneNum)
110 Цикл — for (auto i = 0; i < MeshBoneNum; ++i)
112   Вызывает MeshBoneToComponents.Emplace(GetRefMeshBoneToComponent(OutPose, i))
115 Перебор — for (const FName& AppleARKitBoneName : AppleARKitBoneNames)
117   Объявляет — const FName MeshBoneName = SourceAsset.GetRemappedBoneName(AppleARKitBoneName);
118   Вызывает MeshBoneNames.Add(MeshBoneName)
121 Объявляет — const FQuat ApplyARKitForwardDir = SourceAsset.ARKitPoseTrackingConfig.HumanForward.ToOrientationQuat();
122 Объявляет — const FQuat MeshForwardDir = SourceAsset.ARKitPoseTrackingConfig.MeshForward.ToOrientationQuat();
123 Объявляет — const auto AppleSpaceToMeshSpace = FTransform(ApplyARKitForwardDir).Inverse() * FTransform(MeshForwardDir);
125 Цикл — for (auto AppleBoneIndex = 0; AppleBoneIndex < MeshBoneNames.Num(); ++AppleBoneIndex)
129   Объявляет — const auto& MeshBoneName = MeshBoneNames[AppleBoneIndex];
130   Объявляет — const auto MeshBoneIndex = OutPose.GetBoneContainer().GetPoseBoneIndexForBoneName(MeshBoneName);
131   Если (MeshBoneIndex != INDEX_NONE)
133     Объявляет — const auto AppleARKitBoneToComponent_Ref = GetAppleBoneToComponentTransformFromRefSkeleton(InSkeletonData, AppleBoneIndex);
134     Объявляет — const auto AppleARKitBoneToComponent = GetAppleBoneToComponentTransformFromFrameData(InSkeletonData, InFrameData, AppleBoneIndex);
137     Объявляет — const auto VectorOffset = AppleARKitBoneToComponent.GetTranslation() - AppleARKitBoneToComponent_Ref.GetTranslation();
138     Объявляет — const auto RotationOffset = AppleARKitBoneToComponent.GetRotation() * AppleARKitBoneToComponent_Ref.GetRotation().Inverse();
141     Объявляет — const auto MeshBoneToComponent_Ref = GetRefMeshBoneToComponent(OutPose, MeshBoneIndex);
143     Объявляет — const auto MeshBoneToComponent_Ref_InAppleSpace = MeshBoneToComponent_Ref * AppleSpaceToMeshSpace.Inverse();
145     Объявляет — const auto MeshBoneToComponent_Ref_InAppleSpace_WithOffset = FTransform(RotationOffset * MeshBoneToComponent_Ref_InAppleSpace.GetRotation() , VectorOffset + MeshBoneToComponent_Ref_InAppleSpace.GetTranslation() , MeshBoneToComponent_Ref_InAppleSpace.GetScale3D());
149     Объявляет — const auto MeshBoneToComponent = MeshBoneToComponent_Ref_InAppleSpace_WithOffset * AppleSpaceToMeshSpace;
152     Записывает в MeshBoneToComponents[MeshBoneIndex] значение MeshBoneToComponent
156 Перебор — for (const auto& MeshBoneName : MeshBoneNames)
158   Объявляет — const auto MeshBoneIndex = OutPose.GetBoneContainer().GetPoseBoneIndexForBoneName(MeshBoneName);
159   Если (MeshBoneIndex != INDEX_NONE)
161     Объявляет — const auto MeshParentBoneIndex = OutPose.GetBoneContainer().GetParentBoneIndex(MeshBoneIndex);
162     Объявляет — FCompactPoseBoneIndex CPIndex = OutPose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
163     Если (CPIndex != INDEX_NONE)
165       Записывает в OutPose[CPIndex] значение MeshParentBoneIndex != INDEX_NONE ? MeshBoneToComponents[MeshBoneIndex] * MeshBoneToComponents[MeshParentBoneIndex].Inverse() : MeshBoneToComponents[MeshBoneIndex]
```

<a id="sym-590658"></a>

## FAppleARKitPoseTrackingLiveLinkModule::StartupModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.h, строка 13 · prototype

```
void FAppleARKitPoseTrackingLiveLinkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0591.md#sym-590651)

<a id="sym-590659"></a>

## FAppleARKitPoseTrackingLiveLinkModule::ShutdownModule

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.h, строка 15 · prototype

```
void FAppleARKitPoseTrackingLiveLinkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0591.md#sym-590652)

<a id="sym-590660"></a>

## FAppleARKitPoseTrackingLiveLinkModule::BuildPoseFromAnimationData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.h, строка 18 · prototype

```
void FAppleARKitPoseTrackingLiveLinkModule::BuildPoseFromAnimationData(const UARLiveLinkRetargetAsset & SourceAsset,float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-0591.md#sym-590657)

Комментарий исходника

```
Implements IARLiveLinkRetargetingLogic
```

<a id="sym-590661"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkModule.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAppleARKitPoseTracking,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-590662"></a>

## UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.cpp, строка 10 · function

```
UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–69

```
11 Инициализирует — : Super(ObjectInitializer)
14 Записывает в AppleARKitBoneNamesToMeshBoneNames значение { {TEXT("hips_joint"), TEXT("pelvis")}, {TEXT("spine_2_joint"), TEXT("spine_01")}, {TEXT("spine_4_joint"), TEXT("spine_02")}, {TEXT("spine_7_joint"), TEXT("spine_03")}, {TEXT("left_shoulder_1_joint"), TEXT("clavicle_l")}, {TEXT("left_arm_joint"), TEXT("upperarm_l")}, {TEXT("left_forearm_joint"), TEXT("lowerarm_l")}, {TEXT("left_hand_joint"), TEXT("hand_l")}, {TEXT("left_handIndex_1_joint"), TEXT("index_01_l")}, {TEXT("left_handIndex_2_joint"), TEXT("index_02_l")}, {TEXT("left_handIndex_3_joint"), TEXT("index_03_l")}, {TEXT("left_handMid_1_joint"), TEXT("middle_01_l")}, {TEXT("left_handMid_2_joint"), TEXT("middle_02_l")}, {TEXT("left_handMid_3_joint"), TEXT("middle_03_l")}, {TEXT("left_handPinky_1_joint"), TEXT("pinky_01_l")}, {TEXT("left_handPinky_2_joint"), TEXT("pinky_02_l")}, {TEXT("left_handPinky_3_joint"), TEXT("pinky_03_l")}, {TEXT("left_handRing_1_joint"), TEXT("ring_01_l")}, {TEXT("left_handRing_2_joint"), TEXT("ring_02_l")}, {TEXT("left_handRing_3_joint"), TEXT("ring_03_l")}, {TEXT("left_handThumbStart_joint"), TEXT("thumb_01_l")}, {TEXT("left_handThumb_1_joint"), TEXT("thumb_02_l")}, {TEXT("left_handThumb_2_joint"), TEXT("thumb_03_l")}, {TEXT("right_shoulder_1_joint"), TEXT("clavicle_r")}, {TEXT("right_arm_joint"), TEXT("upperarm_r")}, {TEXT("right_forearm_joint"), TEXT("lowerarm_r")}, {TEXT("right_hand_joint"), TEXT("hand_r")}, {TEXT("right_handIndex_1_joint"), TEXT("index_01_r")}, {TEXT("right_handIndex_2_joint"), TEXT("index_02_r")}, {TEXT("right_handIndex_3_joint"), TEXT("index_03_r")}, {TEXT("right_handMid_1_joint"), TEXT("middle_01_r")}, {TEXT("right_handMid_2_joint"), TEXT("middle_02_r")}, {TEXT("right_handMid_3_joint"), TEXT("middle_03_r")}, {TEXT("right_handPinky_1_joint"), TEXT("pinky_01_r")}, {TEXT("right_handPinky_2_joint"), TEXT("pinky_02_r")}, {TEXT("right_handPinky_3_joint"), TEXT("pinky_03_r")}, {TEXT("right_handRing_1_joint"), TEXT("ring_01_r")}, {TEXT("right_handRing_2_joint"), TEXT("ring_02_r")}, {TEXT("right_handRing_3_joint"), TEXT("ring_03_r")}, {TEXT("right_handThumbStart_joint"), TEXT("thumb_01_r")}, {TEXT("right_handThumb_1_joint"), TEXT("thumb_02_r")}, {TEXT("right_handThumb_2_joint"), TEXT("thumb_03_r")}, {TEXT("neck_1_joint"), TEXT("neck_01")}, {TEXT("head_joint"), TEXT("head")}, {TEXT("left_upLeg_joint"), TEXT("thigh_l")}, {TEXT("left_leg_joint"), TEXT("calf_l")}, {TEXT("left_foot_joint"), TEXT("foot_l")}, {TEXT("left_toes_joint"), TEXT("ball_l")}, {TEXT("right_upLeg_joint"), TEXT("thigh_r")}, {TEXT("right_leg_joint"), TEXT("calf_r")}, {TEXT("right_foot_joint"), TEXT("foot_r")}, {TEXT("right_toes_joint"), TEXT("ball_r")} }
```

<a id="sym-590663"></a>

## GetRefMeshBoneToComponent

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.cpp, строка 71 · prototype

```
FTransform GetRefMeshBoneToComponent(const FCompactPose & OutPose,int BoneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-590664"></a>

## GetAppleBoneToComponentTransformFromRefSkeleton

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.cpp, строка 72 · prototype

```
FTransform GetAppleBoneToComponentTransformFromRefSkeleton(const FLiveLinkSkeletonStaticData * InSkeletonData,int BoneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-590665"></a>

## GetAppleBoneToComponentTransformFromFrameData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.cpp, строка 73 · prototype

```
FTransform GetAppleBoneToComponentTransformFromFrameData(const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,int BoneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-590666"></a>

## UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.cpp, строка 75 · function

```
void UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

AST · строки 75–150

```
77 Вызывает check(InSkeletonData)
78 Вызывает check(InFrameData)
81 Объявляет — const TArray<FName>& AppleARKitBoneNames = InSkeletonData->GetBoneNames();
83 Объявляет — TArray<FName, TMemStackAllocator<>> MeshBoneNames;
84 Вызывает MeshBoneNames.Reserve(AppleARKitBoneNames.Num())
86 Объявляет — TArray<FTransform> MeshBoneToComponents;
87 Объявляет — const auto MeshBoneNum = OutPose.GetBoneContainer().GetReferenceSkeleton().GetNum();
88 Вызывает MeshBoneToComponents.Reserve(MeshBoneNum)
89 Цикл — for (auto i = 0; i < MeshBoneNum; ++i)
91   Вызывает MeshBoneToComponents.Emplace(GetRefMeshBoneToComponent(OutPose, i))
94 Перебор — for (const FName& AppleARKitBoneName : AppleARKitBoneNames)
96   Объявляет — const FName MeshBoneName = GetRemappedBoneName(AppleARKitBoneName);
97   Вызывает MeshBoneNames.Add(MeshBoneName)
100 Объявляет — const FQuat ApplyARKitForwardDir = AppleARKitHumanForward.ToOrientationQuat();
101 Объявляет — const FQuat MeshForwardDir = MeshForward.ToOrientationQuat();
102 Объявляет — const auto AppleSpaceToMeshSpace = FTransform(ApplyARKitForwardDir).Inverse() * FTransform(MeshForwardDir);
104 Цикл — for (auto AppleBoneIndex = 0; AppleBoneIndex < MeshBoneNames.Num(); ++AppleBoneIndex)
108   Объявляет — const auto& MeshBoneName = MeshBoneNames[AppleBoneIndex];
109   Объявляет — const auto MeshBoneIndex = OutPose.GetBoneContainer().GetPoseBoneIndexForBoneName(MeshBoneName);
110   Если (MeshBoneIndex != INDEX_NONE)
112     Объявляет — const auto AppleARKitBoneToComponent_Ref = GetAppleBoneToComponentTransformFromRefSkeleton(InSkeletonData, AppleBoneIndex);
113     Объявляет — const auto AppleARKitBoneToComponent = GetAppleBoneToComponentTransformFromFrameData(InSkeletonData, InFrameData, AppleBoneIndex);
116     Объявляет — const auto VectorOffset = AppleARKitBoneToComponent.GetTranslation() - AppleARKitBoneToComponent_Ref.GetTranslation();
117     Объявляет — const auto RotationOffset = AppleARKitBoneToComponent.GetRotation() * AppleARKitBoneToComponent_Ref.GetRotation().Inverse();
120     Объявляет — const auto MeshBoneToComponent_Ref = GetRefMeshBoneToComponent(OutPose, MeshBoneIndex);
122     Объявляет — const auto MeshBoneToComponent_Ref_InAppleSpace = MeshBoneToComponent_Ref * AppleSpaceToMeshSpace.Inverse();
124     Объявляет — const auto MeshBoneToComponent_Ref_InAppleSpace_WithOffset = FTransform(RotationOffset * MeshBoneToComponent_Ref_InAppleSpace.GetRotation() , VectorOffset + MeshBoneToComponent_Ref_InAppleSpace.GetTranslation() , MeshBoneToComponent_Ref_InAppleSpace.GetScale3D());
128     Объявляет — const auto MeshBoneToComponent = MeshBoneToComponent_Ref_InAppleSpace_WithOffset * AppleSpaceToMeshSpace;
131     Записывает в MeshBoneToComponents[MeshBoneIndex] значение MeshBoneToComponent
135 Перебор — for (const auto& MeshBoneName : MeshBoneNames)
137   Объявляет — const auto MeshBoneIndex = OutPose.GetBoneContainer().GetPoseBoneIndexForBoneName(MeshBoneName);
138   Если (MeshBoneIndex != INDEX_NONE)
140     Объявляет — const auto MeshParentBoneIndex = OutPose.GetBoneContainer().GetParentBoneIndex(MeshBoneIndex);
141     Объявляет — FCompactPoseBoneIndex CPIndex = OutPose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
142     Если (CPIndex != INDEX_NONE)
144       Записывает в OutPose[CPIndex] значение MeshParentBoneIndex != INDEX_NONE ? MeshBoneToComponents[MeshBoneIndex] * MeshBoneToComponents[MeshParentBoneIndex].Inverse() : MeshBoneToComponents[MeshBoneIndex]
```

<a id="sym-590667"></a>

## UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::GetRemappedBoneName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.cpp, строка 152 · function

```
FName UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::GetRemappedBoneName(FName BoneName) const
```

AST · строки 152–159

```
154 Если (auto Found = AppleARKitBoneNamesToMeshBoneNames.Find(BoneName))
156   Возвращает *Found
158 Возвращает NAME_None
```

<a id="sym-590668"></a>

## UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.h, строка 20 · prototype

```
UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0591.md#sym-590662)

<a id="sym-590669"></a>

## UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.h, строка 21 · prototype

```
void UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-0591.md#sym-590666)

<a id="sym-590670"></a>

## UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::GetRemappedBoneName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkRemapAsset.h, строка 33 · prototype

```
FName UDEPRECATED_AppleARKitPoseTrackingLiveLinkRemapAsset::GetRemappedBoneName(FName BoneName) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590667)

<a id="sym-590671"></a>

## FAppleARKitPoseTrackingLiveLinkSourceFactory::CreateLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 10 · function

```
TSharedPtr<ILiveLinkSourceARKitPoseTracking> FAppleARKitPoseTrackingLiveLinkSourceFactory::CreateLiveLinkSource()
```

AST · строки 10–22

```
12 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
14 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
16   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
17   Объявляет — TSharedPtr <ILiveLinkSourceARKitPoseTracking> Source = MakeShareable(new FAppleARKitPoseTrackingLiveLinkSource());
18   Вызывает LiveLinkClient->AddSource(Source)
19   Возвращает Source
21 Возвращает TSharedPtr<ILiveLinkSourceARKitPoseTracking>()
```

<a id="sym-590672"></a>

## FAppleARKitPoseTrackingLiveLinkSource::FAppleARKitPoseTrackingLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 24 · function

```
FAppleARKitPoseTrackingLiveLinkSource::FAppleARKitPoseTrackingLiveLinkSource()
```

AST · строки 24–29

```
24 Инициализирует — : Client(nullptr) , LastFramePublished(0) , bNewLiveLinkClient(false)
28 Пустое тело функции.
```

<a id="sym-590673"></a>

## FAppleARKitPoseTrackingLiveLinkSource::ReceiveClient

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 31 · function

```
void FAppleARKitPoseTrackingLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 31–37

```
33 Записывает в Client значение InClient
34 Записывает в SourceGuid значение InSourceGuid
36 Записывает в bNewLiveLinkClient значение true
```

<a id="sym-590674"></a>

## FAppleARKitPoseTrackingLiveLinkSource::IsSourceStillValid

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 39 · function

```
bool FAppleARKitPoseTrackingLiveLinkSource::IsSourceStillValid() const
```

Результат определяет оператор != для левого операнда Client и правого операнда nullptr.

AST · строки 39–42

```
41 Возвращает Client != nullptr
```

<a id="sym-590675"></a>

## FAppleARKitPoseTrackingLiveLinkSource::RequestSourceShutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 44 · function

```
bool FAppleARKitPoseTrackingLiveLinkSource::RequestSourceShutdown()
```

AST · строки 44–48

```
46 Записывает в Client значение nullptr
47 Возвращает true
```

<a id="sym-590676"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetSourceMachineName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 50 · function

```
FText FAppleARKitPoseTrackingLiveLinkSource::GetSourceMachineName() const
```

AST · строки 50–53

```
52 Возвращает FText().FromString(FPlatformProcess::ComputerName())
```

<a id="sym-590677"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetSourceStatus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 55 · function

```
FText FAppleARKitPoseTrackingLiveLinkSource::GetSourceStatus() const
```

Возвращает результат NSLOCTEXT с аргументами  "AppleARKitPoseTrackingLiveLink", "AppleARKitPoseTrackingLiveLinkStatus", "Active" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает NSLOCTEXT( "AppleARKitPoseTrackingLiveLink", "AppleARKitPoseTrackingLiveLinkStatus", "Active" )
```

<a id="sym-590678"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetSourceType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 60 · function

```
FText FAppleARKitPoseTrackingLiveLinkSource::GetSourceType() const
```

Возвращает результат NSLOCTEXT с аргументами  "AppleARKitPoseTrackingLiveLink", "AppleARKitPoseTrackingLiveLinkSourceType", "Apple AR Body Tracking" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает NSLOCTEXT( "AppleARKitPoseTrackingLiveLink", "AppleARKitPoseTrackingLiveLinkSourceType", "Apple AR Body Tracking" )
```

<a id="sym-590679"></a>

## FAppleARKitPoseTrackingLiveLinkSource::UpdateLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 65 · function

```
void FAppleARKitPoseTrackingLiveLinkSource::UpdateLiveLink(FName SubjectName,const FTimecode & Timecode,uint32 FrameRate,const FARPose3D & PoseData,const FARPose3D & RefPoseData,FName DeviceId)
```

AST · строки 65–114

```
67 Объявляет — const FLiveLinkSubjectKey SubjectKey(SourceGuid, SubjectName);
69 Если (Client)
72   Если (bNewLiveLinkClient)
74     Объявляет — FLiveLinkStaticDataStruct SkeletalData = SetupLiveLinkStaticData(RefPoseData);
75     Вызывает Client->RemoveSubject_AnyThread(SubjectKey)
76     Вызывает Client->PushSubjectStaticData_AnyThread(SubjectKey, ULiveLinkAnimationRole::StaticClass(), MoveTemp(SkeletalData))
77     Записывает в bNewLiveLinkClient значение false
82   Объявляет — FLiveLinkFrameDataStruct LiveLinkFrameDataStruct(FLiveLinkAnimationFrameData::StaticStruct());
83   Объявляет — FLiveLinkAnimationFrameData& LiveLinkAnimationFrameData = *LiveLinkFrameDataStruct.Cast<FLiveLinkAnimationFrameData>();
84   Записывает в LiveLinkAnimationFrameData.WorldTime значение FPlatformTime::Seconds()
89   Объявляет — TArray<FTransform>& Transforms = LiveLinkAnimationFrameData.Transforms;
90   Вызывает Transforms.Reset()
91   Цикл — for (int32 Index = 0; Index < PoseData.SkeletonDefinition.NumJoints; ++Index)
93     Объявляет — int32 ParentIndex = PoseData.SkeletonDefinition.ParentIndices[Index];
94     Объявляет — const bool bIsTracked = PoseData.IsJointTracked[Index] && (ParentIndex < 0 || PoseData.IsJointTracked[ParentIndex]);
95     Объявляет — const TArray<FTransform>& JointTransforms = bIsTracked ? PoseData.JointTransforms : RefPoseData.JointTransforms;
96     Объявляет — const FTransform& BoneTransform = JointTransforms[Index];
98     Если (ParentIndex < 0)
101       Вызывает Transforms.Emplace(BoneTransform)
103     Иначе
105       Объявляет — const FTransform& ParentTransform = JointTransforms[ParentIndex];
106       Вызывает Transforms.Emplace(BoneTransform * ParentTransform.Inverse())
111   Вызывает Client->PushSubjectFrameData_AnyThread(SubjectKey, MoveTemp(LiveLinkFrameDataStruct))
```

<a id="sym-590680"></a>

## FAppleARKitPoseTrackingLiveLinkSource::SetupLiveLinkStaticData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.cpp, строка 116 · function

```
FLiveLinkStaticDataStruct FAppleARKitPoseTrackingLiveLinkSource::SetupLiveLinkStaticData(const FARPose3D & RefPoseData)
```

AST · строки 116–148

```
118 Вызывает check(IsInGameThread())
120 Объявляет — const FARSkeletonDefinition& ARSkeletonDefinition = RefPoseData.SkeletonDefinition;
122 Объявляет — FLiveLinkStaticDataStruct LiveLinkSkeletonStaticData;
123 Вызывает LiveLinkSkeletonStaticData.InitializeWith(FLiveLinkSkeletonStaticData::StaticStruct(), nullptr)
124 Объявляет — FLiveLinkSkeletonStaticData* SkeletonDataPtr = LiveLinkSkeletonStaticData.Cast<FLiveLinkSkeletonStaticData>();
125 Вызывает check(SkeletonDataPtr)
127 Вызывает SkeletonDataPtr->SetBoneNames(ARSkeletonDefinition.JointNames)
128 Вызывает SkeletonDataPtr->SetBoneParents(ARSkeletonDefinition.ParentIndices)
130 Вызывает RefTransforms.Reserve(RefPoseData.SkeletonDefinition.NumJoints)
131 Цикл — for (int32 Index = 0; Index < RefPoseData.SkeletonDefinition.NumJoints; ++Index)
133   Объявляет — const FTransform& BoneTransform = RefPoseData.JointTransforms[Index];
134   Объявляет — int32 ParentIndex = RefPoseData.SkeletonDefinition.ParentIndices[Index];
135   Если (ParentIndex < 0)
138     Вызывает RefTransforms.Emplace(BoneTransform)
140   Иначе
142     Объявляет — const FTransform& ParentTransform = RefPoseData.JointTransforms[ParentIndex];
143     Вызывает RefTransforms.Emplace(BoneTransform * ParentTransform.Inverse())
147 Возвращает LiveLinkSkeletonStaticData
```

<a id="sym-590681"></a>

## FAppleARKitPoseTrackingLiveLinkSource::FAppleARKitPoseTrackingLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 16 · prototype

```
FAppleARKitPoseTrackingLiveLinkSource::FAppleARKitPoseTrackingLiveLinkSource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590672)

<a id="sym-590682"></a>

## FAppleARKitPoseTrackingLiveLinkSource::~FAppleARKitPoseTrackingLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 17 · function

```
FAppleARKitPoseTrackingLiveLinkSource::~FAppleARKitPoseTrackingLiveLinkSource()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-590683"></a>

## FAppleARKitPoseTrackingLiveLinkSource::ReceiveClient

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 21 · prototype

```
void FAppleARKitPoseTrackingLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0591.md#sym-590673)

Комментарий исходника

```
ILiveLinkSource interface
```

<a id="sym-590684"></a>

## FAppleARKitPoseTrackingLiveLinkSource::IsSourceStillValid

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 22 · prototype

```
bool FAppleARKitPoseTrackingLiveLinkSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590674)

<a id="sym-590685"></a>

## FAppleARKitPoseTrackingLiveLinkSource::RequestSourceShutdown

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 23 · prototype

```
bool FAppleARKitPoseTrackingLiveLinkSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0591.md#sym-590675)

<a id="sym-590686"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetSourceMachineName

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 24 · prototype

```
FText FAppleARKitPoseTrackingLiveLinkSource::GetSourceMachineName() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590676)

<a id="sym-590687"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetSourceStatus

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 25 · prototype

```
FText FAppleARKitPoseTrackingLiveLinkSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590677)

<a id="sym-590688"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetSourceType

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 26 · prototype

```
FText FAppleARKitPoseTrackingLiveLinkSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590678)

<a id="sym-590689"></a>

## FAppleARKitPoseTrackingLiveLinkSource::UpdateLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 29 · prototype

```
void FAppleARKitPoseTrackingLiveLinkSource::UpdateLiveLink(FName SubjectName,const FTimecode & Timecode,uint32 FrameRate,const FARPose3D & PoseData,const FARPose3D & RefPoseData,FName DeviceId)
```

[Разбор связанной реализации](symbols-0591.md#sym-590679)

<a id="sym-590690"></a>

## FAppleARKitPoseTrackingLiveLinkSource::GetRefPoseTransforms

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 30 · function

```
const TArray<FTransform> * FAppleARKitPoseTrackingLiveLinkSource::GetRefPoseTransforms() const
```

Применяет унарный оператор & к RefTransforms и возвращает результат.

AST · строки 30–30

```
30 Возвращает &RefTransforms
```

<a id="sym-590691"></a>

## FAppleARKitPoseTrackingLiveLinkSource::SetupLiveLinkStaticData

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Private/AppleARKitPoseTrackingLiveLinkSource.h, строка 31 · prototype

```
FLiveLinkStaticDataStruct FAppleARKitPoseTrackingLiveLinkSource::SetupLiveLinkStaticData(const FARPose3D & RefPoseData)
```

[Разбор связанной реализации](symbols-0591.md#sym-590680)

<a id="sym-590692"></a>

## ILiveLinkSourceARKitPoseTracking::UpdateLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Public/AppleARKitPoseTrackingLiveLinkSourceFactory.h, строка 16 · prototype

```
void ILiveLinkSourceARKitPoseTracking::UpdateLiveLink(FName SubjectName,const FTimecode & Timecode,uint32 FrameRate,const FARPose3D & PoseData,const FARPose3D & RefPoseData,FName DeviceID=NAME_None)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590693"></a>

## ILiveLinkSourceARKitPoseTracking::GetRefPoseTransforms

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Public/AppleARKitPoseTrackingLiveLinkSourceFactory.h, строка 17 · prototype

```
const TArray<FTransform> * ILiveLinkSourceARKitPoseTracking::GetRefPoseTransforms() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590694"></a>

## FAppleARKitPoseTrackingLiveLinkSourceFactory::CreateLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/Public/AppleARKitPoseTrackingLiveLinkSourceFactory.h, строка 25 · prototype

```
TSharedPtr<ILiveLinkSourceARKitPoseTracking> FAppleARKitPoseTrackingLiveLinkSourceFactory::CreateLiveLinkSource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590671)

Комментарий исходника

```
Creates a face mesh source that will autobind to the tracked face mesh
```

<a id="sym-590695"></a>

## ToBlendShapeDictionary

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 22 · function

```
NSDictionary<ARBlendShapeLocation,NSNumber * > * ToBlendShapeDictionary(const FARBlendShapeMap & BlendShapeMap)
```

AST с фрагментами · строки 22–138

```
24 Объявляет — NSMutableDictionary<ARBlendShapeLocation,NSNumber *>* BlendShapeDict = [[[NSMutableDictionary<ARBlendShapeLocation,NSNumber *> alloc] init] autorelease];
26 Операция — #define SET_BLEND_SHAPE(AppleShape, UEShape) \ if (BlendShapeMap.Contains(UEShape)) \ { \ NSNumber* Num = [NSNumber numberWithFloat: BlendShapeMap[UEShape]]; \ BlendShapeDict[AppleShape] = Num; \ }
34 Если (GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingDirection() == EARFaceTrackingDirection::FaceMirrored)
36   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkLeft, EARFaceBlendShape::EyeBlinkLeft)
37   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownLeft, EARFaceBlendShape::EyeLookDownLeft)
38   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInLeft, EARFaceBlendShape::EyeLookInLeft)
39   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutLeft, EARFaceBlendShape::EyeLookOutLeft)
40   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpLeft, EARFaceBlendShape::EyeLookUpLeft)
41   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintLeft, EARFaceBlendShape::EyeSquintLeft)
42   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideLeft, EARFaceBlendShape::EyeWideLeft)
43   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkRight, EARFaceBlendShape::EyeBlinkRight)
44   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownRight, EARFaceBlendShape::EyeLookDownRight)
45   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInRight, EARFaceBlendShape::EyeLookInRight)
46   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutRight, EARFaceBlendShape::EyeLookOutRight)
47   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpRight, EARFaceBlendShape::EyeLookUpRight)
48   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintRight, EARFaceBlendShape::EyeSquintRight)
49   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideRight, EARFaceBlendShape::EyeWideRight)
50   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawForward, EARFaceBlendShape::JawForward)
51   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawLeft, EARFaceBlendShape::JawLeft)
52   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawRight, EARFaceBlendShape::JawRight)
53   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLeft, EARFaceBlendShape::MouthLeft)
54   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRight, EARFaceBlendShape::MouthRight)
55   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileLeft, EARFaceBlendShape::MouthSmileLeft)
56   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileRight, EARFaceBlendShape::MouthSmileRight)
57   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownLeft, EARFaceBlendShape::MouthFrownLeft)
58   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownRight, EARFaceBlendShape::MouthFrownRight)
59   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleLeft, EARFaceBlendShape::MouthDimpleLeft)
60   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleRight, EARFaceBlendShape::MouthDimpleRight)
61   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchLeft, EARFaceBlendShape::MouthStretchLeft)
62   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchRight, EARFaceBlendShape::MouthStretchRight)
63   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressLeft, EARFaceBlendShape::MouthPressLeft)
64   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressRight, EARFaceBlendShape::MouthPressRight)
65   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownLeft, EARFaceBlendShape::MouthLowerDownLeft)
66   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownRight, EARFaceBlendShape::MouthLowerDownRight)
67   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpLeft, EARFaceBlendShape::MouthUpperUpLeft)
68   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpRight, EARFaceBlendShape::MouthUpperUpRight)
69   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownLeft, EARFaceBlendShape::BrowDownLeft)
70   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownRight, EARFaceBlendShape::BrowDownRight)
71   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpLeft, EARFaceBlendShape::BrowOuterUpLeft)
72   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpRight, EARFaceBlendShape::BrowOuterUpRight)
73   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintLeft, EARFaceBlendShape::CheekSquintLeft)
74   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintRight, EARFaceBlendShape::CheekSquintRight)
75   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerLeft, EARFaceBlendShape::NoseSneerLeft)
76   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerRight, EARFaceBlendShape::NoseSneerRight)
78 Иначе
80   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkLeft, EARFaceBlendShape::EyeBlinkRight)
81   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownLeft, EARFaceBlendShape::EyeLookDownRight)
82   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInLeft, EARFaceBlendShape::EyeLookInRight)
83   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutLeft, EARFaceBlendShape::EyeLookOutRight)
84   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpLeft, EARFaceBlendShape::EyeLookUpRight)
85   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintLeft, EARFaceBlendShape::EyeSquintRight)
86   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideLeft, EARFaceBlendShape::EyeWideRight)
87   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkRight, EARFaceBlendShape::EyeBlinkLeft)
88   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownRight, EARFaceBlendShape::EyeLookDownLeft)
89   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInRight, EARFaceBlendShape::EyeLookInLeft)
90   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutRight, EARFaceBlendShape::EyeLookOutLeft)
91   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpRight, EARFaceBlendShape::EyeLookUpLeft)
92   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintRight, EARFaceBlendShape::EyeSquintLeft)
93   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideRight, EARFaceBlendShape::EyeWideLeft)
94   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawForward, EARFaceBlendShape::JawForward)
95   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawLeft, EARFaceBlendShape::JawRight)
96   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawRight, EARFaceBlendShape::JawLeft)
97   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLeft, EARFaceBlendShape::MouthRight)
98   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRight, EARFaceBlendShape::MouthLeft)
99   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileLeft, EARFaceBlendShape::MouthSmileRight)
100   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileRight, EARFaceBlendShape::MouthSmileLeft)
101   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownLeft, EARFaceBlendShape::MouthFrownRight)
102   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownRight, EARFaceBlendShape::MouthFrownLeft)
103   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleLeft, EARFaceBlendShape::MouthDimpleRight)
104   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleRight, EARFaceBlendShape::MouthDimpleLeft)
105   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchLeft, EARFaceBlendShape::MouthStretchRight)
106   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchRight, EARFaceBlendShape::MouthStretchLeft)
107   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressLeft, EARFaceBlendShape::MouthPressRight)
108   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressRight, EARFaceBlendShape::MouthPressLeft)
109   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownLeft, EARFaceBlendShape::MouthLowerDownRight)
110   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownRight, EARFaceBlendShape::MouthLowerDownLeft)
111   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpLeft, EARFaceBlendShape::MouthUpperUpRight)
112   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpRight, EARFaceBlendShape::MouthUpperUpLeft)
113   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownLeft, EARFaceBlendShape::BrowDownRight)
114   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownRight, EARFaceBlendShape::BrowDownLeft)
115   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpLeft, EARFaceBlendShape::BrowOuterUpRight)
116   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpRight, EARFaceBlendShape::BrowOuterUpLeft)
117   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintLeft, EARFaceBlendShape::CheekSquintRight)
118   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintRight, EARFaceBlendShape::CheekSquintLeft)
119   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerLeft, EARFaceBlendShape::NoseSneerRight)
120   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerRight, EARFaceBlendShape::NoseSneerLeft)
124 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawOpen, EARFaceBlendShape::JawOpen)
125 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthClose, EARFaceBlendShape::MouthClose)
126 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFunnel, EARFaceBlendShape::MouthFunnel)
127 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPucker, EARFaceBlendShape::MouthPucker)
128 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRollLower, EARFaceBlendShape::MouthRollLower)
129 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRollUpper, EARFaceBlendShape::MouthRollUpper)
130 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthShrugLower, EARFaceBlendShape::MouthShrugLower)
131 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthShrugUpper, EARFaceBlendShape::MouthShrugUpper)
132 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowInnerUp, EARFaceBlendShape::BrowInnerUp)
133 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekPuff, EARFaceBlendShape::CheekPuff)
135 Операция — #undef SET_BLEND_SHAPE
137 Возвращает BlendShapeDict
```

<a id="sym-590696"></a>

## UAppleARKitFaceMeshComponent::UAppleARKitFaceMeshComponent

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 142 · function

```
UAppleARKitFaceMeshComponent::UAppleARKitFaceMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 142–153

```
143 Инициализирует — : Super(ObjectInitializer)
145 Записывает в PrimaryComponentTick.bCanEverTick значение true
147 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
149 Цикл — for (int32 Shape = 0; Shape < (int32)EARFaceBlendShape::MAX; Shape++)
151   Вызывает BlendShapes.Add((EARFaceBlendShape)Shape, 0.f)
```

<a id="sym-590697"></a>

## UAppleARKitFaceMeshComponent::InitializeComponent

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 155 · function

```
void UAppleARKitFaceMeshComponent::InitializeComponent()
```

AST · строки 155–163

```
157 Вызывает Super::InitializeComponent()
159 Если (bAutoBindToLocalFaceMesh)
161   Вызывает PrimaryComponentTick.SetTickFunctionEnable(true)
```

<a id="sym-590698"></a>

## UAppleARKitFaceMeshComponent::CreateMesh

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 165 · function

```
void UAppleARKitFaceMeshComponent::CreateMesh(const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector2D> & UV0)
```

AST · строки 165–173

```
168 Объявляет — TArray<FVector> Normals;
169 Объявляет — TArray<FLinearColor> VertexColors;
170 Объявляет — TArray<FProcMeshTangent> Tangents;
172 Вызывает CreateMeshSection_LinearColor(0, Vertices, Triangles, Normals, UV0, VertexColors, Tangents, bWantsCollision)
```

<a id="sym-590699"></a>

## UAppleARKitFaceMeshComponent::SetBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 175 · function

```
void UAppleARKitFaceMeshComponent::SetBlendShapes(const TMap<EARFaceBlendShape,float> & InBlendShapes)
```

AST · строки 175–180

```
177 Операция — LastUpdateFrameNumber++
178 Записывает в LastUpdateTimestamp значение FPlatformTime::Seconds()
179 Вызывает BuildUpdatedCurves(InBlendShapes)
```

<a id="sym-590700"></a>

## UAppleARKitFaceMeshComponent::SetBlendShapeAmount

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 182 · function

```
void UAppleARKitFaceMeshComponent::SetBlendShapeAmount(EARFaceBlendShape BlendShape,float Amount)
```

AST · строки 182–197

```
184 Вызывает RemoteCurves.Reset()
185 Объявляет — float OldVal = BlendShapes[BlendShape];
186 Если (FNetQuantizeFaceCurve::IsDifferentEnough(OldVal, Amount))
188   Операция — new(RemoteCurves) FNetQuantizeFaceCurve(BlendShape, Amount)
190 Если (GetNetMode() == NM_Client)
193   Вызывает ServerUpdateFaceCurves(RemoteCurves)
196 Вызывает OnRep_RemoteCurves()
```

<a id="sym-590701"></a>

## UAppleARKitFaceMeshComponent::GetFaceBlendShapeAmount

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 199 · function

```
float UAppleARKitFaceMeshComponent::GetFaceBlendShapeAmount(EARFaceBlendShape BlendShape) const
```

AST · строки 199–207

```
201 Объявляет — float BlendShapeAmount = 0.f;
202 Если (BlendShapes.Contains(BlendShape))
204   Записывает в BlendShapeAmount значение BlendShapes[BlendShape]
206 Возвращает BlendShapeAmount
```

<a id="sym-590702"></a>

## UAppleARKitFaceMeshComponent::GetRenderMatrix

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 209 · function

```
FMatrix UAppleARKitFaceMeshComponent::GetRenderMatrix() const
```

AST · строки 209–241

```
211 Объявляет — const float Scale = FAppleARKitConversion::ToUEScale();
213 Объявляет — FTransform RenderTrans;
214 Выбор ветви — switch (TransformSetting)
216   Ветка EARFaceComponentTransformMixing::ComponentOnly
218     Записывает в RenderTrans значение GetComponentTransform()
219     Выходит из ближайшего цикла или switch — break;
221   Ветка EARFaceComponentTransformMixing::ComponentLocationTrackedRotation
223     Записывает в RenderTrans значение GetComponentTransform()
224     Объявляет — FQuat TrackedRot = LocalToWorldTransform.GetRotation();
225     Вызывает RenderTrans.SetRotation(TrackedRot)
226     Выходит из ближайшего цикла или switch — break;
228   Ветка EARFaceComponentTransformMixing::ComponentWithTracked
230     Записывает в RenderTrans значение GetComponentTransform() * LocalToWorldTransform
231     Выходит из ближайшего цикла или switch — break;
233   Ветка EARFaceComponentTransformMixing::TrackingOnly
235     Записывает в RenderTrans значение LocalToWorldTransform
236     Выходит из ближайшего цикла или switch — break;
239 Вызывает RenderTrans.MultiplyScale3D(FVector(Scale))
240 Возвращает RenderTrans.ToMatrixWithScale()
```

<a id="sym-590703"></a>

## UAppleARKitFaceMeshComponent::GetMaterial

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 243 · function

```
class:UMaterialInterface * UAppleARKitFaceMeshComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 243–250

```
245 Если (ElementIndex == 0)
247   Возвращает FaceMaterial
249 Возвращает nullptr
```

<a id="sym-590704"></a>

## UAppleARKitFaceMeshComponent::SetMaterial

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 252 · function

```
void UAppleARKitFaceMeshComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

AST · строки 252–258

```
254 Если (ElementIndex == 0)
256   Записывает в FaceMaterial значение Material
```

<a id="sym-590705"></a>

## UAppleARKitFaceMeshComponent::UpdateMeshFromBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 260 · function

```
void UAppleARKitFaceMeshComponent::UpdateMeshFromBlendShapes()
```

AST с фрагментами · строки 260–283

```
262 Записывает в LocalToWorldTransform значение FTransform::Identity
263 Ветка препроцессора — #if SUPPORTS_ARKIT_1_0
265   Объявляет — NSDictionary<ARBlendShapeLocation,NSNumber *>* BlendShapeDict = ToBlendShapeDictionary(BlendShapes);
266   Объявляет — ARFaceGeometry* FaceGeo = [[ARFaceGeometry alloc] initWithBlendShapes: BlendShapeDict];
267   Если (FaceGeo != nullptr)
270     Если (GetNumSections() > 0)
272       Вызывает UpdateMesh(ToVertexBuffer(FaceGeo.vertices, FaceGeo.vertexCount))
274     Иначе
277       Объявляет — TArray<FVector2D> UVs;
278       Вызывает CreateMesh(ToVertexBuffer(FaceGeo.vertices, FaceGeo.vertexCount), To32BitIndexBuffer(FaceGeo.triangleIndices, FaceGeo.triangleCount * 3), UVs)
281   Фрагмент с неоднозначным синтаксисом — [FaceGeo release]
281   Операция — ;
```

<a id="sym-590706"></a>

## UAppleARKitFaceMeshComponent::UpdateMesh

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 285 · function

```
void UAppleARKitFaceMeshComponent::UpdateMesh(const TArray<FVector> & Vertices)
```

AST · строки 285–294

```
288 Объявляет — TArray<FVector> Normals;
289 Объявляет — TArray<FVector2D> UV0;
290 Объявляет — TArray<FLinearColor> VertexColors;
291 Объявляет — TArray<FProcMeshTangent> Tangents;
293 Вызывает UpdateMeshSection_LinearColor(0, Vertices, Normals, UV0, VertexColors, Tangents)
```

<a id="sym-590707"></a>

## UAppleARKitFaceMeshComponent::GetLastUpdateFrameNumber

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 296 · function

```
int32 UAppleARKitFaceMeshComponent::GetLastUpdateFrameNumber() const
```

AST · строки 296–299

```
298 Возвращает LastUpdateFrameNumber
```

<a id="sym-590708"></a>

## UAppleARKitFaceMeshComponent::GetLastUpdateTimestamp

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 301 · function

```
float UAppleARKitFaceMeshComponent::GetLastUpdateTimestamp() const
```

AST · строки 301–304

```
303 Возвращает LastUpdateTimestamp
```

<a id="sym-590709"></a>

## UAppleARKitFaceMeshComponent::FindFaceGeometry

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 306 · function

```
UARFaceGeometry * UAppleARKitFaceMeshComponent::FindFaceGeometry()
```

AST · строки 306–317

```
308 Объявляет — const TArray<UARTrackedGeometry*> Geometries = UARBlueprintLibrary::GetAllGeometries();
309 Перебор — for (UARTrackedGeometry* Geo : Geometries)
311   Если (UARFaceGeometry* FaceGeo = Cast<UARFaceGeometry>(Geo))
313     Возвращает FaceGeo
316 Возвращает nullptr
```

<a id="sym-590710"></a>

## UAppleARKitFaceMeshComponent::SetAutoBind

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 319 · function

```
void UAppleARKitFaceMeshComponent::SetAutoBind(bool bAutoBind)
```

AST · строки 319–326

```
321 Если (bAutoBindToLocalFaceMesh != bAutoBind)
323   Записывает в bAutoBindToLocalFaceMesh значение bAutoBind
324   Вызывает PrimaryComponentTick.SetTickFunctionEnable(bAutoBind)
```

<a id="sym-590711"></a>

## UAppleARKitFaceMeshComponent::TickComponent

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 328 · function

```
void UAppleARKitFaceMeshComponent::TickComponent(float DeltaTime,ELevelTick,FActorComponentTickFunction *)
```

AST · строки 328–364

```
330 Вызывает SCOPE_CYCLE_COUNTER(STAT_FaceAR_Component_Update)
332 Если (!bAutoBindToLocalFaceMesh)
334   Завершает вызов без значения
337 Если (UARFaceGeometry* FaceGeometry = FindFaceGeometry())
339   Записывает в LocalToWorldTransform значение FaceGeometry->GetLocalToWorldTransform()
341   Если (bFlipTrackedRotation)
343     Объявляет — FRotator TrackedRot(LocalToWorldTransform.GetRotation());
344     Записывает в TrackedRot.Yaw значение TrackedRot.Yaw - 180.f
345     Записывает в TrackedRot.Pitch значение -TrackedRot.Pitch
346     Записывает в TrackedRot.Roll значение -TrackedRot.Roll
347     Вызывает LocalToWorldTransform.SetRotation(FQuat(TrackedRot))
350   Записывает в LastUpdateFrameNumber значение FaceGeometry->GetLastUpdateFrameNumber()
351   Записывает в LastUpdateTimestamp значение FaceGeometry->GetLastUpdateTimestamp()
352   Вызывает BuildUpdatedCurves(FaceGeometry->GetBlendShapes())
355   Если (GetNumSections() > 0)
357     Вызывает UpdateMesh(FaceGeometry->GetVertexBuffer())
359   Иначе
361     Вызывает CreateMesh(FaceGeometry->GetVertexBuffer(), FaceGeometry->GetIndexBuffer(), FaceGeometry->GetUVs())
```

<a id="sym-590712"></a>

## UAppleARKitFaceMeshComponent::PublishViaLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 366 · function

```
void UAppleARKitFaceMeshComponent::PublishViaLiveLink(FName SubjectName)
```

AST · строки 366–373

```
368 Записывает в LiveLinkSubjectName значение SubjectName
369 Если (!LiveLinkSource.IsValid())
371   Записывает в LiveLinkSource значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource()
```

<a id="sym-590713"></a>

## UAppleARKitFaceMeshComponent::GetTransform

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 375 · function

```
FTransform UAppleARKitFaceMeshComponent::GetTransform() const
```

AST · строки 375–378

```
377 Возвращает LocalToWorldTransform
```

<a id="sym-590714"></a>

## UAppleARKitFaceMeshComponent::OnRep_RemoteCurves

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 380 · function

```
void UAppleARKitFaceMeshComponent::OnRep_RemoteCurves()
```

AST · строки 380–408

```
382 Если (RemoteCurves.Num() > 0)
385   Перебор — for (const FNetQuantizeFaceCurve& Curve : RemoteCurves)
387     Вызывает BlendShapes.Add(Curve.GetBlendShape(), Curve.GetAmountAsFloat())
391   Записывает в LastUpdateTimestamp значение FPlatformTime::Seconds()
394   Если (LiveLinkSource.IsValid())
396     Объявляет — TOptional<FQualifiedFrameTime> FrameTimeOpt = FApp::GetCurrentFrameTime();
398     Если (FrameTimeOpt.IsSet())
400       Вызывает LiveLinkSource->PublishBlendShapes(LiveLinkSubjectName, *FrameTimeOpt, BlendShapes)
402     Иначе
404       Вызывает LiveLinkSource->PublishBlendShapes(LiveLinkSubjectName, FQualifiedFrameTime(), BlendShapes)
```

<a id="sym-590715"></a>

## UAppleARKitFaceMeshComponent::GetLifetimeReplicatedProps

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 410 · function

```
void UAppleARKitFaceMeshComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 410–415

```
412 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
414 Вызывает DOREPLIFETIME(UAppleARKitFaceMeshComponent, RemoteCurves)
```

<a id="sym-590716"></a>

## UAppleARKitFaceMeshComponent::ServerUpdateFaceCurves_Validate

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 417 · function

```
bool UAppleARKitFaceMeshComponent::ServerUpdateFaceCurves_Validate(const TArray<FNetQuantizeFaceCurve> & ClientCurves)
```

AST · строки 417–420

```
419 Возвращает ClientCurves.Num() < (int32)EARFaceBlendShape::MAX
```

<a id="sym-590717"></a>

## UAppleARKitFaceMeshComponent::ServerUpdateFaceCurves_Implementation

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 422 · function

```
void UAppleARKitFaceMeshComponent::ServerUpdateFaceCurves_Implementation(const TArray<FNetQuantizeFaceCurve> & ClientCurves)
```

AST · строки 422–427

```
424 Записывает в RemoteCurves значение ClientCurves
426 Вызывает OnRep_RemoteCurves()
```

<a id="sym-590718"></a>

## UAppleARKitFaceMeshComponent::BuildUpdatedCurves

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshComponent.cpp, строка 429 · function

```
void UAppleARKitFaceMeshComponent::BuildUpdatedCurves(const FARBlendShapeMap & NewCurves)
```

AST · строки 429–450

```
431 Вызывает RemoteCurves.Reset()
433 Цикл — for (uint8 Shape = 0; Shape < (uint8)EARFaceBlendShape::MAX; Shape++)
435   Объявляет — EARFaceBlendShape BlendShape = (EARFaceBlendShape)Shape;
436   Объявляет — float OldVal = BlendShapes[BlendShape];
437   Объявляет — float NewVal = NewCurves[BlendShape];
438   Если (FNetQuantizeFaceCurve::IsDifferentEnough(OldVal, NewVal))
440     Операция — new(RemoteCurves) FNetQuantizeFaceCurve(BlendShape, NewVal)
443 Если (GetNetMode() == NM_Client)
446   Вызывает ServerUpdateFaceCurves(RemoteCurves)
449 Вызывает OnRep_RemoteCurves()
```

<a id="sym-590719"></a>

## To32BitIndexBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshConversion.h, строка 10 · function

```
TArray<int32> To32BitIndexBuffer(const int16_t * Indices,const uint64 IndexCount)
```

AST · строки 10–24

```
12 Вызывает check(IndexCount % 3 == 0)
14 Объявляет — TArray<int32> IndexBuffer;
15 Вызывает IndexBuffer.AddUninitialized(IndexCount)
16 Цикл — for (uint32 Index = 0; Index < IndexCount; Index += 3)
18   Записывает в IndexBuffer[Index] значение (int32)Indices[Index]
20   Записывает в IndexBuffer[Index + 1] значение (int32)Indices[Index + 2]
21   Записывает в IndexBuffer[Index + 2] значение (int32)Indices[Index + 1]
23 Возвращает IndexBuffer
```

<a id="sym-590720"></a>

## ToVertexBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshConversion.h, строка 27 · function

```
TArray<FVector> ToVertexBuffer(const vector_float3 * Vertices,const uint64 VertexCount)
```

AST · строки 27–37

```
29 Объявляет — TArray<FVector> VertexBuffer;
30 Вызывает VertexBuffer.AddUninitialized(VertexCount)
32 Цикл — for (int32 Index = 0; Index < VertexBuffer.Num(); Index++)
34   Записывает в VertexBuffer[Index] значение FVector(Vertices[Index].z, Vertices[Index].x, Vertices[Index].y)
36 Возвращает VertexBuffer
```

<a id="sym-590721"></a>

## ToBlendShapeMap

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceMeshConversion.h, строка 39 · function

```
FARBlendShapeMap ToBlendShapeMap(bool bFaceMirrored,NSDictionary<ARBlendShapeLocation,NSNumber * > * BlendShapes,const FTransform & Transform,const FTransform & LeftEyeTransform,const FTransform & RightEyeTransform)
```

AST · строки 39–209

```
41 Объявляет — FARBlendShapeMap BlendShapeMap;
42 Объявляет — FRotator TrackedRot(Transform.GetRotation());
44 Объявляет — float HeadYaw = (float)TrackedRot.Yaw / 180.f;
45 Объявляет — float HeadPitch = (float)TrackedRot.Pitch / 180.f;
46 Объявляет — float HeadRoll = (float)TrackedRot.Roll / 180.f;
47 Если (!bFaceMirrored)
49   Записывает в HeadYaw значение -HeadYaw
50   Записывает в HeadRoll значение -HeadRoll
52 Вызывает BlendShapeMap.Add(EARFaceBlendShape::HeadYaw, HeadYaw)
53 Вызывает BlendShapeMap.Add(EARFaceBlendShape::HeadPitch, HeadPitch)
54 Вызывает BlendShapeMap.Add(EARFaceBlendShape::HeadRoll, HeadRoll)
55 Объявляет — FRotator LeftEyeRot(LeftEyeTransform.GetRotation());
56 Объявляет — float LeftEyeYaw = (float)LeftEyeRot.Yaw / 180.f;
57 Объявляет — float LeftEyePitch = (float)LeftEyeRot.Pitch / 180.f;
58 Объявляет — float LeftEyeRoll = (float)LeftEyeRot.Roll / 180.f;
59 Если (!bFaceMirrored)
61   Записывает в LeftEyeYaw значение -LeftEyeYaw
62   Записывает в LeftEyeRoll значение -LeftEyeRoll
64 Вызывает BlendShapeMap.Add(EARFaceBlendShape::LeftEyeYaw, LeftEyeYaw)
65 Вызывает BlendShapeMap.Add(EARFaceBlendShape::LeftEyePitch, LeftEyePitch)
66 Вызывает BlendShapeMap.Add(EARFaceBlendShape::LeftEyeRoll, LeftEyeRoll)
67 Объявляет — FRotator RightEyeRot(RightEyeTransform.GetRotation());
68 Объявляет — float RightEyeYaw = (float)RightEyeRot.Yaw / 180.f;
69 Объявляет — float RightEyePitch = (float)RightEyeRot.Pitch / 180.f;
70 Объявляет — float RightEyeRoll = (float)RightEyeRot.Roll / 180.f;
71 Если (!bFaceMirrored)
73   Записывает в RightEyeYaw значение -RightEyeYaw
74   Записывает в RightEyeRoll значение -RightEyeRoll
76 Вызывает BlendShapeMap.Add(EARFaceBlendShape::RightEyeYaw, RightEyeYaw)
77 Вызывает BlendShapeMap.Add(EARFaceBlendShape::RightEyePitch, RightEyePitch)
78 Вызывает BlendShapeMap.Add(EARFaceBlendShape::RightEyeRoll, RightEyeRoll)
81 Операция — #define SET_BLEND_SHAPE(AppleShape, UEShape) \ if (BlendShapes[AppleShape]) \ { \ BlendShapeMap.Add(UEShape, FMath::Max([BlendShapes[AppleShape] floatValue], 0.f)); \ } \ else \ { \ BlendShapeMap.Add(UEShape, 0.f); \ }
91 Если (bFaceMirrored)
93   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkLeft, EARFaceBlendShape::EyeBlinkLeft)
94   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownLeft, EARFaceBlendShape::EyeLookDownLeft)
95   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInLeft, EARFaceBlendShape::EyeLookInLeft)
96   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutLeft, EARFaceBlendShape::EyeLookOutLeft)
97   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpLeft, EARFaceBlendShape::EyeLookUpLeft)
98   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintLeft, EARFaceBlendShape::EyeSquintLeft)
99   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideLeft, EARFaceBlendShape::EyeWideLeft)
100   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkRight, EARFaceBlendShape::EyeBlinkRight)
101   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownRight, EARFaceBlendShape::EyeLookDownRight)
102   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInRight, EARFaceBlendShape::EyeLookInRight)
103   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutRight, EARFaceBlendShape::EyeLookOutRight)
104   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpRight, EARFaceBlendShape::EyeLookUpRight)
105   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintRight, EARFaceBlendShape::EyeSquintRight)
106   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideRight, EARFaceBlendShape::EyeWideRight)
107   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawForward, EARFaceBlendShape::JawForward)
108   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawLeft, EARFaceBlendShape::JawLeft)
109   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawRight, EARFaceBlendShape::JawRight)
110   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLeft, EARFaceBlendShape::MouthLeft)
111   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRight, EARFaceBlendShape::MouthRight)
112   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileLeft, EARFaceBlendShape::MouthSmileLeft)
113   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileRight, EARFaceBlendShape::MouthSmileRight)
114   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownLeft, EARFaceBlendShape::MouthFrownLeft)
115   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownRight, EARFaceBlendShape::MouthFrownRight)
116   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleLeft, EARFaceBlendShape::MouthDimpleLeft)
117   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleRight, EARFaceBlendShape::MouthDimpleRight)
118   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchLeft, EARFaceBlendShape::MouthStretchLeft)
119   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchRight, EARFaceBlendShape::MouthStretchRight)
120   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressLeft, EARFaceBlendShape::MouthPressLeft)
121   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressRight, EARFaceBlendShape::MouthPressRight)
122   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownLeft, EARFaceBlendShape::MouthLowerDownLeft)
123   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownRight, EARFaceBlendShape::MouthLowerDownRight)
124   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpLeft, EARFaceBlendShape::MouthUpperUpLeft)
125   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpRight, EARFaceBlendShape::MouthUpperUpRight)
126   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownLeft, EARFaceBlendShape::BrowDownLeft)
127   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownRight, EARFaceBlendShape::BrowDownRight)
128   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpLeft, EARFaceBlendShape::BrowOuterUpLeft)
129   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpRight, EARFaceBlendShape::BrowOuterUpRight)
130   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintLeft, EARFaceBlendShape::CheekSquintLeft)
131   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintRight, EARFaceBlendShape::CheekSquintRight)
132   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerLeft, EARFaceBlendShape::NoseSneerLeft)
133   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerRight, EARFaceBlendShape::NoseSneerRight)
135 Иначе
137   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkLeft, EARFaceBlendShape::EyeBlinkRight)
138   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownLeft, EARFaceBlendShape::EyeLookDownRight)
139   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInLeft, EARFaceBlendShape::EyeLookInRight)
140   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutLeft, EARFaceBlendShape::EyeLookOutRight)
141   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpLeft, EARFaceBlendShape::EyeLookUpRight)
142   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintLeft, EARFaceBlendShape::EyeSquintRight)
143   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideLeft, EARFaceBlendShape::EyeWideRight)
144   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeBlinkRight, EARFaceBlendShape::EyeBlinkLeft)
145   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookDownRight, EARFaceBlendShape::EyeLookDownLeft)
146   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookInRight, EARFaceBlendShape::EyeLookInLeft)
147   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookOutRight, EARFaceBlendShape::EyeLookOutLeft)
148   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeLookUpRight, EARFaceBlendShape::EyeLookUpLeft)
149   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeSquintRight, EARFaceBlendShape::EyeSquintLeft)
150   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationEyeWideRight, EARFaceBlendShape::EyeWideLeft)
151   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawForward, EARFaceBlendShape::JawForward)
152   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawLeft, EARFaceBlendShape::JawRight)
153   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawRight, EARFaceBlendShape::JawLeft)
154   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLeft, EARFaceBlendShape::MouthRight)
155   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRight, EARFaceBlendShape::MouthLeft)
156   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileLeft, EARFaceBlendShape::MouthSmileRight)
157   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthSmileRight, EARFaceBlendShape::MouthSmileLeft)
158   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownLeft, EARFaceBlendShape::MouthFrownRight)
159   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFrownRight, EARFaceBlendShape::MouthFrownLeft)
160   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleLeft, EARFaceBlendShape::MouthDimpleRight)
161   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthDimpleRight, EARFaceBlendShape::MouthDimpleLeft)
162   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchLeft, EARFaceBlendShape::MouthStretchRight)
163   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthStretchRight, EARFaceBlendShape::MouthStretchLeft)
164   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressLeft, EARFaceBlendShape::MouthPressRight)
165   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPressRight, EARFaceBlendShape::MouthPressLeft)
166   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownLeft, EARFaceBlendShape::MouthLowerDownRight)
167   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthLowerDownRight, EARFaceBlendShape::MouthLowerDownLeft)
168   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpLeft, EARFaceBlendShape::MouthUpperUpRight)
169   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthUpperUpRight, EARFaceBlendShape::MouthUpperUpLeft)
170   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownLeft, EARFaceBlendShape::BrowDownRight)
171   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowDownRight, EARFaceBlendShape::BrowDownLeft)
172   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpLeft, EARFaceBlendShape::BrowOuterUpRight)
173   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowOuterUpRight, EARFaceBlendShape::BrowOuterUpLeft)
174   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintLeft, EARFaceBlendShape::CheekSquintRight)
175   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekSquintRight, EARFaceBlendShape::CheekSquintLeft)
176   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerLeft, EARFaceBlendShape::NoseSneerRight)
177   Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationNoseSneerRight, EARFaceBlendShape::NoseSneerLeft)
181 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationJawOpen, EARFaceBlendShape::JawOpen)
182 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthClose, EARFaceBlendShape::MouthClose)
183 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthFunnel, EARFaceBlendShape::MouthFunnel)
184 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthPucker, EARFaceBlendShape::MouthPucker)
185 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRollLower, EARFaceBlendShape::MouthRollLower)
186 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthRollUpper, EARFaceBlendShape::MouthRollUpper)
187 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthShrugLower, EARFaceBlendShape::MouthShrugLower)
188 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationMouthShrugUpper, EARFaceBlendShape::MouthShrugUpper)
189 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationBrowInnerUp, EARFaceBlendShape::BrowInnerUp)
190 Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationCheekPuff, EARFaceBlendShape::CheekPuff)
191 Ветка препроцессора — #if SUPPORTS_ARKIT_2_0
192   Если (FAppleARKitAvailability::SupportsARKit20())
194     Вызывает SET_BLEND_SHAPE(ARBlendShapeLocationTongueOut, EARFaceBlendShape::TongueOut)
196   Иначе
199     Вызывает BlendShapeMap.Add(EARFaceBlendShape::TongueOut, 0.f)
201   Ветка препроцессора — #else
203     Вызывает BlendShapeMap.Add(EARFaceBlendShape::TongueOut, 0.f)
206 Операция — #undef SET_BLEND_SHAPE
208 Возвращает BlendShapeMap
```

<a id="sym-590722"></a>

## MakeAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 22 · function

```
TSharedPtr<FAppleARKitAnchorData> MakeAnchorData(bool bFaceMirrored,ARAnchor * Anchor,const FRotator & AdjustBy,EARFaceTrackingUpdate UpdateSetting,const FTimecode & Timecode,uint32 FrameRate)
```

AST с фрагментами · строки 22–75

```
24 Вызывает SCOPE_CYCLE_COUNTER(STAT_FaceAR_Conversion)
26 Объявляет — TSharedPtr<FAppleARKitAnchorData> NewAnchor;
27 Если ([Anchor isKindOfClass:[ARFaceAnchor class]]) { ARFaceAnchor* FaceAnchor = (ARFaceAnchor*)Anchor; FTransform LeftEyeTransform; FTransform RightEyeTransform; FVector LookAtTarget; #if SUPPORTS_ARKIT_2_0 if (FAppleARKitAvailability::SupportsARKit20()) { LeftEyeTransform = FAppleARKitConversion::ToFTransform(FaceAnchor.leftEyeTransform, AdjustBy); RightEyeTransform = FAppleARKitConversion::ToFTransform(FaceAnchor.rightEyeTransform, AdjustBy); LookAtTarget = FAppleARKitConversion::ToFVector(FaceAnchor.lookAtPoint); } #endif const auto NumVertices = FaceAnchor.geometry.vertexCount; // https://developer.apple.com/documentation/arkit/arfacegeometry/2931118-texturecoordinates // The UV of the face mesh never changes so it can be cached here static TArray<FVector2D> FaceUVData; if (FaceUVData.Num() != NumVertices && FaceAnchor.geometry.textureCoordinates) { FaceUVData.Reset(NumVertices); for (auto Index = 0; Index < NumVertices; ++Index) { const auto& UV = FaceAnchor.geometry.textureCoordinates[Index]; FaceUVData.Add({ UV.x, UV.y }); } } NewAnchor = MakeShared<FAppleARKitAnchorData>( FAppleARKitConversion::ToFGuid(FaceAnchor.identifier), FAppleARKitConversion::ToFTransform(FaceAnchor.transform, AdjustBy), ToBlendShapeMap(bFaceMirrored, FaceAnchor.blendShapes, FAppleARKitConversion::ToFTransform(FaceAnchor.transform, AdjustBy), LeftEyeTransform, RightEyeTransform), UpdateSetting == EARFaceTrackingUpdate::CurvesAndGeo ? ToVertexBuffer(FaceAnchor.geometry.vertices, NumVertices) : TArray<FVector>(), UpdateSetting == EARFaceTrackingUpdate::CurvesAndGeo ? FaceUVData : TArray<FVector2D>(), // Note that this will generate a copy of the UV data LeftEyeTransform, RightEyeTransform, LookAtTarget, Timecode, FrameRate ); // Only convert from 16bit to 32bit once if (UpdateSetting == EARFaceTrackingUpdate::CurvesAndGeo && FAppleARKitAnchorData::FaceIndices.Num() == 0) { FAppleARKitAnchorData::FaceIndices = To32BitIndexBuffer(FaceAnchor.geometry.triangleIndices, FaceAnchor.geometry.triangleCount * 3); } NewAnchor->bIsTracked = FaceAnchor.isTracked; }
74   Возвращает NewAnchor
```

<a id="sym-590723"></a>

## FAppleARKitFaceSupport::FAppleARKitFaceSupport

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 79 · function

```
FAppleARKitFaceSupport::FAppleARKitFaceSupport()
```

AST · строки 79–85

```
79 Инициализирует — : TimecodeProvider(nullptr)
82 Записывает в bFaceMirrored значение false
84 Записывает в LocalDeviceId значение FName(*FPlatformMisc::GetDeviceId())
```

<a id="sym-590724"></a>

## FAppleARKitFaceSupport::~FAppleARKitFaceSupport

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 87 · function

```
FAppleARKitFaceSupport::~FAppleARKitFaceSupport()
```

AST · строки 87–91

```
90 Вызывает check(IsEngineExitRequested())
```

<a id="sym-590725"></a>

## FAppleARKitFaceSupport::Init

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 93 · function

```
void FAppleARKitFaceSupport::Init()
```

AST · строки 93–96

```
95 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-590726"></a>

## FAppleARKitFaceSupport::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 98 · function

```
void FAppleARKitFaceSupport::Shutdown()
```

AST · строки 98–113

```
100 Если (RemoteLiveLinkPublisher.IsValid())
102   Вызывает RemoteLiveLinkPublisher->Shutdown()
104 Записывает в RemoteLiveLinkPublisher значение nullptr
106 Если (LiveLinkFileWriter.IsValid())
108   Вызывает LiveLinkFileWriter->Shutdown()
110 Записывает в LiveLinkFileWriter значение nullptr
112 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-590727"></a>

## FAppleARKitFaceSupport::Exec_Runtime

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 115 · function

```
bool FAppleARKitFaceSupport::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 115–133

```
117 Если (FParse::Command(&Cmd, TEXT("LiveLinkFaceAR")))
119   Объявляет — FString RemoteIp;
120   Если (FParse::Value(Cmd, TEXT("SendTo="), RemoteIp))
123     Записывает в RemoteLiveLinkPublisher значение nullptr
125     Ветка препроцессора — #if PLATFORM_IOS
127       Записывает в RemoteLiveLinkPublisher значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkRemotePublisher(RemoteIp)
129     Возвращает true
132 Возвращает false
```

<a id="sym-590728"></a>

## FAppleARKitFaceSupport::InitRealtimeProviders

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 135 · function

```
void FAppleARKitFaceSupport::InitRealtimeProviders()
```

AST · строки 135–148

```
137 Объявляет — static bool bNeedsInit = true;
138 Если (bNeedsInit)
140   Записывает в bNeedsInit значение false
141   Ветка препроцессора — #if PLATFORM_IOS
143     Записывает в RemoteLiveLinkPublisher значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkRemotePublisher()
145     Записывает в LiveLinkFileWriter значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkLocalFileWriter()
```

<a id="sym-590729"></a>

## FAppleARKitFaceSupport::ToARConfiguration

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 151 · function

```
ARConfiguration * FAppleARKitFaceSupport::ToARConfiguration(UARSessionConfig * SessionConfig,UTimecodeProvider * InProvider)
```

AST с фрагментами · строки 151–205

```
153 Записывает в TimecodeProvider значение InProvider
155 Объявляет — ARFaceTrackingConfiguration* SessionConfiguration = nullptr;
156 Если (SessionConfig->GetSessionType() == EARSessionType::Face)
158   Если (ARFaceTrackingConfiguration.isSupported == FALSE)
160     Возвращает nullptr
162   Операция — SessionConfiguration
166 Вызывает InitRealtimeProviders()
167 Если (LiveLinkFileWriter.IsValid())
169   Вызывает LiveLinkFileWriter->SetTimecodeProvider(TimecodeProvider)
173 Записывает в SessionConfiguration.lightEstimationEnabled значение SessionConfig->GetLightEstimationMode() != EARLightEstimationMode::None
174 Записывает в SessionConfiguration.providesAudioData значение NO
175 Записывает в SessionConfiguration.worldAlignment значение FAppleARKitConversion::ToARWorldAlignment(SessionConfig->GetWorldAlignment())
177 Ветка препроцессора — #if SUPPORTS_ARKIT_1_5
178   Если (FAppleARKitAvailability::SupportsARKit15())
180     Объявляет — ARVideoFormat* Format = FAppleARKitConversion::ToARVideoFormat(SessionConfig->GetDesiredVideoFormat(), ARFaceTrackingConfiguration.supportedVideoFormats, SessionConfig->ShouldUseOptimalVideoFormat());
181     Если (Format != nullptr)
183       Записывает в SessionConfiguration.videoFormat значение Format
188 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
189   Если (FAppleARKitAvailability::SupportsARKit30())
191     Объявляет — const auto RequestedFaces = SessionConfig->GetMaxNumberOfTrackedFaces();
192     Объявляет — const int32 SupportedFaces = [ARFaceTrackingConfiguration supportedNumberOfTrackedFaces];
193     Если (RequestedFaces > SupportedFaces)
195       Вызывает UE_LOGF(LogAppleARKitFace, Warning, "Request to support %d tracked faces but the device only supports %d!", RequestedFaces, SupportedFaces)
197     Записывает в SessionConfiguration.maximumNumberOfTrackedFaces значение FMath::Min(RequestedFaces, SupportedFaces)
202 Записывает в bFaceMirrored значение SessionConfig->GetFaceTrackingDirection() == EARFaceTrackingDirection::FaceMirrored
204 Возвращает SessionConfiguration
```

<a id="sym-590730"></a>

## FAppleARKitFaceSupport::MakeAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 207 · function

```
TArray<TSharedPtr<FAppleARKitAnchorData>> FAppleARKitFaceSupport::MakeAnchorData(NSArray<ARAnchor * > * Anchors,const FRotator & AdjustBy,EARFaceTrackingUpdate UpdateSetting)
```

AST с фрагментами · строки 207–239

```
209 Объявляет — TArray<TSharedPtr<FAppleARKitAnchorData>> AnchorList;
211 Объявляет — const FTimecode& Timecode = TimecodeProvider->GetTimecode();
212 Объявляет — const FFrameRate& FrameRate = TimecodeProvider->GetFrameRate();
214 Объявляет — int32 Rate = 1;
216 Если (FrameRate.IsValid())
218   Записывает в Rate значение int32(FMath::RoundHalfFromZero(FrameRate.AsDecimal()))
221   Если (Rate < 1)
223     Записывает в Rate значение 1
227 Фрагмент с неоднозначным синтаксисом — for (ARAnchor* Anchor in Anchors) { TSharedPtr<FAppleARKitAnchorData> AnchorData = ::MakeAnchorData(bFaceMirrored, Anchor, AdjustBy, UpdateSetting, Timecode, uint32(Rate)); if (AnchorData.IsValid()) { AnchorList.Add(AnchorData); // Process any providers that want real time access to the face curve data ProcessRealTimePublishers(AnchorData); } } return AnchorList;
```

<a id="sym-590731"></a>

## FAppleARKitFaceSupport::GetLiveLinkSubjectName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 241 · function

```
FName FAppleARKitFaceSupport::GetLiveLinkSubjectName(const FGuid & AnchorId)
```

AST · строки 241–261

```
244 Объявляет — FScopeLock Lock(&AnchorIdLock);
245 Если (auto Record = AnchorIdToSubjectName.Find(AnchorId))
247   Возвращает *Record
250 Объявляет — const auto DefaultName = GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingLiveLinkSubjectName();
251 Если (AnchorIdToSubjectName.Num())
253   Объявляет — auto NewName = FString::Printf(TEXT("%s-%d"), *DefaultName.ToString(), AnchorIdToSubjectName.Num());
254   Вызывает AnchorIdToSubjectName.Add(AnchorId, *NewName)
256 Иначе
258   Вызывает AnchorIdToSubjectName.Add(AnchorId, DefaultName)
260 Возвращает AnchorIdToSubjectName[AnchorId]
```

<a id="sym-590732"></a>

## FAppleARKitFaceSupport::ProcessRealTimePublishers

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 263 · function

```
void FAppleARKitFaceSupport::ProcessRealTimePublishers(TSharedPtr<FAppleARKitAnchorData> AnchorData)
```

AST · строки 263–283

```
266 Объявляет — TSharedPtr<FAppleARKitAnchorData> AsyncAnchorCopy = MakeShared<FAppleARKitAnchorData>(*AnchorData);
267 Объявляет — const auto SubjectName = GetLiveLinkSubjectName(AnchorData->AnchorGUID);
268 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, AsyncAnchorCopy, SubjectName]() { const FQualifiedFrameTime FrameTime(AsyncAnchorCopy->Timecode, FFrameRate(AsyncAnchorCopy->FrameRate, 1)); const FARBlendShapeMap& BlendShapes = AsyncAnchorCopy->BlendShapes; if (RemoteLiveLinkPublisher.IsValid()) { RemoteLiveLinkPublisher->PublishBlendShapes(SubjectName, FrameTime, BlendShapes, LocalDeviceId); } if (LiveLinkFileWriter.IsValid()) { LiveLinkFileWriter->PublishBlendShapes(SubjectName, FrameTime, BlendShapes, LocalDeviceId); } })
```

<a id="sym-590733"></a>

## FAppleARKitFaceSupport::ProcessRealTimePublishers::__anon9b33d7d50102

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 269 · function

```
FAppleARKitFaceSupport::ProcessRealTimePublishers::__anon9b33d7d50102()
```

Лямбда AST · строки 269–282

```
268 Захват лямбды — [this, AsyncAnchorCopy, SubjectName]
270 Объявляет — const FQualifiedFrameTime FrameTime(AsyncAnchorCopy->Timecode, FFrameRate(AsyncAnchorCopy->FrameRate, 1));
271 Объявляет — const FARBlendShapeMap& BlendShapes = AsyncAnchorCopy->BlendShapes;
273 Если (RemoteLiveLinkPublisher.IsValid())
275   Вызывает RemoteLiveLinkPublisher->PublishBlendShapes(SubjectName, FrameTime, BlendShapes, LocalDeviceId)
278 Если (LiveLinkFileWriter.IsValid())
280   Вызывает LiveLinkFileWriter->PublishBlendShapes(SubjectName, FrameTime, BlendShapes, LocalDeviceId)
```

<a id="sym-590734"></a>

## FAppleARKitFaceSupport::PublishLiveLinkData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 285 · function

```
void FAppleARKitFaceSupport::PublishLiveLinkData(const FGuid & SessionGuid,TSharedPtr<FAppleARKitAnchorData> Anchor)
```

AST · строки 285–317

```
287 Если (LastSessionId != SessionGuid)
290   Записывает в LastSessionId значение SessionGuid
291   Записывает в AnchorIdToSubjectName значение {}
294 Объявляет — static bool bNeedsInit = true;
295 Если (bNeedsInit)
297   Записывает в bNeedsInit значение false
299   Если (GetMutableDefault<UAppleARKitSettings>()->IsLiveLinkEnabledForFaceTracking())
301     Ветка препроцессора — #if PLATFORM_IOS
302       Записывает в LiveLinkSource значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource()
303       Ветка препроцессора — #else
305         Записывает в LiveLinkSource значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource(FAppleARKitLiveLinkConnectionSettings())
310 Ветка препроцессора — #if PLATFORM_IOS
311   Если (LiveLinkSource.IsValid())
313     Объявляет — const FQualifiedFrameTime FrameTime(Anchor->Timecode, FFrameRate(Anchor->FrameRate, 1));
314     Вызывает LiveLinkSource->PublishBlendShapes(GetLiveLinkSubjectName(Anchor->AnchorGUID), FrameTime, Anchor->BlendShapes, LocalDeviceId)
```

<a id="sym-590735"></a>

## FAppleARKitFaceSupport::DoesSupportFaceAR

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 319 · function

```
bool FAppleARKitFaceSupport::DoesSupportFaceAR()
```

Результат определяет оператор == для левого операнда ARFaceTrackingConfiguration.isSupported и правого операнда TRUE.

AST · строки 319–322

```
321 Возвращает ARFaceTrackingConfiguration.isSupported == TRUE
```

<a id="sym-590736"></a>

## FAppleARKitFaceSupport::GetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 325 · function

```
NSArray<ARVideoFormat * > * FAppleARKitFaceSupport::GetSupportedVideoFormats() const
```

AST · строки 325–333

```
327 Если (FAppleARKitAvailability::SupportsARKit15())
329   Возвращает ARFaceTrackingConfiguration.supportedVideoFormats
332 Возвращает nullptr
```

<a id="sym-590737"></a>

## FAppleARKitFaceSupport::IsARFrameSemanticsSupported

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 337 · function

```
bool FAppleARKitFaceSupport::IsARFrameSemanticsSupported(ARFrameSemantics InSemantics) const
```

AST с фрагментами · строки 337–344

```
339 Если (FAppleARKitAvailability::SupportsARKit30())
341   Возвращает [ARFaceTrackingConfiguration supportsFrameSemantics: InSemantics]
343 Возвращает false
```

<a id="sym-590738"></a>

## FAppleARKitFaceSupport::GetNumberOfTrackedFacesSupported

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.cpp, строка 347 · function

```
int32 FAppleARKitFaceSupport::GetNumberOfTrackedFacesSupported() const
```

AST с фрагментами · строки 347–356

```
349 Ветка препроцессора — #if SUPPORTS_ARKIT_3_0
350   Если (FAppleARKitAvailability::SupportsARKit30())
352     Возвращает [ARFaceTrackingConfiguration supportedNumberOfTrackedFaces]
355 Возвращает 1
```

<a id="sym-590739"></a>

## FAppleARKitFaceSupport::FAppleARKitFaceSupport

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 19 · prototype

```
FAppleARKitFaceSupport::FAppleARKitFaceSupport()
```

[Разбор связанной реализации](symbols-0591.md#sym-590723)

<a id="sym-590740"></a>

## FAppleARKitFaceSupport::~FAppleARKitFaceSupport

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 20 · prototype

```
FAppleARKitFaceSupport::~FAppleARKitFaceSupport()
```

[Разбор связанной реализации](symbols-0591.md#sym-590724)

<a id="sym-590741"></a>

## FAppleARKitFaceSupport::Init

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 22 · prototype

```
void FAppleARKitFaceSupport::Init()
```

[Разбор связанной реализации](symbols-0591.md#sym-590725)

<a id="sym-590742"></a>

## FAppleARKitFaceSupport::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 23 · prototype

```
void FAppleARKitFaceSupport::Shutdown()
```

[Разбор связанной реализации](symbols-0591.md#sym-590726)

<a id="sym-590743"></a>

## FAppleARKitFaceSupport::MakeAnchorData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 28 · prototype

```
TArray<TSharedPtr<FAppleARKitAnchorData>> FAppleARKitFaceSupport::MakeAnchorData(NSArray<ARAnchor * > * NewAnchors,const FRotator & AdjustBy,EARFaceTrackingUpdate UpdateSetting)
```

[Разбор связанной реализации](symbols-0591.md#sym-590730)

Комментарий исходника

```
~IAppleARKitFaceSupport
```

<a id="sym-590744"></a>

## FAppleARKitFaceSupport::ToARConfiguration

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 29 · prototype

```
ARConfiguration * FAppleARKitFaceSupport::ToARConfiguration(UARSessionConfig * InSessionConfig,UTimecodeProvider * InProvider)
```

[Разбор связанной реализации](symbols-0591.md#sym-590729)

<a id="sym-590745"></a>

## FAppleARKitFaceSupport::DoesSupportFaceAR

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 31 · prototype

```
bool FAppleARKitFaceSupport::DoesSupportFaceAR()
```

[Разбор связанной реализации](symbols-0591.md#sym-590735)

<a id="sym-590746"></a>

## FAppleARKitFaceSupport::GetSupportedVideoFormats

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 34 · prototype

```
NSArray<ARVideoFormat * > * FAppleARKitFaceSupport::GetSupportedVideoFormats() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590736)

<a id="sym-590747"></a>

## FAppleARKitFaceSupport::IsARFrameSemanticsSupported

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 38 · prototype

```
bool FAppleARKitFaceSupport::IsARFrameSemanticsSupported(ARFrameSemantics InSemantics) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590737)

<a id="sym-590748"></a>

## FAppleARKitFaceSupport::ProcessRealTimePublishers

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 43 · prototype

```
void FAppleARKitFaceSupport::ProcessRealTimePublishers(TSharedPtr<FAppleARKitAnchorData> AnchorData)
```

[Разбор связанной реализации](symbols-0591.md#sym-590732)

Комментарий исходника

```
Publishes the remote publisher and the file writer if present
```

<a id="sym-590749"></a>

## FAppleARKitFaceSupport::PublishLiveLinkData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 45 · prototype

```
void FAppleARKitFaceSupport::PublishLiveLinkData(const FGuid & SessionGuid,TSharedPtr<FAppleARKitAnchorData> Anchor)
```

[Разбор связанной реализации](symbols-0591.md#sym-590734)

<a id="sym-590750"></a>

## FAppleARKitFaceSupport::GetNumberOfTrackedFacesSupported

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 48 · prototype

```
int32 FAppleARKitFaceSupport::GetNumberOfTrackedFacesSupported() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590738)

<a id="sym-590751"></a>

## FAppleARKitFaceSupport::InitRealtimeProviders

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 51 · prototype

```
void FAppleARKitFaceSupport::InitRealtimeProviders()
```

[Разбор связанной реализации](symbols-0591.md#sym-590728)

Комментарий исходника

```
Inits the real time providers if needed
```

<a id="sym-590752"></a>

## FAppleARKitFaceSupport::GetLiveLinkSubjectName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 53 · prototype

```
FName FAppleARKitFaceSupport::GetLiveLinkSubjectName(const FGuid & AnchorId)
```

[Разбор связанной реализации](symbols-0591.md#sym-590731)

<a id="sym-590753"></a>

## FAppleARKitFaceSupport::Exec_Runtime

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportImpl.h, строка 60 · prototype

```
bool FAppleARKitFaceSupport::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0591.md#sym-590727)

Комментарий исходника

```
~ FSelfRegisteringExec
```

<a id="sym-590754"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FAppleARKitFaceSupportModule,AppleARKitFaceSupport)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-590755"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogAppleARKitFace)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-590756"></a>

## FAppleARKitFaceSupportModule::StartupModule

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.cpp, строка 17 · function

```
void FAppleARKitFaceSupportModule::StartupModule()
```

AST · строки 17–27

```
19 Вызывает ensureMsgf(FModuleManager::Get().LoadModule("AppleARKit"), TEXT("ARKitFaceSupport depends on the AppleARKit module."))
21 Записывает в FaceSupportInstance значение MakeShared<FAppleARKitFaceSupport, ESPMode::ThreadSafe>()
22 Вызывает FaceSupportInstance->Init()
24 Ветка препроцессора — #if PLATFORM_DESKTOP || PLATFORM_ANDROID
25   Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FAppleARKitFaceSupportModule::OnModularFeatureAvailable)
```

<a id="sym-590757"></a>

## FAppleARKitFaceSupportModule::ShutdownModule

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.cpp, строка 29 · function

```
void FAppleARKitFaceSupportModule::ShutdownModule()
```

AST · строки 29–34

```
31 Вызывает LiveLinkSource.Reset()
32 Вызывает FaceSupportInstance->Shutdown()
33 Записывает в FaceSupportInstance значение nullptr
```

<a id="sym-590758"></a>

## FAppleARKitFaceSupportModule::OnModularFeatureAvailable

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.cpp, строка 36 · function

```
void FAppleARKitFaceSupportModule::OnModularFeatureAvailable(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 36–54

```
39 Если (Type == ILiveLinkClient::ModularFeatureName)
42   Вызывает LiveLinkSource.Reset()
44   Объявляет — bool bEnableLiveLinkForFaceTracking = false;
45   Объявляет — FAppleARKitLiveLinkConnectionSettings Settings;
46   Вызывает GConfig->GetBool(TEXT("/Script/AppleARKit.AppleARKitSettings"), TEXT("bEnableLiveLinkForFaceTracking"), bEnableLiveLinkForFaceTracking, GEngineIni)
47   Вызывает GConfig->GetInt(TEXT("/Script/AppleARKit.AppleARKitSettings"), TEXT("LiveLinkPublishingPort"), Settings.Port, GEngineIni)
49   Если (bEnableLiveLinkForFaceTracking || FParse::Param(FCommandLine::Get(), TEXT("EnableLiveLinkFaceTracking")))
51     Записывает в LiveLinkSource значение FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource(Settings)
```

<a id="sym-590759"></a>

## FAppleARKitFaceSupportModule::StartupModule

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.h, строка 13 · prototype

```
void FAppleARKitFaceSupportModule::StartupModule()
```

[Разбор связанной реализации](symbols-0591.md#sym-590756)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-590760"></a>

## FAppleARKitFaceSupportModule::ShutdownModule

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.h, строка 14 · prototype

```
void FAppleARKitFaceSupportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0591.md#sym-590757)

<a id="sym-590761"></a>

## FAppleARKitFaceSupportModule::OnModularFeatureAvailable

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.h, строка 19 · prototype

```
void FAppleARKitFaceSupportModule::OnModularFeatureAvailable(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0591.md#sym-590758)

Комментарий исходника

```
Handler called when a modular feature is made available. Used to start a remote listener after the livelink client is registered.
```

<a id="sym-590762"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitFaceSupportModule.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAppleARKitFace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-590763"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 44 · function

```
TSharedPtr<ILiveLinkSourceARKit> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource()
```

AST · строки 44–56

```
46 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
48 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
50   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
51   Объявляет — TSharedPtr <ILiveLinkSourceARKit> Source = MakeShareable(new FAppleARKitLiveLinkSource());
52   Вызывает LiveLinkClient->AddSource(Source)
53   Возвращает Source
55 Возвращает TSharedPtr<ILiveLinkSourceARKit>()
```

<a id="sym-590764"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 58 · function

```
TSharedPtr<ILiveLinkSourceARKit> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource(const FAppleARKitLiveLinkConnectionSettings & ConnectionSettings)
```

AST · строки 58–73

```
60 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
62 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
64   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
65   Объявляет — TSharedPtr<FAppleARKitLiveLinkSource> Source = MakeShared<FAppleARKitLiveLinkSource>(ConnectionSettings);
66   Вызывает Source->InitializeRemoteListener()
68   Вызывает LiveLinkClient->AddSource(Source)
70   Возвращает Source
72 Возвращает TSharedPtr<ILiveLinkSourceARKit>()
```

<a id="sym-590765"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 75 · function

```
TSharedPtr<IARKitBlendShapePublisher,ESPMode::ThreadSafe> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkRemotePublisher(const FString & RemoteAddr)
```

AST · строки 75–93

```
77 Объявляет — TSharedPtr<IARKitBlendShapePublisher, ESPMode::ThreadSafe> RemoteLiveLinkPublisher;
79 Ветка препроцессора — #if PLATFORM_IOS
81   Объявляет — FAppleARKitLiveLinkRemotePublisher* Publisher = new FAppleARKitLiveLinkRemotePublisher(RemoteAddr);
82   Если (Publisher->InitSendSocket())
84     Записывает в RemoteLiveLinkPublisher значение MakeShareable(Publisher)
86   Иначе
88     Вызывает UE_LOGF(LogAppleARKitFace, Warning, "Failed to create LiveLink remote publisher, so no data will be sent out")
89     Операция — delete Publisher
92 Возвращает RemoteLiveLinkPublisher
```

<a id="sym-590766"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkLocalFileWriter

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 95 · function

```
TSharedPtr<IARKitBlendShapePublisher,ESPMode::ThreadSafe> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkLocalFileWriter()
```

AST · строки 95–114

```
97 Объявляет — TSharedPtr<IARKitBlendShapePublisher, ESPMode::ThreadSafe> LocalFileWriter;
98 Объявляет — FString FileWriterType(TEXT("None"));
99 Вызывает GConfig->GetString(TEXT("/Script/AppleARKit.AppleARKitSettings"), TEXT("FaceTrackingFileWriterType"), FileWriterType, GEngineIni)
100 Если (FileWriterType != TEXT("None"))
102   Объявляет — FAppleARKitLiveLinkFileWriter* FileWriter = nullptr;
103   Если (FileWriterType == TEXT("CSV"))
105     Записывает в FileWriter значение new FAppleARKitLiveLinkFileWriterCsv()
107   Иначе
109     Записывает в FileWriter значение new FAppleARKitLiveLinkFileWriterJson()
111   Записывает в LocalFileWriter значение MakeShareable(FileWriter)
113 Возвращает LocalFileWriter
```

<a id="sym-590767"></a>

## FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 116 · function

```
FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource()
```

AST · строки 116–120

```
117 Инициализирует — : Client(nullptr) , LastFramePublished(0)
119 Пустое тело функции.
```

<a id="sym-590768"></a>

## FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 122 · function

```
FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource(FAppleARKitLiveLinkConnectionSettings InConnectionSettings)
```

AST · строки 122–127

```
123 Инициализирует — : Client(nullptr) , LastFramePublished(0) , ConnectionSettings(MoveTemp(InConnectionSettings))
126 Пустое тело функции.
```

<a id="sym-590769"></a>

## FAppleARKitLiveLinkSource::InitializeRemoteListener

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 129 · function

```
void FAppleARKitLiveLinkSource::InitializeRemoteListener()
```

AST · строки 129–140

```
132 Ветка препроцессора — #if PLATFORM_DESKTOP || PLATFORM_ANDROID
133   Записывает в RemoteListener значение MakeUnique<FAppleARKitLiveLinkRemoteListener>(AsShared())
134   Если (!RemoteListener->InitReceiveSocket(ConnectionSettings.Port))
136     Вызывает RemoteListener.Reset()
137     Вызывает UE_LOGF(LogAppleARKitFace, Warning, "Could not start AppleARKit remote listener on port %d", ConnectionSettings.Port)
```

<a id="sym-590770"></a>

## FAppleARKitLiveLinkSource::ReceiveClient

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 142 · function

```
void FAppleARKitLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 142–146

```
144 Записывает в Client значение InClient
145 Записывает в SourceGuid значение InSourceGuid
```

<a id="sym-590771"></a>

## FAppleARKitLiveLinkSource::InitializeSettings

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 148 · function

```
void FAppleARKitLiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 148–152

```
150 Вызывает FAppleARKitLiveLinkConnectionSettings::StaticStruct()->ExportText(Settings->ConnectionString, &ConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
151 Записывает в Settings->Factory значение UAppleARKitLiveLinkSourceFactory::StaticClass()
```

<a id="sym-590772"></a>

## FAppleARKitLiveLinkSource::IsSourceStillValid

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 154 · function

```
bool FAppleARKitLiveLinkSource::IsSourceStillValid() const
```

Результат определяет оператор != для левого операнда Client и правого операнда nullptr.

AST · строки 154–157

```
156 Возвращает Client != nullptr
```

<a id="sym-590773"></a>

## FAppleARKitLiveLinkSource::RequestSourceShutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 159 · function

```
bool FAppleARKitLiveLinkSource::RequestSourceShutdown()
```

AST · строки 159–164

```
161 Записывает в Client значение nullptr
162 Вызывает RemoteListener.Reset()
163 Возвращает true
```

<a id="sym-590774"></a>

## FAppleARKitLiveLinkSource::GetSourceMachineName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 166 · function

```
FText FAppleARKitLiveLinkSource::GetSourceMachineName() const
```

AST · строки 166–169

```
168 Возвращает FText().FromString(FPlatformProcess::ComputerName())
```

<a id="sym-590775"></a>

## FAppleARKitLiveLinkSource::GetSourceStatus

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 171 · function

```
FText FAppleARKitLiveLinkSource::GetSourceStatus() const
```

Возвращает результат NSLOCTEXT с аргументами  "AppleARKitLiveLink", "AppleARKitLiveLinkStatus", "Active" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает NSLOCTEXT( "AppleARKitLiveLink", "AppleARKitLiveLinkStatus", "Active" )
```

<a id="sym-590776"></a>

## FAppleARKitLiveLinkSource::GetSourceType

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 176 · function

```
FText FAppleARKitLiveLinkSource::GetSourceType() const
```

AST · строки 176–182

```
178 Объявляет — FNumberFormattingOptions Options;
179 Записывает в Options.UseGrouping значение false
181 Возвращает FText::Format(NSLOCTEXT("AppleARKitLiveLink", "AppleARKitLiveLinkSourceType", "ARKit Port: {0}"), FText::AsNumber(ConnectionSettings.Port, &Options))
```

<a id="sym-590777"></a>

## ParseEnumName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 184 · function

```
FName ParseEnumName(FName EnumName)
```

AST · строки 184–189

```
186 Объявляет — const int32 BlendShapeEnumNameLength = 19;
187 Объявляет — FString EnumString = EnumName.ToString();
188 Возвращает FName(*EnumString.Right(EnumString.Len() - BlendShapeEnumNameLength))
```

<a id="sym-590778"></a>

## FAppleARKitLiveLinkSource::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 191 · function

```
void FAppleARKitLiveLinkSource::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId)
```

AST · строки 191–247

```
193 Вызывает SCOPE_CYCLE_COUNTER(STAT_FaceAR_Local_PublishLiveLink)
195 Вызывает check(Client != nullptr)
198 Вызывает check(IsInGameThread())
201 Объявляет — const UEnum* EnumPtr = StaticEnum<EARFaceBlendShape>();
202 Если (EnumPtr == nullptr)
204   Завершает вызов без значения
207 Объявляет — const FLiveLinkSubjectKey SubjectKey(SourceGuid, SubjectName);
211 Объявляет — FBlendShapeStaticData* BlendShapeDataPtr = BlendShapePerDeviceMap.Find(DeviceId);
212 Если (BlendShapeDataPtr == nullptr)
214   Вызывает UpdateStaticData(SubjectName, FaceBlendShapes, DeviceId)
217 Иначе
217   Если (SubjectKey != BlendShapeDataPtr->SubjectKey)
220     Вызывает Client->RemoveSubject_AnyThread(BlendShapeDataPtr->SubjectKey)
222     Вызывает UpdateStaticData(SubjectName, FaceBlendShapes, DeviceId)
225 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct(FLiveLinkBaseFrameData::StaticStruct());
226 Объявляет — FLiveLinkBaseFrameData* FrameData = FrameDataStruct.Cast<FLiveLinkBaseFrameData>();
227 Записывает в FrameData->WorldTime значение FPlatformTime::Seconds()
228 Записывает в FrameData->MetaData.SceneTime значение FrameTime
229 Вызывает FrameData->PropertyValues.Reserve((int32)EARFaceBlendShape::MAX)
232 Цикл — for (int32 Shape = 0; Shape < (int32)EARFaceBlendShape::MAX; Shape++)
234   Если (FaceBlendShapes.Contains((EARFaceBlendShape)Shape))
236     Объявляет — const float CurveValue = FaceBlendShapes.FindChecked((EARFaceBlendShape)Shape);
237     Вызывает FrameData->PropertyValues.Add(CurveValue)
243 Вызывает check(FrameData->PropertyValues.Num() == BlendShapePerDeviceMap.FindChecked(DeviceId).StaticData.PropertyNames.Num())
246 Вызывает Client->PushSubjectFrameData_AnyThread(SubjectKey, MoveTemp(FrameDataStruct))
```

<a id="sym-590779"></a>

## FAppleARKitLiveLinkSource::UpdateStaticData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 250 · function

```
void FAppleARKitLiveLinkSource::UpdateStaticData(FName SubjectName,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId)
```

AST · строки 250–279

```
253 Объявляет — FBlendShapeStaticData& BlendShapeData = BlendShapePerDeviceMap.FindOrAdd(DeviceId);
254 Записывает в BlendShapeData.SubjectKey значение FLiveLinkSubjectKey(SourceGuid, SubjectName)
257 Вызывает BlendShapeData.StaticData.PropertyNames.Reset((int32)EARFaceBlendShape::MAX)
260 Объявляет — const UEnum* EnumPtr = StaticEnum<EARFaceBlendShape>();
261 Цикл — for (int32 Shape = 0; Shape < (int32)EARFaceBlendShape::MAX; Shape++)
263   Если (FaceBlendShapes.Contains((EARFaceBlendShape)Shape))
267     Объявляет — const FName ShapeName = ParseEnumName(EnumPtr->GetNameByValue(Shape));
268     Вызывает BlendShapeData.StaticData.PropertyNames.Add(ShapeName)
273 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct(FLiveLinkBaseStaticData::StaticStruct());
274 Объявляет — FLiveLinkBaseStaticData* BaseStaticData = StaticDataStruct.Cast<FLiveLinkBaseStaticData>();
275 Записывает в BaseStaticData->PropertyNames значение BlendShapeData.StaticData.PropertyNames
277 Вызывает UE_LOGF(LogAppleARKitFace, Verbose, "Pushing AppleARKit Subject '%ls' with %d blend shapes", *SubjectName.ToString(), BaseStaticData->PropertyNames.Num())
278 Вызывает Client->PushSubjectStaticData_AnyThread(BlendShapeData.SubjectKey, ULiveLinkBasicRole::StaticClass(), MoveTemp(StaticDataStruct))
```

<a id="sym-590780"></a>

## FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 293 · function

```
FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher(const FString & InRemoteIp)
```

AST · строки 293–298

```
293 Инициализирует — : RemoteIp(InRemoteIp), SendSocket(nullptr), SendBuffer(MAX_BLEND_SHAPE_PACKET_SIZE)
297 Пустое тело функции.
```

<a id="sym-590781"></a>

## FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 300 · function

```
FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher()
```

AST · строки 300–304

```
300 Инициализирует — : SendSocket(nullptr), SendBuffer(MAX_BLEND_SHAPE_PACKET_SIZE)
303 Пустое тело функции.
```

<a id="sym-590782"></a>

## FAppleARKitLiveLinkRemotePublisher::~FAppleARKitLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 306 · function

```
FAppleARKitLiveLinkRemotePublisher::~FAppleARKitLiveLinkRemotePublisher()
```

AST · строки 306–314

```
308 Если (SendSocket != nullptr)
310   Вызывает SendSocket->Close()
311   Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
312   Вызывает SocketSub->DestroySocket(SendSocket)
```

<a id="sym-590783"></a>

## FAppleARKitLiveLinkRemotePublisher::InitSendSocket

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 316 · function

```
bool FAppleARKitLiveLinkRemotePublisher::InitSendSocket()
```

AST · строки 316–329

```
318 Объявляет — TSharedRef<FInternetAddr> Addr = GetSendAddress();
319 Если (Addr->IsValid())
321   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
323   Записывает в SendSocket значение SocketSubsystem->CreateSocket(NAME_DGram, TEXT("FAppleARKitLiveLinkRemotePublisher socket"), Addr->GetProtocolType())
324   Вызывает SendSocket->SetReuseAddr()
325   Вызывает SendSocket->SetNonBlocking()
326   Вызывает UE_LOGF(LogAppleARKitFace, Log, "Sending LiveLink face AR data to address (%ls)", *Addr->ToString(true))
328 Возвращает SendSocket != nullptr
```

<a id="sym-590784"></a>

## FAppleARKitLiveLinkRemotePublisher::GetSendAddress

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 331 · function

```
TSharedRef<FInternetAddr> FAppleARKitLiveLinkRemotePublisher::GetSendAddress()
```

AST · строки 331–349

```
333 Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
334 Объявляет — TSharedRef<FInternetAddr> SendAddr = SocketSub->CreateInternetAddr();
336 Если (!RemoteIp.Len())
338   Вызывает FParse::Value(FCommandLine::Get(), TEXT("LiveLinkRemoteIp="), RemoteIp)
341 Если (RemoteIp.Len())
343   Объявляет — int32 LiveLinkPort = GetMutableDefault<UAppleARKitSettings>()->GetLiveLinkPublishingPort();
344   Вызывает SendAddr->SetPort(LiveLinkPort)
345   Объявляет — bool bIsValid = false;
346   Вызывает SendAddr->SetIp(*RemoteIp, bIsValid)
348 Возвращает SendAddr
```

<a id="sym-590785"></a>

## FAppleARKitLiveLinkRemotePublisher::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 351 · function

```
void FAppleARKitLiveLinkRemotePublisher::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId)
```

AST · строки 351–386

```
353 Если (SendSocket != nullptr)
355   Вызывает SCOPE_CYCLE_COUNTER(STAT_FaceAR_Remote_PublishLiveLink)
357   Вызывает SendBuffer.Reset()
358   Операция — SendBuffer << BLEND_SHAPE_PACKET_VER
359   Операция — SendBuffer << DeviceId
360   Операция — SendBuffer << SubjectName
361   Операция — SendBuffer << FrameTime
362   Объявляет — uint8 BlendShapeCount = (uint8)EARFaceBlendShape::MAX;
363   Вызывает check(FaceBlendShapes.Num() == BlendShapeCount)
364   Операция — SendBuffer << BlendShapeCount
366   Цикл — for (uint8 BlendShapeIndex = 0; BlendShapeIndex < BlendShapeCount; BlendShapeIndex++)
368     Операция — SendBuffer << FaceBlendShapes.FindChecked((EARFaceBlendShape)BlendShapeIndex)
372   Объявляет — uint32 SourceBufferSize = SendBuffer.GetByteCount();
373   Вызывает check(SourceBufferSize <= MAX_BLEND_SHAPE_PACKET_SIZE && "Max packet size for face blends was exceeded")
374   Объявляет — int32 AmountSent = 0;
375   Если (!SendSocket->SendTo(SendBuffer, SourceBufferSize, AmountSent, *GetSendAddress()) || AmountSent != SourceBufferSize)
378     Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
379     Вызывает UE_LOGF(LogAppleARKitFace, Verbose, "Failed to send face AR packet with error (%ls). Packet size (%d), sent (%d)", SocketSub->GetSocketError(), SourceBufferSize, AmountSent)
381   Вызывает INC_DWORD_STAT(STAT_FaceAR_LiveLink_PacketsSent)
382   Вызывает INC_DWORD_STAT(STAT_FaceAR_Total_LiveLink_PacketsSent)
383   Вызывает INC_DWORD_STAT_BY(STAT_FaceAR_LiveLink_BytesSent, AmountSent)
384   Вызывает INC_DWORD_STAT_BY(STAT_FaceAR_Total_LiveLink_BytesSent, AmountSent)
```

<a id="sym-590786"></a>

## FAppleARKitLiveLinkRemoteListener::FAppleARKitLiveLinkRemoteListener

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 388 · function

```
FAppleARKitLiveLinkRemoteListener::FAppleARKitLiveLinkRemoteListener(const TSharedPtr<ILiveLinkSourceARKit> & ArkitSource)
```

AST · строки 388–393

```
389 Инициализирует — : RecvSocket(nullptr) , Source(ArkitSource)
392 Вызывает RecvBuffer.AddUninitialized(MAX_BLEND_SHAPE_PACKET_SIZE)
```

<a id="sym-590787"></a>

## FAppleARKitLiveLinkRemoteListener::~FAppleARKitLiveLinkRemoteListener

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 395 · function

```
FAppleARKitLiveLinkRemoteListener::~FAppleARKitLiveLinkRemoteListener()
```

AST · строки 395–407

```
397 Если (RecvSocket != nullptr)
399   Вызывает RecvSocket->Close()
401   Если (!IsEngineExitRequested())
403     Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get();
404     Вызывает SocketSub->DestroySocket(RecvSocket)
```

<a id="sym-590788"></a>

## FAppleARKitLiveLinkRemoteListener::InitReceiveSocket

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 409 · function

```
bool FAppleARKitLiveLinkRemoteListener::InitReceiveSocket(int32 Port)
```

AST · строки 409–432

```
411 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
412 Объявляет — TSharedRef<FInternetAddr> Addr = SocketSubsystem->GetLocalBindAddr(*GLog);
414 Вызывает Addr->SetPort(Port)
416 Записывает в RecvSocket значение SocketSubsystem->CreateSocket(NAME_DGram, TEXT("FAppleARKitLiveLinkRemoteListener socket"), Addr->GetProtocolType())
417 Если (RecvSocket != nullptr)
419   Вызывает RecvSocket->SetReuseAddr()
420   Вызывает RecvSocket->SetNonBlocking()
421   Вызывает RecvSocket->SetRecvErr()
423   Если (!RecvSocket->Bind(*Addr))
425     Вызывает SocketSubsystem->DestroySocket(RecvSocket)
426     Записывает в RecvSocket значение nullptr
427     Вызывает UE_LOGF(LogAppleARKitFace, Warning, "Failed to bind to the listen port (%ls) for LiveLink face AR receiving with error (%ls)", *Addr->ToString(true), SocketSubsystem->GetSocketError())
431 Возвращает RecvSocket != nullptr
```

<a id="sym-590789"></a>

## FAppleARKitLiveLinkRemoteListener::Tick

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 434 · function

```
void FAppleARKitLiveLinkRemoteListener::Tick(float DeltaTime)
```

AST · строки 434–502

```
436 Вызывает SCOPE_CYCLE_COUNTER(STAT_FaceAR_ReceiveLiveLink)
438 Объявляет — uint32 BytesPending = 0;
439 Цикл с условием — while (RecvSocket->HasPendingData(BytesPending))
441   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
442   Объявляет — TSharedRef<FInternetAddr> Sender = SocketSubsystem->CreateInternetAddr();
444   Объявляет — int32 BytesRead = 0;
445   Если (RecvSocket->RecvFrom(RecvBuffer.GetData(), RecvBuffer.Num(), BytesRead, *Sender) && // Make sure the packet is a complete one and ignore if it is not BytesRead > MIN_BLEND_SHAPE_PACKET_SIZE)
449     Вызывает INC_DWORD_STAT(STAT_FaceAR_LiveLink_PacketsRecv)
450     Вызывает INC_DWORD_STAT(STAT_FaceAR_Total_LiveLink_PacketsRecv)
451     Вызывает INC_DWORD_STAT_BY(STAT_FaceAR_LiveLink_BytesRecv, BytesRead)
452     Вызывает INC_DWORD_STAT_BY(STAT_FaceAR_Total_LiveLink_BytesRecv, BytesRead)
454     Объявляет — uint8 PacketVer = 0;
455     Объявляет — FName SubjectName;
456     Объявляет — uint8 BlendShapeCount = (uint8)EARFaceBlendShape::MAX;
457     Объявляет — FName DeviceId;
458     Объявляет — FQualifiedFrameTime FrameTime;
460     Объявляет — FNboSerializeFromBuffer FromBuffer(RecvBuffer.GetData(), BytesRead);
462     Операция — FromBuffer >> PacketVer
463     Если (FromBuffer.HasOverflow() || PacketVer != BLEND_SHAPE_PACKET_VER)
465       Вызывает UE_LOGF(LogAppleARKitFace, Verbose, "Packet overflow reading the packet version for the face AR packet")
466       Завершает вызов без значения
468     Операция — FromBuffer >> DeviceId
469     Операция — FromBuffer >> SubjectName
470     Операция — FromBuffer >> FrameTime
471     Операция — FromBuffer >> BlendShapeCount
472     Если (FromBuffer.HasOverflow() || BlendShapeCount != (uint8)EARFaceBlendShape::MAX)
474       Вызывает UE_LOGF(LogAppleARKitFace, Verbose, "Packet overflow reading the face AR packet's non-array fields")
475       Завершает вызов без значения
479     Цикл — for (uint8 BlendShapeIndex = 0; BlendShapeIndex < BlendShapeCount && !FromBuffer.HasOverflow(); BlendShapeIndex++)
481       Объявляет — float Value = 0.f;
482       Операция — FromBuffer >> Value
483       Вызывает BlendShapes.Add((EARFaceBlendShape)BlendShapeIndex, Value)
486     Если (!FromBuffer.HasOverflow())
488       Если (TSharedPtr<ILiveLinkSourceARKit> ArkitSource = Source.Pin())
490         Если (ArkitSource->IsSourceStillValid())
492           Вызывает ArkitSource->PublishBlendShapes(SubjectName, FrameTime, BlendShapes, DeviceId)
496     Иначе
498       Вызывает UE_LOGF(LogAppleARKitFace, Verbose, "Packet overflow reading the face AR packet's array of blend shapes")
```

<a id="sym-590790"></a>

## FAppleARKitLiveLinkFileWriter::FAppleARKitLiveLinkFileWriter

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 504 · function

```
FAppleARKitLiveLinkFileWriter::FAppleARKitLiveLinkFileWriter(const TCHAR * InFileExtension)
```

AST · строки 504–508

```
505 Инициализирует — : FileExtension(InFileExtension)
507 Вызывает UAppleARKitSettings::CreateFaceTrackingLogDir()
```

<a id="sym-590791"></a>

## FAppleARKitLiveLinkFileWriter::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 510 · function

```
void FAppleARKitLiveLinkFileWriter::Shutdown()
```

AST · строки 510–517

```
513 Если (!GetMutableDefault<UAppleARKitSettings>()->ShouldFaceTrackingLogPerFrame())
515   Вызывает SaveFileData()
```

<a id="sym-590792"></a>

## FAppleARKitLiveLinkFileWriter::SetTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 519 · function

```
void FAppleARKitLiveLinkFileWriter::SetTimecodeProvider(UTimecodeProvider * InTimecodeProvider)
```

Выполняет присваивание TimecodeProvider из InTimecodeProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 519–522

```
521 Записывает в TimecodeProvider значение InTimecodeProvider
```

<a id="sym-590793"></a>

## FAppleARKitLiveLinkFileWriter::SaveFileData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 524 · function

```
void FAppleARKitLiveLinkFileWriter::SaveFileData()
```

AST · строки 524–533

```
526 Объявляет — FString SaveData;
528 Записывает в SaveData значение BuildSaveData()
530 Вызывает FFileHelper::SaveStringToFile(SaveData, *GenerateFilePath(), FFileHelper::EEncodingOptions::ForceAnsi)
532 Вызывает FrameHistory.Empty()
```

<a id="sym-590794"></a>

## FAppleARKitLiveLinkFileWriter::GenerateFilePath

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 535 · function

```
FString FAppleARKitLiveLinkFileWriter::GenerateFilePath()
```

AST · строки 535–546

```
537 Объявляет — FTimecode Timecode = TimecodeProvider->GetTimecode();
538 Объявляет — FDateTime DateTime = FDateTime::UtcNow();
539 Объявляет — const FString UserDir = FPlatformProcess::UserDir();
540 Объявляет — const FString DeviceNameString = DeviceName.ToString();
541 Объявляет — const FString& FaceDir = GetMutableDefault<UAppleARKitSettings>()->GetFaceTrackingLogDir();
542 Объявляет — const TCHAR* SubDir = FaceDir.Len() > 0 ? *FaceDir : TEXT("FaceTracking");
543 Возвращает FString::Printf(TEXT("%s%s/%s_%d-%d-%d-%d-%d-%d-%d%s"), *UserDir, SubDir, *DeviceNameString, DateTime.GetYear(), DateTime.GetMonth(), DateTime.GetDay(), Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames, *FileExtension)
```

<a id="sym-590795"></a>

## FAppleARKitLiveLinkFileWriter::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 548 · function

```
void FAppleARKitLiveLinkFileWriter::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId)
```

AST · строки 548–565

```
550 Объявляет — FScopeLock ScopeLock(&CriticalSection);
552 Если (!GetMutableDefault<UAppleARKitSettings>()->IsFaceTrackingLoggingEnabled())
554   Завершает вызов без значения
557 Записывает в DeviceName значение DeviceId
559 Операция — new(FrameHistory) FFaceTrackingFrame(FrameTime, FaceBlendShapes)
561 Если (GetMutableDefault<UAppleARKitSettings>()->ShouldFaceTrackingLogPerFrame())
563   Вызывает SaveFileData()
```

<a id="sym-590796"></a>

## FAppleARKitLiveLinkFileWriter::Exec_Runtime

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 567 · function

```
bool FAppleARKitLiveLinkFileWriter::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 567–579

```
569 Если (FParse::Command(&Cmd, TEXT("FaceAR")))
571   Если (FParse::Command(&Cmd, TEXT("WriteCurveFile")))
573     Объявляет — FScopeLock ScopeLock(&CriticalSection);
574     Вызывает SaveFileData()
575     Возвращает true
578 Возвращает false
```

<a id="sym-590797"></a>

## FAppleARKitLiveLinkFileWriterCsv::FAppleARKitLiveLinkFileWriterCsv

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 581 · function

```
FAppleARKitLiveLinkFileWriterCsv::FAppleARKitLiveLinkFileWriterCsv()
```

AST · строки 581–600

```
582 Инициализирует — : FAppleARKitLiveLinkFileWriter(TEXT(".csv"))
585 Вызывает check(IsInGameThread())
587 Записывает в CsvFrameHeader значение TEXT("Timecode, FrameRate")
588 Объявляет — const UEnum *EnumPtr = StaticEnum<EARFaceBlendShape>();
589 Если (EnumPtr != nullptr)
592   Цикл — for (int32 Shape = 0; Shape < (int32) EARFaceBlendShape::MAX; Shape++)
594     Объявляет — FName EnumName = ParseEnumName(EnumPtr->GetNameByValue(Shape));
595     Объявляет — FString EnumString(EnumName.ToString());
596     Обновляет CsvFrameHeader операцией += с TEXT(", ") + EnumString
599 Обновляет CsvFrameHeader операцией += с TEXT("\r\n")
```

<a id="sym-590798"></a>

## FAppleARKitLiveLinkFileWriterCsv::BuildCsvRow

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 603 · function

```
FString FAppleARKitLiveLinkFileWriterCsv::BuildCsvRow(const FFaceTrackingFrame & Frame)
```

AST · строки 603–627

```
605 Объявляет — FTimecode Timecode;
606 Объявляет — double Rate = 1.0;
607 Объявляет — double FramesAsDecimal = 0.0;
609 Если (Frame.FrameTime.Rate.IsValid())
611   Записывает в Timecode значение FTimecode::FromFrameNumber(Frame.FrameTime.Time.GetFrame(), Frame.FrameTime.Rate)
612   Записывает в Rate значение Frame.FrameTime.Rate.AsDecimal()
613   Записывает в FramesAsDecimal значение double(Timecode.Frames) + Frame.FrameTime.Time.GetSubFrame()
616 Объявляет — FString SaveData = FString::Printf(TEXT("%02d:%02d:%02d:%02.3f, %.3f"), Timecode.Hours, Timecode.Minutes, Timecode.Seconds, FramesAsDecimal, Rate);
620 Цикл — for (int32 Shape = 0; Shape < (int32)EARFaceBlendShape::MAX; Shape++)
622   Объявляет — float Value = Frame.BlendShapes.FindChecked((EARFaceBlendShape)Shape);
623   Обновляет SaveData операцией += с FString::Printf(TEXT(", %.3f"), Value)
625 Обновляет SaveData операцией += с TEXT("\r\n")
626 Возвращает SaveData
```

<a id="sym-590799"></a>

## FAppleARKitLiveLinkFileWriterCsv::BuildSaveData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 629 · function

```
FString FAppleARKitLiveLinkFileWriterCsv::BuildSaveData()
```

AST · строки 629–640

```
631 Объявляет — FString SaveData(CsvFrameHeader);
634 Перебор — for (const FFaceTrackingFrame& Frame : FrameHistory)
636   Обновляет SaveData операцией += с BuildCsvRow(Frame)
639 Возвращает SaveData
```

<a id="sym-590800"></a>

## FAppleARKitLiveLinkFileWriterJson::FAppleARKitLiveLinkFileWriterJson

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 642 · function

```
FAppleARKitLiveLinkFileWriterJson::FAppleARKitLiveLinkFileWriterJson()
```

AST · строки 642–659

```
643 Инициализирует — : FAppleARKitLiveLinkFileWriter(TEXT(".json"))
646 Вызывает check(IsInGameThread())
648 Объявляет — const UEnum *EnumPtr = StaticEnum<EARFaceBlendShape>();
649 Если (EnumPtr != nullptr)
652   Цикл — for (int32 Shape = 0; Shape < (int32) EARFaceBlendShape::MAX; Shape++)
654     Объявляет — FName EnumName = ParseEnumName(EnumPtr->GetNameByValue(Shape));
655     Объявляет — FString EnumString(EnumName.ToString());
656     Вызывает BlendShapeJsonKeyNames.Add(EnumString)
```

<a id="sym-590801"></a>

## FAppleARKitLiveLinkFileWriterJson::BuildJsonRow

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 661 · function

```
FString FAppleARKitLiveLinkFileWriterJson::BuildJsonRow(const FFaceTrackingFrame & Frame)
```

AST · строки 661–691

```
663 Объявляет — FTimecode Timecode;
664 Объявляет — double Rate = 1.0;
665 Объявляет — double FramesAsDecimal = 0.0;
667 Если (Frame.FrameTime.Rate.IsValid())
669   Записывает в Timecode значение FTimecode::FromFrameNumber(Frame.FrameTime.Time.GetFrame(), Frame.FrameTime.Rate)
670   Записывает в Rate значение Frame.FrameTime.Rate.AsDecimal()
671   Записывает в FramesAsDecimal значение double(Timecode.Frames) + Frame.FrameTime.Time.GetSubFrame()
674 Объявляет — FString SaveData = FString::Printf(TEXT("\t{\r\n\t\t\"TimeCode\" :\r\n\t\t{\r\n\t\t\t\"Hours\" : %d,\r\n\t\t\t\"Minutes\" : %d,\r\n\t\t\t\"Seconds\" : %d,\r\n\t\t\t\"Frames\" : %.3f\r\n\t\t},\r\n"), Timecode.Hours, Timecode.Minutes, Timecode.Seconds, FramesAsDecimal);
676 Обновляет SaveData операцией += с FString::Printf(TEXT("\t\t\"FrameRate\" : %.3f,\r\n"), Rate)
677 Объявляет — bool bNeedsComma = false;
679 Цикл — for (int32 Shape = 0; Shape < (int32)EARFaceBlendShape::MAX; Shape++)
681   Если (bNeedsComma)
683     Обновляет SaveData операцией += с TEXT(",\r\n")
685   Объявляет — float Value = Frame.BlendShapes.FindChecked((EARFaceBlendShape)Shape);
686   Обновляет SaveData операцией += с FString::Printf(TEXT("\t\t\"%s\" : %.3f"), *BlendShapeJsonKeyNames[Shape], Value)
687   Записывает в bNeedsComma значение true
689 Обновляет SaveData операцией += с TEXT("\r\n\t}")
690 Возвращает SaveData
```

<a id="sym-590802"></a>

## FAppleARKitLiveLinkFileWriterJson::BuildSaveData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.cpp, строка 693 · function

```
FString FAppleARKitLiveLinkFileWriterJson::BuildSaveData()
```

AST · строки 693–712

```
695 Объявляет — FString SaveData;
696 Обновляет SaveData операцией += с TEXT("{\r\n")
697 Обновляет SaveData операцией += с TEXT("\t\"Frames\" : [\r\n")
698 Объявляет — bool bNeedsComma = false;
700 Перебор — for (const FFaceTrackingFrame& Frame : FrameHistory)
702   Если (bNeedsComma)
704     Обновляет SaveData операцией += с TEXT(",\r\n")
706   Обновляет SaveData операцией += с BuildJsonRow(Frame)
707   Записывает в bNeedsComma значение true
709 Обновляет SaveData операцией += с TEXT("\t]\r\n")
710 Обновляет SaveData операцией += с TEXT("}\r\n")
711 Возвращает SaveData
```

<a id="sym-590803"></a>

## FNboSerializeToBuffer::FNboSerializeToBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 28 · prototype

```
FNboSerializeToBuffer::FNboSerializeToBuffer(void)
```

Комментарий исходника

```
Hidden on purpose
```

<a id="sym-590804"></a>

## FNboSerializeToBuffer::FNboSerializeToBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 47 · function

```
FNboSerializeToBuffer::FNboSerializeToBuffer(uint32 Size)
```

AST · строки 47–53

```
47 Инициализирует — : NumBytes(0), bHasOverflowed(false)
51 Вызывает Data.Empty(Size)
52 Вызывает Data.AddZeroed(Size)
```

<a id="sym-590805"></a>

## FNboSerializeToBuffer::operator uint8*

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 58 · function

```
FNboSerializeToBuffer::operator uint8*(void) const
```

Границы Ctags · строки 58–61

```
60 Возвращает (uint8*)Data.GetData()
```

<a id="sym-590806"></a>

## FNboSerializeToBuffer::GetBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 66 · function

```
const TArray<uint8> & FNboSerializeToBuffer::GetBuffer(void) const
```

Границы Ctags · строки 66–69

```
68 Возвращает Data
```

<a id="sym-590807"></a>

## FNboSerializeToBuffer::GetByteCount

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 74 · function

```
uint32 FNboSerializeToBuffer::GetByteCount(void) const
```

AST · строки 74–77

```
76 Возвращает NumBytes
```

<a id="sym-590808"></a>

## FNboSerializeToBuffer::GetBufferSize

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 82 · function

```
uint32 FNboSerializeToBuffer::GetBufferSize(void) const
```

AST · строки 82–85

```
84 Возвращает (uint32)Data.Num()
```

<a id="sym-590809"></a>

## FNboSerializeToBuffer::TrimBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 90 · function

```
void FNboSerializeToBuffer::TrimBuffer()
```

AST · строки 90–96

```
92 Если (GetBufferSize() > GetByteCount())
94   Вызывает Data.RemoveAt(GetByteCount(), GetBufferSize()-GetByteCount())
```

<a id="sym-590810"></a>

## FNboSerializeToBuffer::Reset

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 101 · function

```
void FNboSerializeToBuffer::Reset()
```

AST · строки 101–105

```
103 Записывает в NumBytes значение 0
104 Записывает в bHasOverflowed значение false
```

<a id="sym-590811"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 110 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const char Ch)
```

Границы Ctags · строки 110–122

```
112 Если (!Ar.HasOverflow() && Ar.NumBytes + 1 <= Ar.GetBufferSize())
114   Записывает в Ar.Data[Ar.NumBytes++] значение Ch
116 Иначе
118   Записывает в Ar.bHasOverflowed значение true
121 Возвращает Ar
```

<a id="sym-590812"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 127 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const uint8 & B)
```

Границы Ctags · строки 127–139

```
129 Если (!Ar.HasOverflow() && Ar.NumBytes + 1 <= Ar.GetBufferSize())
131   Записывает в Ar.Data[Ar.NumBytes++] значение B
133 Иначе
135   Записывает в Ar.bHasOverflowed значение true
138 Возвращает Ar
```

<a id="sym-590813"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 145 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const TEnumAsByte<TEnum> & B)
```

Границы Ctags · строки 145–148

```
147 Возвращает Ar << *(uint8*)&B
```

<a id="sym-590814"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 153 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const int32 & I)
```

Границы Ctags · строки 153–156

```
155 Возвращает Ar << *(uint32*)&I
```

<a id="sym-590815"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 161 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const uint32 & D)
```

Границы Ctags · строки 161–177

```
163 Если (!Ar.HasOverflow() && Ar.NumBytes + 4 <= Ar.GetBufferSize())
165   Записывает в Ar.Data[Ar.NumBytes + 0] значение (D >> 24) & 0xFF
166   Записывает в Ar.Data[Ar.NumBytes + 1] значение (D >> 16) & 0xFF
167   Записывает в Ar.Data[Ar.NumBytes + 2] значение (D >> 8) & 0xFF
168   Записывает в Ar.Data[Ar.NumBytes + 3] значение D & 0xFF
169   Обновляет Ar.NumBytes операцией += с 4
171 Иначе
173   Записывает в Ar.bHasOverflowed значение true
176 Возвращает Ar
```

<a id="sym-590816"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 182 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const uint64 & Q)
```

Границы Ctags · строки 182–202

```
184 Если (!Ar.HasOverflow() && Ar.NumBytes + 8 <= Ar.GetBufferSize())
186   Записывает в Ar.Data[Ar.NumBytes + 0] значение (Q >> 56) & 0xFF
187   Записывает в Ar.Data[Ar.NumBytes + 1] значение (Q >> 48) & 0xFF
188   Записывает в Ar.Data[Ar.NumBytes + 2] значение (Q >> 40) & 0xFF
189   Записывает в Ar.Data[Ar.NumBytes + 3] значение (Q >> 32) & 0xFF
190   Записывает в Ar.Data[Ar.NumBytes + 4] значение (Q >> 24) & 0xFF
191   Записывает в Ar.Data[Ar.NumBytes + 5] значение (Q >> 16) & 0xFF
192   Записывает в Ar.Data[Ar.NumBytes + 6] значение (Q >> 8) & 0xFF
193   Записывает в Ar.Data[Ar.NumBytes + 7] значение Q & 0xFF
194   Обновляет Ar.NumBytes операцией += с 8
196 Иначе
198   Записывает в Ar.bHasOverflowed значение true
201 Возвращает Ar
```

<a id="sym-590817"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 207 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const float & F)
```

Границы Ctags · строки 207–211

```
209 Объявляет — uint32 Value = *(uint32*)&F;
210 Возвращает Ar << Value
```

<a id="sym-590818"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 216 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const double & Dbl)
```

Границы Ctags · строки 216–220

```
218 Объявляет — uint64 Value = *(uint64*)&Dbl;
219 Возвращает Ar << Value
```

<a id="sym-590819"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 225 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FString & String)
```

Границы Ctags · строки 225–251

```
228 Объявляет — FTCHARToUTF8 Converted(*String);
229 Объявляет — int32 Len = Converted.Length();
231 Операция — Ar << Len
233 Если (!Ar.HasOverflow() && Ar.NumBytes + Len <= Ar.GetBufferSize())
236   Если (Len > 0)
238     Объявляет — ANSICHAR* Ptr = (ANSICHAR*)Converted.Get();
241     Вызывает FMemory::Memcpy(&Ar.Data[Ar.NumBytes], Ptr,Len)
242     Обновляет Ar.NumBytes операцией += с Len
245 Иначе
247   Записывает в Ar.bHasOverflowed значение true
250 Возвращает Ar
```

<a id="sym-590820"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 256 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const TCHAR * String)
```

Границы Ctags · строки 256–282

```
259 Объявляет — FTCHARToUTF8 Converted(String);
260 Объявляет — int32 Len = Converted.Length();
262 Операция — Ar << Len
264 Если (!Ar.HasOverflow() && Ar.NumBytes + Len <= Ar.GetBufferSize())
267   Если (Len > 0)
269     Объявляет — ANSICHAR* Ptr = (ANSICHAR*)Converted.Get();
272     Вызывает FMemory::Memcpy(&Ar.Data[Ar.NumBytes], Ptr, Len)
273     Обновляет Ar.NumBytes операцией += с Len
276 Иначе
278   Записывает в Ar.bHasOverflowed значение true
281 Возвращает Ar
```

<a id="sym-590821"></a>

## FNboSerializeToBuffer::AddString

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 287 · function

```
FNboSerializeToBuffer & FNboSerializeToBuffer::AddString(const ANSICHAR * String,const int32 Length)
```

Границы Ctags · строки 287–309

```
290 Объявляет — int32 Len = Length;
291 Операция — (*this) << Len
293 Если (!HasOverflow() && NumBytes + Len <= GetBufferSize())
296   Если (String)
299     Вызывает FMemory::Memcpy(&Data[NumBytes],String,Len)
300     Обновляет NumBytes операцией += с Len
303 Иначе
305   Записывает в bHasOverflowed значение true
308 Возвращает *this
```

<a id="sym-590822"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 314 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FName & Name)
```

Границы Ctags · строки 314–319

```
316 Объявляет — const FString NameString = Name.ToString();
317 Операция — Ar << NameString
318 Возвращает Ar
```

<a id="sym-590823"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 325 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FInternetAddr & Addr)
```

Границы Ctags · строки 325–334

```
327 Объявляет — uint32 OutIp;
328 Вызывает Addr.GetIp(OutIp)
329 Операция — Ar << OutIp
330 Объявляет — int32 OutPort;
331 Вызывает Addr.GetPort(OutPort)
332 Операция — Ar << OutPort
333 Возвращает Ar
```

<a id="sym-590824"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 339 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FGuid & Guid)
```

Границы Ctags · строки 339–346

```
341 Операция — Ar << Guid.A
342 Операция — Ar << Guid.B
343 Операция — Ar << Guid.C
344 Операция — Ar << Guid.D
345 Возвращает Ar
```

<a id="sym-590825"></a>

## operator <<

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 351 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FQualifiedFrameTime & FrameTime)
```

Границы Ctags · строки 351–358

```
353 Операция — Ar << FrameTime.Time.FrameNumber.Value
354 Операция — Ar << FrameTime.Time.GetSubFrame()
355 Операция — Ar << FrameTime.Rate.Numerator
356 Операция — Ar << FrameTime.Rate.Denominator
357 Возвращает Ar
```

<a id="sym-590826"></a>

## FNboSerializeToBuffer::WriteBinary

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 366 · function

```
void FNboSerializeToBuffer::WriteBinary(const uint8 * Buffer,uint32 NumToWrite)
```

AST · строки 366–377

```
368 Если (!HasOverflow() && NumBytes + NumToWrite <= GetBufferSize())
370   Вызывает FMemory::Memcpy(&Data[NumBytes],Buffer,NumToWrite)
371   Обновляет NumBytes операцией += с NumToWrite
373 Иначе
375   Записывает в bHasOverflowed значение true
```

<a id="sym-590827"></a>

## FNboSerializeToBuffer::GetRawBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 382 · function

```
uint8 * FNboSerializeToBuffer::GetRawBuffer(uint32 Offset)
```

AST · строки 382–385

```
384 Возвращает &Data[Offset]
```

<a id="sym-590828"></a>

## FNboSerializeToBuffer::SkipAheadBy

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 392 · function

```
void FNboSerializeToBuffer::SkipAheadBy(uint32 Amount)
```

AST · строки 392–402

```
394 Если (!HasOverflow() && NumBytes + Amount <= GetBufferSize())
396   Обновляет NumBytes операцией += с Amount
398 Иначе
400   Записывает в bHasOverflowed значение true
```

<a id="sym-590829"></a>

## FNboSerializeToBuffer::HasOverflow

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 405 · function

```
bool FNboSerializeToBuffer::HasOverflow(void) const
```

AST · строки 405–408

```
407 Возвращает bHasOverflowed
```

<a id="sym-590830"></a>

## FNboSerializeFromBuffer::FNboSerializeFromBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 431 · prototype

```
FNboSerializeFromBuffer::FNboSerializeFromBuffer(void)
```

Комментарий исходника

```
Hidden on purpose
```

<a id="sym-590831"></a>

## FNboSerializeFromBuffer::FNboSerializeFromBuffer

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 440 · function

```
FNboSerializeFromBuffer::FNboSerializeFromBuffer(const uint8 * InData,int32 Length)
```

AST · строки 440–446

```
440 Инициализирует — : Data(InData), NumBytes(Length), CurrentOffset(0), bHasOverflowed(false)
445 Пустое тело функции.
```

<a id="sym-590832"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 451 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,char & Ch)
```

Границы Ctags · строки 451–462

```
453 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 1 <= Ar.NumBytes)
455   Записывает в Ch значение Ar.Data[Ar.CurrentOffset++]
457 Иначе
459   Записывает в Ar.bHasOverflowed значение true
461 Возвращает Ar
```

<a id="sym-590833"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 467 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,uint8 & B)
```

Границы Ctags · строки 467–478

```
469 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 1 <= Ar.NumBytes)
471   Записывает в B значение Ar.Data[Ar.CurrentOffset++]
473 Иначе
475   Записывает в Ar.bHasOverflowed значение true
477 Возвращает Ar
```

<a id="sym-590834"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 483 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,TEnumAsByte<TEnum> & B)
```

Границы Ctags · строки 483–486

```
485 Возвращает Ar >> *(uint8*)&B
```

<a id="sym-590835"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 491 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,int32 & I)
```

Границы Ctags · строки 491–494

```
493 Возвращает Ar >> *(uint32*)&I
```

<a id="sym-590836"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 499 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,uint32 & D)
```

Границы Ctags · строки 499–515

```
501 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 4 <= Ar.NumBytes)
503   Объявляет — uint32 D1 = Ar.Data[Ar.CurrentOffset + 0];
504   Объявляет — uint32 D2 = Ar.Data[Ar.CurrentOffset + 1];
505   Объявляет — uint32 D3 = Ar.Data[Ar.CurrentOffset + 2];
506   Объявляет — uint32 D4 = Ar.Data[Ar.CurrentOffset + 3];
507   Записывает в D значение D1 << 24 | D2 << 16 | D3 << 8 | D4
508   Обновляет Ar.CurrentOffset операцией += с 4
510 Иначе
512   Записывает в Ar.bHasOverflowed значение true
514 Возвращает Ar
```

<a id="sym-590837"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 520 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,uint64 & Q)
```

Границы Ctags · строки 520–539

```
522 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 8 <= Ar.NumBytes)
524   Записывает в Q значение ((uint64)Ar.Data[Ar.CurrentOffset + 0] << 56) | ((uint64)Ar.Data[Ar.CurrentOffset + 1] << 48) | ((uint64)Ar.Data[Ar.CurrentOffset + 2] << 40) | ((uint64)Ar.Data[Ar.CurrentOffset + 3] << 32) | ((uint64)Ar.Data[Ar.CurrentOffset + 4] << 24) | ((uint64)Ar.Data[Ar.CurrentOffset + 5] << 16) | ((uint64)Ar.Data[Ar.CurrentOffset + 6] << 8) | (uint64)Ar.Data[Ar.CurrentOffset + 7]
532   Обновляет Ar.CurrentOffset операцией += с 8
534 Иначе
536   Записывает в Ar.bHasOverflowed значение true
538 Возвращает Ar
```

<a id="sym-590838"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 544 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,float & F)
```

Границы Ctags · строки 544–547

```
546 Возвращает Ar >> *(uint32*)&F
```

<a id="sym-590839"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 552 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,double & Dbl)
```

Границы Ctags · строки 552–555

```
554 Возвращает Ar >> *(uint64*)&Dbl
```

<a id="sym-590840"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 560 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FString & String)
```

Границы Ctags · строки 560–594

```
563 Объявляет — int32 Len = 0;
564 Операция — Ar >> Len
567 Объявляет — const bool bSizeOk = (Len >= 0) && (Len <= (Ar.NumBytes - Ar.CurrentOffset));
568 Если (!Ar.HasOverflow() && bSizeOk)
571   Если (Len > 0)
573     Объявляет — char* Temp = (char*)FMemory_Alloca(Len + 1);
575     Вызывает FMemory::Memcpy(Temp, &Ar.Data[Ar.CurrentOffset], Len)
576     Записывает в Temp[Len] значение '\0'
578     Объявляет — FUTF8ToTCHAR Converted(Temp);
579     Объявляет — TCHAR* Ptr = (TCHAR*)Converted.Get();
580     Записывает в String значение Ptr
581     Обновляет Ar.CurrentOffset операцией += с Len
583   Иначе
585     Вызывает String.Empty()
588 Иначе
590   Записывает в Ar.bHasOverflowed значение true
593 Возвращает Ar
```

<a id="sym-590841"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 599 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FName & Name)
```

Границы Ctags · строки 599–605

```
601 Объявляет — FString NameString;
602 Операция — Ar >> NameString
603 Записывает в Name значение FName(*NameString)
604 Возвращает Ar
```

<a id="sym-590842"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 610 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FInternetAddr & Addr)
```

Границы Ctags · строки 610–619

```
612 Объявляет — uint32 InIp = 0;
613 Операция — Ar >> InIp
614 Вызывает Addr.SetIp(InIp)
615 Объявляет — int32 InPort = 0;
616 Операция — Ar >> InPort
617 Вызывает Addr.SetPort(InPort)
618 Возвращает Ar
```

<a id="sym-590843"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 624 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FGuid & Guid)
```

Границы Ctags · строки 624–631

```
626 Операция — Ar >> Guid.A
627 Операция — Ar >> Guid.B
628 Операция — Ar >> Guid.C
629 Операция — Ar >> Guid.D
630 Возвращает Ar
```

<a id="sym-590844"></a>

## operator >>

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 636 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FQualifiedFrameTime & FrameTime)
```

Границы Ctags · строки 636–649

```
638 Объявляет — int32 FrameNumber;
639 Объявляет — float SubFrame;
641 Операция — Ar >> FrameNumber
642 Операция — Ar >> SubFrame
643 Операция — Ar >> FrameTime.Rate.Numerator
644 Операция — Ar >> FrameTime.Rate.Denominator
646 Записывает в FrameTime.Time значение FFrameTime(FrameNumber, SubFrame)
648 Возвращает Ar
```

<a id="sym-590845"></a>

## FNboSerializeFromBuffer::ReadBinary

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 657 · function

```
void FNboSerializeFromBuffer::ReadBinary(uint8 * OutBuffer,uint32 NumToRead)
```

AST · строки 657–668

```
659 Если (!HasOverflow() && CurrentOffset + (int32)NumToRead <= NumBytes)
661   Вызывает FMemory::Memcpy(OutBuffer,&Data[CurrentOffset],NumToRead)
662   Обновляет CurrentOffset операцией += с NumToRead
664 Иначе
666   Записывает в bHasOverflowed значение true
```

<a id="sym-590846"></a>

## FNboSerializeFromBuffer::Seek

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 675 · function

```
void FNboSerializeFromBuffer::Seek(int32 Pos)
```

AST · строки 675–687

```
677 Вызывает checkSlow(Pos >= 0)
679 Если (!HasOverflow() && Pos < NumBytes)
681   Записывает в CurrentOffset значение Pos
683 Иначе
685   Записывает в bHasOverflowed значение true
```

<a id="sym-590847"></a>

## FNboSerializeFromBuffer::Tell

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 690 · function

```
int32 FNboSerializeFromBuffer::Tell(void) const
```

AST · строки 690–693

```
692 Возвращает CurrentOffset
```

<a id="sym-590848"></a>

## FNboSerializeFromBuffer::HasOverflow

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 696 · function

```
bool FNboSerializeFromBuffer::HasOverflow(void) const
```

AST · строки 696–699

```
698 Возвращает bHasOverflowed
```

<a id="sym-590849"></a>

## FNboSerializeFromBuffer::AvailableToRead

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 702 · function

```
int32 FNboSerializeFromBuffer::AvailableToRead(void) const
```

AST · строки 702–705

```
704 Возвращает FMath::Max<int32>(0,NumBytes - CurrentOffset)
```

<a id="sym-590850"></a>

## FNboSerializeFromBuffer::GetBufferSize

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 710 · function

```
int32 FNboSerializeFromBuffer::GetBufferSize(void) const
```

AST · строки 710–713

```
712 Возвращает NumBytes
```

<a id="sym-590851"></a>

## FAppleARKitLiveLinkRemoteListener::FAppleARKitLiveLinkRemoteListener

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 729 · prototype

```
FAppleARKitLiveLinkRemoteListener::FAppleARKitLiveLinkRemoteListener(const TSharedPtr<ILiveLinkSourceARKit> & ArkitSource)
```

[Разбор связанной реализации](symbols-0591.md#sym-590786)

<a id="sym-590852"></a>

## FAppleARKitLiveLinkRemoteListener::~FAppleARKitLiveLinkRemoteListener

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 730 · prototype

```
FAppleARKitLiveLinkRemoteListener::~FAppleARKitLiveLinkRemoteListener()
```

[Разбор связанной реализации](symbols-0591.md#sym-590787)

<a id="sym-590853"></a>

## FAppleARKitLiveLinkRemoteListener::Tick

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 733 · prototype

```
void FAppleARKitLiveLinkRemoteListener::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0591.md#sym-590789)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-590854"></a>

## FAppleARKitLiveLinkRemoteListener::IsTickable

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 734 · function

```
bool FAppleARKitLiveLinkRemoteListener::IsTickable() const
```

Результат определяет оператор != для левого операнда RecvSocket и правого операнда nullptr.

AST · строки 734–734

```
734 Возвращает RecvSocket != nullptr
```

<a id="sym-590855"></a>

## FAppleARKitLiveLinkRemoteListener::GetStatId

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 735 · function

```
TStatId FAppleARKitLiveLinkRemoteListener::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAppleARKitLiveLinkRemoteListener, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAppleARKitLiveLinkRemoteListener, STATGROUP_Tickables)
```

<a id="sym-590856"></a>

## FAppleARKitLiveLinkRemoteListener::IsTickableInEditor

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 739 · function

```
bool FAppleARKitLiveLinkRemoteListener::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 739–739

```
739 Возвращает true
```

<a id="sym-590857"></a>

## FAppleARKitLiveLinkRemoteListener::IsTickableWhenPaused

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 740 · function

```
bool FAppleARKitLiveLinkRemoteListener::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 740–740

```
740 Возвращает true
```

<a id="sym-590858"></a>

## FAppleARKitLiveLinkRemoteListener::InitReceiveSocket

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 743 · prototype

```
bool FAppleARKitLiveLinkRemoteListener::InitReceiveSocket(int32 Port)
```

[Разбор связанной реализации](symbols-0591.md#sym-590788)

<a id="sym-590859"></a>

## FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 763 · prototype

```
FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher()
```

[Разбор связанной реализации](symbols-0591.md#sym-590781)

<a id="sym-590860"></a>

## FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 764 · prototype

```
FAppleARKitLiveLinkRemotePublisher::FAppleARKitLiveLinkRemotePublisher(const FString & InRemoteIp)
```

[Разбор связанной реализации](symbols-0591.md#sym-590780)

<a id="sym-590861"></a>

## FAppleARKitLiveLinkRemotePublisher::~FAppleARKitLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 765 · prototype

```
FAppleARKitLiveLinkRemotePublisher::~FAppleARKitLiveLinkRemotePublisher()
```

[Разбор связанной реализации](symbols-0591.md#sym-590782)

<a id="sym-590862"></a>

## FAppleARKitLiveLinkRemotePublisher::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 768 · prototype

```
void FAppleARKitLiveLinkRemotePublisher::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId=NAME_None)
```

[Разбор связанной реализации](symbols-0591.md#sym-590785)

Комментарий исходника

```
IARKitBlendShapePublisher interface
```

<a id="sym-590863"></a>

## FAppleARKitLiveLinkRemotePublisher::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 769 · function

```
void FAppleARKitLiveLinkRemotePublisher::Shutdown()
```

AST · строки 769–769

```
769 Пустое тело функции.
```

<a id="sym-590864"></a>

## FAppleARKitLiveLinkRemotePublisher::InitSendSocket

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 772 · prototype

```
bool FAppleARKitLiveLinkRemotePublisher::InitSendSocket()
```

[Разбор связанной реализации](symbols-0591.md#sym-590783)

<a id="sym-590865"></a>

## FAppleARKitLiveLinkRemotePublisher::GetSendAddress

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 775 · prototype

```
TSharedRef<FInternetAddr> FAppleARKitLiveLinkRemotePublisher::GetSendAddress()
```

[Разбор связанной реализации](symbols-0591.md#sym-590784)

<a id="sym-590866"></a>

## FAppleARKitLiveLinkFileWriter::~FAppleARKitLiveLinkFileWriter

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 791 · function

```
FAppleARKitLiveLinkFileWriter::~FAppleARKitLiveLinkFileWriter()
```

AST · строки 791–791

```
791 Пустое тело функции.
```

<a id="sym-590867"></a>

## FAppleARKitLiveLinkFileWriter::SetTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 792 · prototype

```
void FAppleARKitLiveLinkFileWriter::SetTimecodeProvider(UTimecodeProvider * InTimecodeProvider=nullptr)
```

[Разбор связанной реализации](symbols-0591.md#sym-590792)

<a id="sym-590868"></a>

## FAppleARKitLiveLinkFileWriter::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 793 · prototype

```
void FAppleARKitLiveLinkFileWriter::Shutdown()
```

[Разбор связанной реализации](symbols-0591.md#sym-590791)

<a id="sym-590869"></a>

## FAppleARKitLiveLinkFileWriter::FAppleARKitLiveLinkFileWriter

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 796 · prototype

```
FAppleARKitLiveLinkFileWriter::FAppleARKitLiveLinkFileWriter(const TCHAR * InFileExtension)
```

[Разбор связанной реализации](symbols-0591.md#sym-590790)

<a id="sym-590870"></a>

## FAppleARKitLiveLinkFileWriter::FFaceTrackingFrame::FFaceTrackingFrame

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 800 · function

```
FAppleARKitLiveLinkFileWriter::FFaceTrackingFrame::FFaceTrackingFrame(const FQualifiedFrameTime & InFrameTime,const FARBlendShapeMap & InBlendShapes)
```

AST · строки 800–804

```
801 Инициализирует — : FrameTime(InFrameTime) , BlendShapes(InBlendShapes)
803 Пустое тело функции.
```

<a id="sym-590871"></a>

## FAppleARKitLiveLinkFileWriter::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 811 · prototype

```
void FAppleARKitLiveLinkFileWriter::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId=NAME_None)
```

[Разбор связанной реализации](symbols-0591.md#sym-590795)

Комментарий исходника

```
IARKitBlendShapePublisher interface
```

<a id="sym-590872"></a>

## FAppleARKitLiveLinkFileWriter::Exec_Runtime

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 815 · prototype

```
bool FAppleARKitLiveLinkFileWriter::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0591.md#sym-590796)

Комментарий исходника

```
~ FSelfRegisteringExec
```

<a id="sym-590873"></a>

## FAppleARKitLiveLinkFileWriter::BuildSaveData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 818 · prototype

```
FString FAppleARKitLiveLinkFileWriter::BuildSaveData()
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590874"></a>

## FAppleARKitLiveLinkFileWriter::SaveFileData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 820 · prototype

```
void FAppleARKitLiveLinkFileWriter::SaveFileData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590793)

<a id="sym-590875"></a>

## FAppleARKitLiveLinkFileWriter::GenerateFilePath

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 821 · prototype

```
FString FAppleARKitLiveLinkFileWriter::GenerateFilePath()
```

[Разбор связанной реализации](symbols-0591.md#sym-590794)

<a id="sym-590876"></a>

## FAppleARKitLiveLinkFileWriterJson::FAppleARKitLiveLinkFileWriterJson

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 843 · prototype

```
FAppleARKitLiveLinkFileWriterJson::FAppleARKitLiveLinkFileWriterJson()
```

[Разбор связанной реализации](symbols-0591.md#sym-590800)

<a id="sym-590877"></a>

## FAppleARKitLiveLinkFileWriterJson::~FAppleARKitLiveLinkFileWriterJson

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 844 · function

```
FAppleARKitLiveLinkFileWriterJson::~FAppleARKitLiveLinkFileWriterJson()
```

AST · строки 844–844

```
844 Пустое тело функции.
```

<a id="sym-590878"></a>

## FAppleARKitLiveLinkFileWriterJson::BuildSaveData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 848 · prototype

```
FString FAppleARKitLiveLinkFileWriterJson::BuildSaveData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590802)

Комментарий исходника

```
~ FAppleARKitLiveLinkFileWriter
```

<a id="sym-590879"></a>

## FAppleARKitLiveLinkFileWriterJson::BuildJsonRow

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 849 · prototype

```
FString FAppleARKitLiveLinkFileWriterJson::BuildJsonRow(const FFaceTrackingFrame & Frame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590801)

<a id="sym-590880"></a>

## FAppleARKitLiveLinkFileWriterCsv::FAppleARKitLiveLinkFileWriterCsv

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 860 · prototype

```
FAppleARKitLiveLinkFileWriterCsv::FAppleARKitLiveLinkFileWriterCsv()
```

[Разбор связанной реализации](symbols-0591.md#sym-590797)

<a id="sym-590881"></a>

## FAppleARKitLiveLinkFileWriterCsv::~FAppleARKitLiveLinkFileWriterCsv

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 861 · function

```
FAppleARKitLiveLinkFileWriterCsv::~FAppleARKitLiveLinkFileWriterCsv()
```

AST · строки 861–861

```
861 Пустое тело функции.
```

<a id="sym-590882"></a>

## FAppleARKitLiveLinkFileWriterCsv::BuildSaveData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 865 · prototype

```
FString FAppleARKitLiveLinkFileWriterCsv::BuildSaveData()
```

[Разбор связанной реализации](symbols-0591.md#sym-590799)

Комментарий исходника

```
~ FAppleARKitLiveLinkFileWriter
```

<a id="sym-590883"></a>

## FAppleARKitLiveLinkFileWriterCsv::BuildCsvRow

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 866 · prototype

```
FString FAppleARKitLiveLinkFileWriterCsv::BuildCsvRow(const FFaceTrackingFrame & Frame)
```

[Разбор связанной реализации](symbols-0591.md#sym-590798)

<a id="sym-590884"></a>

## FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 878 · prototype

```
FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590767)

<a id="sym-590885"></a>

## FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 880 · prototype

```
FAppleARKitLiveLinkSource::FAppleARKitLiveLinkSource(FAppleARKitLiveLinkConnectionSettings InConnectionSettings)
```

[Разбор связанной реализации](symbols-0591.md#sym-590768)

Комментарий исходника

```
Constructor invoked from the AppleARKitLiveLinkSourceFactory wit the settings specified by the user.
```

<a id="sym-590886"></a>

## FAppleARKitLiveLinkSource::~FAppleARKitLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 881 · function

```
FAppleARKitLiveLinkSource::~FAppleARKitLiveLinkSource()
```

AST · строки 881–881

```
881 Пустое тело функции.
```

<a id="sym-590887"></a>

## FAppleARKitLiveLinkSource::InitializeRemoteListener

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 884 · prototype

```
void FAppleARKitLiveLinkSource::InitializeRemoteListener()
```

[Разбор связанной реализации](symbols-0591.md#sym-590769)

Комментарий исходника

```
Bind the remote listener to the port provided by this source's connection settings.
```

<a id="sym-590888"></a>

## FAppleARKitLiveLinkSource::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 886 · function

```
void FAppleARKitLiveLinkSource::Shutdown()
```

AST · строки 886–886

```
886 Пустое тело функции.
```

<a id="sym-590889"></a>

## FAppleARKitLiveLinkSource::ReceiveClient

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 889 · prototype

```
void FAppleARKitLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0591.md#sym-590770)

Комментарий исходника

```
ILiveLinkSource interface
```

<a id="sym-590890"></a>

## FAppleARKitLiveLinkSource::InitializeSettings

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 890 · prototype

```
void FAppleARKitLiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0591.md#sym-590771)

<a id="sym-590891"></a>

## FAppleARKitLiveLinkSource::IsSourceStillValid

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 891 · prototype

```
bool FAppleARKitLiveLinkSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590772)

<a id="sym-590892"></a>

## FAppleARKitLiveLinkSource::RequestSourceShutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 892 · prototype

```
bool FAppleARKitLiveLinkSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0591.md#sym-590773)

<a id="sym-590893"></a>

## FAppleARKitLiveLinkSource::GetSourceMachineName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 893 · prototype

```
FText FAppleARKitLiveLinkSource::GetSourceMachineName() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590774)

<a id="sym-590894"></a>

## FAppleARKitLiveLinkSource::GetSourceStatus

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 894 · prototype

```
FText FAppleARKitLiveLinkSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590775)

<a id="sym-590895"></a>

## FAppleARKitLiveLinkSource::GetSourceType

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 895 · prototype

```
FText FAppleARKitLiveLinkSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590776)

<a id="sym-590896"></a>

## FAppleARKitLiveLinkSource::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 899 · prototype

```
void FAppleARKitLiveLinkSource::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId=NAME_None)
```

[Разбор связанной реализации](symbols-0591.md#sym-590778)

Комментарий исходника

```
IARKitBlendShapePublisher interface
```

<a id="sym-590897"></a>

## FAppleARKitLiveLinkSource::UpdateStaticData

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSource.h, строка 903 · prototype

```
void FAppleARKitLiveLinkSource::UpdateStaticData(FName SubjectName,const FARBlendShapeMap & FaceBlendShapes,FName DeviceId)
```

[Разбор связанной реализации](symbols-0591.md#sym-590779)

Комментарий исходника

```
Update static data property names from blend shape map. Should only happen once per subject name. Pushes static data to livelink to register subject
```

<a id="sym-590898"></a>

## UAppleARKitLiveLinkSourceFactory::GetSourceDisplayName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSourceFactory.cpp, строка 13 · function

```
FText UAppleARKitLiveLinkSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "Apple ARKit Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("SourceDisplayName", "Apple ARKit Source")
```

<a id="sym-590899"></a>

## UAppleARKitLiveLinkSourceFactory::GetSourceTooltip

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSourceFactory.cpp, строка 18 · function

```
FText UAppleARKitLiveLinkSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Allows creation of an AppleARKit LiveLink source. ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("SourceTooltip", "Allows creation of an AppleARKit LiveLink source. ")
```

<a id="sym-590900"></a>

## UAppleARKitLiveLinkSourceFactory::BuildCreationPanel

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSourceFactory.cpp, строка 23 · function

```
TSharedPtr<SWidget> UAppleARKitLiveLinkSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 23–27

```
25 Возвращает SNew(SAppleARKitLiveLinkSourceFactory) .OnConnectionSettingsAccepted(FOnConnectionSettingsAccepted::CreateUObject(this, &UAppleARKitLiveLinkSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated))
```

<a id="sym-590901"></a>

## UAppleARKitLiveLinkSourceFactory::CreateSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSourceFactory.cpp, строка 29 · function

```
TSharedPtr<ILiveLinkSource> UAppleARKitLiveLinkSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 29–41

```
31 Объявляет — FAppleARKitLiveLinkConnectionSettings ConnectionSettings;
32 Если (!ConnectionString.IsEmpty())
34   Вызывает FAppleARKitLiveLinkConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("UAppleARKitLiveLinkSourceFactory"))
37 Объявляет — TSharedPtr<FAppleARKitLiveLinkSource> Source = MakeShared<FAppleARKitLiveLinkSource>(ConnectionSettings);
38 Вызывает Source->InitializeRemoteListener()
40 Возвращает Source
```

<a id="sym-590902"></a>

## UAppleARKitLiveLinkSourceFactory::CreateSourceFromSettings

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/AppleARKitLiveLinkSourceFactory.cpp, строка 43 · function

```
void UAppleARKitLiveLinkSourceFactory::CreateSourceFromSettings(const FAppleARKitLiveLinkConnectionSettings & InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 43–52

```
45 Объявляет — FString ConnectionString;
46 Вызывает FAppleARKitLiveLinkConnectionSettings::StaticStruct()->ExportText(ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
48 Объявляет — TSharedPtr<FAppleARKitLiveLinkSource> SharedPtr = MakeShared<FAppleARKitLiveLinkSource>(InConnectionSettings);
49 Вызывает SharedPtr->InitializeRemoteListener()
51 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-590903"></a>

## SAppleARKitLiveLinkSourceFactory::Construct

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/SAppleARKitLiveLinkSourceFactory.cpp, строка 16 · function

```
void SAppleARKitLiveLinkSourceFactory::Construct(const FArguments & Args)
```

AST · строки 16–50

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
21   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
22   Объявляет — FDetailsViewArgs DetailArgs;
23   Записывает в DetailArgs.bAllowSearch значение false
24   Записывает в DetailArgs.bShowScrollBar значение false
26   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
28   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FAppleARKitLiveLinkConnectionSettings::StaticStruct())
29   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
30   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
32   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SAppleARKitLiveLinkSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-590904"></a>

## SAppleARKitLiveLinkSourceFactory::OnSettingsAccepted

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/SAppleARKitLiveLinkSourceFactory.cpp, строка 52 · function

```
FReply SAppleARKitLiveLinkSourceFactory::OnSettingsAccepted()
```

AST · строки 52–60

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
56   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
59 Возвращает FReply::Handled()
```

<a id="sym-590905"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/SAppleARKitLiveLinkSourceFactory.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnConnectionSettingsAccepted,const FAppleARKitLiveLinkConnectionSettings &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConnectionSettingsAccepted,const FAppleARKitLiveLinkConnectionSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-590906"></a>

## SAppleARKitLiveLinkSourceFactory::SLATE_BEGIN_ARGS

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/SAppleARKitLiveLinkSourceFactory.h, строка 21 · function

```
SAppleARKitLiveLinkSourceFactory::SLATE_BEGIN_ARGS(SAppleARKitLiveLinkSourceFactory)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-590907"></a>

## SAppleARKitLiveLinkSourceFactory::SLATE_EVENT

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/SAppleARKitLiveLinkSourceFactory.h, строка 23 · prototype

```
SAppleARKitLiveLinkSourceFactory::SLATE_EVENT(FOnConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-590908"></a>

## SAppleARKitLiveLinkSourceFactory::OnSettingsAccepted

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Private/SAppleARKitLiveLinkSourceFactory.h, строка 37 · prototype

```
FReply SAppleARKitLiveLinkSourceFactory::OnSettingsAccepted()
```

[Разбор связанной реализации](symbols-0591.md#sym-590904)

<a id="sym-590909"></a>

## FNetQuantizeFaceCurve::FNetQuantizeFaceCurve

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 34 · function

```
GENERATED_USTRUCT_BODY () FNetQuantizeFaceCurve::FNetQuantizeFaceCurve()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-590910"></a>

## FNetQuantizeFaceCurve::FNetQuantizeFaceCurve

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 38 · function

```
FNetQuantizeFaceCurve::FNetQuantizeFaceCurve(EARFaceBlendShape InBlendShape,float InAmount)
```

AST · строки 38–42

```
39 Инициализирует — : BlendShape((uint8)InBlendShape) , Amount(ConvertAmountToInt(InAmount))
41 Пустое тело функции.
```

<a id="sym-590911"></a>

## FNetQuantizeFaceCurve::GetAmountAsFloat

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 44 · function

```
float FNetQuantizeFaceCurve::GetAmountAsFloat() const
```

Возвращает результат ConvertAmountToFloat с аргументами Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ConvertAmountToFloat(Amount)
```

<a id="sym-590912"></a>

## FNetQuantizeFaceCurve::GetBlendShape

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 49 · function

```
EARFaceBlendShape FNetQuantizeFaceCurve::GetBlendShape() const
```

AST · строки 49–53

```
51 Вызывает check(BlendShape < (uint8)EARFaceBlendShape::MAX)
52 Возвращает (EARFaceBlendShape)BlendShape
```

<a id="sym-590913"></a>

## FNetQuantizeFaceCurve::NetSerialize

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 55 · function

```
bool FNetQuantizeFaceCurve::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 55–71

```
57 Объявляет — uint16 Value = 0;
58 Если (Ar.IsSaving())
60   Записывает в Value значение ((uint8)Amount | (BlendShape << 8))
61   Операция — Ar << Value
63 Иначе
65   Операция — Ar << Value
66   Записывает в Amount значение (int8)(Value & 0xFF)
67   Записывает в BlendShape значение ((Value >> 8) & 0xFF)
69 Записывает в bOutSuccess значение true
70 Возвращает true
```

<a id="sym-590914"></a>

## FNetQuantizeFaceCurve::IsDifferentEnough

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 73 · function

```
bool FNetQuantizeFaceCurve::IsDifferentEnough(float Val1,float Val2)
```

AST · строки 73–76

```
75 Возвращает ConvertAmountToInt(Val1) != ConvertAmountToInt(Val2)
```

<a id="sym-590915"></a>

## FNetQuantizeFaceCurve::ConvertAmountToFloat

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 82 · function

```
float FNetQuantizeFaceCurve::ConvertAmountToFloat(int8 InAmount)
```

AST · строки 82–85

```
84 Возвращает ((float)InAmount) * InvScale
```

<a id="sym-590916"></a>

## FNetQuantizeFaceCurve::ConvertAmountToInt

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 87 · function

```
int8 FNetQuantizeFaceCurve::ConvertAmountToInt(float InAmount)
```

AST · строки 87–90

```
89 Возвращает (int8)FMath::TruncToInt(InAmount * Scale)
```

<a id="sym-590917"></a>

## UAppleARKitFaceMeshComponent::CreateMesh

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 124 · prototype

```
void UAppleARKitFaceMeshComponent::CreateMesh(const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector2D> & UV0)
```

[Разбор связанной реализации](symbols-0591.md#sym-590698)

Комментарий исходника

```
Create the initial face mesh from raw mesh data

@param	Vertices			Vertex buffer of all vertex positions to use for this mesh section.
@param	Triangles			Index buffer indicating which vertices make up each triangle. Length must be a multiple of 3.
@param	UV0					Optional array of texture co-ordinates for each vertex. If supplied, must be same length as Vertices array.
```

<a id="sym-590918"></a>

## UAppleARKitFaceMeshComponent::SetBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 132 · prototype

```
void UAppleARKitFaceMeshComponent::SetBlendShapes(const TMap<EARFaceBlendShape,float> & InBlendShapes)
```

[Разбор связанной реализации](symbols-0591.md#sym-590699)

Комментарий исходника

```
Set all of the blend shapes for this instance from a set of blend shapes

@param	BlendShapes			The set of blend shapes to conform the face mesh to
```

<a id="sym-590919"></a>

## UAppleARKitFaceMeshComponent::SetBlendShapeAmount

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 141 · prototype

```
void UAppleARKitFaceMeshComponent::SetBlendShapeAmount(EARFaceBlendShape BlendShape,float Amount)
```

[Разбор связанной реализации](symbols-0591.md#sym-590700)

Комментарий исходника

```
Sets the amount for a given blend shape

@param	BlendShape			The blend shape to modify
@param	Amount				The amount of the blend shape to apply (0..1)
```

<a id="sym-590920"></a>

## UAppleARKitFaceMeshComponent::GetFaceBlendShapeAmount

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 151 · prototype

```
float UAppleARKitFaceMeshComponent::GetFaceBlendShapeAmount(EARFaceBlendShape BlendShape) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590701)

Комментарий исходника

```
Returns the value of the specified blend shape

@param BlendShape			The blend shape to query

@return the current amount the blend shape should be applied
```

<a id="sym-590921"></a>

## UAppleARKitFaceMeshComponent::UpdateMeshFromBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 157 · prototype

```
void UAppleARKitFaceMeshComponent::UpdateMeshFromBlendShapes()
```

[Разбор связанной реализации](symbols-0591.md#sym-590705)

Комментарий исходника

```
Create/replace the face mesh from the current set of blend shapes if the device supports it
```

<a id="sym-590922"></a>

## UAppleARKitFaceMeshComponent::UpdateMesh

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 165 · prototype

```
void UAppleARKitFaceMeshComponent::UpdateMesh(const TArray<FVector> & Vertices)
```

[Разбор связанной реализации](symbols-0591.md#sym-590706)

Комментарий исходника

```
Updates the face mesh vertices. The topology and UVs do not change post creation so only vertices are updated

@param	Vertices			Vertex buffer of all vertex positions to use for this mesh section.
```

<a id="sym-590923"></a>

## UAppleARKitFaceMeshComponent::SetAutoBind

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 173 · prototype

```
void UAppleARKitFaceMeshComponent::SetAutoBind(bool bAutoBind)
```

[Разбор связанной реализации](symbols-0591.md#sym-590710)

Комментарий исходника

```
If auto bind is true, then this component will update itself from the local face tracking data each tick. If auto bind is off, ticking is disabled

@param	bAutoBind			true to enable, false to disable
```

<a id="sym-590924"></a>

## UAppleARKitFaceMeshComponent::GetLastUpdateFrameNumber

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 177 · prototype

```
int32 UAppleARKitFaceMeshComponent::GetLastUpdateFrameNumber() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590707)

Комментарий исходника

```
Returns the frame number that was last used to update this component
```

<a id="sym-590925"></a>

## UAppleARKitFaceMeshComponent::GetLastUpdateTimestamp

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 181 · prototype

```
float UAppleARKitFaceMeshComponent::GetLastUpdateTimestamp() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590708)

Комментарий исходника

```
Returns the frame timestamp that was last used to update this component
```

<a id="sym-590926"></a>

## UAppleARKitFaceMeshComponent::PublishViaLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 185 · prototype

```
void UAppleARKitFaceMeshComponent::PublishViaLiveLink(FName SubjectName)
```

[Разбор связанной реализации](symbols-0591.md#sym-590712)

Комментарий исходника

```
Starts LiveLink publishing of this face component's data so that it can be used by the animation system
```

<a id="sym-590927"></a>

## UAppleARKitFaceMeshComponent::GetTransform

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 189 · prototype

```
FTransform UAppleARKitFaceMeshComponent::GetTransform() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590713)

Комментарий исходника

```
Get the transform that the AR camera has detected
```

<a id="sym-590928"></a>

## UAppleARKitFaceMeshComponent::TickComponent

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 224 · prototype

```
void UAppleARKitFaceMeshComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0591.md#sym-590711)

<a id="sym-590929"></a>

## UAppleARKitFaceMeshComponent::InitializeComponent

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 225 · prototype

```
void UAppleARKitFaceMeshComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0591.md#sym-590697)

<a id="sym-590930"></a>

## UAppleARKitFaceMeshComponent::GetRenderMatrix

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 226 · prototype

```
FMatrix UAppleARKitFaceMeshComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590702)

<a id="sym-590931"></a>

## UAppleARKitFaceMeshComponent::GetMaterial

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 227 · prototype

```
class:UMaterialInterface * UAppleARKitFaceMeshComponent::GetMaterial(int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590703)

<a id="sym-590932"></a>

## UAppleARKitFaceMeshComponent::SetMaterial

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 228 · prototype

```
void UAppleARKitFaceMeshComponent::SetMaterial(int32 ElementIndex,class UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0591.md#sym-590704)

<a id="sym-590933"></a>

## UAppleARKitFaceMeshComponent::OnRep_RemoteCurves

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 232 · prototype

```
void UAppleARKitFaceMeshComponent::OnRep_RemoteCurves()
```

[Разбор связанной реализации](symbols-0591.md#sym-590714)

Комментарий исходника

```
Merges in the face curve deltas and pushes them to LiveLink
```

<a id="sym-590934"></a>

## UAppleARKitFaceMeshComponent::ServerUpdateFaceCurves

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 240 · prototype

```
void UAppleARKitFaceMeshComponent::ServerUpdateFaceCurves(const TArray<FNetQuantizeFaceCurve> & ClientCurves)
```

Явное объявление · строки 240–240

```
240 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdateFaceCurves_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0591.md#sym-590717)

<a id="sym-590935"></a>

## UAppleARKitFaceMeshComponent::BuildUpdatedCurves

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 247 · prototype

```
void UAppleARKitFaceMeshComponent::BuildUpdatedCurves(const FARBlendShapeMap & NewCurves)
```

[Разбор связанной реализации](symbols-0591.md#sym-590718)

Комментарий исходника

```
Builds the delta set of curves needed for replication

@param NewCurves the updated set of curves from the ar system
```

<a id="sym-590936"></a>

## UAppleARKitFaceMeshComponent::FindFaceGeometry

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitFaceMeshComponent.h, строка 249 · prototype

```
UARFaceGeometry * UAppleARKitFaceMeshComponent::FindFaceGeometry()
```

[Разбор связанной реализации](symbols-0591.md#sym-590709)

<a id="sym-590937"></a>

## IARKitBlendShapePublisher::SetTimecodeProvider

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 18 · function

```
void IARKitBlendShapePublisher::SetTimecodeProvider(UTimecodeProvider * InTimecodeProvider=nullptr)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-590938"></a>

## IARKitBlendShapePublisher::PublishBlendShapes

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 19 · prototype

```
void IARKitBlendShapePublisher::PublishBlendShapes(FName SubjectName,const FQualifiedFrameTime & FrameTime,const FARBlendShapeMap & BlendShapes,FName DeviceID=NAME_None)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590939"></a>

## IARKitBlendShapePublisher::Shutdown

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 20 · prototype

```
void IARKitBlendShapePublisher::Shutdown()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-590940"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 35 · prototype

```
TSharedPtr<ILiveLinkSourceARKit> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource()
```

[Разбор связанной реализации](symbols-0591.md#sym-590763)

Комментарий исходника

```
Creates a face mesh source that will autobind to the tracked face mesh
```

<a id="sym-590941"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 38 · prototype

```
TSharedPtr<ILiveLinkSourceARKit> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkSource(const FAppleARKitLiveLinkConnectionSettings & ConnectionSettings)
```

[Разбор связанной реализации](symbols-0591.md#sym-590764)

Комментарий исходника

```
Creates a AppleARKit source that holds a livelink remote listener.
```

<a id="sym-590942"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkRemotePublisher

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 41 · prototype

```
TSharedPtr<IARKitBlendShapePublisher,ESPMode::ThreadSafe> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkRemotePublisher(const FString & RemoteAddr=FString ())
```

[Разбор связанной реализации](symbols-0591.md#sym-590765)

Комментарий исходника

```
Creates the publisher that will send remote events to a specified IP
```

<a id="sym-590943"></a>

## FAppleARKitLiveLinkSourceFactory::CreateLiveLinkLocalFileWriter

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 44 · prototype

```
TSharedPtr<IARKitBlendShapePublisher,ESPMode::ThreadSafe> FAppleARKitLiveLinkSourceFactory::CreateLiveLinkLocalFileWriter()
```

[Разбор связанной реализации](symbols-0591.md#sym-590766)

Комментарий исходника

```
Creates the publisher that will write the curve data to disk
```

<a id="sym-590944"></a>

## UAppleARKitLiveLinkSourceFactory::GetSourceDisplayName

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 53 · prototype

```
FText UAppleARKitLiveLinkSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590898)

<a id="sym-590945"></a>

## UAppleARKitLiveLinkSourceFactory::GetSourceTooltip

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 54 · prototype

```
FText UAppleARKitLiveLinkSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0591.md#sym-590899)

<a id="sym-590946"></a>

## UAppleARKitLiveLinkSourceFactory::GetMenuType

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 56 · function

```
EMenuType UAppleARKitLiveLinkSourceFactory::GetMenuType() const
```

AST · строки 56–56

```
56 Возвращает EMenuType::SubPanel
```

<a id="sym-590947"></a>

## UAppleARKitLiveLinkSourceFactory::BuildCreationPanel

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 57 · prototype

```
TSharedPtr<SWidget> UAppleARKitLiveLinkSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590900)

<a id="sym-590948"></a>

## UAppleARKitLiveLinkSourceFactory::CreateSource

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 58 · prototype

```
TSharedPtr<ILiveLinkSource> UAppleARKitLiveLinkSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590901)

<a id="sym-590949"></a>

## UAppleARKitLiveLinkSourceFactory::CreateSourceFromSettings

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/Public/AppleARKitLiveLinkSourceFactory.h, строка 61 · prototype

```
void UAppleARKitLiveLinkSourceFactory::CreateSourceFromSettings(const FAppleARKitLiveLinkConnectionSettings & ConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

[Разбор связанной реализации](symbols-0591.md#sym-590902)

<a id="sym-590950"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogGoogleARCoreAPI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-590951"></a>

## __anond3b7c8900111::ToARCoreAPIStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 44 · function

```
EGoogleARCoreAPIStatus __anond3b7c8900111::ToARCoreAPIStatus(ArStatus Status)
```

AST · строки 44–47

```
46 Возвращает static_cast<EGoogleARCoreAPIStatus>(Status)
```

<a id="sym-590952"></a>

## __anond3b7c8900111::ToARCoreCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 49 · function

```
FGoogleARCoreCameraConfig __anond3b7c8900111::ToARCoreCameraConfig(const ArSession * SessionHandle,const ArCameraConfig * CameraConfigHandle)
```

AST · строки 49–75

```
51 Объявляет — FGoogleARCoreCameraConfig OutConfig;
52 Вызывает ArCameraConfig_getImageDimensions(SessionHandle, CameraConfigHandle, &OutConfig.CameraImageResolution.X, &OutConfig.CameraImageResolution.Y)
53 Вызывает ArCameraConfig_getTextureDimensions(SessionHandle, CameraConfigHandle, &OutConfig.CameraTextureResolution.X, &OutConfig.CameraTextureResolution.Y)
54 Объявляет — char* CameraID = nullptr;
55 Вызывает ArCameraConfig_getCameraId(SessionHandle, CameraConfigHandle, &CameraID)
56 Записывает в OutConfig.CameraID значение FString(ANSI_TO_TCHAR(CameraID))
59 Объявляет — uint32_t DepthSensorUsage = 0;
60 Вызывает ArCameraConfig_getDepthSensorUsage(SessionHandle, CameraConfigHandle, &DepthSensorUsage)
61 Записывает в OutConfig.DepthSensorUsage значение DepthSensorUsage
64 Объявляет — int32_t MinFPS = 0;
65 Объявляет — int32_t MaxFPS = 0;
66 Вызывает ArCameraConfig_getFpsRange(SessionHandle, CameraConfigHandle, &MinFPS, &MaxFPS)
67 Вызывает OutConfig.SetMaxFPS(MaxFPS)
70 Объявляет — ArCameraConfigFacingDirection FacingDirection = AR_CAMERA_CONFIG_FACING_DIRECTION_BACK;
71 Вызывает ArCameraConfig_getFacingDirection(SessionHandle, CameraConfigHandle, &FacingDirection)
72 Записывает в OutConfig.CameraFacing значение FacingDirection == AR_CAMERA_CONFIG_FACING_DIRECTION_BACK ? EGoogleARCoreCameraFacing::Back : EGoogleARCoreCameraFacing::Front
74 Возвращает OutConfig
```

<a id="sym-590953"></a>

## __anond3b7c8900111::UnrealTransformToARCorePose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 77 · function

```
void __anond3b7c8900111::UnrealTransformToARCorePose(const FTransform & UnrealTransform,const ArSession * SessionHandle,ArPose ** OutARPose,float WorldToMeterScale)
```

AST · строки 77–89

```
79 Вызывает check(OutARPose)
81 Объявляет — FMatrix UnrealPoseMatrix = UnrealTransform.ToMatrixNoScale();
82 Вызывает UnrealPoseMatrix.SetOrigin(UnrealPoseMatrix.GetOrigin() / WorldToMeterScale)
83 Объявляет — FMatrix ARCorePoseMatrix = ARCoreToUnrealTransformInverse * UnrealPoseMatrix * ARCoreToUnrealTransform;
85 Объявляет — FVector ArPosePosition = ARCorePoseMatrix.GetOrigin();
86 Объявляет — FQuat ArPoseRotation = ARCorePoseMatrix.ToQuat();
87 Объявляет — float ArPoseData[7] = { (float)ArPoseRotation.X, (float)ArPoseRotation.Y, (float)ArPoseRotation.Z, (float)ArPoseRotation.W, (float)ArPosePosition.X, (float)ArPosePosition.Y, (float)ArPosePosition.Z };
88 Вызывает ArPose_create(SessionHandle, ArPoseData, OutARPose)
```

<a id="sym-590954"></a>

## __anond3b7c8900111::UnrealPositionToARCorePosition

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 91 · function

```
FVector __anond3b7c8900111::UnrealPositionToARCorePosition(const FVector & UnrealPosition,float WorldToMeterScale)
```

AST · строки 91–95

```
93 Объявляет — FVector Result = ARCoreToUnrealTransform.TransformPosition(UnrealPosition / WorldToMeterScale);
94 Возвращает Result
```

<a id="sym-590955"></a>

## __anond3b7c8900111::DeserializeAugmentedImageDatabase

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 97 · function

```
EGoogleARCoreAPIStatus __anond3b7c8900111::DeserializeAugmentedImageDatabase(const ArSession * SessionHandle,const TArray<uint8> & SerializedDatabase,ArAugmentedImageDatabase * & DatabaseNativeHandle)
```

AST · строки 97–121

```
99 Объявляет — ArAugmentedImageDatabase* AugmentedImageDb = nullptr;
101 Если (SerializedDatabase.Num() == 0)
103   Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "AugmentedImageDatabase contains no cooked data! The cooking process for AugmentedImageDatabase may have failed. Check the Unreal Editor build log for details.")
104   Возвращает EGoogleARCoreAPIStatus::AR_ERROR_DATA_INVALID_FORMAT
107 Объявляет — EGoogleARCoreAPIStatus Status = ToARCoreAPIStatus( ArAugmentedImageDatabase_deserialize( SessionHandle, &SerializedDatabase[0], SerializedDatabase.Num(), &AugmentedImageDb));
113 Если (Status != EGoogleARCoreAPIStatus::AR_SUCCESS)
115   Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "ArAugmentedImageDatabase_deserialize failed!")
116   Возвращает Status
119 Записывает в DatabaseNativeHandle значение AugmentedImageDb
120 Возвращает Status
```

<a id="sym-590956"></a>

## __anond3b7c8900111::ToArCoordinates2dType

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 123 · function

```
ArCoordinates2dType __anond3b7c8900111::ToArCoordinates2dType(EGoogleARCoreCoordinates2DType UnrealType)
```

AST · строки 123–137

```
125 Выбор ветви — switch (UnrealType)
127   Ветка EGoogleARCoreCoordinates2DType::Image
128     Возвращает AR_COORDINATES_2D_IMAGE_NORMALIZED
129   Ветка EGoogleARCoreCoordinates2DType::Texture
130     Возвращает AR_COORDINATES_2D_TEXTURE_NORMALIZED
131   Ветка EGoogleARCoreCoordinates2DType::Viewport
132     Возвращает AR_COORDINATES_2D_VIEW_NORMALIZED
133   Ветка default
134     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "Unknown conversion from EGoogleARCoreCoordinates2DType to ArCoordinates2dType.")
135     Возвращает AR_COORDINATES_2D_VIEW_NORMALIZED
```

<a id="sym-590957"></a>

## CheckIsSessionValid

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 141 · function

```
bool CheckIsSessionValid(FString TypeName,const TWeakPtr<FGoogleARCoreSession> & SessionPtr)
```

AST · строки 141–154

```
143 Если (!SessionPtr.IsValid())
145   Возвращает false
147 Ветка препроцессора — #if PLATFORM_ANDROID
148   Если (SessionPtr.Pin()->GetHandle() == nullptr)
150     Возвращает false
153 Возвращает true
```

<a id="sym-590958"></a>

## ToARTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 157 · function

```
EARTrackingState ToARTrackingState(ArTrackingState State)
```

AST · строки 157–168

```
159 Выбор ветви — switch (State)
161   Ветка AR_TRACKING_STATE_PAUSED
162     Возвращает EARTrackingState::NotTracking
163   Ветка AR_TRACKING_STATE_STOPPED
164     Возвращает EARTrackingState::StoppedTracking
165   Ветка AR_TRACKING_STATE_TRACKING
166     Возвращает EARTrackingState::Tracking
```

<a id="sym-590959"></a>

## ARCorePoseToUnrealTransform

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 170 · function

```
FTransform ARCorePoseToUnrealTransform(ArPose * ArPoseHandle,const ArSession * SessionHandle,float WorldToMeterScale)
```

AST · строки 170–178

```
172 Объявляет — FMatrix44f ARCorePoseMatrix;
173 Вызывает ArPose_getMatrix(SessionHandle, ArPoseHandle, ARCorePoseMatrix.M[0])
174 Объявляет — FTransform Result = FTransform(ARCoreToUnrealTransform * FMatrix(ARCorePoseMatrix) * ARCoreToUnrealTransformInverse);
175 Вызывает Result.SetLocation(Result.GetLocation() * WorldToMeterScale)
177 Возвращает Result
```

<a id="sym-590960"></a>

## ArSession_reportEngineType

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 184 · prototype

```
void ArSession_reportEngineType(ArSession * session,const char * engine_type,const char * engine_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-590961"></a>

## FGoogleARCoreAPKManager::CheckARCoreAPKAvailability

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 191 · function

```
EGoogleARCoreAvailability FGoogleARCoreAPKManager::CheckARCoreAPKAvailability()
```

AST · строки 191–213

```
193 Ветка препроцессора — #if PLATFORM_ANDROID
194   Объявляет — static JNIEnv* Env = FAndroidApplication::GetJavaEnv();
195   Объявляет — static jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "getApplicationContext", "()Landroid/content/Context;", false);
196   Объявляет — static jobject ApplicationContext = FJavaWrapper::CallObjectMethod(Env, FAndroidApplication::GetGameActivityThis(), Method);
200   Объявляет — static ArAvailability OutAvailability = AR_AVAILABILITY_UNKNOWN_ERROR;
201   Если (OutAvailability == AR_AVAILABILITY_SUPPORTED_INSTALLED)
203     Возвращает EGoogleARCoreAvailability::SupportedInstalled
206   Вызывает ArCoreApk_checkAvailability(Env, ApplicationContext, &OutAvailability)
209   Возвращает static_cast<EGoogleARCoreAvailability>(OutAvailability)
210   Ветка препроцессора — #else
211     Возвращает EGoogleARCoreAvailability::UnsupportedDeviceNotCapable
```

<a id="sym-590962"></a>

## FGoogleARCoreAPKManager::RequestInstall

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 215 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreAPKManager::RequestInstall(bool bUserRequestedInstall,EGoogleARCoreInstallStatus & OutInstallStatus)
```

AST · строки 215–227

```
217 Объявляет — EGoogleARCoreAPIStatus Status = EGoogleARCoreAPIStatus::AR_ERROR_FATAL;
218 Ветка препроцессора — #if PLATFORM_ANDROID
219   Объявляет — static JNIEnv* Env = FAndroidApplication::GetJavaEnv();
220   Объявляет — static jobject ApplicationActivity = FAndroidApplication::GetGameActivityThis();
222   Объявляет — ArInstallStatus OutAvailability = AR_INSTALL_STATUS_INSTALLED;
223   Записывает в Status значение ToARCoreAPIStatus(ArCoreApk_requestInstall(Env, ApplicationActivity, bUserRequestedInstall, &OutAvailability))
224   Записывает в OutInstallStatus значение static_cast<EGoogleARCoreInstallStatus>(OutAvailability)
226 Возвращает Status
```

<a id="sym-590963"></a>

## FGoogleARCoreSession::FGoogleARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 232 · function

```
FGoogleARCoreSession::FGoogleARCoreSession()
```

AST · строки 232–268

```
233 Инициализирует — : SessionCreateStatus(EGoogleARCoreAPIStatus::AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE) , SessionConfig(nullptr) , LatestFrame(nullptr) , UObjectManager(nullptr) , CachedWorldToMeterScale(100.0f) , FrameNumber(0)
242 Записывает в LatestFrame значение new FGoogleARCoreFrame(this)
243 Ветка препроцессора — #if PLATFORM_ANDROID
244   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
245   Объявляет — jmethodID Method = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "getApplicationContext", "()Landroid/content/Context;", false);
246   Объявляет — jobject ApplicationContext = FJavaWrapper::CallObjectMethod(Env, FAndroidApplication::GetGameActivityThis(), Method);
247   Вызывает check(Env)
248   Вызывает check(ApplicationContext)
250   Записывает в SessionCreateStatus значение ToARCoreAPIStatus(ArSession_create(Env, ApplicationContext, &SessionHandle))
252   Если (SessionCreateStatus != EGoogleARCoreAPIStatus::AR_SUCCESS)
254     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "ArSession_create returns with error: %d", static_cast<int>(SessionCreateStatus))
255     Завершает вызов без значения
258   Вызывает ArConfig_create(SessionHandle, &ConfigHandle)
259   Вызывает LatestFrame->Init()
261   Объявляет — static bool ARCoreAnalyticsReported = false;
262   Если (!ARCoreAnalyticsReported)
264     Вызывает ArSession_reportEngineType(SessionHandle, "Unreal Engine", TCHAR_TO_ANSI(*FEngineVersion::Current().ToString()))
265     Записывает в ARCoreAnalyticsReported значение true
```

<a id="sym-590964"></a>

## FGoogleARCoreSession::~FGoogleARCoreSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 270 · function

```
FGoogleARCoreSession::~FGoogleARCoreSession()
```

AST · строки 270–293

```
272 Если (UObjectManager)
274   Вызывает UObjectManager->ClearTrackables()
275   Перебор — for (auto Itr : UObjectManager->HandleToAnchorMap)
277     Если (auto Anchor = Itr.Value)
279       Вызывает Anchor->OnTrackingStateChanged(EARTrackingState::StoppedTracking)
284 Операция — delete LatestFrame
286 Ветка препроцессора — #if PLATFORM_ANDROID
287   Если (SessionHandle != nullptr)
289     Вызывает ArSession_destroy(SessionHandle)
290     Вызывает ArConfig_destroy(ConfigHandle)
```

<a id="sym-590965"></a>

## FGoogleARCoreSession::GetSessionCreateStatus

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 296 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::GetSessionCreateStatus()
```

AST · строки 296–299

```
298 Возвращает SessionCreateStatus
```

<a id="sym-590966"></a>

## FGoogleARCoreSession::GetUObjectManager

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 301 · function

```
UGoogleARCoreUObjectManager * FGoogleARCoreSession::GetUObjectManager()
```

AST · строки 301–304

```
303 Возвращает UObjectManager
```

<a id="sym-590967"></a>

## FGoogleARCoreSession::GetWorldToMeterScale

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 306 · function

```
float FGoogleARCoreSession::GetWorldToMeterScale()
```

AST · строки 306–309

```
308 Возвращает CachedWorldToMeterScale
```

<a id="sym-590968"></a>

## FGoogleARCoreSession::GetHandle

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 311 · function

```
ArSession * FGoogleARCoreSession::GetHandle()
```

AST · строки 311–314

```
313 Возвращает SessionHandle
```

<a id="sym-590969"></a>

## FGoogleARCoreSession::IsConfigSupported

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 318 · function

```
bool FGoogleARCoreSession::IsConfigSupported(const UARSessionConfig & Config)
```

AST · строки 318–326

```
320 Ветка препроцессора — #if PLATFORM_ANDROID
322   Возвращает true
323   Ветка препроцессора — #else
324     Возвращает false
```

<a id="sym-590970"></a>

## FGoogleARCoreSession::ConfigSession

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 328 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::ConfigSession(const UARSessionConfig & Config)
```

AST · строки 328–452

```
330 Записывает в SessionConfig значение &Config
331 Объявляет — EGoogleARCoreAPIStatus ConfigStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
332 Объявляет — const UGoogleARCoreSessionConfig *GoogleConfig = Cast<UGoogleARCoreSessionConfig>(&Config);
334 Ветка препроцессора — #if PLATFORM_ANDROID
335   Если (SessionHandle == nullptr)
337     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_FATAL
339   Вызывает ArConfig_setLightEstimationMode(SessionHandle, ConfigHandle, static_cast<ArLightEstimationMode>(Config.GetLightEstimationMode()))
340   Объявляет — ArPlaneFindingMode PlaneFindingMode = AR_PLANE_FINDING_MODE_DISABLED;
341   Объявляет — EARPlaneDetectionMode PlaneMode = Config.GetPlaneDetectionMode();
342   Объявляет — bool bHorizontalPlaneDetection = !!(PlaneMode & EARPlaneDetectionMode::HorizontalPlaneDetection);
343   Объявляет — bool bVerticalPlaneDetection = !!(PlaneMode & EARPlaneDetectionMode::VerticalPlaneDetection);
344   Если (bHorizontalPlaneDetection && bVerticalPlaneDetection)
346     Записывает в PlaneFindingMode значение AR_PLANE_FINDING_MODE_HORIZONTAL_AND_VERTICAL
348   Иначе
348     Если (bHorizontalPlaneDetection)
350       Записывает в PlaneFindingMode значение AR_PLANE_FINDING_MODE_HORIZONTAL
352     Иначе
352       Если (bVerticalPlaneDetection)
354         Записывает в PlaneFindingMode значение AR_PLANE_FINDING_MODE_VERTICAL
357   Объявляет — ArFocusMode FocusMode = Config.ShouldEnableAutoFocus() ? AR_FOCUS_MODE_AUTO : AR_FOCUS_MODE_FIXED;
358   Вызывает ArConfig_setPlaneFindingMode(SessionHandle, ConfigHandle, PlaneFindingMode)
359   Вызывает ArConfig_setUpdateMode(SessionHandle, ConfigHandle, static_cast<ArUpdateMode>(Config.GetFrameSyncMode()))
360   Вызывает ArConfig_setFocusMode(SessionHandle, ConfigHandle, FocusMode)
362   Объявляет — static ArAugmentedImageDatabase* EmptyImageDatabaseHandle = nullptr;
364   Если (EmptyImageDatabaseHandle == nullptr)
366     Вызывает ArAugmentedImageDatabase_create(SessionHandle, &EmptyImageDatabaseHandle)
369   Вызывает ArConfig_setAugmentedImageDatabase(SessionHandle, ConfigHandle, EmptyImageDatabaseHandle)
372   Если (GoogleConfig && GoogleConfig->AugmentedImageDatabase && Config.GetCandidateImageList().Num() == 0)
374     Если (GoogleConfig->AugmentedImageDatabase->NativeHandle == nullptr && GoogleConfig->AugmentedImageDatabase->Entries.Num() != 0)
376       Записывает в ConfigStatus значение DeserializeAugmentedImageDatabase(SessionHandle, GoogleConfig->AugmentedImageDatabase->SerializedDatabase, GoogleConfig->AugmentedImageDatabase->NativeHandle)
379       Если (ConfigStatus != EGoogleARCoreAPIStatus::AR_SUCCESS)
381         Возвращает ConfigStatus
385     Если (GoogleConfig->AugmentedImageDatabase->NativeHandle != nullptr)
387       Вызывает ArConfig_setAugmentedImageDatabase(SessionHandle, ConfigHandle, GoogleConfig->AugmentedImageDatabase->NativeHandle)
390   Иначе
390     Если (GoogleConfig == nullptr && Config.GetCandidateImageList().Num() != 0)
392       Объявляет — ArAugmentedImageDatabase* AugmentedImageDb = nullptr;
394       Если (!ImageDatabaseMap.Contains(&Config))
396         Записывает в ConfigStatus значение DeserializeAugmentedImageDatabase(SessionHandle, Config.GetSerializedARCandidateImageDatabase(), AugmentedImageDb)
398         Если (ConfigStatus != EGoogleARCoreAPIStatus::AR_SUCCESS)
400           Возвращает ConfigStatus
403         Вызывает ImageDatabaseMap.Add(&Config, AugmentedImageDb)
405       Иначе
407         Записывает в AugmentedImageDb значение ImageDatabaseMap[&Config]
409       Вызывает ArConfig_setAugmentedImageDatabase(SessionHandle, ConfigHandle, AugmentedImageDb)
413   Объявляет — ArAugmentedFaceMode FaceMode = AR_AUGMENTED_FACE_MODE_DISABLED;
414   Если (GoogleConfig != nullptr)
416     Выбор ветви — switch (GoogleConfig->AugmentedFaceMode)
418       Ветка EGoogleARCoreAugmentedFaceMode::PoseAndMesh
419         Записывает в FaceMode значение AR_AUGMENTED_FACE_MODE_MESH3D
420         Выходит из ближайшего цикла или switch — break;
423   Иначе
423     Если (Config.GetSessionType() == EARSessionType::Face)
425       Записывает в FaceMode значение AR_AUGMENTED_FACE_MODE_MESH3D
427   Вызывает ArConfig_setAugmentedFaceMode(SessionHandle, ConfigHandle, FaceMode)
430   Объявляет — auto bShouldEnableSceneDepth = false;
431   Если (Config.GetEnabledSessionTrackingFeature() == EARSessionTrackingFeature::SceneDepth)
433     Объявляет — int32_t bSupported = 0;
434     Вызывает ArSession_isDepthModeSupported(SessionHandle, AR_DEPTH_MODE_AUTOMATIC, &bSupported)
435     Если (bSupported)
437       Записывает в bShouldEnableSceneDepth значение true
441   Вызывает ArConfig_setDepthMode(SessionHandle, ConfigHandle, bShouldEnableSceneDepth ? AR_DEPTH_MODE_AUTOMATIC : AR_DEPTH_MODE_DISABLED)
444   Если (FAndroidMisc::ShouldUseVulkan())
446     Вызывает ArConfig_setTextureUpdateMode(SessionHandle, ConfigHandle, AR_TEXTURE_UPDATE_MODE_EXPOSE_HARDWARE_BUFFER)
449   Записывает в ConfigStatus значение ToARCoreAPIStatus(ArSession_configure(SessionHandle, ConfigHandle))
451 Возвращает ConfigStatus
```

<a id="sym-590971"></a>

## FGoogleARCoreSession::GetCurrentSessionConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 454 · function

```
const UARSessionConfig * FGoogleARCoreSession::GetCurrentSessionConfig()
```

AST · строки 454–457

```
456 Возвращает SessionConfig
```

<a id="sym-590972"></a>

## FGoogleARCoreSession::GetSupportedCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 459 · function

```
TArray<FGoogleARCoreCameraConfig> FGoogleARCoreSession::GetSupportedCameraConfig(EGoogleARCoreCameraFacing CameraFacing)
```

AST · строки 459–499

```
461 Объявляет — TArray<FGoogleARCoreCameraConfig> SupportedConfigs;
462 Ветка препроцессора — #if PLATFORM_ANDROID
463   Объявляет — ArCameraConfigList* CameraConfigList = nullptr;
464   Вызывает ArCameraConfigList_create(SessionHandle, &CameraConfigList)
466   Объявляет — ArCameraConfigFilter* CameraConfigFilter = nullptr;
467   Вызывает ArCameraConfigFilter_create(SessionHandle, &CameraConfigFilter)
470   Объявляет — ArCameraConfigFacingDirection Dir = CameraFacing == EGoogleARCoreCameraFacing::Front ? AR_CAMERA_CONFIG_FACING_DIRECTION_FRONT : AR_CAMERA_CONFIG_FACING_DIRECTION_BACK;
471   Вызывает ArCameraConfigFilter_setFacingDirection(SessionHandle, CameraConfigFilter, Dir)
473   Вызывает ArSession_getSupportedCameraConfigsWithFilter(SessionHandle, CameraConfigFilter, CameraConfigList)
475   Объявляет — ArCameraConfig* CameraConfigHandle = nullptr;
476   Вызывает ArCameraConfig_create(SessionHandle, &CameraConfigHandle)
478   Объявляет — int ListSize = 0;
479   Вызывает ArCameraConfigList_getSize(SessionHandle, CameraConfigList, &ListSize)
481   Цикл — for (int i = 0; i < ListSize; i++)
483     Вызывает ArCameraConfigList_getItem(SessionHandle, CameraConfigList, i, CameraConfigHandle)
484     Объявляет — FGoogleARCoreCameraConfig CameraConfig = ToARCoreCameraConfig(SessionHandle, CameraConfigHandle);
485     Вызывает SupportedConfigs.Add(CameraConfig)
488   Вызывает ArCameraConfig_destroy(CameraConfigHandle)
489   Записывает в CameraConfigHandle значение nullptr
491   Вызывает ArCameraConfigList_destroy(CameraConfigList)
492   Записывает в CameraConfigList значение nullptr
494   Вызывает ArCameraConfigFilter_destroy(CameraConfigFilter)
495   Записывает в CameraConfigFilter значение nullptr
498 Возвращает SupportedConfigs
```

<a id="sym-590973"></a>

## FGoogleARCoreSession::SetCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 501 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::SetCameraConfig(FGoogleARCoreCameraConfig SelectedCameraConfig)
```

AST · строки 501–577

```
503 Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "SetCameraConfig")
505 Ветка препроцессора — #if PLATFORM_ANDROID
506   Объявляет — ArCameraConfigList* CameraConfigList = nullptr;
507   Вызывает ArCameraConfigList_create(SessionHandle, &CameraConfigList)
509   Объявляет — ArCameraConfigFilter* CameraConfigFilter = nullptr;
510   Вызывает ArCameraConfigFilter_create(SessionHandle, &CameraConfigFilter)
513   Вызывает ArCameraConfigFilter_setTargetFps(SessionHandle, CameraConfigFilter, SelectedCameraConfig.TargetFPS)
516   Вызывает ArCameraConfigFilter_setDepthSensorUsage(SessionHandle, CameraConfigFilter, SelectedCameraConfig.DepthSensorUsage)
519   Если (SelectedCameraConfig.CameraFacing != EGoogleARCoreCameraFacing::None)
521     Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "SelectedCameraConfig.CameraFacing %i", (int32)SelectedCameraConfig.CameraFacing)
522     Вызывает ArCameraConfigFilter_setFacingDirection(SessionHandle, CameraConfigFilter, SelectedCameraConfig.CameraFacing == EGoogleARCoreCameraFacing::Back ? AR_CAMERA_CONFIG_FACING_DIRECTION_BACK : AR_CAMERA_CONFIG_FACING_DIRECTION_FRONT)
525   Вызывает ArSession_getSupportedCameraConfigsWithFilter(SessionHandle, CameraConfigFilter, CameraConfigList)
527   Объявляет — int ListSize = 0;
528   Вызывает ArCameraConfigList_getSize(SessionHandle, CameraConfigList, &ListSize)
529   Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "ArCameraConfigList_getSize %i", ListSize)
531   Объявляет — ArCameraConfig* CameraConfigHandle = nullptr;
532   Вызывает ArCameraConfig_create(SessionHandle, &CameraConfigHandle)
534   Объявляет — ArStatus Status = AR_ERROR_INVALID_ARGUMENT;
535   Объявляет — bool bFoundSelectedConfig = false;
536   Цикл — for (int i = 0; i < ListSize; i++)
538     Вызывает ArCameraConfigList_getItem(SessionHandle, CameraConfigList, i, CameraConfigHandle)
539     Объявляет — FGoogleARCoreCameraConfig CameraConfig = ToARCoreCameraConfig(SessionHandle, CameraConfigHandle);
540     Если (CameraConfig.IsCompatibleWith(SelectedCameraConfig))
542       Записывает в Status значение ArSession_setCameraConfig(SessionHandle, CameraConfigHandle)
543       Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "Configure ARCore session with camera config(Camera Image - %d x %d, Camera Texture - %d x %d) returns %d", CameraConfig.CameraImageResolution.X, CameraConfig.CameraImageResolution.Y, CameraConfig.CameraTextureResolution.X, CameraConfig.CameraTextureResolution.Y, (int)Status)
547       Записывает в bFoundSelectedConfig значение true
548       Выходит из ближайшего цикла или switch — break;
550     Иначе
552       Вызывает UE_LOGF(LogGoogleARCoreAPI, Log, "Configure ARCore session skipping incompatibile format(Camera Image - %d x %d, Camera Texture - %d x %d) returns %d", CameraConfig.CameraImageResolution.X, CameraConfig.CameraImageResolution.Y, CameraConfig.CameraTextureResolution.X, CameraConfig.CameraTextureResolution.Y, (int)Status)
559   Вызывает ArCameraConfig_destroy(CameraConfigHandle)
560   Записывает в CameraConfigHandle значение nullptr
562   Вызывает ArCameraConfigList_destroy(CameraConfigList)
563   Записывает в CameraConfigList значение nullptr
565   Вызывает ArCameraConfigFilter_destroy(CameraConfigFilter)
566   Записывает в CameraConfigFilter значение nullptr
568   Если (!bFoundSelectedConfig)
570     Вызывает UE_LOGF(LogGoogleARCoreAPI, Error, "The provided CameraConfig isn't supported on this device!")
573   Возвращает ToARCoreAPIStatus(Status)
574   Ветка препроцессора — #else
575     Возвращает EGoogleARCoreAPIStatus::AR_SUCCESS
```

<a id="sym-590974"></a>

## FGoogleARCoreSession::GetARCameraConfig

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 579 · function

```
void FGoogleARCoreSession::GetARCameraConfig(FGoogleARCoreCameraConfig & OutCurrentCameraConfig)
```

AST · строки 579–590

```
581 Ветка препроцессора — #if PLATFORM_ANDROID
582   Объявляет — ArCameraConfig* CameraConfigHandle = nullptr;
583   Вызывает ArCameraConfig_create(SessionHandle, &CameraConfigHandle)
585   Вызывает ArSession_getCameraConfig(SessionHandle, CameraConfigHandle)
586   Записывает в OutCurrentCameraConfig значение ToARCoreCameraConfig(SessionHandle, CameraConfigHandle)
588   Вызывает ArCameraConfig_destroy(CameraConfigHandle)
```

<a id="sym-590975"></a>

## FGoogleARCoreSession::AddRuntimeAugmentedImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 592 · function

```
int FGoogleARCoreSession::AddRuntimeAugmentedImage(UGoogleARCoreAugmentedImageDatabase * TargetImageDatabase,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString ImageName,float ImageWidthInMeter)
```

AST · строки 592–634

```
595 Объявляет — int OutIndex = -1;
596 Вызывает ensure(TargetImageDatabase != nullptr)
598 Ветка препроцессора — #if PLATFORM_ANDROID
599   Если (TargetImageDatabase->NativeHandle == nullptr)
601     Если (TargetImageDatabase->Entries.Num() != 0)
602       Если (DeserializeAugmentedImageDatabase(SessionHandle, TargetImageDatabase->SerializedDatabase, TargetImageDatabase->NativeHandle) != EGoogleARCoreAPIStatus::AR_SUCCESS)
605         Вызывает UE_LOGF(LogGoogleARCoreAPI, Warning, "Failed to add runtime augmented image: AugmentedImageDatabase is corrupte.")
606         Возвращает -1
609     Иначе
611       Вызывает ArAugmentedImageDatabase_create(SessionHandle, &TargetImageDatabase->NativeHandle)
615   Объявляет — ArStatus Status = AR_SUCCESS;
616   Если (ImageWidthInMeter <= 0)
618     Записывает в Status значение ArAugmentedImageDatabase_addImage(SessionHandle, TargetImageDatabase->NativeHandle, TCHAR_TO_ANSI(*ImageName), ImageGrayscalePixels.GetData(), ImageWidth, ImageHeight, ImageWidth, &OutIndex)
621   Иначе
623     Записывает в Status значение ArAugmentedImageDatabase_addImageWithPhysicalSize(SessionHandle, TargetImageDatabase->NativeHandle, TCHAR_TO_ANSI(*ImageName), ImageGrayscalePixels.GetData(), ImageWidth, ImageHeight, ImageWidth, ImageWidthInMeter, &OutIndex)
627   Если (Status != AR_SUCCESS)
629     Вызывает UE_LOGF(LogGoogleARCoreAPI, Warning, "Failed to add runtime augmented image: image quality is insufficient. %d", static_cast<int>(Status))
630     Возвращает -1
633 Возвращает OutIndex
```

<a id="sym-590976"></a>

## FGoogleARCoreSession::AddRuntimeCandidateImage

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 636 · function

```
bool FGoogleARCoreSession::AddRuntimeCandidateImage(UARSessionConfig * TargetSessionConfig,const TArray<uint8> & ImageGrayscalePixels,int ImageWidth,int ImageHeight,FString FriendlyName,float PhysicsWidth)
```

AST · строки 636–683

```
638 Ветка препроцессора — #if PLATFORM_ANDROID
639   Объявляет — ArAugmentedImageDatabase* DatabaseHandle = nullptr;
640   Если (!ImageDatabaseMap.Contains(TargetSessionConfig))
642     Если (TargetSessionConfig->GetCandidateImageList().Num() != 0)
643       Если (DeserializeAugmentedImageDatabase(SessionHandle, TargetSessionConfig->GetSerializedARCandidateImageDatabase(), DatabaseHandle) != EGoogleARCoreAPIStatus::AR_SUCCESS)
645         Вызывает UE_LOGF(LogGoogleARCoreAPI, Warning, "Failed to add runtime augmented image: AugmentedImageDatabase is corrupte.")
646         Возвращает false
649     Иначе
651       Вызывает ArAugmentedImageDatabase_create(SessionHandle, &DatabaseHandle)
654     Вызывает ImageDatabaseMap.Add(TargetSessionConfig, DatabaseHandle)
656   Иначе
658     Записывает в DatabaseHandle значение ImageDatabaseMap[TargetSessionConfig]
661   Объявляет — ArStatus Status = AR_SUCCESS;
662   Объявляет — int OutIndex = 0;
663   Если (PhysicsWidth <= 0)
665     Записывает в Status значение ArAugmentedImageDatabase_addImage(SessionHandle, DatabaseHandle, TCHAR_TO_ANSI(*FriendlyName), ImageGrayscalePixels.GetData(), ImageWidth, ImageHeight, ImageWidth, &OutIndex)
668   Иначе
670     Записывает в Status значение ArAugmentedImageDatabase_addImageWithPhysicalSize(SessionHandle, DatabaseHandle, TCHAR_TO_ANSI(*FriendlyName), ImageGrayscalePixels.GetData(), ImageWidth, ImageHeight, ImageWidth, PhysicsWidth, &OutIndex)
674   Если (Status != AR_SUCCESS)
676     Вызывает UE_LOGF(LogGoogleARCoreAPI, Warning, "Failed to add runtime augmented image: image quality is insufficient. %d", static_cast<int>(Status))
677     Возвращает false
679   Возвращает true
680   Ветка препроцессора — #else
681     Возвращает false
```

<a id="sym-590977"></a>

## FGoogleARCoreSession::Resume

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 685 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::Resume()
```

AST · строки 685–697

```
687 Объявляет — EGoogleARCoreAPIStatus ResumeStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
688 Ветка препроцессора — #if PLATFORM_ANDROID
689   Если (SessionHandle == nullptr)
691     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_FATAL
694   Записывает в ResumeStatus значение ToARCoreAPIStatus(ArSession_resume(SessionHandle))
696 Возвращает ResumeStatus
```

<a id="sym-590978"></a>

## FGoogleARCoreSession::Pause

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 699 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::Pause()
```

AST · строки 699–734

```
701 Объявляет — EGoogleARCoreAPIStatus PauseStatue = EGoogleARCoreAPIStatus::AR_SUCCESS;
702 Ветка препроцессора — #if PLATFORM_ANDROID
703   Если (SessionHandle == nullptr)
705     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_FATAL
708   Записывает в PauseStatue значение ToARCoreAPIStatus(ArSession_pause(SessionHandle))
711   Объявляет — TArray<UARTrackedGeometry*> AllTrackedGeometries;
712   Вызывает GetAllTrackables<UARTrackedGeometry>(AllTrackedGeometries)
713   Перебор — for (UARTrackedGeometry* Trackable : AllTrackedGeometries)
715     Если (Trackable->GetTrackingState() == EARTrackingState::Tracking)
717       Вызывает Trackable->UpdateTrackingState(EARTrackingState::NotTracking)
722 Перебор — for (auto Itr : UObjectManager->HandleToAnchorMap)
724   Если (auto Anchor = Itr.Value)
726     Если (Anchor->GetTrackingState() == EARTrackingState::Tracking)
728       Вызывает Anchor->OnTrackingStateChanged(EARTrackingState::NotTracking)
733 Возвращает PauseStatue
```

<a id="sym-590979"></a>

## FGoogleARCoreSession::Update

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 736 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::Update(float WorldToMeterScale)
```

AST · строки 736–763

```
738 Объявляет — EGoogleARCoreAPIStatus UpdateStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
740 Ветка препроцессора — #if PLATFORM_ANDROID
741   Если (SessionHandle == nullptr)
743     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_FATAL
746   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateARSession)
747   Записывает в UpdateStatus значение ToARCoreAPIStatus(ArSession_update(SessionHandle, LatestFrame->FrameHandle))
751 Записывает в CachedWorldToMeterScale значение WorldToMeterScale
752 Объявляет — int64 LastFrameTimestamp = LatestFrame->GetCameraTimestamp();
753 Вызывает LatestFrame->Update(WorldToMeterScale)
754 Если (LastFrameTimestamp != LatestFrame->GetCameraTimestamp())
756   Операция — FrameNumber++
760 Записывает в bHasNewFrame значение (LastFrameTimestamp != LatestFrame->GetCameraTimestamp())
762 Возвращает UpdateStatus
```

<a id="sym-590980"></a>

## FGoogleARCoreSession::GetLatestFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 765 · function

```
const FGoogleARCoreFrame * FGoogleARCoreSession::GetLatestFrame()
```

AST · строки 765–768

```
767 Возвращает LatestFrame
```

<a id="sym-590981"></a>

## FGoogleARCoreSession::GetFrameNum

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 770 · function

```
uint32 FGoogleARCoreSession::GetFrameNum()
```

AST · строки 770–773

```
772 Возвращает FrameNumber
```

<a id="sym-590982"></a>

## FGoogleARCoreSession::SetCameraTextureIds

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 775 · function

```
void FGoogleARCoreSession::SetCameraTextureIds(const TArray<uint32_t> & TextureIds)
```

AST · строки 775–788

```
777 Ветка препроцессора — #if PLATFORM_ANDROID
778   Если (SessionHandle == nullptr)
780     Завершает вызов без значения
783   Если (!FAndroidMisc::ShouldUseVulkan())
785     Вызывает ArSession_setCameraTextureNames(SessionHandle, TextureIds.Num(), TextureIds.GetData())
```

<a id="sym-590983"></a>

## FGoogleARCoreSession::SetDisplayGeometry

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 790 · function

```
void FGoogleARCoreSession::SetDisplayGeometry(int Rotation,int Width,int Height)
```

AST · строки 790–799

```
792 Ветка препроцессора — #if PLATFORM_ANDROID
793   Если (SessionHandle == nullptr)
795     Завершает вызов без значения
797   Вызывает ArSession_setDisplayGeometry(SessionHandle, Rotation, Width, Height)
```

<a id="sym-590984"></a>

## FGoogleARCoreSession::CreateARAnchor

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 802 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreSession::CreateARAnchor(const FTransform & TransfromInTrackingSpace,UARTrackedGeometry * TrackedGeometry,USceneComponent * ComponentToPin,FName InDebugName,UARPin * & OutAnchor)
```

AST · строки 802–841

```
804 Объявляет — EGoogleARCoreAPIStatus AnchorCreateStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
805 Записывает в OutAnchor значение nullptr
807 Ветка препроцессора — #if PLATFORM_ANDROID
808   Если (SessionHandle == nullptr)
810     Возвращает EGoogleARCoreAPIStatus::AR_ERROR_SESSION_PAUSED
813   Объявляет — ArAnchor* NewAnchorHandle = nullptr;
814   Объявляет — ArPose *PoseHandle = nullptr;
815   Вызывает ArPose_create(SessionHandle, nullptr, &PoseHandle)
816   Вызывает UnrealTransformToARCorePose(TransfromInTrackingSpace, SessionHandle, &PoseHandle, CachedWorldToMeterScale)
817   Если (TrackedGeometry == nullptr)
819     Записывает в AnchorCreateStatus значение ToARCoreAPIStatus(ArSession_acquireNewAnchor(SessionHandle, PoseHandle, &NewAnchorHandle))
821   Иначе
823     Вызывает ensure(TrackedGeometry->GetNativeResource() != nullptr)
824     Объявляет — ArTrackable* TrackableHandle = reinterpret_cast<FGoogleARCoreTrackableResource*>(TrackedGeometry->GetNativeResource())->GetNativeHandle();
826     Вызывает ensure(TrackableHandle != nullptr)
827     Записывает в AnchorCreateStatus значение ToARCoreAPIStatus(ArTrackable_acquireNewAnchor(SessionHandle, TrackableHandle, PoseHandle, &NewAnchorHandle))
829   Вызывает ArPose_destroy(PoseHandle)
831   Если (AnchorCreateStatus == EGoogleARCoreAPIStatus::AR_SUCCESS)
833     Записывает в OutAnchor значение NewObject<UARPin>()
834     Вызывает OutAnchor->InitARPin(GetARSystem(), ComponentToPin, TransfromInTrackingSpace, TrackedGeometry, InDebugName)
835     Вызывает OutAnchor->SetNativeResource(reinterpret_cast<void*>(NewAnchorHandle))
837     Вызывает UObjectManager->HandleToAnchorMap.Add(FARCorePointer(NewAnchorHandle), OutAnchor)
840 Возвращает AnchorCreateStatus
```

<a id="sym-590985"></a>

## FGoogleARCoreSession::TryGetOrCreatePinForNativeResource

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 843 · function

```
bool FGoogleARCoreSession::TryGetOrCreatePinForNativeResource(void * InNativeResource,const FString & InPinName,UARPin * & OutPin)
```

AST · строки 843–885

```
845 Ветка препроцессора — #if PLATFORM_ANDROID
846   Записывает в OutPin значение nullptr
847   Если (SessionHandle == nullptr || InNativeResource == nullptr)
850     Возвращает false
853   Объявляет — ArAnchor* AnchorHandle = reinterpret_cast<ArAnchor*>(InNativeResource);
855   Если (UObjectManager->HandleToAnchorMap.Contains(AnchorHandle))
857     Записывает в OutPin значение UObjectManager->HandleToAnchorMap[AnchorHandle]
858     Возвращает true
861   Объявляет — ArTrackingState AnchorTrackingState;
862   Вызывает ArAnchor_getTrackingState(SessionHandle, AnchorHandle, &AnchorTrackingState)
863   Если (ToARTrackingState(AnchorTrackingState) != EARTrackingState::Tracking)
865     Возвращает false
868   Объявляет — ArPose* AnchorPoseHandle;
869   Вызывает ArPose_create(SessionHandle, nullptr, &AnchorPoseHandle)
870   Вызывает ArAnchor_getPose(SessionHandle, AnchorHandle, AnchorPoseHandle)
871   Объявляет — FTransform UnrealAnchorTransform = ARCorePoseToUnrealTransform(AnchorPoseHandle, SessionHandle, CachedWorldToMeterScale);
872   Вызывает ArPose_destroy(AnchorPoseHandle)
874   Объявляет — FName AnchorName{ InPinName };
876   Записывает в OutPin значение NewObject<UARPin>()
877   Вызывает OutPin->InitARPin(GetARSystem(), nullptr, UnrealAnchorTransform, nullptr, AnchorName)
878   Вызывает OutPin->SetNativeResource(reinterpret_cast<void*>(AnchorHandle))
879   Вызывает UObjectManager->HandleToAnchorMap.Add(AnchorHandle, OutPin)
880   Возвращает true
881   Ветка препроцессора — #else
882     Записывает в OutPin значение nullptr
883     Возвращает false
```

<a id="sym-590986"></a>

## FGoogleARCoreSession::DetachAnchor

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 887 · function

```
void FGoogleARCoreSession::DetachAnchor(UARPin * Anchor)
```

AST · строки 887–909

```
889 Объявляет — auto Key = UObjectManager->HandleToAnchorMap.FindKey(Anchor);
890 Если (!Key)
892   Завершает вызов без значения
895 Ветка препроцессора — #if PLATFORM_ANDROID
896   Если (SessionHandle == nullptr)
898     Завершает вызов без значения
901   Объявляет — ArAnchor* AnchorHandle = Key->AsRawPointer<ArAnchor>();
902   Вызывает ArAnchor_detach(SessionHandle, AnchorHandle)
903   Вызывает ArAnchor_release(AnchorHandle)
905   Вызывает Anchor->OnTrackingStateChanged(EARTrackingState::StoppedTracking)
907   Вызывает UObjectManager->HandleToAnchorMap.Remove(AnchorHandle)
```

<a id="sym-590987"></a>

## FGoogleARCoreSession::GetAllAnchors

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 911 · function

```
void FGoogleARCoreSession::GetAllAnchors(TArray<UARPin * > & OutAnchors) const
```

AST · строки 911–917

```
913 Перебор — for (auto Itr : UObjectManager->HandleToAnchorMap)
915   Вызывает OutAnchors.Add(Itr.Value)
```

<a id="sym-590988"></a>

## FGoogleARCoreSession::AddReferencedObjects

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 919 · function

```
void FGoogleARCoreSession::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 919–930

```
921 Если (SessionConfig)
923   Вызывает Collector.AddReferencedObject(SessionConfig)
926 Если (UObjectManager)
928   Вызывает Collector.AddReferencedObject(UObjectManager)
```

<a id="sym-590989"></a>

## FGoogleARCoreFrame::FGoogleARCoreFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 935 · function

```
FGoogleARCoreFrame::FGoogleARCoreFrame(FGoogleARCoreSession * InSession)
```

AST · строки 935–944

```
936 Инициализирует — : Session(InSession) , LatestCameraPose(FTransform::Identity) , LatestCameraTimestamp(0) , LatestCameraTrackingState(EGoogleARCoreTrackingState::StoppedTracking) , LatestCameraTrackingFailureReason(EGoogleARCoreTrackingFailureReason::None) , LatestPointCloudStatus(EGoogleARCoreAPIStatus::AR_ERROR_SESSION_PAUSED) , LatestImageMetadataStatus(EGoogleARCoreAPIStatus::AR_ERROR_SESSION_PAUSED)
943 Пустое тело функции.
```

<a id="sym-590990"></a>

## FGoogleARCoreFrame::~FGoogleARCoreFrame

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 946 · function

```
FGoogleARCoreFrame::~FGoogleARCoreFrame()
```

AST · строки 946–955

```
948 Ветка препроцессора — #if PLATFORM_ANDROID
949   Если (SessionHandle != nullptr)
951     Вызывает ArFrame_destroy(FrameHandle)
952     Вызывает ArPose_destroy(SketchPoseHandle)
```

<a id="sym-590991"></a>

## FGoogleARCoreFrame::Init

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 957 · function

```
void FGoogleARCoreFrame::Init()
```

AST · строки 957–967

```
959 Ветка препроцессора — #if PLATFORM_ANDROID
960   Если (Session->GetHandle())
962     Записывает в SessionHandle значение Session->GetHandle()
963     Вызывает ArFrame_create(SessionHandle, &FrameHandle)
964     Вызывает ArPose_create(SessionHandle, nullptr, &SketchPoseHandle)
```

<a id="sym-590992"></a>

## FGoogleARCoreFrame::UpdateCameraTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 969 · function

```
bool FGoogleARCoreFrame::UpdateCameraTexture(UARCoreCameraTexture * InCameraTexture) const
```

AST · строки 969–984

```
971 Ветка препроцессора — #if PLATFORM_ANDROID
972   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateCameraImage)
974   Если (!VulkanHardwareBuffer || !InCameraTexture)
976     Возвращает false
979   Вызывает InCameraTexture->UpdateCameraImage(VulkanHardwareBuffer)
980   Возвращает true
981   Ветка препроцессора — #else
982     Возвращает false
```

<a id="sym-590993"></a>

## FGoogleARCoreFrame::UpdateDepthTexture

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 986 · function

```
void FGoogleARCoreFrame::UpdateDepthTexture(UARCoreDepthTexture * & OutDepthTexture) const
```

AST · строки 986–1001

```
988 Ветка препроцессора — #if PLATFORM_ANDROID
989   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateDepthImage)
990   Объявляет — ArImage* DepthImage = nullptr;
991   Если (ArFrame_acquireDepthImage16Bits(SessionHandle, FrameHandle, &DepthImage) == AR_SUCCESS)
993     Если (!OutDepthTexture)
995       Записывает в OutDepthTexture значение UARTexture::CreateARTexture<UARCoreDepthTexture>(EARTextureType::SceneDepthMap)
997     Вызывает OutDepthTexture->UpdateDepthImage(SessionHandle, DepthImage)
998     Вызывает ArImage_release(DepthImage)
```

<a id="sym-590994"></a>

## FGoogleARCoreFrame::Update

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1003 · function

```
void FGoogleARCoreFrame::Update(float WorldToMeterScale)
```

AST · строки 1003–1161

```
1005 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateARFrame)
1007 Ветка препроцессора — #if PLATFORM_ANDROID
1008   Если (SessionHandle == nullptr)
1010     Завершает вызов без значения
1014   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateCamera)
1017   Если (FAndroidMisc::ShouldUseVulkan())
1019     Вызывает ArFrame_getHardwareBuffer(SessionHandle, FrameHandle, &VulkanHardwareBuffer)
1022   Иначе
1024     Вызывает ArFrame_getCameraTextureName(SessionHandle, FrameHandle, &CameraTextureId)
1027   Вызывает ArCamera_release(CameraHandle)
1028   Вызывает ArFrame_acquireCamera(SessionHandle, FrameHandle, &CameraHandle)
1030   Вызывает ArCamera_getDisplayOrientedPose(SessionHandle, CameraHandle, SketchPoseHandle)
1032   Объявляет — ArTrackingState ARCoreTrackingState;
1033   Вызывает ArCamera_getTrackingState(SessionHandle, CameraHandle, &ARCoreTrackingState)
1034   Записывает в LatestCameraTrackingState значение static_cast<EGoogleARCoreTrackingState>(ARCoreTrackingState)
1035   Записывает в LatestCameraPose значение ARCorePoseToUnrealTransform(SketchPoseHandle, SessionHandle, WorldToMeterScale)
1037   Записывает в LatestCameraTrackingFailureReason значение EGoogleARCoreTrackingFailureReason::None
1038   Объявляет — ArTrackingFailureReason TrackingFailureReason;
1039   Вызывает ArCamera_getTrackingFailureReason(SessionHandle, CameraHandle, &TrackingFailureReason)
1040   Записывает в LatestCameraTrackingFailureReason значение static_cast<EGoogleARCoreTrackingFailureReason>(TrackingFailureReason)
1042   Объявляет — int64_t FrameTimestamp = 0;
1043   Вызывает ArFrame_getTimestamp(SessionHandle, FrameHandle, &FrameTimestamp)
1044   Записывает в LatestCameraTimestamp значение FrameTimestamp
1047   Объявляет — auto ObjectManager = Session->GetUObjectManager();
1048   Объявляет — auto TrackingSystem = FGoogleARCoreXRTrackingSystem::GetInstance();
1051   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdatePointCloud)
1052   Если (LatestCameraTrackingState == EGoogleARCoreTrackingState::Tracking)
1055     Объявляет — UGoogleARCorePointCloud* LatestPointCloud = ObjectManager->LatestPointCloud;
1056     Записывает в LatestPointCloud->bIsUpdated значение false
1057     Объявляет — int64 PreviousTimeStamp = LatestPointCloud->GetUpdateTimestamp();
1058     Вызывает ArPointCloud_release(LatestPointCloud->PointCloudHandle)
1059     Записывает в LatestPointCloud->PointCloudHandle значение nullptr
1060     Записывает в LatestPointCloudStatus значение ToARCoreAPIStatus(ArFrame_acquirePointCloud(SessionHandle, FrameHandle, &LatestPointCloud->PointCloudHandle))
1062     Если (PreviousTimeStamp != LatestPointCloud->GetUpdateTimestamp())
1064       Записывает в LatestPointCloud->bIsUpdated значение true
1070   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateTrackables)
1072   Объявляет — ArTrackableList* TrackableListHandle = nullptr;
1073   Вызывает ArTrackableList_create(SessionHandle, &TrackableListHandle)
1074   Вызывает ArSession_getAllTrackables(SessionHandle, AR_TRACKABLE_BASE_TRACKABLE, TrackableListHandle)
1075   Объявляет — auto Trackables = GetTrackables(SessionHandle, TrackableListHandle, true);
1076   Перебор — for (auto TrackableHandle : Trackables)
1080     Объявляет — const FTrackedGeometryGroup* GroupPtr = ObjectManager->GetBaseTrackableFromHandle(TrackableHandle, Session);
1081     Если (GroupPtr)
1083       Объявляет — const FTrackedGeometryGroup& Group = *GroupPtr;
1086       Объявляет — FGoogleARCoreTrackableResource* TrackableResource = reinterpret_cast<FGoogleARCoreTrackableResource*>(Group.TrackedGeometry->GetNativeResource());
1087       Вызывает TrackableResource->UpdateGeometryData()
1090       Если (Group.ARComponent)
1092         Вызывает Group.ARComponent->Update(Group.TrackedGeometry)
1095       Если (TrackingSystem)
1097         Вызывает TrackingSystem->OnTrackableUpdated(Group.TrackedGeometry)
1104   Объявляет — TArray<UARPin*> ARPinsToRemove;
1105   Вызывает ObjectManager->RemoveInvalidTrackables(Trackables, ARPinsToRemove)
1107   Вызывает ArTrackableList_destroy(TrackableListHandle)
1109   Перебор — for (auto Pin : ARPinsToRemove)
1111     Вызывает FGoogleARCoreDevice::GetInstance()->RemoveARPin(Pin)
1117   Вызывает ArImageMetadata_release(LatestImageMetadata)
1118   Записывает в LatestImageMetadata значение nullptr
1119   Записывает в LatestImageMetadataStatus значение ToARCoreAPIStatus(ArFrame_acquireImageMetadata(SessionHandle, FrameHandle, &LatestImageMetadata))
1122   Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateAnchors)
1124   Объявляет — ArAnchorList* UpdatedAnchorListHandle = nullptr;
1125   Вызывает ArAnchorList_create(SessionHandle, &UpdatedAnchorListHandle)
1126   Вызывает ArFrame_getUpdatedAnchors(SessionHandle, FrameHandle, UpdatedAnchorListHandle)
1127   Объявляет — int AnchorListSize = 0;
1128   Вызывает ArAnchorList_getSize(SessionHandle, UpdatedAnchorListHandle, &AnchorListSize)
1130   Вызывает UpdatedAnchors.Empty()
1131   Цикл — for (int i = 0; i < AnchorListSize; i++)
1133     Объявляет — ArAnchor* AnchorHandle = nullptr;
1134     Вызывает ArAnchorList_acquireItem(SessionHandle, UpdatedAnchorListHandle, i, &AnchorHandle)
1136     Объявляет — ArTrackingState AnchorTrackingState;
1137     Вызывает ArAnchor_getTrackingState(SessionHandle, AnchorHandle, &AnchorTrackingState)
1138     Если (!ObjectManager->HandleToAnchorMap.Contains(AnchorHandle))
1140       Переходит к следующей итерации — continue;
1142     Объявляет — UARPin* AnchorObject = ObjectManager->HandleToAnchorMap[AnchorHandle];
1143     Если (AnchorObject->GetTrackingState() != EARTrackingState::StoppedTracking)
1145       Вызывает AnchorObject->OnTrackingStateChanged(ToARTrackingState(AnchorTrackingState))
1148     Если (AnchorObject->GetTrackingState() == EARTrackingState::Tracking)
1150       Вызывает ArAnchor_getPose(SessionHandle, AnchorHandle, SketchPoseHandle)
1151       Объявляет — FTransform AnchorPose = ARCorePoseToUnrealTransform(SketchPoseHandle, SessionHandle, WorldToMeterScale);
1152       Вызывает AnchorObject->OnTransformUpdated(AnchorPose)
1154     Вызывает UpdatedAnchors.Add(AnchorObject)
1156     Вызывает ArAnchor_release(AnchorHandle)
1158   Вызывает ArAnchorList_destroy(UpdatedAnchorListHandle)
```

<a id="sym-590995"></a>

## FGoogleARCoreFrame::GetCameraPose

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1163 · function

```
FTransform FGoogleARCoreFrame::GetCameraPose() const
```

AST · строки 1163–1166

```
1165 Возвращает LatestCameraPose
```

<a id="sym-590996"></a>

## FGoogleARCoreFrame::GetCameraTimestamp

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1168 · function

```
int64 FGoogleARCoreFrame::GetCameraTimestamp() const
```

AST · строки 1168–1171

```
1170 Возвращает LatestCameraTimestamp
```

<a id="sym-590997"></a>

## FGoogleARCoreFrame::GetCameraTrackingState

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1173 · function

```
EGoogleARCoreTrackingState FGoogleARCoreFrame::GetCameraTrackingState() const
```

AST · строки 1173–1176

```
1175 Возвращает LatestCameraTrackingState
```

<a id="sym-590998"></a>

## FGoogleARCoreFrame::GetCameraTrackingFailureReason

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1178 · function

```
EGoogleARCoreTrackingFailureReason FGoogleARCoreFrame::GetCameraTrackingFailureReason() const
```

AST · строки 1178–1181

```
1180 Возвращает LatestCameraTrackingFailureReason
```

<a id="sym-590999"></a>

## FromCameraIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1184 · function

```
FARCameraIntrinsics FromCameraIntrinsics(const ArSession * SessionHandle,const ArCameraIntrinsics * NativeCameraIntrinsics)
```

AST · строки 1184–1194

```
1186 Объявляет — FARCameraIntrinsics ConvertedIntrinsics;
1187 Объявляет — FVector2f FocalLength, PrincipalPoint;
1188 Вызывает ArCameraIntrinsics_getFocalLength(SessionHandle, NativeCameraIntrinsics, &FocalLength.X, &FocalLength.Y)
1189 Записывает в ConvertedIntrinsics.FocalLength значение FVector2D(FocalLength)
1190 Вызывает ArCameraIntrinsics_getPrincipalPoint(SessionHandle, NativeCameraIntrinsics, &PrincipalPoint.X, &PrincipalPoint.Y)
1191 Записывает в ConvertedIntrinsics.PrincipalPoint значение FVector2D(PrincipalPoint)
1192 Вызывает ArCameraIntrinsics_getImageDimensions(SessionHandle, NativeCameraIntrinsics, &ConvertedIntrinsics.ImageResolution.X, &ConvertedIntrinsics.ImageResolution.Y)
1193 Возвращает ConvertedIntrinsics
```

<a id="sym-591000"></a>

## FGoogleARCoreFrame::GetCameraImageIntrinsics

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/Private/GoogleARCoreAPI.cpp, строка 1197 · function

```
EGoogleARCoreAPIStatus FGoogleARCoreFrame::GetCameraImageIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

AST · строки 1197–1210

```
1199 Объявляет — EGoogleARCoreAPIStatus ApiStatus = EGoogleARCoreAPIStatus::AR_SUCCESS;
1201 Ветка препроцессора — #if PLATFORM_ANDROID
1202   Объявляет — ArCameraIntrinsics* NativeCameraIntrinsics = nullptr;
1203   Вызывает ArCameraIntrinsics_create(SessionHandle, &NativeCameraIntrinsics)
1204   Вызывает ArCamera_getImageIntrinsics(SessionHandle, CameraHandle, NativeCameraIntrinsics)
1205   Записывает в OutCameraIntrinsics значение FromCameraIntrinsics(SessionHandle, NativeCameraIntrinsics)
1206   Вызывает ArCameraIntrinsics_destroy(NativeCameraIntrinsics)
1209 Возвращает ApiStatus
```

