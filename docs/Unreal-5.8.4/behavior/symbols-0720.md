# Записи 719001–720000

[По модулям](README.md) · [Предыдущий том](symbols-0719.md) · [Следующий том](symbols-0721.md)

<a id="sym-719001"></a>

## FOpenXRHMD::FVulkanExtensions::GetVulkanDeviceExtensionsRequired

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 259 · function

```
bool FOpenXRHMD::FVulkanExtensions::GetVulkanDeviceExtensionsRequired(VkPhysicalDevice_T * pPhysicalDevice,TArray<const ANSICHAR * > & Out)
```

Границы Ctags · строки 259–280

```
261 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
262   Если (DeviceExtensions.IsEmpty())
264     Объявляет — PFN_xrGetVulkanDeviceExtensionsKHR GetVulkanDeviceExtensionsKHR;
265     Вызывает XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrGetVulkanDeviceExtensionsKHR", (PFN_xrVoidFunction*)&GetVulkanDeviceExtensionsKHR))
267     Объявляет — uint32 ExtensionCount = 0;
268     Вызывает XR_ENSURE(GetVulkanDeviceExtensionsKHR(Instance, System, 0, &ExtensionCount, nullptr))
269     Вызывает DeviceExtensions.SetNum(ExtensionCount)
270     Вызывает XR_ENSURE(GetVulkanDeviceExtensionsKHR(Instance, System, ExtensionCount, &ExtensionCount, DeviceExtensions.GetData()))
273   Объявляет — ANSICHAR* Context = nullptr;
274   Цикл — for (ANSICHAR* Tok = FCStringAnsi::Strtok(DeviceExtensions.GetData(), " ", &Context); Tok != nullptr; Tok = FCStringAnsi::Strtok(nullptr, " ", &Context))
276     Вызывает Out.Add(Tok)
279 Возвращает true
```

<a id="sym-719002"></a>

## FOpenXRHMD::GetMotionControllerState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 282 · function

```
void FOpenXRHMD::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType XRControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

AST · строки 282–387

```
284 Объявляет — auto ToMotionSourceName = [](const EControllerHand Hand, const EXRControllerPoseType XRControllerPoseType) { static FLazyName LeftAim = "LeftAim"; static FLazyName LeftGrip = "LeftGrip"; static FLazyName LeftPalm = "LeftPalm"; static FLazyName RightAim = "RightAim"; static FLazyName RightGrip = "RightGrip"; static FLazyName RightPalm = "RightPalm"; if (Hand == EControllerHand::Left) { switch (XRControllerPoseType) { case EXRControllerPoseType::Aim: return LeftAim; case EXRControllerPoseType::Grip: return LeftGrip; case EXRControllerPoseType::Palm: return LeftPalm; default: check(false); return LeftGrip; } } else { switch (XRControllerPoseType) { case EXRControllerPoseType::Aim: return RightAim; case EXRControllerPoseType::Grip: return RightGrip; case EXRControllerPoseType::Palm: return RightPalm; default: check(false); return RightGrip; } } };
324 Записывает в MotionControllerState.DeviceName значение NAME_None
325 Записывает в MotionControllerState.ApplicationInstanceID значение FApp::GetInstanceId()
326 Записывает в MotionControllerState.TrackingStatus значение ETrackingStatus::NotTracked
327 Записывает в MotionControllerState.Hand значение Hand
328 Записывает в MotionControllerState.XRSpaceType значение XRSpaceType
329 Записывает в MotionControllerState.bValid значение false
331 Объявляет — FString InteractionProfile;
332 Если (GetCurrentInteractionProfile(Hand, InteractionProfile))
334   Записывает в MotionControllerState.DeviceName значение FName(InteractionProfile)
337 Если ((Hand == EControllerHand::Left) || (Hand == EControllerHand::Right))
339   Объявляет — FName MotionControllerName("OpenXR");
340   Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
341   Объявляет — IMotionController* MotionController = nullptr;
342   Перебор — for (auto Itr : MotionControllers)
344     Если (Itr->GetMotionControllerDeviceTypeName() == MotionControllerName)
346       Записывает в MotionController значение Itr
347       Выходит из ближайшего цикла или switch — break;
351   Если (MotionController)
355     Объявляет — FName MotionSource = ToMotionSourceName(Hand, XRControllerPoseType);
356     Объявляет — FVector Position = FVector::ZeroVector;
357     Объявляет — FRotator Rotation = FRotator::ZeroRotator;
358     Объявляет — FTransform TrackingToWorld = XRSpaceType == EXRSpaceType::UnrealWorldSpace ? GetTrackingToWorldTransform() : FTransform::Identity;
359     Объявляет — const float WorldToMeters = XRSpaceType == EXRSpaceType::UnrealWorldSpace ? GetWorldToMetersScale() : 100.0f;
360     Объявляет — bool bSuccess = MotionController->GetControllerOrientationAndPosition(0, MotionSource, Rotation, Position, WorldToMeters);
361     Если (bSuccess)
363       Записывает в MotionControllerState.ControllerLocation значение TrackingToWorld.TransformPosition(Position)
364       Записывает в MotionControllerState.ControllerRotation значение TrackingToWorld.TransformRotation(FQuat(Rotation))
366     Обновляет MotionControllerState.bValid операцией |= с bSuccess
368     Записывает в MotionControllerState.TrackingStatus значение MotionController->GetControllerTrackingStatus(0, MotionSource)
374     Объявляет — FName MotionSource = ToMotionSourceName(Hand, EXRControllerPoseType::Grip);
375     Объявляет — FVector Position = FVector::ZeroVector;
376     Объявляет — FRotator Rotation = FRotator::ZeroRotator;
377     Объявляет — FTransform TrackingToWorld = GetTrackingToWorldTransform();
378     Объявляет — bool bSuccess = MotionController->GetControllerOrientationAndPosition(0, MotionSource, Rotation, Position, GetWorldToMetersScale());
379     Если (bSuccess)
381       Записывает в MotionControllerState.GripUnrealSpaceLocation значение TrackingToWorld.TransformPosition(Position)
382       Записывает в MotionControllerState.GripUnrealSpaceRotation значение TrackingToWorld.TransformRotation(FQuat(Rotation))
```

<a id="sym-719003"></a>

## FOpenXRHMD::GetMotionControllerState::__anonb3c264880202

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 285 · function

```
FOpenXRHMD::GetMotionControllerState::__anonb3c264880202(const EControllerHand Hand, const EXRControllerPoseType XRControllerPoseType)
```

Лямбда AST · строки 285–322

```
284 Захват лямбды — []
286 Объявляет — static FLazyName LeftAim = "LeftAim";
287 Объявляет — static FLazyName LeftGrip = "LeftGrip";
288 Объявляет — static FLazyName LeftPalm = "LeftPalm";
289 Объявляет — static FLazyName RightAim = "RightAim";
290 Объявляет — static FLazyName RightGrip = "RightGrip";
291 Объявляет — static FLazyName RightPalm = "RightPalm";
292 Если (Hand == EControllerHand::Left)
294   Выбор ветви — switch (XRControllerPoseType)
296     Ветка EXRControllerPoseType::Aim
297       Возвращает LeftAim
298     Ветка EXRControllerPoseType::Grip
299       Возвращает LeftGrip
300     Ветка EXRControllerPoseType::Palm
301       Возвращает LeftPalm
302     Ветка default
303       Вызывает check(false)
304       Возвращает LeftGrip
307 Иначе
309   Выбор ветви — switch (XRControllerPoseType)
311     Ветка EXRControllerPoseType::Aim
312       Возвращает RightAim
313     Ветка EXRControllerPoseType::Grip
314       Возвращает RightGrip
315     Ветка EXRControllerPoseType::Palm
316       Возвращает RightPalm
317     Ветка default
318       Вызывает check(false)
319       Возвращает RightGrip
```

<a id="sym-719004"></a>

## FOpenXRHMD::GetHandTrackingState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 389 · function

```
void FOpenXRHMD::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

AST · строки 389–423

```
391 Записывает в HandTrackingState.ApplicationInstanceID значение FApp::GetInstanceId()
392 Записывает в HandTrackingState.TrackingStatus значение ETrackingStatus::NotTracked
393 Записывает в HandTrackingState.Hand значение Hand
394 Записывает в HandTrackingState.XRSpaceType значение XRSpaceType
395 Записывает в HandTrackingState.bValid значение false
397 Объявляет — FName HandTrackerName("OpenXRHandTracking");
398 Объявляет — TArray<IHandTracker*> HandTrackers = IModularFeatures::Get().GetModularFeatureImplementations<IHandTracker>(IHandTracker::GetModularFeatureName());
399 Объявляет — IHandTracker* HandTracker = nullptr;
400 Перебор — for (auto Itr : HandTrackers)
402   Если (Itr->GetHandTrackerDeviceTypeName() == HandTrackerName)
404     Записывает в HandTracker значение Itr
405     Выходит из ближайшего цикла или switch — break;
409 Если ((Hand == EControllerHand::Left) || (Hand == EControllerHand::Right))
411   Объявляет — const float WorldToMeters = GetWorldToMetersScale();
412   Если (HandTracker && HandTracker->IsHandTrackingStateValid())
414     Объявляет — bool bTracked = false;
415     Записывает в HandTrackingState.bValid значение HandTracker->GetAllKeypointStates(Hand, HandTrackingState.HandKeyLocations, HandTrackingState.HandKeyRotations, HandTrackingState.HandKeyRadii, bTracked)
416     Если (HandTrackingState.bValid)
418       Записывает в HandTrackingState.TrackingStatus значение bTracked ? ETrackingStatus::Tracked : ETrackingStatus::NotTracked
420     Вызывает check(!HandTrackingState.bValid || (HandTrackingState.HandKeyLocations.Num() == EHandKeypointCount && HandTrackingState.HandKeyRotations.Num() == EHandKeypointCount && HandTrackingState.HandKeyRadii.Num() == EHandKeypointCount))
```

<a id="sym-719005"></a>

## FOpenXRHMD::GetCurrentInteractionProfile

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 425 · function

```
bool FOpenXRHMD::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

AST · строки 425–465

```
427 Объявляет — const XrPath Path = GetUserPathForControllerHand(Hand);
428 Если (Path == XR_NULL_PATH)
430   Вызывает UE_LOGF(LogHMD, Warning, "GetCurrentInteractionProfile failed because that EControllerHandValue %i does not map to a user path!", int(Hand))
431   Возвращает false
434 Объявляет — FReadScopeLock SessionLock(SessionHandleMutex);
435 Если (Session)
437   Объявляет — XrInteractionProfileState Profile{ XR_TYPE_INTERACTION_PROFILE_STATE };
438   Объявляет — XrResult Result = xrGetCurrentInteractionProfile(Session, Path, &Profile);
439   Если (XR_SUCCEEDED(Result))
441     Если (Profile.interactionProfile == XR_NULL_PATH)
443       Записывает в InteractionProfile значение ""
444       Возвращает true
446     Иначе
448       Записывает в InteractionProfile значение FOpenXRPath(Profile.interactionProfile)
449       Возвращает true
452   Иначе
454     Объявляет — FString PathStr = FOpenXRPath(Path);
455     Вызывает UE_LOGF(LogHMD, Warning, "GetCurrentInteractionProfile for %i (%ls) failed because xrGetCurrentInteractionProfile failed with result %ls.", int(Hand), *PathStr, OpenXRResultToString(Result))
456     Возвращает false
459 Иначе
461   Вызывает UE_LOGF(LogHMD, Warning, "GetCurrentInteractionProfile for %i failed because session is null!", int(Hand))
462   Возвращает false
```

<a id="sym-719006"></a>

## FOpenXRHMD::GetWorldToMetersScale

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 467 · function

```
float FOpenXRHMD::GetWorldToMetersScale() const
```

AST · строки 467–470

```
469 Возвращает IsInActualRenderingThread() ? PipelinedFrameStateRendering.WorldToMetersScale : PipelinedFrameStateGame.WorldToMetersScale
```

<a id="sym-719007"></a>

## FOpenXRHMD::GetPlayAreaBounds

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 472 · function

```
FVector2D FOpenXRHMD::GetPlayAreaBounds(EHMDTrackingOrigin::Type Origin) const
```

AST · строки 472–515

```
474 Объявляет — XrReferenceSpaceType Space = XR_REFERENCE_SPACE_TYPE_LOCAL;
475 Выбор ветви — switch (Origin)
477   Ветка EHMDTrackingOrigin::View
478     Записывает в Space значение XR_REFERENCE_SPACE_TYPE_VIEW
479     Выходит из ближайшего цикла или switch — break;
480   Ветка EHMDTrackingOrigin::Local
481     Записывает в Space значение XR_REFERENCE_SPACE_TYPE_LOCAL
482     Выходит из ближайшего цикла или switch — break;
483   Ветка EHMDTrackingOrigin::LocalFloor
484     Записывает в Space значение XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
485     Выходит из ближайшего цикла или switch — break;
486   Ветка EHMDTrackingOrigin::Stage
487     Записывает в Space значение XR_REFERENCE_SPACE_TYPE_STAGE
488     Выходит из ближайшего цикла или switch — break;
489   Ветка EHMDTrackingOrigin::CustomOpenXR
490     Если (bUseCustomReferenceSpace)
492       Записывает в Space значение TrackingSpaceType
493       Выходит из ближайшего цикла или switch — break;
495     Иначе
497       Вызывает UE_LOGF(LogHMD, Warning, "GetPlayAreaBounds(EHMDTrackingOrigin::CustomOpenXR), but we are not using a custom reference space now. Returning zero vector.")
498       Возвращает FVector2D::ZeroVector
500   Ветка default
501     Вызывает check(false)
503     Выходит из ближайшего цикла или switch — break;
505 Объявляет — XrExtent2Df Bounds;
506 Объявляет — const XrResult Result = xrGetReferenceSpaceBoundsRect(Session, Space, &Bounds);
507 Если (Result != XR_SUCCESS)
509   Вызывает UE_LOGF(LogHMD, Warning, "GetPlayAreaBounds xrGetReferenceSpaceBoundsRect with reference space %ls failed with result %ls. Returning zero vector.", OpenXRReferenceSpaceTypeToString(Space), OpenXRResultToString(Result))
510   Возвращает FVector2D::ZeroVector
513 Вызывает Swap(Bounds.width, Bounds.height)
514 Возвращает ToFVector2D(Bounds, WorldToMetersScale)
```

<a id="sym-719008"></a>

## FOpenXRHMD::GetPlayAreaRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 517 · function

```
bool FOpenXRHMD::GetPlayAreaRect(FTransform & OutTransform,FVector2D & OutRect) const
```

AST · строки 517–561

```
522 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
523 Объявляет — const FPipelinedFrameState& PipelinedState = LockedPipelineState.GetFrameState();
526 Если (StageSpace == XR_NULL_HANDLE)
528   Возвращает false
531 Объявляет — XrSpaceLocation NewLocation = { XR_TYPE_SPACE_LOCATION };
532 Объявляет — const XrResult Result = xrLocateSpace(StageSpace, PipelinedState.TrackingSpace->Handle, PipelinedState.FrameState.predictedDisplayTime, &NewLocation);
533 Если (Result != XR_SUCCESS)
535   Возвращает false
538 Если (!(NewLocation.locationFlags & (XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT)))
540   Возвращает false
542 Объявляет — const FQuat Orientation = ToFQuat(NewLocation.pose.orientation);
543 Объявляет — const FVector Position = ToFVector(NewLocation.pose.position, PipelinedState.WorldToMetersScale);
545 Объявляет — FTransform TrackingToWorld = GetTrackingToWorldTransform();
546 Записывает в OutTransform значение FTransform(Orientation, Position) * TrackingToWorld
550 Объявляет — XrExtent2Df Bounds;
551 Объявляет — const XrResult Result = xrGetReferenceSpaceBoundsRect(Session, XR_REFERENCE_SPACE_TYPE_STAGE, &Bounds);
552 Если (Result != XR_SUCCESS)
554   Возвращает false
557 Записывает в OutRect значение ToFVector2D(Bounds, PipelinedState.WorldToMetersScale)
560 Возвращает true
```

<a id="sym-719009"></a>

## FOpenXRHMD::GetTrackingOriginTransform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 563 · function

```
bool FOpenXRHMD::GetTrackingOriginTransform(TEnumAsByte<EHMDTrackingOrigin::Type> Origin,FTransform & OutTransform) const
```

AST · строки 563–625

```
565 Объявляет — XrSpace Space = XR_NULL_HANDLE;
566 Выбор ветви — switch (Origin)
568   Ветка EHMDTrackingOrigin::Local
570     Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
571     Если (DeviceSpaces.Num())
573       Записывает в Space значение DeviceSpaces[HMDDeviceId].Space
576     Выходит из ближайшего цикла или switch — break;
577   Ветка EHMDTrackingOrigin::LocalFloor
580     Записывает в Space значение bLocalFloorSpaceSupported? LocalFloorSpace : LocalSpace
581     Выходит из ближайшего цикла или switch — break;
582   Ветка EHMDTrackingOrigin::Stage
583     Записывает в Space значение StageSpace
584     Выходит из ближайшего цикла или switch — break;
585   Ветка EHMDTrackingOrigin::CustomOpenXR
586     Записывает в Space значение CustomSpace
587     Выходит из ближайшего цикла или switch — break;
588   Ветка default
589     Вызывает check(false)
590     Выходит из ближайшего цикла или switch — break;
593 Если (Space == XR_NULL_HANDLE)
596   Возвращает false
599 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
600 Объявляет — const FPipelinedFrameState& PipelinedState = LockedPipelineState.GetFrameState();
602 Если (!PipelinedState.TrackingSpace.IsValid())
605   Возвращает false
608 Объявляет — XrSpaceLocation NewLocation = { XR_TYPE_SPACE_LOCATION };
609 Объявляет — const XrResult Result = xrLocateSpace(Space, PipelinedState.TrackingSpace->Handle, PipelinedState.FrameState.predictedDisplayTime, &NewLocation);
610 Если (Result != XR_SUCCESS)
612   Возвращает false
614 Если (!(NewLocation.locationFlags & (XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT)))
616   Возвращает false
618 Объявляет — const FQuat Orientation = ToFQuat(NewLocation.pose.orientation);
619 Объявляет — const FVector Position = ToFVector(NewLocation.pose.position, PipelinedState.WorldToMetersScale);
621 Объявляет — FTransform TrackingToWorld = GetTrackingToWorldTransform();
622 Записывает в OutTransform значение FTransform(Orientation, Position) * TrackingToWorld
624 Возвращает true
```

<a id="sym-719010"></a>

## FOpenXRHMD::GetHMDName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 628 · function

```
FName FOpenXRHMD::GetHMDName() const
```

Возвращает результат UTF8_TO_TCHAR с аргументами SystemProperties.systemName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает UTF8_TO_TCHAR(SystemProperties.systemName)
```

<a id="sym-719011"></a>

## FOpenXRHMD::GetVersionString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 633 · function

```
FString FOpenXRHMD::GetVersionString() const
```

AST · строки 633–640

```
635 Возвращает FString::Printf(TEXT("%s (%d.%d.%d)"), UTF8_TO_TCHAR(InstanceProperties.runtimeName), XR_VERSION_MAJOR(InstanceProperties.runtimeVersion), XR_VERSION_MINOR(InstanceProperties.runtimeVersion), XR_VERSION_PATCH(InstanceProperties.runtimeVersion))
```

<a id="sym-719012"></a>

## FOpenXRHMD::IsHMDConnected

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 642 · function

```
bool FOpenXRHMD::IsHMDConnected()
```

AST · строки 642–645

```
644 Возвращает IOpenXRHMDModule::Get().GetSystemId() != XR_NULL_SYSTEM_ID
```

<a id="sym-719013"></a>

## FOpenXRHMD::IsHMDEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 647 · function

```
bool FOpenXRHMD::IsHMDEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 647–650

```
649 Возвращает true
```

<a id="sym-719014"></a>

## FOpenXRHMD::EnableHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 652 · function

```
void FOpenXRHMD::EnableHMD(bool enable)
```

AST · строки 652–654

```
653 Пустое тело функции.
```

<a id="sym-719015"></a>

## FOpenXRHMD::GetHMDMonitorInfo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 656 · function

```
bool FOpenXRHMD::GetHMDMonitorInfo(MonitorInfo & MonitorDesc)
```

AST · строки 656–671

```
658 Если (!AcquireSystemIdAndProperties())
660   Возвращает false
663 Записывает в MonitorDesc.MonitorName значение UTF8_TO_TCHAR(SystemProperties.systemName)
664 Записывает в MonitorDesc.MonitorId значение 0
666 Объявляет — FIntPoint RTSize = GetIdealRenderTargetSize();
667 Записывает в MonitorDesc.DesktopX значение MonitorDesc.DesktopY = 0
668 Записывает в MonitorDesc.ResolutionX значение MonitorDesc.WindowSizeX = RTSize.X
669 Записывает в MonitorDesc.ResolutionY значение MonitorDesc.WindowSizeY = RTSize.Y
670 Возвращает true
```

<a id="sym-719016"></a>

## FOpenXRHMD::GetFieldOfView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 673 · function

```
void FOpenXRHMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

AST · строки 673–688

```
675 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
676 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
678 Объявляет — XrFovf UnifiedFov = { 0.0f };
679 Перебор — for (const XrView& View : FrameState.Views)
681   Записывает в UnifiedFov.angleLeft значение FMath::Min(UnifiedFov.angleLeft, View.fov.angleLeft)
682   Записывает в UnifiedFov.angleRight значение FMath::Max(UnifiedFov.angleRight, View.fov.angleRight)
683   Записывает в UnifiedFov.angleUp значение FMath::Max(UnifiedFov.angleUp, View.fov.angleUp)
684   Записывает в UnifiedFov.angleDown значение FMath::Min(UnifiedFov.angleDown, View.fov.angleDown)
686 Записывает в OutHFOVInDegrees значение FMath::RadiansToDegrees(UnifiedFov.angleRight - UnifiedFov.angleLeft)
687 Записывает в OutVFOVInDegrees значение FMath::RadiansToDegrees(UnifiedFov.angleUp - UnifiedFov.angleDown)
```

<a id="sym-719017"></a>

## FOpenXRHMD::GetFullFOVInformation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 690 · function

```
void FOpenXRHMD::GetFullFOVInformation(TArray<XrFovf> & FovInfos) const
```

AST · строки 690–700

```
692 Вызывает FovInfos.Empty()
694 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
695 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
696 Перебор — for (const XrView& View : FrameState.Views)
698   Вызывает FovInfos.Add(View.fov)
```

<a id="sym-719018"></a>

## FOpenXRHMD::EnumerateTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 702 · function

```
bool FOpenXRHMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 702–719

```
704 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
706   Вызывает OutDevices.Add(IXRTrackingSystem::HMDDeviceId)
708 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::Controller)
710   Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
713   Цикл — for (int32 i = 1; i < DeviceSpaces.Num(); i++)
715     Вызывает OutDevices.Add(i)
718 Возвращает OutDevices.Num() > 0
```

<a id="sym-719019"></a>

## FOpenXRHMD::SetInterpupillaryDistance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 721 · function

```
void FOpenXRHMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

AST · строки 721–723

```
722 Пустое тело функции.
```

<a id="sym-719020"></a>

## FOpenXRHMD::GetInterpupillaryDistance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 725 · function

```
float FOpenXRHMD::GetInterpupillaryDistance() const
```

AST · строки 725–737

```
727 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
728 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
729 Если (FrameState.Views.Num() < 2)
731   Возвращает 0.064f
734 Объявляет — FVector leftPos = ToFVector(FrameState.Views[0].pose.position);
735 Объявляет — FVector rightPos = ToFVector(FrameState.Views[1].pose.position);
736 Возвращает FVector::Dist(leftPos, rightPos)
```

<a id="sym-719021"></a>

## FOpenXRHMD::IsTracking

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 739 · function

```
bool FOpenXRHMD::IsTracking(int32 DeviceId)
```

AST · строки 739–754

```
743 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
744 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
746 Если (!PipelineState.DeviceLocations.IsValidIndex(DeviceId))
748   Возвращает false
751 Объявляет — const XrSpaceLocation& Location = PipelineState.DeviceLocations[DeviceId];
752 Возвращает Location.locationFlags & XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT && Location.locationFlags & XR_SPACE_LOCATION_POSITION_TRACKED_BIT
```

<a id="sym-719022"></a>

## FOpenXRHMD::HasValidTrackingPosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 756 · function

```
bool FOpenXRHMD::HasValidTrackingPosition()
```

AST · строки 756–761

```
758 Объявляет — FQuat Orientation;
759 Объявляет — FVector Position;
760 Возвращает GetCurrentPose(HMDDeviceId, Orientation, Position)
```

<a id="sym-719023"></a>

## FOpenXRHMD::GetIsTracked

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 763 · function

```
bool FOpenXRHMD::GetIsTracked(int32 DeviceId)
```

Возвращает результат IsTracking с аргументами DeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает IsTracking(DeviceId)
```

<a id="sym-719024"></a>

## FOpenXRHMD::GetCurrentPose

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 768 · function

```
bool FOpenXRHMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

AST · строки 768–793

```
770 Записывает в CurrentOrientation значение FQuat::Identity
771 Записывает в CurrentPosition значение FVector::ZeroVector
775 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
776 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
778 Если (!PipelineState.DeviceLocations.IsValidIndex(DeviceId))
780   Возвращает false
783 Объявляет — const XrSpaceLocation& Location = PipelineState.DeviceLocations[DeviceId];
784 Если (Location.locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT)
786   Записывает в CurrentOrientation значение ToFQuat(Location.pose.orientation)
788 Если (Location.locationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT)
790   Записывает в CurrentPosition значение ToFVector(Location.pose.position, GetWorldToMetersScale())
792 Возвращает (Location.locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) && (Location.locationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT)
```

<a id="sym-719025"></a>

## FOpenXRHMD::GetPoseForTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 795 · function

```
bool FOpenXRHMD::GetPoseForTime(int32 DeviceId,FTimespan Timespan,bool & OutTimeWasUsed,FQuat & Orientation,FVector & Position,bool & bProvidedLinearVelocity,FVector & LinearVelocity,bool & bProvidedAngularVelocity,FVector & AngularVelocityAsAxisAndLength,bool & bProvidedLinearAcceleration,FVector & LinearAcceleration,float InWorldToMetersScale)
```

AST · строки 795–870

```
797 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
798 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
800 Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
801 Если (!DeviceSpaces.IsValidIndex(DeviceId))
803   Возвращает false
806 Объявляет — XrTime TargetTime = ToXrTime(Timespan);
809 Если (TargetTime == 0)
811   Записывает в OutTimeWasUsed значение false
812   Записывает в TargetTime значение GetDisplayTime()
815   Если (TargetTime == 0)
820     Возвращает false
823 Иначе
825   Записывает в OutTimeWasUsed значение true
828 Объявляет — const FDeviceSpace& DeviceSpace = DeviceSpaces[DeviceId];
830 Объявляет — XrSpaceAccelerationEPIC DeviceAcceleration{ (XrStructureType)XR_TYPE_SPACE_ACCELERATION_EPIC };
831 Объявляет — void* DeviceAccelerationPtr = bSpaceAccelerationSupported ? &DeviceAcceleration : nullptr;
832 Объявляет — XrSpaceVelocity DeviceVelocity { XR_TYPE_SPACE_VELOCITY, DeviceAccelerationPtr };
833 Объявляет — XrSpaceLocation DeviceLocation { XR_TYPE_SPACE_LOCATION, &DeviceVelocity };
835 Вызывает XR_ENSURE(xrLocateSpace(DeviceSpace.Space, PipelineState.TrackingSpace->Handle, TargetTime, &DeviceLocation))
837 Объявляет — bool ReturnValue = false;
839 Если (DeviceLocation.locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT && DeviceLocation.locationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT)
842   Записывает в Orientation значение ToFQuat(DeviceLocation.pose.orientation)
843   Записывает в Position значение ToFVector(DeviceLocation.pose.position, InWorldToMetersScale)
845   Если (DeviceVelocity.velocityFlags & XR_SPACE_VELOCITY_LINEAR_VALID_BIT)
847     Записывает в bProvidedLinearVelocity значение true
848     Записывает в LinearVelocity значение ToFVector(DeviceVelocity.linearVelocity, InWorldToMetersScale)
850   Если (DeviceVelocity.velocityFlags & XR_SPACE_VELOCITY_ANGULAR_VALID_BIT)
852     Записывает в bProvidedAngularVelocity значение true
857     Записывает в AngularVelocityAsAxisAndLength значение -ToFVector(DeviceVelocity.angularVelocity)
860   Если (DeviceAcceleration.accelerationFlags & XR_SPACE_ACCELERATION_LINEAR_VALID_BIT_EPIC)
862     Записывает в bProvidedLinearAcceleration значение true
863     Записывает в LinearAcceleration значение ToFVector(DeviceAcceleration.linearAcceleration, InWorldToMetersScale)
866   Записывает в ReturnValue значение true
869 Возвращает ReturnValue
```

<a id="sym-719026"></a>

## FOpenXRHMD::IsChromaAbCorrectionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 872 · function

```
bool FOpenXRHMD::IsChromaAbCorrectionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 872–875

```
874 Возвращает false
```

<a id="sym-719027"></a>

## FOpenXRHMD::ResetOrientationAndPosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 877 · function

```
void FOpenXRHMD::ResetOrientationAndPosition(float Yaw)
```

Передаёт управление Recenter с аргументами EOrientPositionSelector::OrientationAndPosition, Yaw. Сам вызов записан как отдельная инструкция.

AST · строки 877–880

```
879 Вызывает Recenter(EOrientPositionSelector::OrientationAndPosition, Yaw)
```

<a id="sym-719028"></a>

## FOpenXRHMD::ResetOrientation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 882 · function

```
void FOpenXRHMD::ResetOrientation(float Yaw)
```

Передаёт управление Recenter с аргументами EOrientPositionSelector::Orientation, Yaw. Сам вызов записан как отдельная инструкция.

AST · строки 882–885

```
884 Вызывает Recenter(EOrientPositionSelector::Orientation, Yaw)
```

<a id="sym-719029"></a>

## FOpenXRHMD::ResetPosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 887 · function

```
void FOpenXRHMD::ResetPosition()
```

Передаёт управление Recenter с аргументами EOrientPositionSelector::Position. Сам вызов записан как отдельная инструкция.

AST · строки 887–891

```
890 Вызывает Recenter(EOrientPositionSelector::Position)
```

<a id="sym-719030"></a>

## FOpenXRHMD::Recenter

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 893 · function

```
void FOpenXRHMD::Recenter(EOrientPositionSelector::Type Selector,float Yaw)
```

AST · строки 893–958

```
895 Объявляет — const XrTime TargetTime = GetDisplayTime();
896 Если (TargetTime == 0)
898   Вызывает UE_LOGF(LogHMD, Warning, "Could not retrieve a valid head pose for recentering.")
899   Завершает вызов без значения
902 Объявляет — XrSpace DeviceSpace = XR_NULL_HANDLE;
904 Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
905 Объявляет — const FDeviceSpace& DeviceSpaceStruct = DeviceSpaces[HMDDeviceId];
906 Записывает в DeviceSpace значение DeviceSpaceStruct.Space
908 Объявляет — XrSpaceLocation DeviceLocation = { XR_TYPE_SPACE_LOCATION, nullptr };
910 Объявляет — XrSpace BaseSpace = XR_NULL_HANDLE;
911 Если (TrackingSpaceType == XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR)
913   Записывает в BaseSpace значение LocalFloorSpace
915 Иначе
915   Если (TrackingSpaceType == XR_REFERENCE_SPACE_TYPE_STAGE)
917     Записывает в BaseSpace значение StageSpace
919   Иначе
921     Записывает в BaseSpace значение LocalSpace
923 Если (bUseCustomReferenceSpace)
925   Записывает в BaseSpace значение CustomSpace
927 Вызывает XR_ENSURE(xrLocateSpace(DeviceSpace, BaseSpace, TargetTime, &DeviceLocation))
929 Объявляет — const FQuat CurrentOrientation = ToFQuat(DeviceLocation.pose.orientation);
930 Объявляет — const FVector CurrentPosition = ToFVector(DeviceLocation.pose.position, GetWorldToMetersScale());
932 Если (Selector == EOrientPositionSelector::Position || Selector == EOrientPositionSelector::OrientationAndPosition)
935   Объявляет — FVector NewPosition;
936   Записывает в NewPosition.X значение CurrentPosition.X
937   Записывает в NewPosition.Y значение CurrentPosition.Y
938   Если (TrackingSpaceType == XR_REFERENCE_SPACE_TYPE_LOCAL)
940     Записывает в NewPosition.Z значение CurrentPosition.Z
942   Иначе
944     Записывает в NewPosition.Z значение 0.0f
946   Вызывает SetBasePosition(NewPosition)
949 Если (Selector == EOrientPositionSelector::Orientation || Selector == EOrientPositionSelector::OrientationAndPosition)
952   Объявляет — FRotator NewOrientation(0.0f, CurrentOrientation.Rotator().Yaw - Yaw, 0.0f);
953   Вызывает SetBaseOrientation(NewOrientation.Quaternion())
956 Записывает в bTrackingSpaceInvalid значение true
957 Вызывает OnTrackingOriginChanged()
```

<a id="sym-719031"></a>

## FOpenXRHMD::SetBaseRotation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 960 · function

```
void FOpenXRHMD::SetBaseRotation(const FRotator & InBaseRotation)
```

AST · строки 960–963

```
962 Вызывает SetBaseOrientation(InBaseRotation.Quaternion())
```

<a id="sym-719032"></a>

## FOpenXRHMD::GetBaseRotation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 965 · function

```
FRotator FOpenXRHMD::GetBaseRotation() const
```

Возвращает результат BaseOrientation.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 965–968

```
967 Возвращает BaseOrientation.Rotator()
```

<a id="sym-719033"></a>

## FOpenXRHMD::SetBaseOrientation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 970 · function

```
void FOpenXRHMD::SetBaseOrientation(const FQuat & InBaseOrientation)
```

AST · строки 970–974

```
972 Записывает в BaseOrientation значение InBaseOrientation
973 Записывает в bTrackingSpaceInvalid значение true
```

<a id="sym-719034"></a>

## FOpenXRHMD::GetBaseOrientation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 976 · function

```
FQuat FOpenXRHMD::GetBaseOrientation() const
```

AST · строки 976–979

```
978 Возвращает BaseOrientation
```

<a id="sym-719035"></a>

## FOpenXRHMD::SetBasePosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 981 · function

```
void FOpenXRHMD::SetBasePosition(const FVector & InBasePosition)
```

AST · строки 981–985

```
983 Записывает в BasePosition значение InBasePosition
984 Записывает в bTrackingSpaceInvalid значение true
```

<a id="sym-719036"></a>

## FOpenXRHMD::GetBasePosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 987 · function

```
FVector FOpenXRHMD::GetBasePosition() const
```

AST · строки 987–990

```
989 Возвращает BasePosition
```

<a id="sym-719037"></a>

## FOpenXRHMD::SetTrackingOrigin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 992 · function

```
void FOpenXRHMD::SetTrackingOrigin(EHMDTrackingOrigin::Type NewOrigin)
```

AST · строки 992–1037

```
994 Если (NewOrigin == EHMDTrackingOrigin::View)
996   Вызывает UE_LOGF(LogHMD, Warning, "SetTrackingOrigin(EHMDTrackingOrigin::View) called, which is invalid (We allow getting the view transform as a tracking space, but we do not allow setting the tracking space origin to the View).  We are setting the tracking space to Local, to maintain legacy behavior, however ideally the blueprint calling this would be fixed to use Local space.")
997   Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL
1000 Если (NewOrigin == EHMDTrackingOrigin::CustomOpenXR)
1002   Если (!bUseCustomReferenceSpace)
1004     Вызывает UE_LOGF(LogHMD, Warning, "SetTrackingOrigin(EHMDTrackingOrigin::CustomOpenXR) called when bUseCustomReferenceSpace is false.  This call is being ignored.  Reference space will remain %ls.", OpenXRReferenceSpaceTypeToString(TrackingSpaceType))
1005     Завершает вызов без значения
1009   Завершает вызов без значения
1012 Если (bUseCustomReferenceSpace)
1014   Вызывает UE_LOGF(LogHMD, Warning, "SetTrackingOrigin(%i) called when bUseCustomReferenceSpace is true.  This call is being ignored.  Reference space will remain custom %ls.", NewOrigin, OpenXRReferenceSpaceTypeToString(TrackingSpaceType))
1015   Завершает вызов без значения
1018 Если (NewOrigin == EHMDTrackingOrigin::LocalFloor && (LocalFloorSpace != nullptr))
1020   Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
1022 Иначе
1022   Если (NewOrigin == EHMDTrackingOrigin::Local)
1024     Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL
1026   Иначе
1026     Если (StageSpace != nullptr)
1028       Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_STAGE
1030     Иначе
1032       Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL
1036 Записывает в bTrackingSpaceInvalid значение true
```

<a id="sym-719038"></a>

## FOpenXRHMD::GetTrackingOrigin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1039 · function

```
EHMDTrackingOrigin::Type FOpenXRHMD::GetTrackingOrigin() const
```

AST · строки 1039–1065

```
1041 Выбор ветви — switch (TrackingSpaceType)
1043   Ветка XR_REFERENCE_SPACE_TYPE_STAGE
1044     Возвращает EHMDTrackingOrigin::Stage
1045   Ветка XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
1046     Возвращает EHMDTrackingOrigin::LocalFloor
1047   Ветка XR_REFERENCE_SPACE_TYPE_LOCAL
1048     Возвращает EHMDTrackingOrigin::Local
1049   Ветка XR_REFERENCE_SPACE_TYPE_VIEW
1050     Вызывает check(false)
1051     Возвращает EHMDTrackingOrigin::View
1052   Ветка default
1053     Если (bUseCustomReferenceSpace)
1056       Возвращает EHMDTrackingOrigin::CustomOpenXR
1058     Иначе
1060       Вызывает UE_LOGF(LogHMD, Warning, "GetTrackingOrigin() called when unexpected tracking space %ls is in use.  Returning EHMDTrackingOrigin::Local because it gives the fewest guarantees, but this value is not correct!  Perhaps this function needs to support more TrackingSpaceTypes?", OpenXRReferenceSpaceTypeToString(TrackingSpaceType))
1061       Вызывает check(false)
1062       Возвращает EHMDTrackingOrigin::Local
```

<a id="sym-719039"></a>

## FOpenXRHMD::IsStereoEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1067 · function

```
bool FOpenXRHMD::IsStereoEnabled() const
```

AST · строки 1067–1070

```
1069 Возвращает bStereoEnabled
```

<a id="sym-719040"></a>

## FOpenXRHMD::EnableStereo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1072 · function

```
bool FOpenXRHMD::EnableStereo(bool stereo)
```

AST · строки 1072–1149

```
1074 Если (stereo == bStereoEnabled)
1076   Возвращает true
1079 Если (bIsTrackingOnlySession)
1081   Возвращает false
1084 Записывает в bStereoEnabled значение stereo
1085 Если (stereo)
1087   Записывает в GEngine->bForceDisableFrameRateSmoothing значение true
1088   Если (OnStereoStartup())
1090     Если (!GIsEditor)
1092       Вызывает GEngine->SetMaxFPS(0)
1096     Вызывает StartSession()
1098     Вызывает FApp::SetUseVRFocus(true)
1099     Вызывает FApp::SetHasVRFocus(true)
1101     Ветка препроцессора — #if WITH_EDITOR
1102       Если (GIsEditor)
1104         Если (FSceneViewport* SceneVP = FindSceneViewport())
1106           Объявляет — TSharedPtr<SWindow> Window = SceneVP->FindWindow();
1107           Если (Window.IsValid())
1109             Объявляет — uint32 SizeX = 0;
1110             Объявляет — uint32 SizeY = 0;
1111             Вызывает CalculateRenderTargetSize(*SceneVP, SizeX, SizeY)
1114             Вызывает Window->SetIndependentViewportSize(FVector2D(SizeX, SizeY))
1121     Возвращает true
1123   Записывает в bStereoEnabled значение false
1124   Возвращает false
1126 Иначе
1128   Записывает в GEngine->bForceDisableFrameRateSmoothing значение false
1130   Вызывает FApp::SetUseVRFocus(false)
1131   Вызывает FApp::SetHasVRFocus(false)
1133   Ветка препроцессора — #if WITH_EDITOR
1134     Если (GIsEditor)
1136       Если (FSceneViewport* SceneVP = FindSceneViewport())
1138         Объявляет — TSharedPtr<SWindow> Window = SceneVP->FindWindow();
1139         Если (Window.IsValid())
1141           Вызывает Window->SetViewportSizeDrivenByWindow(true)
1147   Возвращает OnStereoTeardown()
```

<a id="sym-719041"></a>

## GeneratePixelDensitySize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1151 · function

```
FIntPoint GeneratePixelDensitySize(const XrViewConfigurationView & Config,const float PixelDensity)
```

AST · строки 1151–1167

```
1153 Объявляет — FIntPoint DensityAdjustedSize = { FMath::CeilToInt(Config.recommendedImageRectWidth * PixelDensity), FMath::CeilToInt(Config.recommendedImageRectHeight * PixelDensity) };
1164 Вызывает QuantizeSceneBufferSize(DensityAdjustedSize, DensityAdjustedSize)
1166 Возвращает DensityAdjustedSize
```

<a id="sym-719042"></a>

## FOpenXRHMD::AdjustViewRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1169 · function

```
void FOpenXRHMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

AST · строки 1169–1192

```
1171 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
1172 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
1173 Объявляет — const XrViewConfigurationView& Config = PipelineState.ViewConfigs[ViewIndex];
1174 Объявляет — FIntPoint ViewRectMin(EForceInit::ForceInitToZero);
1178 Цикл — for (int32 i = bIsMobileMultiViewEnabled ? 1 : 0; i < ViewIndex; ++i)
1180   Обновляет ViewRectMin.X операцией += с FMath::CeilToInt(PipelineState.ViewConfigs[i].recommendedImageRectWidth * PipelineState.PixelDensity)
1181   Вызывает QuantizeSceneBufferSize(ViewRectMin, ViewRectMin)
1184 Записывает в X значение ViewRectMin.X
1185 Записывает в Y значение ViewRectMin.Y
1187 Объявляет — const FIntPoint DensityAdjustedSize = GeneratePixelDensitySize(Config, PipelineState.PixelDensity);
1189 Записывает в SizeX значение DensityAdjustedSize.X
1190 Записывает в SizeY значение DensityAdjustedSize.Y
```

<a id="sym-719043"></a>

## FOpenXRHMD::CalculateRenderTargetSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1194 · function

```
void FOpenXRHMD::CalculateRenderTargetSize(const FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

AST · строки 1194–1222

```
1196 Вызывает check(IsInGameThread() || IsInRenderingThread())
1198 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
1199 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
1200 Объявляет — const float PixelDensity = PipelineState.PixelDensity;
1203 Объявляет — FIntPoint Size(EForceInit::ForceInitToZero);
1204 Цикл — for (int32 ViewIndex = 0; ViewIndex < PipelineState.ViewConfigs.Num(); ViewIndex++)
1206   Объявляет — const XrViewConfigurationView& Config = PipelineState.ViewConfigs[ViewIndex];
1211   Объявляет — const bool bMMVView = bIsMobileMultiViewEnabled && ViewIndex < 2;
1213   Объявляет — const FIntPoint DensityAdjustedSize = GeneratePixelDensitySize(Config, PipelineState.PixelDensity);
1214   Записывает в Size.X значение bMMVView ? FMath::Max(Size.X, DensityAdjustedSize.X) : Size.X + DensityAdjustedSize.X
1215   Записывает в Size.Y значение FMath::Max(Size.Y, DensityAdjustedSize.Y)
1218 Записывает в InOutSizeX значение Size.X
1219 Записывает в InOutSizeY значение Size.Y
1221 Вызывает check(InOutSizeX != 0 && InOutSizeY != 0)
```

<a id="sym-719044"></a>

## FOpenXRHMD::SetFinalViewRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1224 · function

```
void FOpenXRHMD::SetFinalViewRect(FRHICommandListImmediate & RHICmdList,const int32 ViewIndex,const FIntRect & FinalViewRect)
```

AST · строки 1224–1264

```
1226 Вызывает check(IsInRenderingThread())
1228 Если (ViewIndex == INDEX_NONE || !PipelinedLayerStateRendering.ColorImages.IsValidIndex(ViewIndex))
1230   Завершает вызов без значения
1233 Объявляет — XrSwapchainSubImage& ColorImage = PipelinedLayerStateRendering.ColorImages[ViewIndex];
1234 Записывает в ColorImage.imageArrayIndex значение bIsMobileMultiViewEnabled && ViewIndex < 2 ? ViewIndex : 0
1235 Записывает в ColorImage.imageRect значение { { FinalViewRect.Min.X, FinalViewRect.Min.Y }, { FinalViewRect.Width(), FinalViewRect.Height() } }
1240 Объявляет — XrSwapchainSubImage& DepthImage = PipelinedLayerStateRendering.DepthImages[ViewIndex];
1241 Записывает в DepthImage.imageArrayIndex значение ColorImage.imageArrayIndex
1242 Записывает в DepthImage.imageRect значение ColorImage.imageRect
1244 Объявляет — XrSwapchainSubImage& EmulationImage = PipelinedLayerStateRendering.EmulatedLayerState.EmulationImages[ViewIndex];
1245 Записывает в EmulationImage.imageArrayIndex значение ColorImage.imageArrayIndex
1246 Записывает в EmulationImage.imageRect значение ColorImage.imageRect
1248 Объявляет — FIntPoint MotionVectorSize;
1249 Если (GetRecommendedMotionVectorTextureSize(MotionVectorSize))
1251   Объявляет — const FIntRect MotionVectorRect(FIntPoint(0, 0), MotionVectorSize);
1253   Объявляет — XrSwapchainSubImage& MotionVectorImage = PipelinedLayerStateRendering.MotionVectorImages[ViewIndex];
1254   Записывает в MotionVectorImage.imageArrayIndex значение ColorImage.imageArrayIndex
1255   Записывает в MotionVectorImage.imageRect значение { { MotionVectorRect.Min.X, MotionVectorRect.Min.Y }, { MotionVectorRect.Width(), MotionVectorRect.Height() } }
1260   Объявляет — XrSwapchainSubImage& MotionVectorDepthImage = PipelinedLayerStateRendering.MotionVectorDepthImages[ViewIndex];
1261   Записывает в MotionVectorDepthImage.imageArrayIndex значение ColorImage.imageArrayIndex
1262   Записывает в MotionVectorDepthImage.imageRect значение MotionVectorImage.imageRect
```

<a id="sym-719045"></a>

## FOpenXRHMD::GetViewPassForIndex

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1266 · function

```
EStereoscopicPass FOpenXRHMD::GetViewPassForIndex(bool bStereoRequested,int32 ViewIndex) const
```

AST · строки 1266–1276

```
1268 Если (!bStereoRequested)
1269   Возвращает EStereoscopicPass::eSSP_FULL
1271 Если (SelectedViewConfigurationType == XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO_WITH_FOVEATED_INSET)
1273   Возвращает ViewIndex % 2 == 0 ? EStereoscopicPass::eSSP_PRIMARY : EStereoscopicPass::eSSP_SECONDARY
1275 Возвращает ViewIndex == EStereoscopicEye::eSSE_LEFT_EYE ? EStereoscopicPass::eSSP_PRIMARY : EStereoscopicPass::eSSP_SECONDARY
```

<a id="sym-719046"></a>

## FOpenXRHMD::GetLODViewIndex

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1278 · function

```
uint32 FOpenXRHMD::GetLODViewIndex() const
```

AST · строки 1278–1285

```
1280 Если (SelectedViewConfigurationType == XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO_WITH_FOVEATED_INSET)
1282   Возвращает EStereoscopicEye::eSSE_LEFT_EYE_SIDE
1284 Возвращает IStereoRendering::GetLODViewIndex()
```

<a id="sym-719047"></a>

## FOpenXRHMD::GetDesiredNumberOfViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1287 · function

```
int32 FOpenXRHMD::GetDesiredNumberOfViews(bool bStereoRequested) const
```

AST · строки 1287–1294

```
1289 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
1290 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
1293 Возвращает bStereoRequested ? FrameState.ViewConfigs.Num() : 1
```

<a id="sym-719048"></a>

## FOpenXRHMD::GetRelativeEyePose

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1296 · function

```
bool FOpenXRHMD::GetRelativeEyePose(int32 InDeviceId,int32 InViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 1296–1316

```
1298 Если (InDeviceId != IXRTrackingSystem::HMDDeviceId)
1300   Возвращает false
1303 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
1304 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
1306 Если (FrameState.ViewState.viewStateFlags & XR_VIEW_STATE_ORIENTATION_VALID_BIT && FrameState.ViewState.viewStateFlags & XR_VIEW_STATE_POSITION_VALID_BIT && FrameState.Views.IsValidIndex(InViewIndex))
1310   Записывает в OutOrientation значение ToFQuat(FrameState.Views[InViewIndex].pose.orientation)
1311   Записывает в OutPosition значение ToFVector(FrameState.Views[InViewIndex].pose.position, GetWorldToMetersScale())
1312   Возвращает true
1315 Возвращает false
```

<a id="sym-719049"></a>

## FOpenXRHMD::GetStereoProjectionMatrix

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1318 · function

```
FMatrix FOpenXRHMD::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

AST · строки 1318–1361

```
1320 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
1321 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
1323 Объявляет — XrFovf Fov = {};
1324 Если (ViewIndex == eSSE_MONOSCOPIC)
1327   Цикл — for (int32 Index = 0; Index < FrameState.Views.Num(); Index++)
1329     Объявляет — const XrFovf& ViewFov = FrameState.Views[Index].fov;
1330     Записывает в Fov.angleUp значение FMath::Max(Fov.angleUp, ViewFov.angleUp)
1331     Записывает в Fov.angleDown значение FMath::Min(Fov.angleDown, ViewFov.angleDown)
1332     Записывает в Fov.angleLeft значение FMath::Min(Fov.angleLeft, ViewFov.angleLeft)
1333     Записывает в Fov.angleRight значение FMath::Max(Fov.angleRight, ViewFov.angleRight)
1336 Иначе
1338   Записывает в Fov значение (ViewIndex < FrameState.Views.Num()) ? FrameState.Views[ViewIndex].fov : XrFovf{ -PI / 4.0f, PI / 4.0f, PI / 4.0f, -PI / 4.0f }
1342 Записывает в Fov.angleUp значение tan(Fov.angleUp)
1343 Записывает в Fov.angleDown значение tan(Fov.angleDown)
1344 Записывает в Fov.angleLeft значение tan(Fov.angleLeft)
1345 Записывает в Fov.angleRight значение tan(Fov.angleRight)
1347 Объявляет — float ZNear = GNearClippingPlane_RenderThread;
1348 Объявляет — float SumRL = (Fov.angleRight + Fov.angleLeft);
1349 Объявляет — float SumTB = (Fov.angleUp + Fov.angleDown);
1350 Объявляет — float InvRL = (1.0f / (Fov.angleRight - Fov.angleLeft));
1351 Объявляет — float InvTB = (1.0f / (Fov.angleUp - Fov.angleDown));
1353 Объявляет — FMatrix Mat = FMatrix( FPlane((2.0f * InvRL), 0.0f, 0.0f, 0.0f), FPlane(0.0f, (2.0f * InvTB), 0.0f, 0.0f), FPlane((SumRL * -InvRL), (SumTB * -InvTB), 0.0f, 1.0f), FPlane(0.0f, 0.0f, ZNear, 0.0f) );
1360 Возвращает Mat
```

<a id="sym-719050"></a>

## FOpenXRHMD::GetEyeRenderParams_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1363 · function

```
void FOpenXRHMD::GetEyeRenderParams_RenderThread(const FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

AST · строки 1363–1367

```
1365 Записывает в EyeToSrcUVOffsetValue значение FVector2D::ZeroVector
1366 Записывает в EyeToSrcUVScaleValue значение FVector2D(1.0f, 1.0f)
```

<a id="sym-719051"></a>

## FOpenXRHMD::SetupViewFamily

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1370 · function

```
void FOpenXRHMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 1370–1416

```
1372 Записывает в InViewFamily.EngineShowFlags.MotionBlur значение 0
1373 Записывает в InViewFamily.EngineShowFlags.HMDDistortion значение false
1374 Записывает в InViewFamily.EngineShowFlags.StereoRendering значение IsStereoEnabled()
1379 Если (InViewFamily.Scene)
1381   Объявляет — EShaderPlatform Platform = InViewFamily.Scene->GetShaderPlatform();
1382   Объявляет — static FShaderPlatformCachedIniValue<bool> AlphaInvertPassIniValue(TEXT("OpenXR.AlphaInvertPass"));
1383   Записывает в InViewFamily.EngineShowFlags.AlphaInvert значение AlphaInvertPassIniValue.Get(Platform)
1385 Иначе
1387   Объявляет — static auto CVarAlphaInvertPassLocal = IConsoleManager::Get().FindConsoleVariable(TEXT("OpenXR.AlphaInvertPass"));
1388   Записывает в InViewFamily.EngineShowFlags.AlphaInvert значение (CVarAlphaInvertPassLocal != nullptr) && CVarAlphaInvertPassLocal->GetBool()
1391 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = (const_cast<const FOpenXRHMD*>(this))->GetPipelinedFrameStateForThread();
1392 Объявляет — const FPipelinedFrameState& FrameState = LockedPipelineState.GetFrameState();
1393 Если (FrameState.Views.Num() > 2)
1395   Записывает в InViewFamily.EngineShowFlags.Vignette значение 0
1396   Записывает в InViewFamily.EngineShowFlags.Bloom значение 0
1399 Если (InViewFamily.Scene)
1401   Объявляет — EShaderPlatform ShaderPlatform = InViewFamily.Scene->GetShaderPlatform();
1402   Если (PlatformSupportsOpenXRMotionVectors(ShaderPlatform) && bIsMobileMultiViewEnabled)
1404     Объявляет — static FShaderPlatformCachedIniValue<bool> FrameSynthesisIniValue(TEXT("xr.OpenXRFrameSynthesis"));
1405     Объявляет — const bool bFrameSynthesisCVarEnabled = FrameSynthesisIniValue.Get(ShaderPlatform);
1406     Объявляет — const bool bFrameSynthesisExtensionSupported = IsExtensionEnabled(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME) || IsExtensionEnabled(XR_FB_SPACE_WARP_EXTENSION_NAME);
1410     Если (bFrameSynthesisCVarEnabled && bFrameSynthesisExtensionSupported)
1412       Записывает в InViewFamily.EngineShowFlags.StereoMotionVectors значение true
```

<a id="sym-719052"></a>

## FOpenXRHMD::SetupView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1418 · function

```
void FOpenXRHMD::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 1418–1420

```
1419 Пустое тело функции.
```

<a id="sym-719053"></a>

## FOpenXRHMD::BeginRenderViewFamily

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1422 · function

```
void FOpenXRHMD::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 1422–1450

```
1424 Объявляет — uint32 ViewConfigCount = 0;
1425 Вызывает XR_ENSURE(xrEnumerateViewConfigurationViews(Instance, System, SelectedViewConfigurationType, 0, &ViewConfigCount, nullptr))
1427 Вызывает PipelinedLayerStateRendering.ProjectionLayers.SetNum(ViewConfigCount)
1428 Вызывает PipelinedLayerStateRendering.DepthLayers.SetNum(ViewConfigCount)
1429 Вызывает PipelinedLayerStateRendering.EmulatedLayerState.CompositedProjectionLayers.SetNum(ViewConfigCount)
1431 Вызывает PipelinedLayerStateRendering.FrameSynthesisLayers.SetNum(ViewConfigCount)
1432 Вызывает PipelinedLayerStateRendering.SpaceWarpLayers.SetNum(ViewConfigCount)
1434 Вызывает PipelinedLayerStateRendering.ColorImages.SetNum(PipelinedFrameStateRendering.ViewConfigs.Num())
1435 Вызывает PipelinedLayerStateRendering.DepthImages.SetNum(PipelinedFrameStateRendering.ViewConfigs.Num())
1436 Вызывает PipelinedLayerStateRendering.EmulatedLayerState.EmulationImages.SetNum(PipelinedFrameStateRendering.ViewConfigs.Num())
1438 Вызывает PipelinedLayerStateRendering.MotionVectorImages.SetNum(PipelinedFrameStateRendering.ViewConfigs.Num())
1439 Вызывает PipelinedLayerStateRendering.MotionVectorDepthImages.SetNum(PipelinedFrameStateRendering.ViewConfigs.Num())
1441 Если (bCompositionLayerColorScaleBiasSupported)
1443   Записывает в PipelinedLayerStateRendering.LayerColorScaleAndBias значение { LayerColorScale, LayerColorBias }
1446 Если (SpectatorScreenController)
1448   Вызывает SpectatorScreenController->BeginRenderViewFamily(InViewFamily)
```

<a id="sym-719054"></a>

## FOpenXRHMD::PostRenderView_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1452 · function

```
void FOpenXRHMD::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

Передаёт управление DrawEmulatedLayers_RenderThread с аргументами GraphBuilder, InView. Сам вызов записан как отдельная инструкция.

AST · строки 1452–1455

```
1454 Вызывает DrawEmulatedLayers_RenderThread(GraphBuilder, InView)
```

<a id="sym-719055"></a>

## FOpenXRHMD::PostRenderViewFamily_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1457 · function

```
void FOpenXRHMD::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 1457–1594

```
1459 Вызывает check(IsInRenderingThread())
1461 Объявляет — const float NearZ = GNearClippingPlane_RenderThread / GetWorldToMetersScale();
1463 Цикл — for (int32 ViewIndex = 0; ViewIndex < PipelinedLayerStateRendering.ColorImages.Num(); ViewIndex++)
1465   Если (!PipelinedLayerStateRendering.ColorImages.IsValidIndex(ViewIndex))
1467     Переходит к следующей итерации — continue;
1471   Объявляет — XrSwapchainSubImage& ColorImage = PipelinedLayerStateRendering.ColorImages[ViewIndex];
1472   Объявляет — XrSwapchainSubImage& DepthImage = PipelinedLayerStateRendering.DepthImages[ViewIndex];
1473   Объявляет — XrSwapchainSubImage& EmulationImage = PipelinedLayerStateRendering.EmulatedLayerState.EmulationImages[ViewIndex];
1474   Объявляет — XrSwapchainSubImage& MotionVectorImage = PipelinedLayerStateRendering.MotionVectorImages[ViewIndex];
1475   Объявляет — XrSwapchainSubImage& MotionVectorDepthImage = PipelinedLayerStateRendering.MotionVectorDepthImages[ViewIndex];
1477   Записывает в ColorImage.swapchain значение PipelinedLayerStateRendering.ColorSwapchain.IsValid() ? static_cast<FOpenXRSwapchain*>(PipelinedLayerStateRendering.ColorSwapchain.Get())->GetHandle() : XR_NULL_HANDLE
1478   Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitDepthLayer))
1480     Записывает в DepthImage.swapchain значение PipelinedLayerStateRendering.DepthSwapchain.IsValid() ? static_cast<FOpenXRSwapchain*>(PipelinedLayerStateRendering.DepthSwapchain.Get())->GetHandle() : XR_NULL_HANDLE
1482   Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer))
1484     Записывает в EmulationImage.swapchain значение PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain.IsValid() ? static_cast<FOpenXRSwapchain*>(PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain.Get())->GetHandle() : XR_NULL_HANDLE
1486   Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitMotionVectorLayer))
1488     Вызывает check(PipelinedLayerStateRendering.MotionVectorSwapchain && PipelinedLayerStateRendering.MotionVectorDepthSwapchain)
1490     Записывает в MotionVectorImage.swapchain значение PipelinedLayerStateRendering.MotionVectorSwapchain.IsValid() ? static_cast<FOpenXRSwapchain*>(PipelinedLayerStateRendering.MotionVectorSwapchain.Get())->GetHandle() : XR_NULL_HANDLE
1491     Записывает в MotionVectorDepthImage.swapchain значение PipelinedLayerStateRendering.MotionVectorDepthSwapchain.IsValid() ? static_cast<FOpenXRSwapchain*>(PipelinedLayerStateRendering.MotionVectorDepthSwapchain.Get())->GetHandle() : XR_NULL_HANDLE
1494   Объявляет — XrCompositionLayerProjectionView& Projection = PipelinedLayerStateRendering.ProjectionLayers[ViewIndex];
1496   Записывает в Projection.type значение XR_TYPE_COMPOSITION_LAYER_PROJECTION_VIEW
1497   Записывает в Projection.next значение nullptr
1498   Записывает в Projection.subImage значение ColorImage
1500   Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitDepthLayer))
1502     Объявляет — XrCompositionLayerDepthInfoKHR& DepthLayer = PipelinedLayerStateRendering.DepthLayers[ViewIndex];
1504     Записывает в DepthLayer.type значение XR_TYPE_COMPOSITION_LAYER_DEPTH_INFO_KHR
1505     Записывает в DepthLayer.next значение nullptr
1506     Записывает в DepthLayer.subImage значение DepthImage
1507     Записывает в DepthLayer.minDepth значение 0.0f
1508     Записывает в DepthLayer.maxDepth значение 1.0f
1509     Записывает в DepthLayer.nearZ значение FLT_MAX
1510     Записывает в DepthLayer.farZ значение NearZ
1512     Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1514       Записывает в DepthLayer.next значение Module->OnBeginDepthInfo(Session, 0, ViewIndex, DepthLayer.next)
1517     Записывает в Projection.next значение &DepthLayer
1519   Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer))
1521     Объявляет — XrCompositionLayerProjectionView& CompositedProjection = PipelinedLayerStateRendering.EmulatedLayerState.CompositedProjectionLayers[ViewIndex];
1523     Записывает в CompositedProjection.type значение XR_TYPE_COMPOSITION_LAYER_PROJECTION_VIEW
1524     Записывает в CompositedProjection.next значение nullptr
1525     Записывает в CompositedProjection.subImage значение EmulationImage
1527   Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitMotionVectorLayer))
1529     Если (IsExtensionEnabled(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME))
1531       Объявляет — XrFrameSynthesisInfoEXT& FrameSynthesisLayerInfo = PipelinedLayerStateRendering.FrameSynthesisLayers[ViewIndex];
1533       Объявляет — FTransform TrackingToWorld = GetTrackingToWorldTransform();
1534       Объявляет — FTransform TrackingSpaceDeltaPose = TrackingToWorld * FrameSynthesisLastTrackingToWorld.Inverse();
1535       Записывает в FrameSynthesisLastTrackingToWorld значение TrackingToWorld
1536       Объявляет — FTransform BaseTransform = FTransform(GetBaseOrientation(), GetBasePosition());
1537       Записывает в TrackingSpaceDeltaPose значение BaseTransform.Inverse() * TrackingSpaceDeltaPose * BaseTransform
1539       Записывает в FrameSynthesisLayerInfo.type значение XR_TYPE_FRAME_SYNTHESIS_INFO_EXT
1540       Записывает в FrameSynthesisLayerInfo.next значение nullptr
1541       Записывает в FrameSynthesisLayerInfo.layerFlags значение XR_FRAME_SYNTHESIS_INFO_REQUEST_RELAXED_FRAME_INTERVAL_BIT_EXT
1542       Записывает в FrameSynthesisLayerInfo.motionVectorSubImage значение MotionVectorImage
1543       Записывает в FrameSynthesisLayerInfo.motionVectorScale значение { 1.0f, 1.0f, 1.0f, 0.0f }
1544       Записывает в FrameSynthesisLayerInfo.motionVectorOffset значение {}
1545       Записывает в FrameSynthesisLayerInfo.appSpaceDeltaPose значение ToXrPose(TrackingSpaceDeltaPose)
1546       Записывает в FrameSynthesisLayerInfo.depthSubImage значение MotionVectorDepthImage
1547       Записывает в FrameSynthesisLayerInfo.minDepth значение 0.0f
1548       Записывает в FrameSynthesisLayerInfo.maxDepth значение 1.0f
1549       Записывает в FrameSynthesisLayerInfo.nearZ значение FLT_MAX
1550       Записывает в FrameSynthesisLayerInfo.farZ значение NearZ
1552       Записывает в Projection.next значение &FrameSynthesisLayerInfo
1554     Иначе
1554       Если (IsExtensionEnabled(XR_FB_SPACE_WARP_EXTENSION_NAME))
1556         Объявляет — XrCompositionLayerSpaceWarpInfoFB& SpaceWarpLayerInfo = PipelinedLayerStateRendering.SpaceWarpLayers[ViewIndex];
1558         Объявляет — FTransform TrackingToWorld = GetTrackingToWorldTransform();
1559         Объявляет — FTransform TrackingSpaceDeltaPose = TrackingToWorld * FrameSynthesisLastTrackingToWorld.Inverse();
1560         Записывает в FrameSynthesisLastTrackingToWorld значение TrackingToWorld
1561         Объявляет — FTransform BaseTransform = FTransform(GetBaseOrientation(), GetBasePosition());
1562         Записывает в TrackingSpaceDeltaPose значение BaseTransform.Inverse() * TrackingSpaceDeltaPose * BaseTransform
1564         Записывает в SpaceWarpLayerInfo.type значение XR_TYPE_COMPOSITION_LAYER_SPACE_WARP_INFO_FB
1565         Записывает в SpaceWarpLayerInfo.next значение nullptr
1566         Записывает в SpaceWarpLayerInfo.layerFlags значение 0
1567         Записывает в SpaceWarpLayerInfo.motionVectorSubImage значение MotionVectorImage
1568         Записывает в SpaceWarpLayerInfo.appSpaceDeltaPose значение ToXrPose(TrackingSpaceDeltaPose)
1569         Записывает в SpaceWarpLayerInfo.depthSubImage значение MotionVectorDepthImage
1570         Записывает в SpaceWarpLayerInfo.minDepth значение 0.0f
1571         Записывает в SpaceWarpLayerInfo.maxDepth значение 1.0f
1572         Записывает в SpaceWarpLayerInfo.nearZ значение FLT_MAX
1573         Записывает в SpaceWarpLayerInfo.farZ значение NearZ
1575         Записывает в Projection.next значение &SpaceWarpLayerInfo
1577       Иначе
1579         Вызывает checkNoEntry()
1583   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1585     Записывает в Projection.next значение Module->OnBeginProjectionView(Session, 0, ViewIndex, Projection.next)
1590 Вызывает GraphBuilder.RHICmdList.EnqueueLambda([this, LayerState = PipelinedLayerStateRendering](FRHICommandListImmediate&) { PipelinedLayerStateRHI = LayerState; })
```

<a id="sym-719056"></a>

## FOpenXRHMD::PostRenderViewFamily_RenderThread::__anonb3c264880302

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1591 · function

```
FOpenXRHMD::PostRenderViewFamily_RenderThread::__anonb3c264880302(FRHICommandListImmediate&)
```

Лямбда AST · строки 1591–1593

```
1590 Захват лямбды — [this, LayerState = PipelinedLayerStateRendering]
1592 Записывает в PipelinedLayerStateRHI значение LayerState
```

<a id="sym-719057"></a>

## FOpenXRHMD::IsActiveThisFrame_Internal

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1596 · function

```
bool FOpenXRHMD::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

AST · строки 1596–1602

```
1599 Объявляет — static const bool bXrTrackingOnly = FParse::Param(FCommandLine::Get(), TEXT("xrtrackingonly"));
1601 Возвращает FHMDSceneViewExtension::IsActiveThisFrame_Internal(Context) && !bXrTrackingOnly
```

<a id="sym-719058"></a>

## CheckPlatformDepthExtensionSupport

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1604 · function

```
bool CheckPlatformDepthExtensionSupport(const XrInstanceProperties & InstanceProps)
```

AST · строки 1604–1616

```
1606 Если (!CVarOpenXRAllowDepthLayer.GetValueOnAnyThread())
1608   Возвращает false
1611 Если (FCStringAnsi::Strstr(InstanceProps.runtimeName, "SteamVR/OpenXR") && RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
1613   Возвращает false
1615 Возвращает true
```

<a id="sym-719059"></a>

## CheckPlatformAcquireOnAnyThreadSupport

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1618 · function

```
bool CheckPlatformAcquireOnAnyThreadSupport(const XrInstanceProperties & InstanceProps)
```

AST · строки 1618–1630

```
1620 Объявляет — int32 AcquireMode = CVarOpenXRAcquireMode.GetValueOnAnyThread();
1621 Если (AcquireMode > 0)
1623   Возвращает AcquireMode == 1
1625 Иначе
1625   Если (RHIGetInterfaceType() != ERHIInterfaceType::Vulkan || FCStringAnsi::Strstr(InstanceProps.runtimeName, "Oculus"))
1627     Возвращает true
1629 Возвращает false
```

<a id="sym-719060"></a>

## FOpenXRHMD::FOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1632 · function

```
FOpenXRHMD::FOpenXRHMD(const FAutoRegister & AutoRegister,XrInstance InInstance,TRefCountPtr<FOpenXRRenderBridge> & InRenderBridge,TArray<const char * > InEnabledExtensions,TArray<IOpenXRExtensionPlugin * > InExtensionPlugins,IARSystemSupport * ARSystemSupport,EOpenXRAPIVersion InOpenXRAPIVersion)
```

AST с фрагментами · строки 1632–1755

```
1633 Инициализирует — : FHeadMountedDisplayBase(ARSystemSupport) , FHMDSceneViewExtension(AutoRegister) , FOpenXRAssetManager(InInstance, this) , bStereoEnabled(false) , bIsRunning(false) , bIsReady(false) , bIsRendering(false) , bIsSynchronized(false) , bShouldWait(true) , bIsExitingSessionByxrRequestExitSession(false) , bNeedReBuildOcclusionMesh(true) , bIsMobileMultiViewEnabled(false) , bSupportsHandTracking(false) , bIsStandaloneStereoOnlyDevice(false) , bRuntimeRequiresRHIContext(false) , bIsTrackingOnlySession(false) , CurrentSessionState(XR_SESSION_STATE_UNKNOWN) , EnabledExtensions(std::move(InEnabledExtensions)) , InputModule(nullptr) , ExtensionPlugins(std::move(InExtensionPlugins)) , Instance(InInstance) , OpenXRAPIVersion(InOpenXRAPIVersion) , System(XR_NULL_SYSTEM_ID) , Session(XR_NULL_HANDLE) , LocalSpace(XR_NULL_HANDLE) , LocalFloorSpace(XR_NULL_HANDLE) , StageSpace(XR_NULL_HANDLE) , CustomSpace(XR_NULL_HANDLE) , TrackingSpaceType(XR_REFERENCE_SPACE_TYPE_STAGE) , SelectedViewConfigurationType(XR_VIEW_CONFIGURATION_TYPE_MAX_ENUM) , SelectedEnvironmentBlendMode(XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM) , RenderBridge(InRenderBridge) , RendererModule(nullptr) , LastRequestedColorSwapchainFormat(0) , LastActualColorSwapchainFormat(0) , LastRequestedDepthSwapchainFormat(PF_DepthStencil) , bTrackingSpaceInvalid(true) , bUseCustomReferenceSpace(false) , BaseOrientation(FQuat::Identity) , BasePosition(FVector::ZeroVector) , LayerColorScale{ 1.0f, 1.0f, 1.0f, 1.0f } , LayerColorBias{ 0.0f, 0.0f, 0.0f, 0.0f } , bxrGetSystemPropertiesSuccessful(false) , RecommendedMotionVectorTextureSize(0, 0)
1678 Вызывает check(OpenXRAPIVersion != EOpenXRAPIVersion::V_INVALID)
1680 Записывает в InstanceProperties значение { XR_TYPE_INSTANCE_PROPERTIES, nullptr }
1681 Вызывает XR_ENSURE(xrGetInstanceProperties(Instance, &InstanceProperties))
1682 Записывает в InstanceProperties.runtimeName[XR_MAX_RUNTIME_NAME_SIZE - 1] значение 0
1684 Записывает в bDepthExtensionSupported значение IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_DEPTH_EXTENSION_NAME) && CheckPlatformDepthExtensionSupport(InstanceProperties)
1685 Записывает в bHiddenAreaMaskSupported значение IsExtensionEnabled(XR_KHR_VISIBILITY_MASK_EXTENSION_NAME) && !FCStringAnsi::Strstr(InstanceProperties.runtimeName, "Oculus")
1686 Записывает в bViewConfigurationFovSupported значение IsExtensionEnabled(XR_EPIC_VIEW_CONFIGURATION_FOV_EXTENSION_NAME)
1687 Записывает в bCompositionLayerColorScaleBiasSupported значение IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_COLOR_SCALE_BIAS_EXTENSION_NAME)
1688 Записывает в bSupportsHandTracking значение IsExtensionEnabled(XR_EXT_HAND_TRACKING_EXTENSION_NAME)
1689 Записывает в bSpaceAccelerationSupported значение IsExtensionEnabled(XR_EPIC_SPACE_ACCELERATION_NAME)
1690 Записывает в bIsAcquireOnAnyThreadSupported значение CheckPlatformAcquireOnAnyThreadSupport(InstanceProperties)
1691 Записывает в bUseWaitCountToAvoidExtraXrBeginFrameCalls значение CVarOpenXRUseWaitCountToAvoidExtraXrBeginFrameCalls.GetValueOnAnyThread()
1693 Вызывает ReconfigureForShaderPlatform(GMaxRHIShaderPlatform)
1695 Записывает в bFoveationExtensionSupported значение IsExtensionEnabled(XR_FB_SWAPCHAIN_UPDATE_STATE_EXTENSION_NAME) && IsExtensionEnabled(XR_FB_FOVEATION_EXTENSION_NAME) && IsExtensionEnabled(XR_FB_FOVEATION_CONFIGURATION_EXTENSION_NAME)
1700 Записывает в bEquirectLayersSupported значение IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_EQUIRECT_EXTENSION_NAME) || IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_EQUIRECT2_EXTENSION_NAME)
1701 Записывает в bCylinderLayersSupported значение IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_CYLINDER_EXTENSION_NAME)
1702 Записывает в bCubemapLayersSupported значение IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_CUBE_EXTENSION_NAME)
1704 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
1705   Обновляет bFoveationExtensionSupported операцией &= с IsExtensionEnabled(XR_FB_FOVEATION_VULKAN_EXTENSION_NAME) && GRHISupportsAttachmentVariableRateShading && GRHIVariableRateShadingImageDataType == VRSImage_Fractional
1708 Записывает в bLocalFloorSpaceSupported значение IsOpenXRAPIVersionMet(EOpenXRAPIVersion::V_1_1) || IsExtensionEnabled(XR_EXT_LOCAL_FLOOR_EXTENSION_NAME)
1710 Обновляет bIsStandaloneStereoOnlyDevice операцией |= с UE::OpenXR::bStandAloneStereoOnlyDevice
1711 Если (bIsStandaloneStereoOnlyDevice)
1713   Вызывает UE_LOGF(LogHMD, Log, "IsStandaloneStereoOnlyDevice %i because of XR.StandAloneStereoOnlyDevice", bIsStandaloneStereoOnlyDevice)
1715 Иначе
1717   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1719     Если (Module->IsStandaloneStereoOnlyDevice())
1721       Записывает в bIsStandaloneStereoOnlyDevice значение true
1722       Вызывает UE_LOGF(LogHMD, Log, "IsStandaloneStereoOnlyDevice %i because of Plugin %ls", bIsStandaloneStereoOnlyDevice, *Module->GetDisplayName())
1728 Записывает в bIsTrackingOnlySession значение FParse::Param(FCommandLine::Get(), TEXT("xrtrackingonly"))
1731 Объявляет — XrPath UserHead = XR_NULL_PATH;
1732 Вызывает XR_ENSURE(xrStringToPath(Instance, "/user/head", &UserHead))
1733 Вызывает ensure(DeviceSpaces.Emplace(XR_NULL_HANDLE, UserHead) == HMDDeviceId)
1735 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1737   Вызывает Module->BindExtensionPluginDelegates(*this)
1738   Обновляет bRuntimeRequiresRHIContext операцией |= с Module->RequiresRHIContext()
1741 Записывает в FrameSynthesisLastTrackingToWorld значение FTransform::Identity
1743 Объявляет — const UOpenXRHMDSettings* Settings = GetDefault<UOpenXRHMDSettings>();
1744 Записывает в bRuntimeFoveationSupported значение bFoveationExtensionSupported && (Settings != nullptr ? Settings->bIsFBFoveationEnabled : false)
1745 Если (bRuntimeFoveationSupported && !FBFoveationImageGenerator.IsValid())
1747   Записывает в FBFoveationImageGenerator значение MakeUnique<FFBFoveationImageGenerator>(bRuntimeFoveationSupported, Instance, this, bIsMobileMultiViewEnabled)
1748   Вызывает GVRSImageManager.RegisterExternalImageGenerator(FBFoveationImageGenerator.Get())
1751 Если (FSlateApplication::IsInitialized())
1753   Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddRaw(this, &FOpenXRHMD::OnBackBufferReadyToPresent)
```

<a id="sym-719061"></a>

## FOpenXRHMD::~FOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1758 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOpenXRHMD::~FOpenXRHMD()
```

AST · строки 1758–1771

```
1760 Если (bRuntimeFoveationSupported)
1762   Вызывает GVRSImageManager.UnregisterExternalImageGenerator(FBFoveationImageGenerator.Get())
1763   Вызывает FBFoveationImageGenerator.Reset()
1765 Вызывает DestroySession()
1767 Если (FSlateApplication::IsInitialized())
1769   Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().RemoveAll(this)
```

<a id="sym-719062"></a>

## FOpenXRHMD::ReconfigureForShaderPlatform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1774 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FOpenXRHMD::ReconfigureForShaderPlatform(EShaderPlatform NewShaderPlatform)
```

AST · строки 1774–1792

```
1776 Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(NewShaderPlatform);
1777 Записывает в bIsMobileMultiViewEnabled значение Aspects.IsMobileMultiViewEnabled()
1779 Объявляет — static const auto CVarPropagateAlpha = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
1780 Объявляет — static const auto CVarPropagateAlphaMobile = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.PropagateAlpha"));
1781 Записывает в bProjectionLayerAlphaEnabled значение IsMobilePlatform(NewShaderPlatform) ? CVarPropagateAlphaMobile->GetBool() : CVarPropagateAlpha->GetBool()
1783 Записывает в ConfiguredShaderPlatform значение NewShaderPlatform
1785 Вызывает UE_LOGF(LogHMD, Log, "HMD configured for shader platform %ls, bIsMobileMultiViewEnabled=%d, bProjectionLayerAlphaEnabled=%d", *LexToString(ConfiguredShaderPlatform), bIsMobileMultiViewEnabled, bProjectionLayerAlphaEnabled )
1791 Возвращает true
```

<a id="sym-719063"></a>

## FOpenXRHMD::GetSupportedEnvironmentBlendModes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1794 · function

```
TArray<XrEnvironmentBlendMode> FOpenXRHMD::GetSupportedEnvironmentBlendModes() const
```

AST · строки 1794–1803

```
1796 Объявляет — TArray<XrEnvironmentBlendMode> BlendModes;
1797 Объявляет — uint32 BlendModeCount;
1798 Вызывает XR_ENSURE(xrEnumerateEnvironmentBlendModes(Instance, System, SelectedViewConfigurationType, 0, &BlendModeCount, nullptr))
1800 Вызывает BlendModes.Init(XR_ENVIRONMENT_BLEND_MODE_OPAQUE, BlendModeCount)
1801 Вызывает XR_ENSURE(xrEnumerateEnvironmentBlendModes(Instance, System, SelectedViewConfigurationType, BlendModeCount, &BlendModeCount, BlendModes.GetData()))
1802 Возвращает BlendModes
```

<a id="sym-719064"></a>

## FOpenXRHMD::GetPipelinedFrameStateForThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1805 · function

```
FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly FOpenXRHMD::GetPipelinedFrameStateForThread() const
```

AST · строки 1805–1822

```
1808 Вызывает check(!IsInRHIThread())
1813 Если (IsInActualRenderingThread() || IsInParallelRenderingThread())
1815   Возвращает FPipelinedFrameStateAccessorReadOnly(PipelinedFrameStateRendering, PipelinedFrameStateRenderingAccessGuard)
1817 Иначе
1819   Вызывает check(IsInGameThread() || IsInParallelGameThread())
1820   Возвращает FPipelinedFrameStateAccessorReadOnly(PipelinedFrameStateGame, PipelinedFrameStateGameAccessGuard)
```

<a id="sym-719065"></a>

## FOpenXRHMD::GetPipelinedFrameStateForThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1824 · function

```
FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite FOpenXRHMD::GetPipelinedFrameStateForThread()
```

AST · строки 1824–1838

```
1827 Вызывает check(!IsInRHIThread())
1829 Если (IsInActualRenderingThread() || IsInParallelRenderingThread())
1831   Возвращает FPipelinedFrameStateAccessorReadWrite(PipelinedFrameStateRendering, PipelinedFrameStateRenderingAccessGuard)
1833 Иначе
1835   Вызывает check(IsInGameThread() || IsInParallelGameThread())
1836   Возвращает FPipelinedFrameStateAccessorReadWrite(PipelinedFrameStateGame, PipelinedFrameStateGameAccessGuard)
```

<a id="sym-719066"></a>

## FOpenXRHMD::UpdateDeviceLocations

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1840 · function

```
void FOpenXRHMD::UpdateDeviceLocations(bool bUpdateOpenXRExtensionPlugins)
```

AST · строки 1840–1904

```
1842 Вызывает SCOPED_NAMED_EVENT(UpdateDeviceLocations, FColor::Red)
1844 Объявляет — FPipelinedFrameStateAccessorReadWrite LockedPipelineState = GetPipelinedFrameStateForThread();
1845 Объявляет — FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
1849 Если (PipelineState.bXrFrameStateUpdated && PipelineState.TrackingSpace.IsValid())
1851   Объявляет — FReadScopeLock Lock(DeviceMutex);
1852   Вызывает PipelineState.DeviceLocations.SetNumZeroed(DeviceSpaces.Num())
1853   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < PipelineState.DeviceLocations.Num(); DeviceIndex++)
1855     Объявляет — const FDeviceSpace& DeviceSpace = DeviceSpaces[DeviceIndex];
1856     Объявляет — XrSpaceLocation& CachedDeviceLocation = PipelineState.DeviceLocations[DeviceIndex];
1857     Записывает в CachedDeviceLocation.type значение XR_TYPE_SPACE_LOCATION
1859     Если (DeviceSpace.Space != XR_NULL_HANDLE)
1861       Объявляет — XrSpaceLocation NewDeviceLocation = { XR_TYPE_SPACE_LOCATION };
1862       Объявляет — XrResult Result = xrLocateSpace(DeviceSpace.Space, PipelineState.TrackingSpace->Handle, PipelineState.FrameState.predictedDisplayTime, &NewDeviceLocation);
1863       Если (Result == XR_ERROR_TIME_INVALID)
1866         Записывает в PipelineState.DeviceLocations[DeviceIndex].locationFlags значение 0
1868       Иначе
1868         Если (Result != XR_SUCCESS)
1870           Записывает в PipelineState.DeviceLocations[DeviceIndex].locationFlags значение 0
1871           Вызывает ensureMsgf(XR_SUCCEEDED(Result), TEXT("OpenXR xrLocateSpace failed with result %s.  No pose fetched."), OpenXRResultToString(Result))
1873         Иначе
1876           Обновляет CachedDeviceLocation.locationFlags операцией &= с ~(XR_SPACE_LOCATION_POSITION_TRACKED_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT)
1877           Если (NewDeviceLocation.locationFlags & (XR_SPACE_LOCATION_POSITION_VALID_BIT))
1879             Записывает в CachedDeviceLocation.pose.position значение NewDeviceLocation.pose.position
1880             Обновляет CachedDeviceLocation.locationFlags операцией |= с (NewDeviceLocation.locationFlags & (XR_SPACE_LOCATION_POSITION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT))
1882           Если (NewDeviceLocation.locationFlags & (XR_SPACE_LOCATION_ORIENTATION_VALID_BIT))
1884             Записывает в CachedDeviceLocation.pose.orientation значение NewDeviceLocation.pose.orientation
1885             Обновляет CachedDeviceLocation.locationFlags операцией |= с (NewDeviceLocation.locationFlags & (XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT))
1889     Иначе
1892       Записывает в CachedDeviceLocation.locationFlags значение 0
1896   Если (bUpdateOpenXRExtensionPlugins)
1898     Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1900       Вызывает Module->UpdateDeviceLocations(Session, PipelineState.FrameState.predictedDisplayTime, PipelineState.TrackingSpace->Handle)
```

<a id="sym-719067"></a>

## FOpenXRHMD::EnumerateViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1906 · function

```
void FOpenXRHMD::EnumerateViews(FPipelinedFrameState & PipelineState)
```

AST · строки 1906–1972

```
1908 Вызывает SCOPED_NAMED_EVENT(EnumerateViews, FColor::Red)
1911 Объявляет — uint32 ViewConfigCount = 0;
1912 Объявляет — TArray<XrViewConfigurationViewFovEPIC> ViewFov;
1913 Объявляет — TArray<XrFrameSynthesisConfigViewEXT> ViewFrameSynthesis;
1915 Вызывает XR_ENSURE(xrEnumerateViewConfigurationViews(Instance, System, SelectedViewConfigurationType, 0, &ViewConfigCount, nullptr))
1916 Вызывает ViewFov.SetNum(ViewConfigCount)
1917 Вызывает ViewFrameSynthesis.SetNum(ViewConfigCount)
1918 Вызывает PipelineState.ViewConfigs.Empty(ViewConfigCount)
1919 Цикл — for (uint32 ViewIndex = 0; ViewIndex < ViewConfigCount; ViewIndex++)
1921   Объявляет — XrViewConfigurationView View;
1922   Записывает в View.type значение XR_TYPE_VIEW_CONFIGURATION_VIEW
1924   Записывает в ViewFov[ViewIndex].type значение XR_TYPE_VIEW_CONFIGURATION_VIEW_FOV_EPIC
1925   Записывает в ViewFov[ViewIndex].next значение nullptr
1926   Записывает в View.next значение bViewConfigurationFovSupported ? &ViewFov[ViewIndex] : nullptr
1928   Если (IsExtensionEnabled(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME))
1930     Вызывает check(!IsExtensionEnabled(XR_FB_SPACE_WARP_EXTENSION_NAME))
1932     Записывает в ViewFrameSynthesis[ViewIndex].type значение XR_TYPE_FRAME_SYNTHESIS_CONFIG_VIEW_EXT
1933     Записывает в ViewFrameSynthesis[ViewIndex].next значение View.next
1934     Записывает в View.next значение &ViewFrameSynthesis[ViewIndex]
1937   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1939     Записывает в View.next значение Module->OnEnumerateViewConfigurationViews(Instance, System, SelectedViewConfigurationType, ViewIndex, View.next)
1942   Объявляет — XrFrameSynthesisConfigViewEXT FrameSynthesisViewConfig = { XR_TYPE_FRAME_SYNTHESIS_CONFIG_VIEW_EXT };
1944   Вызывает PipelineState.ViewConfigs.Add(View)
1946 Вызывает XR_ENSURE(xrEnumerateViewConfigurationViews(Instance, System, SelectedViewConfigurationType, ViewConfigCount, &ViewConfigCount, PipelineState.ViewConfigs.GetData()))
1949 Вызывает PipelineState.Views.SetNum(PipelineState.ViewConfigs.Num())
1950 Цикл — for (int ViewIndex = 0; ViewIndex < PipelineState.Views.Num(); ViewIndex++)
1952   Объявляет — XrView& View = PipelineState.Views[ViewIndex];
1953   Записывает в View.type значение XR_TYPE_VIEW
1954   Записывает в View.next значение nullptr
1955   Записывает в View.fov значение bViewConfigurationFovSupported ? ViewFov[ViewIndex].recommendedFov : XrFovf{-PI / 4.0f, PI / 4.0f, PI / 4.0f, -PI / 4.0f}
1959   Записывает в View.pose значение ToXrPose(FTransform::Identity)
1962 Объявляет — const bool bUseFrameSynthesis = !PipelineState.Views.IsEmpty() && IsExtensionEnabled(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME) && ViewFrameSynthesis[0].recommendedMotionVectorImageRectWidth > 0 && ViewFrameSynthesis[0].recommendedMotionVectorImageRectHeight > 0;
1967 Если (bUseFrameSynthesis)
1969   Объявляет — const XrFrameSynthesisConfigViewEXT& Config = ViewFrameSynthesis[0];
1970   Записывает в RecommendedMotionVectorTextureSize значение FIntPoint(Config.recommendedMotionVectorImageRectWidth, Config.recommendedMotionVectorImageRectHeight)
```

<a id="sym-719068"></a>

## FOpenXRHMD::BuildOcclusionMeshes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 1974 · function

```
void FOpenXRHMD::BuildOcclusionMeshes()
```

AST · строки 1974–2003

```
1976 Вызывает SCOPED_NAMED_EVENT(BuildOcclusionMeshes, FColor::Red)
1978 Объявляет — uint32_t ViewCount = 0;
1979 Вызывает XR_ENSURE(xrEnumerateViewConfigurationViews(Instance, System, SelectedViewConfigurationType, 0, &ViewCount, nullptr))
1980 Вызывает HiddenAreaMeshes.SetNum(ViewCount)
1981 Вызывает VisibleAreaMeshes.SetNum(ViewCount)
1983 Объявляет — bool bAnyViewSucceeded = false;
1985 Цикл — for (uint32_t View = 0; View < ViewCount; ++View)
1987   Если (BuildOcclusionMesh(XR_VISIBILITY_MASK_TYPE_VISIBLE_TRIANGLE_MESH_KHR, View, VisibleAreaMeshes[View]) && BuildOcclusionMesh(XR_VISIBILITY_MASK_TYPE_HIDDEN_TRIANGLE_MESH_KHR, View, HiddenAreaMeshes[View]))
1990     Записывает в bAnyViewSucceeded значение true
1994 Если (!bAnyViewSucceeded)
1996   Вызывает UE_LOGF(LogHMD, Error, "Failed to create all visibility mask meshes for device/views. Abandoning visibility mask.")
1998   Вызывает HiddenAreaMeshes.Empty()
1999   Вызывает VisibleAreaMeshes.Empty()
2002 Записывает в bNeedReBuildOcclusionMesh значение false
```

<a id="sym-719069"></a>

## FOpenXRHMD::BuildOcclusionMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2005 · function

```
bool FOpenXRHMD::BuildOcclusionMesh(XrVisibilityMaskTypeKHR Type,int View,FHMDViewMesh & Mesh)
```

AST · строки 2005–2095

```
2007 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
2008 Если (!Session)
2010   Возвращает false
2013 Объявляет — PFN_xrGetVisibilityMaskKHR GetVisibilityMaskKHR;
2014 Вызывает XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrGetVisibilityMaskKHR", (PFN_xrVoidFunction*)&GetVisibilityMaskKHR))
2016 Объявляет — XrVisibilityMaskKHR VisibilityMask = { XR_TYPE_VISIBILITY_MASK_KHR };
2017 Вызывает XR_ENSURE(GetVisibilityMaskKHR(Session, SelectedViewConfigurationType, View, Type, &VisibilityMask))
2019 Если (VisibilityMask.indexCountOutput == 0)
2022   Возвращает false
2024 Если (!VisibilityMask.indexCountOutput || (VisibilityMask.indexCountOutput % 3) != 0 || VisibilityMask.vertexCountOutput == 0)
2026   Вызывает UE_LOGF(LogHMD, Error, "Visibility Mask Mesh returned from runtime is invalid.")
2027   Возвращает false
2030 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
2032 Объявляет — const FRHIBufferCreateDesc VertexCreateDesc = FRHIBufferCreateDesc::CreateVertex<FFilterVertex>(TEXT("FOpenXRHMD"), VisibilityMask.vertexCountOutput) .AddUsage(EBufferUsageFlags::Static) .SetInitActionInitializer() .DetermineInitialState();
2037 Объявляет — TRHIBufferInitializer<FFilterVertex> VertexInitialData = RHICmdList.CreateBufferInitializer(VertexCreateDesc);
2039 Объявляет — const FRHIBufferCreateDesc IndexCreateDesc = FRHIBufferCreateDesc::CreateIndex<uint32>(TEXT("FOpenXRHMD"), VisibilityMask.indexCountOutput) .AddUsage(EBufferUsageFlags::Static) .SetInitActionInitializer() .DetermineInitialState();
2044 Объявляет — TRHIBufferInitializer<uint32> IndexInitialData = RHICmdList.CreateBufferInitializer(IndexCreateDesc);
2046 Объявляет — TUniquePtr<XrVector2f[]> const OutVertices = MakeUnique<XrVector2f[]>(VisibilityMask.vertexCountOutput);
2047 Объявляет — TUniquePtr<uint32[]> const OutIndices = MakeUnique<uint32[]>(VisibilityMask.indexCountOutput);
2049 Записывает в VisibilityMask.vertexCapacityInput значение VisibilityMask.vertexCountOutput
2050 Записывает в VisibilityMask.indexCapacityInput значение VisibilityMask.indexCountOutput
2051 Записывает в VisibilityMask.indices значение OutIndices.Get()
2052 Записывает в VisibilityMask.vertices значение OutVertices.Get()
2054 Вызывает GetVisibilityMaskKHR(Session, SelectedViewConfigurationType, View, Type, &VisibilityMask)
2056 Вызывает IndexInitialData.WriteArray(MakeConstArrayView(OutIndices.Get(), VisibilityMask.indexCountOutput))
2059 Объявляет — FMatrix Projection = GetStereoProjectionMatrix(View);
2061 Вызывает ensure(VisibilityMask.vertexCapacityInput == VisibilityMask.vertexCountOutput)
2062 Вызывает ensure(VisibilityMask.indexCapacityInput == VisibilityMask.indexCountOutput)
2064 Цикл — for (uint32 VertexIndex = 0; VertexIndex < VisibilityMask.vertexCountOutput; ++VertexIndex)
2066   Объявляет — FFilterVertex Vertex = { FVector4f(ForceInitToZero), FVector2f(ForceInitToZero) };
2067   Объявляет — FVector Position(OutVertices[VertexIndex].x, OutVertices[VertexIndex].y, 1.0f);
2069   Записывает в Vertex.Position значение (FVector4f)Projection.TransformPosition(Position)
2071   Если (Type == XR_VISIBILITY_MASK_TYPE_VISIBLE_TRIANGLE_MESH_KHR)
2075     Записывает в Vertex.Position.X значение Vertex.Position.X / 2.0f + .5f
2076     Записывает в Vertex.Position.Y значение Vertex.Position.Y / -2.0f + .5f
2077     Записывает в Vertex.Position.Z значение 0.0f
2078     Записывает в Vertex.Position.W значение 1.0f
2081   Записывает в Vertex.UV.X значение Vertex.Position.X
2082   Записывает в Vertex.UV.Y значение Vertex.Position.Y
2084   Вызывает VertexInitialData.WriteValueAtIndex(VertexIndex, Vertex)
2087 Записывает в Mesh.VertexBufferRHI значение VertexInitialData.Finalize()
2088 Записывает в Mesh.IndexBufferRHI значение IndexInitialData.Finalize()
2090 Записывает в Mesh.NumIndices значение VisibilityMask.indexCountOutput
2091 Записывает в Mesh.NumVertices значение VisibilityMask.vertexCountOutput
2092 Записывает в Mesh.NumTriangles значение Mesh.NumIndices / 3
2094 Возвращает true
```

<a id="sym-719070"></a>

## ShowRestartWarning

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2099 · function

```
void ShowRestartWarning(const FText & Title)
```

AST · строки 2099–2107

```
2101 Если (EAppReturnType::Ok == FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("EditorRestartMsg", "The OpenXR runtime requires switching to a different GPU adapter, this requires an editor restart. Do you wish to restart now (you will be prompted to save any changes)?"), Title))
2105   Вызывает FUnrealEdMisc::Get().RestartEditor(false)
```

<a id="sym-719071"></a>

## FOpenXRHMD::PopulateAnalyticsAttributes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2110 · function

```
bool FOpenXRHMD::PopulateAnalyticsAttributes(TArray<FAnalyticsEventAttribute> & EventAttributes)
```

AST · строки 2110–2119

```
2112 Если (!FHeadMountedDisplayBase::PopulateAnalyticsAttributes(EventAttributes))
2114   Возвращает false
2117 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("xrGetSystemPropertiesSuccessful"), bxrGetSystemPropertiesSuccessful))
2118 Возвращает true
```

<a id="sym-719072"></a>

## FOpenXRHMD::AcquireSystemIdAndProperties

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2121 · function

```
bool FOpenXRHMD::AcquireSystemIdAndProperties()
```

AST · строки 2121–2171

```
2124 Записывает в System значение IOpenXRHMDModule::Get().GetSystemId()
2125 Если (!System)
2127   Возвращает false
2131 Записывает в SystemProperties значение XrSystemProperties{ XR_TYPE_SYSTEM_PROPERTIES }
2132 Объявляет — void* Tail = &SystemProperties;
2133 Объявляет — XrSystemHandTrackingPropertiesEXT HandTrackingSystemProperties = { XR_TYPE_SYSTEM_HAND_TRACKING_PROPERTIES_EXT };
2134 Если (IsExtensionEnabled(XR_EXT_HAND_TRACKING_EXTENSION_NAME))
2136   Вызывает OpenXR::AppendChainStruct(Tail, &HandTrackingSystemProperties)
2138 Объявляет — XrSystemUserPresencePropertiesEXT UserPresenceSystemProperties = { XR_TYPE_SYSTEM_USER_PRESENCE_PROPERTIES_EXT };
2139 Если (IsExtensionEnabled(XR_EXT_USER_PRESENCE_EXTENSION_NAME))
2141   Вызывает OpenXR::AppendChainStruct(Tail, &UserPresenceSystemProperties)
2143 Объявляет — XrSystemSpaceWarpPropertiesFB SpaceWarpViewConfig = { XR_TYPE_SYSTEM_SPACE_WARP_PROPERTIES_FB };
2144 Если (IsExtensionEnabled(XR_FB_SPACE_WARP_EXTENSION_NAME))
2146   Вызывает check(!IsExtensionEnabled(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME))
2147   Вызывает OpenXR::AppendChainStruct(Tail, &SpaceWarpViewConfig)
2150 Объявляет — XrResult GetSystemPropsResult = xrGetSystemProperties(Instance, System, &SystemProperties);
2151 Вызывает XR_ENSURE(GetSystemPropsResult)
2152 Записывает в bxrGetSystemPropertiesSuccessful значение (GetSystemPropsResult == XR_SUCCESS)
2156 Записывает в bLayerSupportOpenXRCompliant значение SystemProperties.graphicsProperties.maxLayerCount >= XR_MIN_COMPOSITION_LAYERS_SUPPORTED
2157 Записывает в bSupportsHandTracking значение HandTrackingSystemProperties.supportsHandTracking == XR_TRUE
2158 Записывает в bUserPresenceSupported значение UserPresenceSystemProperties.supportsUserPresence == XR_TRUE
2160 Если (IsExtensionEnabled(XR_FB_SPACE_WARP_EXTENSION_NAME))
2162   Записывает в RecommendedMotionVectorTextureSize значение FIntPoint(SpaceWarpViewConfig.recommendedMotionVectorImageRectWidth, SpaceWarpViewConfig.recommendedMotionVectorImageRectHeight)
2163   Вызывает check(RecommendedMotionVectorTextureSize.X && RecommendedMotionVectorTextureSize.Y)
2168 Записывает в SystemProperties.next значение nullptr
2170 Возвращает true
```

<a id="sym-719073"></a>

## FOpenXRHMD::GetNumHeaders

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2173 · function

```
int32 FOpenXRHMD::GetNumHeaders() const
```

AST · строки 2173–2181

```
2175 Объявляет — int32 NumHeaders = 0;
2176 Перебор — for (const FOpenXRLayer& Layer : NativeLayers)
2178   Обновляет NumHeaders операцией += с Layer.GetNumHeaders()
2180 Возвращает NumHeaders
```

<a id="sym-719074"></a>

## FOpenXRHMD::OnStereoStartup

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2183 · function

```
bool FOpenXRHMD::OnStereoStartup()
```

AST с фрагментами · строки 2183–2422

```
2185 Объявляет — FWriteScopeLock Lock(SessionHandleMutex);
2187 Записывает в bIsExitingSessionByxrRequestExitSession значение false
2189 Если (Session)
2191   Возвращает false
2194 Если (!AcquireSystemIdAndProperties())
2196   Вызывает UE_LOGF(LogHMD, Error, "Failed to get an OpenXR system, please check that you have a VR headset connected.")
2197   Возвращает false
2201 Объявляет — uint32 ConfigurationCount;
2202 Объявляет — TArray<XrViewConfigurationType> ViewConfigTypes;
2203 Вызывает XR_ENSURE(xrEnumerateViewConfigurations(Instance, System, 0, &ConfigurationCount, nullptr))
2205 Вызывает ViewConfigTypes.Init(XR_VIEW_CONFIGURATION_TYPE_PRIMARY_MONO, ConfigurationCount)
2206 Вызывает XR_ENSURE(xrEnumerateViewConfigurations(Instance, System, ConfigurationCount, &ConfigurationCount, ViewConfigTypes.GetData()))
2207 Объявляет — XrViewConfigurationType PreferredFallbackType = ViewConfigTypes[0];
2210 Записывает в ViewConfigTypes значение ViewConfigTypes.FilterByPredicate([&](XrViewConfigurationType Type) { return SupportedViewConfigurations.Contains(Type); })
2218 Объявляет — XrViewConfigurationType* PreferredViewConfiguration = ViewConfigTypes.FindByPredicate([&](XrViewConfigurationType Type) { return Type == CVarOpenXRPreferredViewConfiguration.GetValueOnGameThread(); });
2223 Если (PreferredViewConfiguration)
2225   Записывает в SelectedViewConfigurationType значение *PreferredViewConfiguration
2227 Иначе
2227   Если (ViewConfigTypes.Num() > 0)
2229     Записывает в SelectedViewConfigurationType значение ViewConfigTypes[0]
2233 Если (!ensure(SelectedViewConfigurationType != XR_VIEW_CONFIGURATION_TYPE_MAX_ENUM))
2235   Вызывает UE_LOGF(LogHMD, Error, "No compatible view configuration type found, falling back to runtime preferred type.")
2236   Записывает в SelectedViewConfigurationType значение PreferredFallbackType
2240 Вызывает EnumerateViews(PipelinedFrameStateGame)
2242 Перебор — for (const XrViewConfigurationView& Config : PipelinedFrameStateGame.ViewConfigs)
2244   Объявляет — const float WidthDensityMax = float(Config.maxImageRectWidth) / Config.recommendedImageRectWidth;
2245   Объявляет — const float HeightDensitymax = float(Config.maxImageRectHeight) / Config.recommendedImageRectHeight;
2246   Объявляет — const float PerViewPixelDensityMax = FMath::Min(WidthDensityMax, HeightDensitymax);
2247   Записывает в RuntimePixelDensityMax значение FMath::Min(RuntimePixelDensityMax, PerViewPixelDensityMax)
2252 Объявляет — TArray<XrEnvironmentBlendMode> BlendModes = GetSupportedEnvironmentBlendModes();
2253 Если (!BlendModes.IsEmpty())
2255   Записывает в SelectedEnvironmentBlendMode значение BlendModes[0]
2260 Записывает в PipelinedFrameStateRHI значение PipelinedFrameStateRendering = PipelinedFrameStateGame
2262 Объявляет — XrSessionCreateInfo SessionInfo;
2263 Записывает в SessionInfo.type значение XR_TYPE_SESSION_CREATE_INFO
2264 Записывает в SessionInfo.next значение nullptr
2265 Если (RenderBridge.IsValid())
2267   Записывает в SessionInfo.next значение RenderBridge->GetGraphicsBinding(System)
2268   Если (!SessionInfo.next)
2270     Вызывает UE_LOGF(LogHMD, Warning, "Failed to get an OpenXR graphics binding, editor restart required.")
2271     Ветка препроцессора — #if WITH_EDITOR
2272       Вызывает ShowRestartWarning(LOCTEXT("EditorRestartMsg_Title", "Editor Restart Required"))
2274     Возвращает false
2277 Записывает в SessionInfo.createFlags значение 0
2278 Записывает в SessionInfo.systemId значение System
2279 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
2281   Записывает в SessionInfo.next значение Module->OnCreateSession(Instance, System, SessionInfo.next)
2284 Если (!XR_ENSURE(xrCreateSession(Instance, &SessionInfo, &Session)))
2286   Вызывает UE_LOGF(LogHMD, Warning, "xrCreateSession failed.")
2287   Возвращает false
2290 Вызывает UE_LOGF(LogHMD, Verbose, "xrCreateSession created %llu", Session)
2292 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
2294   Вызывает Module->PostCreateSession(Session)
2297 Объявляет — uint32_t ReferenceSpacesCount;
2298 Вызывает XR_ENSURE(xrEnumerateReferenceSpaces(Session, 0, &ReferenceSpacesCount, nullptr))
2300 Объявляет — TArray<XrReferenceSpaceType> ReferenceSpaces;
2301 Вызывает ReferenceSpaces.SetNum(ReferenceSpacesCount)
2303 Перебор — for (auto& SpaceIter : ReferenceSpaces)
2304   Записывает в SpaceIter значение XR_REFERENCE_SPACE_TYPE_VIEW
2305 Вызывает XR_ENSURE(xrEnumerateReferenceSpaces(Session, (uint32_t)ReferenceSpaces.Num(), &ReferenceSpacesCount, ReferenceSpaces.GetData()))
2306 Вызывает ensure(ReferenceSpacesCount == ReferenceSpaces.Num())
2308 Объявляет — XrSpace HmdSpace = XR_NULL_HANDLE;
2309 Объявляет — XrReferenceSpaceCreateInfo SpaceInfo;
2310 Вызывает ensure(ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_VIEW))
2311 Записывает в SpaceInfo.type значение XR_TYPE_REFERENCE_SPACE_CREATE_INFO
2312 Записывает в SpaceInfo.next значение nullptr
2313 Записывает в SpaceInfo.referenceSpaceType значение XR_REFERENCE_SPACE_TYPE_VIEW
2314 Записывает в SpaceInfo.poseInReferenceSpace значение ToXrPose(FTransform::Identity)
2315 Вызывает XR_ENSURE(xrCreateReferenceSpace(Session, &SpaceInfo, &HmdSpace))
2317 Объявляет — FWriteScopeLock DeviceLock(DeviceMutex);
2318 Записывает в DeviceSpaces[HMDDeviceId].Space значение HmdSpace
2321 Вызывает ensure(ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_LOCAL))
2322 Записывает в SpaceInfo.referenceSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL
2323 Вызывает XR_ENSURE(xrCreateReferenceSpace(Session, &SpaceInfo, &LocalSpace))
2325 Если (ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR))
2327   Записывает в SpaceInfo.referenceSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
2328   Вызывает XR_ENSURE(xrCreateReferenceSpace(Session, &SpaceInfo, &LocalFloorSpace))
2331 Если (ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_STAGE))
2333   Записывает в SpaceInfo.referenceSpaceType значение TrackingSpaceType
2334   Вызывает XR_ENSURE(xrCreateReferenceSpace(Session, &SpaceInfo, &StageSpace))
2337 Записывает в bUseCustomReferenceSpace значение false
2338 Объявляет — XrReferenceSpaceType CustomReferenceSpaceType = XR_REFERENCE_SPACE_TYPE_LOCAL;
2339 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
2341   Если (Module->UseCustomReferenceSpaceType(CustomReferenceSpaceType))
2343     Записывает в bUseCustomReferenceSpace значение true
2344     Выходит из ближайшего цикла или switch — break;
2350 Если (bUseCustomReferenceSpace && ReferenceSpaces.Contains(CustomReferenceSpaceType))
2352   Записывает в TrackingSpaceType значение CustomReferenceSpaceType
2353   Записывает в SpaceInfo.referenceSpaceType значение TrackingSpaceType
2354   Вызывает XR_ENSURE(xrCreateReferenceSpace(Session, &SpaceInfo, &CustomSpace))
2356 Иначе
2356   Если (ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_STAGE))
2358     Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_STAGE
2360   Иначе
2360     Если (ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR))
2362       Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
2364     Иначе
2366       Вызывает ensure(ReferenceSpaces.Contains(XR_REFERENCE_SPACE_TYPE_LOCAL))
2367       Записывает в TrackingSpaceType значение XR_REFERENCE_SPACE_TYPE_LOCAL
2371 Записывает в BaseOrientation значение FQuat::Identity
2372 Записывает в BasePosition значение FVector::ZeroVector
2373 Записывает в PipelinedFrameStateGame.TrackingSpace значение MakeShared<FTrackingSpace>(TrackingSpaceType)
2374 Вызывает PipelinedFrameStateGame.TrackingSpace->CreateSpace(Session)
2378 Объявляет — FWriteScopeLock DeviceLock(DeviceMutex);
2379 Перебор — for (FDeviceSpace& DeviceSpace : DeviceSpaces)
2381   Вызывает DeviceSpace.CreateSpace(Session)
2385 Если (RenderBridge.IsValid())
2387   Вызывает RenderBridge->SetOpenXRHMD(this)
2391 Объявляет — static const FName RendererModuleName("Renderer");
2392 Записывает в RendererModule значение FModuleManager::GetModulePtr<IRendererModule>(RendererModuleName)
2394 Объявляет — bool bUseExtensionSpectatorScreenController = false;
2395 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
2397   Записывает в bUseExtensionSpectatorScreenController значение Module->GetSpectatorScreenController(this, SpectatorScreenController)
2398   Если (bUseExtensionSpectatorScreenController)
2400     Выходит из ближайшего цикла или switch — break;
2404 Если (!bUseExtensionSpectatorScreenController && !bIsStandaloneStereoOnlyDevice)
2406   Записывает в SpectatorScreenController значение MakeUnique<FDefaultSpectatorScreenController>(this)
2407   Вызывает UE_LOGF(LogHMD, Verbose, "OpenXR using base spectator screen.")
2409 Иначе
2411   Если (SpectatorScreenController == nullptr)
2413     Вызывает UE_LOGF(LogHMD, Verbose, "OpenXR disabling spectator screen.")
2415   Иначе
2417     Вызывает UE_LOGF(LogHMD, Verbose, "OpenXR using extension spectator screen.")
2421 Возвращает true
```

<a id="sym-719075"></a>

## FOpenXRHMD::OnStereoStartup::__anonb3c264880402

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2211 · function

```
FOpenXRHMD::OnStereoStartup::__anonb3c264880402(XrViewConfigurationType Type)
```

Лямбда AST · строки 2211–2213

```
2210 Захват лямбды — [&]
2212 Возвращает SupportedViewConfigurations.Contains(Type)
```

<a id="sym-719076"></a>

## FOpenXRHMD::OnStereoStartup::__anonb3c264880502

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2219 · function

```
FOpenXRHMD::OnStereoStartup::__anonb3c264880502(XrViewConfigurationType Type)
```

Лямбда AST · строки 2219–2221

```
2218 Захват лямбды — [&]
2220 Возвращает Type == CVarOpenXRPreferredViewConfiguration.GetValueOnGameThread()
```

<a id="sym-719077"></a>

## FOpenXRHMD::OnStereoTeardown

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2424 · function

```
bool FOpenXRHMD::OnStereoTeardown()
```

AST · строки 2424–2450

```
2426 Объявляет — XrResult Result = XR_ERROR_SESSION_NOT_RUNNING;
2428 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
2429 Если (Session != XR_NULL_HANDLE)
2431   Вызывает UE_LOGF(LogHMD, Verbose, "FOpenXRHMD::OnStereoTeardown() calling xrRequestExitSession")
2432   Записывает в bIsExitingSessionByxrRequestExitSession значение true
2433   Записывает в Result значение xrRequestExitSession(Session)
2437 Если (Result == XR_ERROR_SESSION_NOT_RUNNING)
2440   Вызывает DestroySession()
2442 Иначе
2444   Вызывает XR_ENSURE_WITH_CALLINFO(Result, "xrRequestExitSession")
2447 Вызывает FCoreDelegates::VRHeadsetRecenter.RemoveAll(this)
2449 Возвращает true
```

<a id="sym-719078"></a>

## FOpenXRHMD::DestroySession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2452 · function

```
void FOpenXRHMD::DestroySession()
```

AST · строки 2452–2530

```
2455 Вызывает FlushRenderingCommands()
2458 Вызывает ResetTrackedDevices()
2460 Объявляет — FWriteScopeLock SessionLock(SessionHandleMutex);
2462 Если (Session != XR_NULL_HANDLE)
2464   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
2466     Вызывает Module->OnDestroySession(Session)
2469   Вызывает InputModule->OnDestroySession()
2473   Вызывает NativeLayers.Reset()
2474   Вызывает BackgroundCompositedEmulatedLayers.Reset()
2475   Вызывает EmulatedFaceLockedLayers.Reset()
2476   Вызывает VisibleLayerIds.Reset()
2478   Вызывает PipelinedLayerStateRendering.ColorSwapchain.Reset()
2479   Вызывает PipelinedLayerStateRendering.DepthSwapchain.Reset()
2480   Вызывает PipelinedLayerStateRendering.NativeLayerSwapchains.Reset()
2481   Вызывает PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain.Reset()
2486   Вызывает PipelinedLayerStateRHI.ColorSwapchain.Reset()
2487   Вызывает PipelinedLayerStateRHI.DepthSwapchain.Reset()
2488   Вызывает PipelinedLayerStateRHI.NativeLayerSwapchains.Reset()
2489   Вызывает PipelinedLayerStateRHI.EmulatedLayerState.EmulationSwapchain.Reset()
2491   Вызывает PipelinedFrameStateGame.TrackingSpace.Reset()
2492   Вызывает PipelinedFrameStateRendering.TrackingSpace.Reset()
2493   Вызывает PipelinedFrameStateRHI.TrackingSpace.Reset()
2494   Записывает в bTrackingSpaceInvalid значение true
2497   Записывает в PipelinedFrameStateGame.bXrFrameStateUpdated значение false
2498   Записывает в PipelinedFrameStateGame.FrameState значение XrFrameState{ XR_TYPE_FRAME_STATE }
2499   Записывает в PipelinedFrameStateRendering.bXrFrameStateUpdated значение false
2500   Записывает в PipelinedFrameStateRendering.FrameState значение XrFrameState{ XR_TYPE_FRAME_STATE }
2501   Записывает в PipelinedFrameStateRHI.bXrFrameStateUpdated значение false
2502   Записывает в PipelinedFrameStateRHI.FrameState значение XrFrameState{ XR_TYPE_FRAME_STATE }
2505   Вызывает FApp::SetUseVRFocus(false)
2506   Вызывает FApp::SetHasVRFocus(false)
2511   Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
2512   Перебор — for (FDeviceSpace& Device : DeviceSpaces)
2514     Вызывает Device.DestroySpace()
2519   Вызывает XR_ENSURE(xrDestroySession(Session))
2520   Записывает в Session значение XR_NULL_HANDLE
2521   Записывает в CurrentSessionState значение XR_SESSION_STATE_UNKNOWN
2522   Вызывает UE_LOGF(LogHMD, Verbose, "Session state switched to XR_SESSION_STATE_UNKNOWN by DestroySession()")
2523   Записывает в bStereoEnabled значение false
2524   Записывает в bIsReady значение false
2525   Записывает в bIsRunning значение false
2526   Записывает в bIsRendering значение false
2527   Записывает в bIsSynchronized значение false
2528   Записывает в bNeedReBuildOcclusionMesh значение true
```

<a id="sym-719079"></a>

## FOpenXRHMD::AddTrackedDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2531 · function

```
int32 FOpenXRHMD::AddTrackedDevice(XrAction Action,XrPath Path)
```

Возвращает результат AddTrackedDevice с аргументами Action, Path, XR_NULL_PATH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2531–2534

```
2533 Возвращает AddTrackedDevice(Action, Path, XR_NULL_PATH)
```

<a id="sym-719080"></a>

## FOpenXRHMD::AddTrackedDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2535 · function

```
int32 FOpenXRHMD::AddTrackedDevice(XrAction Action,XrPath Path,XrPath SubactionPath)
```

AST · строки 2535–2551

```
2537 Объявляет — FWriteScopeLock DeviceLock(DeviceMutex);
2540 Вызывает ensure(DeviceSpaces.Num() > 0)
2542 Объявляет — int32 DeviceId = DeviceSpaces.Emplace(Action, Path, SubactionPath);
2545 Если (Session)
2547   Вызывает DeviceSpaces[DeviceId].CreateSpace(Session)
2550 Возвращает DeviceId
```

<a id="sym-719081"></a>

## FOpenXRHMD::ResetTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2553 · function

```
void FOpenXRHMD::ResetTrackedDevices()
```

AST · строки 2553–2562

```
2555 Объявляет — FWriteScopeLock DeviceLock(DeviceMutex);
2558 Если (DeviceSpaces.Num() > 0)
2560   Вызывает DeviceSpaces.RemoveAt(HMDDeviceId + 1, DeviceSpaces.Num() - 1)
```

<a id="sym-719082"></a>

## FOpenXRHMD::GetTrackedDevicePath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2564 · function

```
XrPath FOpenXRHMD::GetTrackedDevicePath(const int32 DeviceId)
```

AST · строки 2564–2572

```
2566 Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
2567 Если (DeviceSpaces.IsValidIndex(DeviceId))
2569   Возвращает DeviceSpaces[DeviceId].Path
2571 Возвращает XR_NULL_PATH
```

<a id="sym-719083"></a>

## FOpenXRHMD::GetTrackedDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2574 · function

```
XrSpace FOpenXRHMD::GetTrackedDeviceSpace(const int32 DeviceId)
```

AST · строки 2574–2582

```
2576 Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
2577 Если (DeviceSpaces.IsValidIndex(DeviceId))
2579   Возвращает DeviceSpaces[DeviceId].Space
2581 Возвращает XR_NULL_HANDLE
```

<a id="sym-719084"></a>

## FOpenXRHMD::GetDisplayTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2584 · function

```
XrTime FOpenXRHMD::GetDisplayTime() const
```

AST · строки 2584–2589

```
2586 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
2587 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
2588 Возвращает PipelineState.bXrFrameStateUpdated ? PipelineState.FrameState.predictedDisplayTime : 0
```

<a id="sym-719085"></a>

## FOpenXRHMD::GetTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2591 · function

```
XrSpace FOpenXRHMD::GetTrackingSpace() const
```

AST · строки 2591–2603

```
2593 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
2594 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
2595 Если (PipelineState.TrackingSpace.IsValid())
2597   Возвращает PipelineState.TrackingSpace->Handle
2599 Иначе
2601   Возвращает XR_NULL_HANDLE
```

<a id="sym-719086"></a>

## FOpenXRHMD::AllocateSwapchainTextures_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2605 · function

```
bool FOpenXRHMD::AllocateSwapchainTextures_RenderThread(const FOpenXRSwapchainProperties & InSwapchainProperties,FXRSwapChainPtr & InOutSwapchain,uint8 & OutActualFormat)
```

AST · строки 2605–2660

```
2607 Вызывает check(IsInRenderingThread())
2609 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
2610 Если (!Session)
2612   Возвращает false
2615 Объявляет — const FRHITexture* const SwapchainTexture = InOutSwapchain == nullptr ? nullptr : InOutSwapchain->GetTexture2DArray() ? InOutSwapchain->GetTexture2DArray() : InOutSwapchain->GetTexture2D();
2617 Если (InOutSwapchain == nullptr || SwapchainTexture == nullptr || SwapchainTexture->GetFormat() != InSwapchainProperties.Format || SwapchainTexture->GetSizeX() != InSwapchainProperties.SizeX || SwapchainTexture->GetSizeY() != InSwapchainProperties.SizeY || SwapchainTexture->GetDesc().ArraySize != InSwapchainProperties.ArraySize || SwapchainTexture->GetNumMips() != InSwapchainProperties.NumMips || SwapchainTexture->GetNumSamples() != InSwapchainProperties.NumSamples || SwapchainTexture->GetFlags() != InSwapchainProperties.CreateFlags)
2627   Записывает в InOutSwapchain значение RenderBridge->CreateSwapchain( Session, InSwapchainProperties.Format, OutActualFormat, InSwapchainProperties.SizeX, InSwapchainProperties.SizeY, InSwapchainProperties.ArraySize, InSwapchainProperties.NumMips, InSwapchainProperties.NumSamples, InSwapchainProperties.Dimension, InSwapchainProperties.CreateFlags, InSwapchainProperties.ClearValueBinding, InSwapchainProperties.AuxiliaryCreateFlags)
2641   Если (InOutSwapchain)
2643     Вызывает UE_LOGF(LogHMD, Verbose, "Allocated %.*ls OpenXR Swapchain of Format: %u, SizeX: %u, SizeY: %u, ArraySize: %u, NumMips: %u, NumSamples: %u, Flags: %llu", InSwapchainProperties.DebugName.Len(), InSwapchainProperties.DebugName.GetData(), InSwapchainProperties.Format, InSwapchainProperties.SizeX, InSwapchainProperties.SizeY, InSwapchainProperties.ArraySize, InSwapchainProperties.NumMips, InSwapchainProperties.NumSamples, EnumToUnderlyingType(InSwapchainProperties.CreateFlags))
2654     Вызывает InOutSwapchain->SetDebugLabel(InSwapchainProperties.DebugName)
2655     Возвращает true
2659 Возвращает false
```

<a id="sym-719087"></a>

## FOpenXRHMD::IsInitialized

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2662 · function

```
bool FOpenXRHMD::IsInitialized() const
```

Результат определяет оператор != для левого операнда Instance и правого операнда XR_NULL_HANDLE.

AST · строки 2662–2665

```
2664 Возвращает Instance != XR_NULL_HANDLE
```

<a id="sym-719088"></a>

## FOpenXRHMD::IsRunning

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2667 · function

```
bool FOpenXRHMD::IsRunning() const
```

AST · строки 2667–2670

```
2669 Возвращает bIsRunning
```

<a id="sym-719089"></a>

## FOpenXRHMD::IsFocused

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2672 · function

```
bool FOpenXRHMD::IsFocused() const
```

Результат определяет оператор == для левого операнда CurrentSessionState и правого операнда XR_SESSION_STATE_FOCUSED.

AST · строки 2672–2675

```
2674 Возвращает CurrentSessionState == XR_SESSION_STATE_FOCUSED
```

<a id="sym-719090"></a>

## FOpenXRHMD::SetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2677 · function

```
void FOpenXRHMD::SetEnvironmentBlendMode(XrEnvironmentBlendMode NewBlendMode)
```

AST · строки 2677–2701

```
2679 Если (NewBlendMode == XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM)
2681   Вызывает UE_LOGF(LogHMD, Error, "Environment Blend Mode can't be set to XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM.")
2682   Завершает вызов без значения
2685 Если (!Instance || !System)
2687   Завершает вызов без значения
2690 Объявляет — TArray<XrEnvironmentBlendMode> BlendModes = GetSupportedEnvironmentBlendModes();
2692 Если (BlendModes.Contains(NewBlendMode))
2694   Записывает в SelectedEnvironmentBlendMode значение NewBlendMode
2695   Вызывает UE_LOGF(LogHMD, Log, "Environment Blend Mode set to: %d.", SelectedEnvironmentBlendMode)
2697 Иначе
2699   Вызывает UE_LOGF(LogHMD, Error, "Environment Blend Mode %d is not supported. Environment Blend Mode remains %d.", NewBlendMode, SelectedEnvironmentBlendMode)
```

<a id="sym-719091"></a>

## FOpenXRHMD::StartSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2703 · function

```
bool FOpenXRHMD::StartSession()
```

AST · строки 2703–2723

```
2706 Объявляет — FWriteScopeLock Lock(SessionHandleMutex);
2707 Если (!bIsReady || bIsRunning)
2709   Возвращает false
2712 Вызывает check(InputModule)
2713 Вызывает InputModule->OnBeginSession()
2715 Объявляет — XrSessionBeginInfo Begin = { XR_TYPE_SESSION_BEGIN_INFO, nullptr, SelectedViewConfigurationType };
2716 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
2718   Записывает в Begin.next значение Module->OnBeginSession(Session, Begin.next)
2721 Записывает в bIsRunning значение XR_ENSURE(xrBeginSession(Session, &Begin))
2722 Возвращает bIsRunning
```

<a id="sym-719092"></a>

## FOpenXRHMD::StopSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2725 · function

```
bool FOpenXRHMD::StopSession()
```

AST · строки 2725–2735

```
2727 Объявляет — FWriteScopeLock Lock(SessionHandleMutex);
2728 Если (!bIsRunning)
2730   Возвращает false
2733 Записывает в bIsRunning значение !XR_ENSURE(xrEndSession(Session))
2734 Возвращает !bIsRunning
```

<a id="sym-719093"></a>

## FOpenXRHMD::OnBeginPlay

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2737 · function

```
void FOpenXRHMD::OnBeginPlay(FWorldContext & InWorldContext)
```

AST · строки 2737–2740

```
2739 Записывает в bOpenXRForceStereoLayersEmulationCVarCachedValue значение CVarOpenXRForceStereoLayerEmulation.GetValueOnGameThread()
```

<a id="sym-719094"></a>

## FOpenXRHMD::GetRenderTargetManager

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2742 · function

```
IStereoRenderTargetManager * FOpenXRHMD::GetRenderTargetManager()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2742–2745

```
2744 Возвращает this
```

<a id="sym-719095"></a>

## FOpenXRHMD::AcquireColorTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2747 · function

```
int32 FOpenXRHMD::AcquireColorTexture()
```

AST · строки 2747–2763

```
2749 Вызывает check(IsInGameThread())
2750 Если (Session)
2752   Объявляет — const FXRSwapChainPtr& ColorSwapchain = PipelinedLayerStateRendering.ColorSwapchain;
2753   Если (ColorSwapchain)
2755     Если (bIsAcquireOnAnyThreadSupported)
2757       Вызывает ColorSwapchain->IncrementSwapChainIndex_RHIThread()
2759     Возвращает ColorSwapchain->GetSwapChainIndex_RHIThread()
2762 Возвращает 0
```

<a id="sym-719096"></a>

## FOpenXRHMD::AcquireDepthTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2765 · function

```
int32 FOpenXRHMD::AcquireDepthTexture()
```

AST · строки 2765–2795

```
2767 Вызывает check(IsInGameThread())
2768 Если (Session)
2770   Объявляет — const FXRSwapChainPtr& DepthSwapchain = PipelinedLayerStateRendering.DepthSwapchain;
2771   Объявляет — const FXRSwapChainPtr& MotionVectorSwapchain = PipelinedLayerStateRendering.MotionVectorSwapchain;
2772   Объявляет — const FXRSwapChainPtr& MotionVectorDepthSwapchain = PipelinedLayerStateRendering.MotionVectorDepthSwapchain;
2776   Если (MotionVectorSwapchain && MotionVectorDepthSwapchain)
2778     Если (bIsAcquireOnAnyThreadSupported)
2780       Вызывает MotionVectorSwapchain->IncrementSwapChainIndex_RHIThread()
2781       Вызывает MotionVectorDepthSwapchain->IncrementSwapChainIndex_RHIThread()
2785   Если (DepthSwapchain)
2787     Если (bIsAcquireOnAnyThreadSupported)
2789       Вызывает DepthSwapchain->IncrementSwapChainIndex_RHIThread()
2791     Возвращает DepthSwapchain->GetSwapChainIndex_RHIThread()
2794 Возвращает 0
```

<a id="sym-719097"></a>

## FOpenXRHMD::AllocateRenderTargetTextures

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2797 · function

```
bool FOpenXRHMD::AllocateRenderTargetTextures(FRHICommandListBase & RHICmdList,uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,TArray<FTextureRHIRef> & OutTargetableTextures,TArray<FTextureRHIRef> & OutShaderResourceTextures,uint32 NumSamples)
```

AST · строки 2797–3024

```
2799 Вызывает check(IsInRenderingThread())
2801 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
2802 Если (!Session)
2804   Возвращает false
2809 Объявляет — ETextureCreateFlags UnifiedCreateFlags = Flags | TargetableTextureFlags;
2812 Обновляет UnifiedCreateFlags операцией |= с TexCreate_Dynamic
2815 Обновляет UnifiedCreateFlags операцией |= с TexCreate_ShaderResource
2818 Обновляет UnifiedCreateFlags операцией |= с TexCreate_ResolveTargetable
2822 Обновляет UnifiedCreateFlags операцией |= с TexCreate_RenderTargetable
2825 Объявляет — bool MobileHWsRGB = IsMobileColorsRGB() && IsMobilePlatform(GetConfiguredShaderPlatform());
2826 Если (MobileHWsRGB)
2828   Обновляет UnifiedCreateFlags операцией |= с TexCreate_SRGB
2830 Объявляет — ETextureCreateFlags AuxiliaryCreateFlags = ETextureCreateFlags::None;
2832 Если (FBFoveationImageGenerator && FBFoveationImageGenerator->IsFoveationExtensionEnabled())
2834   Обновляет AuxiliaryCreateFlags операцией |= с TexCreate_Foveation
2838 Объявляет — uint8 PluginFormat = PF_Unknown;
2839 Объявляет — FString PluginFormatExtensionName;
2840 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtensionPlugins)
2842   Объявляет — const uint8 CurrentPluginFormat = Plugin->GetPreferredSwapchainFormat(Format);
2844   Если (CurrentPluginFormat != PF_Unknown && CurrentPluginFormat < PF_MAX)
2846     Если (PluginFormat == PF_Unknown)
2848       Записывает в PluginFormat значение CurrentPluginFormat
2849       Записывает в PluginFormatExtensionName значение Plugin->GetDisplayName()
2851     Иначе
2851       Если (CurrentPluginFormat != PluginFormat)
2853         Вызывает UE_LOG(LogHMD, Warning, TEXT("Extension %s requested swapchain format %s via GetPreferredSwapchainFormat, but we are already using format %s requested by extension %s."), *Plugin->GetDisplayName(), GetPixelFormatString(static_cast<EPixelFormat>(CurrentPluginFormat)), GetPixelFormatString(static_cast<EPixelFormat>(PluginFormat)), *PluginFormatExtensionName)
2861   Иначе
2861     Если (CurrentPluginFormat >= PF_MAX)
2863       Вызывает UE_LOG(LogHMD, Warning, TEXT("Extension %s requested invalid swapchain format %d via GetPreferredSwapchainFormat."), *Plugin->GetDisplayName(), CurrentPluginFormat)
2867 Если (PluginFormat != PF_Unknown)
2869   Записывает в Format значение PluginFormat
2873 Если (Format == PF_A2B10G10R10 && !RenderBridge->Support10BitSwapchain())
2875   Вызывает UE_LOGF(LogHMD, Warning, "Requesting 10 bit swapchain, but not supported: fall back to 8bpc.")
2877   Записывает в Format значение IsStandaloneStereoOnlyDevice() ? PF_R8G8B8A8 : PF_B8G8R8A8
2880 Объявляет — FXRSwapChainPtr& Swapchain = PipelinedLayerStateRendering.ColorSwapchain;
2886 Объявляет — uint8 ActualFormat = Format;
2887 Вызывает ensureMsgf(NumSamples == 1, TEXT("OpenXR supports MSAA swapchains, but engine logic expects the swapchain target to be 1x."))
2889 Объявляет — const FOpenXRSwapchainProperties ColorSwapchainProperties = { TEXT("ColorSwapchain"), Format, bIsMobileMultiViewEnabled ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D, SizeX, SizeY, static_cast<uint32>(bIsMobileMultiViewEnabled ? 2 : 1), NumMips, NumSamples, UnifiedCreateFlags, FClearValueBinding::Transparent, AuxiliaryCreateFlags };
2903 Объявляет — bool bAllocatedColorTextures = AllocateSwapchainTextures_RenderThread(ColorSwapchainProperties, Swapchain, ActualFormat);
2906 Если (!bIsAcquireOnAnyThreadSupported)
2908   Вызывает RHICmdList.EnqueueLambda([this, Swapchain](FRHICommandListBase&) { RenderBridge->RunOnRHISubmissionThread([Swapchain]() { Swapchain->IncrementSwapChainIndex_RHIThread(); }); })
2915   Вызывает RHICmdList.GetAsImmediate().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
2918 Если (FBFoveationImageGenerator && FBFoveationImageGenerator->IsFoveationExtensionEnabled())
2920   Вызывает FBFoveationImageGenerator->UpdateFoveationImages(/* bReallocatedSwapchain */ bAllocatedColorTextures)
2924 Записывает в OutTargetableTextures значение Swapchain->GetSwapChain()
2925 Записывает в OutShaderResourceTextures значение OutTargetableTextures
2926 Записывает в LastRequestedColorSwapchainFormat значение Format
2927 Записывает в LastActualColorSwapchainFormat значение ActualFormat
2929 Если (IsEmulatingStereoLayers() && (SystemProperties.graphicsProperties.maxLayerCount > 1))
2932   Объявляет — const ETextureCreateFlags EmulationCreateFlags = TexCreate_Dynamic | TexCreate_ShaderResource | TexCreate_RenderTargetable;
2933   Объявляет — uint8 UnusedActualFormat = 0;
2935   Объявляет — const FOpenXRSwapchainProperties EmulationSwapchainProperties = { TEXT("EmulationSwapchain"), IStereoRenderTargetManager::GetStereoLayerPixelFormat(), bIsMobileMultiViewEnabled ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D, SizeX, SizeY, static_cast<uint32>(bIsMobileMultiViewEnabled ? 2 : 1), NumMips, NumSamples, EmulationCreateFlags, FClearValueBinding::Transparent };
2948   Вызывает AllocateSwapchainTextures_RenderThread(EmulationSwapchainProperties, PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain, UnusedActualFormat)
2951   Объявляет — FXRSwapChainPtr& EmulationSwapchain = PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain;
2952   Если (!bIsAcquireOnAnyThreadSupported && EmulationSwapchain.IsValid())
2954     Вызывает RHICmdList.EnqueueLambda([this, EmulationSwapchain](FRHICommandListBase&) { RenderBridge->RunOnRHISubmissionThread([EmulationSwapchain] { EmulationSwapchain->IncrementSwapChainIndex_RHIThread(); }); })
2961     Вызывает RHICmdList.GetAsImmediate().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
2966 Объявляет — FIntPoint MotionVectorSwapchainSize = FIntPoint();
2967 Если (GetRecommendedMotionVectorTextureSize(MotionVectorSwapchainSize) && PlatformSupportsOpenXRMotionVectors(GetConfiguredShaderPlatform()))
2969   Объявляет — const ETextureCreateFlags MotionVectorCreateFlags = TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead | TexCreate_Dynamic;
2970   Объявляет — uint8 UnusedActualFormat = 0;
2972   Объявляет — const FOpenXRSwapchainProperties MotionVectorSwapchainProperties = { TEXT("MotionVectorSwapchain"), PF_FloatRGBA, bIsMobileMultiViewEnabled ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D, static_cast<uint32>(MotionVectorSwapchainSize.X), static_cast<uint32>(MotionVectorSwapchainSize.Y), static_cast<uint32>(bIsMobileMultiViewEnabled ? 2 : 1), 1, 1, MotionVectorCreateFlags, FClearValueBinding::Transparent };
2985   Вызывает AllocateSwapchainTextures_RenderThread(MotionVectorSwapchainProperties, PipelinedLayerStateRendering.MotionVectorSwapchain, UnusedActualFormat)
2987   Объявляет — const FOpenXRSwapchainProperties MotionVectorDepthSwapchainProperties = { TEXT("MotionVectorDepthSwapchain"), PF_DepthStencil, bIsMobileMultiViewEnabled ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D, static_cast<uint32>(MotionVectorSwapchainSize.X), static_cast<uint32>(MotionVectorSwapchainSize.Y), static_cast<uint32>(bIsMobileMultiViewEnabled ? 2 : 1), 1, 1, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead | TexCreate_Dynamic, FClearValueBinding::DepthZero, TexCreate_None };
3001   Вызывает AllocateSwapchainTextures_RenderThread(MotionVectorDepthSwapchainProperties, PipelinedLayerStateRendering.MotionVectorDepthSwapchain, UnusedActualFormat)
3004   Объявляет — FXRSwapChainPtr& MotionVectorSwapchain = PipelinedLayerStateRendering.MotionVectorSwapchain;
3005   Объявляет — FXRSwapChainPtr& MotionVectorDepthSwapchain = PipelinedLayerStateRendering.MotionVectorDepthSwapchain;
3006   Если (!bIsAcquireOnAnyThreadSupported && MotionVectorSwapchain.IsValid() && MotionVectorDepthSwapchain.IsValid())
3008     Вызывает RHICmdList.EnqueueLambda([this, MotionVectorSwapchain, MotionVectorDepthSwapchain](FRHICommandListBase&) { RenderBridge->RunOnRHISubmissionThread([MotionVectorSwapchain, MotionVectorDepthSwapchain] { MotionVectorSwapchain->IncrementSwapChainIndex_RHIThread(); MotionVectorDepthSwapchain->IncrementSwapChainIndex_RHIThread(); }); })
3016     Вызывает RHICmdList.GetAsImmediate().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
3021 Вызывает AllocateDepthTextureInternal(SizeX, SizeY, NumSamples, bIsMobileMultiViewEnabled ? 2 : 1)
3023 Возвращает true
```

<a id="sym-719098"></a>

## FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880602

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2909 · function

```
FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880602(FRHICommandListBase&)
```

Лямбда AST · строки 2909–2914

```
2908 Захват лямбды — [this, Swapchain]
2910 Вызывает RenderBridge->RunOnRHISubmissionThread([Swapchain]() { Swapchain->IncrementSwapChainIndex_RHIThread(); })
```

<a id="sym-719099"></a>

## FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880602::__anonb3c264880702

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2911 · function

```
FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880602::__anonb3c264880702()
```

Лямбда AST · строки 2911–2913

```
2910 Захват лямбды — [Swapchain]
2912 Вызывает Swapchain->IncrementSwapChainIndex_RHIThread()
```

<a id="sym-719100"></a>

## FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880802

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2955 · function

```
FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880802(FRHICommandListBase&)
```

Лямбда AST · строки 2955–2960

```
2954 Захват лямбды — [this, EmulationSwapchain]
2956 Вызывает RenderBridge->RunOnRHISubmissionThread([EmulationSwapchain] { EmulationSwapchain->IncrementSwapChainIndex_RHIThread(); })
```

<a id="sym-719101"></a>

## FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880802::__anonb3c264880902

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 2957 · function

```
FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880802::__anonb3c264880902
```

Лямбда AST · строки 2957–2959

```
2956 Захват лямбды — [EmulationSwapchain]
2958 Вызывает EmulationSwapchain->IncrementSwapChainIndex_RHIThread()
```

<a id="sym-719102"></a>

## FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880a02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3009 · function

```
FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880a02(FRHICommandListBase&)
```

Лямбда AST · строки 3009–3015

```
3008 Захват лямбды — [this, MotionVectorSwapchain, MotionVectorDepthSwapchain]
3010 Вызывает RenderBridge->RunOnRHISubmissionThread([MotionVectorSwapchain, MotionVectorDepthSwapchain] { MotionVectorSwapchain->IncrementSwapChainIndex_RHIThread(); MotionVectorDepthSwapchain->IncrementSwapChainIndex_RHIThread(); })
```

<a id="sym-719103"></a>

## FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880a02::__anonb3c264880b02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3011 · function

```
FOpenXRHMD::AllocateRenderTargetTextures::__anonb3c264880a02::__anonb3c264880b02
```

Лямбда AST · строки 3011–3014

```
3010 Захват лямбды — [MotionVectorSwapchain, MotionVectorDepthSwapchain]
3012 Вызывает MotionVectorSwapchain->IncrementSwapChainIndex_RHIThread()
3013 Вызывает MotionVectorDepthSwapchain->IncrementSwapChainIndex_RHIThread()
```

<a id="sym-719104"></a>

## FOpenXRHMD::AllocateDepthTextureInternal

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3026 · function

```
void FOpenXRHMD::AllocateDepthTextureInternal(uint32 SizeX,uint32 SizeY,uint32 NumSamples,uint32 InArraySize)
```

AST · строки 3026–3080

```
3028 Вызывает check(IsInRenderingThread())
3030 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
3031 Если (!Session || !bDepthExtensionSupported)
3033   Завершает вызов без значения
3038 Объявляет — ETextureCreateFlags UnifiedCreateFlags = TexCreate_DepthStencilTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead;
3041 Обновляет UnifiedCreateFlags операцией |= с TexCreate_Dynamic
3044 Обновляет UnifiedCreateFlags операцией |= с TexCreate_DepthStencilResolveTarget
3046 Вызывает ensureMsgf(NumSamples == 1, TEXT("OpenXR supports MSAA swapchains, but engine logic expects the swapchain target to be 1x."))
3047 Объявляет — constexpr uint32 NumSamplesExpected = 1;
3048 Объявляет — constexpr uint32 NumMipsExpected = 1;
3049 Объявляет — uint8 UnusedActualFormat = 0;
3051 Объявляет — const FOpenXRSwapchainProperties DepthSwapchainProperties = { TEXT("DepthSwapchain"), PF_DepthStencil, bIsMobileMultiViewEnabled ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D, SizeX, SizeY, InArraySize, NumMipsExpected, NumSamplesExpected, UnifiedCreateFlags, FClearValueBinding::DepthFar };
3064 Вызывает AllocateSwapchainTextures_RenderThread(DepthSwapchainProperties, PipelinedLayerStateRendering.DepthSwapchain, UnusedActualFormat)
3067 Если (!bIsAcquireOnAnyThreadSupported)
3069   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
3070   Объявляет — FXRSwapChainPtr& DepthSwapchain = PipelinedLayerStateRendering.DepthSwapchain;
3071   Вызывает RHICmdList.EnqueueLambda([this, DepthSwapchain](FRHICommandListImmediate&) { RenderBridge->RunOnRHISubmissionThread([DepthSwapchain]() { DepthSwapchain->IncrementSwapChainIndex_RHIThread(); }); })
3078   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-719105"></a>

## FOpenXRHMD::AllocateDepthTextureInternal::__anonb3c264880c02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3072 · function

```
FOpenXRHMD::AllocateDepthTextureInternal::__anonb3c264880c02(FRHICommandListImmediate&)
```

Лямбда AST · строки 3072–3077

```
3071 Захват лямбды — [this, DepthSwapchain]
3073 Вызывает RenderBridge->RunOnRHISubmissionThread([DepthSwapchain]() { DepthSwapchain->IncrementSwapChainIndex_RHIThread(); })
```

<a id="sym-719106"></a>

## FOpenXRHMD::AllocateDepthTextureInternal::__anonb3c264880c02::__anonb3c264880d02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3074 · function

```
FOpenXRHMD::AllocateDepthTextureInternal::__anonb3c264880c02::__anonb3c264880d02()
```

Лямбда AST · строки 3074–3076

```
3073 Захват лямбды — [DepthSwapchain]
3075 Вызывает DepthSwapchain->IncrementSwapChainIndex_RHIThread()
```

<a id="sym-719107"></a>

## FOpenXRHMD::AllocateDepthTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3083 · function

```
bool FOpenXRHMD::AllocateDepthTexture(uint32 Index,uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,FTextureRHIRef & OutTargetableTexture,FTextureRHIRef & OutShaderResourceTexture,uint32 NumSamples)
```

AST · строки 3083–3126

```
3085 Вызывает check(IsInRenderingThread())
3088 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
3089 Если (!Session || !bDepthExtensionSupported)
3091   Возвращает false
3094 Объявляет — const FXRSwapChainPtr& DepthSwapchain = PipelinedLayerStateRendering.DepthSwapchain;
3095 Если (DepthSwapchain == nullptr)
3097   Возвращает false
3100 Объявляет — const ETextureCreateFlags UnifiedCreateFlags = Flags | TargetableTextureFlags;
3101 Вызывает ensure(EnumHasAllFlags(UnifiedCreateFlags, TexCreate_DepthStencilTargetable))
3102 Объявляет — const FRHITexture* const DepthSwapchainTexture = DepthSwapchain->GetTexture2DArray() ? DepthSwapchain->GetTexture2DArray() : DepthSwapchain->GetTexture2D();
3103 Объявляет — const FRHITextureDesc& DepthSwapchainDesc = DepthSwapchainTexture->GetDesc();
3105 Если (SizeX != DepthSwapchainDesc.Extent.X || SizeY != DepthSwapchainDesc.Extent.Y)
3108   Возвращает false
3114 Вызывает check(EnumHasAllFlags(DepthSwapchainDesc.Flags, UnifiedCreateFlags))
3115 Вызывает check(DepthSwapchainDesc.Format == Format)
3116 Вызывает check(DepthSwapchainDesc.NumMips == FMath::Max(NumMips, 1u))
3117 Вызывает check(DepthSwapchainDesc.NumSamples == NumSamples)
3119 Записывает в LastRequestedDepthSwapchainFormat значение Format
3121 Записывает в OutTargetableTexture значение OutShaderResourceTexture = (FTextureRHIRef&)PipelinedLayerStateRendering.DepthSwapchain->GetTextureRef()
3123 Обновляет PipelinedLayerStateRendering.LayerStateFlags операцией |= с EOpenXRLayerStateFlags::SubmitDepthLayer
3125 Возвращает true
```

<a id="sym-719108"></a>

## FOpenXRHMD::GetRecommendedMotionVectorTextureSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3128 · function

```
bool FOpenXRHMD::GetRecommendedMotionVectorTextureSize(FIntPoint & OutTextureSize)
```

AST · строки 3128–3138

```
3130 Если (RecommendedMotionVectorTextureSize.X == 0 || RecommendedMotionVectorTextureSize.Y == 0)
3132   Записывает в OutTextureSize значение FIntPoint()
3133   Возвращает false
3136 Записывает в OutTextureSize значение RecommendedMotionVectorTextureSize
3137 Возвращает true
```

<a id="sym-719109"></a>

## FOpenXRHMD::GetMotionVectorTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3140 · function

```
bool FOpenXRHMD::GetMotionVectorTexture(uint32 Index,const FIntPoint & Size,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,FTextureRHIRef & OutTexture,uint32 NumSamples)
```

AST · строки 3140–3170

```
3142 Вызывает check(IsInRenderingThread())
3144 Объявляет — const FXRSwapChainPtr& MotionVectorSwapchain = PipelinedLayerStateRendering.MotionVectorSwapchain;
3145 Если (MotionVectorSwapchain == nullptr)
3147   Возвращает false
3150 Объявляет — const FRHITexture* const MotionVectorSwapchainTexture = MotionVectorSwapchain->GetTexture2DArray() ? MotionVectorSwapchain->GetTexture2DArray() : MotionVectorSwapchain->GetTexture2D();
3151 Объявляет — const FRHITextureDesc& MotionVectorSwapchainDesc = MotionVectorSwapchainTexture->GetDesc();
3153 Если (Size != MotionVectorSwapchainDesc.Extent)
3156   Возвращает false
3160 Вызывает check(EnumHasAllFlags(MotionVectorSwapchainDesc.Flags, Flags))
3161 Вызывает check(MotionVectorSwapchainDesc.Format == Format)
3162 Вызывает check(MotionVectorSwapchainDesc.NumMips == FMath::Max(NumMips, 1u))
3163 Вызывает check(MotionVectorSwapchainDesc.NumSamples == NumSamples)
3165 Записывает в OutTexture значение MotionVectorSwapchain->GetTextureRef()
3167 Обновляет PipelinedLayerStateRendering.LayerStateFlags операцией |= с EOpenXRLayerStateFlags::SubmitMotionVectorLayer
3169 Возвращает true
```

<a id="sym-719110"></a>

## FOpenXRHMD::GetMotionVectorDepthTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3172 · function

```
bool FOpenXRHMD::GetMotionVectorDepthTexture(uint32 Index,const FIntPoint & Size,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,FTextureRHIRef & OutTexture,uint32 NumSamples)
```

AST · строки 3172–3203

```
3174 Вызывает check(IsInRenderingThread())
3176 Объявляет — const FXRSwapChainPtr& MotionVectorDepthSwapchain = PipelinedLayerStateRendering.MotionVectorDepthSwapchain;
3177 Если (MotionVectorDepthSwapchain == nullptr)
3179   Возвращает false
3182 Объявляет — const FRHITexture* const MotionVectorDepthSwapchainTexture = MotionVectorDepthSwapchain->GetTexture2DArray() ? MotionVectorDepthSwapchain->GetTexture2DArray() : MotionVectorDepthSwapchain->GetTexture2D();
3183 Объявляет — const FRHITextureDesc& MotionVectorDepthSwapchainDesc = MotionVectorDepthSwapchainTexture->GetDesc();
3185 Если (Size != MotionVectorDepthSwapchainDesc.Extent)
3188   Возвращает false
3192 Вызывает check(EnumHasAllFlags(MotionVectorDepthSwapchainDesc.Flags, Flags))
3193 Вызывает check(MotionVectorDepthSwapchainDesc.Format == Format)
3194 Вызывает check(MotionVectorDepthSwapchainDesc.NumMips == FMath::Max(NumMips, 1u))
3195 Вызывает check(MotionVectorDepthSwapchainDesc.NumSamples == NumSamples)
3197 Записывает в OutTexture значение MotionVectorDepthSwapchain->GetTextureRef()
3200 Обновляет PipelinedLayerStateRendering.LayerStateFlags операцией |= с EOpenXRLayerStateFlags::SubmitMotionVectorLayer
3202 Возвращает true
```

<a id="sym-719111"></a>

## FOpenXRLayer::FPerEyeTextureData::ConfigureSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3205 · function

```
void FOpenXRLayer::FPerEyeTextureData::ConfigureSwapchain(XrSession Session,FOpenXRRenderBridge * RenderBridge,FTextureRHIRef InTexture,bool bInStaticSwapchain)
```

Границы Ctags · строки 3205–3245

```
3207 Объявляет — const bool bNewTexture = Texture != InTexture;
3208 Записывает в Texture значение InTexture
3209 Если (Texture.IsValid())
3211   Если (!Swapchain.IsValid() || Texture->GetSizeXY() != FIntPoint(SwapchainSize.X, SwapchainSize.Y) || bInStaticSwapchain != bStaticSwapchain || Texture->GetDesc().Dimension != SwapchainDimension || (bStaticSwapchain && bNewTexture))
3217     Объявляет — ETextureCreateFlags DynamicFlag = bInStaticSwapchain ? TexCreate_None : TexCreate_Dynamic;
3218     Объявляет — const bool bIsCubemap = Texture->GetDesc().Dimension == ETextureDimension::TextureCube || Texture->GetDesc().Dimension == ETextureDimension::TextureCubeArray;
3219     Обновляет DynamicFlag операцией |= с bIsCubemap ? TexCreate_TargetArraySlicesIndependently : TexCreate_None
3220     Объявляет — uint8 UnusedActualFormat = 0;
3222     Записывает в Swapchain значение RenderBridge->CreateSwapchain( Session, IStereoRenderTargetManager::GetStereoLayerPixelFormat(), UnusedActualFormat, Texture->GetSizeX(), Texture->GetSizeY(), Texture->GetDesc().Dimension == ETextureDimension::Texture3D ? 1 : Texture->GetSizeZ(), Texture->GetNumMips(), Texture->GetNumSamples(), Texture->GetDesc().Dimension, Texture->GetFlags() | DynamicFlag | TexCreate_SRGB | TexCreate_RenderTargetable, Texture->GetClearBinding())
3235     Записывает в SwapchainSize значение FVector2D(Texture->GetSizeXY())
3236     Записывает в SwapchainDimension значение Texture->GetDesc().Dimension
3237     Записывает в bStaticSwapchain значение bInStaticSwapchain
3238     Записывает в bUpdateTexture значение true
3241 Иначе
3243   Вызывает Swapchain.Reset()
```

<a id="sym-719112"></a>

## FOpenXRHMD::IsEmulatingStereoLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3247 · function

```
bool FOpenXRHMD::IsEmulatingStereoLayers()
```

AST · строки 3247–3250

```
3249 Возвращает !bLayerSupportOpenXRCompliant || bOpenXRForceStereoLayersEmulationCVarCachedValue
```

<a id="sym-719113"></a>

## FLayerToUpdateSwapchain::FLayerToUpdateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3258 · function

```
FLayerToUpdateSwapchain::FLayerToUpdateSwapchain(const IStereoLayers::FLayerDesc & InDesc)
```

AST · строки 3258–3263

```
3259 Инициализирует — : Desc(InDesc) , TextureResource(InDesc.TextureObj.IsValid() ? InDesc.TextureObj->GetResource() : nullptr) , LeftTextureResource(InDesc.LeftTextureObj.IsValid() ? InDesc.LeftTextureObj->GetResource() : nullptr)
3262 Пустое тело функции.
```

<a id="sym-719114"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3266 · function

```
void FOpenXRHMD::SetupFrameLayers_GameThread()
```

AST · строки 3266–3428

```
3268 Если (GetStereoLayersDirty())
3270   Вызывает VisibleLayerIds.Reset()
3271   Объявляет — TArray<FLayerToUpdateSwapchain> SwapchainUpdates;
3272   Объявляет — TArray<FDefaultStereoLayers::FStereoLayerToRenderTransfer> LayersToRender;
3275   Вызывает ForEachLayer([&](uint32 LayerId, FLayerDesc& Desc) { if (!(Desc.Flags & LAYER_FLAG_HIDDEN)) { VisibleLayerIds.Add(LayerId); if (Desc.HasValidTexture()) { if (IsEmulatingStereoLayers()) { // Only quad layers are supported by emulation. if (Desc.HasShape<FQuadLayer>()) { LayersToRender.Add(Desc); #if WITH_EDITOR LayersToRender.Last().Name = Desc.Name; #endif } else { UE_LOGF(LogHMD, Warning, "Layer type not supported!"); } } // OpenXR compliant layer support (16 layers). else { if (Desc.HasShape<FQuadLayer>() || (Desc.HasShape<FCylinderLayer>() && bCylinderLayersSupported) || (Desc.HasShape<FEquirectLayer>() && bEquirectLayersSupported) || (Desc.HasShape<FCubemapLayer>() && bCubemapLayersSupported)) { SwapchainUpdates.Emplace(Desc); } else { if (Desc.HasShape<FCylinderLayer>() && !bCylinderLayersSupported) { UE_LOGF(LogHMD, Warning, "Cylinder layers not supported!"); } else if (Desc.HasShape<FEquirectLayer>() && !bEquirectLayersSupported) { UE_LOGF(LogHMD, Warning, "Equirect layers not supported!"); } else if (Desc.HasShape<FCubemapLayer>() && !bCubemapLayersSupported) { UE_LOGF(LogHMD, Warning, "Cubemap layers not supported!"); } } } } } })
3327   Объявляет — const bool bUseLegacyFaceLockedLayersSorting = CVarOpenXRSortFaceLockedLayersAboveOtherLayers.GetValueOnAnyThread();
3330   Объявляет — auto LayerCompare = [bUseLegacyFaceLockedLayersSorting] (const auto& DescA, const auto& DescB) -> bool { if (bUseLegacyFaceLockedLayersSorting && (DescA.PositionType == IStereoLayers::FaceLocked) != (DescB.PositionType == IStereoLayers::FaceLocked)) { return DescB.PositionType == IStereoLayers::FaceLocked; } else if (DescA.Priority != DescB.Priority) { return DescA.Priority < DescB.Priority; } else { return DescA.Id < DescB.Id; } };
3349   Вызывает LayersToRender.Sort(LayerCompare)
3351   Вызывает VisibleLayerIds.Sort([this, LayerCompare](const uint32& A, const uint32& B) { return LayerCompare(*FindLayerDesc(A), *FindLayerDesc(B)); })
3356   Вызывает SwapchainUpdates.Sort([LayerCompare](const FLayerToUpdateSwapchain& A, const FLayerToUpdateSwapchain& B) { return LayerCompare(A.Desc, B.Desc); })
3361   Вызывает ENQUEUE_RENDER_COMMAND(OpenXRHMD_SetupFrameLayers)( [this, SwapchainUpdates = MoveTemp(SwapchainUpdates), LayersToRender = MoveTemp(LayersToRender), XVisibleLayerIds = VisibleLayerIds] (FRHICommandListImmediate& RHICmdList) mutable { TArray<FOpenXRLayer> NativeLayersBackup = MoveTemp(NativeLayers); NativeLayers.Reset(SwapchainUpdates.Num()); for (const FLayerToUpdateSwapchain& Update : SwapchainUpdates) { FOpenXRLayer& Layer = NativeLayers.Emplace_GetRef(Update.Desc); int32 OldLayerIndex = NativeLayersBackup.IndexOfByPredicate( [LayerId = Layer.Desc.Id](const FOpenXRLayer& Layer) { if (Layer.Desc.Id == LayerId) { return true; } return false; }); if (OldLayerIndex != INDEX_NONE) { Layer.RightEye = MoveTemp(NativeLayersBackup[OldLayerIndex].RightEye); Layer.LeftEye = MoveTemp(NativeLayersBackup[OldLayerIndex].LeftEye); NativeLayersBackup.RemoveAtSwap(OldLayerIndex); } ConfigureLayerSwapchains(Update, Layer); } BackgroundCompositedEmulatedLayers.Reset(); EmulatedFaceLockedLayers.Reset(); EmulatedLayers.Reset(); if (UE::OpenXR::bRenderEmulatedLayerDepth) { EmulatedLayers.Append(MoveTemp(LayersToRender)); Algo::Sort(EmulatedLayers); } else { for (FDefaultStereoLayers::FStereoLayerToRenderTransfer& Layer : LayersToRender) { if (Layer.PositionType == ELayerType::FaceLocked) { // If we have at least one native layer, use it to render the // composited image of all the emulated face locked layers. if (PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain.IsValid()) { EmulatedFaceLockedLayers.Emplace(MoveTemp(Layer)); } else { BackgroundCompositedEmulatedLayers.Emplace(MoveTemp(Layer)); } } else // Layer is not face locked { BackgroundCompositedEmulatedLayers.Emplace(MoveTemp(Layer)); } } } })
```

<a id="sym-719115"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264880e02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3276 · function

```
FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264880e02(uint32 LayerId, FLayerDesc& Desc)
```

Лямбда AST · строки 3276–3325

```
3275 Захват лямбды — [&]
3277 Если (!(Desc.Flags & LAYER_FLAG_HIDDEN))
3279   Вызывает VisibleLayerIds.Add(LayerId)
3281   Если (Desc.HasValidTexture())
3283     Если (IsEmulatingStereoLayers())
3286       Если (Desc.HasShape<FQuadLayer>())
3288         Вызывает LayersToRender.Add(Desc)
3289         Ветка препроцессора — #if WITH_EDITOR
3290           Записывает в LayersToRender.Last().Name значение Desc.Name
3293       Иначе
3295         Вызывает UE_LOGF(LogHMD, Warning, "Layer type not supported!")
3298     Иначе
3300       Если (Desc.HasShape<FQuadLayer>() || (Desc.HasShape<FCylinderLayer>() && bCylinderLayersSupported) || (Desc.HasShape<FEquirectLayer>() && bEquirectLayersSupported) || (Desc.HasShape<FCubemapLayer>() && bCubemapLayersSupported))
3305         Вызывает SwapchainUpdates.Emplace(Desc)
3307       Иначе
3309         Если (Desc.HasShape<FCylinderLayer>() && !bCylinderLayersSupported)
3311           Вызывает UE_LOGF(LogHMD, Warning, "Cylinder layers not supported!")
3313         Иначе
3313           Если (Desc.HasShape<FEquirectLayer>() && !bEquirectLayersSupported)
3315             Вызывает UE_LOGF(LogHMD, Warning, "Equirect layers not supported!")
3317           Иначе
3317             Если (Desc.HasShape<FCubemapLayer>() && !bCubemapLayersSupported)
3319               Вызывает UE_LOGF(LogHMD, Warning, "Cubemap layers not supported!")
```

<a id="sym-719116"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264880f02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3333 · function

```
bool FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264880f02(const auto& DescA, const auto& DescB)
```

Лямбда AST · строки 3333–3347

```
3331 Захват лямбды — [bUseLegacyFaceLockedLayersSorting]
3334 Если (bUseLegacyFaceLockedLayersSorting && (DescA.PositionType == IStereoLayers::FaceLocked) != (DescB.PositionType == IStereoLayers::FaceLocked))
3337   Возвращает DescB.PositionType == IStereoLayers::FaceLocked
3339 Иначе
3339   Если (DescA.Priority != DescB.Priority)
3341     Возвращает DescA.Priority < DescB.Priority
3343   Иначе
3345     Возвращает DescA.Id < DescB.Id
```

<a id="sym-719117"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881002

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3352 · function

```
FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881002(const uint32& A, const uint32& B)
```

Лямбда AST · строки 3352–3354

```
3351 Захват лямбды — [this, LayerCompare]
3353 Возвращает LayerCompare(*FindLayerDesc(A), *FindLayerDesc(B))
```

<a id="sym-719118"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881102

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3357 · function

```
FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881102(const FLayerToUpdateSwapchain& A, const FLayerToUpdateSwapchain& B)
```

Лямбда AST · строки 3357–3359

```
3356 Захват лямбды — [LayerCompare]
3358 Возвращает LayerCompare(A.Desc, B.Desc)
```

<a id="sym-719119"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881202

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3367 · function

```
FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3367–3426

```
3362 Захват лямбды — [this, SwapchainUpdates = MoveTemp(SwapchainUpdates), LayersToRender = MoveTemp(LayersToRender), XVisibleLayerIds = VisibleLayerIds]
3368 Объявляет — TArray<FOpenXRLayer> NativeLayersBackup = MoveTemp(NativeLayers);
3369 Вызывает NativeLayers.Reset(SwapchainUpdates.Num())
3371 Перебор — for (const FLayerToUpdateSwapchain& Update : SwapchainUpdates)
3373   Объявляет — FOpenXRLayer& Layer = NativeLayers.Emplace_GetRef(Update.Desc);
3374   Объявляет — int32 OldLayerIndex = NativeLayersBackup.IndexOfByPredicate( [LayerId = Layer.Desc.Id](const FOpenXRLayer& Layer) { if (Layer.Desc.Id == LayerId) { return true; } return false; });
3384   Если (OldLayerIndex != INDEX_NONE)
3386     Записывает в Layer.RightEye значение MoveTemp(NativeLayersBackup[OldLayerIndex].RightEye)
3387     Записывает в Layer.LeftEye значение MoveTemp(NativeLayersBackup[OldLayerIndex].LeftEye)
3388     Вызывает NativeLayersBackup.RemoveAtSwap(OldLayerIndex)
3391   Вызывает ConfigureLayerSwapchains(Update, Layer)
3394 Вызывает BackgroundCompositedEmulatedLayers.Reset()
3395 Вызывает EmulatedFaceLockedLayers.Reset()
3396 Вызывает EmulatedLayers.Reset()
3398 Если (UE::OpenXR::bRenderEmulatedLayerDepth)
3400   Вызывает EmulatedLayers.Append(MoveTemp(LayersToRender))
3401   Вызывает Algo::Sort(EmulatedLayers)
3403 Иначе
3405   Перебор — for (FDefaultStereoLayers::FStereoLayerToRenderTransfer& Layer : LayersToRender)
3407     Если (Layer.PositionType == ELayerType::FaceLocked)
3411       Если (PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain.IsValid())
3413         Вызывает EmulatedFaceLockedLayers.Emplace(MoveTemp(Layer))
3415       Иначе
3417         Вызывает BackgroundCompositedEmulatedLayers.Emplace(MoveTemp(Layer))
3420     Иначе
3422       Вызывает BackgroundCompositedEmulatedLayers.Emplace(MoveTemp(Layer))
```

<a id="sym-719120"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881202::__anonb3c264881302

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3376 · function

```
FOpenXRHMD::SetupFrameLayers_GameThread::__anonb3c264881202::__anonb3c264881302(const FOpenXRLayer& Layer)
```

Лямбда AST · строки 3376–3382

```
3375 Захват лямбды — [LayerId = Layer.Desc.Id]
3377 Если (Layer.Desc.Id == LayerId)
3379   Возвращает true
3381 Возвращает false
```

<a id="sym-719121"></a>

## FOpenXRHMD::MarkTextureForUpdate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3430 · function

```
void FOpenXRHMD::MarkTextureForUpdate(uint32 LayerId)
```

AST · строки 3430–3459

```
3432 Объявляет — const FLayerDesc* Desc = FindLayerDesc(LayerId);
3433 Если (!Desc)
3435   Завершает вызов без значения
3438 Объявляет — FLayerToUpdateSwapchain Update(*Desc);
3439 Вызывает ENQUEUE_RENDER_COMMAND(UpdateLayerTexture)( [ this, Update=MoveTemp(Update) ](FRHICommandList&) { for (FOpenXRLayer& NativeLayer : NativeLayers) { if (NativeLayer.Desc.Id == Update.Desc.Id) { NativeLayer.Desc = Update.Desc; NativeLayer.RightEye.bUpdateTexture = true; NativeLayer.LeftEye.bUpdateTexture = true; ConfigureLayerSwapchains(Update, NativeLayer); break; } } // If we don't find the layer, that's fine. It will be added and updated next frame if needed. })
```

<a id="sym-719122"></a>

## FOpenXRHMD::MarkTextureForUpdate::__anonb3c264881402

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3444 · function

```
FOpenXRHMD::MarkTextureForUpdate::__anonb3c264881402(FRHICommandList&)
```

Лямбда AST · строки 3444–3458

```
3440 Захват лямбды — [ this, Update=MoveTemp(Update) ]
3445 Перебор — for (FOpenXRLayer& NativeLayer : NativeLayers)
3447   Если (NativeLayer.Desc.Id == Update.Desc.Id)
3449     Записывает в NativeLayer.Desc значение Update.Desc
3450     Записывает в NativeLayer.RightEye.bUpdateTexture значение true
3451     Записывает в NativeLayer.LeftEye.bUpdateTexture значение true
3452     Вызывает ConfigureLayerSwapchains(Update, NativeLayer)
3454     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-719123"></a>

## FOpenXRHMD::ConfigureLayerSwapchains

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3461 · function

```
void FOpenXRHMD::ConfigureLayerSwapchains(const FLayerToUpdateSwapchain & Update,FOpenXRLayer & Layer)
```

AST · строки 3461–3481

```
3463 Объявляет — auto GetTexture = [](FTextureResource* Resource, ETextureDimension Dimension) -> FTextureRHIRef { FTextureRHIRef Tex = Resource ? Resource->GetTextureRHI() : nullptr; if (Tex && Tex->GetDesc().Dimension != Dimension) { UE_LOGF(LogHMD, Error, "Texture dimensions do not match"); return nullptr; } return Tex; };
3475 Объявляет — ETextureDimension TargetDimension = Layer.Desc.HasShape<FCubemapLayer>() ? ETextureDimension::TextureCube : ETextureDimension::Texture2D;
3476 Объявляет — FTextureRHIRef Texture = GetTexture(Update.TextureResource, TargetDimension);
3477 Объявляет — FTextureRHIRef LeftTexture = GetTexture(Update.LeftTextureResource, TargetDimension);
3478 Объявляет — bool bStaticSwapchain = !(Layer.Desc.Flags & LAYER_FLAG_TEX_CONTINUOUS_UPDATE);
3479 Вызывает Layer.RightEye.ConfigureSwapchain(Session, RenderBridge, Texture, bStaticSwapchain)
3480 Вызывает Layer.LeftEye.ConfigureSwapchain(Session, RenderBridge, LeftTexture, bStaticSwapchain)
```

<a id="sym-719124"></a>

## FOpenXRHMD::ConfigureLayerSwapchains::__anonb3c264881502

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3465 · function

```
FTextureRHIRef FOpenXRHMD::ConfigureLayerSwapchains::__anonb3c264881502(FTextureResource* Resource, ETextureDimension Dimension)
```

Лямбда AST · строки 3465–3473

```
3464 Захват лямбды — []
3466 Объявляет — FTextureRHIRef Tex = Resource ? Resource->GetTextureRHI() : nullptr;
3467 Если (Tex && Tex->GetDesc().Dimension != Dimension)
3469   Вызывает UE_LOGF(LogHMD, Error, "Texture dimensions do not match")
3470   Возвращает nullptr
3472 Возвращает Tex
```

<a id="sym-719125"></a>

## FOpenXRHMD::SetupFrameLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3483 · function

```
void FOpenXRHMD::SetupFrameLayers_RenderThread(FRDGBuilder & GraphBuilder)
```

AST · строки 3483–3532

```
3485 Вызывает ensure(IsInRenderingThread())
3487 Обновляет PipelinedLayerStateRendering.LayerStateFlags операцией |= с !EmulatedFaceLockedLayers.IsEmpty() ? EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer : EOpenXRLayerStateFlags::None
3489 Если (bIsAcquireOnAnyThreadSupported && PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain)
3491   Вызывает PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain->IncrementSwapChainIndex_RHIThread()
3494 Объявляет — const FTransform InvTrackingToWorld = GetTrackingToWorldTransform().Inverse();
3495 Объявляет — const float WorldToMeters = GetWorldToMetersScale();
3497 Объявляет — const int32 NumHeaders = GetNumHeaders();
3498 Вызывает PipelinedLayerStateRendering.NativeOverlays.Reset(NumHeaders)
3499 Вызывает PipelinedLayerStateRendering.NativeUnderlays.Reset(NumHeaders)
3500 Вызывает PipelinedLayerStateRendering.NativeLayerSwapchains.Reset(NumHeaders)
3501 Вызывает PipelinedLayerStateRendering.CompositionDepthTestLayers.Reset(NumHeaders)
3503 Объявляет — const bool bUseLegacyFaceLockedLayersSorting = CVarOpenXRSortFaceLockedLayersAboveOtherLayers.GetValueOnAnyThread();
3504 Объявляет — const int32 ProjectionLayerPriority = CVarOpenXRProjectionLayerPriority.GetValueOnAnyThread();
3507 Перебор — for (FOpenXRLayer& Layer : NativeLayers)
3509   Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
3511   Объявляет — const bool bIsFaceLocked = Layer.Desc.PositionType == ELayerType::FaceLocked;
3512   Объявляет — XrSpace Space = bIsFaceLocked ? DeviceSpaces[HMDDeviceId].Space : PipelinedFrameStateRendering.TrackingSpace->Handle;
3514   Объявляет — EOpenXRLayerCreationFlags LayerCreationFlags = EOpenXRLayerCreationFlags::None;
3515   Обновляет LayerCreationFlags операцией |= с IsExtensionEnabled(XR_KHR_COMPOSITION_LAYER_EQUIRECT2_EXTENSION_NAME) ? EOpenXRLayerCreationFlags::EquirectLayer2Supported : EOpenXRLayerCreationFlags::None
3516   Обновляет LayerCreationFlags операцией |= с IsExtensionEnabled(XR_FB_COMPOSITION_LAYER_DEPTH_TEST_EXTENSION_NAME) ? EOpenXRLayerCreationFlags::DepthTestSupported : EOpenXRLayerCreationFlags::None
3518   Объявляет — TArray<FXrCompositionLayerUnion> Headers = Layer.CreateOpenXRLayer(InvTrackingToWorld, WorldToMeters, Space, LayerCreationFlags);
3519   Вызывает Layer.ApplyCompositionDepthTestLayer(Headers, LayerCreationFlags, PipelinedLayerStateRendering.CompositionDepthTestLayers)
3521   Если (Layer.Desc.Priority >= ProjectionLayerPriority || (bUseLegacyFaceLockedLayersSorting && bIsFaceLocked))
3523     Вызывает PipelinedLayerStateRendering.NativeOverlays.Append(Headers)
3525   Иначе
3527     Вызывает PipelinedLayerStateRendering.NativeUnderlays.Append(Headers)
3530   Вызывает UpdateLayerSwapchainTexture(Layer, GraphBuilder)
```

<a id="sym-719126"></a>

## FOpenXRHMD::UpdateLayerSwapchainTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3534 · function

```
void FOpenXRHMD::UpdateLayerSwapchainTexture(FOpenXRLayer & Layer,FRDGBuilder & GraphBuilder)
```

AST · строки 3534–3567

```
3536 Объявляет — const bool bNoAlpha = Layer.Desc.Flags & IStereoLayers::LAYER_FLAG_TEX_NO_ALPHA_CHANNEL;
3537 Объявляет — const EXRCopyTextureBlendModifier SrcTextureCopyModifier = bNoAlpha ? EXRCopyTextureBlendModifier::Opaque : EXRCopyTextureBlendModifier::TransparentAlphaPassthrough;
3539 Объявляет — FStaticFeatureLevel FeatureLevel = GMaxRHIFeatureLevel;
3540 Объявляет — FStaticShaderPlatform ShaderPlatform = GetConfiguredShaderPlatform();
3543 Если (Layer.RightEye.Swapchain.IsValid() && Layer.RightEye.Texture.IsValid())
3545   Если (Layer.RightEye.bUpdateTexture && bIsRunning)
3547     Объявляет — FRHITexture* SrcTexture = Layer.RightEye.Texture;
3548     Объявляет — FIntRect DstRect(FIntPoint(0, 0), Layer.RightEye.SwapchainSize.IntPoint());
3549     Объявляет — FRDGTextureRef SrcTextureRDG = RegisterExternalTexture(GraphBuilder, SrcTexture, TEXT("OpenXR_Layer_Texture"));
3550     Вызывает CopySwapchainTexture_RenderThread(GraphBuilder, SrcTextureRDG, FIntRect(), Layer.RightEye.Swapchain, DstRect, false, SrcTextureCopyModifier, FeatureLevel, ShaderPlatform)
3551     Записывает в Layer.RightEye.bUpdateTexture значение !Layer.RightEye.bStaticSwapchain
3553   Вызывает PipelinedLayerStateRendering.NativeLayerSwapchains.Add(Layer.RightEye.Swapchain)
3555 Если (Layer.LeftEye.Swapchain.IsValid() && Layer.LeftEye.Texture.IsValid())
3557   Если (Layer.LeftEye.bUpdateTexture && bIsRunning)
3559     Объявляет — FRHITexture* SrcTexture = Layer.LeftEye.Texture;
3560     Объявляет — FIntRect DstRect(FIntPoint(0, 0), Layer.LeftEye.SwapchainSize.IntPoint());
3561     Объявляет — FRDGTextureRef SrcTextureRDG = RegisterExternalTexture(GraphBuilder, SrcTexture, TEXT("OpenXR_Layer_LeftTexture"));
3562     Вызывает CopySwapchainTexture_RenderThread(GraphBuilder, SrcTextureRDG, FIntRect(), Layer.LeftEye.Swapchain, DstRect, false, SrcTextureCopyModifier, FeatureLevel, ShaderPlatform)
3563     Записывает в Layer.LeftEye.bUpdateTexture значение !Layer.LeftEye.bStaticSwapchain
3565   Вызывает PipelinedLayerStateRendering.NativeLayerSwapchains.Add(Layer.LeftEye.Swapchain)
```

<a id="sym-719127"></a>

## FOpenXRHMD::DrawEmulatedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3569 · function

```
void FOpenXRHMD::DrawEmulatedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

AST · строки 3569–3587

```
3571 Вызывает check(IsInRenderingThread())
3573 Если (!IsEmulatingStereoLayers() || !IStereoRendering::IsStereoEyeView(InView))
3575   Завершает вызов без значения
3578 Если (UE::OpenXR::bRenderEmulatedLayerDepth && PipelinedLayerStateRendering.DepthSwapchain)
3580   Вызывает DrawAllEmulatedLayers_RenderThread(GraphBuilder, InView)
3582 Иначе
3584   Вызывает DrawBackgroundCompositedEmulatedLayers_RenderThread(GraphBuilder, InView)
3585   Вызывает DrawEmulatedFaceLockedLayers_RenderThread(GraphBuilder, InView)
```

<a id="sym-719128"></a>

## RDG_TEXTURE_ACCESS_ARRAY

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3590 · function

```
FEmulatedLayersPass, RDG_TEXTURE_ACCESS_ARRAY(LayerTextures)
```

Границы Ctags · строки 3590–3627

```
3596 Если (!EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer))
3598   Завершает вызов без значения
3601 Объявляет — FXRSwapChainPtr EmulationSwapchain = PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain;
3602 Объявляет — FTextureRHIRef RenderTarget = EmulationSwapchain->GetTextureRef();
3603 Объявляет — FRDGTextureRef RDGRenderTarget = RegisterExternalTexture(GraphBuilder, RenderTarget, TEXT("OpenXR_EmulationSwapchain"));
3605 Объявляет — FDefaultStereoLayers_LayerRenderParams RenderParams;
3606 Объявляет — FEmulatedLayersPass* PassInfo = SetupEmulatedLayersRenderPass(GraphBuilder, InView, EmulatedFaceLockedLayers, RDGRenderTarget, RenderParams);
3608 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("OpenXREmulatedFaceLockedLayerRender"), PassInfo, ERDGPassFlags::Raster, [this, RenderParams](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport( (float)RenderParams.Viewport.Min.X, (float)RenderParams.Viewport.Min.Y, 0.0f, (float)RenderParams.Viewport.Max.X, (float)RenderParams.Viewport.Max.Y, 1.0f); // We need to clear to black + 0 alpha in order to composite opaque + transparent layers correctly DrawClearQuad(RHICmdList, FLinearColor::Transparent); FDefaultStereoLayers::StereoLayerRender(RHICmdList, EmulatedFaceLockedLayers, RenderParams); })
```

<a id="sym-719129"></a>

## RDG_TEXTURE_ACCESS_ARRAY::__anonb3c264881602

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3613 · function

```
RDG_TEXTURE_ACCESS_ARRAY::__anonb3c264881602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3613–3626

```
3612 Захват лямбды — [this, RenderParams]
3614 Вызывает RHICmdList.SetViewport( (float)RenderParams.Viewport.Min.X, (float)RenderParams.Viewport.Min.Y, 0.0f, (float)RenderParams.Viewport.Max.X, (float)RenderParams.Viewport.Max.Y, 1.0f)
3623 Вызывает DrawClearQuad(RHICmdList, FLinearColor::Transparent)
3625 Вызывает FDefaultStereoLayers::StereoLayerRender(RHICmdList, EmulatedFaceLockedLayers, RenderParams)
```

<a id="sym-719130"></a>

## FOpenXRHMD::DrawAllEmulatedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3629 · function

```
void FOpenXRHMD::DrawAllEmulatedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

AST с фрагментами · строки 3629–3676

```
3631 Объявляет — FRDGTextureRef RDGDepthTexture = RegisterExternalTexture( GraphBuilder, PipelinedLayerStateRendering.DepthSwapchain->GetTexture(), TEXT("OpenXR_Depth"));
3636 Объявляет — FTextureRHIRef RenderTarget = InView.Family->RenderTarget->GetRenderTargetTexture();
3637 Объявляет — FRDGTextureRef RDGRenderTarget = RegisterExternalTexture(GraphBuilder, RenderTarget, TEXT("ViewFamilyTexture"));
3639 Объявляет — auto RenderLayer = [this, RDGDepthTexture, RDGRenderTarget, &GraphBuilder, &InView](const FDefaultStereoLayers::FStereoLayerToRender& Layer) { FDefaultStereoLayers_LayerRenderParams RenderParams; FEmulatedLayersPass* PassInfo = SetupEmulatedLayerRenderPass(GraphBuilder, InView, Layer, RDGRenderTarget, RDGDepthTexture, RenderParams); GraphBuilder.AddPass( #if WITH_EDITOR RDG_EVENT_NAME("OpenXREmulatedStereoLayerRender_%s", *Layer.Name), #else RDG_EVENT_NAME("OpenXREmulatedStereoLayerRender"), #endif PassInfo, ERDGPassFlags::Raster, [this, RenderParams, Layer](FRHICommandListImmediate& RHICmdList) { FDefaultStereoLayers::StereoLayerRender(RHICmdList, Layer, RenderParams); }); };
3659 Объявляет — TArray<const FDefaultStereoLayers::FStereoLayerToRender*> NonWorldLocked;
3661 Перебор — for (const FDefaultStereoLayers::FStereoLayerToRender& Layer : EmulatedLayers)
3663   Если (Layer.PositionType != ELayerType::WorldLocked)
3665     Вызывает NonWorldLocked.Add(&Layer)
3666     Переходит к следующей итерации — continue;
3669   Вызывает RenderLayer(Layer)
3672 Перебор — for (const FDefaultStereoLayers::FStereoLayerToRender* Layer : NonWorldLocked)
3674   Вызывает RenderLayer(*Layer)
```

<a id="sym-719131"></a>

## FOpenXRHMD::DrawAllEmulatedLayers_RenderThread::__anonb3c264881702

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3641 · function

```
FOpenXRHMD::DrawAllEmulatedLayers_RenderThread::__anonb3c264881702(const FDefaultStereoLayers::FStereoLayerToRender& Layer)
```

Лямбда AST с фрагментами · строки 3641–3657

```
3640 Захват лямбды — [this, RDGDepthTexture, RDGRenderTarget, &GraphBuilder, &InView]
3642 Объявляет — FDefaultStereoLayers_LayerRenderParams RenderParams;
3643 Объявляет — FEmulatedLayersPass* PassInfo = SetupEmulatedLayerRenderPass(GraphBuilder, InView, Layer, RDGRenderTarget, RDGDepthTexture, RenderParams);
3645 Фрагмент с неоднозначным синтаксисом — GraphBuilder.AddPass(
3646 Ветка препроцессора — #if WITH_EDITOR
3647   Операция — RDG_EVENT_NAME("OpenXREmulatedStereoLayerRender_%s", *Layer.Name), #else RDG_EVENT_NAME("OpenXREmulatedStereoLayerRender"), #endif PassInfo, ERDGPassFlags::Raster, [this, RenderParams, Layer](FRHICommandListImmediate& RHICmdList) { FDefaultStereoLayers::StereoLayerRender(RHICmdList, Layer, RenderParams); }
```

<a id="sym-719132"></a>

## FOpenXRHMD::DrawAllEmulatedLayers_RenderThread::__anonb3c264881702::__anonb3c264881802

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3654 · function

```
FOpenXRHMD::DrawAllEmulatedLayers_RenderThread::__anonb3c264881702::__anonb3c264881802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3654–3656

```
3653 Захват лямбды — [this, RenderParams, Layer]
3655 Вызывает FDefaultStereoLayers::StereoLayerRender(RHICmdList, Layer, RenderParams)
```

<a id="sym-719133"></a>

## FOpenXRHMD::DrawBackgroundCompositedEmulatedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3678 · function

```
void FOpenXRHMD::DrawBackgroundCompositedEmulatedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

AST · строки 3678–3699

```
3680 Объявляет — FTextureRHIRef RenderTarget = InView.Family->RenderTarget->GetRenderTargetTexture();
3681 Объявляет — FRDGTextureRef RDGRenderTarget = RegisterExternalTexture(GraphBuilder, RenderTarget, TEXT("ViewFamilyTexture"));
3683 Объявляет — FDefaultStereoLayers_LayerRenderParams RenderParams;
3684 Объявляет — FEmulatedLayersPass* PassInfo = SetupEmulatedLayersRenderPass(GraphBuilder, InView, BackgroundCompositedEmulatedLayers, RDGRenderTarget, RenderParams);
3687 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("OpenXREmulatedLayerRender"), PassInfo, ERDGPassFlags::Raster, [this, RenderParams](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport((float)RenderParams.Viewport.Min.X, (float)RenderParams.Viewport.Min.Y, 0.0f, (float)RenderParams.Viewport.Max.X, (float)RenderParams.Viewport.Max.Y, 1.0f); if (!EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::BackgroundLayerVisible)) { DrawClearQuad(RHICmdList, FLinearColor::Black); } FDefaultStereoLayers::StereoLayerRender(RHICmdList, BackgroundCompositedEmulatedLayers, RenderParams); })
```

<a id="sym-719134"></a>

## FOpenXRHMD::DrawBackgroundCompositedEmulatedLayers_RenderThread::__anonb3c264881902

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3689 · function

```
FOpenXRHMD::DrawBackgroundCompositedEmulatedLayers_RenderThread::__anonb3c264881902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3689–3698

```
3688 Захват лямбды — [this, RenderParams]
3690 Вызывает RHICmdList.SetViewport((float)RenderParams.Viewport.Min.X, (float)RenderParams.Viewport.Min.Y, 0.0f, (float)RenderParams.Viewport.Max.X, (float)RenderParams.Viewport.Max.Y, 1.0f)
3692 Если (!EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::BackgroundLayerVisible))
3694   Вызывает DrawClearQuad(RHICmdList, FLinearColor::Black)
3697 Вызывает FDefaultStereoLayers::StereoLayerRender(RHICmdList, BackgroundCompositedEmulatedLayers, RenderParams)
```

<a id="sym-719135"></a>

## FOpenXRHMD::SetupEmulatedLayersRenderPass

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3701 · function

```
FEmulatedLayersPass * FOpenXRHMD::SetupEmulatedLayersRenderPass(FRDGBuilder & GraphBuilder,const FSceneView & InView,TArray<FDefaultStereoLayers::FStereoLayerToRender> & Layers,FRDGTextureRef RenderTarget,FDefaultStereoLayers_LayerRenderParams & OutRenderParams)
```

AST · строки 3701–3718

```
3708 Записывает в OutRenderParams значение CalculateEmulatedLayerRenderParams(InView)
3709 Объявляет — FEmulatedLayersPass* Pass = GraphBuilder.AllocParameters<FEmulatedLayersPass>();
3710 Перебор — for (const FDefaultStereoLayers::FStereoLayerToRender& Layer : Layers)
3712   Объявляет — FRDGTextureRef RDGTexture = RegisterExternalTexture(GraphBuilder, Layer.Texture, TEXT("OpenXR_Layer"));
3713   Вызывает Pass->LayerTextures.Add(FRDGTextureAccess(RDGTexture, ERHIAccess::SRVGraphics))
3716 Записывает в Pass->RenderTargets[0] значение FRenderTargetBinding(RenderTarget, ERenderTargetLoadAction::ELoad)
3717 Возвращает Pass
```

<a id="sym-719136"></a>

## FOpenXRHMD::SetupEmulatedLayerRenderPass

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3720 · function

```
class:FEmulatedLayersPass * FOpenXRHMD::SetupEmulatedLayerRenderPass(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FDefaultStereoLayers::FStereoLayerToRender & Layer,FRDGTextureRef RenderTarget,FRDGTextureRef DepthTarget,FDefaultStereoLayers_LayerRenderParams & OutRenderParams)
```

AST · строки 3720–3742

```
3728 Записывает в OutRenderParams значение CalculateEmulatedLayerRenderParams(InView)
3729 Объявляет — FEmulatedLayersPass* Pass = GraphBuilder.AllocParameters<FEmulatedLayersPass>();
3731 Объявляет — FRDGTextureRef RDGTexture = RegisterExternalTexture(GraphBuilder, Layer.Texture, TEXT("OpenXR_Layer"));
3732 Вызывает Pass->LayerTextures.Add(FRDGTextureAccess(RDGTexture, ERHIAccess::SRVGraphics))
3734 Записывает в Pass->RenderTargets.DepthStencil значение FDepthStencilBinding( DepthTarget, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilNop)
3740 Записывает в Pass->RenderTargets[0] значение FRenderTargetBinding(RenderTarget, ERenderTargetLoadAction::ELoad)
3741 Возвращает Pass
```

<a id="sym-719137"></a>

## FOpenXRHMD::CalculateEmulatedLayerRenderParams

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3744 · function

```
FDefaultStereoLayers_LayerRenderParams FOpenXRHMD::CalculateEmulatedLayerRenderParams(const FSceneView & InView)
```

AST · строки 3744–3778

```
3746 Объявляет — FViewMatrices ModifiedViewMatrices = InView.ViewMatrices;
3747 Вызывает ModifiedViewMatrices.HackRemoveTemporalAAProjectionJitter()
3748 Объявляет — const FMatrix& ProjectionMatrix = ModifiedViewMatrices.GetViewToClip();
3749 Объявляет — const FMatrix& ViewProjectionMatrix = ModifiedViewMatrices.GetWorldToClip();
3752 Объявляет — FVector EyeShift;
3753 Объявляет — FQuat EyeOrientation;
3754 Вызывает GetRelativeEyePose(IXRTrackingSystem::HMDDeviceId, InView.StereoViewIndex, EyeOrientation, EyeShift)
3756 Объявляет — FMatrix EyeMatrix = FTranslationMatrix(-EyeShift) * FInverseRotationMatrix(EyeOrientation.Rotator()) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
3762 Объявляет — FQuat HmdOrientation = FQuat::Identity;
3763 Объявляет — FVector HmdLocation = FVector::ZeroVector;
3764 Вызывает GetCurrentPose(IXRTrackingSystem::HMDDeviceId, HmdOrientation, HmdLocation)
3766 Объявляет — FMatrix TrackerMatrix = FTranslationMatrix(-HmdLocation) * FInverseRotationMatrix(HmdOrientation.Rotator()) * EyeMatrix;
3768 Объявляет — FDefaultStereoLayers_LayerRenderParams RenderParams { InView.UnscaledViewRect, // Viewport { ViewProjectionMatrix, // WorldLocked, TrackerMatrix * ProjectionMatrix, // TrackerLocked, EyeMatrix * ProjectionMatrix // FaceLocked } };
3777 Возвращает RenderParams
```

<a id="sym-719138"></a>

## FOpenXRHMD::OnBeginRendering_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3780 · function

```
void FOpenXRHMD::OnBeginRendering_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & ViewFamily)
```

AST · строки 3780–3884

```
3782 Вызывает ensure(IsInRenderingThread())
3783 Если (!RenderBridge)
3786   Завершает вызов без значения
3789 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
3791   Вызывает Module->OnBeginRendering_RenderThread_PreDeviceLocationUpdate(Session, GraphBuilder)
3797 Если (CVarOpenXRLateUpdateDeviceLocationsAfterReflections.GetValueOnRenderThread())
3799   Вызывает UpdateDeviceLocations(false)
3802 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
3804   Вызывает Module->OnBeginRendering_RenderThread(Session, GraphBuilder)
3807 Вызывает SetupFrameLayers_RenderThread(GraphBuilder)
3809 Объявляет — const float WorldToMeters = GetWorldToMetersScale();
3811 Если (PipelinedFrameStateRendering.Views.Num() == ViewFamily.Views.Num())
3813   Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewFamily.Views.Num(); ViewIndex++)
3815     Если (ViewFamily.Views[ViewIndex]->StereoPass == EStereoscopicPass::eSSP_FULL)
3817       Переходит к следующей итерации — continue;
3820     Объявляет — const XrView& View = PipelinedFrameStateRendering.Views[ViewIndex];
3821     Объявляет — FTransform EyePose = ToFTransform(View.pose, WorldToMeters);
3824     Объявляет — FTransform BasePose(ViewFamily.Views[ViewIndex]->BaseHmdOrientation, ViewFamily.Views[ViewIndex]->BaseHmdLocation);
3825     Объявляет — FTransform BasePoseTransform = EyePose * BasePose;
3826     Вызывает BasePoseTransform.NormalizeRotation()
3828     Объявляет — XrCompositionLayerProjectionView& Projection = PipelinedLayerStateRendering.ProjectionLayers[ViewIndex];
3829     Записывает в Projection.pose значение ToXrPose(BasePoseTransform, WorldToMeters)
3830     Записывает в Projection.fov значение View.fov
3832     Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer))
3834       Объявляет — XrCompositionLayerProjectionView& CompositedProjection = PipelinedLayerStateRendering.EmulatedLayerState.CompositedProjectionLayers[ViewIndex];
3835       Записывает в CompositedProjection.pose значение ToXrPose(EyePose, WorldToMeters)
3836       Записывает в CompositedProjection.fov значение View.fov
3841 Если (bHiddenAreaMaskSupported && bNeedReBuildOcclusionMesh)
3843   Вызывает BuildOcclusionMeshes()
3847 Если (bIsRunning && PipelinedFrameStateRendering.bXrFrameStateUpdated)
3852   Вызывает LocateViews(PipelinedFrameStateRendering, false)
3854   Вызывает SCOPED_NAMED_EVENT(EnqueueFrame, FColor::Red)
3856   Объявляет — FXRSwapChainPtr ColorSwapchain = PipelinedLayerStateRendering.ColorSwapchain;
3857   Объявляет — FXRSwapChainPtr DepthSwapchain = PipelinedLayerStateRendering.DepthSwapchain;
3861   Объявляет — FXRSwapChainPtr MotionVectorSwapchain = PipelinedLayerStateRendering.MotionVectorSwapchain;
3862   Объявляет — FXRSwapChainPtr MotionVectorDepthSwapchain = PipelinedLayerStateRendering.MotionVectorDepthSwapchain;
3865   Объявляет — FXRSwapChainPtr EmulationSwapchain = PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain;
3867   Если (bFoveationExtensionSupported && FBFoveationImageGenerator.IsValid())
3869     Вызывает FBFoveationImageGenerator->UpdateFoveationImages()
3870     Вызывает FBFoveationImageGenerator->SetCurrentFrameSwapchainIndex(ColorSwapchain->GetSwapChainIndex_RHIThread())
3873   Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i EnqueueLambda OnBeginRendering_RHIThread", HMDThreadString(), PipelinedFrameStateRendering.WaitCount)
3875   Вызывает GraphBuilder.RHICmdList.EnqueueLambda([this, FrameState = PipelinedFrameStateRendering, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain](FRHICommandListImmediate& InRHICmdList) { IRHICommandContext* Context = &InRHICmdList.GetContext(); RenderBridge->RunOnRHISubmissionThread([this, FrameState = PipelinedFrameStateRendering, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain, Context]() { OnBeginRendering_RHIThread(*Context, FrameState, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain); }); })
```

<a id="sym-719139"></a>

## FOpenXRHMD::OnBeginRendering_RenderThread::__anonb3c264881a02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3876 · function

```
FOpenXRHMD::OnBeginRendering_RenderThread::__anonb3c264881a02(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 3876–3882

```
3875 Захват лямбды — [this, FrameState = PipelinedFrameStateRendering, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain]
3877 Объявляет — IRHICommandContext* Context = &InRHICmdList.GetContext();
3878 Вызывает RenderBridge->RunOnRHISubmissionThread([this, FrameState = PipelinedFrameStateRendering, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain, Context]() { OnBeginRendering_RHIThread(*Context, FrameState, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain); })
```

<a id="sym-719140"></a>

## FOpenXRHMD::OnBeginRendering_RenderThread::__anonb3c264881a02::__anonb3c264881b02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3879 · function

```
FOpenXRHMD::OnBeginRendering_RenderThread::__anonb3c264881a02::__anonb3c264881b02()
```

Лямбда AST · строки 3879–3881

```
3878 Захват лямбды — [this, FrameState = PipelinedFrameStateRendering, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain, Context]
3880 Вызывает OnBeginRendering_RHIThread(*Context, FrameState, ColorSwapchain, DepthSwapchain, MotionVectorSwapchain, MotionVectorDepthSwapchain, EmulationSwapchain)
```

<a id="sym-719141"></a>

## FOpenXRHMD::LocateViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3886 · function

```
void FOpenXRHMD::LocateViews(FPipelinedFrameState & PipelineState,bool ResizeViewsArray)
```

AST · строки 3886–3922

```
3888 Если (!ensure(Session))
3890   Вызывает UE_LOGF(LogHMD, Error, "Attempted to locate views with no session")
3891   Завершает вызов без значения
3894 Вызывает check(PipelineState.bXrFrameStateUpdated)
3895 Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
3897 Объявляет — uint32_t ViewCount = 0;
3898 Объявляет — XrViewLocateInfo ViewInfo;
3899 Записывает в ViewInfo.type значение XR_TYPE_VIEW_LOCATE_INFO
3900 Записывает в ViewInfo.next значение nullptr
3901 Записывает в ViewInfo.viewConfigurationType значение SelectedViewConfigurationType
3902 Записывает в ViewInfo.space значение DeviceSpaces[HMDDeviceId].Space
3903 Записывает в ViewInfo.displayTime значение PipelineState.FrameState.predictedDisplayTime
3904 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
3906   Записывает в ViewInfo.next значение Module->OnLocateViews(Session, ViewInfo.displayTime, ViewInfo.next)
3909 Вызывает XR_ENSURE(xrLocateViews(Session, &ViewInfo, &PipelineState.ViewState, 0, &ViewCount, nullptr))
3910 Если (ResizeViewsArray)
3912   Вызывает PipelineState.Views.SetNum(ViewCount, EAllowShrinking::No)
3914 Иначе
3918   Вызывает ensure(PipelineState.Views.Num() >= (int32)ViewCount)
3921 Вызывает XR_ENSURE(xrLocateViews(Session, &ViewInfo, &PipelineState.ViewState, PipelineState.Views.Num(), &ViewCount, PipelineState.Views.GetData()))
```

<a id="sym-719142"></a>

## FOpenXRHMD::OnLateUpdateApplied_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3924 · function

```
void FOpenXRHMD::OnLateUpdateApplied_RenderThread(FRDGBuilder & GraphBuilder,const FTransform & NewRelativeTransform)
```

AST · строки 3924–3960

```
3926 Вызывает FHeadMountedDisplayBase::OnLateUpdateApplied_RenderThread(GraphBuilder, NewRelativeTransform)
3928 Вызывает ensure(IsInRenderingThread())
3930 Если (PipelinedFrameStateRendering.Views.Num() == PipelinedLayerStateRendering.ProjectionLayers.Num())
3932   Цикл — for (int32 ViewIndex = 0; ViewIndex < PipelinedLayerStateRendering.ProjectionLayers.Num(); ViewIndex++)
3934     Объявляет — const XrView& View = PipelinedFrameStateRendering.Views[ViewIndex];
3935     Объявляет — XrCompositionLayerProjectionView& Projection = PipelinedLayerStateRendering.ProjectionLayers[ViewIndex];
3938     Объявляет — FTransform EyePose = ToFTransform(View.pose, GetWorldToMetersScale());
3939     Объявляет — FTransform NewRelativePoseTransform = EyePose * NewRelativeTransform;
3940     Вызывает NewRelativePoseTransform.NormalizeRotation()
3941     Записывает в Projection.pose значение ToXrPose(NewRelativePoseTransform, GetWorldToMetersScale())
3944     Записывает в Projection.fov значение View.fov
3946     Если (EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer))
3948       Объявляет — XrCompositionLayerProjectionView& CompositedProjection = PipelinedLayerStateRendering.EmulatedLayerState.CompositedProjectionLayers[ViewIndex];
3949       Записывает в CompositedProjection.pose значение ToXrPose(EyePose, GetWorldToMetersScale())
3950       Записывает в CompositedProjection.fov значение View.fov
3955 Вызывает GraphBuilder.RHICmdList.EnqueueLambda([this, ProjectionLayers = PipelinedLayerStateRendering.ProjectionLayers, CompositedProjectionLayers = PipelinedLayerStateRendering.EmulatedLayerState.CompositedProjectionLayers](FRHICommandListImmediate& InRHICmdList) { PipelinedLayerStateRHI.ProjectionLayers = ProjectionLayers; PipelinedLayerStateRHI.EmulatedLayerState.CompositedProjectionLayers = CompositedProjectionLayers; })
```

<a id="sym-719143"></a>

## FOpenXRHMD::OnLateUpdateApplied_RenderThread::__anonb3c264881c02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3956 · function

```
FOpenXRHMD::OnLateUpdateApplied_RenderThread::__anonb3c264881c02(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 3956–3959

```
3955 Захват лямбды — [this, ProjectionLayers = PipelinedLayerStateRendering.ProjectionLayers, CompositedProjectionLayers = PipelinedLayerStateRendering.EmulatedLayerState.CompositedProjectionLayers]
3957 Записывает в PipelinedLayerStateRHI.ProjectionLayers значение ProjectionLayers
3958 Записывает в PipelinedLayerStateRHI.EmulatedLayerState.CompositedProjectionLayers значение CompositedProjectionLayers
```

<a id="sym-719144"></a>

## FOpenXRHMD::OnBeginRendering_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3962 · function

```
void FOpenXRHMD::OnBeginRendering_GameThread(FSceneViewFamily & InViewFamily)
```

AST · строки 3962–4003

```
3967 Записывает в bShouldWait значение true
3969 Вызывает SetupFrameLayers_GameThread()
3971 Если (bIsReady && bIsRunning)
3973   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
3975     Вызывает Module->OnBeginRendering_GameThread(Session, InViewFamily, VisibleLayerIds)
3979 Вызывает ENQUEUE_RENDER_COMMAND(TransferFrameStateToRenderingThread)( [this, GameFrameState = PipelinedFrameStateGame, bBackgroundLayerVisible = IsBackgroundLayerVisible()](FRHICommandListImmediate& RHICmdList) mutable { UE_CLOGF(PipelinedFrameStateRendering.FrameState.predictedDisplayTime >= GameFrameState.FrameState.predictedDisplayTime, LogHMD, VeryVerbose, "Predicted display time went backwards from %lld to %lld", PipelinedFrameStateRendering.FrameState.predictedDisplayTime, GameFrameState.FrameState.predictedDisplayTime); UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i FOpenXRHMD TransferFrameStateToRenderingThread", HMDThreadString(), GameFrameState.WaitCount); PipelinedFrameStateRendering = MoveTemp(GameFrameState); // Snapshot new poses for late update. We either do this here, or in OnBeginRendering_RenderThread(). // If we do it here, we'll have the correct late update poses for reflection rendering, but may end up getting the same
			// poses as we had before late update on some platforms because they don't have new poses available yet. if (!CVarOpenXRLateUpdateDeviceLocationsAfterReflections.GetValueOnRenderThread()) { UpdateDeviceLocations(false); } PipelinedLayerStateRendering.LayerStateFlags = EOpenXRLayerStateFlags::None; // If we are emulating layers, we still need to submit background layer since we composite into it PipelinedLayerStateRendering.LayerStateFlags |= bBackgroundLayerVisible ? EOpenXRLayerStateFlags::BackgroundLayerVisible : EOpenXRLayerStateFlags::None; PipelinedLayerStateRendering.LayerStateFlags |= (bBackgroundLayerVisible || IsEmulatingStereoLayers()) ? EOpenXRLayerStateFlags::SubmitBackgroundLayer : EOpenXRLayerStateFlags::None; })
```

<a id="sym-719145"></a>

## FOpenXRHMD::OnBeginRendering_GameThread::__anonb3c264881d02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 3981 · function

```
FOpenXRHMD::OnBeginRendering_GameThread::__anonb3c264881d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3981–4002

```
3980 Захват лямбды — [this, GameFrameState = PipelinedFrameStateGame, bBackgroundLayerVisible = IsBackgroundLayerVisible()]
3982 Вызывает UE_CLOGF(PipelinedFrameStateRendering.FrameState.predictedDisplayTime >= GameFrameState.FrameState.predictedDisplayTime, LogHMD, VeryVerbose, "Predicted display time went backwards from %lld to %lld", PipelinedFrameStateRendering.FrameState.predictedDisplayTime, GameFrameState.FrameState.predictedDisplayTime)
3985 Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i FOpenXRHMD TransferFrameStateToRenderingThread", HMDThreadString(), GameFrameState.WaitCount)
3986 Записывает в PipelinedFrameStateRendering значение MoveTemp(GameFrameState)
3991 Если (!CVarOpenXRLateUpdateDeviceLocationsAfterReflections.GetValueOnRenderThread())
3993   Вызывает UpdateDeviceLocations(false)
3996 Записывает в PipelinedLayerStateRendering.LayerStateFlags значение EOpenXRLayerStateFlags::None
3999 Обновляет PipelinedLayerStateRendering.LayerStateFlags операцией |= с bBackgroundLayerVisible ? EOpenXRLayerStateFlags::BackgroundLayerVisible : EOpenXRLayerStateFlags::None
4000 Обновляет PipelinedLayerStateRendering.LayerStateFlags операцией |= с (bBackgroundLayerVisible || IsEmulatingStereoLayers()) ? EOpenXRLayerStateFlags::SubmitBackgroundLayer : EOpenXRLayerStateFlags::None
```

<a id="sym-719146"></a>

## FOpenXRHMD::OnBeginSimulation_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4005 · function

```
void FOpenXRHMD::OnBeginSimulation_GameThread()
```

AST · строки 4005–4071

```
4007 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
4009 Если (!bShouldWait || (!RenderBridge && !bIsTrackingOnlySession))
4011   Завершает вызов без значения
4014 Объявляет — FPipelinedFrameStateAccessorReadWrite LockedPipelineState = GetPipelinedFrameStateForThread();
4015 Объявляет — FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
4016 Записывает в PipelineState.bXrFrameStateUpdated значение false
4017 Записывает в PipelineState.FrameState значение { XR_TYPE_FRAME_STATE }
4019 Если (!bIsReady || !bIsRunning)
4021   Завершает вызов без значения
4024 Вызывает ensure(IsInGameThread())
4026 Вызывает SCOPED_NAMED_EVENT(OpenXrWaitFrame, FColor::Red)
4028 Объявляет — XrFrameWaitInfo WaitInfo;
4029 Записывает в WaitInfo.type значение XR_TYPE_FRAME_WAIT_INFO
4030 Записывает в WaitInfo.next значение nullptr
4032 Объявляет — XrFrameState FrameState{XR_TYPE_FRAME_STATE};
4034 Вызывает SCOPED_NAMED_EVENT(PluginsOnWaitFrame, FColor::Red)
4035 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4037   Записывает в FrameState.next значение Module->OnWaitFrame(Session, FrameState.next)
4040 Объявляет — static int WaitCount = 0;
4041 Операция — ++WaitCount
4042 Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i xrWaitFrame Calling...", HMDThreadString(), WaitCount)
4044 Вызывает SCOPED_NAMED_EVENT(xrWaitFrame, FColor::Red)
4045 Вызывает TRACE_BOOKMARK(TEXT("xrWaitFrame: %d"), WaitCount)
4046 Вызывает XR_ENSURE(xrWaitFrame(Session, &WaitInfo, &FrameState))
4048 Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i xrWaitFrame Complete", HMDThreadString(), WaitCount)
4054 Записывает в PipelineState.WaitCount значение WaitCount
4055 Записывает в PipelineState.bXrFrameStateUpdated значение true
4056 Записывает в PipelineState.FrameState значение FrameState
4057 Записывает в PipelineState.WorldToMetersScale значение WorldToMetersScale
4059 Если (bTrackingSpaceInvalid || !ensure(PipelineState.TrackingSpace.IsValid()))
4061   Вызывает SCOPED_NAMED_EVENT(CreateTrackingSpace, FColor::Red)
4063   Объявляет — FTransform BaseTransform(BaseOrientation, BasePosition);
4064   Записывает в PipelineState.TrackingSpace значение MakeShared<FTrackingSpace>(TrackingSpaceType, ToXrPose(BaseTransform, WorldToMetersScale))
4065   Вызывает PipelineState.TrackingSpace->CreateSpace(Session)
4066   Записывает в bTrackingSpaceInvalid значение false
4069 Записывает в bShouldWait значение false
4070 Вызывает LocateViews(PipelineState, true)
```

<a id="sym-719147"></a>

## FOpenXRHMD::ReadNextEvent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4073 · function

```
bool FOpenXRHMD::ReadNextEvent(XrEventDataBuffer * buffer)
```

AST · строки 4073–4089

```
4076 Объявляет — XrEventDataBaseHeader* baseHeader = reinterpret_cast<XrEventDataBaseHeader*>(buffer);
4077 Записывает в *baseHeader значение { XR_TYPE_EVENT_DATA_BUFFER }
4078 Объявляет — XrResult Result = XR_ERROR_VALIDATION_FAILURE;
4079 Вызывает XR_ENSURE(Result = xrPollEvent(Instance, buffer))
4080 Если (Result == XR_SUCCESS)
4082   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4084     Вызывает Module->OnEvent(Session, baseHeader)
4086   Возвращает true
4088 Возвращает false
```

<a id="sym-719148"></a>

## FOpenXRHMD::OnStartGameFrame

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4091 · function

```
bool FOpenXRHMD::OnStartGameFrame(FWorldContext & WorldContext)
```

AST · строки 4091–4278

```
4093 Ветка препроцессора — #if WITH_EDITOR
4096   Если (GIsEditor && GEditor && GEditor->GetPIEWorldContext() != nullptr)
4098     Если (!WorldContext.bIsPrimaryPIEInstance && !bIsTrackingOnlySession)
4100       Возвращает false
4105 Если (!System)
4107   Записывает в System значение IOpenXRHMDModule::Get().GetSystemId()
4108   Если (System)
4110     Вызывает FCoreDelegates::VRHeadsetReconnected.Broadcast()
4112   Иначе
4112     Если (Session == XR_NULL_HANDLE)
4115       Возвращает false
4119 Объявляет — const AWorldSettings* const WorldSettings = WorldContext.World() ? WorldContext.World()->GetWorldSettings() : nullptr;
4120 Если (WorldSettings)
4122   Записывает в WorldToMetersScale значение WorldSettings->WorldToMeters
4125 Вызывает RefreshTrackingToWorldTransform(WorldContext)
4127 Если (bIsTrackingOnlySession)
4129   Если (OnStereoStartup())
4131     Вызывает StartSession()
4136 Объявляет — XrEventDataBuffer event;
4137 Цикл с условием — while (ReadNextEvent(&event))
4139   Выбор ветви — switch (event.type)
4141     Ветка XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED
4143       Объявляет — const XrEventDataSessionStateChanged& SessionState = reinterpret_cast<XrEventDataSessionStateChanged&>(event);
4146       Записывает в CurrentSessionState значение SessionState.state
4148       Вызывает UE_LOGF(LogHMD, Verbose, "Session state switching to %ls", OpenXRSessionStateToString(CurrentSessionState))
4150       Если (SessionState.state == XR_SESSION_STATE_READY)
4152         Если (!GIsEditor)
4154           Вызывает GEngine->SetMaxFPS(0)
4156         Записывает в bIsReady значение true
4157         Вызывает StartSession()
4159       Иначе
4159         Если (SessionState.state == XR_SESSION_STATE_SYNCHRONIZED)
4161           Записывает в bIsSynchronized значение true
4163         Иначе
4163           Если (SessionState.state == XR_SESSION_STATE_IDLE)
4165             Записывает в bIsSynchronized значение false
4167           Иначе
4167             Если (SessionState.state == XR_SESSION_STATE_STOPPING)
4169               Если (!GIsEditor)
4171                 Объявляет — const int32 PausedIdleFPS = CVarOpenXRPausedIdleFPS.GetValueOnAnyThread();
4172                 Вызывает GEngine->SetMaxFPS(PausedIdleFPS)
4174               Записывает в bIsReady значение false
4175               Вызывает StopSession()
4177             Иначе
4177               Если (SessionState.state == XR_SESSION_STATE_EXITING || SessionState.state == XR_SESSION_STATE_LOSS_PENDING)
4180                 Если (!GIsEditor)
4182                   Вызывает GEngine->SetMaxFPS(0)
4185                 Если (SessionState.state == XR_SESSION_STATE_LOSS_PENDING)
4187                   Вызывает FCoreDelegates::VRHeadsetLost.Broadcast()
4188                   Записывает в System значение XR_NULL_SYSTEM_ID
4191                 Вызывает FApp::SetHasVRFocus(false)
4193                 Вызывает DestroySession()
4197                 Объявляет — bool bExitApp = !bIsExitingSessionByxrRequestExitSession;
4198                 Записывает в bIsExitingSessionByxrRequestExitSession значение false
4201                 Записывает в bExitApp значение bExitApp && (CVarOpenXRExitAppOnRuntimeDrivenSessionExit.GetValueOnAnyThread() != 0)
4203                 Если (bExitApp)
4205                   Вызывает RequestExitApp()
4207                 Выходит из ближайшего цикла или switch — break;
4210       Вызывает FApp::SetHasVRFocus(SessionState.state == XR_SESSION_STATE_FOCUSED)
4212       Выходит из ближайшего цикла или switch — break;
4214     Ветка XR_TYPE_EVENT_DATA_INSTANCE_LOSS_PENDING
4216       Вызывает DestroySession()
4219       Вызывает RequestExitApp()
4221       Выходит из ближайшего цикла или switch — break;
4223     Ветка XR_TYPE_EVENT_DATA_REFERENCE_SPACE_CHANGE_PENDING
4225       Объявляет — const XrEventDataReferenceSpaceChangePending& SpaceChange = reinterpret_cast<XrEventDataReferenceSpaceChangePending&>(event);
4227       Вызывает check(SpaceChange.type == XR_TYPE_EVENT_DATA_REFERENCE_SPACE_CHANGE_PENDING)
4229       Если (SpaceChange.referenceSpaceType == XR_REFERENCE_SPACE_TYPE_STAGE)
4231         Вызывает OnPlayAreaChanged()
4234       Вызывает FCoreDelegates::VRHeadsetRecenter.Broadcast()
4235       Выходит из ближайшего цикла или switch — break;
4237     Ветка XR_TYPE_EVENT_DATA_INTERACTION_PROFILE_CHANGED
4239       Вызывает OnInteractionProfileChanged()
4240       Выходит из ближайшего цикла или switch — break;
4242     Ветка XR_TYPE_EVENT_DATA_VISIBILITY_MASK_CHANGED_KHR
4244       Записывает в bHiddenAreaMaskSupported значение ensure(IsExtensionEnabled(XR_KHR_VISIBILITY_MASK_EXTENSION_NAME))
4245       Записывает в bNeedReBuildOcclusionMesh значение true
4246       Выходит из ближайшего цикла или switch — break;
4248     Ветка XR_TYPE_EVENT_DATA_USER_PRESENCE_CHANGED_EXT
4250       Объявляет — const XrEventDataUserPresenceChangedEXT& PresenceChanged = reinterpret_cast<XrEventDataUserPresenceChangedEXT&>(event);
4252       Вызывает check(PresenceChanged.type == XR_TYPE_EVENT_DATA_USER_PRESENCE_CHANGED_EXT)
4254       Если (PresenceChanged.isUserPresent)
4256         Вызывает FCoreDelegates::VRHeadsetPutOnHead.Broadcast()
4258       Иначе
4260         Вызывает FCoreDelegates::VRHeadsetRemovedFromHead.Broadcast()
4262       Выходит из ближайшего цикла или switch — break;
4267 Вызывает GetARCompositionComponent()->StartARGameFrame(WorldContext)
4272 Вызывает OnBeginSimulation_GameThread()
4275 Вызывает UpdateDeviceLocations(true)
4277 Возвращает true
```

<a id="sym-719149"></a>

## FOpenXRHMD::SetColorScaleAndBias

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4280 · function

```
bool FOpenXRHMD::SetColorScaleAndBias(FLinearColor ColorScale,FLinearColor ColorBias)
```

AST · строки 4280–4290

```
4282 Если (!bCompositionLayerColorScaleBiasSupported)
4284   Возвращает false
4287 Записывает в LayerColorScale значение XrColor4f{ ColorScale.R, ColorScale.G, ColorScale.B, ColorScale.A }
4288 Записывает в LayerColorBias значение XrColor4f{ ColorBias.R, ColorBias.G, ColorBias.B, ColorBias.A }
4289 Возвращает true
```

<a id="sym-719150"></a>

## FOpenXRHMD::GetDebugLayerTextures_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4292 · function

```
TArray<FTextureRHIRef,TInlineAllocator<2>> FOpenXRHMD::GetDebugLayerTextures_RenderThread()
```

AST · строки 4292–4305

```
4294 Объявляет — TArray<FTextureRHIRef, TInlineAllocator<2>> DebugLayers;
4295 Перебор — for (const FOpenXRLayer& Layer : NativeLayers)
4297   Если (Layer.Desc.Flags & LAYER_FLAG_DEBUG && Layer.RightEye.Texture.IsValid() && Layer.RightEye.Texture->GetTexture2D() != nullptr)
4301     Вызывает DebugLayers.Add(Layer.RightEye.Texture)
4304 Возвращает DebugLayers
```

<a id="sym-719151"></a>

## FOpenXRHMD::RequestExitApp

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4307 · function

```
void FOpenXRHMD::RequestExitApp()
```

AST с фрагментами · строки 4307–4327

```
4309 Вызывает UE_LOGF(LogHMD, Log, "FOpenXRHMD is requesting app exit.  CurrentSessionState: %ls", OpenXRSessionStateToString(CurrentSessionState))
4311 Ветка препроцессора — #if WITH_EDITOR
4312   Если (GIsEditor)
4314     Объявляет — FSceneViewport* SceneVP = FindSceneViewport();
4315     Если (SceneVP && SceneVP->IsStereoRenderingAllowed())
4317       Объявляет — TSharedPtr<SWindow> Window = SceneVP->FindWindow();
4318       Вызывает Window->RequestDestroyWindow()
4321   Фрагмент с неоднозначным синтаксисом — else
4325 Вызывает FPlatformMisc::RequestExit(false)
```

<a id="sym-719152"></a>

## FOpenXRHMD::OnBeginRendering_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4329 · function

```
void FOpenXRHMD::OnBeginRendering_RHIThread(IRHICommandContext & RHICmdContext,const FPipelinedFrameState & InFrameState,FXRSwapChainPtr ColorSwapchain,FXRSwapChainPtr DepthSwapchain,FXRSwapChainPtr MotionVectorSwapchain,FXRSwapChainPtr MotionVectorDepthSwapchain,FXRSwapChainPtr EmulationSwapchain)
```

AST · строки 4329–4455

```
4332 Вызывает UE_CLOGF(bIsRendering, LogHMD, Verbose, "Discarded previous frame and started rendering a new frame.")
4334 Вызывает SCOPED_NAMED_EVENT(BeginFrame, FColor::Red)
4336 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
4337 Если (!bIsRunning || (!RenderBridge && !bIsTrackingOnlySession))
4339   Завершает вызов без значения
4349 Если ((PipelinedFrameStateRHI.WaitCount == InFrameState.WaitCount) && bUseWaitCountToAvoidExtraXrBeginFrameCalls)
4351   Вызывает UE_LOGF(LogHMD, Verbose, "FOpenXRHMD::OnBeginRendering_RHIThread returning before xrBeginFrame because xrWaitFrame %i is already consumed.  This is expected twice during LoadMap and may also happen during other 'extra' render pumps.", InFrameState.WaitCount)
4352   Завершает вызов без значения
4356 Записывает в PipelinedFrameStateRHI значение InFrameState
4358 Объявляет — void* Next = nullptr;
4359 Объявляет — XrRHIContextEPIC RHIContextEPIC = { (XrStructureType)XR_TYPE_RHI_CONTEXT_EPIC };
4360 Если (RuntimeRequiresRHIContext())
4362   Записывает в RHIContextEPIC.RHIContext значение &RHICmdContext
4363   Записывает в RHIContextEPIC.next значение Next
4364   Записывает в Next значение &RHIContextEPIC
4366 Объявляет — XrFrameBeginInfo BeginInfo;
4367 Записывает в BeginInfo.type значение XR_TYPE_FRAME_BEGIN_INFO
4368 Записывает в BeginInfo.next значение Next
4369 Объявляет — XrTime DisplayTime = PipelinedFrameStateRHI.FrameState.predictedDisplayTime;
4370 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4372   Записывает в BeginInfo.next значение Module->OnBeginFrame_RHIThread(Session, DisplayTime, BeginInfo.next)
4374 Объявляет — static int BeginCount = 0;
4375 Записывает в PipelinedFrameStateRHI.BeginCount значение ++BeginCount
4377 Вызывает TRACE_BOOKMARK(TEXT("xrBeginFrame: %d"), BeginCount)
4378 Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i xrBeginFrame BeginCount: %i", HMDThreadString(), PipelinedFrameStateRHI.WaitCount, PipelinedFrameStateRHI.BeginCount)
4379 Объявляет — XrResult Result = xrBeginFrame(Session, &BeginInfo);
4380 Если (XR_SUCCEEDED(Result))
4385   Записывает в PipelinedLayerStateRHI.ColorSwapchain значение ColorSwapchain
4386   Записывает в PipelinedLayerStateRHI.DepthSwapchain значение DepthSwapchain
4387   Записывает в PipelinedLayerStateRHI.MotionVectorSwapchain значение MotionVectorSwapchain
4388   Записывает в PipelinedLayerStateRHI.MotionVectorDepthSwapchain значение MotionVectorDepthSwapchain
4389   Записывает в PipelinedLayerStateRHI.EmulatedLayerState.EmulationSwapchain значение EmulationSwapchain
4392   Если (!bIsRendering && ColorSwapchain)
4394     Вызывает ColorSwapchain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT)
4395     Если (!bIsAcquireOnAnyThreadSupported)
4397       Вызывает ColorSwapchain->IncrementSwapChainIndex_RHIThread()
4399     Если (DepthSwapchain)
4401       Вызывает DepthSwapchain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT)
4402       Если (!bIsAcquireOnAnyThreadSupported)
4404         Вызывает DepthSwapchain->IncrementSwapChainIndex_RHIThread()
4407     Если (EmulationSwapchain)
4409       Вызывает EmulationSwapchain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT)
4410       Если (!bIsAcquireOnAnyThreadSupported)
4412         Вызывает EmulationSwapchain->IncrementSwapChainIndex_RHIThread()
4415     Если (MotionVectorSwapchain)
4417       Вызывает MotionVectorSwapchain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT)
4418       Если (!bIsAcquireOnAnyThreadSupported)
4420         Вызывает MotionVectorSwapchain->IncrementSwapChainIndex_RHIThread()
4423     Если (MotionVectorDepthSwapchain)
4425       Вызывает checkf(MotionVectorSwapchain, TEXT("Motion vector depth swapchain should not exist without a motion vector swapchain."))
4427       Вызывает MotionVectorDepthSwapchain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT)
4428       Если (!bIsAcquireOnAnyThreadSupported)
4430         Вызывает MotionVectorDepthSwapchain->IncrementSwapChainIndex_RHIThread()
4435   Записывает в bIsRendering значение true
4437   Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i Rendering frame predicted to be displayed at %lld", HMDThreadString(), PipelinedFrameStateRHI.WaitCount, PipelinedFrameStateRHI.FrameState.predictedDisplayTime)
4441   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4443     Вызывает Module->PostBeginFrame_RHIThread(PipelinedFrameStateRHI.FrameState.predictedDisplayTime)
4446 Иначе
4448   Объявляет — static bool bLoggedBeginFrameFailure = false;
4449   Если (!bLoggedBeginFrameFailure)
4451     Вызывает UE_LOGF(LogHMD, Error, "Unexpected error on xrBeginFrame. Error code was %ls.", OpenXRResultToString(Result))
4452     Записывает в bLoggedBeginFrameFailure значение true
```

<a id="sym-719153"></a>

## FOpenXRHMD::OnBackBufferReadyToPresent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4457 · function

```
void FOpenXRHMD::OnBackBufferReadyToPresent(SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

AST · строки 4457–4464

```
4460 Если (Window.GetViewport() && Window.GetViewport()->IsStereoscopic3D())
4462   Вызывает ViewportProvider.SetCustomPresent(RenderBridge)
```

<a id="sym-719154"></a>

## FOpenXRHMD::OnFinishRendering

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4466 · function

```
void FOpenXRHMD::OnFinishRendering(IRHICommandContext * RHICmdContext)
```

AST · строки 4466–4638

```
4468 Вызывает SCOPED_NAMED_EVENT(EndFrame, FColor::Red)
4470 Если (!bIsRendering || !RenderBridge)
4472   Завершает вызов без значения
4475 Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i FOpenXRHMD::OnFinishRendering releasing swapchain images now.", HMDThreadString(), PipelinedFrameStateRHI.WaitCount)
4478 Если (PipelinedLayerStateRHI.ColorSwapchain)
4480   Объявляет — IRHICommandContext* const RHICommandContextIfRequired = RuntimeRequiresRHIContext() ? RHICmdContext : nullptr;
4481   Вызывает PipelinedLayerStateRHI.ColorSwapchain->ReleaseCurrentImage_RHIThread(RHICommandContextIfRequired)
4483   Если (PipelinedLayerStateRHI.DepthSwapchain)
4485     Вызывает PipelinedLayerStateRHI.DepthSwapchain->ReleaseCurrentImage_RHIThread(RHICommandContextIfRequired)
4487   Если (PipelinedLayerStateRHI.MotionVectorSwapchain)
4489     Вызывает PipelinedLayerStateRHI.MotionVectorSwapchain->ReleaseCurrentImage_RHIThread(RHICommandContextIfRequired)
4491   Если (PipelinedLayerStateRHI.MotionVectorDepthSwapchain)
4493     Вызывает PipelinedLayerStateRHI.MotionVectorDepthSwapchain->ReleaseCurrentImage_RHIThread(RHICommandContextIfRequired)
4495   Если (PipelinedLayerStateRHI.EmulatedLayerState.EmulationSwapchain)
4497     Вызывает PipelinedLayerStateRHI.EmulatedLayerState.EmulationSwapchain->ReleaseCurrentImage_RHIThread(RHICommandContextIfRequired)
4501 Объявляет — FReadScopeLock Lock(SessionHandleMutex);
4502 Если (bIsRunning)
4504   Объявляет — TArray<XrCompositionLayerBaseHeader*> Headers;
4508   Перебор — for (FXrCompositionLayerUnion& NativeUnderlay : PipelinedLayerStateRHI.NativeUnderlays)
4510     Вызывает Headers.Add(reinterpret_cast<XrCompositionLayerBaseHeader*>(&NativeUnderlay.Header))
4513   Объявляет — XrCompositionLayerProjection BackgroundLayer = {};
4514   Объявляет — XrCompositionLayerAlphaBlendFB LayerAlphaBlend = { XR_TYPE_COMPOSITION_LAYER_ALPHA_BLEND_FB };
4515   Объявляет — XrCompositionLayerColorScaleBiasKHR ColorScaleBias = { XR_TYPE_COMPOSITION_LAYER_COLOR_SCALE_BIAS_KHR };
4516   Объявляет — XrCompositionLayerDepthTestFB LayerDepthTest = { XR_TYPE_COMPOSITION_LAYER_DEPTH_TEST_FB };
4517   Если (EnumHasAnyFlags(PipelinedLayerStateRHI.LayerStateFlags, EOpenXRLayerStateFlags::SubmitBackgroundLayer))
4519     Записывает в BackgroundLayer.type значение XR_TYPE_COMPOSITION_LAYER_PROJECTION
4520     Записывает в BackgroundLayer.next значение nullptr
4521     Записывает в BackgroundLayer.layerFlags значение bProjectionLayerAlphaEnabled ? XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT : 0
4522     Записывает в BackgroundLayer.space значение PipelinedFrameStateRHI.TrackingSpace->Handle
4523     Записывает в BackgroundLayer.viewCount значение PipelinedLayerStateRHI.ProjectionLayers.Num()
4524     Записывает в BackgroundLayer.views значение PipelinedLayerStateRHI.ProjectionLayers.GetData()
4526     Вызывает Headers.Add(reinterpret_cast<XrCompositionLayerBaseHeader*>(&BackgroundLayer))
4528     Если (CVarOpenXRInvertAlpha.GetValueOnRenderThread())
4531       Если (IsExtensionEnabled(XR_EXT_COMPOSITION_LAYER_INVERTED_ALPHA_EXTENSION_NAME))
4533         Обновляет BackgroundLayer.layerFlags операцией |= с XR_COMPOSITION_LAYER_INVERTED_ALPHA_BIT_EXT
4535       Иначе
4535         Если (IsExtensionEnabled(XR_FB_COMPOSITION_LAYER_ALPHA_BLEND_EXTENSION_NAME))
4537           Записывает в LayerAlphaBlend.next значение const_cast<void*>(BackgroundLayer.next)
4538           Записывает в LayerAlphaBlend.srcFactorColor значение PipelinedLayerStateRHI.BasePassLayerBlendParams.srcFactorColor
4539           Записывает в LayerAlphaBlend.dstFactorColor значение PipelinedLayerStateRHI.BasePassLayerBlendParams.dstFactorColor
4540           Записывает в LayerAlphaBlend.srcFactorAlpha значение PipelinedLayerStateRHI.BasePassLayerBlendParams.srcFactorAlpha
4541           Записывает в LayerAlphaBlend.dstFactorAlpha значение PipelinedLayerStateRHI.BasePassLayerBlendParams.dstFactorAlpha
4543           Записывает в BackgroundLayer.next значение &LayerAlphaBlend
4547     Если (bCompositionLayerColorScaleBiasSupported)
4549       Записывает в ColorScaleBias.next значение const_cast<void*>(BackgroundLayer.next)
4550       Записывает в ColorScaleBias.colorScale значение PipelinedLayerStateRHI.LayerColorScaleAndBias.ColorScale
4551       Записывает в ColorScaleBias.colorBias значение PipelinedLayerStateRHI.LayerColorScaleAndBias.ColorBias
4553       Записывает в BackgroundLayer.next значение &ColorScaleBias
4556     Если (IsExtensionEnabled(XR_FB_COMPOSITION_LAYER_DEPTH_TEST_EXTENSION_NAME) && EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitDepthLayer))
4559       Записывает в LayerDepthTest.next значение const_cast<void*>(BackgroundLayer.next)
4560       Записывает в LayerDepthTest.depthMask значение true
4561       Записывает в LayerDepthTest.compareOp значение XR_COMPARE_OP_LESS_FB
4562       Записывает в BackgroundLayer.next значение &LayerDepthTest
4565     Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4567       Записывает в BackgroundLayer.next значение Module->OnEndProjectionLayer_RHIThread(Session, 0, BackgroundLayer.next, BackgroundLayer.layerFlags)
4571   Объявляет — XrCompositionLayerProjection CompositedLayer = {};
4572   Если (EnumHasAnyFlags(PipelinedLayerStateRHI.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer))
4574     Записывает в CompositedLayer.type значение XR_TYPE_COMPOSITION_LAYER_PROJECTION
4575     Записывает в CompositedLayer.next значение nullptr
4577     Записывает в CompositedLayer.layerFlags значение XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT
4579     Объявляет — FReadScopeLock DeviceLock(DeviceMutex);
4580     Записывает в CompositedLayer.space значение DeviceSpaces[HMDDeviceId].Space
4582     Записывает в CompositedLayer.viewCount значение PipelinedLayerStateRHI.EmulatedLayerState.CompositedProjectionLayers.Num()
4583     Записывает в CompositedLayer.views значение PipelinedLayerStateRHI.EmulatedLayerState.CompositedProjectionLayers.GetData()
4584     Вызывает Headers.Add(reinterpret_cast<XrCompositionLayerBaseHeader*>(&CompositedLayer))
4587   Перебор — for (FXrCompositionLayerUnion& NativeOverlay : PipelinedLayerStateRHI.NativeOverlays)
4589     Вызывает Headers.Add(reinterpret_cast<XrCompositionLayerBaseHeader*>(&NativeOverlay.Header))
4592   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4594     Вызывает Module->UpdateCompositionLayers_RHIThread(Session, Headers)
4597   Объявляет — void* Next = nullptr;
4598   Объявляет — XrRHIContextEPIC RHIContextEPIC = { (XrStructureType)XR_TYPE_RHI_CONTEXT_EPIC };
4599   Если (RuntimeRequiresRHIContext())
4601     Записывает в RHIContextEPIC.RHIContext значение RHICmdContext
4602     Записывает в RHIContextEPIC.next значение Next
4603     Записывает в Next значение &RHIContextEPIC
4606   Объявляет — int32 BlendModeOverride = CVarOpenXREnvironmentBlendMode.GetValueOnRenderThread();
4608   Объявляет — XrFrameEndInfo EndInfo;
4609   Записывает в EndInfo.type значение XR_TYPE_FRAME_END_INFO
4610   Записывает в EndInfo.next значение Next
4611   Записывает в EndInfo.displayTime значение PipelinedFrameStateRHI.FrameState.predictedDisplayTime
4612   Записывает в EndInfo.environmentBlendMode значение BlendModeOverride ? (XrEnvironmentBlendMode)BlendModeOverride : SelectedEnvironmentBlendMode
4614   Записывает в EndInfo.layerCount значение PipelinedFrameStateRHI.FrameState.shouldRender ? Headers.Num() : 0
4615   Записывает в EndInfo.layers значение PipelinedFrameStateRHI.FrameState.shouldRender ? Headers.GetData() : nullptr
4617   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4619     Записывает в EndInfo.next значение Module->OnEndFrame(Session, EndInfo.displayTime, EndInfo.next)
4622   Вызывает UE_LOGF(LogHMD, VeryVerbose, "Presenting frame predicted to be displayed at %lld", PipelinedFrameStateRHI.FrameState.predictedDisplayTime)
4624   Ветка препроцессора — #if PLATFORM_ANDROID
4627     Вызывает FAndroidApplication::GetJavaEnv()
4629   Объявляет — static int EndCount = 0;
4630   Записывает в PipelinedFrameStateRHI.EndCount значение ++EndCount
4632   Вызывает TRACE_BOOKMARK(TEXT("xrEndFrame: %d"), EndCount)
4633   Вызывает UE_LOGF(LogHMD, VeryVerbose, "%ls WF_%i xrEndFrame WaitCount: %i BeginCount: %i EndCount: %i", HMDThreadString(), PipelinedFrameStateRHI.WaitCount, PipelinedFrameStateRHI.WaitCount, PipelinedFrameStateRHI.BeginCount, PipelinedFrameStateRHI.EndCount)
4634   Вызывает XR_ENSURE(xrEndFrame(Session, &EndInfo))
4637 Записывает в bIsRendering значение false
```

<a id="sym-719155"></a>

## FOpenXRHMD::HDRGetMetaDataForStereo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4640 · function

```
bool FOpenXRHMD::HDRGetMetaDataForStereo(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported)
```

AST · строки 4640–4648

```
4642 Если (RenderBridge == nullptr)
4644   Возвращает false
4647 Возвращает RenderBridge->HDRGetMetaDataForStereo(OutDisplayOutputFormat, OutDisplayColorGamut, OutbHDRSupported)
```

<a id="sym-719156"></a>

## FOpenXRHMD::GetPixelDenity

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4650 · function

```
float FOpenXRHMD::GetPixelDenity() const
```

AST · строки 4650–4655

```
4652 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
4653 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
4654 Возвращает PipelineState.PixelDensity
```

<a id="sym-719157"></a>

## FOpenXRHMD::SetPixelDensity

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4657 · function

```
void FOpenXRHMD::SetPixelDensity(const float NewDensity)
```

AST · строки 4657–4669

```
4659 Вызывает check(IsInGameThread())
4660 Записывает в PipelinedFrameStateGame.PixelDensity значение FMath::Min(NewDensity, RuntimePixelDensityMax)
4664 Вызывает ENQUEUE_RENDER_COMMAND(UpdatePixelDensity)( [this, PixelDensity = PipelinedFrameStateGame.PixelDensity](FRHICommandListImmediate&) { PipelinedFrameStateRendering.PixelDensity = PixelDensity; })
```

<a id="sym-719158"></a>

## FOpenXRHMD::SetPixelDensity::__anonb3c264881e02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4666 · function

```
FOpenXRHMD::SetPixelDensity::__anonb3c264881e02(FRHICommandListImmediate&)
```

Лямбда AST · строки 4666–4668

```
4665 Захват лямбды — [this, PixelDensity = PipelinedFrameStateGame.PixelDensity]
4667 Записывает в PipelinedFrameStateRendering.PixelDensity значение PixelDensity
```

<a id="sym-719159"></a>

## FOpenXRHMD::GetIdealRenderTargetSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4671 · function

```
FIntPoint FOpenXRHMD::GetIdealRenderTargetSize() const
```

AST · строки 4671–4691

```
4673 Объявляет — FPipelinedFrameStateAccessorReadOnly LockedPipelineState = GetPipelinedFrameStateForThread();
4674 Объявляет — const FPipelinedFrameState& PipelineState = LockedPipelineState.GetFrameState();
4676 Объявляет — FIntPoint Size(EForceInit::ForceInitToZero);
4677 Цикл — for (int32 ViewIndex = 0; ViewIndex < PipelineState.ViewConfigs.Num(); ViewIndex++)
4679   Объявляет — const XrViewConfigurationView& Config = PipelineState.ViewConfigs[ViewIndex];
4682   Записывает в Size.X значение bIsMobileMultiViewEnabled && ViewIndex < 2 ? FMath::Max(Size.X, (int)Config.recommendedImageRectWidth) : Size.X + (int)Config.recommendedImageRectWidth
4684   Записывает в Size.Y значение FMath::Max(Size.Y, (int)Config.recommendedImageRectHeight)
4687   Вызывает QuantizeSceneBufferSize(Size, Size)
4690 Возвращает Size
```

<a id="sym-719160"></a>

## FOpenXRHMD::GetFullFlatEyeRect_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4693 · function

```
FIntRect FOpenXRHMD::GetFullFlatEyeRect_RenderThread(const FRHITextureDesc & EyeTexture) const
```

AST · строки 4693–4705

```
4695 Объявляет — FVector2D SrcNormRectMin(0.05f, 0.2f);
4697 Объявляет — FVector2D SrcNormRectMax(bIsMobileMultiViewEnabled ? 0.95f : 0.45f, 0.8f);
4698 Если (!bIsMobileMultiViewEnabled && GetDesiredNumberOfViews(bStereoEnabled) > 2)
4700   Обновляет SrcNormRectMin.X операцией /= с 2
4701   Обновляет SrcNormRectMax.X операцией /= с 2
4704 Возвращает FIntRect(EyeTexture.GetSize().X * SrcNormRectMin.X, EyeTexture.GetSize().Y * SrcNormRectMin.Y, EyeTexture.GetSize().X * SrcNormRectMax.X, EyeTexture.GetSize().Y * SrcNormRectMax.Y)
```

<a id="sym-719161"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4707 · function

```
void FOpenXRHMD::CopySwapchainTexture_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef SrcTexture,FIntRect SrcRect,const FXRSwapChainPtr & DstSwapChain,FIntRect DstRect,bool bClearBlack,EXRCopyTextureBlendModifier SrcTextureCopyModifier,FStaticFeatureLevel FeatureLevel,FStaticShaderPlatform ShaderPlatform) const
```

AST · строки 4707–4755

```
4710 Объявляет — const bool bAcquireOnRender = bIsAcquireOnAnyThreadSupported;
4711 Если (bAcquireOnRender)
4713   Вызывает DstSwapChain->IncrementSwapChainIndex_RHIThread()
4716 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("OpenXRHMD_AcquireLayerSwapchain"), [this, bAcquireOnRender, DstSwapChain](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([this, bAcquireOnRender, DstSwapChain](FRHICommandListImmediate& InRHICmdList) { RenderBridge->RunOnRHISubmissionThread([bAcquireOnRender, DstSwapChain]() { if (!bAcquireOnRender) { DstSwapChain->IncrementSwapChainIndex_RHIThread(); } DstSwapChain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT); }); }); })
4732 Объявляет — FRHITexture* const DstTexture = DstSwapChain->GetTexture();
4733 Объявляет — FRDGTextureRef DstTextureRDG = RegisterExternalTexture(GraphBuilder, DstTexture, TEXT("OpenXR_Layer_Swapchain"));
4735 Объявляет — FXRCopyTextureOptions Options(FeatureLevel, ShaderPlatform);
4736 Записывает в Options.bClearBlack значение bClearBlack
4737 Записывает в Options.BlendMod значение SrcTextureCopyModifier
4738 Записывает в Options.LoadAction значение ERenderTargetLoadAction::EClear
4739 Записывает в Options.bOutputMipChain значение true
4741 Вызывает AddXRCopyTexturePass(GraphBuilder, RDG_EVENT_NAME("OpenXRHMD_UpdateLayerSwapchain"), SrcTexture, SrcRect, DstTextureRDG, DstRect, Options)
4744 Объявляет — bool bCapturableRequiresRHIContext = RuntimeRequiresRHIContext();
4745 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("OpenXRHMD_ReleaseLayerSwapchain"), [this, DstSwapChain, bCapturableRequiresRHIContext](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([this, DstSwapChain, bCapturableRequiresRHIContext](FRHICommandListImmediate& InRHICmdList) { RenderBridge->RunOnRHISubmissionThread([DstSwapChain, bCapturableRequiresRHIContext, &InRHICmdList]() { DstSwapChain->ReleaseCurrentImage_RHIThread(bCapturableRequiresRHIContext ? &InRHICmdList.GetContext() : nullptr); }); }); })
```

<a id="sym-719162"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264881f02

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4717 · function

```
FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264881f02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4717–4729

```
4716 Захват лямбды — [this, bAcquireOnRender, DstSwapChain]
4718 Вызывает RHICmdList.EnqueueLambda([this, bAcquireOnRender, DstSwapChain](FRHICommandListImmediate& InRHICmdList) { RenderBridge->RunOnRHISubmissionThread([bAcquireOnRender, DstSwapChain]() { if (!bAcquireOnRender) { DstSwapChain->IncrementSwapChainIndex_RHIThread(); } DstSwapChain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT); }); })
```

<a id="sym-719163"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264881f02::__anonb3c264882002

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4719 · function

```
FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264881f02::__anonb3c264882002(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 4719–4728

```
4718 Захват лямбды — [this, bAcquireOnRender, DstSwapChain]
4720 Вызывает RenderBridge->RunOnRHISubmissionThread([bAcquireOnRender, DstSwapChain]() { if (!bAcquireOnRender) { DstSwapChain->IncrementSwapChainIndex_RHIThread(); } DstSwapChain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT); })
```

<a id="sym-719164"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264881f02::__anonb3c264882002::__anonb3c264882102

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4721 · function

```
FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264881f02::__anonb3c264882002::__anonb3c264882102()
```

Лямбда AST · строки 4721–4727

```
4720 Захват лямбды — [bAcquireOnRender, DstSwapChain]
4722 Если (!bAcquireOnRender)
4724   Вызывает DstSwapChain->IncrementSwapChainIndex_RHIThread()
4726 Вызывает DstSwapChain->WaitCurrentImage_RHIThread(OPENXR_SWAPCHAIN_WAIT_TIMEOUT)
```

<a id="sym-719165"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264882202

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4746 · function

```
FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264882202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4746–4754

```
4745 Захват лямбды — [this, DstSwapChain, bCapturableRequiresRHIContext]
4747 Вызывает RHICmdList.EnqueueLambda([this, DstSwapChain, bCapturableRequiresRHIContext](FRHICommandListImmediate& InRHICmdList) { RenderBridge->RunOnRHISubmissionThread([DstSwapChain, bCapturableRequiresRHIContext, &InRHICmdList]() { DstSwapChain->ReleaseCurrentImage_RHIThread(bCapturableRequiresRHIContext ? &InRHICmdList.GetContext() : nullptr); }); })
```

<a id="sym-719166"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264882202::__anonb3c264882302

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4748 · function

```
FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264882202::__anonb3c264882302(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 4748–4753

```
4747 Захват лямбды — [this, DstSwapChain, bCapturableRequiresRHIContext]
4749 Вызывает RenderBridge->RunOnRHISubmissionThread([DstSwapChain, bCapturableRequiresRHIContext, &InRHICmdList]() { DstSwapChain->ReleaseCurrentImage_RHIThread(bCapturableRequiresRHIContext ? &InRHICmdList.GetContext() : nullptr); })
```

<a id="sym-719167"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264882202::__anonb3c264882302::__anonb3c264882402

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4750 · function

```
FOpenXRHMD::CopySwapchainTexture_RenderThread::__anonb3c264882202::__anonb3c264882302::__anonb3c264882402()
```

Лямбда AST · строки 4750–4752

```
4749 Захват лямбды — [DstSwapChain, bCapturableRequiresRHIContext, &InRHICmdList]
4751 Вызывает DstSwapChain->ReleaseCurrentImage_RHIThread(bCapturableRequiresRHIContext ? &InRHICmdList.GetContext() : nullptr)
```

<a id="sym-719168"></a>

## FOpenXRHMD::RenderTexture_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4757 · function

```
void FOpenXRHMD::RenderTexture_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FVector2f WindowSize) const
```

AST · строки 4757–4772

```
4759 Если (SpectatorScreenController)
4761   Объявляет — const bool bShouldPassLayersTexture = EnumHasAnyFlags(PipelinedLayerStateRendering.LayerStateFlags, EOpenXRLayerStateFlags::SubmitEmulatedFaceLockedLayer) && !CVarOpenXRDoNotCopyEmulatedLayersToSpectatorScreen.GetValueOnRenderThread();
4765   Объявляет — const FRDGTextureRef LayersTexture = bShouldPassLayersTexture ? RegisterExternalTexture(GraphBuilder, PipelinedLayerStateRendering.EmulatedLayerState.EmulationSwapchain->GetTextureRef(), TEXT("OpenXRLayersTexture")) : nullptr;
4770   Вызывает SpectatorScreenController->RenderSpectatorScreen_RenderThread(GraphBuilder, BackBuffer, SrcTexture, LayersTexture, WindowSize)
```

<a id="sym-719169"></a>

## FOpenXRHMD::HasHiddenAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4774 · function

```
bool FOpenXRHMD::HasHiddenAreaMesh() const
```

AST · строки 4774–4777

```
4776 Возвращает HiddenAreaMeshes.Num() > 0
```

<a id="sym-719170"></a>

## FOpenXRHMD::HasVisibleAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4779 · function

```
bool FOpenXRHMD::HasVisibleAreaMesh() const
```

AST · строки 4779–4782

```
4781 Возвращает VisibleAreaMeshes.Num() > 0
```

<a id="sym-719171"></a>

## FOpenXRHMD::DrawHiddenAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4784 · function

```
void FOpenXRHMD::DrawHiddenAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex,int32 InstanceCount) const
```

AST · строки 4784–4798

```
4786 Вызывает check(ViewIndex != INDEX_NONE)
4788 Если (ViewIndex < HiddenAreaMeshes.Num())
4790   Объявляет — const FHMDViewMesh& Mesh = HiddenAreaMeshes[ViewIndex];
4792   Если (Mesh.IsValid())
4794     Вызывает RHICmdList.SetStreamSource(0, Mesh.VertexBufferRHI, 0)
4795     Вызывает RHICmdList.DrawIndexedPrimitive(Mesh.IndexBufferRHI, 0, 0, Mesh.NumVertices, 0, Mesh.NumTriangles, InstanceCount)
```

<a id="sym-719172"></a>

## FOpenXRHMD::DrawVisibleAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4800 · function

```
void FOpenXRHMD::DrawVisibleAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex,int32 InstanceCount) const
```

AST · строки 4800–4817

```
4802 Вызывает check(ViewIndex != INDEX_NONE)
4803 Вызывает check(ViewIndex < VisibleAreaMeshes.Num())
4805 Если (ViewIndex < VisibleAreaMeshes.Num() && VisibleAreaMeshes[ViewIndex].IsValid())
4807   Объявляет — const FHMDViewMesh& Mesh = VisibleAreaMeshes[ViewIndex];
4809   Вызывает RHICmdList.SetStreamSource(0, Mesh.VertexBufferRHI, 0)
4810   Вызывает RHICmdList.DrawIndexedPrimitive(Mesh.IndexBufferRHI, 0, 0, Mesh.NumVertices, 0, Mesh.NumTriangles, InstanceCount)
4812 Иначе
4815   Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
```

<a id="sym-719173"></a>

## FOpenXRHMD::DrawHiddenAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4819 · function

```
void FOpenXRHMD::DrawHiddenAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex) const
```

Передаёт управление DrawHiddenAreaMesh с аргументами RHICmdList, ViewIndex, 1. Сам вызов записан как отдельная инструкция.

AST · строки 4819–4822

```
4821 Вызывает DrawHiddenAreaMesh(RHICmdList, ViewIndex, 1)
```

<a id="sym-719174"></a>

## FOpenXRHMD::DrawVisibleAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4824 · function

```
void FOpenXRHMD::DrawVisibleAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex) const
```

Передаёт управление DrawVisibleAreaMesh с аргументами RHICmdList, ViewIndex, 1. Сам вызов записан как отдельная инструкция.

AST · строки 4824–4827

```
4826 Вызывает DrawVisibleAreaMesh(RHICmdList, ViewIndex, 1)
```

<a id="sym-719175"></a>

## FOpenXRHMD::CreateLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4829 · function

```
uint32 FOpenXRHMD::CreateLayer(const FLayerDesc & InLayerDesc)
```

AST · строки 4829–4839

```
4831 Объявляет — const uint32_t LayerId = FSimpleLayerManager::CreateLayer(InLayerDesc);
4833 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4835   Вызывает Module->OnCreateLayer(LayerId)
4838 Возвращает LayerId
```

<a id="sym-719176"></a>

## FOpenXRHMD::DestroyLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4841 · function

```
void FOpenXRHMD::DestroyLayer(uint32 LayerId)
```

AST · строки 4841–4849

```
4843 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4845   Вызывает Module->OnDestroyLayer(LayerId)
4848 Вызывает FSimpleLayerManager::DestroyLayer(LayerId)
```

<a id="sym-719177"></a>

## FOpenXRHMD::SetLayerDesc

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4851 · function

```
void FOpenXRHMD::SetLayerDesc(uint32 LayerId,const FLayerDesc & InLayerDesc)
```

AST · строки 4851–4859

```
4853 Вызывает FSimpleLayerManager::SetLayerDesc(LayerId, InLayerDesc)
4855 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
4857   Вызывает Module->OnSetLayerDesc(LayerId)
```

<a id="sym-719178"></a>

## FOpenXRHMD::GetColorSwapchain_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4861 · function

```
FOpenXRSwapchain * FOpenXRHMD::GetColorSwapchain_RenderThread()
```

AST · строки 4861–4869

```
4863 Если (PipelinedLayerStateRendering.ColorSwapchain != nullptr)
4865   Возвращает static_cast<FOpenXRSwapchain*>(PipelinedLayerStateRendering.ColorSwapchain.Get())
4868 Возвращает nullptr
```

<a id="sym-719179"></a>

## FOpenXRHMD::FDeviceSpace::FDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4875 · function

```
FOpenXRHMD::FDeviceSpace::FDeviceSpace(XrAction InAction,XrPath InPath)
```

Границы Ctags · строки 4875–4881

```
4880 Пустое тело функции.
```

<a id="sym-719180"></a>

## FOpenXRHMD::FDeviceSpace::FDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4883 · function

```
FOpenXRHMD::FDeviceSpace::FDeviceSpace(XrAction InAction,XrPath InPath,XrPath InSubactionPath)
```

Границы Ctags · строки 4883–4889

```
4888 Пустое тело функции.
```

<a id="sym-719181"></a>

## FOpenXRHMD::FDeviceSpace::~FDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4891 · function

```
FOpenXRHMD::FDeviceSpace::~FDeviceSpace()
```

Передаёт управление DestroySpace без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4891–4894

```
4893 Вызывает DestroySpace()
```

<a id="sym-719182"></a>

## FOpenXRHMD::FDeviceSpace::CreateSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4896 · function

```
bool FOpenXRHMD::FDeviceSpace::CreateSpace(XrSession InSession)
```

Границы Ctags · строки 4896–4910

```
4898 Если (Action == XR_NULL_HANDLE || Space != XR_NULL_HANDLE)
4900   Возвращает false
4903 Объявляет — XrActionSpaceCreateInfo ActionSpaceInfo;
4904 Записывает в ActionSpaceInfo.type значение XR_TYPE_ACTION_SPACE_CREATE_INFO
4905 Записывает в ActionSpaceInfo.next значение nullptr
4906 Записывает в ActionSpaceInfo.subactionPath значение SubactionPath
4907 Записывает в ActionSpaceInfo.poseInActionSpace значение ToXrPose(FTransform::Identity)
4908 Записывает в ActionSpaceInfo.action значение Action
4909 Возвращает XR_ENSURE(xrCreateActionSpace(InSession, &ActionSpaceInfo, &Space))
```

<a id="sym-719183"></a>

## FOpenXRHMD::FDeviceSpace::DestroySpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4912 · function

```
void FOpenXRHMD::FDeviceSpace::DestroySpace()
```

Границы Ctags · строки 4912–4919

```
4914 Если (Space)
4916   Вызывает XR_ENSURE(xrDestroySpace(Space))
4918 Записывает в Space значение XR_NULL_HANDLE
```

<a id="sym-719184"></a>

## FOpenXRHMD::FTrackingSpace::FTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4925 · function

```
FOpenXRHMD::FTrackingSpace::FTrackingSpace(XrReferenceSpaceType InType)
```

Границы Ctags · строки 4925–4928

```
4927 Пустое тело функции.
```

<a id="sym-719185"></a>

## FOpenXRHMD::FTrackingSpace::FTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4930 · function

```
FOpenXRHMD::FTrackingSpace::FTrackingSpace(XrReferenceSpaceType InType,XrPosef InBasePose)
```

Границы Ctags · строки 4930–4935

```
4934 Пустое тело функции.
```

<a id="sym-719186"></a>

## FOpenXRHMD::FTrackingSpace::~FTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4937 · function

```
FOpenXRHMD::FTrackingSpace::~FTrackingSpace()
```

Передаёт управление DestroySpace без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4937–4940

```
4939 Вызывает DestroySpace()
```

<a id="sym-719187"></a>

## FOpenXRHMD::FTrackingSpace::CreateSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4942 · function

```
bool FOpenXRHMD::FTrackingSpace::CreateSpace(XrSession InSession)
```

Границы Ctags · строки 4942–4952

```
4944 Вызывает DestroySpace()
4946 Объявляет — XrReferenceSpaceCreateInfo SpaceInfo;
4947 Записывает в SpaceInfo.type значение XR_TYPE_REFERENCE_SPACE_CREATE_INFO
4948 Записывает в SpaceInfo.next значение nullptr
4949 Записывает в SpaceInfo.referenceSpaceType значение Type
4950 Записывает в SpaceInfo.poseInReferenceSpace значение BasePose
4951 Возвращает XR_ENSURE(xrCreateReferenceSpace(InSession, &SpaceInfo, &Handle))
```

<a id="sym-719188"></a>

## FOpenXRHMD::FTrackingSpace::DestroySpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4954 · function

```
void FOpenXRHMD::FTrackingSpace::DestroySpace()
```

Границы Ctags · строки 4954–4961

```
4956 Если (Handle)
4958   Вызывает XR_ENSURE(xrDestroySpace(Handle))
4960 Записывает в Handle значение XR_NULL_HANDLE
```

<a id="sym-719189"></a>

## FOpenXRHMD::GetUserPathForControllerHand

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 4963 · function

```
XrPath FOpenXRHMD::GetUserPathForControllerHand(EControllerHand Hand)
```

AST · строки 4963–4982

```
4965 Объявляет — XrPath Path = XR_NULL_PATH;
4966 Выбор ветви — switch (Hand)
4968   Ветка EControllerHand::Left
4969     Записывает в Path значение FOpenXRPath("/user/hand/left")
4970     Выходит из ближайшего цикла или switch — break;
4971   Ветка EControllerHand::Right
4972     Записывает в Path значение FOpenXRPath("/user/hand/right")
4973     Выходит из ближайшего цикла или switch — break;
4974   Ветка EControllerHand::HMD
4975     Записывает в Path значение FOpenXRPath("/user/head")
4976     Выходит из ближайшего цикла или switch — break;
4977   Ветка default
4978     Выходит из ближайшего цикла или switch — break;
4981 Возвращает Path
```

<a id="sym-719190"></a>

## FOpenXRHMD::FDeviceSpace::FDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 55 · prototype

```
FOpenXRHMD::FDeviceSpace::FDeviceSpace(XrAction InAction,XrPath InPath)
```

[Разбор связанной реализации](symbols-0720.md#sym-719179)

<a id="sym-719191"></a>

## FOpenXRHMD::FDeviceSpace::FDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 56 · prototype

```
FOpenXRHMD::FDeviceSpace::FDeviceSpace(XrAction InAction,XrPath InPath,XrPath InSubactionPath)
```

[Разбор связанной реализации](symbols-0720.md#sym-719180)

<a id="sym-719192"></a>

## FOpenXRHMD::FDeviceSpace::~FDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 57 · prototype

```
FOpenXRHMD::FDeviceSpace::~FDeviceSpace()
```

[Разбор связанной реализации](symbols-0720.md#sym-719181)

<a id="sym-719193"></a>

## FOpenXRHMD::FDeviceSpace::CreateSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 59 · prototype

```
bool FOpenXRHMD::FDeviceSpace::CreateSpace(XrSession InSession)
```

[Разбор связанной реализации](symbols-0720.md#sym-719182)

<a id="sym-719194"></a>

## FOpenXRHMD::FDeviceSpace::DestroySpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 60 · prototype

```
void FOpenXRHMD::FDeviceSpace::DestroySpace()
```

[Разбор связанной реализации](symbols-0720.md#sym-719183)

<a id="sym-719195"></a>

## FOpenXRHMD::FTrackingSpace::FTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 71 · prototype

```
FOpenXRHMD::FTrackingSpace::FTrackingSpace(XrReferenceSpaceType InType)
```

[Разбор связанной реализации](symbols-0720.md#sym-719184)

<a id="sym-719196"></a>

## FOpenXRHMD::FTrackingSpace::FTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 72 · prototype

```
FOpenXRHMD::FTrackingSpace::FTrackingSpace(XrReferenceSpaceType InType,XrPosef InBasePose)
```

[Разбор связанной реализации](symbols-0720.md#sym-719185)

<a id="sym-719197"></a>

## FOpenXRHMD::FTrackingSpace::~FTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 73 · prototype

```
FOpenXRHMD::FTrackingSpace::~FTrackingSpace()
```

[Разбор связанной реализации](symbols-0720.md#sym-719186)

<a id="sym-719198"></a>

## FOpenXRHMD::FTrackingSpace::CreateSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 75 · prototype

```
bool FOpenXRHMD::FTrackingSpace::CreateSpace(XrSession InSession)
```

[Разбор связанной реализации](symbols-0720.md#sym-719187)

<a id="sym-719199"></a>

## FOpenXRHMD::FTrackingSpace::DestroySpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 76 · prototype

```
void FOpenXRHMD::FTrackingSpace::DestroySpace()
```

[Разбор связанной реализации](symbols-0720.md#sym-719188)

<a id="sym-719200"></a>

## FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly::FPipelinedFrameStateAccessorReadOnly

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 103 · function

```
FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly::FPipelinedFrameStateAccessorReadOnly(FPipelinedFrameState const & InPipelinedFrameState,FRWLock const & InAccessGuard)
```

AST · строки 103–107

```
104 Инициализирует — : PipelinedFrameState(InPipelinedFrameState), AccessGuard(const_cast<FRWLock&>(InAccessGuard))
106 Вызывает AccessGuard.ReadLock()
```

<a id="sym-719201"></a>

## FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly::~FPipelinedFrameStateAccessorReadOnly

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 110 · function

```
FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly::~FPipelinedFrameStateAccessorReadOnly()
```

Передаёт управление AccessGuard.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает AccessGuard.ReadUnlock()
```

<a id="sym-719202"></a>

## FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly::GetFrameState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 115 · function

```
FPipelinedFrameState const & FOpenXRHMD::FPipelinedFrameStateAccessorReadOnly::GetFrameState() const
```

Границы Ctags · строки 115–118

```
117 Возвращает PipelinedFrameState
```

<a id="sym-719203"></a>

## FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite::FPipelinedFrameStateAccessorReadWrite

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 131 · function

```
FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite::FPipelinedFrameStateAccessorReadWrite(FPipelinedFrameState & InPipelinedFrameState,FRWLock & InAccessGuard)
```

AST · строки 131–135

```
132 Инициализирует — : PipelinedFrameState(InPipelinedFrameState), AccessGuard(InAccessGuard)
134 Вызывает AccessGuard.WriteLock()
```

<a id="sym-719204"></a>

## FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite::~FPipelinedFrameStateAccessorReadWrite

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 138 · function

```
FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite::~FPipelinedFrameStateAccessorReadWrite()
```

Передаёт управление AccessGuard.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает AccessGuard.WriteUnlock()
```

<a id="sym-719205"></a>

## FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite::GetFrameState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 143 · function

```
FPipelinedFrameState & FOpenXRHMD::FPipelinedFrameStateAccessorReadWrite::GetFrameState()
```

Границы Ctags · строки 143–146

```
145 Возвращает PipelinedFrameState
```

<a id="sym-719206"></a>

## FOpenXRHMD::FBasePassLayerBlendParameters::FBasePassLayerBlendParameters

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 172 · function

```
FOpenXRHMD::FBasePassLayerBlendParameters::FBasePassLayerBlendParameters()
```

AST · строки 172–178

```
174 Записывает в srcFactorColor значение XR_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA_FB
175 Записывает в dstFactorColor значение XR_BLEND_FACTOR_SRC_ALPHA_FB
176 Записывает в srcFactorAlpha значение XR_BLEND_FACTOR_ZERO_FB
177 Записывает в dstFactorAlpha значение XR_BLEND_FACTOR_ONE_FB
```

<a id="sym-719207"></a>

## FOpenXRHMD::FRIEND_ENUM_CLASS_FLAGS

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 203 · prototype

```
FOpenXRHMD::FRIEND_ENUM_CLASS_FLAGS(EOpenXRLayerStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-719208"></a>

## FOpenXRHMD::FVulkanExtensions::FVulkanExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 238 · function

```
FOpenXRHMD::FVulkanExtensions::FVulkanExtensions(XrInstance InInstance,XrSystemId InSystem)
```

AST · строки 238–238

```
238 Инициализирует — : Instance(InInstance), System(InSystem)
238 Пустое тело функции.
```

<a id="sym-719209"></a>

## FOpenXRHMD::FVulkanExtensions::~FVulkanExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 239 · function

```
FOpenXRHMD::FVulkanExtensions::~FVulkanExtensions()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-719210"></a>

## FOpenXRHMD::FVulkanExtensions::GetVulkanInstanceExtensionsRequired

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 242 · prototype

```
bool FOpenXRHMD::FVulkanExtensions::GetVulkanInstanceExtensionsRequired(TArray<const ANSICHAR * > & Out)
```

[Разбор связанной реализации](symbols-0719.md#sym-719000)

Комментарий исходника

```
IHeadMountedDisplayVulkanExtensions
```

<a id="sym-719211"></a>

## FOpenXRHMD::FVulkanExtensions::GetVulkanDeviceExtensionsRequired

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 243 · prototype

```
bool FOpenXRHMD::FVulkanExtensions::GetVulkanDeviceExtensionsRequired(VkPhysicalDevice_T * pPhysicalDevice,TArray<const ANSICHAR * > & Out)
```

[Разбор связанной реализации](symbols-0720.md#sym-719001)

<a id="sym-719212"></a>

## FOpenXRHMD::GetSystemName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 254 · function

```
FName FOpenXRHMD::GetSystemName() const
```

AST · строки 254–260

```
258 Объявляет — static FName DefaultName(TEXT("OpenXR"));
259 Возвращает DefaultName
```

<a id="sym-719213"></a>

## FOpenXRHMD::GetXRSystemFlags

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 262 · function

```
int32 FOpenXRHMD::GetXRSystemFlags() const
```

AST · строки 262–277

```
264 Объявляет — int32 flags = EXRSystemFlags::IsHeadMounted;
266 Если (SelectedEnvironmentBlendMode != XR_ENVIRONMENT_BLEND_MODE_OPAQUE)
268   Обновляет flags операцией |= с EXRSystemFlags::IsAR
271 Если (bSupportsHandTracking)
273   Обновляет flags операцией |= с EXRSystemFlags::SupportsHandTracking
276 Возвращает flags
```

<a id="sym-719214"></a>

## FOpenXRHMD::EnumerateTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 279 · prototype

```
bool FOpenXRHMD::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type=EXRTrackedDeviceType::Any)
```

[Разбор связанной реализации](symbols-0720.md#sym-719018)

<a id="sym-719215"></a>

## FOpenXRHMD::SetInterpupillaryDistance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 281 · prototype

```
void FOpenXRHMD::SetInterpupillaryDistance(float NewInterpupillaryDistance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719019)

<a id="sym-719216"></a>

## FOpenXRHMD::GetInterpupillaryDistance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 282 · prototype

```
float FOpenXRHMD::GetInterpupillaryDistance() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719020)

<a id="sym-719217"></a>

## FOpenXRHMD::GetRelativeEyePose

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 283 · prototype

```
bool FOpenXRHMD::GetRelativeEyePose(int32 InDeviceId,int32 InViewIndex,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0720.md#sym-719048)

<a id="sym-719218"></a>

## FOpenXRHMD::ResetOrientationAndPosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 285 · prototype

```
void FOpenXRHMD::ResetOrientationAndPosition(float Yaw=0.f)
```

[Разбор связанной реализации](symbols-0720.md#sym-719027)

<a id="sym-719219"></a>

## FOpenXRHMD::ResetOrientation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 286 · prototype

```
void FOpenXRHMD::ResetOrientation(float Yaw=0.f)
```

[Разбор связанной реализации](symbols-0720.md#sym-719028)

<a id="sym-719220"></a>

## FOpenXRHMD::ResetPosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 287 · prototype

```
void FOpenXRHMD::ResetPosition()
```

[Разбор связанной реализации](symbols-0720.md#sym-719029)

<a id="sym-719221"></a>

## FOpenXRHMD::Recenter

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 288 · prototype

```
void FOpenXRHMD::Recenter(EOrientPositionSelector::Type Selector,float Yaw=0.f)
```

[Разбор связанной реализации](symbols-0720.md#sym-719030)

<a id="sym-719222"></a>

## FOpenXRHMD::GetIsTracked

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 290 · prototype

```
bool FOpenXRHMD::GetIsTracked(int32 DeviceId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719023)

<a id="sym-719223"></a>

## FOpenXRHMD::GetCurrentPose

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 291 · prototype

```
bool FOpenXRHMD::GetCurrentPose(int32 DeviceId,FQuat & CurrentOrientation,FVector & CurrentPosition)
```

[Разбор связанной реализации](symbols-0720.md#sym-719024)

<a id="sym-719224"></a>

## FOpenXRHMD::GetPoseForTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 292 · prototype

```
bool FOpenXRHMD::GetPoseForTime(int32 DeviceId,FTimespan Timespan,bool & OutTimeWasUsed,FQuat & CurrentOrientation,FVector & CurrentPosition,bool & bProvidedLinearVelocity,FVector & LinearVelocity,bool & bProvidedAngularVelocity,FVector & AngularVelocityAsAxisAndLength,bool & bProvidedLinearAcceleration,FVector & LinearAcceleration,float WorldToMetersScale)
```

[Разбор связанной реализации](symbols-0720.md#sym-719025)

<a id="sym-719225"></a>

## FOpenXRHMD::GetCurrentInteractionProfile

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 293 · prototype

```
bool FOpenXRHMD::GetCurrentInteractionProfile(const EControllerHand Hand,FString & InteractionProfile)
```

[Разбор связанной реализации](symbols-0720.md#sym-719005)

<a id="sym-719226"></a>

## FOpenXRHMD::SetBaseRotation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 295 · prototype

```
void FOpenXRHMD::SetBaseRotation(const FRotator & InBaseRotation)
```

[Разбор связанной реализации](symbols-0720.md#sym-719031)

<a id="sym-719227"></a>

## FOpenXRHMD::GetBaseRotation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 296 · prototype

```
FRotator FOpenXRHMD::GetBaseRotation() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719032)

<a id="sym-719228"></a>

## FOpenXRHMD::SetBaseOrientation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 298 · prototype

```
void FOpenXRHMD::SetBaseOrientation(const FQuat & InBaseOrientation)
```

[Разбор связанной реализации](symbols-0720.md#sym-719033)

<a id="sym-719229"></a>

## FOpenXRHMD::GetBaseOrientation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 299 · prototype

```
FQuat FOpenXRHMD::GetBaseOrientation() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719034)

<a id="sym-719230"></a>

## FOpenXRHMD::SetBasePosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 301 · prototype

```
void FOpenXRHMD::SetBasePosition(const FVector & InBasePosition)
```

[Разбор связанной реализации](symbols-0720.md#sym-719035)

<a id="sym-719231"></a>

## FOpenXRHMD::GetBasePosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 302 · prototype

```
FVector FOpenXRHMD::GetBasePosition() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719036)

<a id="sym-719232"></a>

## FOpenXRHMD::SetTrackingOrigin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 304 · prototype

```
void FOpenXRHMD::SetTrackingOrigin(EHMDTrackingOrigin::Type NewOrigin)
```

[Разбор связанной реализации](symbols-0720.md#sym-719037)

<a id="sym-719233"></a>

## FOpenXRHMD::GetTrackingOrigin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 305 · prototype

```
EHMDTrackingOrigin::Type FOpenXRHMD::GetTrackingOrigin() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719038)

<a id="sym-719234"></a>

## FOpenXRHMD::GetHMDDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 307 · function

```
class:IHeadMountedDisplay * FOpenXRHMD::GetHMDDevice()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 307–310

```
309 Возвращает this
```

<a id="sym-719235"></a>

## FOpenXRHMD::GetStereoRenderingDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 311 · function

```
class:TSharedPtr FOpenXRHMD::GetStereoRenderingDevice()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает SharedThis(this)
```

<a id="sym-719236"></a>

## FOpenXRHMD::GetStereoLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 316 · function

```
class:IStereoLayers * FOpenXRHMD::GetStereoLayers()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 316–319

```
318 Возвращает this
```

<a id="sym-719237"></a>

## FOpenXRHMD::GetMotionControllerState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 321 · prototype

```
void FOpenXRHMD::GetMotionControllerState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,const EXRControllerPoseType XRControllerPoseType,FXRMotionControllerState & MotionControllerState)
```

[Разбор связанной реализации](symbols-0720.md#sym-719002)

<a id="sym-719238"></a>

## FOpenXRHMD::GetHandTrackingState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 322 · prototype

```
void FOpenXRHMD::GetHandTrackingState(UObject * WorldContext,const EXRSpaceType XRSpaceType,const EControllerHand Hand,FXRHandTrackingState & HandTrackingState)
```

[Разбор связанной реализации](symbols-0720.md#sym-719004)

<a id="sym-719239"></a>

## FOpenXRHMD::GetWorldToMetersScale

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 324 · prototype

```
float FOpenXRHMD::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719006)

<a id="sym-719240"></a>

## FOpenXRHMD::GetPlayAreaBounds

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 326 · prototype

```
FVector2D FOpenXRHMD::GetPlayAreaBounds(EHMDTrackingOrigin::Type Origin) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719007)

<a id="sym-719241"></a>

## FOpenXRHMD::GetPlayAreaRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 327 · prototype

```
bool FOpenXRHMD::GetPlayAreaRect(FTransform & OutTransform,FVector2D & OutExtent) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719008)

<a id="sym-719242"></a>

## FOpenXRHMD::GetTrackingOriginTransform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 328 · prototype

```
bool FOpenXRHMD::GetTrackingOriginTransform(TEnumAsByte<EHMDTrackingOrigin::Type> Origin,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719009)

<a id="sym-719243"></a>

## FOpenXRHMD::HDRGetMetaDataForStereo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 330 · prototype

```
bool FOpenXRHMD::HDRGetMetaDataForStereo(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported)
```

[Разбор связанной реализации](symbols-0720.md#sym-719155)

<a id="sym-719244"></a>

## FOpenXRHMD::StartSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 333 · prototype

```
bool FOpenXRHMD::StartSession()
```

[Разбор связанной реализации](symbols-0720.md#sym-719091)

<a id="sym-719245"></a>

## FOpenXRHMD::StopSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 334 · prototype

```
bool FOpenXRHMD::StopSession()
```

[Разбор связанной реализации](symbols-0720.md#sym-719092)

<a id="sym-719246"></a>

## FOpenXRHMD::OnStereoStartup

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 335 · prototype

```
bool FOpenXRHMD::OnStereoStartup()
```

[Разбор связанной реализации](symbols-0720.md#sym-719074)

<a id="sym-719247"></a>

## FOpenXRHMD::OnStereoTeardown

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 336 · prototype

```
bool FOpenXRHMD::OnStereoTeardown()
```

[Разбор связанной реализации](symbols-0720.md#sym-719077)

<a id="sym-719248"></a>

## FOpenXRHMD::ReadNextEvent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 337 · prototype

```
bool FOpenXRHMD::ReadNextEvent(XrEventDataBuffer * buffer)
```

[Разбор связанной реализации](symbols-0720.md#sym-719147)

<a id="sym-719249"></a>

## FOpenXRHMD::DestroySession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 338 · prototype

```
void FOpenXRHMD::DestroySession()
```

[Разбор связанной реализации](symbols-0720.md#sym-719078)

<a id="sym-719250"></a>

## FOpenXRHMD::RequestExitApp

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 340 · prototype

```
void FOpenXRHMD::RequestExitApp()
```

[Разбор связанной реализации](symbols-0720.md#sym-719151)

<a id="sym-719251"></a>

## FOpenXRHMD::BuildOcclusionMeshes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 342 · prototype

```
void FOpenXRHMD::BuildOcclusionMeshes()
```

[Разбор связанной реализации](symbols-0720.md#sym-719068)

<a id="sym-719252"></a>

## FOpenXRHMD::BuildOcclusionMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 343 · prototype

```
bool FOpenXRHMD::BuildOcclusionMesh(XrVisibilityMaskTypeKHR Type,int View,FHMDViewMesh & Mesh)
```

[Разбор связанной реализации](symbols-0720.md#sym-719069)

<a id="sym-719253"></a>

## FOpenXRHMD::GetPipelinedFrameStateForThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 345 · prototype

```
FPipelinedFrameStateAccessorReadOnly FOpenXRHMD::GetPipelinedFrameStateForThread() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719064)

<a id="sym-719254"></a>

## FOpenXRHMD::GetPipelinedFrameStateForThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 346 · prototype

```
FPipelinedFrameStateAccessorReadWrite FOpenXRHMD::GetPipelinedFrameStateForThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719065)

<a id="sym-719255"></a>

## FOpenXRHMD::UpdateDeviceLocations

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 348 · prototype

```
void FOpenXRHMD::UpdateDeviceLocations(bool bUpdateOpenXRExtensionPlugins)
```

[Разбор связанной реализации](symbols-0720.md#sym-719066)

<a id="sym-719256"></a>

## FOpenXRHMD::EnumerateViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 349 · prototype

```
void FOpenXRHMD::EnumerateViews(FPipelinedFrameState & PipelineState)
```

[Разбор связанной реализации](symbols-0720.md#sym-719067)

<a id="sym-719257"></a>

## FOpenXRHMD::LocateViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 350 · prototype

```
void FOpenXRHMD::LocateViews(FPipelinedFrameState & PipelinedState,bool ResizeViewsArray=false)
```

[Разбор связанной реализации](symbols-0720.md#sym-719141)

<a id="sym-719258"></a>

## FOpenXRHMD::AllocateDepthTextureInternal

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 352 · prototype

```
void FOpenXRHMD::AllocateDepthTextureInternal(uint32 SizeX,uint32 SizeY,uint32 NumSamples,uint32 ArraySize)
```

[Разбор связанной реализации](symbols-0720.md#sym-719104)

<a id="sym-719259"></a>

## FOpenXRHMD::SetupFrameLayers_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 354 · prototype

```
void FOpenXRHMD::SetupFrameLayers_GameThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719114)

<a id="sym-719260"></a>

## FOpenXRHMD::SetupFrameLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 355 · prototype

```
void FOpenXRHMD::SetupFrameLayers_RenderThread(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0720.md#sym-719125)

<a id="sym-719261"></a>

## FOpenXRHMD::DrawEmulatedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 356 · prototype

```
void FOpenXRHMD::DrawEmulatedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0720.md#sym-719127)

<a id="sym-719262"></a>

## FOpenXRHMD::DrawBackgroundCompositedEmulatedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 357 · prototype

```
void FOpenXRHMD::DrawBackgroundCompositedEmulatedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0720.md#sym-719133)

<a id="sym-719263"></a>

## FOpenXRHMD::DrawEmulatedFaceLockedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 358 · prototype

```
void FOpenXRHMD::DrawEmulatedFaceLockedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3585](symbols-0720.md#sym-719127)

<a id="sym-719264"></a>

## FOpenXRHMD::DrawAllEmulatedLayers_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 359 · prototype

```
void FOpenXRHMD::DrawAllEmulatedLayers_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0720.md#sym-719130)

<a id="sym-719265"></a>

## FOpenXRHMD::MarkTextureForUpdate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 362 · prototype

```
void FOpenXRHMD::MarkTextureForUpdate(uint32 LayerId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719121)

Комментарий исходника

```
TStereoLayerManager<FLayerDesc>
```

<a id="sym-719266"></a>

## FOpenXRHMD::CreateLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 363 · prototype

```
uint32 FOpenXRHMD::CreateLayer(const FLayerDesc & InLayerDesc)
```

[Разбор связанной реализации](symbols-0720.md#sym-719175)

<a id="sym-719267"></a>

## FOpenXRHMD::DestroyLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 364 · prototype

```
void FOpenXRHMD::DestroyLayer(uint32 LayerId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719176)

<a id="sym-719268"></a>

## FOpenXRHMD::SetLayerDesc

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 365 · prototype

```
void FOpenXRHMD::SetLayerDesc(uint32 LayerId,const FLayerDesc & InLayerDesc)
```

[Разбор связанной реализации](symbols-0720.md#sym-719177)

<a id="sym-719269"></a>

## FOpenXRHMD::PopulateAnalyticsAttributes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 367 · prototype

```
bool FOpenXRHMD::PopulateAnalyticsAttributes(TArray<struct FAnalyticsEventAttribute> & EventAttributes)
```

[Разбор связанной реализации](symbols-0720.md#sym-719071)

<a id="sym-719270"></a>

## FOpenXRHMD::AcquireSystemIdAndProperties

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 370 · prototype

```
bool FOpenXRHMD::AcquireSystemIdAndProperties()
```

[Разбор связанной реализации](symbols-0720.md#sym-719072)

Комментарий исходника

```
Populates System, SystemProperties and related fields. Can get called before OnStereoStartup.
```

<a id="sym-719271"></a>

## FOpenXRHMD::GetNumHeaders

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 372 · prototype

```
int32 FOpenXRHMD::GetNumHeaders() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719073)

<a id="sym-719272"></a>

## FOpenXRHMD::DoesSupportLateProjectionUpdate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 376 · function

```
bool FOpenXRHMD::DoesSupportLateProjectionUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 376–376

```
376 Возвращает true
```

<a id="sym-719273"></a>

## FOpenXRHMD::GetVersionString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 377 · prototype

```
FString FOpenXRHMD::GetVersionString() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719011)

<a id="sym-719274"></a>

## FOpenXRHMD::IsTracking

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 378 · prototype

```
bool FOpenXRHMD::IsTracking(int32 DeviceId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719021)

<a id="sym-719275"></a>

## FOpenXRHMD::HasValidTrackingPosition

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 379 · prototype

```
bool FOpenXRHMD::HasValidTrackingPosition()
```

[Разбор связанной реализации](symbols-0720.md#sym-719022)

<a id="sym-719276"></a>

## FOpenXRHMD::GetIOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 380 · function

```
IOpenXRHMD * FOpenXRHMD::GetIOpenXRHMD()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 380–380

```
380 Возвращает this
```

<a id="sym-719277"></a>

## FOpenXRHMD::IsHMDConnected

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 383 · prototype

```
bool FOpenXRHMD::IsHMDConnected()
```

[Разбор связанной реализации](symbols-0720.md#sym-719012)

Комментарий исходника

```
IHeadMountedDisplay interface
```

<a id="sym-719278"></a>

## FOpenXRHMD::DoesSupportPositionalTracking

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 384 · function

```
bool FOpenXRHMD::DoesSupportPositionalTracking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 384–384

```
384 Возвращает true
```

<a id="sym-719279"></a>

## FOpenXRHMD::IsHMDEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 385 · prototype

```
bool FOpenXRHMD::IsHMDEnabled() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719013)

<a id="sym-719280"></a>

## FOpenXRHMD::EnableHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 386 · prototype

```
void FOpenXRHMD::EnableHMD(bool allow=true)
```

[Разбор связанной реализации](symbols-0720.md#sym-719014)

<a id="sym-719281"></a>

## FOpenXRHMD::GetHMDName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 387 · prototype

```
FName FOpenXRHMD::GetHMDName() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719010)

<a id="sym-719282"></a>

## FOpenXRHMD::GetHMDMonitorInfo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 388 · prototype

```
bool FOpenXRHMD::GetHMDMonitorInfo(MonitorInfo &)
```

[Разбор связанной реализации](symbols-0720.md#sym-719015)

<a id="sym-719283"></a>

## FOpenXRHMD::GetFieldOfView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 389 · prototype

```
void FOpenXRHMD::GetFieldOfView(float & OutHFOVInDegrees,float & OutVFOVInDegrees) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719016)

<a id="sym-719284"></a>

## FOpenXRHMD::IsChromaAbCorrectionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 390 · prototype

```
bool FOpenXRHMD::IsChromaAbCorrectionEnabled() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719026)

<a id="sym-719285"></a>

## FOpenXRHMD::GetPixelDenity

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 391 · prototype

```
float FOpenXRHMD::GetPixelDenity() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719156)

<a id="sym-719286"></a>

## FOpenXRHMD::SetPixelDensity

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 392 · prototype

```
void FOpenXRHMD::SetPixelDensity(const float NewDensity)
```

[Разбор связанной реализации](symbols-0720.md#sym-719157)

<a id="sym-719287"></a>

## FOpenXRHMD::GetIdealRenderTargetSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 393 · prototype

```
FIntPoint FOpenXRHMD::GetIdealRenderTargetSize() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719159)

<a id="sym-719288"></a>

## FOpenXRHMD::GetHMDDistortionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 394 · function

```
bool FOpenXRHMD::GetHMDDistortionEnabled(EShadingPath ShadingPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 394–394

```
394 Возвращает false
```

<a id="sym-719289"></a>

## FOpenXRHMD::GetFullFlatEyeRect_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 395 · prototype

```
FIntRect FOpenXRHMD::GetFullFlatEyeRect_RenderThread(const FRHITextureDesc & EyeTexture) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719160)

<a id="sym-719290"></a>

## FOpenXRHMD::HasHiddenAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 396 · prototype

```
bool FOpenXRHMD::HasHiddenAreaMesh() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719169)

<a id="sym-719291"></a>

## FOpenXRHMD::HasVisibleAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 397 · prototype

```
bool FOpenXRHMD::HasVisibleAreaMesh() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719170)

<a id="sym-719292"></a>

## FOpenXRHMD::DrawHiddenAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 398 · prototype

```
void FOpenXRHMD::DrawHiddenAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719173)

<a id="sym-719293"></a>

## FOpenXRHMD::DrawVisibleAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 399 · prototype

```
void FOpenXRHMD::DrawVisibleAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719174)

<a id="sym-719294"></a>

## FOpenXRHMD::DrawHiddenAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 400 · prototype

```
void FOpenXRHMD::DrawHiddenAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex,int32 InstanceCount) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719171)

<a id="sym-719295"></a>

## FOpenXRHMD::DrawVisibleAreaMesh

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 401 · prototype

```
void FOpenXRHMD::DrawVisibleAreaMesh(class FRHICommandList & RHICmdList,int32 ViewIndex,int32 InstanceCount) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719172)

<a id="sym-719296"></a>

## FOpenXRHMD::OnBeginRendering_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 402 · prototype

```
void FOpenXRHMD::OnBeginRendering_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-0720.md#sym-719138)

<a id="sym-719297"></a>

## FOpenXRHMD::OnBeginRendering_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 403 · prototype

```
void FOpenXRHMD::OnBeginRendering_GameThread(FSceneViewFamily & SceneViewFamily)
```

[Разбор связанной реализации](symbols-0720.md#sym-719144)

<a id="sym-719298"></a>

## FOpenXRHMD::OnLateUpdateApplied_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 404 · prototype

```
void FOpenXRHMD::OnLateUpdateApplied_RenderThread(FRDGBuilder & GraphBuilder,const FTransform & NewRelativeTransform)
```

[Разбор связанной реализации](symbols-0720.md#sym-719142)

<a id="sym-719299"></a>

## FOpenXRHMD::OnStartGameFrame

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 405 · prototype

```
bool FOpenXRHMD::OnStartGameFrame(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719148)

<a id="sym-719300"></a>

## FOpenXRHMD::GetHMDWornState

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 406 · function

```
EHMDWornState::Type FOpenXRHMD::GetHMDWornState()
```

Выбирает возвращаемое выражение по условию bIsReady. При истинном условии вычисляется EHMDWornState::Worn, при ложном — EHMDWornState::NotWorn.

AST · строки 406–406

```
406 Возвращает bIsReady ? EHMDWornState::Worn : EHMDWornState::NotWorn
```

<a id="sym-719301"></a>

## FOpenXRHMD::SetColorScaleAndBias

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 407 · prototype

```
bool FOpenXRHMD::SetColorScaleAndBias(FLinearColor ColorScale,FLinearColor ColorBias)
```

[Разбор связанной реализации](symbols-0720.md#sym-719149)

<a id="sym-719302"></a>

## FOpenXRHMD::IsStereoEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 410 · prototype

```
bool FOpenXRHMD::IsStereoEnabled() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719039)

Комментарий исходника

```
IStereoRendering interface
```

<a id="sym-719303"></a>

## FOpenXRHMD::EnableStereo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 411 · prototype

```
bool FOpenXRHMD::EnableStereo(bool stereo=true)
```

[Разбор связанной реализации](symbols-0720.md#sym-719040)

<a id="sym-719304"></a>

## FOpenXRHMD::AdjustViewRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 412 · prototype

```
void FOpenXRHMD::AdjustViewRect(int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719042)

<a id="sym-719305"></a>

## FOpenXRHMD::SetFinalViewRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 413 · prototype

```
void FOpenXRHMD::SetFinalViewRect(FRHICommandListImmediate & RHICmdList,const int32 StereoViewIndex,const FIntRect & FinalViewRect)
```

[Разбор связанной реализации](symbols-0720.md#sym-719044)

<a id="sym-719306"></a>

## FOpenXRHMD::GetDesiredNumberOfViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 414 · prototype

```
int32 FOpenXRHMD::GetDesiredNumberOfViews(bool bStereoRequested) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719047)

<a id="sym-719307"></a>

## FOpenXRHMD::GetViewPassForIndex

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 415 · prototype

```
EStereoscopicPass FOpenXRHMD::GetViewPassForIndex(bool bStereoRequested,int32 ViewIndex) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719045)

<a id="sym-719308"></a>

## FOpenXRHMD::GetLODViewIndex

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 416 · prototype

```
uint32 FOpenXRHMD::GetLODViewIndex() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719046)

<a id="sym-719309"></a>

## FOpenXRHMD::IsStandaloneStereoOnlyDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 417 · function

```
bool FOpenXRHMD::IsStandaloneStereoOnlyDevice() const
```

AST · строки 417–417

```
417 Возвращает bIsStandaloneStereoOnlyDevice
```

<a id="sym-719310"></a>

## FOpenXRHMD::GetStereoProjectionMatrix

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 419 · prototype

```
FMatrix FOpenXRHMD::GetStereoProjectionMatrix(const int32 StereoViewIndex) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719049)

<a id="sym-719311"></a>

## FOpenXRHMD::GetEyeRenderParams_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 420 · prototype

```
void FOpenXRHMD::GetEyeRenderParams_RenderThread(const struct FHeadMountedDisplayPassContext & Context,FVector2D & EyeToSrcUVScaleValue,FVector2D & EyeToSrcUVOffsetValue) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719050)

<a id="sym-719312"></a>

## FOpenXRHMD::GetRenderTargetManager

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 421 · prototype

```
IStereoRenderTargetManager * FOpenXRHMD::GetRenderTargetManager()
```

[Разбор связанной реализации](symbols-0720.md#sym-719094)

<a id="sym-719313"></a>

## FOpenXRHMD::RenderTexture_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 423 · prototype

```
void FOpenXRHMD::RenderTexture_RenderThread(class FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FVector2f WindowSize) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719168)

<a id="sym-719314"></a>

## FOpenXRHMD::SetupViewFamily

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 426 · prototype

```
void FOpenXRHMD::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0720.md#sym-719051)

Комментарий исходника

```
ISceneViewExtension interface
```

<a id="sym-719315"></a>

## FOpenXRHMD::SetupView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 427 · prototype

```
void FOpenXRHMD::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0720.md#sym-719052)

<a id="sym-719316"></a>

## FOpenXRHMD::BeginRenderViewFamily

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 428 · prototype

```
void FOpenXRHMD::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0720.md#sym-719053)

<a id="sym-719317"></a>

## FOpenXRHMD::PostRenderView_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 429 · prototype

```
void FOpenXRHMD::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0720.md#sym-719054)

<a id="sym-719318"></a>

## FOpenXRHMD::PostRenderViewFamily_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 430 · prototype

```
void FOpenXRHMD::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0720.md#sym-719055)

<a id="sym-719319"></a>

## FOpenXRHMD::IsActiveThisFrame_Internal

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 433 · prototype

```
bool FOpenXRHMD::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719057)

Комментарий исходника

```
FHMDSceneViewExtension interface
```

<a id="sym-719320"></a>

## FOpenXRHMD::ShouldUseSeparateRenderTarget

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 436 · function

```
bool FOpenXRHMD::ShouldUseSeparateRenderTarget() const
```

AST · строки 436–436

```
436 Возвращает IsStereoEnabled() && RenderBridge.IsValid()
```

<a id="sym-719321"></a>

## FOpenXRHMD::CalculateRenderTargetSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 437 · prototype

```
void FOpenXRHMD::CalculateRenderTargetSize(const FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

[Разбор связанной реализации](symbols-0720.md#sym-719043)

<a id="sym-719322"></a>

## FOpenXRHMD::AllocateRenderTargetTextures

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 438 · prototype

```
bool FOpenXRHMD::AllocateRenderTargetTextures(FRHICommandListBase & RHICmdList,uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumLayers,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,TArray<FTextureRHIRef> & OutTargetableTextures,TArray<FTextureRHIRef> & OutShaderResourceTextures,uint32 NumSamples=1)
```

[Разбор связанной реализации](symbols-0720.md#sym-719097)

<a id="sym-719323"></a>

## FOpenXRHMD::AcquireColorTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 439 · prototype

```
int32 FOpenXRHMD::AcquireColorTexture()
```

[Разбор связанной реализации](symbols-0720.md#sym-719095)

<a id="sym-719324"></a>

## FOpenXRHMD::AcquireDepthTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 440 · prototype

```
int32 FOpenXRHMD::AcquireDepthTexture()
```

[Разбор связанной реализации](symbols-0720.md#sym-719096)

<a id="sym-719325"></a>

## FOpenXRHMD::AllocateDepthTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 441 · prototype

```
bool FOpenXRHMD::AllocateDepthTexture(uint32 Index,uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags InTexFlags,ETextureCreateFlags TargetableTextureFlags,FTextureRHIRef & OutTargetableTexture,FTextureRHIRef & OutShaderResourceTexture,uint32 NumSamples=1)
```

[Разбор связанной реализации](symbols-0720.md#sym-719107)

<a id="sym-719326"></a>

## FOpenXRHMD::GetRecommendedMotionVectorTextureSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 442 · prototype

```
bool FOpenXRHMD::GetRecommendedMotionVectorTextureSize(FIntPoint & OutTextureSize)
```

[Разбор связанной реализации](symbols-0720.md#sym-719108)

<a id="sym-719327"></a>

## FOpenXRHMD::GetMotionVectorTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 443 · prototype

```
bool FOpenXRHMD::GetMotionVectorTexture(uint32 Index,const FIntPoint & Size,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,FTextureRHIRef & OutTexture,uint32 NumSamples=1)
```

[Разбор связанной реализации](symbols-0720.md#sym-719109)

<a id="sym-719328"></a>

## FOpenXRHMD::GetMotionVectorDepthTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 444 · prototype

```
bool FOpenXRHMD::GetMotionVectorDepthTexture(uint32 Index,const FIntPoint & Size,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,FTextureRHIRef & OutTexture,uint32 NumSamples=1)
```

[Разбор связанной реализации](symbols-0720.md#sym-719110)

<a id="sym-719329"></a>

## FOpenXRHMD::ReconfigureForShaderPlatform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 445 · prototype

```
bool FOpenXRHMD::ReconfigureForShaderPlatform(EShaderPlatform NewShaderPlatform)
```

[Разбор связанной реализации](symbols-0720.md#sym-719062)

<a id="sym-719330"></a>

## FOpenXRHMD::GetActualColorSwapchainFormat

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 446 · function

```
EPixelFormat FOpenXRHMD::GetActualColorSwapchainFormat() const
```

AST · строки 446–446

```
446 Возвращает static_cast<EPixelFormat>(LastActualColorSwapchainFormat)
```

<a id="sym-719331"></a>

## FOpenXRHMD::OnBeginPlay

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 449 · prototype

```
void FOpenXRHMD::OnBeginPlay(FWorldContext & InWorldContext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719093)

Комментарий исходника

```
IXRTrackingSystem
```

<a id="sym-719332"></a>

## FOpenXRHMD::GetDebugLayerTextures_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 452 · prototype

```
TArray<FTextureRHIRef,TInlineAllocator<2>> FOpenXRHMD::GetDebugLayerTextures_RenderThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719150)

Комментарий исходника

```
IStereoLayers
```

<a id="sym-719333"></a>

## FOpenXRHMD::GetApplyHapticFeedbackAddChainStructsDelegate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 456 · function

```
FApplyHapticFeedbackAddChainStructsDelegate & FOpenXRHMD::GetApplyHapticFeedbackAddChainStructsDelegate()
```

Границы Ctags · строки 456–456

```
456 Возвращает ApplyHapticFeedbackAddChainStructsDelegate
```

<a id="sym-719334"></a>

## FOpenXRHMD::FOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 462 · prototype

```
FOpenXRHMD::FOpenXRHMD(const FAutoRegister &,XrInstance InInstance,TRefCountPtr<FOpenXRRenderBridge> & InRenderBridge,TArray<const char * > InEnabledExtensions,TArray<class IOpenXRExtensionPlugin * > InExtensionPlugins,IARSystemSupport * ARSystemSupport,EOpenXRAPIVersion InOpenXRAPIVersion)
```

[Разбор связанной реализации](symbols-0720.md#sym-719060)

Комментарий исходника

```
Constructor
```

<a id="sym-719335"></a>

## FOpenXRHMD::~FOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 466 · prototype

```
FOpenXRHMD::~FOpenXRHMD()
```

[Разбор связанной реализации](symbols-0720.md#sym-719061)

Комментарий исходника

```
Destructor
```

<a id="sym-719336"></a>

## FOpenXRHMD::OnBeginSimulation_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 468 · prototype

```
void FOpenXRHMD::OnBeginSimulation_GameThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719146)

<a id="sym-719337"></a>

## FOpenXRHMD::OnBeginRendering_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 469 · prototype

```
void FOpenXRHMD::OnBeginRendering_RHIThread(IRHICommandContext & RHICmdContext,const FPipelinedFrameState & InFrameState,FXRSwapChainPtr ColorSwapchain,FXRSwapChainPtr DepthSwapchain,FXRSwapChainPtr MotionVectorSwapchain,FXRSwapChainPtr MotionVectorDepthSwapchain,FXRSwapChainPtr EmulationSwapchain)
```

[Разбор связанной реализации](symbols-0720.md#sym-719152)

<a id="sym-719338"></a>

## FOpenXRHMD::OnFinishRendering

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 470 · prototype

```
void FOpenXRHMD::OnFinishRendering(IRHICommandContext * RHICmdContext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719154)

<a id="sym-719339"></a>

## FOpenXRHMD::OnBackBufferReadyToPresent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 471 · prototype

```
void FOpenXRHMD::OnBackBufferReadyToPresent(class SWindow & Window,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0720.md#sym-719153)

<a id="sym-719340"></a>

## FOpenXRHMD::SetInputModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 474 · function

```
void FOpenXRHMD::SetInputModule(IOpenXRInputModule * InInputModule)
```

Выполняет присваивание InputModule из InInputModule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–477

```
476 Записывает в InputModule значение InInputModule
```

<a id="sym-719341"></a>

## FOpenXRHMD::IsInitialized

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 479 · prototype

```
bool FOpenXRHMD::IsInitialized() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719087)

Комментарий исходника

```
@return	True if the HMD was initialized OK
```

<a id="sym-719342"></a>

## FOpenXRHMD::IsRunning

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 480 · prototype

```
bool FOpenXRHMD::IsRunning() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719088)

<a id="sym-719343"></a>

## FOpenXRHMD::IsFocused

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 481 · prototype

```
bool FOpenXRHMD::IsFocused() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719089)

<a id="sym-719344"></a>

## FOpenXRHMD::AddTrackedDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 482 · prototype

```
int32 FOpenXRHMD::AddTrackedDevice(XrAction Action,XrPath Path)
```

[Разбор связанной реализации](symbols-0720.md#sym-719079)

<a id="sym-719345"></a>

## FOpenXRHMD::AddTrackedDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 483 · prototype

```
int32 FOpenXRHMD::AddTrackedDevice(XrAction Action,XrPath Path,XrPath SubActionPath)
```

[Разбор связанной реализации](symbols-0720.md#sym-719080)

<a id="sym-719346"></a>

## FOpenXRHMD::ResetTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 484 · prototype

```
void FOpenXRHMD::ResetTrackedDevices()
```

[Разбор связанной реализации](symbols-0720.md#sym-719081)

<a id="sym-719347"></a>

## FOpenXRHMD::GetTrackedDevicePath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 485 · prototype

```
XrPath FOpenXRHMD::GetTrackedDevicePath(const int32 DeviceId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719082)

<a id="sym-719348"></a>

## FOpenXRHMD::GetTrackedDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 486 · prototype

```
XrSpace FOpenXRHMD::GetTrackedDeviceSpace(const int32 DeviceId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719083)

<a id="sym-719349"></a>

## FOpenXRHMD::IsExtensionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 487 · function

```
bool FOpenXRHMD::IsExtensionEnabled(const FString & Name) const
```

Возвращает результат EnabledExtensions.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает EnabledExtensions.Contains(Name)
```

<a id="sym-719350"></a>

## FOpenXRHMD::IsOpenXRAPIVersionMet

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 488 · function

```
bool FOpenXRHMD::IsOpenXRAPIVersionMet(EOpenXRAPIVersion RequiredVersion) const
```

Результат определяет оператор >= для левого операнда OpenXRAPIVersion и правого операнда RequiredVersion.

AST · строки 488–488

```
488 Возвращает OpenXRAPIVersion >= RequiredVersion
```

<a id="sym-719351"></a>

## FOpenXRHMD::GetInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 490 · function

```
XrInstance FOpenXRHMD::GetInstance()
```

AST · строки 490–490

```
490 Возвращает Instance
```

<a id="sym-719352"></a>

## FOpenXRHMD::GetSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 491 · function

```
XrSystemId FOpenXRHMD::GetSystem()
```

AST · строки 491–491

```
491 Возвращает System
```

<a id="sym-719353"></a>

## FOpenXRHMD::GetSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 492 · function

```
XrSession FOpenXRHMD::GetSession()
```

AST · строки 492–492

```
492 Возвращает Session
```

<a id="sym-719354"></a>

## FOpenXRHMD::GetDisplayTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 493 · prototype

```
XrTime FOpenXRHMD::GetDisplayTime() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719084)

<a id="sym-719355"></a>

## FOpenXRHMD::GetTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 494 · prototype

```
XrSpace FOpenXRHMD::GetTrackingSpace() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719085)

<a id="sym-719356"></a>

## FOpenXRHMD::GetIOpenXRExtensionPluginDelegates

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 495 · function

```
IOpenXRExtensionPluginDelegates & FOpenXRHMD::GetIOpenXRExtensionPluginDelegates()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 495–495

```
495 Возвращает *this
```

<a id="sym-719357"></a>

## FOpenXRHMD::GetExtensionPlugins

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 496 · function

```
TArray<IOpenXRExtensionPlugin * > & FOpenXRHMD::GetExtensionPlugins()
```

Границы Ctags · строки 496–496

```
496 Возвращает ExtensionPlugins
```

<a id="sym-719358"></a>

## FOpenXRHMD::SetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 498 · prototype

```
void FOpenXRHMD::SetEnvironmentBlendMode(XrEnvironmentBlendMode NewBlendMode)
```

[Разбор связанной реализации](symbols-0720.md#sym-719090)

<a id="sym-719359"></a>

## FOpenXRHMD::GetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 499 · function

```
XrEnvironmentBlendMode FOpenXRHMD::GetEnvironmentBlendMode()
```

AST · строки 499–499

```
499 Возвращает SelectedEnvironmentBlendMode
```

<a id="sym-719360"></a>

## FOpenXRHMD::GetSupportedEnvironmentBlendModes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 500 · prototype

```
TArray<XrEnvironmentBlendMode> FOpenXRHMD::GetSupportedEnvironmentBlendModes() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719063)

<a id="sym-719361"></a>

## FOpenXRHMD::GetFullFOVInformation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 503 · prototype

```
void FOpenXRHMD::GetFullFOVInformation(TArray<XrFovf> & FovInfos) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719017)

Комментарий исходника

```
Provides the full asymmetric FOV information for the view, which allows proper centering of screen-based techniques based on forward eye gaze
```

<a id="sym-719362"></a>

## FOpenXRHMD::AllocateSwapchainTextures_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 505 · prototype

```
bool FOpenXRHMD::AllocateSwapchainTextures_RenderThread(const FOpenXRSwapchainProperties & InSwapchainProperies,FXRSwapChainPtr & InOutSwapchain,uint8 & OutActualFormat)
```

[Разбор связанной реализации](symbols-0720.md#sym-719086)

<a id="sym-719363"></a>

## FOpenXRHMD::GetConfiguredShaderPlatform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 508 · function

```
EShaderPlatform FOpenXRHMD::GetConfiguredShaderPlatform() const
```

AST · строки 508–508

```
508 Вызывает check(ConfiguredShaderPlatform != EShaderPlatform::SP_NumPlatforms)
508 Возвращает ConfiguredShaderPlatform
```

<a id="sym-719364"></a>

## FOpenXRHMD::GetColorSwapchain_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 509 · prototype

```
FOpenXRSwapchain * FOpenXRHMD::GetColorSwapchain_RenderThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719178)

<a id="sym-719365"></a>

## FOpenXRHMD::RuntimeRequiresRHIContext

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 511 · function

```
bool FOpenXRHMD::RuntimeRequiresRHIContext() const
```

AST · строки 511–511

```
511 Возвращает bRuntimeRequiresRHIContext
```

<a id="sym-719366"></a>

## FOpenXRHMD::CalculateEmulatedLayerRenderParams

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 514 · prototype

```
FDefaultStereoLayers_LayerRenderParams FOpenXRHMD::CalculateEmulatedLayerRenderParams(const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0720.md#sym-719137)

<a id="sym-719367"></a>

## FOpenXRHMD::SetupEmulatedLayersRenderPass

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 516 · prototype

```
class:FEmulatedLayersPass * FOpenXRHMD::SetupEmulatedLayersRenderPass(FRDGBuilder & GraphBuilder,const FSceneView & InView,TArray<FDefaultStereoLayers::FStereoLayerToRender> & Layers,FRDGTextureRef RenderTarget,FDefaultStereoLayers_LayerRenderParams & OutRenderParams)
```

[Разбор связанной реализации](symbols-0720.md#sym-719135)

<a id="sym-719368"></a>

## FOpenXRHMD::SetupEmulatedLayerRenderPass

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 523 · prototype

```
FEmulatedLayersPass * FOpenXRHMD::SetupEmulatedLayerRenderPass(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FDefaultStereoLayers::FStereoLayerToRender & Layer,FRDGTextureRef RenderTarget,FRDGTextureRef DepthTarget,FDefaultStereoLayers_LayerRenderParams & OutRenderParams)
```

[Разбор связанной реализации](symbols-0720.md#sym-719136)

<a id="sym-719369"></a>

## FOpenXRHMD::IsEmulatingStereoLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 531 · prototype

```
bool FOpenXRHMD::IsEmulatingStereoLayers()
```

[Разбор связанной реализации](symbols-0720.md#sym-719112)

<a id="sym-719370"></a>

## FOpenXRHMD::CopySwapchainTexture_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 532 · prototype

```
void FOpenXRHMD::CopySwapchainTexture_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef SrcTexture,FIntRect SrcRect,const FXRSwapChainPtr & DstSwapChain,FIntRect DstRect,bool bClearBlack,EXRCopyTextureBlendModifier SrcTextureCopyModifier,FStaticFeatureLevel FeatureLevel,FStaticShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719161)

<a id="sym-719371"></a>

## FOpenXRHMD::UpdateLayerSwapchainTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 535 · prototype

```
void FOpenXRHMD::UpdateLayerSwapchainTexture(FOpenXRLayer & Layer,FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0720.md#sym-719126)

<a id="sym-719372"></a>

## FOpenXRHMD::ConfigureLayerSwapchains

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 536 · prototype

```
void FOpenXRHMD::ConfigureLayerSwapchains(const struct FLayerToUpdateSwapchain & Update,FOpenXRLayer & Layer)
```

[Разбор связанной реализации](symbols-0720.md#sym-719123)

<a id="sym-719373"></a>

## FOpenXRHMD::GetUserPathForControllerHand

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 539 · prototype

```
XrPath FOpenXRHMD::GetUserPathForControllerHand(EControllerHand Hand)
```

[Разбор связанной реализации](symbols-0720.md#sym-719189)

Комментарий исходника

```
Gets the user path corresponding to the input EControllerHand value
```

<a id="sym-719374"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.h, строка 642 · prototype

```
ENUM_CLASS_FLAGS(FOpenXRHMD::EOpenXRLayerStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-719375"></a>

## AndroidThunkCpp_IsOculusMobileApplication

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 21 · prototype

```
bool AndroidThunkCpp_IsOculusMobileApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-719376"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 22 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-719377"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 54 · function

```
IMPLEMENT_MODULE(FOpenXRHMDModule,OpenXRHMD)
```

Границы Ctags · строки 54–63

```
63 Пустое тело функции.
```

<a id="sym-719378"></a>

## FOpenXRHMDModule::~FOpenXRHMDModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 65 · function

```
FOpenXRHMDModule::~FOpenXRHMDModule()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-719379"></a>

## FOpenXRHMDModule::CreateTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 69 · function

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FOpenXRHMDModule::CreateTrackingSystem()
```

AST · строки 69–100

```
71 Если (!InitInstance())
73   Возвращает nullptr
76 Если (!RenderBridge && !FParse::Param(FCommandLine::Get(), TEXT("xrtrackingonly")))
78   Если (!InitRenderBridge())
80     Возвращает nullptr
83 Объявляет — auto ARModule = FModuleManager::LoadModulePtr<IOpenXRARModule>("OpenXRAR");
84 Объявляет — auto ARSystem = ARModule->CreateARSystem();
86 Если (!Instance)
88   Возвращает nullptr
91 Объявляет — auto OpenXRHMD = FSceneViewExtensions::NewExtension<FOpenXRHMD>(Instance, RenderBridge, EnabledExtensions, ExtensionPlugins, ARSystem, InstanceOpenXRAPIVersion);
92 Если (OpenXRHMD->IsInitialized())
94   Вызывает ARModule->SetTrackingSystem(OpenXRHMD.Get())
95   Вызывает OpenXRHMD->GetARCompositionComponent()->InitializeARSystem()
96   Возвращает OpenXRHMD
99 Возвращает nullptr
```

<a id="sym-719380"></a>

## FOpenXRHMDModule::PreInit

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 102 · function

```
bool FOpenXRHMDModule::PreInit()
```

AST · строки 102–144

```
104 Ветка препроцессора — #if PLATFORM_WINDOWS
107   Объявляет — const bool bInitialized = InitInstance();
108   Если (bInitialized)
110     Если (IsExtensionEnabled(XR_OCULUS_AUDIO_DEVICE_GUID_EXTENSION_NAME))
112       Объявляет — PFN_xrGetAudioInputDeviceGuidOculus GetAudioInputDeviceGuidOculus = nullptr;
113       Если (XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrGetAudioInputDeviceGuidOculus", (PFN_xrVoidFunction*)&GetAudioInputDeviceGuidOculus)))
115         Объявляет — WCHAR DeviceGuid[XR_MAX_AUDIO_DEVICE_STR_SIZE_OCULUS];
116         Если (XR_SUCCEEDED(GetAudioInputDeviceGuidOculus(Instance, DeviceGuid)))
118           Записывает в OculusAudioInputDevice значение FString(XR_MAX_AUDIO_DEVICE_STR_SIZE_OCULUS, DeviceGuid)
119           Вызывает OculusAudioInputDevice.TrimToNullTerminator()
123       Объявляет — PFN_xrGetAudioOutputDeviceGuidOculus GetAudioOutputDeviceGuidOculus = nullptr;
124       Если (XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrGetAudioOutputDeviceGuidOculus", (PFN_xrVoidFunction*)&GetAudioOutputDeviceGuidOculus)))
126         Объявляет — WCHAR DeviceGuid[XR_MAX_AUDIO_DEVICE_STR_SIZE_OCULUS];
127         Если (XR_SUCCEEDED(GetAudioOutputDeviceGuidOculus(Instance, DeviceGuid)))
129           Записывает в OculusAudioOutputDevice значение FString::ConstructFromPtrSize(DeviceGuid, XR_MAX_AUDIO_DEVICE_STR_SIZE_OCULUS)
130           Вызывает OculusAudioOutputDevice.TrimToNullTerminator()
134     Если (!CVarRetainPreInitInstance.GetValueOnAnyThread())
136       Вызывает XR_ENSURE(xrDestroyInstance(Instance))
137       Записывает в Instance значение nullptr
140   Возвращает bInitialized
141   Ветка препроцессора — #else
142     Возвращает true
```

<a id="sym-719381"></a>

## FOpenXRHMDModule::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 146 · function

```
void FOpenXRHMDModule::StartupModule()
```

AST · строки 146–152

```
148 Вызывает IOpenXRHMDModule::StartupModule()
151 Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/OpenXRHMD.OpenXRHMDSettings"), *GEngineIni, ECVF_SetByProjectSetting)
```

<a id="sym-719382"></a>

## FOpenXRHMDModule::ShutdownModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 154 · function

```
void FOpenXRHMDModule::ShutdownModule()
```

AST · строки 154–168

```
156 Если (Instance)
158   Вызывает XR_ENSURE(xrDestroyInstance(Instance))
161 Если (LoaderHandle)
163   Вызывает FPlatformProcess::FreeDllHandle(LoaderHandle)
164   Записывает в LoaderHandle значение nullptr
167 Вызывает IOpenXRHMDModule::ShutdownModule()
```

<a id="sym-719383"></a>

## FOpenXRHMDModule::GetGraphicsAdapterLuid

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 170 · function

```
uint64 FOpenXRHMDModule::GetGraphicsAdapterLuid()
```

AST · строки 170–208

```
172 Объявляет — uint64 DefaultValue = 0;
175 Ветка препроцессора — #if PLATFORM_MAC
176   Записывает в DefaultValue значение (uint64)-1
179 Если (FParse::Param(FCommandLine::Get(), TEXT("xrtrackingonly")))
181   Возвращает DefaultValue
184 Если (!RenderBridge)
186   Если (!InitRenderBridge())
188     Возвращает DefaultValue
192 Объявляет — FConfigFile* EngineIni = GConfig->FindConfigFile(GEngineIni);
193 Объявляет — XrSystemId System = GetSystemId();
194 Если (!System)
196   Объявляет — int64 AdapterLuid = (int64)DefaultValue;
197   Вызывает EngineIni->GetInt64(TEXT("OpenXR.Settings"), TEXT("GraphicsAdapter"), AdapterLuid)
198   Возвращает reinterpret_cast<uint64&>(AdapterLuid)
201 Объявляет — uint64 AdapterLuid = RenderBridge->GetGraphicsAdapterLuid(System);
202 Если (AdapterLuid)
205   Вызывает EngineIni->SetInt64(TEXT("OpenXR.Settings"), TEXT("GraphicsAdapter"), reinterpret_cast<int64&>(AdapterLuid))
207 Возвращает AdapterLuid
```

<a id="sym-719384"></a>

## FOpenXRHMDModule::GetVulkanExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 210 · function

```
TSharedPtr<IHeadMountedDisplayVulkanExtensions,ESPMode::ThreadSafe> FOpenXRHMDModule::GetVulkanExtensions()
```

AST · строки 210–229

```
212 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
213   Если (InitInstance() && IsExtensionEnabled(XR_KHR_VULKAN_ENABLE_EXTENSION_NAME))
215     Объявляет — XrSystemId System = GetSystemId();
216     Если (!System)
218       Возвращает nullptr
221     Если (!VulkanExtensions.IsValid())
223       Записывает в VulkanExtensions значение MakeShareable(new FOpenXRHMD::FVulkanExtensions(Instance, System))
225     Возвращает VulkanExtensions
228 Возвращает nullptr
```

<a id="sym-719385"></a>

## FOpenXRHMDModule::GetDeviceSystemName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 231 · function

```
FString FOpenXRHMDModule::GetDeviceSystemName()
```

AST · строки 231–247

```
233 Если (InitInstance())
235   Объявляет — XrSystemId System = GetSystemId();
236   Если (System)
238     Объявляет — XrSystemProperties SystemProperties;
239     Записывает в SystemProperties.type значение XR_TYPE_SYSTEM_PROPERTIES
240     Записывает в SystemProperties.next значение nullptr
241     Вызывает XR_ENSURE(xrGetSystemProperties(Instance, System, &SystemProperties))
243     Возвращает FString(UTF8_TO_TCHAR(SystemProperties.systemName))
246 Возвращает FString("")
```

<a id="sym-719386"></a>

## FOpenXRHMDModule::IsStandaloneStereoOnlyDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 249 · function

```
bool FOpenXRHMDModule::IsStandaloneStereoOnlyDevice()
```

AST · строки 249–266

```
251 Если (InitInstance())
253   Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
255     Если (Module->IsStandaloneStereoOnlyDevice())
257       Возвращает true
261   Ветка препроцессора — #if PLATFORM_ANDROID
262     Возвращает IStereoRendering::IsStartInVR()
265 Возвращает false
```

<a id="sym-719387"></a>

## FOpenXRHMDModule::EnumerateExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 268 · function

```
bool FOpenXRHMDModule::EnumerateExtensions()
```

AST · строки 268–296

```
270 Объявляет — uint32_t ExtensionsCount = 0;
271 Если (XR_FAILED(xrEnumerateInstanceExtensionProperties(nullptr, 0, &ExtensionsCount, nullptr)))
274   Вызывает UE_LOGF(LogHMD, Log, "xrEnumerateInstanceExtensionProperties failed, suggests no runtime is installed.")
275   Возвращает false
278 Объявляет — TArray<XrExtensionProperties> Properties;
279 Вызывает Properties.SetNum(ExtensionsCount)
280 Перебор — for (auto& Prop : Properties)
282   Записывает в Prop значение XrExtensionProperties{ XR_TYPE_EXTENSION_PROPERTIES }
285 Если (XR_ENSURE(xrEnumerateInstanceExtensionProperties(nullptr, ExtensionsCount, &ExtensionsCount, Properties.GetData())))
287   Вызывает UE_LOGF(LogHMD, Log, "OpenXR runtime supported extensions:")
288   Перебор — for (const XrExtensionProperties& Prop : Properties)
290     Вызывает AvailableExtensions.Add(Prop.extensionName)
291     Вызывает UE_LOGF(LogHMD, Log, "\t%s", (Prop.extensionName))
293   Возвращает true
295 Возвращает false
```

<a id="sym-719388"></a>

## FOpenXRHMDModule::EnumerateLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 298 · function

```
bool FOpenXRHMDModule::EnumerateLayers()
```

AST · строки 298–330

```
300 Объявляет — uint32 LayerPropertyCount = 0;
301 Если (XR_FAILED(xrEnumerateApiLayerProperties(0, &LayerPropertyCount, nullptr)))
304   Возвращает false
307 Если (!LayerPropertyCount)
310   Возвращает true
313 Объявляет — TArray<XrApiLayerProperties> LayerProperties;
314 Вызывает LayerProperties.SetNum(LayerPropertyCount)
315 Перебор — for (auto& Prop : LayerProperties)
317   Записывает в Prop значение XrApiLayerProperties{ XR_TYPE_API_LAYER_PROPERTIES }
320 Если (XR_ENSURE(xrEnumerateApiLayerProperties(LayerPropertyCount, &LayerPropertyCount, LayerProperties.GetData())))
322   Перебор — for (const auto& Prop : LayerProperties)
324     Вызывает AvailableLayers.Add(Prop.layerName)
326   Возвращает true
329 Возвращает false
```

<a id="sym-719389"></a>

## OpenXRHMDModule::AnsiKeyFunc::GetSetKey

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 342 · function

```
KeyInitType OpenXRHMDModule::AnsiKeyFunc::GetSetKey(ElementInitType Element)
```

AST · строки 342–345

```
344 Возвращает Element
```

<a id="sym-719390"></a>

## OpenXRHMDModule::AnsiKeyFunc::Matches

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 350 · function

```
bool OpenXRHMDModule::AnsiKeyFunc::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 350–353

```
352 Возвращает FCStringAnsi::Strcmp(A, B) == 0
```

<a id="sym-719391"></a>

## OpenXRHMDModule::AnsiKeyFunc::GetKeyHash

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 356 · function

```
uint32 OpenXRHMDModule::AnsiKeyFunc::GetKeyHash(KeyInitType Key)
```

AST · строки 356–359

```
358 Возвращает UE::HashStringFNV1a32(MakeStringView(Key))
```

<a id="sym-719392"></a>

## FOpenXRHMDModule::InitRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 364 · function

```
bool FOpenXRHMDModule::InitRenderBridge()
```

AST с фрагментами · строки 364–441

```
367 Объявляет — TSet<const ANSICHAR*, OpenXRHMDModule::AnsiKeyFunc> ExtensionSet;
368 Объявляет — TArray<IOpenXRExtensionPlugin*> ExtModules = IModularFeatures::Get().GetModularFeatureImplementations<IOpenXRExtensionPlugin>(IOpenXRExtensionPlugin::GetModularFeatureName());
371 Объявляет — PFN_xrGetInstanceProcAddr GetProcAddr = nullptr;
372 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtModules)
375   Объявляет — TRefCountPtr<FOpenXRRenderBridge> CustomRenderBridge = Plugin->GetCustomRenderBridge(Instance);
376   Если (CustomRenderBridge)
379     Записывает в RenderBridge значение CustomRenderBridge
380     Возвращает true
384 Если (GDynamicRHI == nullptr)
386   Возвращает false
389 Если (!InitInstance())
391   Возвращает false
394 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
396 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_D3D11
397   Если (RHIType == ERHIInterfaceType::D3D11 && IsExtensionEnabled(XR_KHR_D3D11_ENABLE_EXTENSION_NAME))
399     Записывает в RenderBridge значение CreateRenderBridge_D3D11(Instance)
400     Возвращает true
402   Фрагмент с неоднозначным синтаксисом — else
404 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_D3D12
405   Если (RHIType == ERHIInterfaceType::D3D12 && IsExtensionEnabled(XR_KHR_D3D12_ENABLE_EXTENSION_NAME))
407     Записывает в RenderBridge значение CreateRenderBridge_D3D12(Instance)
408     Возвращает true
410   Фрагмент с неоднозначным синтаксисом — else
412 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_OPENGL_ES) && defined(XR_USE_PLATFORM_ANDROID)
413   Если (RHIType == ERHIInterfaceType::OpenGL && IsExtensionEnabled(XR_KHR_OPENGL_ES_ENABLE_EXTENSION_NAME))
415     Записывает в RenderBridge значение CreateRenderBridge_OpenGLES(Instance)
416     Возвращает true
418   Фрагмент с неоднозначным синтаксисом — else
420 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_OPENGL
421   Если (RHIType == ERHIInterfaceType::OpenGL && IsExtensionEnabled(XR_KHR_OPENGL_ENABLE_EXTENSION_NAME))
423     Записывает в RenderBridge значение CreateRenderBridge_OpenGL(Instance)
424     Возвращает true
426   Фрагмент с неоднозначным синтаксисом — else
428 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
429   Если (RHIType == ERHIInterfaceType::Vulkan && IsExtensionEnabled(XR_KHR_VULKAN_ENABLE_EXTENSION_NAME))
431     Записывает в RenderBridge значение CreateRenderBridge_Vulkan(Instance)
432     Возвращает true
434   Фрагмент с неоднозначным синтаксисом — else
437 Объявляет — FString RHIString = FApp::GetGraphicsRHI();
438 Вызывает UE_LOGF(LogHMD, Warning, "%ls is not currently supported by the OpenXR runtime", *RHIString)
439 Возвращает false
```

<a id="sym-719393"></a>

## FOpenXRHMDModule::GetDefaultLoader

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 443 · function

```
PFN_xrGetInstanceProcAddr FOpenXRHMDModule::GetDefaultLoader()
```

AST · строки 443–498

```
445 Ветка препроцессора — #if PLATFORM_WINDOWS
446   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
447     Объявляет — FString BinariesPath = FPaths::EngineDir() / FString(TEXT("Binaries/ThirdParty/OpenXR/WinArm64"));
448     Ветка препроцессора — #else
449       Объявляет — FString BinariesPath = FPaths::EngineDir() / FString(TEXT("Binaries/ThirdParty/OpenXR/win64"));
452   Объявляет — FString LoaderName = "openxr_loader.dll";
453   Вызывает FPlatformProcess::PushDllDirectory(*BinariesPath)
454   Записывает в LoaderHandle значение FPlatformProcess::GetDllHandle(*LoaderName)
455   Вызывает FPlatformProcess::PopDllDirectory(*BinariesPath)
456   Ветка препроцессора — #elif PLATFORM_LINUX
458     Ветка препроцессора — #if PLATFORM_LINUXARM64
459       Объявляет — FString BinariesPath = FPaths::EngineDir() / FString(TEXT("Binaries/ThirdParty/OpenXR/LinuxArm64/aarch64-unknown-linux-gnueabi"));
460       Объявляет — FString LoaderName = "libopenxr_loader.so";
461       Записывает в LoaderHandle значение FPlatformProcess::GetDllHandle(*(BinariesPath / LoaderName))
462       Ветка препроцессора — #else
463         Объявляет — FString BinariesPath = FPaths::EngineDir() / FString(TEXT("Binaries/ThirdParty/OpenXR/linux/x86_64-unknown-linux-gnu"));
464         Объявляет — FString LoaderName = "libopenxr_loader.so";
465         Записывает в LoaderHandle значение FPlatformProcess::GetDllHandle(*(BinariesPath / LoaderName))
468     Ветка препроцессора — #elif PLATFORM_ANDROID
469       Объявляет — FString LoaderName = "libopenxr_loader.so";
470       Записывает в LoaderHandle значение FPlatformProcess::GetDllHandle(*LoaderName)
473 Если (!LoaderHandle)
475   Вызывает UE_LOGF(LogHMD, Log, "Failed to find OpenXR runtime loader.")
476   Возвращает nullptr
479 Объявляет — PFN_xrGetInstanceProcAddr OutGetProcAddr = (PFN_xrGetInstanceProcAddr)FPlatformProcess::GetDllExport(LoaderHandle, TEXT("xrGetInstanceProcAddr"));
481 Ветка препроцессора — #if PLATFORM_ANDROID
482   Объявляет — PFN_xrInitializeLoaderKHR xrInitializeLoaderKHR;
483   Вызывает OutGetProcAddr(XR_NULL_HANDLE, "xrInitializeLoaderKHR", (PFN_xrVoidFunction*)&xrInitializeLoaderKHR)
484   Если (xrInitializeLoaderKHR == nullptr)
486     Вызывает UE_LOG(LogHMD, Error, TEXT("Unable to load OpenXR Android xrInitializeLoaderKHR"))
487     Возвращает nullptr
490   Объявляет — XrLoaderInitInfoAndroidKHR LoaderInitializeInfoAndroid;
491   Записывает в LoaderInitializeInfoAndroid.type значение XR_TYPE_LOADER_INIT_INFO_ANDROID_KHR
492   Записывает в LoaderInitializeInfoAndroid.next значение NULL
493   Записывает в LoaderInitializeInfoAndroid.applicationVM значение GNativeAndroidApp->activity->vm
494   Записывает в LoaderInitializeInfoAndroid.applicationContext значение GNativeAndroidApp->activity->clazz
495   Вызывает XR_ENSURE(xrInitializeLoaderKHR((XrLoaderInitInfoBaseHeaderKHR*)&LoaderInitializeInfoAndroid))
497 Возвращает OutGetProcAddr
```

<a id="sym-719394"></a>

## FOpenXRHMDModule::GetRequiredExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 500 · function

```
bool FOpenXRHMDModule::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 500–514

```
502 Ветка препроцессора — #if PLATFORM_ANDROID
503   Вызывает OutExtensions.Add(XR_KHR_ANDROID_CREATE_INSTANCE_EXTENSION_NAME)
508 Если (FParse::Param(FCommandLine::Get(), TEXT("xrtrackingonly")))
510   Вызывает OutExtensions.Add(XR_MND_HEADLESS_EXTENSION_NAME)
513 Возвращает true
```

<a id="sym-719395"></a>

## FOpenXRHMDModule::GetOptionalExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 516 · function

```
bool FOpenXRHMDModule::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 516–600

```
518 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_D3D11
519   Вызывает OutExtensions.Add(XR_KHR_D3D11_ENABLE_EXTENSION_NAME)
521 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_D3D12
522   Вызывает OutExtensions.Add(XR_KHR_D3D12_ENABLE_EXTENSION_NAME)
524 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_OPENGL
525   Вызывает OutExtensions.Add(XR_KHR_OPENGL_ENABLE_EXTENSION_NAME)
527 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_OPENGL_ES
528   Вызывает OutExtensions.Add(XR_KHR_OPENGL_ES_ENABLE_EXTENSION_NAME)
530 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
531   Вызывает OutExtensions.Add(XR_KHR_VULKAN_ENABLE_EXTENSION_NAME)
532   Вызывает OutExtensions.Add(XR_KHR_VULKAN_SWAPCHAIN_FORMAT_LIST_EXTENSION_NAME)
533   Вызывает OutExtensions.Add(XR_FB_FOVEATION_VULKAN_EXTENSION_NAME)
534   Вызывает OutExtensions.Add(XR_META_VULKAN_SWAPCHAIN_CREATE_INFO_EXTENSION_NAME)
536 Вызывает OutExtensions.Add(XR_KHR_COMPOSITION_LAYER_DEPTH_EXTENSION_NAME)
537 Вызывает OutExtensions.Add(XR_FB_COMPOSITION_LAYER_DEPTH_TEST_EXTENSION_NAME)
538 Вызывает OutExtensions.Add(XR_KHR_COMPOSITION_LAYER_CYLINDER_EXTENSION_NAME)
539 Вызывает OutExtensions.Add(XR_KHR_COMPOSITION_LAYER_EQUIRECT_EXTENSION_NAME)
540 Вызывает OutExtensions.Add(XR_KHR_COMPOSITION_LAYER_EQUIRECT2_EXTENSION_NAME)
541 Вызывает OutExtensions.Add(XR_KHR_COMPOSITION_LAYER_CUBE_EXTENSION_NAME)
542 Вызывает OutExtensions.Add(XR_KHR_COMPOSITION_LAYER_COLOR_SCALE_BIAS_EXTENSION_NAME)
543 Вызывает OutExtensions.Add(XR_VARJO_QUAD_VIEWS_EXTENSION_NAME)
544 Вызывает OutExtensions.Add(XR_KHR_VISIBILITY_MASK_EXTENSION_NAME)
545 Вызывает OutExtensions.Add(XR_KHR_BINDING_MODIFICATION_EXTENSION_NAME)
546 Вызывает OutExtensions.Add(XR_EPIC_VIEW_CONFIGURATION_FOV_EXTENSION_NAME)
547 Вызывает OutExtensions.Add(XR_EXT_DPAD_BINDING_EXTENSION_NAME)
548 Вызывает OutExtensions.Add(XR_EXT_PALM_POSE_EXTENSION_NAME)
549 Вызывает OutExtensions.Add(XR_EXT_ACTIVE_ACTION_SET_PRIORITY_EXTENSION_NAME)
550 Вызывает OutExtensions.Add(XR_FB_FOVEATION_EXTENSION_NAME)
551 Вызывает OutExtensions.Add(XR_FB_SWAPCHAIN_UPDATE_STATE_EXTENSION_NAME)
552 Вызывает OutExtensions.Add(XR_FB_FOVEATION_CONFIGURATION_EXTENSION_NAME)
553 Ветка препроцессора — #if PLATFORM_WINDOWS
554   Вызывает OutExtensions.Add(XR_OCULUS_AUDIO_DEVICE_GUID_EXTENSION_NAME)
559 Если (AvailableExtensions.Contains(XR_EXT_COMPOSITION_LAYER_INVERTED_ALPHA_EXTENSION_NAME))
561   Вызывает OutExtensions.Add(XR_EXT_COMPOSITION_LAYER_INVERTED_ALPHA_EXTENSION_NAME)
563 Иначе
563   Если (AvailableExtensions.Contains(XR_FB_COMPOSITION_LAYER_ALPHA_BLEND_EXTENSION_NAME))
565     Вызывает OutExtensions.Add(XR_FB_COMPOSITION_LAYER_ALPHA_BLEND_EXTENSION_NAME)
571 Объявляет — const bool bSpaceWarpSupported = AvailableExtensions.Contains(XR_FB_SPACE_WARP_EXTENSION_NAME);
572 Объявляет — const bool bFrameSynthesisSupported = AvailableExtensions.Contains(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME);
574 Если (bSpaceWarpSupported && bFrameSynthesisSupported)
576   Если (CVarPreferFBSpaceWarp.GetValueOnAnyThread())
578     Вызывает OutExtensions.Add(XR_FB_SPACE_WARP_EXTENSION_NAME)
580   Иначе
582     Вызывает OutExtensions.Add(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME)
585 Иначе
587   Если (bFrameSynthesisSupported)
589     Вызывает OutExtensions.Add(XR_EXT_FRAME_SYNTHESIS_EXTENSION_NAME)
591   Иначе
591     Если (bSpaceWarpSupported)
593       Вызывает OutExtensions.Add(XR_FB_SPACE_WARP_EXTENSION_NAME)
597 Вызывает OutExtensions.Add(XR_EXT_LOCAL_FLOOR_EXTENSION_NAME)
598 Вызывает OutExtensions.Add(XR_EXT_USER_PRESENCE_EXTENSION_NAME)
599 Возвращает true
```

<a id="sym-719396"></a>

## OpenXRHMDModule::EnableExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 606 · function

```
bool OpenXRHMDModule::EnableExtensions(const TSet<FString> & AvailableExtensions,const TArray<const ANSICHAR * > & RequiredExtensions,const TArray<const ANSICHAR * > & OptionalExtensions,TArray<const ANSICHAR * > & OutExtensions,const TSet<FString> & FullyBlockedExtensionsSet,const ExtensionSet & BlockedOptionalExtensionSet)
```

AST · строки 606–666

```
609 Объявляет — bool ExtensionMissing = false;
610 Перебор — for (const ANSICHAR* Ext : RequiredExtensions)
612   Если (AvailableExtensions.Contains(Ext))
614     Если (FullyBlockedExtensionsSet.Contains(Ext))
616       Вызывает UE_LOGF(LogHMD, Warning, "Required extension %s is blocked by FullyBlockedExtensionsSet", Ext)
617       Записывает в ExtensionMissing значение true
619     Иначе
621       Вызывает UE_LOGF(LogHMD, Verbose, "Required extension %s enabled", Ext)
624   Иначе
626     Вызывает UE_LOGF(LogHMD, Warning, "Required extension %s is not available", Ext)
627     Записывает в ExtensionMissing значение true
632 Если (ExtensionMissing)
634   Возвращает false
638 Вызывает OutExtensions.Append(RequiredExtensions)
641 Перебор — for (const ANSICHAR* Ext : OptionalExtensions)
643   Если (AvailableExtensions.Contains(Ext))
645     Если (FullyBlockedExtensionsSet.Contains(Ext))
647       Вызывает UE_LOGF(LogHMD, Log, "Optional extension %s is blocked by FullyBlockedExtensionsSet", Ext)
649     Иначе
649       Если (BlockedOptionalExtensionSet.Contains(Ext))
651         Вызывает UE_LOGF(LogHMD, Log, "Optional extension %s is blocked by BlockedOptionalExtensionSet", Ext)
653       Иначе
655         Вызывает UE_LOGF(LogHMD, Verbose, "Optional extension %s enabled", Ext)
656         Вызывает OutExtensions.Add(Ext)
659   Иначе
661     Вызывает UE_LOGF(LogHMD, Log, "Optional extension %s is not available", Ext)
665 Возвращает true
```

<a id="sym-719397"></a>

## OpenXRHMDModule::LogExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 668 · function

```
void OpenXRHMDModule::LogExtensions(bool DoLog,const TCHAR * Preface,const TArray<const ANSICHAR * > & Extensions)
```

AST · строки 668–678

```
670 Если (DoLog)
672   Вызывает UE_LOGF(LogHMD, Log, "%ls", Preface)
673   Перебор — for (const ANSICHAR* Extension : Extensions)
675     Вызывает UE_LOGF(LogHMD, Log, "      %s", Extension)
```

<a id="sym-719398"></a>

## OpenXRHMDModule::LogExtensionsVerbose

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 679 · function

```
void OpenXRHMDModule::LogExtensionsVerbose(bool DoLog,const TCHAR * Preface,const TArray<const ANSICHAR * > & Extensions)
```

AST · строки 679–689

```
681 Если (DoLog)
683   Вызывает UE_LOGF(LogHMD, Verbose, "%ls", Preface)
684   Перебор — for (const ANSICHAR* Extension : Extensions)
686     Вызывает UE_LOGF(LogHMD, Verbose, "      %s", Extension)
```

<a id="sym-719399"></a>

## FOpenXRHMDModule::InitInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 692 · function

```
bool FOpenXRHMDModule::InitInstance()
```

AST · строки 692–998

```
694 Если (Instance)
696   Возвращает true
699 Ветка препроцессора — #if PLATFORM_ANDROID
700   Если (AndroidThunkCpp_IsOculusMobileApplication())
702     Вызывает UE_LOG(LogHMD, Log, TEXT("OpenXRHMDModule: App is packaged for Oculus/Meta Mobile OpenXR"))
704   Иначе
704     Если (AndroidThunkCpp_IsXRImmersiveHMDApplication())
706       Вызывает UE_LOGF(LogHMD, Log, "OpenXRHMDModule: App is packaged for Android OpenXR ImmersiveHMD")
708     Иначе
710       Вызывает UE_LOGF(LogHMD, Log, "OpenXRHMDModule: OpenXR disabled because this app is not packaged for OpenXR (see android settings: bPackageForMetaQuest, bPackageForOpenXRImmersive, etc")
711       Возвращает false
716 Объявляет — OpenXRHMDModule::ExtensionSet ExtensionSet;
717 Объявляет — TArray<IOpenXRExtensionPlugin*> ExtModules = IModularFeatures::Get().GetModularFeatureImplementations<IOpenXRExtensionPlugin>(IOpenXRExtensionPlugin::GetModularFeatureName());
720 Объявляет — PFN_xrGetInstanceProcAddr GetProcAddr = nullptr;
721 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtModules)
723   Если (Plugin->GetCustomLoader(&GetProcAddr))
726     Вызывает UE_LOGF(LogHMD, Log, "OpenXRHMDModule::InitInstance found and will use CustomLoader from plugin %ls", *Plugin->GetDisplayName())
727     Выходит из ближайшего цикла или switch — break;
731   Записывает в GetProcAddr значение nullptr
734 Если (!GetProcAddr)
736   Вызывает UE_LOGF(LogHMD, Log, "OpenXRHMDModule::InitInstance using DefaultLoader.")
737   Записывает в GetProcAddr значение GetDefaultLoader()
740 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtModules)
742   Если (Plugin->InsertOpenXRAPILayer(GetProcAddr))
744     Вызывает UE_LOGF(LogHMD, Log, "IOpenXRExtensionPlugin API layer enabled: %ls", *Plugin->GetDisplayName())
748 Если (!PreInitOpenXRCore(GetProcAddr))
750   Вызывает UE_LOGF(LogHMD, Log, "Failed to initialize core functions. Please check that you have a valid OpenXR runtime installed.")
751   Возвращает false
754 Если (!EnumerateExtensions())
756   Вызывает UE_LOGF(LogHMD, Log, "Failed to enumerate extensions. Please check that you have a valid OpenXR runtime installed.")
757   Возвращает false
760 Если (!EnumerateLayers())
762   Вызывает UE_LOGF(LogHMD, Log, "Failed to enumerate API layers. Please check that you have a valid OpenXR runtime installed.")
763   Возвращает false
767 Объявляет — TSet<FString> FullyBlockedExtensionsSet;
769 Объявляет — TArray<FString> BlockedExtensions;
770 Если (GConfig->GetArray(TEXT("/Script/OpenXRHMD.OpenXRHMDSettings"), TEXT("BlockedExtensions"), BlockedExtensions, GEngineIni))
772   Вызывает FullyBlockedExtensionsSet.Append(BlockedExtensions)
775 Если (!FullyBlockedExtensionsSet.IsEmpty())
777   Вызывает UE_LOGF(LogHMD, Log, "FullyBlockedExtensionsSet:")
778   Перебор — for (const FString& BlockedExtension : FullyBlockedExtensionsSet)
780     Вызывает UE_LOGF(LogHMD, Log, "  %ls", *BlockedExtension)
785 Объявляет — OpenXRHMDModule::ExtensionSet BlockedOptionalExtensionSet;
787 Объявляет — TMap<IOpenXRExtensionPlugin*, TArray<const ANSICHAR*>> BlockedOptionalExtensionMap;
788 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtModules)
790   Объявляет — TArray<const ANSICHAR*> BlockedOptionalExtensions;
791   Объявляет — bool RetVal = Plugin->GetBlockedOptionalExtensions(BlockedOptionalExtensions);
792   Если (RetVal && BlockedOptionalExtensions.Num() > 0)
794     Вызывает BlockedOptionalExtensionMap.Add(Plugin, BlockedOptionalExtensions)
795     Перебор — for (const ANSICHAR* Blocked : BlockedOptionalExtensions)
797       Вызывает BlockedOptionalExtensionSet.Add(Blocked)
802 Если (!BlockedOptionalExtensionMap.IsEmpty())
804   Вызывает UE_LOGF(LogHMD, Log, "BlockedOptionalExtensionSet:")
805   Перебор — for (TPair< IOpenXRExtensionPlugin*, TArray<const ANSICHAR*> > Pair : BlockedOptionalExtensionMap)
807     Вызывает UE_LOGF(LogHMD, Log, "  %ls is blocking:", *(Pair.Key->GetDisplayName()))
808     Перебор — for (const ANSICHAR* Extension : Pair.Value)
810       Вызывает UE_LOGF(LogHMD, Log, "    %s", Extension)
818 Вызывает UE_LOGF(LogHMD, Log, "Building UE core extension lists:")
820 Объявляет — TArray<const ANSICHAR*> RequiredExtensions, OptionalExtensions, Extensions;
822 Вызывает RequiredExtensions.Empty()
823 Если (!GetRequiredExtensions(RequiredExtensions))
825   Вызывает UE_LOGF(LogHMD, Error, "Could not get required OpenXR extensions.")
826   Возвращает false
828 Вызывает OpenXRHMDModule::LogExtensionsVerbose(true, TEXT("  RequiredExtensions"), RequiredExtensions)
831 Вызывает OptionalExtensions.Empty()
832 Если (!GetOptionalExtensions(OptionalExtensions))
834   Вызывает UE_LOGF(LogHMD, Error, "Could not get optional OpenXR extensions.")
835   Возвращает false
837 Вызывает OpenXRHMDModule::LogExtensionsVerbose(true, TEXT("  OptionalExtensions"), OptionalExtensions)
839 Если (!OpenXRHMDModule::EnableExtensions(AvailableExtensions, RequiredExtensions, OptionalExtensions, Extensions, FullyBlockedExtensionsSet, BlockedOptionalExtensionSet))
841   Вызывает UE_LOGF(LogHMD, Error, "Could not enable all required OpenXR extensions.")
842   Возвращает false
844 Вызывает ExtensionSet.Append(Extensions)
847 Вызывает UE_LOGF(LogHMD, Log, "Extensions for IOpenXRExtensionPlugins:")
848 Вызывает ExtensionPlugins.Reset()
849 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtModules)
851   Вызывает UE_LOGF(LogHMD, Log, "  %ls:", *Plugin->GetDisplayName())
852   Объявляет — TArray<const ANSICHAR*> RequiredExtensions, OptionalExtensions, Extensions;
855   Вызывает RequiredExtensions.Empty()
856   Если (!Plugin->GetRequiredExtensions(RequiredExtensions))
859     Переходит к следующей итерации — continue;
861   Вызывает OpenXRHMDModule::LogExtensionsVerbose(!RequiredExtensions.IsEmpty(), TEXT("    RequiredExtensions"), RequiredExtensions)
864   Вызывает OptionalExtensions.Empty()
865   Если (!Plugin->GetOptionalExtensions(OptionalExtensions))
868     Переходит к следующей итерации — continue;
870   Вызывает OpenXRHMDModule::LogExtensionsVerbose(!OptionalExtensions.IsEmpty(), TEXT("    OptionalExtensions"), OptionalExtensions)
872   Если (!OpenXRHMDModule::EnableExtensions(AvailableExtensions, RequiredExtensions, OptionalExtensions, Extensions, FullyBlockedExtensionsSet, BlockedOptionalExtensionSet))
875     Объявляет — FString ModuleName = Plugin->GetDisplayName();
876     Вызывает UE_LOGF(LogHMD, Log, "Could not enable all required OpenXR extensions for %ls on current system. This plugin will be loaded but ignored, but will be enabled on a target platform that supports the required extension.", *ModuleName)
877     Переходит к следующей итерации — continue;
879   Вызывает ExtensionSet.Append(Extensions)
880   Вызывает ExtensionPlugins.Add(Plugin)
883 Если (auto ARModule = FModuleManager::LoadModulePtr<IOpenXRARModule>("OpenXRAR"))
885   Объявляет — TArray<const ANSICHAR*> ARExtensionSet;
886   Вызывает ARModule->GetExtensions(ARExtensionSet)
887   Вызывает ExtensionSet.Append(ARExtensionSet)
890 Вызывает EnabledExtensions.Reset()
891 Перебор — for (const ANSICHAR* Ext : ExtensionSet)
893   Вызывает EnabledExtensions.Add(Ext)
896 Вызывает OpenXRHMDModule::LogExtensions(true, TEXT("    EnabledExtensions:"), EnabledExtensions)
906 Объявляет — const bool bEnableOpenXRValidationLayer = (CVarEnableOpenXRValidationLayer.GetValueOnAnyThread() != 0) || FParse::Param(FCommandLine::Get(), TEXT("openxrdebug")) || FParse::Param(FCommandLine::Get(), TEXT("openxrvalidation"));
909 Объявляет — TArray<const char*> Layers;
910 Если (bEnableOpenXRValidationLayer)
912   Если (AvailableLayers.Contains("XR_APILAYER_LUNARG_core_validation"))
914     Вызывает UE_LOGF(LogHMD, Display, "Running with OpenXR validation layers, performance might be degraded.")
915     Вызывает Layers.Add("XR_APILAYER_LUNARG_core_validation")
917   Иначе
919     Вызывает UE_LOGF(LogHMD, Error, "OpenXR validation was requested, but the validation layer isn't available. Request ignored.")
924 Объявляет — auto* CVarDisableEngineAndAppRegistration = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableEngineAndAppRegistration"));
925 Объявляет — bool bDisableEngineRegistration = (CVarDisableEngineAndAppRegistration && CVarDisableEngineAndAppRegistration->GetValueOnAnyThread() != 0);
929 Объявляет — FString EngineName = bDisableEngineRegistration ? FString("") : FApp::GetEpicProductIdentifier() + FEngineVersion::Current().ToString(EVersionComponent::Minor);
930 Объявляет — FString AppName = bDisableEngineRegistration ? FString("") : FApp::GetProjectName();
932 Объявляет — XrInstanceCreateInfo Info;
933 Записывает в Info.type значение XR_TYPE_INSTANCE_CREATE_INFO
934 Записывает в Info.next значение nullptr
935 Записывает в Info.createFlags значение 0
936 Вызывает FPlatformString::Convert((UTF8CHAR*)Info.applicationInfo.applicationName, XR_MAX_APPLICATION_NAME_SIZE, *AppName, AppName.Len() + 1)
937 Записывает в Info.applicationInfo.applicationVersion значение static_cast<uint32>(BuildSettings::GetCurrentChangelist()) | (BuildSettings::IsLicenseeVersion() ? 0x80000000 : 0)
938 Вызывает FPlatformString::Convert((UTF8CHAR*)Info.applicationInfo.engineName, XR_MAX_ENGINE_NAME_SIZE, *EngineName, EngineName.Len() + 1)
939 Записывает в Info.applicationInfo.engineVersion значение (uint32)(FEngineVersion::Current().GetMinor() << 16 | FEngineVersion::Current().GetPatch())
942 Записывает в Info.applicationInfo.apiVersion значение 0
943 Записывает в Info.enabledApiLayerCount значение Layers.Num()
944 Записывает в Info.enabledApiLayerNames значение Layers.GetData()
946 Записывает в Info.enabledExtensionCount значение EnabledExtensions.Num()
947 Записывает в Info.enabledExtensionNames значение EnabledExtensions.GetData()
949 Ветка препроцессора — #if PLATFORM_ANDROID
950   Объявляет — XrInstanceCreateInfoAndroidKHR InstanceCreateInfoAndroid;
951   Записывает в InstanceCreateInfoAndroid.type значение XR_TYPE_INSTANCE_CREATE_INFO_ANDROID_KHR
952   Записывает в InstanceCreateInfoAndroid.next значение nullptr
953   Записывает в InstanceCreateInfoAndroid.applicationVM значение GNativeAndroidApp->activity->vm
954   Записывает в InstanceCreateInfoAndroid.applicationActivity значение GNativeAndroidApp->activity->clazz
955   Записывает в Info.next значение &InstanceCreateInfoAndroid
958 Если (!TryCreateInstance(Info))
960   Возвращает false
963 Если (!InitOpenXRCore(Instance))
965   Вызывает UE_LOGF(LogHMD, Log, "Failed to initialize core functions. Please check that you have a valid OpenXR runtime installed.")
966   Возвращает false
969 Объявляет — XrInstanceProperties InstanceProps = { XR_TYPE_INSTANCE_PROPERTIES, nullptr };
970 Вызывает XR_ENSURE(xrGetInstanceProperties(Instance, &InstanceProps))
971 Записывает в InstanceProps.runtimeName[XR_MAX_RUNTIME_NAME_SIZE - 1] значение 0
972 Вызывает UE_LOGF(LogHMD, Log, "Initialized OpenXR on %s runtime version %d.%d.%d", InstanceProps.runtimeName, XR_VERSION_MAJOR(InstanceProps.runtimeVersion), XR_VERSION_MINOR(InstanceProps.runtimeVersion), XR_VERSION_PATCH(InstanceProps.runtimeVersion))
974 Вызывает FGenericCrashContext::SetEngineData(TEXT("XR"), FString::Printf(TEXT("XR OpenXRHMD %hs %d.%d.%d"), InstanceProps.runtimeName, XR_VERSION_MAJOR(InstanceProps.runtimeVersion), XR_VERSION_MINOR(InstanceProps.runtimeVersion), XR_VERSION_PATCH(InstanceProps.runtimeVersion)))
976 Если (CVarCheckOpenXRInstanceConformance.GetValueOnAnyThread() && (FCStringAnsi::Strstr(InstanceProps.runtimeName, "SteamVR/OpenXR") != nullptr))
982   Объявляет — XrPath UserHeadTestPath = XR_NULL_PATH;
983   Объявляет — const XrResult StringToPathTest = xrStringToPath(Instance, "/user/head", &UserHeadTestPath);
985   Если (StringToPathTest != XR_SUCCESS)
987     Вызывает UE_LOGF(LogHMD, Warning, "Instance does not support expected usage of xrStringToPath. Instance is not viable.")
988     Возвращает false
992 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
994   Вызывает Module->PostCreateInstance(Instance)
997 Возвращает true
```

<a id="sym-719400"></a>

## FProblematicOpenXRApiLayerInfo::FProblematicOpenXRApiLayerInfo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1002 · function

```
FProblematicOpenXRApiLayerInfo::FProblematicOpenXRApiLayerInfo(const FString & String)
```

AST · строки 1002–1010

```
1004 Объявляет — FString StringCopy = String;
1005 Вызывает StringCopy.RemoveSpacesInline()
1006 Вызывает FParse::Value(*String, TEXT("Name="), Name)
1007 Вызывает FParse::Value(*String, TEXT("MinVersion="), MinVersion)
1008 Вызывает FParse::Value(*String, TEXT("MaxVersion="), MaxVersion)
1009 Вызывает FParse::Value(*String, TEXT("ExtensionAddedToFallbackWithout="), ExtensionAddedToFallbackWithout)
```

<a id="sym-719401"></a>

## FOpenXRHMDModule::TryCreateInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1017 · function

```
bool FOpenXRHMDModule::TryCreateInstance(XrInstanceCreateInfo & Info)
```

AST · строки 1017–1318

```
1020 Объявляет — XrInstanceCreateInfo LocalInfo = Info;
1022 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1024   Записывает в Info.next значение Module->OnCreateInstance(this, Info.next)
1028 Объявляет — bool bIsOpenXR1_1Enabled = true;
1029 Объявляет — bool bIsOpenXR1_0Enabled = true;
1033 Объявляет — bool bFoundValue = false;
1034 Если (GConfig->GetBool(TEXT("/Script/OpenXRHMD.OpenXRHMDSettings"), TEXT("bIsOpenXR1_1Enabled"), bFoundValue, GEngineIni))
1036   Записывает в bIsOpenXR1_1Enabled значение bFoundValue
1038 Если (GConfig->GetBool(TEXT("/Script/OpenXRHMD.OpenXRHMDSettings"), TEXT("bIsOpenXR1_0Enabled"), bFoundValue, GEngineIni))
1040   Записывает в bIsOpenXR1_0Enabled значение bFoundValue
1044 Объявляет — XrResult Result = XR_ERROR_API_VERSION_UNSUPPORTED;
1045 Если (bIsOpenXR1_1Enabled)
1047   Записывает в Info.applicationInfo.apiVersion значение XR_API_VERSION_1_1
1048   Записывает в Result значение xrCreateInstance(&Info, &Instance)
1049   Если (XR_SUCCEEDED(Result))
1051     Вызывает UE_LOGF(LogHMD, Log, "xrCreateInstance succeeded with XR_API_VERSION_1_1")
1052     Записывает в InstanceOpenXRAPIVersion значение EOpenXRAPIVersion::V_1_1
1056 Если (Result == XR_ERROR_API_VERSION_UNSUPPORTED && bIsOpenXR1_0Enabled)
1058   Записывает в Info.applicationInfo.apiVersion значение XR_API_VERSION_1_0
1059   Записывает в Result значение xrCreateInstance(&Info, &Instance)
1060   Если (XR_SUCCEEDED(Result))
1062     Вызывает UE_LOGF(LogHMD, Log, "xrCreateInstance succeeded with XR_API_VERSION_1_0")
1063     Записывает в InstanceOpenXRAPIVersion значение EOpenXRAPIVersion::V_1_0
1068 Если (Result == XR_ERROR_EXTENSION_NOT_PRESENT)
1075   Объявляет — TArray<FProblematicOpenXRApiLayerInfo> ProblematicOpenXRApiLayerInfos;
1077   Объявляет — TArray<FString> ProblematicOpenXRApiLayerInfoStrings;
1078   Вызывает GConfig->GetArray(TEXT("OpenXR"), TEXT("ProblematicOpenXRApiLayerInfos"), ProblematicOpenXRApiLayerInfoStrings, GEngineIni)
1079   Вызывает ProblematicOpenXRApiLayerInfos.Reserve(ProblematicOpenXRApiLayerInfoStrings.Num())
1080   Перебор — for (FString& Str : ProblematicOpenXRApiLayerInfoStrings)
1082     Вызывает ProblematicOpenXRApiLayerInfos.Emplace(Str)
1086   Если (ProblematicOpenXRApiLayerInfos.Num() > 0)
1089     Объявляет — TArray<const FProblematicOpenXRApiLayerInfo*> ActiveProblematicLayerInfos;
1091     Объявляет — TArray<XrApiLayerProperties> ActiveLayerProperties;
1092     Вызывает EnumerateOpenXRApiLayers(ActiveLayerProperties)
1093     Объявляет — TMap<FString, int> ActiveLayerPropertyNameMap;
1094     Цикл — for (int i = 0; i < ActiveLayerProperties.Num(); ++i)
1096       Вызывает ActiveLayerPropertyNameMap.Add(ActiveLayerProperties[i].layerName, ActiveLayerProperties[i].layerVersion)
1098     Перебор — for (const FProblematicOpenXRApiLayerInfo& ProblematicLayerInfo : ProblematicOpenXRApiLayerInfos)
1101       Если (ProblematicLayerInfo.ExtensionAddedToFallbackWithout.Len() == 0)
1103         Переходит к следующей итерации — continue;
1106       Объявляет — int* Found = ActiveLayerPropertyNameMap.Find(ProblematicLayerInfo.Name);
1107       Если (Found)
1109         Если ((ProblematicLayerInfo.MinVersion == 0 && ProblematicLayerInfo.MaxVersion == 0) || (*Found >= ProblematicLayerInfo.MinVersion && *Found <= ProblematicLayerInfo.MaxVersion))
1111           Вызывает ActiveProblematicLayerInfos.Add(&ProblematicLayerInfo)
1117     Если (ActiveProblematicLayerInfos.Num() > 0)
1119       Вызывает UE_LOGF(LogHMD, Log, "Failed to create an OpenXR instance with all of the extensions that are enabled.  The OpenXR runtime says it does not support all of those. " "We have a list of Problematic OpenXR ApiLayers that may be adding extensions that are not supported by the runtime. " "We can try disabling those extensions to see if we can find a set that the runtime will create an instance for. " "Sadly this is a combinatorial process.")
1123       Если (UE_LOG_ACTIVE(LogHMD, Log))
1125         Вызывает UE_LOGF(LogHMD, Log, "Problematic Layer Extension Information for currently active OpenXRApiLayers:")
1126         Перебор — for (const FProblematicOpenXRApiLayerInfo* LayerInfo : ActiveProblematicLayerInfos)
1128           Вызывает UE_LOGF(LogHMD, Log, "  Layer: %ls  Version: %i-%i  Extension: %ls", *LayerInfo->Name, LayerInfo->MinVersion, LayerInfo->MaxVersion, *LayerInfo->ExtensionAddedToFallbackWithout)
1133       Объявляет — TArray<const char*> ProblematicExtensionList;
1135       Объявляет — TSet<const FString*> ProblematicExtensionSet;
1136       Перебор — for (const FProblematicOpenXRApiLayerInfo* LayerInfo : ActiveProblematicLayerInfos)
1138         Вызывает ProblematicExtensionSet.Add(&(LayerInfo->ExtensionAddedToFallbackWithout))
1140       Вызывает ProblematicExtensionList.Reserve(ProblematicExtensionSet.Num())
1141       Перебор — for (const FString* ProblematicExtension : ProblematicExtensionSet)
1143         Объявляет — auto ProblematicExtensionConverter = StringCast<ANSICHAR>(**ProblematicExtension);
1144         Объявляет — const char* ProblematicExtensionCStr = ProblematicExtensionConverter.Get();
1145         Цикл — for (uint32_t i = 0; i < Info.enabledExtensionCount; ++i)
1147           Объявляет — const char* EnabledExtension = Info.enabledExtensionNames[i];
1148           Если (FCStringAnsi::Strncmp(ProblematicExtensionCStr, EnabledExtension, XR_MAX_EXTENSION_NAME_SIZE) == 0)
1150             Вызывает ProblematicExtensionList.Add(EnabledExtension)
1157       Объявляет — TArray<const char*> LocalEnabledExtensions;
1158       Вызывает LocalEnabledExtensions.Reserve(Info.enabledExtensionCount)
1159       Цикл — for (uint32_t i = 0; i < Info.enabledExtensionCount; i++)
1161         Объявляет — const char* EnabledExtension = Info.enabledExtensionNames[i];
1162         Если (!ProblematicExtensionList.Contains(EnabledExtension))
1164           Вызывает LocalEnabledExtensions.Add(EnabledExtension)
1174       Объявляет — const int StartIndex = LocalEnabledExtensions.Num();
1175       Объявляет — int32 NumProblematicExtensions = ProblematicExtensionList.Num();
1176       Вызывает check(NumProblematicExtensions < 64)
1177       Вызывает check(NumProblematicExtensions <= 3)
1178       Записывает в NumProblematicExtensions значение FMath::Min(NumProblematicExtensions, 3)
1179       Объявляет — uint64 Bitfield = (1ull << (NumProblematicExtensions)) - 1;
1180       Тело цикла — do
1182         Операция — --Bitfield
1185         Вызывает LocalEnabledExtensions.SetNum(StartIndex, EAllowShrinking::No)
1186         Цикл — for (int i = 0; i < NumProblematicExtensions; ++i)
1188           Если (((Bitfield >> i) & 1) == 1)
1190             Вызывает LocalEnabledExtensions.Add(ProblematicExtensionList[i])
1195         Записывает в LocalInfo.enabledExtensionCount значение LocalEnabledExtensions.Num()
1196         Записывает в LocalInfo.enabledExtensionNames значение LocalEnabledExtensions.GetData()
1199         Объявляет — TArray<IOpenXRExtensionPlugin*> LocalExtensionPlugins = ExtensionPlugins;
1200         Объявляет — TArray<IOpenXRExtensionPlugin*> LocallyDisabledExtensionPlugins;
1201         Цикл — for (int i = LocalExtensionPlugins.Num() - 1; i >= 0 ; --i)
1203           Объявляет — IOpenXRExtensionPlugin* ExtensionPlugin = LocalExtensionPlugins[i];
1205           Объявляет — TArray<const ANSICHAR*> RequiredExtensions;
1206           Если (!ExtensionPlugin->GetRequiredExtensions(RequiredExtensions))
1208             Вызывает UE_LOGF(LogHMD, Error, "Could not get required OpenXR extensions.")
1209             Возвращает false
1211           Объявляет — bool bAllRequiredAreEnabled = true;
1212           Перебор — for (const ANSICHAR* Required : RequiredExtensions)
1214             Если (!LocalEnabledExtensions.Contains(Required))
1216               Записывает в bAllRequiredAreEnabled значение false
1217               Вызывает LocallyDisabledExtensionPlugins.Add(ExtensionPlugin)
1218               Выходит из ближайшего цикла или switch — break;
1221           Если (!bAllRequiredAreEnabled)
1223             Вызывает LocalExtensionPlugins.RemoveAt(i)
1228         Если (UE_LOG_ACTIVE(LogHMD, Log))
1230           Вызывает UE_LOGF(LogHMD, Log, "Attempting to create OpenXR instance with some extensions disabled. The following extensions were enabled:")
1231           Перебор — for (const char* Extension : EnabledExtensions)
1233             Вызывает UE_LOGF(LogHMD, Log, "- %s", Extension)
1235           Вызывает UE_LOGF(LogHMD, Log, "The following Extensions were disabled because of the ProblematicOpenXRApiLayerInfos:")
1236           Цикл — for (int i = 0; i < NumProblematicExtensions; ++i)
1238             Если (((Bitfield >> i) & 1) == 0)
1240               Вызывает UE_LOGF(LogHMD, Log, "- %s", ProblematicExtensionList[i])
1243           Вызывает UE_LOGF(LogHMD, Log, "The following OpenXRExtensionPlugins were disabled because we disabled some or all of their required extensions:")
1244           Перебор — for (IOpenXRExtensionPlugin* DisabledPlugin : LocallyDisabledExtensionPlugins)
1246             Вызывает UE_LOGF(LogHMD, Log, "- %ls", *DisabledPlugin->GetDisplayName())
1251         Перебор — for (IOpenXRExtensionPlugin* Module : LocalExtensionPlugins)
1253           Записывает в LocalInfo.next значение Module->OnCreateInstance(this, LocalInfo.next)
1255         Объявляет — XrResult Result2 = xrCreateInstance(&LocalInfo, &Instance);
1256         Если (XR_SUCCEEDED(Result2))
1258           Если (UE_LOG_ACTIVE(LogHMD, Log))
1260             Вызывает UE_LOGF(LogHMD, Log, "Successfully created OpenXR Instance with the following Extensions disabled because of the ProblematicOpenXRApiLayerInfos:")
1261             Цикл — for (int i = 0; i < NumProblematicExtensions; ++i)
1263               Если (((Bitfield >> i) & 1) == 0)
1265                 Вызывает UE_LOGF(LogHMD, Log, "- %ls", StringCast<TCHAR>(ProblematicExtensionList[i]).Get())
1271           Записывает в Info значение LocalInfo
1272           Записывает в EnabledExtensions значение LocalEnabledExtensions
1273           Записывает в ExtensionPlugins значение LocalExtensionPlugins
1274           Возвращает true
1276         Иначе
1278           Вызывает UE_LOGF(LogHMD, Log, "Failed to create an OpenXR instance with some extensions disabled. Result is %ls.", OpenXRResultToString(Result))
1180       Условие продолжения — (Bitfield > 0)
1282       Вызывает UE_LOGF(LogHMD, Log, "We did not find a combination of extensions that works using the ProblematicOpenXRApiLayerInfos.  Instance creation always failed.")
1287 Если (XR_FAILED(Result))
1289   Вызывает UE_LOGF(LogHMD, Warning, "Failed to create an OpenXR instance, result is %ls. Please check if you have an OpenXR runtime installed.", OpenXRResultToString(Result))
1290   Вызывает UE_LOGF(LogHMD, Warning, "The following OpenXR API versions were enabled (see project settings:plugins:OpenXR):")
1291   Если (bIsOpenXR1_1Enabled)
1293     Вызывает UE_LOGF(LogHMD, Warning, "- 1.1")
1295   Если (bIsOpenXR1_0Enabled)
1297     Вызывает UE_LOGF(LogHMD, Warning, "- 1.0")
1299   Вызывает UE_LOGF(LogHMD, Warning, "The following extensions were enabled:")
1300   Перебор — for (const char* Extension : EnabledExtensions)
1302     Вызывает UE_LOGF(LogHMD, Warning, "- %s", Extension)
1304   Вызывает UE_LOGF(LogHMD, Warning, "The following layers were enumerated:")
1305   Объявляет — TArray<XrApiLayerProperties> EnumeratedLayers;
1306   Вызывает EnumerateOpenXRApiLayers(EnumeratedLayers)
1307   Перебор — for (XrApiLayerProperties& Layer : EnumeratedLayers)
1309     Вызывает UE_LOGF(LogHMD, Warning, "- %s", Layer.layerName)
1312   Возвращает false
1315 Вызывает UE_LOGF(LogHMD, Log, "xrCreateInstance created: %llu", Instance)
1317 Возвращает true
```

<a id="sym-719402"></a>

## FOpenXRHMDModule::GetSystemId

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1320 · function

```
XrSystemId FOpenXRHMDModule::GetSystemId() const
```

AST · строки 1320–1346

```
1322 Объявляет — XrSystemId System = XR_NULL_SYSTEM_ID;
1324 Объявляет — XrSystemGetInfo SystemInfo;
1325 Записывает в SystemInfo.type значение XR_TYPE_SYSTEM_GET_INFO
1326 Записывает в SystemInfo.next значение nullptr
1327 Записывает в SystemInfo.formFactor значение XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY
1328 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1330   Записывает в SystemInfo.next значение Module->OnGetSystem(Instance, SystemInfo.next)
1333 Объявляет — XrResult Result = xrGetSystem(Instance, &SystemInfo, &System);
1334 Если (XR_FAILED(Result))
1336   Вызывает UE_LOGF(LogHMD, VeryVerbose, "Failed to get an OpenXR system, result is %ls", OpenXRResultToString(Result))
1337   Возвращает XR_NULL_SYSTEM_ID
1340 Перебор — for (IOpenXRExtensionPlugin* Module : ExtensionPlugins)
1342   Вызывает Module->PostGetSystem(Instance, System)
1345 Возвращает System
```

<a id="sym-719403"></a>

## FOpenXRHMDModule::ResolvePathToName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1348 · function

```
FName FOpenXRHMDModule::ResolvePathToName(XrPath Path)
```

AST · строки 1348–1378

```
1351 Объявляет — FReadScopeLock Lock(NameMutex);
1352 Объявляет — FName* FoundName = PathToName.Find(Path);
1353 Если (FoundName)
1356   Возвращает *FoundName
1360 Объявляет — uint32 PathCount = 0;
1361 Объявляет — char PathChars[XR_MAX_PATH_LENGTH];
1362 Объявляет — XrResult Result = xrPathToString(Instance, Path, XR_MAX_PATH_LENGTH, &PathCount, PathChars);
1363 Вызывает check(XR_SUCCEEDED(Result))
1364 Если (Result == XR_SUCCESS)
1367   Объявляет — FName Name(PathCount - 1, PathChars);
1369   Объявляет — FWriteScopeLock Lock(NameMutex);
1370   Вызывает PathToName.Add(Path, Name)
1371   Вызывает NameToPath.Add(Name, Path)
1372   Возвращает Name
1374 Иначе
1376   Возвращает NAME_None
```

<a id="sym-719404"></a>

## FOpenXRHMDModule::ResolveNameToPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1380 · function

```
XrPath FOpenXRHMDModule::ResolveNameToPath(FName Name)
```

AST · строки 1380–1407

```
1383 Объявляет — FReadScopeLock Lock(NameMutex);
1384 Объявляет — XrPath* FoundPath = NameToPath.Find(Name);
1385 Если (FoundPath)
1388   Возвращает *FoundPath
1392 Объявляет — XrPath Path = XR_NULL_PATH;
1393 Объявляет — FString PathString = Name.ToString();
1394 Объявляет — XrResult Result = xrStringToPath(Instance, StringCast<ANSICHAR>(*PathString).Get(), &Path);
1395 Вызывает check(XR_SUCCEEDED(Result))
1396 Если (Result == XR_SUCCESS)
1398   Объявляет — FWriteScopeLock Lock(NameMutex);
1399   Вызывает PathToName.Add(Path, Name)
1400   Вызывает NameToPath.Add(Name, Path)
1401   Возвращает Path
1403 Иначе
1405   Возвращает XR_NULL_PATH
```

<a id="sym-719405"></a>

## FOpenXRHMDModule::GetAudioInputDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1409 · function

```
FString FOpenXRHMDModule::GetAudioInputDevice()
```

AST · строки 1409–1412

```
1411 Возвращает OculusAudioInputDevice
```

<a id="sym-719406"></a>

## FOpenXRHMDModule::GetAudioOutputDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.cpp, строка 1414 · function

```
FString FOpenXRHMDModule::GetAudioOutputDevice()
```

AST · строки 1414–1417

```
1416 Возвращает OculusAudioOutputDevice
```

<a id="sym-719407"></a>

## FOpenXRHMDModule::FOpenXRHMDModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 16 · prototype

```
FOpenXRHMDModule::FOpenXRHMDModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-719408"></a>

## FOpenXRHMDModule::~FOpenXRHMDModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 17 · prototype

```
FOpenXRHMDModule::~FOpenXRHMDModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719378)

<a id="sym-719409"></a>

## FOpenXRHMDModule::CreateTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 20 · prototype

```
TSharedPtr<class IXRTrackingSystem,ESPMode::ThreadSafe> FOpenXRHMDModule::CreateTrackingSystem()
```

[Разбор связанной реализации](symbols-0720.md#sym-719379)

Комментарий исходника

```
IHeadMountedDisplayModule implementation
```

<a id="sym-719410"></a>

## FOpenXRHMDModule::GetVulkanExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 21 · prototype

```
TSharedPtr<class IHeadMountedDisplayVulkanExtensions,ESPMode::ThreadSafe> FOpenXRHMDModule::GetVulkanExtensions()
```

[Разбор связанной реализации](symbols-0720.md#sym-719384)

<a id="sym-719411"></a>

## FOpenXRHMDModule::GetGraphicsAdapterLuid

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 22 · prototype

```
uint64 FOpenXRHMDModule::GetGraphicsAdapterLuid()
```

[Разбор связанной реализации](symbols-0720.md#sym-719383)

<a id="sym-719412"></a>

## FOpenXRHMDModule::GetAudioInputDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 23 · prototype

```
FString FOpenXRHMDModule::GetAudioInputDevice()
```

[Разбор связанной реализации](symbols-0720.md#sym-719405)

<a id="sym-719413"></a>

## FOpenXRHMDModule::GetAudioOutputDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 24 · prototype

```
FString FOpenXRHMDModule::GetAudioOutputDevice()
```

[Разбор связанной реализации](symbols-0720.md#sym-719406)

<a id="sym-719414"></a>

## FOpenXRHMDModule::GetModuleKeyName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 26 · function

```
FString FOpenXRHMDModule::GetModuleKeyName() const
```

AST · строки 26–29

```
28 Возвращает FString(TEXT("OpenXRHMD"))
```

<a id="sym-719415"></a>

## FOpenXRHMDModule::GetModuleAliases

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 31 · function

```
void FOpenXRHMDModule::GetModuleAliases(TArray<FString> & AliasesOut) const
```

AST · строки 31–34

```
33 Вызывает AliasesOut.Add(TEXT("OpenXR"))
```

<a id="sym-719416"></a>

## FOpenXRHMDModule::PreInit

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 36 · prototype

```
bool FOpenXRHMDModule::PreInit()
```

[Разбор связанной реализации](symbols-0720.md#sym-719380)

<a id="sym-719417"></a>

## FOpenXRHMDModule::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 37 · prototype

```
void FOpenXRHMDModule::StartupModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719381)

<a id="sym-719418"></a>

## FOpenXRHMDModule::ShutdownModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 38 · prototype

```
void FOpenXRHMDModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719382)

<a id="sym-719419"></a>

## FOpenXRHMDModule::IsHMDConnected

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 40 · function

```
bool FOpenXRHMDModule::IsHMDConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-719420"></a>

## FOpenXRHMDModule::GetDeviceSystemName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 41 · prototype

```
FString FOpenXRHMDModule::GetDeviceSystemName()
```

[Разбор связанной реализации](symbols-0720.md#sym-719385)

<a id="sym-719421"></a>

## FOpenXRHMDModule::IsStandaloneStereoOnlyDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 42 · prototype

```
bool FOpenXRHMDModule::IsStandaloneStereoOnlyDevice()
```

[Разбор связанной реализации](symbols-0720.md#sym-719386)

<a id="sym-719422"></a>

## FOpenXRHMDModule::IsExtensionAvailable

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 45 · function

```
bool FOpenXRHMDModule::IsExtensionAvailable(const FString & Name) const
```

Возвращает результат AvailableExtensions.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает AvailableExtensions.Contains(Name)
```

<a id="sym-719423"></a>

## FOpenXRHMDModule::IsExtensionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 46 · function

```
bool FOpenXRHMDModule::IsExtensionEnabled(const FString & Name) const
```

Возвращает результат EnabledExtensions.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает EnabledExtensions.Contains(Name)
```

<a id="sym-719424"></a>

## FOpenXRHMDModule::IsLayerAvailable

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 47 · function

```
bool FOpenXRHMDModule::IsLayerAvailable(const FString & Name) const
```

Возвращает результат EnabledLayers.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает EnabledLayers.Contains(Name)
```

<a id="sym-719425"></a>

## FOpenXRHMDModule::IsLayerEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 48 · function

```
bool FOpenXRHMDModule::IsLayerEnabled(const FString & Name) const
```

Возвращает результат EnabledLayers.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает EnabledLayers.Contains(Name)
```

<a id="sym-719426"></a>

## FOpenXRHMDModule::GetInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 49 · function

```
XrInstance FOpenXRHMDModule::GetInstance() const
```

AST · строки 49–49

```
49 Возвращает Instance
```

<a id="sym-719427"></a>

## FOpenXRHMDModule::GetSystemId

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 50 · prototype

```
XrSystemId FOpenXRHMDModule::GetSystemId() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719402)

<a id="sym-719428"></a>

## FOpenXRHMDModule::ResolvePathToName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 52 · prototype

```
FName FOpenXRHMDModule::ResolvePathToName(XrPath Path)
```

[Разбор связанной реализации](symbols-0720.md#sym-719403)

<a id="sym-719429"></a>

## FOpenXRHMDModule::ResolveNameToPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 53 · prototype

```
XrPath FOpenXRHMDModule::ResolveNameToPath(FName Name)
```

[Разбор связанной реализации](symbols-0720.md#sym-719404)

<a id="sym-719430"></a>

## FOpenXRHMDModule::EnumerateExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 76 · prototype

```
bool FOpenXRHMDModule::EnumerateExtensions()
```

[Разбор связанной реализации](symbols-0720.md#sym-719387)

<a id="sym-719431"></a>

## FOpenXRHMDModule::EnumerateLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 77 · prototype

```
bool FOpenXRHMDModule::EnumerateLayers()
```

[Разбор связанной реализации](symbols-0720.md#sym-719388)

<a id="sym-719432"></a>

## FOpenXRHMDModule::InitRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 78 · prototype

```
bool FOpenXRHMDModule::InitRenderBridge()
```

[Разбор связанной реализации](symbols-0720.md#sym-719392)

<a id="sym-719433"></a>

## FOpenXRHMDModule::InitInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 79 · prototype

```
bool FOpenXRHMDModule::InitInstance()
```

[Разбор связанной реализации](symbols-0720.md#sym-719399)

<a id="sym-719434"></a>

## FOpenXRHMDModule::TryCreateInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 80 · prototype

```
bool FOpenXRHMDModule::TryCreateInstance(XrInstanceCreateInfo & Info)
```

[Разбор связанной реализации](symbols-0720.md#sym-719401)

<a id="sym-719435"></a>

## FOpenXRHMDModule::GetDefaultLoader

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 81 · prototype

```
PFN_xrGetInstanceProcAddr FOpenXRHMDModule::GetDefaultLoader()
```

[Разбор связанной реализации](symbols-0720.md#sym-719393)

<a id="sym-719436"></a>

## FOpenXRHMDModule::GetRequiredExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 82 · prototype

```
bool FOpenXRHMDModule::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0720.md#sym-719394)

<a id="sym-719437"></a>

## FOpenXRHMDModule::GetOptionalExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMDModule.h, строка 83 · prototype

```
bool FOpenXRHMDModule::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0720.md#sym-719395)

<a id="sym-719438"></a>

## FOpenXRLayer::GetRightViewportSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 10 · function

```
FIntRect FOpenXRLayer::GetRightViewportSize() const
```

AST · строки 10–14

```
12 Объявляет — FBox2D Viewport(RightEye.SwapchainSize * Desc.UVRect.Min, RightEye.SwapchainSize * Desc.UVRect.Max);
13 Возвращает FIntRect(Viewport.Min.IntPoint(), Viewport.Max.IntPoint())
```

<a id="sym-719439"></a>

## FOpenXRLayer::GetLeftViewportSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 16 · function

```
FIntRect FOpenXRLayer::GetLeftViewportSize() const
```

AST · строки 16–20

```
18 Объявляет — FBox2D Viewport(LeftEye.SwapchainSize * Desc.UVRect.Min, LeftEye.SwapchainSize * Desc.UVRect.Max);
19 Возвращает FIntRect(Viewport.Min.IntPoint(), Viewport.Max.IntPoint())
```

<a id="sym-719440"></a>

## FOpenXRLayer::GetRightQuadSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 22 · function

```
FVector2D FOpenXRLayer::GetRightQuadSize() const
```

AST · строки 22–30

```
24 Если (Desc.Flags & IStereoLayers::LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO)
26   Объявляет — float AspectRatio = RightEye.SwapchainSize.Y / RightEye.SwapchainSize.X;
27   Возвращает FVector2D(Desc.QuadSize.X, Desc.QuadSize.X * AspectRatio)
29 Возвращает Desc.QuadSize
```

<a id="sym-719441"></a>

## FOpenXRLayer::GetLeftQuadSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 32 · function

```
FVector2D FOpenXRLayer::GetLeftQuadSize() const
```

AST · строки 32–40

```
34 Если (Desc.Flags & IStereoLayers::LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO)
36   Объявляет — float AspectRatio = LeftEye.SwapchainSize.Y / LeftEye.SwapchainSize.X;
37   Возвращает FVector2D(Desc.QuadSize.X, Desc.QuadSize.X * AspectRatio)
39 Возвращает Desc.QuadSize
```

<a id="sym-719442"></a>

## FOpenXRLayer::CreateOpenXRLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 41 · function

```
TArray<FXrCompositionLayerUnion> FOpenXRLayer::CreateOpenXRLayer(FTransform InvTrackingToWorld,float WorldToMeters,XrSpace Space,EOpenXRLayerCreationFlags CreationFlags) const
```

AST · строки 41–75

```
43 Объявляет — TArray<FXrCompositionLayerUnion> Headers;
45 Объявляет — const bool bNoAlpha = Desc.Flags & IStereoLayers::LAYER_FLAG_TEX_NO_ALPHA_CHANNEL;
46 Объявляет — const bool bIsStereo = LeftEye.Texture.IsValid();
47 Объявляет — FTransform PositionTransform = Desc.PositionType == IStereoLayers::ELayerType::WorldLocked ? InvTrackingToWorld : FTransform::Identity;
50 Если (Desc.HasShape<FQuadLayer>())
52   Вызывает CreateOpenXRQuadLayer(bIsStereo, bNoAlpha, PositionTransform, WorldToMeters, Space, Headers)
54 Иначе
54   Если (Desc.HasShape<FCylinderLayer>())
56     Вызывает CreateOpenXRCylinderLayer(bIsStereo, bNoAlpha, PositionTransform, WorldToMeters, Space, Headers)
58   Иначе
58     Если (Desc.HasShape<FEquirectLayer>())
60       Если (EnumHasAllFlags(CreationFlags, EOpenXRLayerCreationFlags::EquirectLayer2Supported))
62         Вызывает CreateOpenXREquirect2Layer(bIsStereo, bNoAlpha, PositionTransform, WorldToMeters, Space, Headers)
64       Иначе
66         Вызывает CreateOpenXREquirectLayer(bIsStereo, bNoAlpha, PositionTransform, WorldToMeters, Space, Headers)
69     Иначе
69       Если (Desc.HasShape<FCubemapLayer>())
71         Вызывает CreateOpenXRCubemapLayer(bIsStereo, bNoAlpha, PositionTransform, WorldToMeters, Space, Headers)
74 Возвращает Headers
```

<a id="sym-719443"></a>

## FOpenXRLayer::ApplyCompositionDepthTestLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 77 · function

```
void FOpenXRLayer::ApplyCompositionDepthTestLayer(TArray<FXrCompositionLayerUnion> & Headers,EOpenXRLayerCreationFlags LayerCreationFlags,TArray<XrCompositionLayerDepthTestFB> & InCompositionDepthTestLayers) const
```

AST · строки 77–96

```
79 Объявляет — const bool bUseDepthTest = EnumHasAllFlags((IStereoLayers::ELayerFlags)Desc.Flags, IStereoLayers::LAYER_FLAG_SUPPORT_DEPTH) && EnumHasAllFlags(LayerCreationFlags, EOpenXRLayerCreationFlags::DepthTestSupported);
83 Если (bUseDepthTest)
85   Перебор — for (FXrCompositionLayerUnion& Header : Headers)
87     Вызывает InCompositionDepthTestLayers.AddUninitialized()
88     Объявляет — XrCompositionLayerDepthTestFB& LayerDepthTest = InCompositionDepthTestLayers.Last();
89     Записывает в LayerDepthTest.type значение XR_TYPE_COMPOSITION_LAYER_DEPTH_TEST_FB
90     Записывает в LayerDepthTest.next значение Header.Header.next
91     Записывает в LayerDepthTest.depthMask значение true
92     Записывает в LayerDepthTest.compareOp значение XR_COMPARE_OP_LESS_FB
93     Записывает в Header.Header.next значение &LayerDepthTest
```

<a id="sym-719444"></a>

## FOpenXRLayer::GetNumHeaders

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 98 · function

```
int32 FOpenXRLayer::GetNumHeaders() const
```

AST · строки 98–103

```
100 Объявляет — const bool bHasRightEye = RightEye.Swapchain.IsValid();
101 Объявляет — const bool bHasLeftEye = LeftEye.Swapchain.IsValid();
102 Возвращает bHasRightEye && bHasLeftEye ? 2 : bHasRightEye || bHasLeftEye ? 1 : 0
```

<a id="sym-719445"></a>

## FOpenXRLayer::CreateOpenXRCylinderLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 105 · function

```
void FOpenXRLayer::CreateOpenXRCylinderLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

AST · строки 105–135

```
107 Объявляет — XrCompositionLayerCylinderKHR Cylinder = { XR_TYPE_COMPOSITION_LAYER_CYLINDER_KHR, /*next*/ nullptr };
108 Записывает в Cylinder.layerFlags значение bNoAlpha ? 0 : XR_COMPOSITION_LAYER_UNPREMULTIPLIED_ALPHA_BIT | XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT
109 Записывает в Cylinder.space значение Space
110 Записывает в Cylinder.subImage.imageArrayIndex значение 0
111 Записывает в Cylinder.pose значение ToXrPose(Desc.Transform * PositionTransform, WorldToMeters)
113 Объявляет — const FCylinderLayer& CylinderProps = Desc.GetShape<FCylinderLayer>();
114 Записывает в Cylinder.radius значение FMath::Abs(CylinderProps.Radius / WorldToMeters)
115 Записывает в Cylinder.centralAngle значение FMath::Min((float)(2.0f * PI), FMath::Abs(CylinderProps.OverlayArc / CylinderProps.Radius))
116 Записывает в Cylinder.aspectRatio значение FMath::Abs(CylinderProps.OverlayArc / CylinderProps.Height)
118 Объявляет — FXrCompositionLayerUnion LayerUnion;
119 Записывает в LayerUnion.Cylinder значение Cylinder
121 Если (RightEye.Swapchain.IsValid())
123   Записывает в LayerUnion.Cylinder.eyeVisibility значение bIsStereo ? XR_EYE_VISIBILITY_RIGHT : XR_EYE_VISIBILITY_BOTH
124   Записывает в LayerUnion.Cylinder.subImage.imageRect значение ToXrRect(GetRightViewportSize())
125   Записывает в LayerUnion.Cylinder.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(RightEye.Swapchain.Get())->GetHandle()
126   Вызывает Headers.Add(LayerUnion)
128 Если (LeftEye.Swapchain.IsValid())
130   Записывает в LayerUnion.Cylinder.eyeVisibility значение XR_EYE_VISIBILITY_LEFT
131   Записывает в LayerUnion.Cylinder.subImage.imageRect значение ToXrRect(GetLeftViewportSize())
132   Записывает в LayerUnion.Cylinder.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(LeftEye.Swapchain.Get())->GetHandle()
133   Вызывает Headers.Add(LayerUnion)
```

<a id="sym-719446"></a>

## FOpenXRLayer::CreateOpenXRQuadLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 137 · function

```
void FOpenXRLayer::CreateOpenXRQuadLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

AST · строки 137–169

```
139 Объявляет — XrCompositionLayerQuad Quad = { XR_TYPE_COMPOSITION_LAYER_QUAD, nullptr };
140 Записывает в Quad.layerFlags значение bNoAlpha ? 0 : XR_COMPOSITION_LAYER_UNPREMULTIPLIED_ALPHA_BIT | XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT
142 Записывает в Quad.space значение Space
143 Записывает в Quad.subImage.imageArrayIndex значение 0
144 Записывает в Quad.pose значение ToXrPose(Desc.Transform * PositionTransform, WorldToMeters)
147 Объявляет — const FVector2D LayerComponentScaler(Desc.Transform.GetScale3D().Y, Desc.Transform.GetScale3D().Z);
149 Объявляет — FXrCompositionLayerUnion LayerUnion;
150 Записывает в LayerUnion.Quad значение Quad
153 Если (RightEye.Swapchain.IsValid())
155   Записывает в LayerUnion.Quad.eyeVisibility значение bIsStereo ? XR_EYE_VISIBILITY_RIGHT : XR_EYE_VISIBILITY_BOTH
156   Записывает в LayerUnion.Quad.subImage.imageRect значение ToXrRect(GetRightViewportSize())
157   Записывает в LayerUnion.Quad.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(RightEye.Swapchain.Get())->GetHandle()
158   Записывает в LayerUnion.Quad.size значение ToXrExtent2D(GetRightQuadSize() * LayerComponentScaler, WorldToMeters)
159   Вызывает Headers.Add(LayerUnion)
161 Если (LeftEye.Swapchain.IsValid())
163   Записывает в LayerUnion.Quad.eyeVisibility значение XR_EYE_VISIBILITY_LEFT
164   Записывает в LayerUnion.Quad.subImage.imageRect значение ToXrRect(GetLeftViewportSize())
165   Записывает в LayerUnion.Quad.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(LeftEye.Swapchain.Get())->GetHandle()
166   Записывает в LayerUnion.Quad.size значение ToXrExtent2D(GetLeftQuadSize() * LayerComponentScaler, WorldToMeters)
167   Вызывает Headers.Add(LayerUnion)
```

<a id="sym-719447"></a>

## FOpenXRLayer::SetupEquirect2

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 171 · function

```
void FOpenXRLayer::SetupEquirect2(FVector2D UVScale,FVector2D UVBias,FVector2D UVPosition,FVector2D UVSize,FTransform PositionTransform,float WorldToMeters,XrCompositionLayerEquirect2KHR & Equirect2) const
```

AST · строки 171–186

```
173 Объявляет — const FVector2D AdjustedPosition = FVector2D( (-UVBias.X + UVPosition.X) / UVScale.X, (-UVBias.Y + UVPosition.Y) / UVScale.Y);
176 Объявляет — const FVector2D AdjustedSize = FVector2D(UVSize.X / UVScale.X, UVSize.Y / UVScale.Y);
178 Объявляет — const float CentralHorizontalAngle = (UE_PI * 2.0f) * AdjustedSize.X;
179 Объявляет — const float UpperVerticalAngle = (UE_PI / 2.0f) - ((1.0f - AdjustedPosition.Y - AdjustedSize.Y) * UE_PI);
180 Объявляет — const float LowerVerticalAngle = (-UE_PI / 2.0f) + (AdjustedPosition.Y * UE_PI);
182 Записывает в Equirect2.centralHorizontalAngle значение CentralHorizontalAngle
183 Записывает в Equirect2.upperVerticalAngle значение UpperVerticalAngle
184 Записывает в Equirect2.lowerVerticalAngle значение LowerVerticalAngle
185 Записывает в Equirect2.pose значение ToXrPose(Desc.Transform * PositionTransform, WorldToMeters)
```

<a id="sym-719448"></a>

## FOpenXRLayer::CreateOpenXREquirect2Layer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 188 · function

```
void FOpenXRLayer::CreateOpenXREquirect2Layer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

AST · строки 188–238

```
190 Объявляет — const FEquirectLayer& EquirectProps = Desc.GetShape<FEquirectLayer>();
192 Объявляет — XrCompositionLayerEquirect2KHR Equirect2 = { XR_TYPE_COMPOSITION_LAYER_EQUIRECT2_KHR, nullptr };
193 Записывает в Equirect2.layerFlags значение bNoAlpha ? 0 : XR_COMPOSITION_LAYER_UNPREMULTIPLIED_ALPHA_BIT | XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT
198 Записывает в Equirect2.space значение Space
199 Записывает в Equirect2.subImage.imageArrayIndex значение 0
200 Записывает в Equirect2.radius значение FMath::Abs(EquirectProps.Radius / WorldToMeters)
201 Объявляет — FXrCompositionLayerUnion LayerUnion;
203 Если (RightEye.Swapchain.IsValid())
205   Объявляет — const FVector2D Size = EquirectProps.RightUVRect.Max - EquirectProps.RightUVRect.Min;
206   Вызывает SetupEquirect2(EquirectProps.RightScale, EquirectProps.RightBias, EquirectProps.RightUVRect.Min, Size, PositionTransform, WorldToMeters, Equirect2)
214   Записывает в LayerUnion.Equirect2 значение Equirect2
215   Записывает в LayerUnion.Equirect2.eyeVisibility значение bIsStereo ? XR_EYE_VISIBILITY_RIGHT : XR_EYE_VISIBILITY_BOTH
216   Записывает в LayerUnion.Equirect2.subImage.imageRect значение ToXrRect(GetRightViewportSize())
217   Записывает в LayerUnion.Equirect2.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(RightEye.Swapchain.Get())->GetHandle()
218   Вызывает Headers.Add(LayerUnion)
221 Если (LeftEye.Swapchain.IsValid())
223   Объявляет — const FVector2D Size = EquirectProps.LeftUVRect.Max - EquirectProps.LeftUVRect.Min;
224   Вызывает SetupEquirect2(EquirectProps.LeftScale, EquirectProps.LeftBias, EquirectProps.LeftUVRect.Min, Size, PositionTransform, WorldToMeters, Equirect2)
232   Записывает в LayerUnion.Equirect2 значение Equirect2
233   Записывает в LayerUnion.Equirect2.eyeVisibility значение XR_EYE_VISIBILITY_LEFT
234   Записывает в LayerUnion.Equirect2.subImage.imageRect значение ToXrRect(GetLeftViewportSize())
235   Записывает в LayerUnion.Equirect2.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(LeftEye.Swapchain.Get())->GetHandle()
236   Вызывает Headers.Add(LayerUnion)
```

<a id="sym-719449"></a>

## FOpenXRLayer::CreateOpenXREquirectLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 240 · function

```
void FOpenXRLayer::CreateOpenXREquirectLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

AST · строки 240–278

```
242 Объявляет — XrCompositionLayerEquirectKHR Equirect = { XR_TYPE_COMPOSITION_LAYER_EQUIRECT_KHR, nullptr };
243 Записывает в Equirect.layerFlags значение bNoAlpha ? 0 : XR_COMPOSITION_LAYER_UNPREMULTIPLIED_ALPHA_BIT | XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT
245 Записывает в Equirect.space значение Space
246 Записывает в Equirect.subImage.imageArrayIndex значение 0
247 Записывает в Equirect.pose значение ToXrPose(Desc.Transform * PositionTransform, WorldToMeters)
249 Объявляет — const FEquirectLayer& EquirectProps = Desc.GetShape<FEquirectLayer>();
254 Записывает в Equirect.radius значение FMath::Abs(EquirectProps.Radius / WorldToMeters)
256 Объявляет — FXrCompositionLayerUnion LayerUnion;
257 Записывает в LayerUnion.Equirect значение Equirect
260 Если (RightEye.Swapchain.IsValid())
262   Записывает в LayerUnion.Equirect.eyeVisibility значение bIsStereo ? XR_EYE_VISIBILITY_RIGHT : XR_EYE_VISIBILITY_BOTH
263   Записывает в LayerUnion.Equirect.subImage.imageRect значение ToXrRect(GetRightViewportSize())
264   Записывает в LayerUnion.Equirect.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(RightEye.Swapchain.Get())->GetHandle()
265   Записывает в LayerUnion.Equirect.scale значение ToXrVector2f(EquirectProps.RightScale)
266   Записывает в LayerUnion.Equirect.bias значение ToXrVector2f(EquirectProps.RightBias)
267   Вызывает Headers.Add(LayerUnion)
269 Если (LeftEye.Swapchain.IsValid())
271   Записывает в LayerUnion.Equirect.eyeVisibility значение XR_EYE_VISIBILITY_LEFT
272   Записывает в LayerUnion.Equirect.subImage.imageRect значение ToXrRect(GetLeftViewportSize())
273   Записывает в LayerUnion.Equirect.subImage.swapchain значение static_cast<FOpenXRSwapchain*>(LeftEye.Swapchain.Get())->GetHandle()
274   Записывает в LayerUnion.Equirect.scale значение ToXrVector2f(EquirectProps.LeftScale)
275   Записывает в LayerUnion.Equirect.bias значение ToXrVector2f(EquirectProps.LeftBias)
276   Вызывает Headers.Add(LayerUnion)
```

<a id="sym-719450"></a>

## FOpenXRLayer::CreateOpenXRCubemapLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.cpp, строка 280 · function

```
void FOpenXRLayer::CreateOpenXRCubemapLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

AST · строки 280–305

```
282 Объявляет — XrCompositionLayerCubeKHR Cube = { XR_TYPE_COMPOSITION_LAYER_CUBE_KHR, nullptr };
283 Записывает в Cube.layerFlags значение bNoAlpha ? 0 : XR_COMPOSITION_LAYER_UNPREMULTIPLIED_ALPHA_BIT | XR_COMPOSITION_LAYER_BLEND_TEXTURE_SOURCE_ALPHA_BIT
284 Записывает в Cube.space значение Space
285 Записывает в Cube.imageArrayIndex значение 0
286 Записывает в Cube.orientation значение ToXrPose(Desc.Transform * PositionTransform, WorldToMeters).orientation
288 Объявляет — const FVector2D LayerComponentScaler(Desc.Transform.GetScale3D().Y, Desc.Transform.GetScale3D().Z);
290 Объявляет — FXrCompositionLayerUnion LayerUnion;
291 Записывает в LayerUnion.Cube значение Cube
293 Если (RightEye.Swapchain.IsValid())
295   Записывает в LayerUnion.Cube.eyeVisibility значение bIsStereo ? XR_EYE_VISIBILITY_RIGHT : XR_EYE_VISIBILITY_BOTH
296   Записывает в LayerUnion.Cube.swapchain значение static_cast<FOpenXRSwapchain*>(RightEye.Swapchain.Get())->GetHandle()
297   Вызывает Headers.Add(LayerUnion)
299 Если (LeftEye.Swapchain.IsValid())
301   Записывает в LayerUnion.Cube.eyeVisibility значение XR_EYE_VISIBILITY_LEFT
302   Записывает в LayerUnion.Cube.swapchain значение static_cast<FOpenXRSwapchain*>(LeftEye.Swapchain.Get())->GetHandle()
303   Вызывает Headers.Add(LayerUnion)
```

<a id="sym-719451"></a>

## FOpenXRLayer::FPerEyeTextureData::ConfigureSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 23 · prototype

```
void FOpenXRLayer::FPerEyeTextureData::ConfigureSwapchain(XrSession Session,class FOpenXRRenderBridge * RenderBridge,FTextureRHIRef Texture,bool bStaticSwapchain)
```

[Разбор связанной реализации](symbols-0720.md#sym-719111)

<a id="sym-719452"></a>

## FOpenXRLayer::FOpenXRLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 34 · function

```
FOpenXRLayer::FOpenXRLayer(const IStereoLayers::FLayerDesc & InLayerDesc)
```

AST · строки 34–36

```
35 Инициализирует — : Desc(InLayerDesc)
36 Пустое тело функции.
```

<a id="sym-719453"></a>

## FOpenXRLayer::GetRightViewportSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 38 · prototype

```
FIntRect FOpenXRLayer::GetRightViewportSize() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719438)

<a id="sym-719454"></a>

## FOpenXRLayer::GetRightQuadSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 39 · prototype

```
FVector2D FOpenXRLayer::GetRightQuadSize() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719440)

<a id="sym-719455"></a>

## FOpenXRLayer::GetLeftViewportSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 41 · prototype

```
FIntRect FOpenXRLayer::GetLeftViewportSize() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719439)

<a id="sym-719456"></a>

## FOpenXRLayer::GetLeftQuadSize

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 42 · prototype

```
FVector2D FOpenXRLayer::GetLeftQuadSize() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719441)

<a id="sym-719457"></a>

## FOpenXRLayer::CreateOpenXRLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 44 · prototype

```
TArray<FXrCompositionLayerUnion> FOpenXRLayer::CreateOpenXRLayer(FTransform InvTrackingToWorld,float WorldToMeters,XrSpace Space,EOpenXRLayerCreationFlags CreationFlags) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719442)

<a id="sym-719458"></a>

## FOpenXRLayer::ApplyCompositionDepthTestLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 46 · prototype

```
void FOpenXRLayer::ApplyCompositionDepthTestLayer(TArray<FXrCompositionLayerUnion> & Headers,EOpenXRLayerCreationFlags CreationFlags,TArray<XrCompositionLayerDepthTestFB> & InCompositionDepthTestLayers) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719443)

<a id="sym-719459"></a>

## FOpenXRLayer::GetNumHeaders

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 48 · prototype

```
int32 FOpenXRLayer::GetNumHeaders() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719444)

<a id="sym-719460"></a>

## FOpenXRLayer::CreateOpenXRQuadLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 51 · prototype

```
void FOpenXRLayer::CreateOpenXRQuadLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719446)

<a id="sym-719461"></a>

## FOpenXRLayer::CreateOpenXRCylinderLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 52 · prototype

```
void FOpenXRLayer::CreateOpenXRCylinderLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719445)

<a id="sym-719462"></a>

## FOpenXRLayer::CreateOpenXREquirectLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 53 · prototype

```
void FOpenXRLayer::CreateOpenXREquirectLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719449)

<a id="sym-719463"></a>

## FOpenXRLayer::CreateOpenXREquirect2Layer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 54 · prototype

```
void FOpenXRLayer::CreateOpenXREquirect2Layer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719448)

<a id="sym-719464"></a>

## FOpenXRLayer::SetupEquirect2

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 55 · prototype

```
void FOpenXRLayer::SetupEquirect2(FVector2D Scale,FVector2D Bias,FVector2D Position,FVector2D Size,FTransform PositionTransform,float WorldToMeters,XrCompositionLayerEquirect2KHR & Equirect2) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719447)

<a id="sym-719465"></a>

## FOpenXRLayer::CreateOpenXRCubemapLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Layer.h, строка 56 · prototype

```
void FOpenXRLayer::CreateOpenXRCubemapLayer(bool bIsStereo,bool bNoAlpha,FTransform PositionTransform,float WorldToMeters,XrSpace Space,TArray<FXrCompositionLayerUnion> & Headers) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719450)

<a id="sym-719466"></a>

## FOpenXRRenderBridge::Present

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 8 · function

```
bool FOpenXRRenderBridge::Present(FRHIViewport * Viewport,IRHICommandContext & RHICmdContext,int32 & InOutSyncInterval)
```

AST · строки 8–21

```
10 Объявляет — bool bNeedsNativePresent = true;
12 Если (OpenXRHMD)
14   Вызывает HMDOnFinishRendering_RHIThread(RHICmdContext)
15   Записывает в bNeedsNativePresent значение !OpenXRHMD->IsStandaloneStereoOnlyDevice()
18 Записывает в InOutSyncInterval значение 0
20 Возвращает bNeedsNativePresent
```

<a id="sym-719467"></a>

## FOpenXRRenderBridge::PresentOnSubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 23 · function

```
bool FOpenXRRenderBridge::PresentOnSubmissionThread(int32 & InOutSyncInterval)
```

AST · строки 23–36

```
25 Объявляет — bool bNeedsNativePresent = true;
27 Если (OpenXRHMD)
29   Вызывает HMDOnFinishRendering_SubmissionThread()
30   Записывает в bNeedsNativePresent значение !OpenXRHMD->IsStandaloneStereoOnlyDevice()
33 Записывает в InOutSyncInterval значение 0
35 Возвращает bNeedsNativePresent
```

<a id="sym-719468"></a>

## FOpenXRRenderBridge::HMDOnFinishRendering_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 38 · function

```
void FOpenXRRenderBridge::HMDOnFinishRendering_RHIThread(IRHICommandContext & RHICmdContext)
```

AST · строки 38–45

```
40 Если (OpenXRHMD)
42   Вызывает check(IsInRenderingThread() || IsInRHIThread())
43   Вызывает OpenXRHMD->OnFinishRendering(&RHICmdContext)
```

<a id="sym-719469"></a>

## FOpenXRRenderBridge::HMDOnFinishRendering_SubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 47 · function

```
void FOpenXRRenderBridge::HMDOnFinishRendering_SubmissionThread()
```

AST · строки 47–57

```
49 Если (OpenXRHMD)
51   Вызывает check(!IsInRenderingThread() && !IsInRHIThread())
52   Вызывает check(OpenXRHMD->RuntimeRequiresRHIContext() == false)
54   Объявляет — IRHICommandContext* RHIContext = nullptr;
55   Вызывает OpenXRHMD->OnFinishRendering(RHIContext)
```

<a id="sym-719470"></a>

## FD3D11RenderBridge::FD3D11RenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 63 · function

```
FD3D11RenderBridge::FD3D11RenderBridge(XrInstance InInstance)
```

AST · строки 63–68

```
64 Инициализирует — : FOpenXRRenderBridge(InInstance) , Binding()
67 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrGetD3D11GraphicsRequirementsKHR", (PFN_xrVoidFunction*)&GetD3D11GraphicsRequirementsKHR))
```

<a id="sym-719471"></a>

## FD3D11RenderBridge::GetGraphicsAdapterLuid

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 70 · function

```
uint64 FD3D11RenderBridge::GetGraphicsAdapterLuid(XrSystemId InSystem)
```

AST · строки 70–80

```
72 Объявляет — XrGraphicsRequirementsD3D11KHR Requirements;
73 Записывает в Requirements.type значение XR_TYPE_GRAPHICS_REQUIREMENTS_D3D11_KHR
74 Записывает в Requirements.next значение nullptr
75 Если (XR_ENSURE(GetD3D11GraphicsRequirementsKHR(Instance, InSystem, &Requirements)))
77   Возвращает reinterpret_cast<uint64&>(Requirements.adapterLuid)
79 Возвращает 0
```

<a id="sym-719472"></a>

## FD3D11RenderBridge::GetGraphicsBinding

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 82 · function

```
void * FD3D11RenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

AST · строки 82–95

```
84 Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
85 Вызывает GetID3D11DynamicRHI()->RHIGetAdapter()->GetDesc(&AdapterDesc)
86 Если (reinterpret_cast<uint64&>(AdapterDesc.AdapterLuid) != GetGraphicsAdapterLuid(InSystem))
88   Возвращает nullptr
91 Записывает в Binding.type значение XR_TYPE_GRAPHICS_BINDING_D3D11_KHR
92 Записывает в Binding.next значение nullptr
93 Записывает в Binding.device значение GetID3D11DynamicRHI()->RHIGetDevice()
94 Возвращает &Binding
```

<a id="sym-719473"></a>

## FD3D11RenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 96 · function

```
FXRSwapChainPtr FD3D11RenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

Возвращает результат CreateSwapchain_D3D11 с аргументами InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает CreateSwapchain_D3D11(InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags)
```

<a id="sym-719474"></a>

## CreateRenderBridge_D3D11

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 105 · function

```
FOpenXRRenderBridge * CreateRenderBridge_D3D11(XrInstance InInstance)
```

AST · строки 105–105

```
105 Возвращает new FD3D11RenderBridge(InInstance)
```

<a id="sym-719475"></a>

## FD3D12RenderBridge::FD3D12RenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 112 · function

```
FD3D12RenderBridge::FD3D12RenderBridge(XrInstance InInstance)
```

AST · строки 112–117

```
113 Инициализирует — : FOpenXRRenderBridge(InInstance) , Binding()
116 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrGetD3D12GraphicsRequirementsKHR", (PFN_xrVoidFunction*)&GetD3D12GraphicsRequirementsKHR))
```

<a id="sym-719476"></a>

## FD3D12RenderBridge::GetGraphicsAdapterLuid

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 119 · function

```
uint64 FD3D12RenderBridge::GetGraphicsAdapterLuid(XrSystemId InSystem)
```

AST · строки 119–129

```
121 Объявляет — XrGraphicsRequirementsD3D12KHR Requirements;
122 Записывает в Requirements.type значение XR_TYPE_GRAPHICS_REQUIREMENTS_D3D12_KHR
123 Записывает в Requirements.next значение nullptr
124 Если (XR_ENSURE(GetD3D12GraphicsRequirementsKHR(Instance, InSystem, &Requirements)))
126   Возвращает reinterpret_cast<uint64&>(Requirements.adapterLuid)
128 Возвращает 0
```

<a id="sym-719477"></a>

## FD3D12RenderBridge::GetGraphicsBinding

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 131 · function

```
void * FD3D12RenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

AST · строки 131–144

```
133 Объявляет — LUID AdapterLuid = GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()->GetAdapterLuid();
134 Если (reinterpret_cast<uint64&>(AdapterLuid) != GetGraphicsAdapterLuid(InSystem))
136   Возвращает nullptr
139 Записывает в Binding.type значение XR_TYPE_GRAPHICS_BINDING_D3D12_KHR
140 Записывает в Binding.next значение nullptr
141 Записывает в Binding.device значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()
142 Записывает в Binding.queue значение GetID3D12DynamicRHI()->RHIGetCommandQueue()
143 Возвращает &Binding
```

<a id="sym-719478"></a>

## FD3D12RenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 145 · function

```
FXRSwapChainPtr FD3D12RenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

Возвращает результат CreateSwapchain_D3D12 с аргументами InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает CreateSwapchain_D3D12(InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags)
```

<a id="sym-719479"></a>

## FD3D12RenderBridge::RunOnRHISubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 149 · function

```
void FD3D12RenderBridge::RunOnRHISubmissionThread(TFunction<void ()> && CodeToRun)
```

AST · строки 149–153

```
151 Вызывает ensure(IsInRenderingThread() || IsInRHIThread())
152 Вызывает GetID3D12DynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Graphics, [CodeToRun](ID3D12CommandQueue* Queue) { CodeToRun(); }, false)
```

<a id="sym-719480"></a>

## FD3D12RenderBridge::RunOnRHISubmissionThread::__anon301013940102

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 152 · function

```
FD3D12RenderBridge::RunOnRHISubmissionThread::__anon301013940102(ID3D12CommandQueue* Queue)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [CodeToRun]
152 Вызывает CodeToRun()
```

<a id="sym-719481"></a>

## CreateRenderBridge_D3D12

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 160 · function

```
FOpenXRRenderBridge * CreateRenderBridge_D3D12(XrInstance InInstance)
```

AST · строки 160–160

```
160 Возвращает new FD3D12RenderBridge(InInstance)
```

<a id="sym-719482"></a>

## FOpenGLRenderBridge::FOpenGLRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 167 · function

```
FOpenGLRenderBridge::FOpenGLRenderBridge(XrInstance InInstance)
```

AST · строки 167–172

```
168 Инициализирует — : FOpenXRRenderBridge(InInstance) , Binding()
171 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrGetOpenGLGraphicsRequirementsKHR", (PFN_xrVoidFunction*)&GetOpenGLGraphicsRequirementsKHR))
```

<a id="sym-719483"></a>

## FOpenGLRenderBridge::GetGraphicsBinding

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 174 · function

```
void * FOpenGLRenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

AST · строки 174–205

```
176 Объявляет — XrGraphicsRequirementsOpenGLKHR Requirements;
177 Записывает в Requirements.type значение XR_TYPE_GRAPHICS_REQUIREMENTS_OPENGL_KHR
178 Записывает в Requirements.next значение nullptr
179 Записывает в Requirements.minApiVersionSupported значение 0
180 Записывает в Requirements.maxApiVersionSupported значение 0
181 Вызывает XR_ENSURE(GetOpenGLGraphicsRequirementsKHR(Instance, InSystem, &Requirements))
183 Объявляет — IOpenGLDynamicRHI* RHI = GetIOpenGLDynamicRHI();
184 Объявляет — XrVersion RHIVersion = XR_MAKE_VERSION(RHI->RHIGetGLMajorVersion(), RHI->RHIGetGLMinorVersion(), 0);
185 Если (RHIVersion < Requirements.minApiVersionSupported)
187   Вызывает UE_LOGF(LogHMD, Error, "The OpenGL API version does not meet the minimum version required by the OpenXR runtime")
188   Возвращает nullptr
191 Если (RHIVersion > Requirements.maxApiVersionSupported)
193   Вызывает UE_LOGF(LogHMD, Warning, "The OpenGL API version has not been tested with the OpenXR runtime")
196 Ветка препроцессора — #if PLATFORM_WINDOWS
197   Записывает в Binding.type значение XR_TYPE_GRAPHICS_BINDING_OPENGL_WIN32_KHR
198   Записывает в Binding.next значение nullptr
199   Записывает в Binding.hDC значение wglGetCurrentDC()
200   Записывает в Binding.hGLRC значение wglGetCurrentContext()
201   Возвращает &Binding
202   Ветка препроцессора — #else
203     Возвращает nullptr
```

<a id="sym-719484"></a>

## FOpenGLRenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 206 · function

```
FXRSwapChainPtr FOpenGLRenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

Возвращает результат CreateSwapchain_OpenGL с аргументами InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает CreateSwapchain_OpenGL(InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags)
```

<a id="sym-719485"></a>

## CreateRenderBridge_OpenGL

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 217 · function

```
FOpenXRRenderBridge * CreateRenderBridge_OpenGL(XrInstance InInstance)
```

AST · строки 217–217

```
217 Возвращает new FOpenGLRenderBridge(InInstance)
```

<a id="sym-719486"></a>

## FOpenGLESRenderBridge::FOpenGLESRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 224 · function

```
FOpenGLESRenderBridge::FOpenGLESRenderBridge(XrInstance InInstance)
```

AST · строки 224–229

```
225 Инициализирует — : FOpenXRRenderBridge(InInstance) , Binding()
228 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrGetOpenGLESGraphicsRequirementsKHR", (PFN_xrVoidFunction*)&GetOpenGLESGraphicsRequirementsKHR))
```

<a id="sym-719487"></a>

## FOpenGLESRenderBridge::GetGraphicsBinding

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 231 · function

```
void * FOpenGLESRenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

AST · строки 231–263

```
233 Объявляет — XrGraphicsRequirementsOpenGLESKHR Requirements;
234 Записывает в Requirements.type значение XR_TYPE_GRAPHICS_REQUIREMENTS_OPENGL_ES_KHR
235 Записывает в Requirements.next значение nullptr
236 Записывает в Requirements.minApiVersionSupported значение 0
237 Записывает в Requirements.maxApiVersionSupported значение 0
238 Вызывает XR_ENSURE(GetOpenGLESGraphicsRequirementsKHR(Instance, InSystem, &Requirements))
240 Ветка препроцессора — #if PLATFORM_ANDROID
241   Объявляет — IOpenGLDynamicRHI* RHI = GetIOpenGLDynamicRHI();
242   Объявляет — XrVersion RHIVersion = XR_MAKE_VERSION(RHI->RHIGetGLMajorVersion(), RHI->RHIGetGLMinorVersion(), 0);
243   Если (RHIVersion < Requirements.minApiVersionSupported)
245     Вызывает UE_LOGF(LogHMD, Error, "The OpenGLES API version does not meet the minimum version required by the OpenXR runtime")
246     Возвращает nullptr
249   Если (RHIVersion > Requirements.maxApiVersionSupported)
251     Вызывает UE_LOGF(LogHMD, Warning, "The OpenGLES API version has not been tested with the OpenXR runtime")
254   Записывает в Binding.type значение XR_TYPE_GRAPHICS_BINDING_OPENGL_ES_ANDROID_KHR
255   Записывает в Binding.next значение nullptr
256   Записывает в Binding.display значение RHI->RHIGetEGLDisplay()
257   Записывает в Binding.config значение RHI->RHIGetEGLConfig()
258   Записывает в Binding.context значение RHI->RHIGetEGLContext()
259   Возвращает &Binding
260   Ветка препроцессора — #else
261     Возвращает nullptr
```

<a id="sym-719488"></a>

## FOpenGLESRenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 264 · function

```
FXRSwapChainPtr FOpenGLESRenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

Возвращает результат CreateSwapchain_OpenGLES с аргументами InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает CreateSwapchain_OpenGLES(InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags)
```

<a id="sym-719489"></a>

## CreateRenderBridge_OpenGLES

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 275 · function

```
FOpenXRRenderBridge * CreateRenderBridge_OpenGLES(XrInstance InInstance)
```

AST · строки 275–275

```
275 Возвращает new FOpenGLESRenderBridge(InInstance)
```

<a id="sym-719490"></a>

## FVulkanRenderBridge::FVulkanRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 282 · function

```
FVulkanRenderBridge::FVulkanRenderBridge(XrInstance InInstance)
```

AST · строки 282–288

```
283 Инициализирует — : FOpenXRRenderBridge(InInstance) , Binding()
286 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrGetVulkanGraphicsRequirementsKHR", (PFN_xrVoidFunction*)&GetVulkanGraphicsRequirementsKHR))
287 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrGetVulkanGraphicsDeviceKHR", (PFN_xrVoidFunction*)&GetVulkanGraphicsDeviceKHR))
```

<a id="sym-719491"></a>

## FVulkanRenderBridge::GetGraphicsBinding

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 290 · function

```
void * FVulkanRenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

AST · строки 290–333

```
292 Объявляет — XrGraphicsRequirementsVulkanKHR Requirements;
293 Записывает в Requirements.type значение XR_TYPE_GRAPHICS_REQUIREMENTS_VULKAN_KHR
294 Записывает в Requirements.next значение nullptr
295 Записывает в Requirements.minApiVersionSupported значение 0
296 Записывает в Requirements.maxApiVersionSupported значение 0
297 Вызывает XR_ENSURE(GetVulkanGraphicsRequirementsKHR(Instance, InSystem, &Requirements))
299 Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
300 Объявляет — const uint32 VulkanVersion = VulkanRHI->RHIGetVulkanVersion();
303 Объявляет — XrVersion RHIVersion = XR_MAKE_VERSION( VK_VERSION_MAJOR(VulkanVersion), VK_VERSION_MINOR(VulkanVersion), VK_VERSION_PATCH(VulkanVersion) );
308 Если (RHIVersion < Requirements.minApiVersionSupported)
310   Вызывает UE_LOGF(LogHMD, Fatal, "The Vulkan API version does not meet the minimum version required by the OpenXR runtime")
313 Если (RHIVersion > Requirements.maxApiVersionSupported)
315   Вызывает UE_LOGF(LogHMD, Warning, "The Vulkan API version has not been tested with the OpenXR runtime")
318 Объявляет — VkPhysicalDevice Gpu = nullptr;
319 Вызывает XR_ENSURE(GetVulkanGraphicsDeviceKHR(Instance, InSystem, VulkanRHI->RHIGetVkInstance(), &Gpu))
320 Если (Gpu != VulkanRHI->RHIGetVkPhysicalDevice())
322   Возвращает nullptr
325 Записывает в Binding.type значение XR_TYPE_GRAPHICS_BINDING_VULKAN_KHR
326 Записывает в Binding.next значение nullptr
327 Записывает в Binding.instance значение VulkanRHI->RHIGetVkInstance()
328 Записывает в Binding.physicalDevice значение VulkanRHI->RHIGetVkPhysicalDevice()
329 Записывает в Binding.device значение VulkanRHI->RHIGetVkDevice()
330 Записывает в Binding.queueFamilyIndex значение VulkanRHI->RHIGetGraphicsQueueFamilyIndex()
331 Записывает в Binding.queueIndex значение 0
332 Возвращает &Binding
```

<a id="sym-719492"></a>

## FVulkanRenderBridge::GetGraphicsAdapterLuid

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 335 · function

```
uint64 FVulkanRenderBridge::GetGraphicsAdapterLuid(XrSystemId InSystem)
```

AST · строки 335–340

```
337 Объявляет — VkPhysicalDevice Gpu = nullptr;
338 Вызывает XR_ENSURE(GetVulkanGraphicsDeviceKHR(Instance, InSystem, GetIVulkanDynamicRHI()->RHIGetVkInstance(), &Gpu))
339 Возвращает GetIVulkanDynamicRHI()->RHIGetGraphicsAdapterLUID(Gpu)
```

<a id="sym-719493"></a>

## FVulkanRenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 341 · function

```
FXRSwapChainPtr FVulkanRenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

Возвращает результат CreateSwapchain_Vulkan с аргументами InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает CreateSwapchain_Vulkan(InSession, Format, OutActualFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding, AuxiliaryCreateFlags)
```

<a id="sym-719494"></a>

## FVulkanRenderBridge::RunOnRHISubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 345 · function

```
void FVulkanRenderBridge::RunOnRHISubmissionThread(TFunction<void ()> && CodeToRun)
```

AST · строки 345–349

```
347 Вызывает ensure(IsInRenderingThread() || IsInRHIThread())
348 Вызывает GetIVulkanDynamicRHI()->RHIRunOnQueue(EVulkanRHIRunOnQueueType::Graphics, [CodeToRun](VkQueue Queue) { CodeToRun(); }, false)
```

<a id="sym-719495"></a>

## FVulkanRenderBridge::RunOnRHISubmissionThread::__anon301013940202

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 348 · function

```
FVulkanRenderBridge::RunOnRHISubmissionThread::__anon301013940202(VkQueue Queue)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [CodeToRun]
348 Вызывает CodeToRun()
```

<a id="sym-719496"></a>

## CreateRenderBridge_Vulkan

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_RenderBridge.cpp, строка 357 · function

```
FOpenXRRenderBridge * CreateRenderBridge_Vulkan(XrInstance InInstance)
```

AST · строки 357–357

```
357 Возвращает new FVulkanRenderBridge(InInstance)
```

<a id="sym-719497"></a>

## FOpenXRSwapchain::FOpenXRSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 13 · function

```
FOpenXRSwapchain::FOpenXRSwapchain(TArray<FTextureRHIRef> && InRHITextureSwapChain,const FTextureRHIRef & InRHITexture,XrSwapchain InHandle)
```

AST · строки 13–19

```
13 Инициализирует — : FXRSwapChain(MoveTemp(InRHITextureSwapChain), InRHITexture), Handle(InHandle), ImageAcquired(false), ImageReady(false)
18 Пустое тело функции.
```

<a id="sym-719498"></a>

## FOpenXRSwapchain::~FOpenXRSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 21 · function

```
FOpenXRSwapchain::~FOpenXRSwapchain()
```

AST · строки 21–24

```
23 Вызывает XR_ENSURE(xrDestroySwapchain(Handle))
```

<a id="sym-719499"></a>

## FOpenXRSwapchain::IncrementSwapChainIndex_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 28 · function

```
void FOpenXRSwapchain::IncrementSwapChainIndex_RHIThread()
```

AST · строки 28–50

```
30 Объявляет — bool WasAcquired = false;
31 Вызывает ImageAcquired.compare_exchange_strong(WasAcquired, true)
32 Если (WasAcquired)
34   Вызывает UE_LOGF(LogHMD, Verbose, "Attempted to redundantly acquire image %d in swapchain %p", SwapChainIndex_RHIThread.load(), reinterpret_cast<const void*>(Handle))
35   Завершает вызов без значения
38 Вызывает SCOPED_NAMED_EVENT(AcquireImage, FColor::Red)
40 Объявляет — uint32_t SwapChainIndex = 0;
41 Объявляет — XrSwapchainImageAcquireInfo Info;
42 Записывает в Info.type значение XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO
43 Записывает в Info.next значение nullptr
44 Вызывает XR_ENSURE(xrAcquireSwapchainImage(Handle, &Info, &SwapChainIndex))
46 Записывает в RHITexture значение RHITextureSwapChain[SwapChainIndex]
47 Записывает в SwapChainIndex_RHIThread значение SwapChainIndex
49 Вызывает UE_LOGF(LogHMD, VeryVerbose, "FOpenXRSwapchain::IncrementSwapChainIndex_RHIThread() Acquired image %d in swapchain %p metal texture: 0x%llx", SwapChainIndex, reinterpret_cast<const void*>(Handle), RHITexture.GetReference()->GetNativeResource())
```

<a id="sym-719500"></a>

## FOpenXRSwapchain::WaitCurrentImage_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 52 · function

```
void FOpenXRSwapchain::WaitCurrentImage_RHIThread(int64 Timeout)
```

AST · строки 52–95

```
54 Объявляет — bool WasAcquired = true;
55 Вызывает ImageAcquired.compare_exchange_strong(WasAcquired, false)
56 Если (!WasAcquired)
58   Вызывает UE_LOGF(LogHMD, Warning, "Attempted to wait on unacquired image %d in swapchain %p", SwapChainIndex_RHIThread.load(), reinterpret_cast<const void*>(Handle))
59   Завершает вызов без значения
62 Объявляет — bool WasReady = false;
63 Вызывает ImageReady.compare_exchange_strong(WasReady, true)
64 Если (WasReady)
66   Вызывает UE_LOGF(LogHMD, Verbose, "Attempted to redundantly wait on image %d in swapchain %p", SwapChainIndex_RHIThread.load(), reinterpret_cast<const void*>(Handle))
67   Завершает вызов без значения
70 Вызывает SCOPED_NAMED_EVENT(WaitImage, FColor::Red)
72 Объявляет — XrSwapchainImageWaitInfo WaitInfo;
73 Записывает в WaitInfo.type значение XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO
74 Записывает в WaitInfo.next значение nullptr
75 Записывает в WaitInfo.timeout значение Timeout
77 Объявляет — XrResult WaitResult = XR_SUCCESS;
78 Объявляет — int RetryCount = CVarOpenXRSwapchainRetryCount.GetValueOnAnyThread();
79 Тело цикла — do
81   Вызывает XR_ENSURE(WaitResult = xrWaitSwapchainImage(Handle, &WaitInfo))
82   Если (WaitResult == XR_TIMEOUT_EXPIRED)
84     Вызывает UE_LOGF(LogHMD, Warning, "Timed out waiting on swapchain image %u! Attempts remaining %d.", SwapChainIndex_RHIThread.load(), RetryCount)
79 Условие продолжения — (WaitResult == XR_TIMEOUT_EXPIRED && RetryCount-- > 0)
88 Если (WaitResult != XR_SUCCESS)
91   Вызывает UE_LOGF(LogHMD, Fatal, "Failed to wait on acquired swapchain image. This usually indicates a problem with the OpenXR runtime.")
94 Вызывает UE_LOGF(LogHMD, VeryVerbose, "FOpenXRSwapchain::WaitCurrentImage_RHIThread() Waited on image swapchain %p", reinterpret_cast<const void*>(Handle))
```

<a id="sym-719501"></a>

## FOpenXRSwapchain::ReleaseCurrentImage_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 97 · function

```
void FOpenXRSwapchain::ReleaseCurrentImage_RHIThread(IRHICommandContext * RHICmdContext)
```

AST · строки 97–124

```
99 Объявляет — bool WasReady = true;
100 Вызывает ImageReady.compare_exchange_strong(WasReady, false)
101 Если (!WasReady)
103   Вызывает UE_LOGF(LogHMD, Warning, "Attempted to release image %d in swapchain %p that wasn't ready for being written to.", SwapChainIndex_RHIThread.load(), reinterpret_cast<const void*>(Handle))
104   Завершает вызов без значения
107 Вызывает SCOPED_NAMED_EVENT(ReleaseImage, FColor::Red)
109 Объявляет — void* Next = nullptr;
110 Объявляет — XrRHIContextEPIC RHIContextEPIC = { (XrStructureType)XR_TYPE_RHI_CONTEXT_EPIC };
111 Если (RHICmdContext != nullptr)
113   Записывает в RHIContextEPIC.RHIContext значение RHICmdContext
114   Записывает в RHIContextEPIC.next значение Next
115   Записывает в Next значение &RHIContextEPIC
118 Объявляет — XrSwapchainImageReleaseInfo ReleaseInfo;
119 Записывает в ReleaseInfo.type значение XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO
120 Записывает в ReleaseInfo.next значение Next
121 Вызывает XR_ENSURE(xrReleaseSwapchainImage(Handle, &ReleaseInfo))
123 Вызывает UE_LOGF(LogHMD, VeryVerbose, "FOpenXRSwapchain::ReleaseCurrentImage_RHIThread() Released on image in swapchain %p", reinterpret_cast<const void*>(Handle))
```

<a id="sym-719502"></a>

## FOpenXRSwapchain::GetNearestSupportedSwapchainFormat

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 126 · function

```
uint8 FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(XrSession InSession,uint8 RequestedFormat,TFunction<uint32 (uint8)> ToPlatformFormat)
```

AST · строки 126–187

```
128 Если (!ToPlatformFormat)
130   Записывает в ToPlatformFormat значение [](uint8 InFormat) { return GPixelFormats[InFormat].PlatformFormat; }
133 Объявляет — uint32_t FormatsCount = 0;
134 Вызывает XR_ENSURE(xrEnumerateSwapchainFormats(InSession, 0, &FormatsCount, nullptr))
136 Объявляет — TArray<int64_t> Formats;
137 Вызывает Formats.SetNum(FormatsCount)
138 Вызывает XR_ENSURE(xrEnumerateSwapchainFormats(InSession, (uint32_t)Formats.Num(), &FormatsCount, Formats.GetData()))
139 Вызывает ensure(FormatsCount == Formats.Num())
142 Объявляет — uint32 PlatformFormat = ToPlatformFormat(RequestedFormat);
143 Если (Formats.Contains(PlatformFormat))
145   Возвращает RequestedFormat
149 Объявляет — uint8 FallbackFormat = 0;
150 Объявляет — uint32 FallbackPlatformFormat = 0;
151 Перебор — for (int64_t Format : Formats) //-V1078
153   Если (RequestedFormat == PF_DepthStencil)
155     Если (Format == ToPlatformFormat(PF_D24))
157       Записывает в FallbackFormat значение PF_D24
158       Записывает в FallbackPlatformFormat значение Format
159       Выходит из ближайшего цикла или switch — break;
162   Иначе
164     Если (Format == ToPlatformFormat(PF_B8G8R8A8))
166       Записывает в FallbackFormat значение PF_B8G8R8A8
167       Записывает в FallbackPlatformFormat значение Format
168       Выходит из ближайшего цикла или switch — break;
170     Иначе
170       Если (Format == ToPlatformFormat(PF_R8G8B8A8))
172         Записывает в FallbackFormat значение PF_R8G8B8A8
173         Записывает в FallbackPlatformFormat значение Format
174         Выходит из ближайшего цикла или switch — break;
179 Если (!FallbackFormat)
181   Вызывает UE_LOGF(LogHMD, Warning, "No compatible swapchain format found!")
182   Возвращает PF_Unknown
185 Вызывает UE_LOGF(LogHMD, Warning, "Swapchain format not supported (%d), falling back to runtime preferred format (%d).", PlatformFormat, FallbackPlatformFormat)
186 Возвращает FallbackFormat
```

<a id="sym-719503"></a>

## FOpenXRSwapchain::GetNearestSupportedSwapchainFormat::__anonb900de650102

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 130 · function

```
FOpenXRSwapchain::GetNearestSupportedSwapchainFormat::__anonb900de650102(uint8 InFormat)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Возвращает GPixelFormats[InFormat].PlatformFormat
```

<a id="sym-719504"></a>

## FOpenXRSwapchain::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 188 · function

```
XrSwapchain FOpenXRSwapchain::CreateSwapchain(XrSession InSession,uint32 PlatformFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,void * Next)
```

AST · строки 188–255

```
190 Объявляет — XrSwapchainUsageFlags Usage = 0;
191 Если (!(CreateFlags & TexCreate_SRGB))
201   Обновляет Usage операцией |= с XR_SWAPCHAIN_USAGE_MUTABLE_FORMAT_BIT
203 Если (EnumHasAnyFlags(CreateFlags, TexCreate_RenderTargetable))
205   Обновляет Usage операцией |= с XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT
207 Если (EnumHasAnyFlags(CreateFlags, TexCreate_DepthStencilTargetable))
209   Обновляет Usage операцией |= с XR_SWAPCHAIN_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
211 Если (EnumHasAnyFlags(CreateFlags, TexCreate_ShaderResource))
213   Обновляет Usage операцией |= с XR_SWAPCHAIN_USAGE_SAMPLED_BIT
215 Если (EnumHasAnyFlags(CreateFlags, TexCreate_UAV))
217   Обновляет Usage операцией |= с XR_SWAPCHAIN_USAGE_UNORDERED_ACCESS_BIT
219 Если (EnumHasAnyFlags(CreateFlags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable))
221   Обновляет Usage операцией |= с XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT
224 Объявляет — XrSwapchain Swapchain;
225 Объявляет — XrSwapchainCreateInfo info;
226 Записывает в info.type значение XR_TYPE_SWAPCHAIN_CREATE_INFO
227 Записывает в info.next значение Next
228 Записывает в info.createFlags значение EnumHasAnyFlags(CreateFlags, TexCreate_Dynamic) ? 0 : XR_SWAPCHAIN_CREATE_STATIC_IMAGE_BIT
229 Записывает в info.usageFlags значение Usage
230 Записывает в info.format значение PlatformFormat
231 Записывает в info.sampleCount значение NumSamples
232 Записывает в info.width значение SizeX
233 Записывает в info.height значение SizeY
234 Записывает в info.faceCount значение (Dimension == ETextureDimension::TextureCube) ? 6 : 1
235 Записывает в info.arraySize значение ArraySize
236 Записывает в info.mipCount значение NumMips
238 Объявляет — XrResult Result = xrCreateSwapchain(InSession, &info, &Swapchain);
239 Если (XR_FAILED(Result) && (Usage & XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT) != 0)
245   Вызывает UE_LOGF(LogHMD, Error, "xrCreateSwapchain failed with result: %ls, retrying without XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT", OpenXRResultToString(Result))
246   Записывает в info.usageFlags значение Usage & ~XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT
247   Записывает в Result значение xrCreateSwapchain(InSession, &info, &Swapchain)
250 Если (!XR_ENSURE_WITH_CALLINFO(Result, "xrCreateSwapchain(InSession, &info, &Swapchain)"))
252   Возвращает XR_NULL_HANDLE
254 Возвращает Swapchain
```

<a id="sym-719505"></a>

## SanitizeTextureCreateFlags

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 265 · function

```
ETextureCreateFlags SanitizeTextureCreateFlags(ETextureCreateFlags Flags)
```

AST · строки 265–269

```
267 Вызывает EnumRemoveFlags(Flags, TexCreate_Dynamic)
268 Возвращает Flags
```

<a id="sym-719506"></a>

## EnumerateImages

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 272 · function

```
TArray<T> EnumerateImages(XrSwapchain InSwapchain,XrStructureType InType,void * Next=nullptr)
```

AST · строки 272–291

```
274 Объявляет — TArray<T> Images;
275 Объявляет — uint32_t ChainCount = 0;
276 Если (!XR_ENSURE(xrEnumerateSwapchainImages(InSwapchain, 0, &ChainCount, nullptr)) || ChainCount == 0)
278   Возвращает Images
280 Вызывает Images.AddZeroed(ChainCount)
281 Перебор — for (auto& Image : Images)
283   Записывает в Image.type значение InType
284   Записывает в Image.next значение Next
286 Если (!XR_ENSURE(xrEnumerateSwapchainImages(InSwapchain, ChainCount, &ChainCount, reinterpret_cast<XrSwapchainImageBaseHeader*>(Images.GetData()))))
288   Вызывает Images.Empty()
290 Возвращает Images
```

<a id="sym-719507"></a>

## FOpenXRSwapchain::GetFragmentDensityMaps

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 293 · function

```
void FOpenXRSwapchain::GetFragmentDensityMaps(TArray<FTextureRHIRef> & OutTextureChain,const bool bIsMobileMultiViewEnabled)
```

AST · строки 293–323

```
295 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
296   Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
298   Объявляет — XrSwapchainImageFoveationVulkanFB FoveationImage{ XR_TYPE_SWAPCHAIN_IMAGE_FOVEATION_VULKAN_FB };
299   Записывает в FoveationImage.next значение nullptr
300   Объявляет — void* Next = &FoveationImage;
302   Объявляет — XrSwapchain Swapchain = GetHandle();
304   Объявляет — TArray<XrSwapchainImageVulkanKHR> Images = EnumerateImages<XrSwapchainImageVulkanKHR>(Swapchain, XR_TYPE_SWAPCHAIN_IMAGE_VULKAN_KHR, Next);
306   Если (!Images.IsEmpty())
308     Вызывает OutTextureChain.Reset(Images.Num())
311   Перебор — for (const XrSwapchainImageVulkanKHR& Image : Images)
313     Объявляет — const XrBaseOutStructure* NextHeader = reinterpret_cast<const XrBaseOutStructure*>(Image.next);
314     Объявляет — const XrSwapchainImageFoveationVulkanFB* FoveationImageVulkan = reinterpret_cast<const XrSwapchainImageFoveationVulkanFB*>(NextHeader);
315     Вызывает OutTextureChain.Add(static_cast<FTextureRHIRef>(bIsMobileMultiViewEnabled ? VulkanRHI->RHICreateTexture2DArrayFromResource(GPixelFormats[PF_R8G8].UnrealFormat, FoveationImageVulkan->width, FoveationImageVulkan->height, 2, 1, 1, FoveationImageVulkan->image, TexCreate_Foveation, FClearValueBinding::White) : VulkanRHI->RHICreateTexture2DFromResource(GPixelFormats[PF_R8G8].UnrealFormat, FoveationImageVulkan->width, FoveationImageVulkan->height, 1, 1, FoveationImageVulkan->image, TexCreate_Foveation, FClearValueBinding::White) ))
320   Ветка препроцессора — #else
321     Вызывает OutTextureChain.Empty()
```

<a id="sym-719508"></a>

## CreateSwapchain_D3D11

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 327 · function

```
FXRSwapChainPtr CreateSwapchain_D3D11(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

AST · строки 327–377

```
329 Объявляет — TFunction<uint32(uint8)> ToPlatformFormat = [](uint8 InFormat) { return GetID3D11DynamicRHI()->RHIGetSwapChainFormat(static_cast<EPixelFormat>(InFormat)); };
334 Записывает в Format значение FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(InSession, Format, ToPlatformFormat)
335 Если (!Format)
337   Возвращает nullptr
340 Записывает в OutActualFormat значение Format
341 Объявляет — XrSwapchain Swapchain = FOpenXRSwapchain::CreateSwapchain(InSession, ToPlatformFormat(Format), SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags);
342 Если (!Swapchain)
344   Возвращает nullptr
347 Объявляет — ID3D11DynamicRHI* D3D11RHI = GetID3D11DynamicRHI();
349 Объявляет — TArray<FTextureRHIRef> TextureChain;
350 Объявляет — TArray<XrSwapchainImageD3D11KHR> Images = EnumerateImages<XrSwapchainImageD3D11KHR>(Swapchain, XR_TYPE_SWAPCHAIN_IMAGE_D3D11_KHR);
351 Если (Images.IsEmpty())
353   Вызывает UE_LOGF(LogHMD, Error, "Failed to enumerate D3D11 swapchain images")
354   Вызывает xrDestroySwapchain(Swapchain)
355   Возвращает nullptr
357 Объявляет — ETextureCreateFlags SanitizedCreateFlags = SanitizeTextureCreateFlags(CreateFlags);
358 Перебор — for (const auto& Image : Images)
360   Выбор ветви — switch (Dimension)
362     Ветка ETextureDimension::Texture2D
363       Вызывает TextureChain.Add(D3D11RHI->RHICreateTexture2DFromResource(GPixelFormats[Format].UnrealFormat, SanitizedCreateFlags, ClearValueBinding, Image.texture))
364       Выходит из ближайшего цикла или switch — break;
365     Ветка ETextureDimension::Texture2DArray
366       Вызывает TextureChain.Add(D3D11RHI->RHICreateTexture2DArrayFromResource(GPixelFormats[Format].UnrealFormat, SanitizedCreateFlags, ClearValueBinding, Image.texture))
367       Выходит из ближайшего цикла или switch — break;
368     Ветка ETextureDimension::TextureCube
369       Вызывает TextureChain.Add(D3D11RHI->RHICreateTextureCubeFromResource(GPixelFormats[Format].UnrealFormat, SanitizedCreateFlags, ClearValueBinding, Image.texture))
370       Выходит из ближайшего цикла или switch — break;
371     Ветка default
372       Вызывает UE_LOGF(LogHMD, Error, "Unsupported texture dimension")
373       Возвращает nullptr
376 Возвращает CreateXRSwapChain<FOpenXRSwapchain>(MoveTemp(TextureChain), (FTextureRHIRef&)TextureChain[0], Swapchain)
```

<a id="sym-719509"></a>

## CreateSwapchain_D3D11::__anonb900de650202

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 330 · function

```
CreateSwapchain_D3D11::__anonb900de650202(uint8 InFormat)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — []
331 Возвращает GetID3D11DynamicRHI()->RHIGetSwapChainFormat(static_cast<EPixelFormat>(InFormat))
```

<a id="sym-719510"></a>

## CreateSwapchain_D3D12

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 381 · function

```
FXRSwapChainPtr CreateSwapchain_D3D12(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

AST · строки 381–431

```
383 Объявляет — TFunction<uint32(uint8)> ToPlatformFormat = [](uint8 InFormat) { return GetID3D12DynamicRHI()->RHIGetSwapChainFormat(static_cast<EPixelFormat>(InFormat)); };
388 Записывает в Format значение FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(InSession, Format, ToPlatformFormat)
389 Если (!Format)
391   Возвращает nullptr
394 Записывает в OutActualFormat значение Format
395 Объявляет — XrSwapchain Swapchain = FOpenXRSwapchain::CreateSwapchain(InSession, ToPlatformFormat(Format), SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags);
396 Если (!Swapchain)
398   Возвращает nullptr
401 Объявляет — ID3D12DynamicRHI* DynamicRHI = GetID3D12DynamicRHI();
402 Объявляет — TArray<FTextureRHIRef> TextureChain;
403 Объявляет — TArray<XrSwapchainImageD3D12KHR> Images = EnumerateImages<XrSwapchainImageD3D12KHR>(Swapchain, XR_TYPE_SWAPCHAIN_IMAGE_D3D12_KHR);
404 Если (Images.IsEmpty())
406   Вызывает UE_LOGF(LogHMD, Error, "Failed to enumerate D3D12 swapchain images")
407   Вызывает xrDestroySwapchain(Swapchain)
408   Возвращает nullptr
410 Объявляет — ETextureCreateFlags SanitizedCreateFlags = SanitizeTextureCreateFlags(CreateFlags);
411 Перебор — for (const auto& Image : Images)
413   Выбор ветви — switch (Dimension)
415     Ветка ETextureDimension::Texture2D
416       Вызывает TextureChain.Add(DynamicRHI->RHICreateTexture2DFromResource(GPixelFormats[Format].UnrealFormat, SanitizedCreateFlags, ClearValueBinding, Image.texture))
417       Выходит из ближайшего цикла или switch — break;
418     Ветка ETextureDimension::Texture2DArray
419       Вызывает TextureChain.Add(DynamicRHI->RHICreateTexture2DArrayFromResource(GPixelFormats[Format].UnrealFormat, SanitizedCreateFlags, ClearValueBinding, Image.texture))
420       Выходит из ближайшего цикла или switch — break;
421     Ветка ETextureDimension::TextureCube
422       Вызывает TextureChain.Add(DynamicRHI->RHICreateTextureCubeFromResource(GPixelFormats[Format].UnrealFormat, SanitizedCreateFlags, ClearValueBinding, Image.texture))
423       Выходит из ближайшего цикла или switch — break;
424     Ветка default
425       Вызывает UE_LOGF(LogHMD, Error, "Unsupported texture dimension")
426       Вызывает ensure(false)
427       Возвращает nullptr
430 Возвращает CreateXRSwapChain<FOpenXRSwapchain>(MoveTemp(TextureChain), (FTextureRHIRef&)TextureChain[0], Swapchain)
```

<a id="sym-719511"></a>

## CreateSwapchain_D3D12::__anonb900de650302

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 384 · function

```
CreateSwapchain_D3D12::__anonb900de650302(uint8 InFormat)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — []
385 Возвращает GetID3D12DynamicRHI()->RHIGetSwapChainFormat(static_cast<EPixelFormat>(InFormat))
```

<a id="sym-719512"></a>

## CreateSwapchain_OpenGL

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 435 · function

```
FXRSwapChainPtr CreateSwapchain_OpenGL(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

AST · строки 435–479

```
437 Записывает в Format значение FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(InSession, Format)
438 Если (!Format)
440   Возвращает nullptr
443 Записывает в OutActualFormat значение Format
444 Объявляет — XrSwapchain Swapchain = FOpenXRSwapchain::CreateSwapchain(InSession, GPixelFormats[Format].PlatformFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags);
445 Если (!Swapchain)
447   Возвращает nullptr
450 Объявляет — TArray<FTextureRHIRef> TextureChain;
451 Объявляет — IOpenGLDynamicRHI* DynamicRHI = GetIOpenGLDynamicRHI();
452 Объявляет — TArray<XrSwapchainImageOpenGLKHR> Images = EnumerateImages<XrSwapchainImageOpenGLKHR>(Swapchain, XR_TYPE_SWAPCHAIN_IMAGE_OPENGL_KHR);
453 Если (Images.IsEmpty())
455   Вызывает UE_LOGF(LogHMD, Error, "Failed to enumerate OpenGL swapchain images")
456   Вызывает xrDestroySwapchain(Swapchain)
457   Возвращает nullptr
459 Объявляет — ETextureCreateFlags SanitizedCreateFlags = SanitizeTextureCreateFlags(CreateFlags);
460 Перебор — for (const auto& Image : Images)
462   Выбор ветви — switch (Dimension)
464     Ветка ETextureDimension::Texture2D
465       Вызывает TextureChain.Add(DynamicRHI->RHICreateTexture2DFromResource(GPixelFormats[Format].UnrealFormat, SizeX, SizeY, NumMips, NumSamples, 1, ClearValueBinding, Image.image, SanitizedCreateFlags))
466       Выходит из ближайшего цикла или switch — break;
467     Ветка ETextureDimension::Texture2DArray
468       Вызывает TextureChain.Add(DynamicRHI->RHICreateTexture2DArrayFromResource(GPixelFormats[Format].UnrealFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, 1, ClearValueBinding, Image.image, SanitizedCreateFlags))
469       Выходит из ближайшего цикла или switch — break;
470     Ветка ETextureDimension::TextureCube
471       Вызывает TextureChain.Add(DynamicRHI->RHICreateTextureCubeFromResource(GPixelFormats[Format].UnrealFormat, SizeX, false, NumMips, 1, NumSamples, 1, ClearValueBinding, Image.image, SanitizedCreateFlags))
472       Выходит из ближайшего цикла или switch — break;
473     Ветка default
474       Вызывает UE_LOGF(LogHMD, Error, "Unsupported texture dimension")
475       Возвращает nullptr
478 Возвращает CreateXRSwapChain<FOpenXRSwapchain>(MoveTemp(TextureChain), (FTextureRHIRef&)TextureChain[0], Swapchain)
```

<a id="sym-719513"></a>

## CreateSwapchain_OpenGLES

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 483 · function

```
FXRSwapChainPtr CreateSwapchain_OpenGLES(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

AST · строки 483–537

```
485 Записывает в Format значение FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(InSession, Format)
486 Если (!Format)
488   Возвращает nullptr
491 Записывает в OutActualFormat значение Format
493 Объявляет — void* Next = nullptr;
494 Объявляет — XrSwapchainCreateInfoFoveationFB FoveationCreateInfo{ XR_TYPE_SWAPCHAIN_CREATE_INFO_FOVEATION_FB };
495 Если (EnumHasAllFlags(AuxiliaryCreateFlags, TexCreate_Foveation))
497   Записывает в FoveationCreateInfo.next значение Next
498   Записывает в FoveationCreateInfo.flags значение XR_SWAPCHAIN_CREATE_FOVEATION_SCALED_BIN_BIT_FB
500   Записывает в Next значение &FoveationCreateInfo
502 Объявляет — XrSwapchain Swapchain = FOpenXRSwapchain::CreateSwapchain(InSession, GPixelFormats[Format].PlatformFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, Next);
503 Если (!Swapchain)
505   Возвращает nullptr
508 Объявляет — TArray<FTextureRHIRef> TextureChain;
509 Объявляет — IOpenGLDynamicRHI* DynamicRHI = GetIOpenGLDynamicRHI();
510 Объявляет — TArray<XrSwapchainImageOpenGLESKHR> Images = EnumerateImages<XrSwapchainImageOpenGLESKHR>(Swapchain, XR_TYPE_SWAPCHAIN_IMAGE_OPENGL_ES_KHR);
511 Если (Images.IsEmpty())
513   Вызывает UE_LOGF(LogHMD, Error, "Failed to enumerate OpenGL ES swapchain images")
514   Вызывает xrDestroySwapchain(Swapchain)
515   Возвращает nullptr
517 Объявляет — ETextureCreateFlags SanitizedCreateFlags = SanitizeTextureCreateFlags(CreateFlags);
518 Перебор — for (const auto& Image : Images)
520   Выбор ветви — switch (Dimension)
522     Ветка ETextureDimension::Texture2D
523       Вызывает TextureChain.Add(DynamicRHI->RHICreateTexture2DFromResource(GPixelFormats[Format].UnrealFormat, SizeX, SizeY, NumMips, NumSamples, 1, ClearValueBinding, Image.image, SanitizedCreateFlags))
524       Выходит из ближайшего цикла или switch — break;
525     Ветка ETextureDimension::Texture2DArray
526       Вызывает TextureChain.Add(DynamicRHI->RHICreateTexture2DArrayFromResource(GPixelFormats[Format].UnrealFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, 1, ClearValueBinding, Image.image, SanitizedCreateFlags))
527       Выходит из ближайшего цикла или switch — break;
528     Ветка ETextureDimension::TextureCube
529       Вызывает TextureChain.Add(DynamicRHI->RHICreateTextureCubeFromResource(GPixelFormats[Format].UnrealFormat, SizeX, false, NumMips, 1, NumSamples, 1, ClearValueBinding, Image.image, SanitizedCreateFlags))
530       Выходит из ближайшего цикла или switch — break;
531     Ветка default
532       Вызывает UE_LOGF(LogHMD, Error, "Unsupported texture dimension")
533       Возвращает nullptr
536 Возвращает CreateXRSwapChain<FOpenXRSwapchain>(MoveTemp(TextureChain), (FTextureRHIRef&)TextureChain[0], Swapchain)
```

<a id="sym-719514"></a>

## CreateSwapchain_Vulkan

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 541 · function

```
FXRSwapChainPtr CreateSwapchain_Vulkan(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

AST · строки 541–623

```
543 Объявляет — TFunction<uint32(uint8)> ToPlatformFormat = [](uint8 InFormat) { // UE renders a gamma-corrected image so we need to use an sRGB format if available return GetIVulkanDynamicRHI()->RHIGetSwapChainVkFormat(static_cast<EPixelFormat>(InFormat)); };
548 Записывает в Format значение FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(InSession, Format, ToPlatformFormat)
549 Если (!Format)
551   Возвращает nullptr
554 Записывает в OutActualFormat значение Format
557 Объявляет — TArray<VkFormat> ViewFormatList;
558 Вызывает ViewFormatList.Add((VkFormat)ToPlatformFormat(Format))
559 Вызывает ViewFormatList.Add((VkFormat)GPixelFormats[Format].PlatformFormat)
560 Объявляет — XrVulkanSwapchainFormatListCreateInfoKHR FormatListInfo = { XR_TYPE_VULKAN_SWAPCHAIN_FORMAT_LIST_CREATE_INFO_KHR };
561 Записывает в FormatListInfo.viewFormatCount значение ViewFormatList.Num()
562 Записывает в FormatListInfo.viewFormats значение ViewFormatList.GetData()
568 Объявляет — void* Next = !(CreateFlags & TexCreate_SRGB) ? &FormatListInfo : nullptr;
570 Объявляет — XrSwapchainCreateInfoFoveationFB FoveationCreateInfo { XR_TYPE_SWAPCHAIN_CREATE_INFO_FOVEATION_FB };
571 Объявляет — XrVulkanSwapchainCreateInfoMETA VulkanMetaCreateInfo { XR_TYPE_VULKAN_SWAPCHAIN_CREATE_INFO_META };
572 Если (EnumHasAllFlags(AuxiliaryCreateFlags, TexCreate_Foveation))
574   Записывает в FoveationCreateInfo.next значение Next
575   Записывает в FoveationCreateInfo.flags значение XR_SWAPCHAIN_CREATE_FOVEATION_FRAGMENT_DENSITY_MAP_BIT_FB
577   Записывает в Next значение &FoveationCreateInfo
579   Если (GRHISupportsVariableRateShadingImageOffsets)
581     Записывает в VulkanMetaCreateInfo.next значение &FoveationCreateInfo
582     Записывает в VulkanMetaCreateInfo.additionalUsageFlags значение 0
583     Записывает в VulkanMetaCreateInfo.additionalCreateFlags значение VK_IMAGE_CREATE_FRAGMENT_DENSITY_MAP_OFFSET_BIT_EXT
585     Записывает в Next значение &VulkanMetaCreateInfo
588 Объявляет — XrSwapchain Swapchain = FOpenXRSwapchain::CreateSwapchain(InSession, ViewFormatList[0], SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, Next);
589 Если (!Swapchain)
591   Возвращает nullptr
594 Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
596 Объявляет — TArray<FTextureRHIRef> TextureChain;
597 Объявляет — TArray<XrSwapchainImageVulkanKHR> Images = EnumerateImages<XrSwapchainImageVulkanKHR>(Swapchain, XR_TYPE_SWAPCHAIN_IMAGE_VULKAN_KHR);
598 Если (Images.IsEmpty())
600   Вызывает UE_LOGF(LogHMD, Error, "Failed to enumerate Vulkan swapchain images")
601   Вызывает xrDestroySwapchain(Swapchain)
602   Возвращает nullptr
604 Объявляет — ETextureCreateFlags SanitizedCreateFlags = SanitizeTextureCreateFlags(CreateFlags);
605 Перебор — for (const auto& Image : Images)
607   Выбор ветви — switch (Dimension)
609     Ветка ETextureDimension::Texture2D
610       Вызывает TextureChain.Add(VulkanRHI->RHICreateTexture2DFromResource(GPixelFormats[Format].UnrealFormat, SizeX, SizeY, NumMips, NumSamples, Image.image, SanitizedCreateFlags, ClearValueBinding))
611       Выходит из ближайшего цикла или switch — break;
612     Ветка ETextureDimension::Texture2DArray
613       Вызывает TextureChain.Add(VulkanRHI->RHICreateTexture2DArrayFromResource(GPixelFormats[Format].UnrealFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Image.image, SanitizedCreateFlags, ClearValueBinding))
614       Выходит из ближайшего цикла или switch — break;
615     Ветка ETextureDimension::TextureCube
616       Вызывает TextureChain.Add(VulkanRHI->RHICreateTextureCubeFromResource(GPixelFormats[Format].UnrealFormat, SizeX, false, 1 , NumMips, Image.image, SanitizedCreateFlags, ClearValueBinding))
617       Выходит из ближайшего цикла или switch — break;
618     Ветка default
619       Возвращает nullptr
622 Возвращает CreateXRSwapChain<FOpenXRSwapchain>(MoveTemp(TextureChain), (FTextureRHIRef&)TextureChain[0], Swapchain)
```

<a id="sym-719515"></a>

## CreateSwapchain_Vulkan::__anonb900de650402

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD_Swapchain.cpp, строка 544 · function

```
CreateSwapchain_Vulkan::__anonb900de650402(uint8 InFormat)
```

Лямбда AST · строки 544–547

```
543 Захват лямбды — []
546 Возвращает GetIVulkanDynamicRHI()->RHIGetSwapChainVkFormat(static_cast<EPixelFormat>(InFormat))
```

<a id="sym-719516"></a>

## IOpenXRARModule::CreateARSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRARModule.h, строка 14 · prototype

```
class:IARSystemSupport * IOpenXRARModule::CreateARSystem()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719517"></a>

## IOpenXRARModule::SetTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRARModule.h, строка 15 · prototype

```
void IOpenXRARModule::SetTrackingSystem(class IXRTrackingSystem & InTrackingSystem)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719518"></a>

## IOpenXRARModule::GetExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRARModule.h, строка 16 · prototype

```
bool IOpenXRARModule::GetExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719519"></a>

## IOpenXRARModule::GetTrackedMeshHolder

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRARModule.h, строка 18 · prototype

```
class:IOpenXRARTrackedMeshHolder * IOpenXRARModule::GetTrackedMeshHolder()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719520"></a>

## IOpenXRARModule::Get

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRARModule.h, строка 26 · function

```
IOpenXRARModule & IOpenXRARModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< IOpenXRARModule >("OpenXRAR")
```

<a id="sym-719521"></a>

## IOpenXRARModule::IsAvailable

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRARModule.h, строка 36 · function

```
bool IOpenXRARModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded("OpenXRAR")
```

<a id="sym-719522"></a>

## IOpenXRCustomAnchorSupport::OnPinComponent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 23 · prototype

```
bool IOpenXRCustomAnchorSupport::OnPinComponent(class UARPin * Pin,XrSession InSession,XrSpace TrackingSpace,XrTime DisplayTime,float worldToMeterScale)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719523"></a>

## IOpenXRCustomAnchorSupport::OnRemovePin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 28 · prototype

```
void IOpenXRCustomAnchorSupport::OnRemovePin(class UARPin * Pin)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719524"></a>

## IOpenXRCustomAnchorSupport::OnUpdatePin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 30 · prototype

```
void IOpenXRCustomAnchorSupport::OnUpdatePin(class UARPin * Pin,XrSession InSession,XrSpace TrackingSpace,XrTime DisplayTime,float worldToMeterScale)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719525"></a>

## IOpenXRCustomAnchorSupport::IsLocalPinSaveSupported

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 36 · function

```
bool IOpenXRCustomAnchorSupport::IsLocalPinSaveSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-719526"></a>

## IOpenXRCustomAnchorSupport::ArePinsReadyToLoad

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 41 · function

```
bool IOpenXRCustomAnchorSupport::ArePinsReadyToLoad()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-719527"></a>

## IOpenXRCustomAnchorSupport::LoadARPins

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 46 · function

```
void IOpenXRCustomAnchorSupport::LoadARPins(XrSession InSession,TFunction<UARPin * (FName)> OnCreatePin)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-719528"></a>

## IOpenXRCustomAnchorSupport::SaveARPin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 50 · function

```
bool IOpenXRCustomAnchorSupport::SaveARPin(XrSession InSession,FName InName,UARPin * InPin)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-719529"></a>

## IOpenXRCustomAnchorSupport::RemoveSavedARPin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 55 · function

```
void IOpenXRCustomAnchorSupport::RemoveSavedARPin(XrSession InSession,FName InName)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-719530"></a>

## IOpenXRCustomAnchorSupport::RemoveAllSavedARPins

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 59 · function

```
void IOpenXRCustomAnchorSupport::RemoveAllSavedARPins(XrSession InSession)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-719531"></a>

## IOpenXRCustomCaptureSupport::OnGetCameraIntrinsics

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 68 · function

```
bool IOpenXRCustomCaptureSupport::OnGetCameraIntrinsics(struct FARCameraIntrinsics & OutCameraIntrinsics) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–71

```
70 Возвращает false
```

<a id="sym-719532"></a>

## IOpenXRCustomCaptureSupport::OnGetARTexture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 74 · function

```
class:UARTexture * IOpenXRCustomCaptureSupport::OnGetARTexture(EARTextureType TextureType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–77

```
76 Возвращает nullptr
```

<a id="sym-719533"></a>

## IOpenXRCustomCaptureSupport::OnToggleARCapture

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 79 · function

```
bool IOpenXRCustomCaptureSupport::OnToggleARCapture(const bool bOnOff)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-719534"></a>

## IOpenXRCustomCaptureSupport::GetCameraTransform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 84 · function

```
FTransform IOpenXRCustomCaptureSupport::GetCameraTransform() const
```

AST · строки 84–87

```
86 Возвращает FTransform::Identity
```

<a id="sym-719535"></a>

## IOpenXRCustomCaptureSupport::GetWorldSpaceRayFromCameraPoint

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 89 · function

```
FVector IOpenXRCustomCaptureSupport::GetWorldSpaceRayFromCameraPoint(FVector2D pixelCoordinate) const
```

AST · строки 89–92

```
91 Возвращает FVector::ZeroVector
```

<a id="sym-719536"></a>

## IOpenXRCustomCaptureSupport::IsEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 94 · function

```
bool IOpenXRCustomCaptureSupport::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-719537"></a>

## IOpenXRCustomCaptureSupport::OnLineTraceTrackedObjects

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 99 · function

```
TArray<FARTraceResult> IOpenXRCustomCaptureSupport::OnLineTraceTrackedObjects(const TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARCompositionComponent,const FVector Start,const FVector End,const EARLineTraceChannels TraceChannels)
```

AST · строки 99–102

```
101 Возвращает {}
```

<a id="sym-719538"></a>

## IOpenXRInputModule::~IOpenXRInputModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 109 · function

```
IOpenXRInputModule::~IOpenXRInputModule()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-719539"></a>

## IOpenXRInputModule::OnBeginSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 111 · prototype

```
void IOpenXRInputModule::OnBeginSession()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719540"></a>

## IOpenXRInputModule::OnDestroySession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 112 · prototype

```
void IOpenXRInputModule::OnDestroySession()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719541"></a>

## IOpenXRExtensionPlugin::~IOpenXRExtensionPlugin

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 125 · function

```
IOpenXRExtensionPlugin::~IOpenXRExtensionPlugin()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-719542"></a>

## IOpenXRExtensionPlugin::GetModularFeatureName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 127 · function

```
FName IOpenXRExtensionPlugin::GetModularFeatureName()
```

AST · строки 127–131

```
129 Объявляет — static FName OpenXRFeatureName = FName(TEXT("OpenXRExtension"));
130 Возвращает OpenXRFeatureName
```

<a id="sym-719543"></a>

## IOpenXRExtensionPlugin::RegisterOpenXRExtensionModularFeature

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 138 · function

```
void IOpenXRExtensionPlugin::RegisterOpenXRExtensionModularFeature()
```

AST · строки 138–141

```
140 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-719544"></a>

## IOpenXRExtensionPlugin::UnregisterOpenXRExtensionModularFeature

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 143 · function

```
void IOpenXRExtensionPlugin::UnregisterOpenXRExtensionModularFeature()
```

AST · строки 143–146

```
145 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-719545"></a>

## IOpenXRExtensionPlugin::GetDisplayName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 148 · function

```
FString IOpenXRExtensionPlugin::GetDisplayName()
```

AST · строки 148–151

```
150 Возвращает FString(TEXT("OpenXRExtensionPlugin"))
```

<a id="sym-719546"></a>

## IOpenXRExtensionPlugin::GetCustomLoader

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 156 · function

```
bool IOpenXRExtensionPlugin::GetCustomLoader(PFN_xrGetInstanceProcAddr * OutGetProcAddr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–159

```
158 Возвращает false
```

<a id="sym-719547"></a>

## IOpenXRExtensionPlugin::InsertOpenXRAPILayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 166 · function

```
bool IOpenXRExtensionPlugin::InsertOpenXRAPILayer(PFN_xrGetInstanceProcAddr & InOutGetProcAddr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–169

```
168 Возвращает false
```

<a id="sym-719548"></a>

## IOpenXRExtensionPlugin::IsStandaloneStereoOnlyDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 175 · function

```
bool IOpenXRExtensionPlugin::IsStandaloneStereoOnlyDevice()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–178

```
177 Возвращает false
```

<a id="sym-719549"></a>

## IOpenXRExtensionPlugin::GetCustomRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 184 · function

```
class:FOpenXRRenderBridge * IOpenXRExtensionPlugin::GetCustomRenderBridge(XrInstance InInstance)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 184–187

```
186 Возвращает nullptr
```

<a id="sym-719550"></a>

## IOpenXRExtensionPlugin::RequiresRHIContext

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 192 · function

```
bool IOpenXRExtensionPlugin::RequiresRHIContext() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–195

```
194 Возвращает false
```

<a id="sym-719551"></a>

## IOpenXRExtensionPlugin::GetRequiredExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 202 · function

```
bool IOpenXRExtensionPlugin::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–205

```
204 Возвращает true
```

<a id="sym-719552"></a>

## IOpenXRExtensionPlugin::GetOptionalExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 211 · function

```
bool IOpenXRExtensionPlugin::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 211–214

```
213 Возвращает true
```

<a id="sym-719553"></a>

## IOpenXRExtensionPlugin::GetBlockedOptionalExtensions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 228 · function

```
bool IOpenXRExtensionPlugin::GetBlockedOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–231

```
230 Возвращает false
```

<a id="sym-719554"></a>

## IOpenXRExtensionPlugin::GetInteractionProfiles

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 236 · function

```
bool IOpenXRExtensionPlugin::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–239

```
238 Возвращает false
```

<a id="sym-719555"></a>

## IOpenXRExtensionPlugin::GetSuggestedBindings

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 246 · function

```
bool IOpenXRExtensionPlugin::GetSuggestedBindings(XrPath InInteractionProfile,TArray<XrActionSuggestedBinding> & OutBindings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–249

```
248 Возвращает false
```

<a id="sym-719556"></a>

## IOpenXRExtensionPlugin::GetInputKeyOverrides

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 256 · function

```
bool IOpenXRExtensionPlugin::GetInputKeyOverrides(TArray<FInputKeyOpenXRProperties> & OutOverrides)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–259

```
258 Возвращает false
```

<a id="sym-719557"></a>

## IOpenXRExtensionPlugin::GetControllerModel

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 270 · function

```
bool IOpenXRExtensionPlugin::GetControllerModel(XrInstance InInstance,XrPath InInteractionProfile,XrPath InDevicePath,FSoftObjectPath & OutPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–273

```
272 Возвращает false
```

<a id="sym-719558"></a>

## IOpenXRExtensionPlugin::GetControllerModelsForCooking

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 278 · function

```
void IOpenXRExtensionPlugin::GetControllerModelsForCooking(TArray<FSoftObjectPath> & OutPaths)
```

AST · строки 278–280

```
279 Пустое тело функции.
```

<a id="sym-719559"></a>

## IOpenXRExtensionPlugin::GetSpectatorScreenController

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 287 · function

```
bool IOpenXRExtensionPlugin::GetSpectatorScreenController(FHeadMountedDisplayBase * InHMDBase,TUniquePtr<FDefaultSpectatorScreenController> & OutSpectatorScreenController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–290

```
289 Возвращает false
```

<a id="sym-719560"></a>

## IOpenXRExtensionPlugin::AttachActionSets

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 296 · function

```
void IOpenXRExtensionPlugin::AttachActionSets(TSet<XrActionSet> & OutActionSets)
```

AST · строки 296–298

```
297 Пустое тело функции.
```

<a id="sym-719561"></a>

## IOpenXRExtensionPlugin::GetActiveActionSetsForSync

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 303 · function

```
void IOpenXRExtensionPlugin::GetActiveActionSetsForSync(TArray<XrActiveActionSet> & OutActiveSets)
```

AST · строки 303–305

```
304 Пустое тело функции.
```

<a id="sym-719562"></a>

## IOpenXRExtensionPlugin::OnEvent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 310 · function

```
void IOpenXRExtensionPlugin::OnEvent(XrSession InSession,const XrEventDataBaseHeader * InHeader)
```

AST · строки 310–312

```
311 Пустое тело функции.
```

<a id="sym-719563"></a>

## IOpenXRExtensionPlugin::GetCustomAnchorSupport

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 315 · function

```
IOpenXRCustomAnchorSupport * IOpenXRExtensionPlugin::GetCustomAnchorSupport()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 315–315

```
315 Возвращает nullptr
```

<a id="sym-719564"></a>

## IOpenXRExtensionPlugin::GetCustomCaptureSupport

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 318 · function

```
IOpenXRCustomCaptureSupport * IOpenXRExtensionPlugin::GetCustomCaptureSupport(const EARCaptureType CaptureType)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 318–318

```
318 Возвращает nullptr
```

<a id="sym-719565"></a>

## IOpenXRExtensionPlugin::OnEnumerateViewConfigurationViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 320 · function

```
void * IOpenXRExtensionPlugin::OnEnumerateViewConfigurationViews(XrInstance InInstance,XrSystemId InSystem,XrViewConfigurationType InViewConfigurationType,uint32_t InViewIndex,void * InNext)
```

AST · строки 320–323

```
322 Возвращает InNext
```

<a id="sym-719566"></a>

## IOpenXRExtensionPlugin::OnLocateViews

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 325 · function

```
const void * IOpenXRExtensionPlugin::OnLocateViews(XrSession InSession,XrTime InDisplayTime,const void * InNext)
```

AST · строки 325–328

```
327 Возвращает InNext
```

<a id="sym-719567"></a>

## IOpenXRExtensionPlugin::OnCreateInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 335 · function

```
const void * IOpenXRExtensionPlugin::OnCreateInstance(class IOpenXRHMDModule * InModule,const void * InNext)
```

AST · строки 335–338

```
337 Возвращает InNext
```

<a id="sym-719568"></a>

## IOpenXRExtensionPlugin::PostCreateInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 340 · function

```
void IOpenXRExtensionPlugin::PostCreateInstance(XrInstance InInstance)
```

AST · строки 340–342

```
341 Пустое тело функции.
```

<a id="sym-719569"></a>

## IOpenXRExtensionPlugin::BindExtensionPluginDelegates

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 344 · function

```
void IOpenXRExtensionPlugin::BindExtensionPluginDelegates(class IOpenXRExtensionPluginDelegates & OpenXRHMD)
```

AST · строки 344–346

```
345 Пустое тело функции.
```

<a id="sym-719570"></a>

## IOpenXRExtensionPlugin::OnGetSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 348 · function

```
const void * IOpenXRExtensionPlugin::OnGetSystem(XrInstance InInstance,const void * InNext)
```

AST · строки 348–351

```
350 Возвращает InNext
```

<a id="sym-719571"></a>

## IOpenXRExtensionPlugin::PostGetSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 353 · function

```
void IOpenXRExtensionPlugin::PostGetSystem(XrInstance InInstance,XrSystemId InSystem)
```

AST · строки 353–355

```
354 Пустое тело функции.
```

<a id="sym-719572"></a>

## IOpenXRExtensionPlugin::OnCreateSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 357 · function

```
const void * IOpenXRExtensionPlugin::OnCreateSession(XrInstance InInstance,XrSystemId InSystem,const void * InNext)
```

AST · строки 357–360

```
359 Возвращает InNext
```

<a id="sym-719573"></a>

## IOpenXRExtensionPlugin::PostCreateSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 362 · function

```
void IOpenXRExtensionPlugin::PostCreateSession(XrSession InSession)
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-719574"></a>

## IOpenXRExtensionPlugin::OnBeginSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 366 · function

```
const void * IOpenXRExtensionPlugin::OnBeginSession(XrSession InSession,const void * InNext)
```

AST · строки 366–369

```
368 Возвращает InNext
```

<a id="sym-719575"></a>

## IOpenXRExtensionPlugin::OnDestroySession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 371 · function

```
void IOpenXRExtensionPlugin::OnDestroySession(XrSession InSession)
```

AST · строки 371–373

```
372 Пустое тело функции.
```

<a id="sym-719576"></a>

## IOpenXRExtensionPlugin::OnWaitFrame

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 376 · function

```
void * IOpenXRExtensionPlugin::OnWaitFrame(XrSession InSession,void * InNext)
```

AST · строки 376–379

```
378 Возвращает InNext
```

<a id="sym-719577"></a>

## IOpenXRExtensionPlugin::OnBeginRendering_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 381 · function

```
void IOpenXRExtensionPlugin::OnBeginRendering_GameThread(XrSession InSession,FSceneViewFamily & InViewFamily,TArrayView<const uint32> VisibleLayers)
```

AST · строки 381–383

```
382 Пустое тело функции.
```

<a id="sym-719578"></a>

## IOpenXRExtensionPlugin::OnBeginRendering_RenderThread_PreDeviceLocationUpdate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 385 · function

```
void IOpenXRExtensionPlugin::OnBeginRendering_RenderThread_PreDeviceLocationUpdate(XrSession InSession,FRDGBuilder & GraphBuilder)
```

AST · строки 385–387

```
386 Пустое тело функции.
```

<a id="sym-719579"></a>

## IOpenXRExtensionPlugin::OnBeginRendering_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 389 · function

```
void IOpenXRExtensionPlugin::OnBeginRendering_RenderThread(XrSession InSession,FRDGBuilder & GraphBuilder)
```

AST · строки 389–391

```
390 Пустое тело функции.
```

<a id="sym-719580"></a>

## IOpenXRExtensionPlugin::PostBeginFrame_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 393 · function

```
void IOpenXRExtensionPlugin::PostBeginFrame_RHIThread(XrTime PredictedDisplayTime)
```

AST · строки 393–395

```
394 Пустое тело функции.
```

<a id="sym-719581"></a>

## IOpenXRExtensionPlugin::GetPreferredSwapchainFormat

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 401 · function

```
const uint8 IOpenXRExtensionPlugin::GetPreferredSwapchainFormat(uint8 RequestedFormat)
```

AST · строки 401–404

```
403 Возвращает PF_Unknown
```

<a id="sym-719582"></a>

## IOpenXRExtensionPlugin::OnBeginFrame_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 407 · function

```
const void * IOpenXRExtensionPlugin::OnBeginFrame_RHIThread(XrSession InSession,XrTime DisplayTime,const void * InNext)
```

AST · строки 407–410

```
409 Возвращает InNext
```

<a id="sym-719583"></a>

## IOpenXRExtensionPlugin::OnBeginProjectionView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 412 · function

```
const void * IOpenXRExtensionPlugin::OnBeginProjectionView(XrSession InSession,int32 InLayerIndex,int32 InViewIndex,const void * InNext)
```

AST · строки 412–415

```
414 Возвращает InNext
```

<a id="sym-719584"></a>

## IOpenXRExtensionPlugin::OnBeginDepthInfo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 417 · function

```
const void * IOpenXRExtensionPlugin::OnBeginDepthInfo(XrSession InSession,int32 InLayerIndex,int32 InViewIndex,const void * InNext)
```

AST · строки 417–420

```
419 Возвращает InNext
```

<a id="sym-719585"></a>

## IOpenXRExtensionPlugin::OnCreateLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 423 · function

```
void IOpenXRExtensionPlugin::OnCreateLayer(uint32 LayerId)
```

AST · строки 423–425

```
424 Пустое тело функции.
```

<a id="sym-719586"></a>

## IOpenXRExtensionPlugin::OnDestroyLayer

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 428 · function

```
void IOpenXRExtensionPlugin::OnDestroyLayer(uint32 LayerId)
```

AST · строки 428–430

```
429 Пустое тело функции.
```

<a id="sym-719587"></a>

## IOpenXRExtensionPlugin::OnSetLayerDesc

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 433 · function

```
void IOpenXRExtensionPlugin::OnSetLayerDesc(uint32 LayerId)
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-719588"></a>

## IOpenXRExtensionPlugin::UpdateCompositionLayers_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 437 · function

```
void IOpenXRExtensionPlugin::UpdateCompositionLayers_RHIThread(XrSession InSession,TArray<XrCompositionLayerBaseHeader * > & Headers)
```

AST · строки 437–439

```
438 Пустое тело функции.
```

<a id="sym-719589"></a>

## IOpenXRExtensionPlugin::OnEndProjectionLayer_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 442 · function

```
const void * IOpenXRExtensionPlugin::OnEndProjectionLayer_RHIThread(XrSession InSession,int32 InLayerIndex,const void * InNext,XrCompositionLayerFlags & OutFlags)
```

AST · строки 442–445

```
444 Возвращает InNext
```

<a id="sym-719590"></a>

## IOpenXRExtensionPlugin::OnSuggestBindings

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 448 · function

```
const void * IOpenXRExtensionPlugin::OnSuggestBindings(XrPath InteractionProfile,const void * InNext)
```

AST · строки 448–451

```
450 Возвращает InNext
```

<a id="sym-719591"></a>

## IOpenXRExtensionPlugin::OnEndFrame

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 454 · function

```
const void * IOpenXRExtensionPlugin::OnEndFrame(XrSession InSession,XrTime DisplayTime,const void * InNext)
```

AST · строки 454–457

```
456 Возвращает InNext
```

<a id="sym-719592"></a>

## IOpenXRExtensionPlugin::OnCreateActionSet

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 460 · function

```
const void * IOpenXRExtensionPlugin::OnCreateActionSet(XrActionSetCreateInfo InCreateInfo,const void * InNext)
```

AST · строки 460–463

```
462 Возвращает InNext
```

<a id="sym-719593"></a>

## IOpenXRExtensionPlugin::PostCreateActionSet

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 466 · function

```
void IOpenXRExtensionPlugin::PostCreateActionSet(XrActionSet InActionSet)
```

AST · строки 466–468

```
467 Пустое тело функции.
```

<a id="sym-719594"></a>

## IOpenXRExtensionPlugin::OnCreateAction

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 471 · function

```
const void * IOpenXRExtensionPlugin::OnCreateAction(XrActionCreateInfo InCreateInfo,const void * InNext)
```

AST · строки 471–474

```
473 Возвращает InNext
```

<a id="sym-719595"></a>

## IOpenXRExtensionPlugin::PostCreateAction

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 477 · function

```
void IOpenXRExtensionPlugin::PostCreateAction(XrAction InAction)
```

AST · строки 477–479

```
478 Пустое тело функции.
```

<a id="sym-719596"></a>

## IOpenXRExtensionPlugin::OnActionSetAttach

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 482 · function

```
const void * IOpenXRExtensionPlugin::OnActionSetAttach(XrSessionActionSetsAttachInfo InAttachInfo,const void * InNext)
```

AST · строки 482–485

```
484 Возвращает InNext
```

<a id="sym-719597"></a>

## IOpenXRExtensionPlugin::OnSyncActions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 488 · function

```
const void * IOpenXRExtensionPlugin::OnSyncActions(XrSession InSession,const void * InNext)
```

AST · строки 488–491

```
490 Возвращает InNext
```

<a id="sym-719598"></a>

## IOpenXRExtensionPlugin::UpdateDeviceLocations

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 494 · function

```
void IOpenXRExtensionPlugin::UpdateDeviceLocations(XrSession InSession,XrTime DisplayTime,XrSpace TrackingSpace)
```

AST · строки 494–496

```
495 Пустое тело функции.
```

<a id="sym-719599"></a>

## IOpenXRExtensionPlugin::PostSyncActions

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 499 · function

```
void IOpenXRExtensionPlugin::PostSyncActions(XrSession InSession)
```

AST · строки 499–501

```
500 Пустое тело функции.
```

<a id="sym-719600"></a>

## IOpenXRExtensionPlugin::OnSetDeviceProperty

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 504 · function

```
void IOpenXRExtensionPlugin::OnSetDeviceProperty(XrSession InSession,int32 ControllerId,const FInputDeviceProperty * Property)
```

AST · строки 504–506

```
505 Пустое тело функции.
```

<a id="sym-719601"></a>

## IOpenXRExtensionPlugin::UseCustomReferenceSpaceType

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 509 · function

```
bool IOpenXRExtensionPlugin::UseCustomReferenceSpaceType(XrReferenceSpaceType & OutReferenceSpaceType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 509–512

```
511 Возвращает false
```

<a id="sym-719602"></a>

## IOpenXRExtensionPlugin::OnStartARSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 521 · function

```
void IOpenXRExtensionPlugin::OnStartARSession(class UARSessionConfig * SessionConfig)
```

AST · строки 521–521

```
521 Пустое тело функции.
```

<a id="sym-719603"></a>

## IOpenXRExtensionPlugin::OnPauseARSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 524 · function

```
void IOpenXRExtensionPlugin::OnPauseARSession()
```

AST · строки 524–524

```
524 Пустое тело функции.
```

<a id="sym-719604"></a>

## IOpenXRExtensionPlugin::OnStopARSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 527 · function

```
void IOpenXRExtensionPlugin::OnStopARSession()
```

AST · строки 527–527

```
527 Пустое тело функции.
```

<a id="sym-719605"></a>

## IOpenXRExtensionPlugin::OnCreateHandTracker

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPlugin.h, строка 529 · function

```
const void * IOpenXRExtensionPlugin::OnCreateHandTracker(const void * InNext)
```

AST · строки 529–529

```
529 Возвращает InNext
```

<a id="sym-719606"></a>

## FOpenXRExtensionChainStruct::~FOpenXRExtensionChainStruct

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPluginDelegates.h, строка 33 · function

```
FOpenXRExtensionChainStruct::~FOpenXRExtensionChainStruct()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-719607"></a>

## TOpenXRExtensionChainStruct::TOpenXRExtensionChainStruct

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPluginDelegates.h, строка 40 · function

```
TOpenXRExtensionChainStruct::TOpenXRExtensionChainStruct(void * Head,XrStructureType XRType)
```

AST · строки 40–46

```
42 Объявляет — XrBaseOutStructure* HeadStructure = (XrBaseOutStructure*)Head;
43 Записывает в Data.type значение XRType
44 Записывает в Data.next значение HeadStructure->next
45 Записывает в HeadStructure->next значение (XrBaseOutStructure*)&Data
```

<a id="sym-719608"></a>

## TOpenXRExtensionChainStruct::~TOpenXRExtensionChainStruct

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPluginDelegates.h, строка 47 · function

```
TOpenXRExtensionChainStruct::~TOpenXRExtensionChainStruct()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-719609"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPluginDelegates.h, строка 52 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FApplyHapticFeedbackAddChainStructsDelegate,XrHapticVibration *,FOpenXRExtensionChainStructPtrs &,struct FHapticFeedbackBuffer *)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyHapticFeedbackAddChainStructsDelegate,XrHapticVibration *,FOpenXRExtensionChainStructPtrs &,struct FHapticFeedbackBuffer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-719610"></a>

## IOpenXRExtensionPluginDelegates::GetApplyHapticFeedbackAddChainStructsDelegate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRExtensionPluginDelegates.h, строка 57 · prototype

```
FApplyHapticFeedbackAddChainStructsDelegate & IOpenXRExtensionPluginDelegates::GetApplyHapticFeedbackAddChainStructsDelegate()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719611"></a>

## IOpenXRHMD::SetInputModule

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 34 · prototype

```
void IOpenXRHMD::SetInputModule(class IOpenXRInputModule * InInputModule)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719612"></a>

## IOpenXRHMD::IsInitialized

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 36 · prototype

```
bool IOpenXRHMD::IsInitialized() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719613"></a>

## IOpenXRHMD::IsRunning

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 37 · prototype

```
bool IOpenXRHMD::IsRunning() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719614"></a>

## IOpenXRHMD::IsFocused

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 38 · prototype

```
bool IOpenXRHMD::IsFocused() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719615"></a>

## IOpenXRHMD::AddTrackedDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 40 · prototype

```
int32 IOpenXRHMD::AddTrackedDevice(XrAction Action,XrPath Path)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719616"></a>

## IOpenXRHMD::AddTrackedDevice

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 41 · prototype

```
int32 IOpenXRHMD::AddTrackedDevice(XrAction Action,XrPath Path,XrPath SubactionPath)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719617"></a>

## IOpenXRHMD::ResetTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 42 · prototype

```
void IOpenXRHMD::ResetTrackedDevices()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719618"></a>

## IOpenXRHMD::GetTrackedDevicePath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 43 · prototype

```
XrPath IOpenXRHMD::GetTrackedDevicePath(const int32 DeviceId)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719619"></a>

## IOpenXRHMD::GetTrackedDeviceSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 44 · prototype

```
XrSpace IOpenXRHMD::GetTrackedDeviceSpace(const int32 DeviceId)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719620"></a>

## IOpenXRHMD::IsExtensionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 46 · prototype

```
bool IOpenXRHMD::IsExtensionEnabled(const FString & Name) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719621"></a>

## IOpenXRHMD::IsOpenXRAPIVersionMet

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 47 · prototype

```
bool IOpenXRHMD::IsOpenXRAPIVersionMet(EOpenXRAPIVersion Version) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719622"></a>

## IOpenXRHMD::GetInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 48 · prototype

```
XrInstance IOpenXRHMD::GetInstance()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719623"></a>

## IOpenXRHMD::GetSystem

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 49 · prototype

```
XrSystemId IOpenXRHMD::GetSystem()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719624"></a>

## IOpenXRHMD::GetSession

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 50 · prototype

```
XrSession IOpenXRHMD::GetSession()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719625"></a>

## IOpenXRHMD::GetDisplayTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 51 · prototype

```
XrTime IOpenXRHMD::GetDisplayTime() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719626"></a>

## IOpenXRHMD::GetTrackingSpace

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 52 · prototype

```
XrSpace IOpenXRHMD::GetTrackingSpace() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719627"></a>

## IOpenXRHMD::GetIOpenXRExtensionPluginDelegates

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 54 · prototype

```
class:IOpenXRExtensionPluginDelegates & IOpenXRHMD::GetIOpenXRExtensionPluginDelegates()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719628"></a>

## IOpenXRHMD::GetIsTracked

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 56 · prototype

```
bool IOpenXRHMD::GetIsTracked(int32 DeviceId)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719629"></a>

## IOpenXRHMD::GetPoseForTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 57 · prototype

```
bool IOpenXRHMD::GetPoseForTime(int32 DeviceId,FTimespan Timespan,bool & OutTimeWasUsed,FQuat & CurrentOrientation,FVector & CurrentPosition,bool & bProvidedLinearVelocity,FVector & LinearVelocity,bool & bProvidedAngularVelocity,FVector & AngularVelocityAsAxisAndLength,bool & bProvidedLinearAcceleration,FVector & LinearAcceleration,float WorldToMetersScale)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719630"></a>

## IOpenXRHMD::GetExtensionPlugins

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 59 · prototype

```
TArray<class IOpenXRExtensionPlugin * > & IOpenXRHMD::GetExtensionPlugins()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719631"></a>

## IOpenXRHMD::SetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 61 · prototype

```
void IOpenXRHMD::SetEnvironmentBlendMode(XrEnvironmentBlendMode NewBlendMode)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719632"></a>

## IOpenXRHMD::GetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 62 · prototype

```
XrEnvironmentBlendMode IOpenXRHMD::GetEnvironmentBlendMode()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719633"></a>

## IOpenXRHMD::GetSupportedEnvironmentBlendModes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 63 · prototype

```
TArray<XrEnvironmentBlendMode> IOpenXRHMD::GetSupportedEnvironmentBlendModes() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719634"></a>

## IOpenXRHMD::GetFullFOVInformation

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 65 · prototype

```
void IOpenXRHMD::GetFullFOVInformation(TArray<XrFovf> & FovInfos) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719635"></a>

## IOpenXRHMD::AllocateSwapchainTextures_RenderThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMD.h, строка 67 · prototype

```
bool IOpenXRHMD::AllocateSwapchainTextures_RenderThread(const FOpenXRSwapchainProperties & InSwapchainProperies,FXRSwapChainPtr & InOutSwapchain,uint8 & OutActualFormat)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719636"></a>

## IOpenXRHMDModule::Get

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 26 · function

```
IOpenXRHMDModule & IOpenXRHMDModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< IOpenXRHMDModule >( "OpenXRHMD" )
```

<a id="sym-719637"></a>

## IOpenXRHMDModule::IsAvailable

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 36 · function

```
bool IOpenXRHMDModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "OpenXRHMD" )
```

<a id="sym-719638"></a>

## IOpenXRHMDModule::IsExtensionAvailable

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 41 · prototype

```
bool IOpenXRHMDModule::IsExtensionAvailable(const FString & Name) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719639"></a>

## IOpenXRHMDModule::IsExtensionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 42 · prototype

```
bool IOpenXRHMDModule::IsExtensionEnabled(const FString & Name) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719640"></a>

## IOpenXRHMDModule::IsLayerAvailable

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 44 · prototype

```
bool IOpenXRHMDModule::IsLayerAvailable(const FString & Name) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719641"></a>

## IOpenXRHMDModule::IsLayerEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 45 · prototype

```
bool IOpenXRHMDModule::IsLayerEnabled(const FString & Name) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719642"></a>

## IOpenXRHMDModule::GetInstance

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 47 · prototype

```
XrInstance IOpenXRHMDModule::GetInstance() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719643"></a>

## IOpenXRHMDModule::GetSystemId

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 48 · prototype

```
XrSystemId IOpenXRHMDModule::GetSystemId() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719644"></a>

## IOpenXRHMDModule::ResolvePathToName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 50 · prototype

```
FName IOpenXRHMDModule::ResolvePathToName(XrPath Path)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719645"></a>

## IOpenXRHMDModule::ResolveNameToPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/IOpenXRHMDModule.h, строка 51 · prototype

```
XrPath IOpenXRHMDModule::ResolveNameToPath(FName Name)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719646"></a>

## FOpenXRAssetDirectory::LoadForCook

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRAssetDirectory.h, строка 12 · prototype

```
void FOpenXRAssetDirectory::LoadForCook()
```

[Разбор связанной реализации](symbols-0719.md#sym-718966)

<a id="sym-719647"></a>

## FOpenXRAssetDirectory::ReleaseAll

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRAssetDirectory.h, строка 13 · prototype

```
void FOpenXRAssetDirectory::ReleaseAll()
```

[Разбор связанной реализации](symbols-0719.md#sym-718967)

<a id="sym-719648"></a>

## UOpenXRBlueprintFunctionLibrary::SetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRBlueprintFunctionLibrary.h, строка 32 · prototype

```
void UOpenXRBlueprintFunctionLibrary::SetEnvironmentBlendMode(EOpenXREnvironmentBlendMode NewBlendMode)
```

[Разбор связанной реализации](symbols-0719.md#sym-718980)

Комментарий исходника

```
Sets the OpenXR environment blend mode.

@param NewBlendMode		The new blend mode to be set, if supported.
```

<a id="sym-719649"></a>

## UOpenXRBlueprintFunctionLibrary::GetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRBlueprintFunctionLibrary.h, строка 38 · prototype

```
EOpenXREnvironmentBlendMode UOpenXRBlueprintFunctionLibrary::GetEnvironmentBlendMode()
```

[Разбор связанной реализации](symbols-0719.md#sym-718981)

Комментарий исходника

```
Gets the OpenXR environment blend mode that is currently in use.
```

<a id="sym-719650"></a>

## UOpenXRBlueprintFunctionLibrary::GetSupportedEnvironmentBlendModes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRBlueprintFunctionLibrary.h, строка 44 · prototype

```
TArray<EOpenXREnvironmentBlendMode> UOpenXRBlueprintFunctionLibrary::GetSupportedEnvironmentBlendModes()
```

[Разбор связанной реализации](symbols-0719.md#sym-718982)

Комментарий исходника

```
Gets the OpenXR runtime's supported environment blend modes, sorted in order from highest to lowest runtime preference.
```

<a id="sym-719651"></a>

## UOpenXRBlueprintFunctionLibrary::IsCompositionLayerInvertedAlphaEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRBlueprintFunctionLibrary.h, строка 50 · prototype

```
bool UOpenXRBlueprintFunctionLibrary::IsCompositionLayerInvertedAlphaEnabled()
```

[Разбор связанной реализации](symbols-0719.md#sym-718983)

Комментарий исходника

```
Returns true if OpenXR composition layer inverted alpha is enabled.
```

<a id="sym-719652"></a>

## UOpenXRBlueprintFunctionLibrary::GetOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRBlueprintFunctionLibrary.h, строка 54 · prototype

```
FOpenXRHMD * UOpenXRBlueprintFunctionLibrary::GetOpenXRHMD()
```

[Разбор связанной реализации](symbols-0719.md#sym-718984)

<a id="sym-719653"></a>

## OpenXRResultToString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 11 · function

```
const TCHAR * OpenXRResultToString(XrResult e)
```

AST · строки 11–18

```
13 Выбор ветви — switch (e)
15   Вызывает XR_LIST_ENUM_XrResult(XR_ENUM_CASE_STR)
16   Ветка default
16     Возвращает TEXT("Unknown")
```

<a id="sym-719654"></a>

## OpenXRSessionStateToString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 21 · function

```
const TCHAR * OpenXRSessionStateToString(XrSessionState e)
```

AST · строки 21–28

```
23 Выбор ветви — switch (e)
25   Вызывает XR_LIST_ENUM_XrSessionState(XR_SESSION_STATE_STR)
26   Ветка default
26     Возвращает TEXT("Unknown")
```

<a id="sym-719655"></a>

## OpenXRReferenceSpaceTypeToString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 31 · function

```
const TCHAR * OpenXRReferenceSpaceTypeToString(XrReferenceSpaceType e)
```

AST · строки 31–38

```
33 Выбор ветви — switch (e)
35   Вызывает XR_LIST_ENUM_XrReferenceSpaceType(XR_REFERENCE_SPACE_TYPE_STR)
36   Ветка default
36     Возвращает TEXT("Unknown")
```

<a id="sym-719656"></a>

## ToFQuat

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 73 · function

```
FQuat ToFQuat(XrQuaternionf Quat)
```

Возвращает результат FQuat с аргументами -Quat.z, Quat.x, Quat.y, -Quat.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FQuat(-Quat.z, Quat.x, Quat.y, -Quat.w)
```

<a id="sym-719657"></a>

## ToXrQuat

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 78 · function

```
XrQuaternionf ToXrQuat(FQuat Quat)
```

AST · строки 78–81

```
80 Возвращает XrQuaternionf{ (float)Quat.Y, (float)Quat.Z, -(float)Quat.X, -(float)Quat.W }
```

<a id="sym-719658"></a>

## ToFVector

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 83 · function

```
FVector ToFVector(XrVector3f Vector,float Scale=1.0f)
```

Возвращает результат FVector с аргументами -Vector.z * Scale, Vector.x * Scale, Vector.y * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FVector(-Vector.z * Scale, Vector.x * Scale, Vector.y * Scale)
```

<a id="sym-719659"></a>

## ToFVector3f

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 88 · function

```
FVector3f ToFVector3f(XrVector3f Vector,float Scale=1.0f)
```

Возвращает результат FVector3f с аргументами -Vector.z * Scale, Vector.x * Scale, Vector.y * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FVector3f(-Vector.z * Scale, Vector.x * Scale, Vector.y * Scale)
```

<a id="sym-719660"></a>

## ToXrVector

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 93 · function

```
XrVector3f ToXrVector(FVector Vector,float Scale=1.0f)
```

AST · строки 93–99

```
95 Если (Vector.IsZero())
96   Возвращает XrVector3f{ 0.0f, 0.0f, 0.0f }
98 Возвращает XrVector3f{ (float)Vector.Y / Scale, (float)Vector.Z / Scale, (float)-Vector.X / Scale }
```

<a id="sym-719661"></a>

## ToFTransform

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 101 · function

```
FTransform ToFTransform(XrPosef Transform,float Scale=1.0f)
```

AST · строки 101–104

```
103 Возвращает FTransform(ToFQuat(Transform.orientation), ToFVector(Transform.position, Scale))
```

<a id="sym-719662"></a>

## ToXrPose

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 106 · function

```
XrPosef ToXrPose(FTransform Transform,float Scale=1.0f)
```

AST · строки 106–109

```
108 Возвращает XrPosef{ ToXrQuat(Transform.GetRotation()), ToXrVector(Transform.GetTranslation(), Scale) }
```

<a id="sym-719663"></a>

## ToFTimespan

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 111 · function

```
FTimespan ToFTimespan(XrTime Time)
```

AST · строки 111–116

```
115 Возвращает FTimespan((Time + 50) / 100)
```

<a id="sym-719664"></a>

## ToXrTime

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 118 · function

```
XrTime ToXrTime(FTimespan Time)
```

AST · строки 118–121

```
120 Возвращает Time.GetTicks() * 100
```

<a id="sym-719665"></a>

## ToFIntRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 123 · function

```
FIntRect ToFIntRect(XrRect2Di Rect)
```

Возвращает результат FIntRect с аргументами Rect.offset.x, Rect.offset.y, Rect.offset.x + Rect.extent.width, Rect.offset.y + Rect.extent.height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FIntRect(Rect.offset.x, Rect.offset.y, Rect.offset.x + Rect.extent.width, Rect.offset.y + Rect.extent.height)
```

<a id="sym-719666"></a>

## ToXrRect

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 128 · function

```
XrRect2Di ToXrRect(FIntRect Rect)
```

AST · строки 128–131

```
130 Возвращает XrRect2Di{ { Rect.Min.X, Rect.Min.Y }, { Rect.Width(), Rect.Height() } }
```

<a id="sym-719667"></a>

## ToFVector2D

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 133 · function

```
FVector2D ToFVector2D(XrVector2f Vector,float Scale=1.0f)
```

Возвращает результат FVector2D с аргументами Vector.x * Scale, Vector.y * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает FVector2D(Vector.x * Scale, Vector.y * Scale)
```

<a id="sym-719668"></a>

## ToXrVector2f

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 138 · function

```
XrVector2f ToXrVector2f(FVector2D Vector,float Scale=1.0f)
```

AST · строки 138–141

```
140 Возвращает XrVector2f{ (float)Vector.X / Scale, (float)Vector.Y / Scale }
```

<a id="sym-719669"></a>

## ToFVector2D

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 143 · function

```
FVector2D ToFVector2D(XrExtent2Df Extent,float Scale=1.0f)
```

Возвращает результат FVector2D с аргументами Extent.width * Scale, Extent.height * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FVector2D(Extent.width * Scale, Extent.height * Scale)
```

<a id="sym-719670"></a>

## ToXrExtent2D

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 148 · function

```
XrExtent2Df ToXrExtent2D(FVector2D Vector,float Scale=1.0f)
```

AST · строки 148–154

```
150 Если (Vector.IsZero())
151   Возвращает XrExtent2Df{ 0.0f, 0.0f }
153 Возвращает XrExtent2Df{ (float)Vector.X / Scale, (float)Vector.Y / Scale }
```

<a id="sym-719671"></a>

## ToXrPriority

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 156 · function

```
uint32 ToXrPriority(int32 Priority)
```

AST · строки 156–161

```
160 Возвращает (uint32)Priority ^ (1 << 31)
```

<a id="sym-719672"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 180 · prototype

```
ENUM_CLASS_FLAGS(EOpenXRLayerCreationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-719673"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 195 · prototype

```
FOpenXRPath::FOpenXRPath(XrPath InPath)
```

[Разбор связанной реализации](symbols-0719.md#sym-718985)

<a id="sym-719674"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 200 · prototype

```
FOpenXRPath::FOpenXRPath(FName InName)
```

[Разбор связанной реализации](symbols-0719.md#sym-718986)

Комментарий исходника

```
Efficiently converts an FName to an XrPath
```

<a id="sym-719675"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 205 · prototype

```
FOpenXRPath::FOpenXRPath(const char * PathString)
```

[Разбор связанной реализации](symbols-0719.md#sym-718987)

Комментарий исходника

```
Converts a string to an XrPath
```

<a id="sym-719676"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 206 · prototype

```
FOpenXRPath::FOpenXRPath(const FString & PathString)
```

[Разбор связанной реализации](symbols-0719.md#sym-718988)

<a id="sym-719677"></a>

## FOpenXRPath::ToString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 213 · prototype

```
FString FOpenXRPath::ToString() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718989)

Комментарий исходника

```
Converts an XrPath to a readable format

@return String representation of the path
```

<a id="sym-719678"></a>

## FOpenXRPath::GetStringLength

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 218 · prototype

```
uint32 FOpenXRPath::GetStringLength() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718990)

Комментарий исходника

```
Get the number of characters, excluding null-terminator, that ToString() would yield
```

<a id="sym-719679"></a>

## FOpenXRPath::ToName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 225 · prototype

```
FName FOpenXRPath::ToName() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718991)

Комментарий исходника

```
Efficiently converts an XrPath to an FName

@return FName representing the path
```

<a id="sym-719680"></a>

## FOpenXRPath::ToXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 227 · function

```
XrPath FOpenXRPath::ToXRPath() const
```

AST · строки 227–227

```
227 Возвращает Path
```

<a id="sym-719681"></a>

## FOpenXRPath::operator bool

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 229 · function

```
FOpenXRPath::operator bool() const
```

Результат определяет оператор != для левого операнда Path и правого операнда XR_NULL_PATH.

Границы Ctags · строки 229–229

```
229 Возвращает Path != XR_NULL_PATH
```

<a id="sym-719682"></a>

## FOpenXRPath::operator XrPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 230 · function

```
FOpenXRPath::operator XrPath() const
```

Границы Ctags · строки 230–230

```
230 Возвращает Path
```

<a id="sym-719683"></a>

## FOpenXRPath::operator FString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 231 · function

```
FOpenXRPath::operator FString() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 231–231

```
231 Возвращает ToString()
```

<a id="sym-719684"></a>

## FOpenXRPath::operator FName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 232 · function

```
FOpenXRPath::operator FName() const
```

Возвращает результат ToName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–232

```
232 Возвращает ToName()
```

<a id="sym-719685"></a>

## FOpenXRPath::operator /

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 237 · function

```
FOpenXRPath FOpenXRPath::operator /(const char * Suffix) const
```

AST · строки 237–237

```
237 Возвращает FOpenXRPath(ToString() / Suffix)
```

<a id="sym-719686"></a>

## FOpenXRPath::operator /

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 238 · function

```
FOpenXRPath FOpenXRPath::operator /(FString Suffix) const
```

AST · строки 238–238

```
238 Возвращает FOpenXRPath(ToString() / Suffix)
```

<a id="sym-719687"></a>

## FOpenXRPath::operator /

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 239 · function

```
FOpenXRPath FOpenXRPath::operator /(FOpenXRPath Suffix) const
```

AST · строки 239–239

```
239 Возвращает FOpenXRPath(ToString() / Suffix)
```

<a id="sym-719688"></a>

## OpenXRDynamicAPI::ENUM_XR_ENTRYPOINTS_GLOBAL

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 309 · prototype

```
OpenXRDynamicAPI::ENUM_XR_ENTRYPOINTS_GLOBAL(DECLARE_XR_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-518)

<a id="sym-719689"></a>

## OpenXRDynamicAPI::ENUM_XR_ENTRYPOINTS

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 310 · prototype

```
OpenXRDynamicAPI::ENUM_XR_ENTRYPOINTS(DECLARE_XR_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-517)

<a id="sym-719690"></a>

## PreInitOpenXRCore

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 319 · prototype

```
bool PreInitOpenXRCore(PFN_xrGetInstanceProcAddr InGetProcAddr)
```

[Разбор связанной реализации](symbols-0719.md#sym-718995)

Комментарий исходника

```
Initialize essential OpenXR functions.
@returns true if initialization was successful.
```

<a id="sym-719691"></a>

## InitOpenXRCore

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 325 · prototype

```
bool InitOpenXRCore(XrInstance Instance)
```

[Разбор связанной реализации](symbols-0719.md#sym-718996)

Комментарий исходника

```
Initialize core OpenXR functions.
@returns true if initialization was successful.
```

<a id="sym-719692"></a>

## EnumerateOpenXRApiLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 327 · prototype

```
void EnumerateOpenXRApiLayers(TArray<XrApiLayerProperties> & OutProperties)
```

[Разбор связанной реализации](symbols-0719.md#sym-718997)

<a id="sym-719693"></a>

## FilterActionName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 329 · function

```
void FilterActionName(const char * InActionName,char * OutActionName)
```

AST · строки 329–341

```
331 Операция — static_assert(XR_MAX_ACTION_NAME_SIZE == XR_MAX_ACTION_SET_NAME_SIZE);
334 Объявляет — size_t i;
335 Цикл — for (i = 0; i < XR_MAX_ACTION_NAME_SIZE - 1 && InActionName[i] != '\0'; i++)
337   Объявляет — unsigned char c = InActionName[i];
338   Записывает в OutActionName[i] значение (c == ' ') ? '-' : isalnum(c) ? tolower(c) : '_'
340 Записывает в OutActionName[i] значение '\0'
```

<a id="sym-719694"></a>

## OpenXR::FindChainedStructByType

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 346 · function

```
T * OpenXR::FindChainedStructByType(void * Head,XrStructureType XRType)
```

AST · строки 346–361

```
348 Объявляет — XrBaseOutStructure* Ptr = (XrBaseOutStructure*)Head;
349 Цикл с условием — while (Ptr)
351   Если (Ptr->type == XRType)
353     Возвращает (T*)Ptr
355   Иначе
357     Записывает в Ptr значение Ptr->next
360 Возвращает nullptr
```

<a id="sym-719695"></a>

## OpenXR::FindChainedStructByType

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 364 · function

```
const T * OpenXR::FindChainedStructByType(const void * Head,XrStructureType XRType)
```

AST · строки 364–379

```
366 Объявляет — const XrBaseInStructure* Ptr = (XrBaseInStructure*)Head;
367 Цикл с условием — while (Ptr)
369   Если (Ptr->type == XRType)
371     Возвращает (const T*)Ptr
373   Иначе
375     Записывает в Ptr значение Ptr->next
378 Возвращает nullptr
```

<a id="sym-719696"></a>

## OpenXR::AppendChainStruct

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRCore.h, строка 381 · function

```
void OpenXR::AppendChainStruct(void * & Tail,void * NewTail)
```

AST · строки 381–390

```
383 Объявляет — XrBaseOutStructure*& TailXR = reinterpret_cast<XrBaseOutStructure*&>(Tail);
384 Объявляет — XrBaseOutStructure*& NewTailXR = reinterpret_cast<XrBaseOutStructure*&>(NewTail);
386 Вызывает check(TailXR->next == nullptr)
387 Вызывает check(NewTailXR->next == nullptr)
388 Записывает в TailXR->next значение NewTailXR
389 Записывает в Tail значение NewTailXR
```

<a id="sym-719697"></a>

## UOpenXRHMDSettings::GetCategoryName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Public/OpenXRHMDSettings.h, строка 64 · function

```
FName UOpenXRHMDSettings::GetCategoryName() const
```

AST · строки 64–64

```
64 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-719698"></a>

## ToActionType

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 48 · function

```
XrActionType ToActionType(EInputActionValueType ValueType)
```

AST · строки 48–62

```
50 Выбор ветви — switch (ValueType)
52   Ветка EInputActionValueType::Boolean
52     Возвращает XR_ACTION_TYPE_BOOLEAN_INPUT
53   Ветка EInputActionValueType::Axis1D
53     Возвращает XR_ACTION_TYPE_FLOAT_INPUT
54   Ветка EInputActionValueType::Axis2D
54     Возвращает XR_ACTION_TYPE_VECTOR2F_INPUT
55   Ветка EInputActionValueType::Axis3D
57     Вызывает ensure(false)
58     Возвращает XR_ACTION_TYPE_VECTOR2F_INPUT
60 Вызывает ensure(false)
61 Возвращает (XrActionType)0
```

<a id="sym-719699"></a>

## FOpenXRInputPlugin::CreateInputDevice

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 64 · function

```
TSharedPtr<class IInputDevice> FOpenXRInputPlugin::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 64–69

```
66 Если (InputDevice)
67   Вызывает InputDevice->SetMessageHandler(InMessageHandler)
68 Возвращает InputDevice
```

<a id="sym-719700"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 71 · function

```
IMPLEMENT_MODULE(FOpenXRInputPlugin,OpenXRInput)
```

Границы Ctags · строки 71–76

```
75 Пустое тело функции.
```

<a id="sym-719701"></a>

## FOpenXRInputPlugin::~FOpenXRInputPlugin

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 78 · function

```
FOpenXRInputPlugin::~FOpenXRInputPlugin()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-719702"></a>

## FOpenXRInputPlugin::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 82 · function

```
void FOpenXRInputPlugin::StartupModule()
```

AST · строки 82–88

```
85 Записывает в InputDevice значение MakeShared<FOpenXRInput>(GEngine->XRSystem.Get())
87 Вызывает IOpenXRInputPlugin::StartupModule()
```

<a id="sym-719703"></a>

## FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 90 · function

```
FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction(XrActionSet InActionSet,XrActionType InActionType,const FName & InName,const FString & InLocalizedName,const TArray<XrPath> & InSubactionPaths,const TObjectPtr<const UInputAction> & InObject,IOpenXRHMD * OpenXRHMD)
```

Выполняет присваивание Object из InObject. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 90–96

```
95 Записывает в Object значение InObject
```

<a id="sym-719704"></a>

## FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 98 · function

```
FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction(XrActionSet InActionSet,XrActionType InActionType,const FName & InName,const FString & InLocalizedName,const TArray<XrPath> & InSubactionPaths,IOpenXRHMD * OpenXRHMD)
```

Границы Ctags · строки 98–143

```
107 Объявляет — char ActionName[NAME_SIZE];
108 Вызывает Name.GetPlainANSIString(ActionName)
110 Объявляет — XrActionCreateInfo Info;
111 Записывает в Info.type значение XR_TYPE_ACTION_CREATE_INFO
112 Записывает в Info.next значение nullptr
113 Вызывает FilterActionName(ActionName, Info.actionName)
114 Записывает в Info.actionType значение Type
115 Записывает в Info.countSubactionPaths значение InSubactionPaths.Num()
116 Записывает в Info.subactionPaths значение InSubactionPaths.GetData()
117 Если (!InLocalizedName.IsEmpty())
119   Вызывает FTCHARToUTF8_Convert::Convert(Info.localizedActionName, XR_MAX_LOCALIZED_ACTION_NAME_SIZE, *InLocalizedName, InLocalizedName.Len() + 1)
121 Иначе
123   Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, ActionName, XR_MAX_LOCALIZED_ACTION_NAME_SIZE)
126 Если (OpenXRHMD)
128   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
130     Записывает в Info.next значение Plugin->OnCreateAction(Info, Info.next)
134 Вызывает XR_ENSURE(xrCreateAction(Set, &Info, &Handle))
136 Если (OpenXRHMD)
138   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
140     Вызывает Plugin->PostCreateAction(Handle)
```

<a id="sym-719705"></a>

## FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 145 · function

```
FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet(XrInstance InInstance,const FName & InName,const FString & InLocalizedName,uint32 InPriority,const TObjectPtr<const UInputMappingContext> & InObject,IOpenXRHMD * OpenXRHMD)
```

Выполняет присваивание Object из InObject. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 145–151

```
150 Записывает в Object значение InObject
```

<a id="sym-719706"></a>

## FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 153 · function

```
FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet(XrInstance InInstance,const FName & InName,const FString & InLocalizedName,uint32 InPriority,IOpenXRHMD * OpenXRHMD)
```

Границы Ctags · строки 153–196

```
160 Объявляет — char ActionName[NAME_SIZE];
161 Вызывает Name.GetPlainANSIString(ActionName)
163 Объявляет — XrActionSet ActionSet = XR_NULL_HANDLE;
164 Объявляет — XrActionSetCreateInfo Info;
165 Записывает в Info.type значение XR_TYPE_ACTION_SET_CREATE_INFO
166 Записывает в Info.next значение nullptr
167 Вызывает FilterActionName(ActionName, Info.actionSetName)
168 Если (!InLocalizedName.IsEmpty())
170   Вызывает FTCHARToUTF8_Convert::Convert(Info.localizedActionSetName, XR_MAX_LOCALIZED_ACTION_SET_NAME_SIZE, *InLocalizedName, InLocalizedName.Len() + 1)
172 Иначе
174   Вызывает FCStringAnsi::Strncpy(Info.localizedActionSetName, ActionName, XR_MAX_LOCALIZED_ACTION_SET_NAME_SIZE)
176 Записывает в Info.priority значение InPriority
178 Если (OpenXRHMD)
180   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
182     Записывает в Info.next значение Plugin->OnCreateActionSet(Info, Info.next)
186 Вызывает XR_ENSURE(xrCreateActionSet(InInstance, &Info, &Handle))
188 Если (OpenXRHMD)
190   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
192     Вызывает Plugin->PostCreateActionSet(Handle)
```

<a id="sym-719707"></a>

## FOpenXRInputPlugin::FOpenXRController::FOpenXRController

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 198 · function

```
FOpenXRInputPlugin::FOpenXRController::FOpenXRController(XrActionSet InActionSet,XrPath InUserPath,const char * InName)
```

Границы Ctags · строки 198–237

```
208 Объявляет — XrActionCreateInfo Info;
209 Записывает в Info.type значение XR_TYPE_ACTION_CREATE_INFO
210 Записывает в Info.next значение nullptr
211 Записывает в Info.countSubactionPaths значение 0
212 Записывает в Info.subactionPaths значение nullptr
214 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, InName, XR_MAX_ACTION_NAME_SIZE)
215 Вызывает FCStringAnsi::StrncatTruncateDest(Info.localizedActionName, XR_MAX_ACTION_NAME_SIZE, " Grip Pose")
216 Вызывает FilterActionName(Info.localizedActionName, Info.actionName)
217 Записывает в Info.actionType значение XR_ACTION_TYPE_POSE_INPUT
218 Вызывает XR_ENSURE(xrCreateAction(ActionSet, &Info, &GripAction))
220 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, InName, XR_MAX_ACTION_NAME_SIZE)
221 Вызывает FCStringAnsi::StrncatTruncateDest(Info.localizedActionName, XR_MAX_ACTION_NAME_SIZE, " Aim Pose")
222 Вызывает FilterActionName(Info.localizedActionName, Info.actionName)
223 Записывает в Info.actionType значение XR_ACTION_TYPE_POSE_INPUT
224 Вызывает XR_ENSURE(xrCreateAction(ActionSet, &Info, &AimAction))
226 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, InName, XR_MAX_ACTION_NAME_SIZE)
227 Вызывает FCStringAnsi::StrncatTruncateDest(Info.localizedActionName, XR_MAX_ACTION_NAME_SIZE, " Palm Pose")
228 Вызывает FilterActionName(Info.localizedActionName, Info.actionName)
229 Записывает в Info.actionType значение XR_ACTION_TYPE_POSE_INPUT
230 Вызывает XR_ENSURE(xrCreateAction(ActionSet, &Info, &PalmAction))
232 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, InName, XR_MAX_ACTION_NAME_SIZE)
233 Вызывает FCStringAnsi::StrncatTruncateDest(Info.localizedActionName, XR_MAX_ACTION_NAME_SIZE, " Vibration")
234 Вызывает FilterActionName(Info.localizedActionName, Info.actionName)
235 Записывает в Info.actionType значение XR_ACTION_TYPE_VIBRATION_OUTPUT
236 Вызывает XR_ENSURE(xrCreateAction(ActionSet, &Info, &VibrationAction))
```

<a id="sym-719708"></a>

## FOpenXRInputPlugin::FOpenXRController::AddTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 239 · function

```
void FOpenXRInputPlugin::FOpenXRController::AddTrackedDevices(IOpenXRHMD * HMD)
```

Границы Ctags · строки 239–247

```
241 Если (HMD)
243   Записывает в GripDeviceId значение HMD->AddTrackedDevice(GripAction, UserPath)
244   Записывает в AimDeviceId значение HMD->AddTrackedDevice(AimAction, UserPath)
245   Записывает в PalmDeviceId значение HMD->AddTrackedDevice(PalmAction, UserPath)
```

<a id="sym-719709"></a>

## FOpenXRInputPlugin::FInteractionProfile::FInteractionProfile

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 249 · function

```
FOpenXRInputPlugin::FInteractionProfile::FInteractionProfile(XrPath InProfile,bool InHasHaptics)
```

Границы Ctags · строки 249–254

```
253 Пустое тело функции.
```

<a id="sym-719710"></a>

## FOpenXRInputPlugin::FOpenXRInput::FOpenXRInput

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 256 · function

```
FOpenXRInputPlugin::FOpenXRInput::FOpenXRInput(IXRTrackingSystem * InTrackingSystem)
```

Границы Ctags · строки 256–307

```
275 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
278 Если (OpenXRHMD)
280   Записывает в Instance значение OpenXRHMD->GetInstance()
281   Записывает в bDirectionalBindingSupported значение OpenXRHMD->IsExtensionEnabled(XR_EXT_DPAD_BINDING_EXTENSION_NAME)
282   Записывает в bPalmPoseSupported значение OpenXRHMD->IsExtensionEnabled(XR_EXT_PALM_POSE_EXTENSION_NAME)
283   Записывает в bGripSurfacePoseSupported значение OpenXRHMD->IsOpenXRAPIVersionMet(EOpenXRAPIVersion::V_1_1)
284   Записывает в bActionSetPrioritySupported значение OpenXRHMD->IsExtensionEnabled(XR_EXT_ACTIVE_ACTION_SET_PRIORITY_EXTENSION_NAME)
287   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::Left, EControllerHand::Left)
288   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::Right, EControllerHand::Right)
289   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::LeftGrip, EControllerHand::Left)
290   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::RightGrip, EControllerHand::Right)
291   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::LeftAim, EControllerHand::Left)
292   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::RightAim, EControllerHand::Right)
293   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::LeftPalm, EControllerHand::Left)
294   Вызывает MotionSourceToControllerHandMap.Add(OpenXRSourceNames::RightPalm, EControllerHand::Right)
297   Вызывает MotionSourceToControllerHandMap.Add(TEXT("EControllerHand::Left"), EControllerHand::Left)
298   Вызывает MotionSourceToControllerHandMap.Add(TEXT("EControllerHand::Right"), EControllerHand::Right)
299   Вызывает MotionSourceToControllerHandMap.Add(TEXT("EControllerHand::AnyHand"), EControllerHand::AnyHand)
302   Вызывает SubactionPaths.Add(FOpenXRPath("/user/hand/left"))
303   Вызывает SubactionPaths.Add(FOpenXRPath("/user/hand/right"))
305   Вызывает OpenXRHMD->SetInputModule(this)
```

<a id="sym-719711"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetActionForMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 309 · function

```
XrAction FOpenXRInputPlugin::FOpenXRInput::GetActionForMotionSource(FName MotionSource) const
```

Границы Ctags · строки 309–329

```
311 Объявляет — const EControllerHand* Hand = MotionSourceToControllerHandMap.Find(MotionSource);
312 Если (Hand == nullptr)
314   Возвращает XR_NULL_HANDLE
316 Объявляет — const FOpenXRController& Controller = Controllers[*Hand];
317 Если (MotionSource == OpenXRSourceNames::LeftAim || MotionSource == OpenXRSourceNames::RightAim)
319   Возвращает Controller.AimAction
321 Иначе
321   Если (MotionSource == OpenXRSourceNames::LeftPalm || MotionSource == OpenXRSourceNames::RightPalm)
323     Возвращает Controller.PalmAction
325   Иначе
327     Возвращает Controller.GripAction
```

<a id="sym-719712"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetDeviceIDForMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 331 · function

```
int32 FOpenXRInputPlugin::FOpenXRInput::GetDeviceIDForMotionSource(FName MotionSource) const
```

Границы Ctags · строки 331–346

```
333 Объявляет — const FOpenXRController& Controller = Controllers[MotionSourceToControllerHandMap.FindChecked(MotionSource)];
334 Если (MotionSource == OpenXRSourceNames::LeftAim || MotionSource == OpenXRSourceNames::RightAim)
336   Возвращает Controller.AimDeviceId
338 Иначе
338   Если (MotionSource == OpenXRSourceNames::LeftPalm || MotionSource == OpenXRSourceNames::RightPalm)
340     Возвращает Controller.PalmDeviceId
342   Иначе
344     Возвращает Controller.GripDeviceId
```

<a id="sym-719713"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetUserPathForMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 348 · function

```
XrPath FOpenXRInputPlugin::FOpenXRInput::GetUserPathForMotionSource(FName MotionSource) const
```

Границы Ctags · строки 348–352

```
350 Объявляет — const FOpenXRController& Controller = Controllers[MotionSourceToControllerHandMap.FindChecked(MotionSource)];
351 Возвращает Controller.UserPath
```

<a id="sym-719714"></a>

## FOpenXRInputPlugin::FOpenXRInput::IsOpenXRInputSupportedMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 354 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::IsOpenXRInputSupportedMotionSource(const FName MotionSource) const
```

Границы Ctags · строки 354–359

```
356 Возвращает MotionSource == OpenXRSourceNames::AnyHand || MotionSourceToControllerHandMap.Contains(MotionSource)
```

<a id="sym-719715"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 361 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::BuildActions(XrSession Session)
```

Границы Ctags · строки 361–601

```
363 Если (bActionsAttached)
365   Возвращает false
368 Вызывает DestroyActions()
371 Записывает в ControllerActionSet значение MakeUnique<FOpenXRActionSet>(Instance, "controllers", "Controllers", 0)
373 Объявляет — XrPath LeftHand = FOpenXRPath("/user/hand/left");
374 Объявляет — XrPath RightHand = FOpenXRPath("/user/hand/right");
375 Объявляет — XrPath Head = FOpenXRPath("/user/head");
378 Вызывает Controllers.Add(EControllerHand::Left, FOpenXRController(ControllerActionSet->Handle, LeftHand, "Left Controller"))
379 Вызывает Controllers.Add(EControllerHand::Right, FOpenXRController(ControllerActionSet->Handle, RightHand, "Right Controller"))
380 Вызывает Controllers.Add(EControllerHand::HMD, FOpenXRController(ControllerActionSet->Handle, Head, "HMD"))
383 Вызывает Controllers[EControllerHand::Left].AddTrackedDevices(OpenXRHMD)
384 Вызывает Controllers[EControllerHand::Right].AddTrackedDevices(OpenXRHMD)
387 Объявляет — TMap<FString, FInteractionProfile> Profiles;
389 Объявляет — auto AddProfile = [&Profiles](const char* const Profile, const char* const PathChars, bool HasHaptics) { FOpenXRPath Path = FOpenXRPath(PathChars); if (XR_NULL_PATH == Path.ToXRPath()) { UE_LOGF(LogHMD, Warning, "BuildActions tried to AddProfile: '%ls' Path: '%ls', but it looks like the path creation failed. Profile not added. Look above for path related error messages.", ANSI_TO_TCHAR(Profile), ANSI_TO_TCHAR(PathChars)); return; } Profiles.Add(Profile, FInteractionProfile(Path, HasHaptics)); };
400 Вызывает AddProfile("SimpleController", "/interaction_profiles/khr/simple_controller", true)
401 Вызывает AddProfile("Vive", "/interaction_profiles/htc/vive_controller", true)
402 Вызывает AddProfile("MixedReality", "/interaction_profiles/microsoft/motion_controller", true)
403 Вызывает AddProfile("OculusGo", "/interaction_profiles/oculus/go_controller", false)
404 Вызывает AddProfile("OculusTouch", "/interaction_profiles/oculus/touch_controller", true)
405 Вызывает AddProfile("ValveIndex", "/interaction_profiles/valve/index_controller", true)
409 Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
411   Объявляет — TArray<FInputKeyOpenXRProperties> PluginInputOverrides;
412   Если (Plugin->GetInputKeyOverrides(PluginInputOverrides))
414     Перебор — for (const FInputKeyOpenXRProperties& PluginInputOverride : PluginInputOverrides)
416       Вызывает InputsKeysToPropertiesMap.FindOrAdd(PluginInputOverride.InputKey).Add(PluginInputOverride)
423 Объявляет — TArray<FString> KeyPrefixes;
424 Объявляет — TArray<XrPath> Paths;
425 Объявляет — TArray<bool> Haptics;
426 Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
428   Объявляет — FString KeyPrefix;
429   Объявляет — XrPath Path = XR_NULL_PATH;
430   Объявляет — bool HasHaptics = false;
432   Вызывает KeyPrefixes.Reset()
433   Вызывает Paths.Reset()
434   Вызывает Haptics.Reset()
435   Если (Plugin->GetInteractionProfiles(Instance, KeyPrefixes, Paths, Haptics) && Paths.Num() != 0)
437     Цикл — for (int i = 0; i < Paths.Num(); i++)
439       Если (Paths[i] != XR_NULL_PATH)
441         Вызывает Profiles.Add(KeyPrefixes[i], FInteractionProfile(Paths[i], Haptics[i]))
449 Объявляет — const UEnhancedInputDeveloperSettings* InputSettings = GetDefault<UEnhancedInputDeveloperSettings>();
450 Если (InputSettings && InputSettings->bEnableDefaultMappingContexts)
452   Перебор — for (const auto& Context : InputSettings->DefaultMappingContexts)
454     Если (Context.InputMappingContext)
456       Объявляет — TStrongObjectPtr<const UInputMappingContext> Obj(Context.InputMappingContext.LoadSynchronous());
457       Вызывает InputMappingContextToPriorityMap.Add(Obj, Context.Priority)
459     Иначе
461       Вызывает UE_LOGF(LogHMD, Warning, "Default Mapping Contexts contains an Input Mapping Context set to \"None\", ignoring while building OpenXR actions.")
466 Если (!InputMappingContextToPriorityMap.IsEmpty())
468   Вызывает BuildEnhancedActions(Profiles)
470 Иначе
472   Вызывает UE_LOGF(LogHMD, Warning, "No mapping context provided in the OpenXR Input project settings, action bindings will not be visible to the OpenXR runtime. Action/Axis mappings from the Input configuration are deprecated for XR in favor of Enhanced Input.")
474   Вызывает BuildLegacyActions(Profiles)
477 Перебор — for (TPair<FString, FInteractionProfile>& Pair : Profiles)
479   Объявляет — FInteractionProfile& Profile = Pair.Value;
483   Если (Profile.Bindings.Num() > 0)
486     Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
488       Объявляет — TArray<XrActionSuggestedBinding> PluginBindings;
489       Если (Plugin->GetSuggestedBindings(Profile.Path, PluginBindings))
491         Вызывает Profile.Bindings.Append(PluginBindings)
496     Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Left].GripAction, FOpenXRPath("/user/hand/left/input/grip/pose") })
499     Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Right].GripAction, FOpenXRPath("/user/hand/right/input/grip/pose") })
502     Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Left].AimAction, FOpenXRPath("/user/hand/left/input/aim/pose") })
505     Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Right].AimAction, FOpenXRPath("/user/hand/right/input/aim/pose") })
510     Если (bGripSurfacePoseSupported)
512       Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Left].PalmAction, FOpenXRPath("/user/hand/left/input/grip_surface/pose") })
515       Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Right].PalmAction, FOpenXRPath("/user/hand/right/input/grip_surface/pose") })
519     Иначе
519       Если (bPalmPoseSupported)
521         Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Left].PalmAction, FOpenXRPath("/user/hand/left/input/palm_ext/pose") })
524         Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Right].PalmAction, FOpenXRPath("/user/hand/right/input/palm_ext/pose") })
528       Иначе
530         Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Left].PalmAction, FOpenXRPath("/user/hand/left/input/grip/pose") })
533         Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Right].PalmAction, FOpenXRPath("/user/hand/right/input/grip/pose") })
538     Если (Profile.HasHaptics)
540       Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Left].VibrationAction, FOpenXRPath("/user/hand/left/output/haptic") })
543       Вызывает Profile.Bindings.Add(XrActionSuggestedBinding{ Controllers[EControllerHand::Right].VibrationAction, FOpenXRPath("/user/hand/right/output/haptic") })
548     Объявляет — XrInteractionProfileSuggestedBinding InteractionProfile;
549     Записывает в InteractionProfile.type значение XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING
550     Записывает в InteractionProfile.next значение nullptr
551     Записывает в InteractionProfile.interactionProfile значение Profile.Path
552     Записывает в InteractionProfile.countSuggestedBindings значение Profile.Bindings.Num()
553     Записывает в InteractionProfile.suggestedBindings значение Profile.Bindings.GetData()
555     Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
557       Записывает в InteractionProfile.next значение Plugin->OnSuggestBindings(Profile.Path, InteractionProfile.next)
560     Вызывает XR_ENSURE(xrSuggestInteractionProfileBindings(Instance, &InteractionProfile))
565 Объявляет — TSet<XrActionSet> AttachSet;
566 Перебор — for (auto&& ActionSet : ActionSets)
567   Вызывает AttachSet.Add(ActionSet.Handle)
570 Если (ControllerActionSet)
572   Вызывает AttachSet.Add(ControllerActionSet->Handle)
576 Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
578   Объявляет — TSet<XrActionSet> PluginAttachSet;
579   Вызывает Plugin->AttachActionSets(PluginAttachSet)
580   Вызывает AttachSet.Append(PluginAttachSet)
583 Объявляет — TArray<XrActionSet> AttachArray = AttachSet.Array();
584 Объявляет — XrSessionActionSetsAttachInfo SessionActionSetsAttachInfo;
585 Записывает в SessionActionSetsAttachInfo.type значение XR_TYPE_SESSION_ACTION_SETS_ATTACH_INFO
586 Записывает в SessionActionSetsAttachInfo.next значение nullptr
587 Записывает в SessionActionSetsAttachInfo.countActionSets значение AttachArray.Num()
588 Записывает в SessionActionSetsAttachInfo.actionSets значение AttachArray.GetData()
590 Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
592   Записывает в SessionActionSetsAttachInfo.next значение Plugin->OnActionSetAttach(SessionActionSetsAttachInfo, SessionActionSetsAttachInfo.next)
595 Записывает в bActionsAttached значение XR_ENSURE(xrAttachSessionActionSets(Session, &SessionActionSetsAttachInfo))
600 Возвращает bActionsAttached
```

<a id="sym-719716"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildActions::__anon11cd34760102

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 390 · function

```
FOpenXRInputPlugin::FOpenXRInput::BuildActions::__anon11cd34760102(const char* const Profile, const char* const PathChars, bool HasHaptics)
```

Лямбда AST · строки 390–398

```
389 Захват лямбды — [&Profiles]
391 Объявляет — FOpenXRPath Path = FOpenXRPath(PathChars);
392 Если (XR_NULL_PATH == Path.ToXRPath())
394   Вызывает UE_LOGF(LogHMD, Warning, "BuildActions tried to AddProfile: '%ls' Path: '%ls', but it looks like the path creation failed. Profile not added. Look above for path related error messages.", ANSI_TO_TCHAR(Profile), ANSI_TO_TCHAR(PathChars))
395   Завершает вызов без значения
397 Вызывает Profiles.Add(Profile, FInteractionProfile(Path, HasHaptics))
```

<a id="sym-719717"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildLegacyActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 603 · function

```
void FOpenXRInputPlugin::FOpenXRInput::BuildLegacyActions(TMap<FString,FInteractionProfile> & Profiles)
```

Границы Ctags · строки 603–632

```
606 Объявляет — FOpenXRActionSet ActionSet(Instance, "ue", "Unreal Engine", 0);
608 Объявляет — TArray<FKey> Keys;
609 Вызывает EKeys::GetAllKeys(Keys)
610 Перебор — for (const FKey& Key : Keys)
614   Если (Key.IsDeprecated() || Key.IsBindableInBlueprints() || (Key.IsAnalog() && !Key.IsAxis1D()))
616     Переходит к следующей итерации — continue;
619   Объявляет — XrActionType Type = Key.IsAxis1D() ? XR_ACTION_TYPE_FLOAT_INPUT : XR_ACTION_TYPE_BOOLEAN_INPUT;
620   Объявляет — FOpenXRAction Action(ActionSet.Handle, Type, Key.GetFName(), Key.GetDisplayName().ToString(), SubactionPaths);
621   Если (SuggestBindingForKey(Profiles, Action, Key))
623     Вызывает LegacyActions.Add(Action)
625   Иначе
627     Вызывает XR_ENSURE(xrDestroyAction(Action.Handle))
631 Вызывает ActionSets.Emplace(MoveTemp(ActionSet))
```

<a id="sym-719718"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildEnhancedActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 634 · function

```
void FOpenXRInputPlugin::FOpenXRInput::BuildEnhancedActions(TMap<FString,FInteractionProfile> & Profiles)
```

Границы Ctags с фрагментами · строки 634–724

```
636 Если (bActionsAttached)
639   Завершает вызов без значения
643 Объявляет — TMap<FString, FName> MappingContextDescriptionMap;
645 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
723 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-719719"></a>

## FOpenXRInputPlugin::FOpenXRInput::DestroyActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 726 · function

```
void FOpenXRInputPlugin::FOpenXRInput::DestroyActions()
```

Границы Ctags · строки 726–744

```
729 Перебор — for (const FOpenXRActionSet& ActionSet : ActionSets)
731   Вызывает xrDestroyActionSet(ActionSet.Handle)
734 Если (ControllerActionSet)
736   Вызывает xrDestroyActionSet(ControllerActionSet->Handle)
737   Вызывает ControllerActionSet.Reset()
740 Вызывает LegacyActions.Reset()
741 Вызывает EnhancedActions.Reset()
742 Вызывает ActionSets.Reset()
743 Вызывает Controllers.Reset()
```

<a id="sym-719720"></a>

## FOpenXRInputPlugin::FOpenXRInput::SuggestBindings

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 747 · function

```
int32 FOpenXRInputPlugin::FOpenXRInput::SuggestBindings(TMap<FString,FInteractionProfile> & Profiles,FOpenXRAction & Action,const TArray<T> & Mappings)
```

Границы Ctags · строки 747–761

```
749 Объявляет — int32 SuggestedBindings = 0;
752 Перебор — for (const T& InputKey : Mappings)
754   Если (SuggestBindingForKey(Profiles, Action, InputKey.Key))
756     Операция — ++SuggestedBindings
760 Возвращает SuggestedBindings
```

<a id="sym-719721"></a>

## FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 763 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey(TMap<FString,FInteractionProfile> & Profiles,FOpenXRAction & Action,const FKey & InFKey,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

Границы Ctags · строки 763–881

```
766 Объявляет — FString InputKey = InFKey.ToString();
767 Если (InputsKeysToPropertiesMap.Contains(InputKey))
769   Перебор — for (const FInputKeyOpenXRProperties& InputProperties : InputsKeysToPropertiesMap[InputKey])
771     Объявляет — FInteractionProfile* Profile = Profiles.Find(InputProperties.InteractionProfile);
772     Если (Profile == nullptr)
774       Переходит к следующей итерации — continue;
776     Вызывает Profile->Bindings.Add(XrActionSuggestedBinding{ Action.Handle, FOpenXRPath(InputProperties.OpenXRPath) })
778   Возвращает true
782 Объявляет — TArray<FString> Tokens;
783 Если (InFKey.ToString().ParseIntoArray(Tokens, TEXT("_")) != EKeys::NUM_XR_KEY_TOKENS)
785   Возвращает false
789 Объявляет — FInteractionProfile* Profile = Profiles.Find(Tokens[0]);
790 Если (!Profile)
792   Возвращает false
796 Объявляет — FString Path = "/user/hand/" + Tokens[1].ToLower();
797 Объявляет — XrPath TopLevel = FOpenXRPath(Path);
801 Объявляет — TPair<XrPath, XrPath> Key(Profile->Path, TopLevel);
802 Перебор — for (UInputTrigger* Trigger : Triggers)
804   Объявляет — TObjectPtr<UInputTrigger> Ptr = Trigger;
805   Вызывает Action.Triggers.AddUnique(Key, Ptr)
807 Перебор — for (UInputModifier* Modifier : Modifiers)
809   Объявляет — TObjectPtr<UInputModifier> Ptr = Modifier;
810   Вызывает Action.Modifiers.AddUnique(Key, Ptr)
814 Объявляет — FString Identifier = Tokens[2].ToLower();
815 Если (Identifier == "grip")
817   Записывает в Identifier значение "squeeze"
819 Иначе
819   Если (Identifier.StartsWith(TEXT("dpad")))
821     Если (bDirectionalBindingSupported)
827       Записывает в Identifier значение "dpad_" + Identifier.Mid(4)
829     Иначе
831       Возвращает false
834 Обновляет Path операцией += с "/input/" + Identifier
838 Объявляет — FString Component = Tokens[3].ToLower();
839 Если (Component == "axis")
841   Обновляет Path операцией += с "/value"
843 Иначе
843   Если (Component == "click")
845     Если (Tokens[0] == "ValveIndex" && (Identifier == "trackpad" || Identifier == "squeeze"))
847       Возвращает false
850     Если (Identifier != "trigger" && Identifier != "squeeze")
852       Обновляет Path операцией += с "/click"
855   Иначе
855     Если (Component == "touch")
857       Обновляет Path операцией += с "/touch"
859     Иначе
859       Если (Component == "touchaxis")
861         Обновляет Path операцией += с "/touchvalue"
863       Иначе
863         Если (Component == "up" || Component == "down" || Component == "left" || Component == "right")
865           Если (!bDirectionalBindingSupported)
867             Возвращает false
869           Обновляет Path операцией += с "/dpad_" + Component
871         Иначе
871           Если (Component != "2d")
875             Обновляет Path операцией += с "/" + Component
879 Вызывает Profile->Bindings.Add(XrActionSuggestedBinding{ Action.Handle, FOpenXRPath(Path) })
880 Возвращает true
```

<a id="sym-719722"></a>

## FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 883 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey(TMap<FString,FInteractionProfile> & Profiles,FOpenXRAction & Action,const FKey & InFKey)
```

Границы Ctags · строки 883–888

```
885 Объявляет — TArray<UInputModifier*> Modifiers;
886 Объявляет — TArray<UInputTrigger*> Triggers;
887 Возвращает SuggestBindingForKey(Profiles, Action, InFKey, Modifiers, Triggers)
```

<a id="sym-719723"></a>

## FOpenXRInputPlugin::FOpenXRInput::OnBeginSession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 890 · function

```
void FOpenXRInputPlugin::FOpenXRInput::OnBeginSession()
```

Границы Ctags · строки 890–902

```
892 Вызывает check(OpenXRHMD)
894 Объявляет — XrSession Session = OpenXRHMD->GetSession();
895 Если (Session != XR_NULL_HANDLE)
897   Если (!bActionsAttached)
899     Вызывает BuildActions(Session)
```

<a id="sym-719724"></a>

## FOpenXRInputPlugin::FOpenXRInput::OnDestroySession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 904 · function

```
void FOpenXRInputPlugin::FOpenXRInput::OnDestroySession()
```

Границы Ctags · строки 904–912

```
906 Если (bActionsAttached)
909   Записывает в bActionsAttached значение false
910   Вызывает InputMappingContextToPriorityMap.Reset()
```

<a id="sym-719725"></a>

## FOpenXRInputPlugin::FOpenXRInput::SyncActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 914 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SyncActions(XrSession Session)
```

Границы Ctags · строки 914–1002

```
916 Если (OpenXRHMD->IsFocused() && bActionsAttached)
918   Объявляет — TMap<XrActionSet, int32> ActiveSet;
919   Объявляет — auto GetActiveForSubsystem = [this, &ActiveSet](IEnhancedInputSubsystemInterface* Subsystem) { if (Subsystem) { for (const FOpenXRActionSet& ActionSet : ActionSets) { int32 Priority = 0; if (ActionSet.Object && Subsystem->HasMappingContext(ActionSet.Object, Priority)) { int32* PriorityPtr = ActiveSet.Find(ActionSet.Handle); if (PriorityPtr) { *PriorityPtr = FMath::Max(*PriorityPtr, Priority); } else { ActiveSet.Add(ActionSet.Handle, Priority); } } } } };
942   Вызывает IEnhancedInputModule::Get().GetLibrary()->ForEachSubsystem(GetActiveForSubsystem)
944   Ветка препроцессора — #if WITH_EDITOR
945     Если (GEditor)
948       Вызывает GetActiveForSubsystem(GEditor->GetEditorSubsystem<UEnhancedInputEditorSubsystem>())
952   Объявляет — TArray<XrActiveActionSet> ActiveActionSets;
953   Объявляет — TArray<XrActiveActionSetPriorityEXT> ActivePriorities;
954   Перебор — for (const auto& ActionSet : ActiveSet)
956     Вызывает ActiveActionSets.Add(XrActiveActionSet{ ActionSet.Key, XR_NULL_PATH })
957     Вызывает ActivePriorities.Add(XrActiveActionSetPriorityEXT{ ActionSet.Key, ToXrPriority(ActionSet.Value) })
961   Если (!LegacyActions.IsEmpty())
963     Перебор — for (const FOpenXRActionSet& ActionSet : ActionSets)
965       Вызывает ActiveActionSets.Add(XrActiveActionSet{ ActionSet.Handle, XR_NULL_PATH })
970   Если (ControllerActionSet)
972     Вызывает ActiveActionSets.Add(XrActiveActionSet{ ControllerActionSet->Handle, XR_NULL_PATH })
975   Объявляет — XrActionsSyncInfo SyncInfo = { XR_TYPE_ACTIONS_SYNC_INFO };
976   Объявляет — XrActiveActionSetPrioritiesEXT PrioritiesInfo = { XR_TYPE_ACTIVE_ACTION_SET_PRIORITIES_EXT };
978   Если (bActionSetPrioritySupported)
980     Записывает в SyncInfo.next значение &PrioritiesInfo
981     Записывает в PrioritiesInfo.actionSetPriorityCount значение ActivePriorities.Num()
982     Записывает в PrioritiesInfo.actionSetPriorities значение ActivePriorities.GetData()
985   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
987     Вызывает Plugin->GetActiveActionSetsForSync(ActiveActionSets)
989     Записывает в SyncInfo.next значение Plugin->OnSyncActions(Session, SyncInfo.next)
992   Записывает в SyncInfo.countActiveActionSets значение ActiveActionSets.Num()
993   Записывает в SyncInfo.activeActionSets значение ActiveActionSets.GetData()
995   Вызывает XR_ENSURE(xrSyncActions(Session, &SyncInfo))
997   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
999     Вызывает Plugin->PostSyncActions(Session)
```

<a id="sym-719726"></a>

## FOpenXRInputPlugin::FOpenXRInput::SyncActions::__anon11cd34760202

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 920 · function

```
FOpenXRInputPlugin::FOpenXRInput::SyncActions::__anon11cd34760202(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 920–940

```
919 Захват лямбды — [this, &ActiveSet]
921 Если (Subsystem)
923   Перебор — for (const FOpenXRActionSet& ActionSet : ActionSets)
925     Объявляет — int32 Priority = 0;
926     Если (ActionSet.Object && Subsystem->HasMappingContext(ActionSet.Object, Priority))
928       Объявляет — int32* PriorityPtr = ActiveSet.Find(ActionSet.Handle);
929       Если (PriorityPtr)
931         Записывает в *PriorityPtr значение FMath::Max(*PriorityPtr, Priority)
933       Иначе
935         Вызывает ActiveSet.Add(ActionSet.Handle, Priority)
```

<a id="sym-719727"></a>

## OpenXRInputNamespace::GetTimedInputActionDelegate

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1006 · function

```
FXRTimedInputActionDelegate * OpenXRInputNamespace::GetTimedInputActionDelegate(FName ActionName)
```

AST · строки 1006–1014

```
1008 Объявляет — FXRTimedInputActionDelegate* XRTimedInputActionDelegate = UHeadMountedDisplayFunctionLibrary::OnXRTimedInputActionDelegateMap.Find(ActionName);
1009 Если (XRTimedInputActionDelegate && !XRTimedInputActionDelegate->IsBound())
1011   Записывает в XRTimedInputActionDelegate значение nullptr
1013 Возвращает XRTimedInputActionDelegate
```

<a id="sym-719728"></a>

## FOpenXRInputPlugin::FOpenXRInput::SendControllerEvents

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1017 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SendControllerEvents()
```

Границы Ctags · строки 1017–1213

```
1019 Если (!bActionsAttached || OpenXRHMD == nullptr)
1021   Завершает вызов без значения
1024 Если (!OpenXRHMD->IsFocused())
1026   Завершает вызов без значения
1029 Объявляет — XrSession Session = OpenXRHMD->GetSession();
1031 Если (Session != XR_NULL_HANDLE)
1033   Вызывает SyncActions(Session)
1036 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1037 Перебор — for (FOpenXRAction& Action : LegacyActions)
1039   Объявляет — XrActionStateGetInfo GetInfo;
1040   Записывает в GetInfo.type значение XR_TYPE_ACTION_STATE_GET_INFO
1041   Записывает в GetInfo.next значение nullptr
1042   Записывает в GetInfo.subactionPath значение XR_NULL_PATH
1043   Записывает в GetInfo.action значение Action.Handle
1045   Выбор ветви — switch (Action.Type)
1047     Ветка XR_ACTION_TYPE_BOOLEAN_INPUT
1049       Объявляет — XrActionStateBoolean State;
1050       Записывает в State.type значение XR_TYPE_ACTION_STATE_BOOLEAN
1051       Записывает в State.next значение nullptr
1052       Объявляет — XrResult Result = xrGetActionStateBoolean(Session, &GetInfo, &State);
1053       Если (XR_SUCCEEDED(Result) && State.changedSinceLastSync)
1055         Если (State.isActive && State.currentState)
1058           Вызывает MessageHandler->OnControllerButtonPressed(Action.Name, DeviceMapper.GetPrimaryPlatformUser(), DeviceMapper.GetDefaultInputDevice(), /*IsRepeat =*/false)
1060         Иначе
1063           Вызывает MessageHandler->OnControllerButtonReleased(Action.Name, DeviceMapper.GetPrimaryPlatformUser(), DeviceMapper.GetDefaultInputDevice(), /*IsRepeat =*/false)
1066         Записывает в Action.NextRepeatTime значение State.lastChangeTime + InitialButtonRepeatDelay
1068         Объявляет — FXRTimedInputActionDelegate* const Delegate = OpenXRInputNamespace::GetTimedInputActionDelegate(Action.Name);
1069         Если (Delegate)
1071           Вызывает Delegate->Execute(State.currentState ? 1.0 : 0.0f, ToFTimespan(State.lastChangeTime))
1074       Иначе
1074         Если (State.currentState && OpenXRHMD->GetDisplayTime() >= Action.NextRepeatTime)
1077           Вызывает MessageHandler->OnControllerButtonPressed(Action.Name, DeviceMapper.GetPrimaryPlatformUser(), DeviceMapper.GetDefaultInputDevice(), /*IsRepeat =*/true)
1078           Записывает в Action.NextRepeatTime значение OpenXRHMD->GetDisplayTime() + ButtonRepeatDelay
1081       Выходит из ближайшего цикла или switch — break;
1082     Ветка XR_ACTION_TYPE_FLOAT_INPUT
1084       Объявляет — XrActionStateFloat State;
1085       Записывает в State.type значение XR_TYPE_ACTION_STATE_FLOAT
1086       Записывает в State.next значение nullptr
1087       Объявляет — XrResult Result = xrGetActionStateFloat(Session, &GetInfo, &State);
1088       Если (XR_SUCCEEDED(Result) && State.changedSinceLastSync)
1090         Если (State.isActive)
1093           Вызывает MessageHandler->OnControllerAnalog(Action.Name, DeviceMapper.GetPrimaryPlatformUser(), DeviceMapper.GetDefaultInputDevice(), State.currentState)
1095         Иначе
1098           Вызывает MessageHandler->OnControllerAnalog(Action.Name, DeviceMapper.GetPrimaryPlatformUser(), DeviceMapper.GetDefaultInputDevice(), 0.0f)
1101         Объявляет — FXRTimedInputActionDelegate* const Delegate = OpenXRInputNamespace::GetTimedInputActionDelegate(Action.Name);
1102         Если (Delegate)
1104           Вызывает Delegate->Execute(State.currentState, ToFTimespan(State.lastChangeTime))
1108       Выходит из ближайшего цикла или switch — break;
1109     Ветка default
1111       Выходит из ближайшего цикла или switch — break;
1115 Перебор — for (XrPath Subaction : SubactionPaths)
1117   Объявляет — XrInteractionProfileState Profile;
1118   Записывает в Profile.type значение XR_TYPE_INTERACTION_PROFILE_STATE
1119   Записывает в Profile.next значение nullptr
1120   Вызывает XR_ENSURE(xrGetCurrentInteractionProfile(Session, Subaction, &Profile))
1122   Объявляет — TPair<XrPath, XrPath> Key(Profile.interactionProfile, Subaction);
1123   Перебор — for (FOpenXRAction& Action : EnhancedActions)
1125     Объявляет — const UInputAction* InputAction = Action.Object;
1127     Объявляет — XrActionStateGetInfo GetInfo;
1128     Записывает в GetInfo.type значение XR_TYPE_ACTION_STATE_GET_INFO
1129     Записывает в GetInfo.next значение nullptr
1130     Записывает в GetInfo.subactionPath значение Subaction
1131     Записывает в GetInfo.action значение Action.Handle
1133     Объявляет — FInputActionValue InputValue;
1134     Выбор ветви — switch (Action.Type)
1136       Ветка XR_ACTION_TYPE_BOOLEAN_INPUT
1138         Объявляет — XrActionStateBoolean State;
1139         Записывает в State.type значение XR_TYPE_ACTION_STATE_BOOLEAN
1140         Записывает в State.next значение nullptr
1141         Объявляет — XrResult Result = xrGetActionStateBoolean(Session, &GetInfo, &State);
1142         Если (XR_SUCCEEDED(Result))
1144           Записывает в InputValue значение FInputActionValue(State.isActive ? (bool)State.currentState : false)
1146         Иначе
1148           Переходит к следующей итерации — continue;
1151         Выходит из ближайшего цикла или switch — break;
1152       Ветка XR_ACTION_TYPE_FLOAT_INPUT
1154         Объявляет — XrActionStateFloat State;
1155         Записывает в State.type значение XR_TYPE_ACTION_STATE_FLOAT
1156         Записывает в State.next значение nullptr
1157         Объявляет — XrResult Result = xrGetActionStateFloat(Session, &GetInfo, &State);
1158         Если (XR_SUCCEEDED(Result))
1160           Записывает в InputValue значение FInputActionValue(State.isActive ? State.currentState : 0.0f)
1162         Иначе
1164           Переходит к следующей итерации — continue;
1167         Выходит из ближайшего цикла или switch — break;
1168       Ветка XR_ACTION_TYPE_VECTOR2F_INPUT
1170         Объявляет — XrActionStateVector2f State;
1171         Записывает в State.type значение XR_TYPE_ACTION_STATE_VECTOR2F
1172         Записывает в State.next значение nullptr
1173         Объявляет — XrResult Result = xrGetActionStateVector2f(Session, &GetInfo, &State);
1174         Если (XR_SUCCEEDED(Result))
1176           Записывает в InputValue значение FInputActionValue(State.isActive ? ToFVector2D(State.currentState) : FVector2D::ZeroVector)
1178         Иначе
1180           Переходит к следующей итерации — continue;
1183         Выходит из ближайшего цикла или switch — break;
1184       Ветка default
1186         Переходит к следующей итерации — continue;
1189     Объявляет — TArray<TObjectPtr<UInputTrigger>> Triggers;
1190     Вызывает Action.Triggers.MultiFind(Key, Triggers, false)
1191     Объявляет — TArray<TObjectPtr<UInputModifier>> Modifiers;
1192     Вызывает Action.Modifiers.MultiFind(Key, Modifiers, false)
1194     Объявляет — auto InjectSubsystemInput = [InputAction, InputValue, Triggers, Modifiers](IEnhancedInputSubsystemInterface* Subsystem) { if (Subsystem) { Subsystem->InjectInputForAction(InputAction, InputValue, Modifiers, Triggers); } };
1202     Вызывает IEnhancedInputModule::Get().GetLibrary()->ForEachSubsystem(InjectSubsystemInput)
1204     Ветка препроцессора — #if WITH_EDITOR
1205       Если (GEditor)
1208         Вызывает InjectSubsystemInput(GEditor->GetEditorSubsystem<UEnhancedInputEditorSubsystem>())
```

<a id="sym-719729"></a>

## FOpenXRInputPlugin::FOpenXRInput::SendControllerEvents::__anon11cd34760302

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1195 · function

```
FOpenXRInputPlugin::FOpenXRInput::SendControllerEvents::__anon11cd34760302(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 1195–1200

```
1194 Захват лямбды — [InputAction, InputValue, Triggers, Modifiers]
1196 Если (Subsystem)
1198   Вызывает Subsystem->InjectInputForAction(InputAction, InputValue, Modifiers, Triggers)
```

<a id="sym-719730"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetMessageHandler

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1215 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1215–1218

```
1217 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-719731"></a>

## FOpenXRInputPlugin::FOpenXRInput::Exec

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1220 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 1220–1223

```
1222 Возвращает false
```

<a id="sym-719732"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetChannelValue

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1225 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

Границы Ctags · строки 1225–1234

```
1228 Если ((ChannelType == FForceFeedbackChannelType::LEFT_LARGE) || (ChannelType == FForceFeedbackChannelType::RIGHT_LARGE))
1231   Объявляет — FHapticFeedbackValues Values(XR_FREQUENCY_UNSPECIFIED, Value);
1232   Вызывает SetHapticFeedbackValues(ControllerId, ChannelType == FForceFeedbackChannelType::LEFT_LARGE ? (int32)EControllerHand::Left : (int32)EControllerHand::Right, Values)
```

<a id="sym-719733"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetChannelValues

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1236 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

Границы Ctags · строки 1236–1254

```
1238 Объявляет — FHapticFeedbackValues leftHaptics = FHapticFeedbackValues( values.LeftSmall, // frequency values.LeftLarge);
1241 Объявляет — FHapticFeedbackValues rightHaptics = FHapticFeedbackValues( values.RightSmall, // frequency values.RightLarge);
1245 Вызывает SetHapticFeedbackValues( ControllerId, (int32)EControllerHand::Left, leftHaptics)
1250 Вызывает SetHapticFeedbackValues( ControllerId, (int32)EControllerHand::Right, rightHaptics)
```

<a id="sym-719734"></a>

## FOpenXRInputPlugin::FOpenXRInput::SupportsForceFeedback

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1256 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::SupportsForceFeedback(int32 ControllerId)
```

Границы Ctags · строки 1256–1265

```
1258 Если (!bActionsAttached || OpenXRHMD == nullptr)
1260   Возвращает false
1263 Объявляет — XrSession Session = OpenXRHMD->GetSession();
1264 Возвращает Session != XR_NULL_HANDLE
```

<a id="sym-719735"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetDeviceProperty

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1267 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

Границы Ctags · строки 1267–1278

```
1269 Если (OpenXRHMD == nullptr)
1271   Завершает вызов без значения
1274 Перебор — for (IOpenXRExtensionPlugin* Module : OpenXRHMD->GetExtensionPlugins())
1276   Вызывает Module->OnSetDeviceProperty(OpenXRHMD->GetSession(), ControllerId, Property)
```

<a id="sym-719736"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetMotionControllerDeviceTypeName

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1280 · function

```
FName FOpenXRInputPlugin::FOpenXRInput::GetMotionControllerDeviceTypeName() const
```

Границы Ctags · строки 1280–1283

```
1282 Возвращает FName(TEXT("OpenXR"))
```

<a id="sym-719737"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1286 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

Границы Ctags · строки 1286–1338

```
1288 Если (!bActionsAttached || OpenXRHMD == nullptr)
1290   Возвращает false
1293 Если (ControllerIndex == 0 && IsOpenXRInputSupportedMotionSource(MotionSource))
1295   Если (MotionSource == OpenXRSourceNames::AnyHand)
1297     Возвращает GetControllerOrientationAndPosition(ControllerIndex, OpenXRSourceNames::LeftGrip, OutOrientation, OutPosition, WorldToMetersScale) || GetControllerOrientationAndPosition(ControllerIndex, OpenXRSourceNames::RightGrip, OutOrientation, OutPosition, WorldToMetersScale)
1301   Если (MotionSource == OpenXRSourceNames::Left)
1303     Возвращает GetControllerOrientationAndPosition(ControllerIndex, OpenXRSourceNames::LeftGrip, OutOrientation, OutPosition, WorldToMetersScale)
1306   Если (MotionSource == OpenXRSourceNames::Right)
1308     Возвращает GetControllerOrientationAndPosition(ControllerIndex, OpenXRSourceNames::RightGrip, OutOrientation, OutPosition, WorldToMetersScale)
1311   Объявляет — XrSession Session = OpenXRHMD->GetSession();
1313   Если (Session == XR_NULL_HANDLE)
1315     Возвращает false
1318   Объявляет — XrActionStateGetInfo GetInfo;
1319   Записывает в GetInfo.type значение XR_TYPE_ACTION_STATE_GET_INFO
1320   Записывает в GetInfo.next значение nullptr
1321   Записывает в GetInfo.subactionPath значение XR_NULL_PATH
1322   Записывает в GetInfo.action значение GetActionForMotionSource(MotionSource)
1324   Объявляет — XrActionStatePose State;
1325   Записывает в State.type значение XR_TYPE_ACTION_STATE_POSE
1326   Записывает в State.next значение nullptr
1327   Объявляет — XrResult Result = xrGetActionStatePose(Session, &GetInfo, &State);
1328   Если (Result >= XR_SUCCESS && State.isActive)
1330     Объявляет — FQuat Orientation;
1331     Вызывает TrackingSystem->GetCurrentPose(GetDeviceIDForMotionSource(MotionSource), Orientation, OutPosition)
1332     Записывает в OutOrientation значение FRotator(Orientation)
1333     Возвращает true
1337 Возвращает false
```

<a id="sym-719738"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1340 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

Границы Ctags · строки 1340–1346

```
1343 Объявляет — FTimespan Time;
1344 Объявляет — bool OutTimeWasUsed = false;
1345 Возвращает GetControllerOrientationAndPositionForTime(ControllerIndex, MotionSource, Time, OutTimeWasUsed, OutOrientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale)
```

<a id="sym-719739"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPositionForTime

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1348 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

Границы Ctags · строки 1348–1405

```
1350 Если (!bActionsAttached || OpenXRHMD == nullptr)
1352   Возвращает false
1355 Если (ControllerIndex == 0 && IsOpenXRInputSupportedMotionSource(MotionSource))
1357   Если (MotionSource == OpenXRSourceNames::AnyHand)
1359     Возвращает GetControllerOrientationAndPositionForTime(ControllerIndex, OpenXRSourceNames::LeftGrip, Time, OutTimeWasUsed, OutOrientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale) || GetControllerOrientationAndPositionForTime(ControllerIndex, OpenXRSourceNames::RightGrip, Time, OutTimeWasUsed, OutOrientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale)
1363   Если (MotionSource == OpenXRSourceNames::Left)
1365     Возвращает GetControllerOrientationAndPositionForTime(ControllerIndex, OpenXRSourceNames::LeftGrip, Time, OutTimeWasUsed, OutOrientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale)
1368   Если (MotionSource == OpenXRSourceNames::Right)
1370     Возвращает GetControllerOrientationAndPositionForTime(ControllerIndex, OpenXRSourceNames::RightGrip, Time, OutTimeWasUsed, OutOrientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale)
1374 Объявляет — XrSession Session = OpenXRHMD->GetSession();
1376 Если (Session == XR_NULL_HANDLE)
1378   Возвращает false
1381 Объявляет — XrActionStateGetInfo GetInfo;
1382 Записывает в GetInfo.type значение XR_TYPE_ACTION_STATE_GET_INFO
1383 Записывает в GetInfo.next значение nullptr
1384 Записывает в GetInfo.subactionPath значение XR_NULL_PATH
1385 Записывает в GetInfo.action значение GetActionForMotionSource(MotionSource)
1387 Если (GetInfo.action == XR_NULL_HANDLE)
1389   Возвращает false
1392 Объявляет — XrActionStatePose State;
1393 Записывает в State.type значение XR_TYPE_ACTION_STATE_POSE
1394 Записывает в State.next значение nullptr
1395 Объявляет — XrResult Result = xrGetActionStatePose(Session, &GetInfo, &State);
1396 Объявляет — bool bPoseFetched = false;
1397 Если (Result >= XR_SUCCESS && State.isActive)
1399   Объявляет — FQuat Orientation;
1400   Записывает в bPoseFetched значение OpenXRHMD->GetPoseForTime(GetDeviceIDForMotionSource(MotionSource), Time, OutTimeWasUsed, Orientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale)
1401   Записывает в OutOrientation значение FRotator(Orientation)
1404 Возвращает bPoseFetched
```

<a id="sym-719740"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerTrackingStatus

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1407 · function

```
ETrackingStatus FOpenXRInputPlugin::FOpenXRInput::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

Границы Ctags · строки 1407–1463

```
1409 Если (!bActionsAttached || OpenXRHMD == nullptr)
1411   Возвращает ETrackingStatus::NotTracked
1414 Если (ControllerIndex == 0 && IsOpenXRInputSupportedMotionSource(MotionSource))
1416   Если (MotionSource == OpenXRSourceNames::AnyHand)
1418     Если (GetControllerTrackingStatus(ControllerIndex, OpenXRSourceNames::LeftGrip) == ETrackingStatus::Tracked)
1420       Возвращает ETrackingStatus::Tracked
1422     Иначе
1424       Возвращает GetControllerTrackingStatus(ControllerIndex, OpenXRSourceNames::RightGrip)
1428   Если (MotionSource == OpenXRSourceNames::Left)
1430     Возвращает GetControllerTrackingStatus(ControllerIndex, OpenXRSourceNames::LeftGrip)
1433   Если (MotionSource == OpenXRSourceNames::Right)
1435     Возвращает GetControllerTrackingStatus(ControllerIndex, OpenXRSourceNames::RightGrip)
1438   Объявляет — XrSession Session = OpenXRHMD->GetSession();
1440   Если (Session == XR_NULL_HANDLE)
1442     Возвращает ETrackingStatus::NotTracked
1445   Объявляет — XrActionStateGetInfo GetInfo;
1446   Записывает в GetInfo.type значение XR_TYPE_ACTION_STATE_GET_INFO
1447   Записывает в GetInfo.next значение nullptr
1448   Записывает в GetInfo.subactionPath значение XR_NULL_PATH
1449   Записывает в GetInfo.action значение GetActionForMotionSource(MotionSource)
1451   Объявляет — XrActionStatePose State;
1452   Записывает в State.type значение XR_TYPE_ACTION_STATE_POSE
1453   Записывает в State.next значение nullptr
1454   Объявляет — XrResult Result = xrGetActionStatePose(Session, &GetInfo, &State);
1455   Если (XR_SUCCEEDED(Result) && State.isActive)
1457     Объявляет — bool bIsTracked = OpenXRHMD->GetIsTracked(GetDeviceIDForMotionSource(MotionSource));
1458     Возвращает bIsTracked ? ETrackingStatus::Tracked : ETrackingStatus::NotTracked
1462 Возвращает ETrackingStatus::NotTracked
```

<a id="sym-719741"></a>

## FOpenXRInputPlugin::FOpenXRInput::EnumerateSources

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1465 · function

```
void FOpenXRInputPlugin::FOpenXRInput::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

Границы Ctags · строки 1465–1479

```
1467 Вызывает check(IsInGameThread())
1469 Вызывает SourcesOut.Add(OpenXRSourceNames::Head)
1470 Вызывает SourcesOut.Add(OpenXRSourceNames::AnyHand)
1471 Вызывает SourcesOut.Add(OpenXRSourceNames::Left)
1472 Вызывает SourcesOut.Add(OpenXRSourceNames::Right)
1473 Вызывает SourcesOut.Add(OpenXRSourceNames::LeftGrip)
1474 Вызывает SourcesOut.Add(OpenXRSourceNames::RightGrip)
1475 Вызывает SourcesOut.Add(OpenXRSourceNames::LeftAim)
1476 Вызывает SourcesOut.Add(OpenXRSourceNames::RightAim)
1477 Вызывает SourcesOut.Add(OpenXRSourceNames::LeftPalm)
1478 Вызывает SourcesOut.Add(OpenXRSourceNames::RightPalm)
```

<a id="sym-719742"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetHapticFeedbackValues

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1482 · function

```
void FOpenXRInputPlugin::FOpenXRInput::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

Границы Ctags · строки 1482–1553

```
1484 Если (!bActionsAttached || OpenXRHMD == nullptr)
1486   Завершает вызов без значения
1489 Объявляет — XrSession Session = OpenXRHMD->GetSession();
1491 Если (Session == XR_NULL_HANDLE)
1493   Завершает вызов без значения
1496 Если (!OpenXRHMD->IsFocused())
1498   Завершает вызов без значения
1501 Объявляет — XrHapticVibration HapticValue;
1502 Записывает в HapticValue.type значение XR_TYPE_HAPTIC_VIBRATION
1503 Записывает в HapticValue.next значение nullptr
1504 Записывает в HapticValue.duration значение XrDuration(CurrentDeltaTime * 1e9)
1505 Записывает в HapticValue.frequency значение Values.Frequency
1506 Записывает в HapticValue.amplitude значение Values.Amplitude
1508 Если (ControllerId == 0)
1510   Объявляет — FOpenXRController* Controller = nullptr;
1511   Если ((Hand == (int32)EControllerHand::Left || Hand == (int32)EControllerHand::AnyHand) && Controllers.Contains(EControllerHand::Left))
1513     Записывает в Controller значение Controllers.Find(EControllerHand::Left)
1515   Если ((Hand == (int32)EControllerHand::Right || Hand == (int32)EControllerHand::AnyHand) && Controllers.Contains(EControllerHand::Right))
1517     Записывает в Controller значение Controllers.Find(EControllerHand::Right)
1519   Если (Hand == (int32)EControllerHand::HMD)
1521     Записывает в Controller значение Controllers.Find(EControllerHand::HMD)
1524   Если (Controller)
1526     Объявляет — XrHapticActionInfo HapticActionInfo;
1527     Записывает в HapticActionInfo.type значение XR_TYPE_HAPTIC_ACTION_INFO
1528     Записывает в HapticActionInfo.next значение nullptr
1529     Записывает в HapticActionInfo.subactionPath значение XR_NULL_PATH
1530     Записывает в HapticActionInfo.action значение Controller->VibrationAction
1532     Если (Values.HapticBuffer == nullptr && (Values.Amplitude <= 0.0f || Values.Frequency < XR_FREQUENCY_UNSPECIFIED))
1534       Если (Controller->bHapticActive)
1536         Вызывает XR_ENSURE(xrStopHapticFeedback(Session, &HapticActionInfo))
1538       Записывает в Controller->bHapticActive значение false
1540     Иначе
1542       Объявляет — FOpenXRExtensionChainStructPtrs ScopedExtensionChainStructs;
1543       Если (Values.HapticBuffer != nullptr)
1545         Вызывает OpenXRHMD->GetIOpenXRExtensionPluginDelegates().GetApplyHapticFeedbackAddChainStructsDelegate().Broadcast(&HapticValue, ScopedExtensionChainStructs, Values.HapticBuffer)
1547       Вызывает XR_ENSURE(xrApplyHapticFeedback(Session, &HapticActionInfo, (const XrHapticBaseHeader*)&HapticValue))
1549       Записывает в Controller->bHapticActive значение true
```

<a id="sym-719743"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetHapticFrequencyRange

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1555 · function

```
void FOpenXRInputPlugin::FOpenXRInput::GetHapticFrequencyRange(float & MinFrequency,float & MaxFrequency) const
```

Границы Ctags · строки 1555–1559

```
1557 Записывает в MinFrequency значение XR_FREQUENCY_UNSPECIFIED
1558 Записывает в MaxFrequency значение XR_FREQUENCY_UNSPECIFIED
```

<a id="sym-719744"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetHapticAmplitudeScale

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1561 · function

```
float FOpenXRInputPlugin::FOpenXRInput::GetHapticAmplitudeScale() const
```

Границы Ctags · строки 1561–1564

```
1563 Возвращает 1.0f
```

<a id="sym-719745"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetEnhancedInputUserSettings

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1566 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::SetEnhancedInputUserSettings(TObjectPtr<class UEnhancedInputUserSettings> InputSettings)
```

Границы Ctags · строки 1566–1582

```
1568 Если (bActionsAttached)
1570   Вызывает UE_LOGF(LogHMD, Error, "Attempted to attach a set of enhanced user input settings when actions are already attached for the current session.")
1572   Возвращает false
1575 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>>& MappingContexts = InputSettings->GetRegisteredInputMappingContexts();
1577 Перебор — for (const auto& Context : MappingContexts)
1579   Вызывает InputMappingContextToPriorityMap.Add(TStrongObjectPtr<const UInputMappingContext>(Context), 0)
1581 Возвращает true
```

<a id="sym-719746"></a>

## FOpenXRInputPlugin::FOpenXRInput::AttachInputMappingContexts

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.cpp, строка 1584 · function

```
bool FOpenXRInputPlugin::FOpenXRInput::AttachInputMappingContexts(const TSet<TObjectPtr<UInputMappingContext>> & MappingContexts)
```

Границы Ctags · строки 1584–1598

```
1586 Если (bActionsAttached)
1588   Вызывает UE_LOGF(LogHMD, Error, "Attempted to attach input mapping contexts when action sets are already attached for the current session.")
1590   Возвращает false
1593 Перебор — for (const auto& Context : MappingContexts)
1595   Вызывает InputMappingContextToPriorityMap.Add(TStrongObjectPtr<UInputMappingContext>(Context), 0)
1597 Возвращает true
```

<a id="sym-719747"></a>

## FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 42 · prototype

```
FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction(XrActionSet InActionSet,XrActionType InActionType,const FName & InName,const FString & InLocalizedName,const TArray<XrPath> & InSubactionPaths,const TObjectPtr<const UInputAction> & InObject,IOpenXRHMD * OpenXRHMD=nullptr)
```

[Разбор связанной реализации](symbols-0720.md#sym-719703)

<a id="sym-719748"></a>

## FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 50 · prototype

```
FOpenXRInputPlugin::FOpenXRAction::FOpenXRAction(XrActionSet InActionSet,XrActionType InActionType,const FName & InName,const FString & InLocalizedName,const TArray<XrPath> & InSubactionPaths,IOpenXRHMD * OpenXRHMD=nullptr)
```

[Разбор связанной реализации](symbols-0720.md#sym-719704)

<a id="sym-719749"></a>

## FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 66 · prototype

```
FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet(XrInstance InInstance,const FName & InName,const FString & InLocalizedName,uint32 InPriority,const TObjectPtr<const UInputMappingContext> & InObject,IOpenXRHMD * OpenXRHMD=nullptr)
```

[Разбор связанной реализации](symbols-0720.md#sym-719705)

<a id="sym-719750"></a>

## FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 73 · prototype

```
FOpenXRInputPlugin::FOpenXRActionSet::FOpenXRActionSet(XrInstance InInstance,const FName & InName,const FString & InLocalizedName,uint32 InPriority,IOpenXRHMD * OpenXRHMD=nullptr)
```

[Разбор связанной реализации](symbols-0720.md#sym-719706)

<a id="sym-719751"></a>

## FOpenXRInputPlugin::FOpenXRController::FOpenXRController

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 94 · prototype

```
FOpenXRInputPlugin::FOpenXRController::FOpenXRController(XrActionSet InActionSet,XrPath InUserPath,const char * InName)
```

[Разбор связанной реализации](symbols-0720.md#sym-719707)

<a id="sym-719752"></a>

## FOpenXRInputPlugin::FOpenXRController::AddTrackedDevices

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 96 · prototype

```
void FOpenXRInputPlugin::FOpenXRController::AddTrackedDevices(IOpenXRHMD * HMD)
```

[Разбор связанной реализации](symbols-0720.md#sym-719708)

<a id="sym-719753"></a>

## FOpenXRInputPlugin::FInteractionProfile::FInteractionProfile

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 106 · prototype

```
FOpenXRInputPlugin::FInteractionProfile::FInteractionProfile(XrPath InProfile,bool InHasHaptics)
```

[Разбор связанной реализации](symbols-0720.md#sym-719709)

<a id="sym-719754"></a>

## FOpenXRInputPlugin::FOpenXRInput::FOpenXRInput

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 112 · prototype

```
FOpenXRInputPlugin::FOpenXRInput::FOpenXRInput(IXRTrackingSystem * InTrackingSystem)
```

[Разбор связанной реализации](symbols-0720.md#sym-719710)

<a id="sym-719755"></a>

## FOpenXRInputPlugin::FOpenXRInput::~FOpenXRInput

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 113 · function

```
FOpenXRInputPlugin::FOpenXRInput::~FOpenXRInput()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-719756"></a>

## FOpenXRInputPlugin::FOpenXRInput::OnBeginSession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 116 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::OnBeginSession()
```

[Разбор связанной реализации](symbols-0720.md#sym-719723)

Комментарий исходника

```
IOpenXRAdditionalModule overrides
```

<a id="sym-719757"></a>

## FOpenXRInputPlugin::FOpenXRInput::OnDestroySession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 117 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::OnDestroySession()
```

[Разбор связанной реализации](symbols-0720.md#sym-719724)

<a id="sym-719758"></a>

## FOpenXRInputPlugin::FOpenXRInput::Tick

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 120 · function

```
void FOpenXRInputPlugin::FOpenXRInput::Tick(float DeltaTime)
```

Выполняет присваивание CurrentDeltaTime из DeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в CurrentDeltaTime значение DeltaTime
```

<a id="sym-719759"></a>

## FOpenXRInputPlugin::FOpenXRInput::SendControllerEvents

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 121 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0720.md#sym-719728)

<a id="sym-719760"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetMessageHandler

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 122 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0720.md#sym-719730)

<a id="sym-719761"></a>

## FOpenXRInputPlugin::FOpenXRInput::Exec

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 123 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0720.md#sym-719731)

<a id="sym-719762"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetChannelValue

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 124 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0720.md#sym-719732)

<a id="sym-719763"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetChannelValues

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 125 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-0720.md#sym-719733)

<a id="sym-719764"></a>

## FOpenXRInputPlugin::FOpenXRInput::SupportsForceFeedback

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 126 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::SupportsForceFeedback(int32 ControllerId)
```

[Разбор связанной реализации](symbols-0720.md#sym-719734)

<a id="sym-719765"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetDeviceProperty

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 127 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

[Разбор связанной реализации](symbols-0720.md#sym-719735)

<a id="sym-719766"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetMotionControllerDeviceTypeName

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 129 · prototype

```
FName FOpenXRInputPlugin::FOpenXRInput::GetMotionControllerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719736)

Комментарий исходника

```
IMotionController overrides
```

<a id="sym-719767"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 130 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719737)

<a id="sym-719768"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 131 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719738)

<a id="sym-719769"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPositionForTime

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 132 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719739)

<a id="sym-719770"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetControllerTrackingStatus

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 133 · prototype

```
ETrackingStatus FOpenXRInputPlugin::FOpenXRInput::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719740)

<a id="sym-719771"></a>

## FOpenXRInputPlugin::FOpenXRInput::EnumerateSources

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 134 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719741)

<a id="sym-719772"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetEnhancedInputUserSettings

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 135 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::SetEnhancedInputUserSettings(TObjectPtr<class UEnhancedInputUserSettings> InputSettings)
```

[Разбор связанной реализации](symbols-0720.md#sym-719745)

<a id="sym-719773"></a>

## FOpenXRInputPlugin::FOpenXRInput::AttachInputMappingContexts

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 136 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::AttachInputMappingContexts(const TSet<TObjectPtr<UInputMappingContext>> & MappingContexts)
```

[Разбор связанной реализации](symbols-0720.md#sym-719746)

<a id="sym-719774"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetHapticDevice

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 139 · function

```
IHapticDevice * FOpenXRInputPlugin::FOpenXRInput::GetHapticDevice()
```

AST · строки 139–139

```
139 Возвращает (IHapticDevice*)this
```

<a id="sym-719775"></a>

## FOpenXRInputPlugin::FOpenXRInput::SetHapticFeedbackValues

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 140 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-0720.md#sym-719742)

<a id="sym-719776"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetHapticFrequencyRange

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 142 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::GetHapticFrequencyRange(float & MinFrequency,float & MaxFrequency) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719743)

<a id="sym-719777"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetHapticAmplitudeScale

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 143 · prototype

```
float FOpenXRInputPlugin::FOpenXRInput::GetHapticAmplitudeScale() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719744)

<a id="sym-719778"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetActionForMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 162 · prototype

```
XrAction FOpenXRInputPlugin::FOpenXRInput::GetActionForMotionSource(FName MotionSource) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719711)

<a id="sym-719779"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetDeviceIDForMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 163 · prototype

```
int32 FOpenXRInputPlugin::FOpenXRInput::GetDeviceIDForMotionSource(FName MotionSource) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719712)

<a id="sym-719780"></a>

## FOpenXRInputPlugin::FOpenXRInput::GetUserPathForMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 164 · prototype

```
XrPath FOpenXRInputPlugin::FOpenXRInput::GetUserPathForMotionSource(FName MotionSource) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719713)

<a id="sym-719781"></a>

## FOpenXRInputPlugin::FOpenXRInput::IsOpenXRInputSupportedMotionSource

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 165 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::IsOpenXRInputSupportedMotionSource(const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719714)

<a id="sym-719782"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 182 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::BuildActions(XrSession Session)
```

[Разбор связанной реализации](symbols-0720.md#sym-719715)

<a id="sym-719783"></a>

## FOpenXRInputPlugin::FOpenXRInput::SyncActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 183 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::SyncActions(XrSession Session)
```

[Разбор связанной реализации](symbols-0720.md#sym-719725)

<a id="sym-719784"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildLegacyActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 184 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::BuildLegacyActions(TMap<FString,FInteractionProfile> & Profiles)
```

[Разбор связанной реализации](symbols-0720.md#sym-719717)

<a id="sym-719785"></a>

## FOpenXRInputPlugin::FOpenXRInput::BuildEnhancedActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 185 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::BuildEnhancedActions(TMap<FString,FInteractionProfile> & Profiles)
```

[Разбор связанной реализации](symbols-0720.md#sym-719718)

<a id="sym-719786"></a>

## FOpenXRInputPlugin::FOpenXRInput::DestroyActions

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 186 · prototype

```
void FOpenXRInputPlugin::FOpenXRInput::DestroyActions()
```

[Разбор связанной реализации](symbols-0720.md#sym-719719)

<a id="sym-719787"></a>

## FOpenXRInputPlugin::FOpenXRInput::SuggestBindings

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 189 · prototype

```
int32 FOpenXRInputPlugin::FOpenXRInput::SuggestBindings(TMap<FString,FInteractionProfile> & Profiles,FOpenXRAction & Action,const TArray<T> & Mappings)
```

[Разбор связанной реализации](symbols-0720.md#sym-719720)

<a id="sym-719788"></a>

## FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 190 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey(TMap<FString,FInteractionProfile> & Profiles,FOpenXRAction & Action,const FKey & Key,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0720.md#sym-719721)

<a id="sym-719789"></a>

## FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 191 · prototype

```
bool FOpenXRInputPlugin::FOpenXRInput::SuggestBindingForKey(TMap<FString,FInteractionProfile> & Profiles,FOpenXRAction & Action,const FKey & Key)
```

[Разбор связанной реализации](symbols-0720.md#sym-719722)

<a id="sym-719790"></a>

## FOpenXRInputPlugin::FOpenXRInputPlugin

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 197 · prototype

```
FOpenXRInputPlugin::FOpenXRInputPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-719791"></a>

## FOpenXRInputPlugin::~FOpenXRInputPlugin

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 198 · prototype

```
FOpenXRInputPlugin::~FOpenXRInputPlugin()
```

[Разбор связанной реализации](symbols-0720.md#sym-719701)

<a id="sym-719792"></a>

## FOpenXRInputPlugin::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 200 · prototype

```
void FOpenXRInputPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719702)

<a id="sym-719793"></a>

## FOpenXRInputPlugin::CreateInputDevice

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInput.h, строка 201 · prototype

```
TSharedPtr<class IInputDevice> FOpenXRInputPlugin::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0720.md#sym-719699)

<a id="sym-719794"></a>

## UOpenXRInputFunctionLibrary::UOpenXRInputFunctionLibrary

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInputFunctionLibrary.cpp, строка 12 · function

```
UOpenXRInputFunctionLibrary::UOpenXRInputFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-719795"></a>

## UOpenXRInputFunctionLibrary::BeginXRSession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInputFunctionLibrary.cpp, строка 18 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UOpenXRInputFunctionLibrary::BeginXRSession(const TSet<UInputMappingContext * > & InputMappingContexts)
```

AST · строки 18–38

```
20 Объявляет — TSet<TObjectPtr<UInputMappingContext>> Contexts;
21 Перебор — for (UInputMappingContext* Context : InputMappingContexts)
23   Вызывает Contexts.Add(Context)
26 Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>(IMotionController::GetModularFeatureName());
27 Перебор — for (auto MotionController : MotionControllers)
29   Если (MotionController == nullptr)
31     Переходит к следующей итерации — continue;
34   Вызывает MotionController->AttachInputMappingContexts(Contexts)
37 Возвращает UHeadMountedDisplayFunctionLibrary::EnableHMD(true)
```

<a id="sym-719796"></a>

## UOpenXRInputFunctionLibrary::EndXRSession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Private/OpenXRInputFunctionLibrary.cpp, строка 41 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UOpenXRInputFunctionLibrary::EndXRSession()
```

Передаёт управление UHeadMountedDisplayFunctionLibrary::EnableHMD с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает UHeadMountedDisplayFunctionLibrary::EnableHMD(false)
```

<a id="sym-719797"></a>

## IOpenXRInputPlugin::Get

Plugins/Runtime/OpenXR/Source/OpenXRInput/Public/IOpenXRInputPlugin.h, строка 24 · function

```
IOpenXRInputPlugin & IOpenXRInputPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IOpenXRInputPlugin >("OpenXRInput")
```

<a id="sym-719798"></a>

## IOpenXRInputPlugin::IsAvailable

Plugins/Runtime/OpenXR/Source/OpenXRInput/Public/IOpenXRInputPlugin.h, строка 34 · function

```
bool IOpenXRInputPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("OpenXRInput")
```

<a id="sym-719799"></a>

## UOpenXRInputFunctionLibrary::BeginXRSession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Public/OpenXRInputFunctionLibrary.h, строка 24 · prototype

```
bool UOpenXRInputFunctionLibrary::BeginXRSession(const TSet<UInputMappingContext * > & InputMappingContexts)
```

[Разбор связанной реализации](symbols-0720.md#sym-719795)

Комментарий исходника

```
Begin an XR session with the provided input mapping. This will make the tracking system aware of the actions and bindings that are used for XR motion controllers.
Attaching input configs to the session can only be done once, so this is a helper function to attach the input mapping contexts and start the XR session correctly.

@param InputMappingContexts		The set of input mapping contexts used for XR

@return			False if the input mapping contexts can't be attached to the session, true otherwise
```

<a id="sym-719800"></a>

## UOpenXRInputFunctionLibrary::EndXRSession

Plugins/Runtime/OpenXR/Source/OpenXRInput/Public/OpenXRInputFunctionLibrary.h, строка 28 · prototype

```
void UOpenXRInputFunctionLibrary::EndXRSession()
```

[Разбор связанной реализации](symbols-0720.md#sym-719796)

<a id="sym-719801"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FOpenXREyeTrackerModule,OpenXREyeTracker)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-719802"></a>

## FOpenXREyeTracker::FOpenXREyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 18 · function

```
FOpenXREyeTracker::FOpenXREyeTracker()
```

Передаёт управление RegisterOpenXRExtensionModularFeature без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает RegisterOpenXRExtensionModularFeature()
```

<a id="sym-719803"></a>

## FOpenXREyeTracker::~FOpenXREyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 23 · function

```
FOpenXREyeTracker::~FOpenXREyeTracker()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Destroy()
```

<a id="sym-719804"></a>

## FOpenXREyeTracker::Destroy

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 28 · function

```
void FOpenXREyeTracker::Destroy()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-719805"></a>

## FOpenXREyeTracker::GetRequiredExtensions

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 32 · function

```
bool FOpenXREyeTracker::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 32–49

```
34 Объявляет — TArray<XrApiLayerProperties> Properties;
35 Вызывает EnumerateOpenXRApiLayers(Properties)
38 Перебор — for (const XrApiLayerProperties& Layer : Properties)
40   Если (FCStringAnsi::Strstr(Layer.layerName, "XR_APILAYER_VIVE_eye_tracking") && Layer.layerVersion <= 1)
43     Возвращает false
47 Вызывает OutExtensions.Add(XR_EXT_EYE_GAZE_INTERACTION_EXTENSION_NAME)
48 Возвращает true
```

<a id="sym-719806"></a>

## FOpenXREyeTracker::PostCreateInstance

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 51 · function

```
void FOpenXREyeTracker::PostCreateInstance(XrInstance InInstance)
```

Выполняет присваивание Instance из InInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в Instance значение InInstance
```

<a id="sym-719807"></a>

## FOpenXREyeTracker::GetInteractionProfiles

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 56 · function

```
bool FOpenXREyeTracker::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

AST · строки 56–64

```
58 Вызывает OutKeyPrefixes.Add("EyeTracker")
59 Вызывает OutHasHaptics.Add(false)
60 Объявляет — XrPath OutPath;
61 Объявляет — XrResult Result = xrStringToPath(InInstance, "/interaction_profiles/ext/eye_gaze_interaction", &OutPath);
62 Вызывает OutPaths.Add(OutPath)
63 Возвращает Result == XR_SUCCESS
```

<a id="sym-719808"></a>

## FOpenXREyeTracker::AttachActionSets

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 66 · function

```
void FOpenXREyeTracker::AttachActionSets(TSet<XrActionSet> & OutActionSets)
```

AST · строки 66–134

```
68 Вызывает check(Instance != XR_NULL_HANDLE)
85 Если (EyeTrackerActionSet != XR_NULL_HANDLE)
87   Вызывает xrDestroyActionSet(EyeTrackerActionSet)
88   Записывает в EyeTrackerActionSet значение XR_NULL_HANDLE
89   Записывает в EyeTrackerAction значение XR_NULL_HANDLE
93 Объявляет — XrActionSetCreateInfo Info;
94 Записывает в Info.type значение XR_TYPE_ACTION_SET_CREATE_INFO
95 Записывает в Info.next значение nullptr
96 Вызывает FCStringAnsi::Strncpy(Info.actionSetName, "openxreyetrackeractionset", XR_MAX_ACTION_SET_NAME_SIZE)
97 Вызывает FCStringAnsi::Strncpy(Info.localizedActionSetName, "OpenXR Eye Tracker Action Set", XR_MAX_LOCALIZED_ACTION_SET_NAME_SIZE)
98 Записывает в Info.priority значение 0
99 Вызывает XR_ENSURE(xrCreateActionSet(Instance, &Info, &EyeTrackerActionSet))
103 Вызывает check(EyeTrackerAction == XR_NULL_HANDLE)
104 Объявляет — XrActionCreateInfo Info;
105 Записывает в Info.type значение XR_TYPE_ACTION_CREATE_INFO
106 Записывает в Info.next значение nullptr
107 Записывает в Info.countSubactionPaths значение 0
108 Записывает в Info.subactionPaths значение nullptr
109 Вызывает FCStringAnsi::Strncpy(Info.actionName, "openxreyetrackeraction", XR_MAX_ACTION_NAME_SIZE)
110 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, "OpenXR Eye Tracker Action", XR_MAX_LOCALIZED_ACTION_NAME_SIZE)
111 Записывает в Info.actionType значение XR_ACTION_TYPE_POSE_INPUT
112 Вызывает XR_ENSURE(xrCreateAction(EyeTrackerActionSet, &Info, &EyeTrackerAction))
116 Объявляет — XrPath EyeGazeInteractionProfilePath = XR_NULL_PATH;
117 Вызывает XR_ENSURE(xrStringToPath(Instance, "/interaction_profiles/ext/eye_gaze_interaction", &EyeGazeInteractionProfilePath))
119 Объявляет — XrPath GazePosePath = XR_NULL_PATH;
120 Вызывает XR_ENSURE(xrStringToPath(Instance, "/user/eyes_ext/input/gaze_ext/pose", &GazePosePath))
122 Объявляет — XrActionSuggestedBinding Bindings;
123 Записывает в Bindings.action значение EyeTrackerAction
124 Записывает в Bindings.binding значение GazePosePath
126 Объявляет — XrInteractionProfileSuggestedBinding SuggestedBindings{ XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING };
127 Записывает в SuggestedBindings.interactionProfile значение EyeGazeInteractionProfilePath
128 Записывает в SuggestedBindings.suggestedBindings значение &Bindings
129 Записывает в SuggestedBindings.countSuggestedBindings значение 1
130 Вызывает XR_ENSURE(xrSuggestInteractionProfileBindings(Instance, &SuggestedBindings))
133 Вызывает OutActionSets.Add(EyeTrackerActionSet)
```

<a id="sym-719809"></a>

## FOpenXREyeTracker::OnBeginSession

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 136 · function

```
const void * FOpenXREyeTracker::OnBeginSession(XrSession InSession,const void * InNext)
```

AST · строки 136–160

```
138 Объявляет — static FName SystemName(TEXT("OpenXR"));
139 Если (GEngine->XRSystem.IsValid() && (GEngine->XRSystem->GetSystemName() == SystemName))
141   Записывает в XRTrackingSystem значение GEngine->XRSystem.Get()
144 Если (GazeActionSpace == XR_NULL_HANDLE)
146   Записывает в GazeActionSpace значение XR_NULL_HANDLE
147   Объявляет — XrActionSpaceCreateInfo CreateActionSpaceInfo{ XR_TYPE_ACTION_SPACE_CREATE_INFO };
148   Вызывает check(EyeTrackerAction != XR_NULL_HANDLE)
149   Записывает в CreateActionSpaceInfo.action значение EyeTrackerAction
150   Записывает в CreateActionSpaceInfo.poseInActionSpace значение ToXrPose(FTransform::Identity)
151   Вызывает XR_ENSURE(xrCreateActionSpace(InSession, &CreateActionSpaceInfo, &GazeActionSpace))
153   Записывает в SyncInfo.countActiveActionSets значение 0
154   Записывает в SyncInfo.activeActionSets значение XR_NULL_HANDLE
157 Записывает в bSessionStarted значение true
159 Возвращает InNext
```

<a id="sym-719810"></a>

## FOpenXREyeTracker::OnDestroySession

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 162 · function

```
void FOpenXREyeTracker::OnDestroySession(XrSession InSession)
```

AST · строки 162–169

```
164 Если (GazeActionSpace)
166   Вызывает XR_ENSURE(xrDestroySpace(GazeActionSpace))
168 Записывает в GazeActionSpace значение XR_NULL_HANDLE
```

<a id="sym-719811"></a>

## FOpenXREyeTracker::GetActiveActionSetsForSync

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 171 · function

```
void FOpenXREyeTracker::GetActiveActionSetsForSync(TArray<XrActiveActionSet> & OutActiveSets)
```

AST · строки 171–176

```
173 Вызывает check(EyeTrackerActionSet != XR_NULL_HANDLE)
175 Вызывает OutActiveSets.Add(XrActiveActionSet{ EyeTrackerActionSet, XR_NULL_PATH })
```

<a id="sym-719812"></a>

## FOpenXREyeTracker::PostSyncActions

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 178 · function

```
void FOpenXREyeTracker::PostSyncActions(XrSession InSession)
```

AST · строки 178–185

```
180 Вызывает check(EyeTrackerAction != XR_NULL_HANDLE)
182 Объявляет — XrActionStateGetInfo GetActionStateInfo{ XR_TYPE_ACTION_STATE_GET_INFO };
183 Записывает в GetActionStateInfo.action значение EyeTrackerAction
184 Вызывает XR_ENSURE(xrGetActionStatePose(InSession, &GetActionStateInfo, &ActionStatePose))
```

<a id="sym-719813"></a>

## FOpenXREyeTracker::UpdateDeviceLocations

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 187 · function

```
void FOpenXREyeTracker::UpdateDeviceLocations(XrSession InSession,XrTime DisplayTime,XrSpace TrackingSpace)
```

AST · строки 187–200

```
189 Если (ActionStatePose.isActive)
191   Вызывает check(GazeActionSpace != XR_NULL_HANDLE)
192   Вызывает XR_ENSURE(xrLocateSpace(GazeActionSpace, TrackingSpace, DisplayTime, &EyeTrackerSpaceLocation))
194 Иначе
197   Объявляет — const XrSpaceLocationFlags TrackedFlags = XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT;
198   Обновляет EyeTrackerSpaceLocation.locationFlags операцией &= с ~TrackedFlags
```

<a id="sym-719814"></a>

## FOpenXREyeTracker::GetEyeTrackerGazeData

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 202 · function

```
bool FOpenXREyeTracker::GetEyeTrackerGazeData(FEyeTrackerGazeData & OutGazeData) const
```

AST · строки 202–242

```
204 Если (!bSessionStarted)
206   Записывает в OutGazeData значение FEyeTrackerGazeData()
207   Возвращает false
210 Объявляет — const XrSpaceLocationFlags ValidFlags = XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT;
211 Объявляет — const XrSpaceLocationFlags TrackedFlags = XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT;
213 Если ((EyeTrackerSpaceLocation.locationFlags & ValidFlags) != ValidFlags)
216   Записывает в OutGazeData значение FEyeTrackerGazeData()
217   Возвращает false
219 Иначе
219   Если ((EyeTrackerSpaceLocation.locationFlags & TrackedFlags) != TrackedFlags)
222     Записывает в OutGazeData.ConfidenceValue значение 0.0f
224   Иначе
227     Записывает в OutGazeData.ConfidenceValue значение 1.0f
230 Объявляет — const float WorldToMetersScale = XRTrackingSystem->GetWorldToMetersScale();
231 Объявляет — const XrPosef& Pose = EyeTrackerSpaceLocation.pose;
232 Объявляет — const FTransform EyeTrackerTransform = ToFTransform(Pose, WorldToMetersScale);
234 Объявляет — const FTransform& TrackingToWoldTransform = XRTrackingSystem->GetTrackingToWorldTransform();
235 Объявляет — const FTransform EyeTransform = EyeTrackerTransform * TrackingToWoldTransform;
237 Записывает в OutGazeData.GazeDirection значение EyeTransform.TransformVector(FVector::ForwardVector)
238 Записывает в OutGazeData.GazeOrigin значение EyeTransform.GetLocation()
239 Записывает в OutGazeData.FixationPoint значение FVector::ZeroVector
241 Возвращает true
```

<a id="sym-719815"></a>

## FOpenXREyeTracker::GetEyeTrackerStereoGazeData

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 244 · function

```
bool FOpenXREyeTracker::GetEyeTrackerStereoGazeData(FEyeTrackerStereoGazeData & OutStereoGazeData) const
```

AST · строки 244–248

```
246 Записывает в OutStereoGazeData значение FEyeTrackerStereoGazeData()
247 Возвращает false
```

<a id="sym-719816"></a>

## FOpenXREyeTracker::GetEyeTrackerStatus

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 250 · function

```
EEyeTrackerStatus FOpenXREyeTracker::GetEyeTrackerStatus() const
```

AST · строки 250–273

```
252 Если (!bSessionStarted)
254   Возвращает EEyeTrackerStatus::NotConnected
257 Объявляет — const XrSpaceLocationFlags ValidFlags = XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT;
258 Объявляет — const XrSpaceLocationFlags TrackedFlags = XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT;
260 Если ((EyeTrackerSpaceLocation.locationFlags & ValidFlags) != ValidFlags)
262   Возвращает EEyeTrackerStatus::NotTracking
265 Если ((EyeTrackerSpaceLocation.locationFlags & TrackedFlags) != TrackedFlags)
267   Возвращает EEyeTrackerStatus::NotTracking
269 Иначе
271   Возвращает EEyeTrackerStatus::Tracking
```

<a id="sym-719817"></a>

## FOpenXREyeTracker::IsStereoGazeDataAvailable

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 275 · function

```
bool FOpenXREyeTracker::IsStereoGazeDataAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 275–278

```
277 Возвращает false
```

<a id="sym-719818"></a>

## FOpenXREyeTracker::DrawDebug

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 280 · function

```
void FOpenXREyeTracker::DrawDebug(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 280–309

```
282 Если (!bSessionStarted)
284   Завершает вызов без значения
287 Объявляет — const XrSpaceLocationFlags ValidFlags = XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT;
288 Объявляет — const XrSpaceLocationFlags TrackedFlags = XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT;
290 Если ((EyeTrackerSpaceLocation.locationFlags & ValidFlags) != ValidFlags)
292   Завершает вызов без значения
295 Объявляет — FColor DrawColor = FColor::Yellow;
296 Если ((EyeTrackerSpaceLocation.locationFlags & TrackedFlags) == TrackedFlags)
298   Записывает в DrawColor значение FColor::Green
301 Объявляет — const float WorldToMetersScale = XRTrackingSystem->GetWorldToMetersScale();
302 Объявляет — const XrPosef& Pose = EyeTrackerSpaceLocation.pose;
303 Объявляет — FTransform EyeTrackerTransform = ToFTransform(Pose, WorldToMetersScale);
305 Объявляет — FVector GazeDirection = EyeTrackerTransform.TransformVector(FVector::ForwardVector);
306 Объявляет — FVector GazeOrigin = EyeTrackerTransform.GetLocation();
307 Объявляет — FVector DebugPos = GazeOrigin + (GazeDirection * 100.0f);
308 Вызывает DrawDebugSphere(HUD->GetWorld(), DebugPos, 20.0f, 16, DrawColor)
```

<a id="sym-719819"></a>

## FOpenXREyeTrackerModule::FOpenXREyeTrackerModule

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 315 · function

```
FOpenXREyeTrackerModule::FOpenXREyeTrackerModule()
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-719820"></a>

## FOpenXREyeTrackerModule::StartupModule

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 319 · function

```
void FOpenXREyeTrackerModule::StartupModule()
```

AST · строки 319–324

```
321 Вызывает IEyeTrackerModule::StartupModule()
322 Записывает в EyeTracker значение TSharedPtr<FOpenXREyeTracker, ESPMode::ThreadSafe>(new FOpenXREyeTracker())
323 Записывает в OnDrawDebugHandle значение AHUD::OnShowDebugInfo.AddRaw(this, &FOpenXREyeTrackerModule::OnDrawDebug)
```

<a id="sym-719821"></a>

## FOpenXREyeTrackerModule::ShutdownModule

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 326 · function

```
void FOpenXREyeTrackerModule::ShutdownModule()
```

Передаёт управление AHUD::OnShowDebugInfo.Remove с аргументами OnDrawDebugHandle. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает AHUD::OnShowDebugInfo.Remove(OnDrawDebugHandle)
```

<a id="sym-719822"></a>

## FOpenXREyeTrackerModule::CreateEyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 331 · function

```
TSharedPtr<class IEyeTracker,ESPMode::ThreadSafe> FOpenXREyeTrackerModule::CreateEyeTracker()
```

AST · строки 331–334

```
333 Возвращает EyeTracker
```

<a id="sym-719823"></a>

## FOpenXREyeTrackerModule::OnDrawDebug

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 336 · function

```
void FOpenXREyeTrackerModule::OnDrawDebug(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 336–345

```
338 Если (CVarEnableOpenXREyetrackingDebug.GetValueOnGameThread())
340   Если (EyeTracker.IsValid())
342     Вызывает EyeTracker->DrawDebug(HUD, Canvas, DisplayInfo, YL, YPos)
```

<a id="sym-719824"></a>

## FOpenXREyeTrackerModule::IsEyeTrackerConnected

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.cpp, строка 347 · function

```
bool FOpenXREyeTrackerModule::IsEyeTrackerConnected() const
```

AST · строки 347–359

```
349 Если (EyeTracker.IsValid())
351   Объявляет — EEyeTrackerStatus Status = EyeTracker->GetEyeTrackerStatus();
352   Если ((Status != EEyeTrackerStatus::NotTracking) && (Status != EEyeTrackerStatus::NotConnected))
354     Возвращает true
358 Возвращает false
```

<a id="sym-719825"></a>

## FOpenXREyeTracker::FOpenXREyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 16 · prototype

```
FOpenXREyeTracker::FOpenXREyeTracker()
```

[Разбор связанной реализации](symbols-0720.md#sym-719802)

<a id="sym-719826"></a>

## FOpenXREyeTracker::~FOpenXREyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 17 · prototype

```
FOpenXREyeTracker::~FOpenXREyeTracker()
```

[Разбор связанной реализации](symbols-0720.md#sym-719803)

<a id="sym-719827"></a>

## FOpenXREyeTracker::Destroy

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 22 · prototype

```
void FOpenXREyeTracker::Destroy()
```

[Разбор связанной реализации](symbols-0720.md#sym-719804)

Комментарий исходника

```
*********************************************************************
```

<a id="sym-719828"></a>

## FOpenXREyeTracker::SetEyeTrackedPlayer

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 23 · function

```
void FOpenXREyeTracker::SetEyeTrackedPlayer(APlayerController * PlayerController)
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-719829"></a>

## FOpenXREyeTracker::GetEyeTrackerGazeData

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 24 · prototype

```
bool FOpenXREyeTracker::GetEyeTrackerGazeData(FEyeTrackerGazeData & OutGazeData) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719814)

<a id="sym-719830"></a>

## FOpenXREyeTracker::GetEyeTrackerStereoGazeData

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 25 · prototype

```
bool FOpenXREyeTracker::GetEyeTrackerStereoGazeData(FEyeTrackerStereoGazeData & OutGazeData) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719815)

<a id="sym-719831"></a>

## FOpenXREyeTracker::GetEyeTrackerStatus

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 26 · prototype

```
EEyeTrackerStatus FOpenXREyeTracker::GetEyeTrackerStatus() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719816)

<a id="sym-719832"></a>

## FOpenXREyeTracker::IsStereoGazeDataAvailable

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 27 · prototype

```
bool FOpenXREyeTracker::IsStereoGazeDataAvailable() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719817)

<a id="sym-719833"></a>

## FOpenXREyeTracker::GetDisplayName

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 33 · function

```
FString FOpenXREyeTracker::GetDisplayName()
```

AST · строки 33–36

```
35 Возвращает FString(TEXT("OpenXREyeTracker"))
```

<a id="sym-719834"></a>

## FOpenXREyeTracker::GetRequiredExtensions

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 37 · prototype

```
bool FOpenXREyeTracker::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0720.md#sym-719805)

<a id="sym-719835"></a>

## FOpenXREyeTracker::PostCreateInstance

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 38 · prototype

```
void FOpenXREyeTracker::PostCreateInstance(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719806)

<a id="sym-719836"></a>

## FOpenXREyeTracker::GetInteractionProfiles

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 39 · prototype

```
bool FOpenXREyeTracker::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

[Разбор связанной реализации](symbols-0720.md#sym-719807)

<a id="sym-719837"></a>

## FOpenXREyeTracker::AttachActionSets

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 40 · prototype

```
void FOpenXREyeTracker::AttachActionSets(TSet<XrActionSet> & OutActionSets)
```

[Разбор связанной реализации](symbols-0720.md#sym-719808)

<a id="sym-719838"></a>

## FOpenXREyeTracker::OnBeginSession

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 41 · prototype

```
const void * FOpenXREyeTracker::OnBeginSession(XrSession InSession,const void * InNext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719809)

<a id="sym-719839"></a>

## FOpenXREyeTracker::OnDestroySession

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 42 · prototype

```
void FOpenXREyeTracker::OnDestroySession(XrSession InSession)
```

[Разбор связанной реализации](symbols-0720.md#sym-719810)

<a id="sym-719840"></a>

## FOpenXREyeTracker::GetActiveActionSetsForSync

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 43 · prototype

```
void FOpenXREyeTracker::GetActiveActionSetsForSync(TArray<XrActiveActionSet> & OutActiveSets)
```

[Разбор связанной реализации](symbols-0720.md#sym-719811)

<a id="sym-719841"></a>

## FOpenXREyeTracker::PostSyncActions

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 44 · prototype

```
void FOpenXREyeTracker::PostSyncActions(XrSession InSession)
```

[Разбор связанной реализации](symbols-0720.md#sym-719812)

<a id="sym-719842"></a>

## FOpenXREyeTracker::UpdateDeviceLocations

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 45 · prototype

```
void FOpenXREyeTracker::UpdateDeviceLocations(XrSession InSession,XrTime DisplayTime,XrSpace TrackingSpace)
```

[Разбор связанной реализации](symbols-0720.md#sym-719813)

<a id="sym-719843"></a>

## FOpenXREyeTracker::DrawDebug

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 47 · prototype

```
void FOpenXREyeTracker::DrawDebug(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0720.md#sym-719818)

<a id="sym-719844"></a>

## FOpenXREyeTrackerModule::FOpenXREyeTrackerModule

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 69 · prototype

```
FOpenXREyeTrackerModule::FOpenXREyeTrackerModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719819)

<a id="sym-719845"></a>

## FOpenXREyeTrackerModule::StartupModule

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 70 · prototype

```
void FOpenXREyeTrackerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719820)

<a id="sym-719846"></a>

## FOpenXREyeTrackerModule::ShutdownModule

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 71 · prototype

```
void FOpenXREyeTrackerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719821)

<a id="sym-719847"></a>

## FOpenXREyeTrackerModule::CreateEyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 72 · prototype

```
TSharedPtr<class IEyeTracker,ESPMode::ThreadSafe> FOpenXREyeTrackerModule::CreateEyeTracker()
```

[Разбор связанной реализации](symbols-0720.md#sym-719822)

<a id="sym-719848"></a>

## FOpenXREyeTrackerModule::IsEyeTrackerConnected

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 78 · prototype

```
bool FOpenXREyeTrackerModule::IsEyeTrackerConnected() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719824)

<a id="sym-719849"></a>

## FOpenXREyeTrackerModule::OnDrawDebug

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Private/OpenXREyeTracker.h, строка 84 · prototype

```
void FOpenXREyeTrackerModule::OnDrawDebug(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0720.md#sym-719823)

<a id="sym-719850"></a>

## IOpenXREyeTrackerModule::Get

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Public/IOpenXREyeTrackerModule.h, строка 23 · function

```
IOpenXREyeTrackerModule & IOpenXREyeTrackerModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IOpenXREyeTrackerModule>("OpenXREyeTracker")
```

<a id="sym-719851"></a>

## IOpenXREyeTrackerModule::IsAvailable

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Public/IOpenXREyeTrackerModule.h, строка 34 · function

```
bool IOpenXREyeTrackerModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("OpenXREyeTracker")
```

<a id="sym-719852"></a>

## IOpenXREyeTrackerModule::GetModuleKeyName

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/Public/IOpenXREyeTrackerModule.h, строка 39 · function

```
FString IOpenXREyeTrackerModule::GetModuleKeyName() const
```

Возвращает результат TEXT с аргументами "OpenXREyeTracker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("OpenXREyeTracker")
```

<a id="sym-719853"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceDisplayName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.cpp, строка 10 · function

```
FText ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "HandTrackingLiveLinkSourceName", "Windows Mixed Reality Hand Tracking Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("HandTrackingLiveLinkSourceName", "Windows Mixed Reality Hand Tracking Source")
```

<a id="sym-719854"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceTooltip

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.cpp, строка 15 · function

```
FText ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "HandTrackingLiveLinkSourceTooltip", "Windows Mixed Reality Hand Tracking Key Points Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("HandTrackingLiveLinkSourceTooltip", "Windows Mixed Reality Hand Tracking Key Points Source")
```

<a id="sym-719855"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::GetMenuType

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.cpp, строка 20 · function

```
ULiveLinkOpenXRHandTrackingSourceFactory::EMenuType ULiveLinkOpenXRHandTrackingSourceFactory::GetMenuType() const
```

AST · строки 20–32

```
22 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
24   Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
26   Если (!IOpenXRHandTrackingModule::Get().IsLiveLinkSourceValid() || !LiveLinkClient.HasSourceBeenAdded(IOpenXRHandTrackingModule::Get().GetLiveLinkSource()))
28     Возвращает EMenuType::MenuEntry
31 Возвращает EMenuType::Disabled
```

<a id="sym-719856"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::CreateSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.cpp, строка 34 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkOpenXRHandTrackingSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 34–37

```
36 Возвращает IOpenXRHandTrackingModule::Get().GetLiveLinkSource()
```

<a id="sym-719857"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceDisplayName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.h, строка 15 · prototype

```
FText ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719853)

<a id="sym-719858"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceTooltip

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.h, строка 16 · prototype

```
FText ULiveLinkOpenXRHandTrackingSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719854)

<a id="sym-719859"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::GetMenuType

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.h, строка 18 · prototype

```
EMenuType ULiveLinkOpenXRHandTrackingSourceFactory::GetMenuType() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719855)

<a id="sym-719860"></a>

## ULiveLinkOpenXRHandTrackingSourceFactory::CreateSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/LiveLinkOpenXRHandTrackingSourceFactory.h, строка 19 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkOpenXRHandTrackingSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719856)

<a id="sym-719861"></a>

## FOpenXRHandTrackingModule::FOpenXRHandTrackingModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 30 · function

```
FOpenXRHandTrackingModule::FOpenXRHandTrackingModule()
```

AST · строки 30–33

```
31 Инициализирует — : InputDevice(nullptr) , bLiveLinkSourceRegistered(false)
33 Пустое тело функции.
```

<a id="sym-719862"></a>

## FOpenXRHandTrackingModule::StartupModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 35 · function

```
void FOpenXRHandTrackingModule::StartupModule()
```

AST · строки 35–50

```
37 Вызывает IOpenXRHandTrackingModule::StartupModule()
48 Объявляет — TSharedPtr<FGenericApplicationMessageHandler> DummyMessageHandler(new FGenericApplicationMessageHandler());
49 Вызывает CreateInputDevice(DummyMessageHandler.ToSharedRef())
```

<a id="sym-719863"></a>

## FOpenXRHandTrackingModule::ShutdownModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 52 · function

```
void FOpenXRHandTrackingModule::ShutdownModule()
```

Передаёт управление IOpenXRHandTrackingModule::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает IOpenXRHandTrackingModule::ShutdownModule()
```

<a id="sym-719864"></a>

## FOpenXRHandTrackingModule::CreateInputDevice

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 57 · function

```
TSharedPtr<class IInputDevice> FOpenXRHandTrackingModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 57–71

```
59 Если (!InputDevice.IsValid())
61   Объявляет — TSharedPtr<FOpenXRHandTracking> HandTrackingInputDevice(new FOpenXRHandTracking(InMessageHandler));
62   Записывает в InputDevice значение HandTrackingInputDevice
64   Возвращает InputDevice
66 Иначе
68   Вызывает InputDevice.Get()->SetMessageHandler(InMessageHandler)
69   Возвращает InputDevice
```

<a id="sym-719865"></a>

## FOpenXRHandTrackingModule::GetInputDevice

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 73 · function

```
TSharedPtr<IInputDevice> FOpenXRHandTrackingModule::GetInputDevice()
```

AST · строки 73–80

```
75 Если (!InputDevice.IsValid())
77   Вызывает CreateInputDevice(FSlateApplication::Get().GetPlatformApplication()->GetMessageHandler())
79 Возвращает InputDevice
```

<a id="sym-719866"></a>

## FOpenXRHandTrackingModule::GetLiveLinkSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 82 · function

```
TSharedPtr<ILiveLinkSource> FOpenXRHandTrackingModule::GetLiveLinkSource()
```

AST · строки 82–89

```
84 Если (!InputDevice.IsValid())
86   Вызывает CreateInputDevice(FSlateApplication::Get().GetPlatformApplication()->GetMessageHandler())
88 Возвращает InputDevice
```

<a id="sym-719867"></a>

## FOpenXRHandTrackingModule::IsLiveLinkSourceValid

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 91 · function

```
bool FOpenXRHandTrackingModule::IsLiveLinkSourceValid() const
```

Возвращает результат InputDevice.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает InputDevice.IsValid()
```

<a id="sym-719868"></a>

## FOpenXRHandTrackingModule::AddLiveLinkSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 96 · function

```
void FOpenXRHandTrackingModule::AddLiveLinkSource()
```

AST · строки 96–111

```
98 Если (bLiveLinkSourceRegistered)
100   Завершает вызов без значения
103 Вызывает ensureMsgf(FModuleManager::Get().LoadModule("LiveLink"), TEXT("OpenXRHandTracking depends on the LiveLink module."))
104 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
105 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
107   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
108   Вызывает LiveLinkClient->AddSource(GetLiveLinkSource())
109   Записывает в bLiveLinkSourceRegistered значение true
```

<a id="sym-719869"></a>

## FOpenXRHandTrackingModule::RemoveLiveLinkSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 113 · function

```
void FOpenXRHandTrackingModule::RemoveLiveLinkSource()
```

AST · строки 113–122

```
115 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
116 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
118   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
119   Вызывает LiveLinkClient->RemoveSource(GetLiveLinkSource())
121 Записывает в bLiveLinkSourceRegistered значение false
```

<a id="sym-719870"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 129 · prototype

```
IMPLEMENT_MODULE(FOpenXRHandTrackingModule,OpenXRHandTracking)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-719871"></a>

## FOpenXRHandTracking::FOpenXRHandTracking

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 136 · function

```
FOpenXRHandTracking::FOpenXRHandTracking(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 136–152

```
137 Инициализирует — : MessageHandler(InMessageHandler) , DeviceIndex(0)
141 Вызывает IModularFeatures::Get().RegisterModularFeature(IMotionController::GetModularFeatureName(), static_cast<IMotionController*>(this))
142 Вызывает IModularFeatures::Get().RegisterModularFeature(IHandTracker::GetModularFeatureName(), static_cast<IHandTracker*>(this))
143 Вызывает IModularFeatures::Get().RegisterModularFeature(IOpenXRExtensionPlugin::GetModularFeatureName(), static_cast<IOpenXRExtensionPlugin*>(this))
144 Вызывает AddKeys()
148 Если (!IOpenXRHMDModule::Get().IsAvailable())
150   Вызывает UE_LOGF(LogOpenXRHandTracking, Error, "Error - OpenXRHMDPlugin isn't available")
```

<a id="sym-719872"></a>

## FOpenXRHandTracking::~FOpenXRHandTracking

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 154 · function

```
FOpenXRHandTracking::~FOpenXRHandTracking()
```

AST · строки 154–160

```
157 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMotionController::GetModularFeatureName(), static_cast<IMotionController*>(this))
158 Вызывает IModularFeatures::Get().UnregisterModularFeature(IHandTracker::GetModularFeatureName(), static_cast<IHandTracker*>(this))
159 Вызывает IModularFeatures::Get().UnregisterModularFeature(IOpenXRExtensionPlugin::GetModularFeatureName(), static_cast<IOpenXRExtensionPlugin*>(this))
```

<a id="sym-719873"></a>

## FOpenXRHandTracking::GetRequiredExtensions

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 162 · function

```
bool FOpenXRHandTracking::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 162–179

```
164 Объявляет — TArray<XrApiLayerProperties> Properties;
165 Вызывает EnumerateOpenXRApiLayers(Properties)
168 Перебор — for (const XrApiLayerProperties& Layer : Properties)
170   Если (FCStringAnsi::Strstr(Layer.layerName, "XR_APILAYER_VIVE_hand_tracking") && Layer.layerVersion <= 1)
173     Возвращает false
177 Вызывает OutExtensions.Add(XR_EXT_HAND_TRACKING_EXTENSION_NAME)
178 Возвращает true
```

<a id="sym-719874"></a>

## FOpenXRHandTracking::OnGetSystem

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 181 · function

```
const void * FOpenXRHandTracking::OnGetSystem(XrInstance InInstance,const void * InNext)
```

AST · строки 181–189

```
184 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrCreateHandTrackerEXT", (PFN_xrVoidFunction*)&xrCreateHandTrackerEXT))
185 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrDestroyHandTrackerEXT", (PFN_xrVoidFunction*)&xrDestroyHandTrackerEXT))
186 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrLocateHandJointsEXT", (PFN_xrVoidFunction*)&xrLocateHandJointsEXT))
188 Возвращает InNext
```

<a id="sym-719875"></a>

## FOpenXRHandTracking::OnCreateSession

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 191 · function

```
const void * FOpenXRHandTracking::OnCreateSession(XrInstance InInstance,XrSystemId InSystem,const void * InNext)
```

AST · строки 191–205

```
194 Вызывает BuildMotionSourceToKeypointMap()
196 Объявляет — XrSystemHandTrackingPropertiesEXT HandTrackingSystemProperties{ XR_TYPE_SYSTEM_HAND_TRACKING_PROPERTIES_EXT };
198 Объявляет — XrSystemProperties systemProperties{ XR_TYPE_SYSTEM_PROPERTIES, &HandTrackingSystemProperties };
200 Вызывает XR_ENSURE(xrGetSystemProperties(InInstance, InSystem, &systemProperties))
202 Записывает в bHandTrackingAvailable значение HandTrackingSystemProperties.supportsHandTracking == XR_TRUE
204 Возвращает InNext
```

<a id="sym-719876"></a>

## FOpenXRHandTracking::OnBeginSession

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 207 · function

```
const void * FOpenXRHandTracking::OnBeginSession(XrSession InSession,const void * InNext)
```

AST · строки 207–227

```
209 Если (bHandTrackingAvailable)
211   Объявляет — static FName SystemName(TEXT("OpenXR"));
212   Если (GEngine->XRSystem.IsValid() && (GEngine->XRSystem->GetSystemName() == SystemName))
214     Записывает в XRTrackingSystem значение GEngine->XRSystem.Get()
218   Объявляет — FHandState& LeftHandState = GetLeftHandState();
219   Вызывает CreateHandTracker(InSession, XR_HAND_LEFT_EXT, LeftHandState)
222   Объявляет — FHandState& RightHandState = GetRightHandState();
223   Вызывает CreateHandTracker(InSession, XR_HAND_RIGHT_EXT, RightHandState)
226 Возвращает InNext
```

<a id="sym-719877"></a>

## FOpenXRHandTracking::UpdateDeviceLocations

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 229 · function

```
void FOpenXRHandTracking::UpdateDeviceLocations(XrSession InSession,XrTime DisplayTime,XrSpace TrackingSpace)
```

AST · строки 229–264

```
231 Если (!bHandTrackingAvailable)
233   Завершает вызов без значения
236 Объявляет — XrHandJointsLocateInfoEXT LocateInfo{ XR_TYPE_HAND_JOINTS_LOCATE_INFO_EXT };
237 Записывает в LocateInfo.baseSpace значение TrackingSpace
238 Записывает в LocateInfo.time значение DisplayTime
240 Объявляет — const float WorldToMetersScale = XRTrackingSystem->GetWorldToMetersScale();
242 Цикл — for (int i = 0; i < 2; ++i)
244   Объявляет — FHandState& HandState = HandStates[i];
246   Вызывает XR_ENSURE(xrLocateHandJointsEXT(HandState.HandTracker, &LocateInfo, &HandState.Locations))
248   Записывает в HandState.bTracked значение HandState.Locations.isActive == XR_TRUE
249   Обновляет HandState.HasReceivedJointPoses операцией |= с HandState.bTracked
250   Если (HandState.bTracked)
252     Операция — static_assert(XR_HAND_JOINT_PALM_EXT == 0 && XR_HAND_JOINT_LITTLE_TIP_EXT == XR_HAND_JOINT_COUNT_EXT - 1, "XrHandJointEXT enum is not as assumed for the following loop!");
253     Цикл — for (int j = 0; j < XR_HAND_JOINT_COUNT_EXT; ++j)
255       Объявляет — const XrHandJointLocationEXT& JoinLocation = HandState.JointLocations[j];
256       Объявляет — const XrPosef& Pose = JoinLocation.pose;
257       Объявляет — const FTransform Transform = ToFTransform(Pose, WorldToMetersScale);
258       Записывает в HandState.KeypointTransforms[j] значение Transform
259       Записывает в HandState.Radii[j] значение JoinLocation.radius * WorldToMetersScale
```

<a id="sym-719878"></a>

## FOpenXRHandTracking::FHandState::FHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 266 · function

```
FOpenXRHandTracking::FHandState::FHandState()
```

Границы Ctags · строки 266–274

```
268 Записывает в Velocities.jointCount значение XR_HAND_JOINT_COUNT_EXT
269 Записывает в Velocities.jointVelocities значение JointVelocities
271 Записывает в Locations.next значение &Velocities
272 Записывает в Locations.jointCount значение XR_HAND_JOINT_COUNT_EXT
273 Записывает в Locations.jointLocations значение JointLocations
```

<a id="sym-719879"></a>

## FOpenXRHandTracking::FHandState::GetTransform

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 276 · function

```
bool FOpenXRHandTracking::FHandState::GetTransform(EHandKeypoint Keypoint,FTransform & OutTransform) const
```

Границы Ctags · строки 276–282

```
278 Вызывает check((int32)Keypoint < EHandKeypointCount)
279 Записывает в OutTransform значение KeypointTransforms[(uint32)Keypoint]
281 Возвращает HasReceivedJointPoses
```

<a id="sym-719880"></a>

## FOpenXRHandTracking::FHandState::GetTransform

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 284 · function

```
const FTransform & FOpenXRHandTracking::FHandState::GetTransform(EHandKeypoint Keypoint) const
```

Границы Ctags · строки 284–288

```
286 Вызывает check((int32)Keypoint < EHandKeypointCount)
287 Возвращает KeypointTransforms[(uint32)Keypoint]
```

<a id="sym-719881"></a>

## FOpenXRHandTracking::BuildMotionSourceToKeypointMap

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 290 · function

```
void FOpenXRHandTracking::BuildMotionSourceToKeypointMap()
```

AST · строки 290–333

```
292 Если (!MotionSourceToKeypointMap.IsEmpty())
294   Завершает вызов без значения
297 Объявляет — bool bUseMoreSpecificMotionSourceNames = false;
298 Объявляет — UOpenXRHandTrackingSettings* Settings = GetMutableDefault<UOpenXRHandTrackingSettings>();
299 Вызывает ensure(Settings)
300 Если (Settings)
302   Записывает в bUseMoreSpecificMotionSourceNames значение Settings->bUseMoreSpecificMotionSourceNames
303   Записывает в bSupportLegacyControllerMotionSources значение Settings->bSupportLegacyControllerMotionSources
311 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/HeadMountedDisplay.EHandKeypoint"), EFindObjectFlags::ExactClass);
312 Вызывает check(EnumPtr != nullptr)
314 Вызывает check(IsInGameThread())
315 Объявляет — const FString Left(bUseMoreSpecificMotionSourceNames ? TEXT("HandTrackingLeft") : TEXT("Left"));
316 Объявляет — const FString Right(bUseMoreSpecificMotionSourceNames ? TEXT("HandTrackingRight") : TEXT("Right"));
317 Цикл — for (int64 E = 0; E < EHandKeypointCount; ++E)
319   Объявляет — const EHandKeypoint EnumValue = static_cast<EHandKeypoint>(E);
320   Объявляет — const FString EnumName = EnumPtr->GetNameStringByValue(E);
322   Объявляет — const FName LeftName(Left + EnumName);
323   Объявляет — const FName RightName(Right + EnumName);
324   Вызывает MotionSourceToKeypointMap.Add(LeftName, MotionSourceInfo(EnumValue, true))
325   Вызывает MotionSourceToKeypointMap.Add(RightName, MotionSourceInfo(EnumValue, false))
328 Если (bSupportLegacyControllerMotionSources)
330   Вызывает MotionSourceToKeypointMap.Add(FName("Left"), MotionSourceInfo(EHandKeypoint::Palm, true))
331   Вызывает MotionSourceToKeypointMap.Add(FName("Right"), MotionSourceInfo(EHandKeypoint::Palm, false))
```

<a id="sym-719882"></a>

## FOpenXRHandTracking::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 335 · function

```
bool FOpenXRHandTracking::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

AST · строки 335–371

```
337 Если (!bHandTrackingAvailable)
339   Возвращает false
343 Если (!IsInGameThread())
345   Возвращает false
348 Объявляет — bool bTracked = false;
349 Если (ControllerIndex == DeviceIndex)
351   Объявляет — FTransform ControllerTransform = FTransform::Identity;
353   Объявляет — const MotionSourceInfo* KeyPointInfoPtr = MotionSourceToKeypointMap.Find(MotionSource);
354   Если (KeyPointInfoPtr)
356     Объявляет — const EHandKeypoint KeyPoint = KeyPointInfoPtr->Key;
357     Объявляет — const bool bIsLeft = KeyPointInfoPtr->Value;
358     Объявляет — const FHandState& HandState = bIsLeft ? GetLeftHandState() : GetRightHandState();
359     Если (HandState.HasReceivedJointPoses)
361       Записывает в ControllerTransform значение HandState.GetTransform(KeyPoint)
362       Записывает в bTracked значение HandState.bTracked
366   Записывает в OutPosition значение ControllerTransform.GetLocation()
367   Записывает в OutOrientation значение ControllerTransform.GetRotation().Rotator()
370 Возвращает bTracked
```

<a id="sym-719883"></a>

## FOpenXRHandTracking::GetControllerTrackingStatus

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 373 · function

```
ETrackingStatus FOpenXRHandTracking::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

AST · строки 373–389

```
375 Если (!bHandTrackingAvailable)
377   Возвращает ETrackingStatus::NotTracked
380 Объявляет — const MotionSourceInfo* KeyPointInfoPtr = MotionSourceToKeypointMap.Find(MotionSource);
381 Если (KeyPointInfoPtr)
383   Объявляет — const bool bIsLeft = KeyPointInfoPtr->Value;
384   Объявляет — const FOpenXRHandTracking::FHandState& HandState = bIsLeft ? GetLeftHandState() : GetRightHandState();
385   Возвращает HandState.bTracked ? ETrackingStatus::Tracked : ETrackingStatus::NotTracked
388 Возвращает ETrackingStatus::NotTracked
```

<a id="sym-719884"></a>

## FOpenXRHandTracking::GetMotionControllerDeviceTypeName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 391 · function

```
FName FOpenXRHandTracking::GetMotionControllerDeviceTypeName() const
```

AST · строки 391–395

```
393 Объявляет — const static FName DefaultName(TEXT("OpenXRHandTracking"));
394 Возвращает DefaultName
```

<a id="sym-719885"></a>

## FOpenXRHandTracking::EnumerateSources

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 397 · function

```
void FOpenXRHandTracking::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

AST · строки 397–431

```
399 Вызывает check(IsInGameThread())
401 Объявляет — bool bUseMoreSpecificMotionSourceNames = false;
402 Объявляет — UOpenXRHandTrackingSettings* Settings = GetMutableDefault<UOpenXRHandTrackingSettings>();
403 Вызывает ensure(Settings)
404 Если (Settings)
406   Записывает в bUseMoreSpecificMotionSourceNames значение Settings->bUseMoreSpecificMotionSourceNames
409 Вызывает SourcesOut.Reserve(SourcesOut.Num() + (EHandKeypointCount * 2))
411 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/HeadMountedDisplay.EHandKeypoint"), EFindObjectFlags::ExactClass);
412 Вызывает check(EnumPtr != nullptr)
413 Объявляет — const FString Left(bUseMoreSpecificMotionSourceNames ? TEXT("HandTrackingLeft") : TEXT("Left"));
414 Объявляет — const FString Right(bUseMoreSpecificMotionSourceNames ? TEXT("HandTrackingRight") : TEXT("Right"));
415 Цикл — for (int32 Keypoint = 0; Keypoint < EHandKeypointCount; Keypoint++)
417   Объявляет — static int32 EnumNameLength = FString(TEXT("EHandKeypoint::")).Len();
419   Объявляет — const FString EnumString = EnumPtr->GetNameByValue(Keypoint).ToString();
420   Объявляет — const TCHAR* EnumChars = *EnumString;
421   Объявляет — const TCHAR* EnumValue = EnumChars + EnumNameLength;
422   Объявляет — FString StringLeft(Left);
423   Вызывает StringLeft.AppendChars(EnumValue, EnumString.Len() - EnumNameLength)
424   Объявляет — FString StringRight(Right);
425   Вызывает StringRight.AppendChars(EnumValue, EnumString.Len() - EnumNameLength)
426   Объявляет — FName SourceL(*(StringLeft));
427   Объявляет — FName SourceR(*(StringRight));
428   Вызывает SourcesOut.Add(SourceL)
429   Вызывает SourcesOut.Add(SourceR)
```

<a id="sym-719886"></a>

## FOpenXRHandTracking::Tick

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 433 · function

```
void FOpenXRHandTracking::Tick(float DeltaTime)
```

Передаёт управление UpdateLiveLink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает UpdateLiveLink()
```

<a id="sym-719887"></a>

## FOpenXRHandTracking::SendControllerEvents

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 438 · function

```
void FOpenXRHandTracking::SendControllerEvents()
```

AST · строки 438–440

```
439 Пустое тело функции.
```

<a id="sym-719888"></a>

## FOpenXRHandTracking::SetMessageHandler

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 442 · function

```
void FOpenXRHandTracking::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–445

```
444 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-719889"></a>

## FOpenXRHandTracking::Exec

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 447 · function

```
bool FOpenXRHandTracking::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 447–450

```
449 Возвращает false
```

<a id="sym-719890"></a>

## FOpenXRHandTracking::IsGamepadAttached

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 452 · function

```
bool FOpenXRHandTracking::IsGamepadAttached() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 452–455

```
454 Возвращает false
```

<a id="sym-719891"></a>

## FOpenXRHandTracking::GetLeftHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 457 · function

```
FOpenXRHandTracking::FHandState & FOpenXRHandTracking::GetLeftHandState()
```

Возвращает результат индексирования HandStates значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа HandStates.

Границы Ctags · строки 457–460

```
459 Возвращает HandStates[0]
```

<a id="sym-719892"></a>

## FOpenXRHandTracking::GetRightHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 462 · function

```
FOpenXRHandTracking::FHandState & FOpenXRHandTracking::GetRightHandState()
```

Возвращает результат индексирования HandStates значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа HandStates.

Границы Ctags · строки 462–465

```
464 Возвращает HandStates[1]
```

<a id="sym-719893"></a>

## FOpenXRHandTracking::GetLeftHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 467 · function

```
const FOpenXRHandTracking::FHandState & FOpenXRHandTracking::GetLeftHandState() const
```

Возвращает результат индексирования HandStates значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа HandStates.

Границы Ctags · строки 467–470

```
469 Возвращает HandStates[0]
```

<a id="sym-719894"></a>

## FOpenXRHandTracking::GetRightHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 472 · function

```
const FOpenXRHandTracking::FHandState & FOpenXRHandTracking::GetRightHandState() const
```

Возвращает результат индексирования HandStates значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа HandStates.

Границы Ctags · строки 472–475

```
474 Возвращает HandStates[1]
```

<a id="sym-719895"></a>

## FOpenXRHandTracking::IsHandTrackingSupportedByDevice

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 477 · function

```
bool FOpenXRHandTracking::IsHandTrackingSupportedByDevice() const
```

AST · строки 477–480

```
479 Возвращает bHandTrackingAvailable
```

<a id="sym-719896"></a>

## FOpenXRHandTracking::GetHandTrackerDeviceTypeName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 482 · function

```
FName FOpenXRHandTracking::GetHandTrackerDeviceTypeName() const
```

Возвращает результат GetMotionControllerDeviceTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает GetMotionControllerDeviceTypeName()
```

<a id="sym-719897"></a>

## FOpenXRHandTracking::IsHandTrackingStateValid

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 487 · function

```
bool FOpenXRHandTracking::IsHandTrackingStateValid() const
```

AST · строки 487–490

```
489 Возвращает bHandTrackingAvailable
```

<a id="sym-719898"></a>

## FOpenXRHandTracking::GetKeypointState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 492 · function

```
bool FOpenXRHandTracking::GetKeypointState(EControllerHand Hand,EHandKeypoint Keypoint,FTransform & OutTransform,float & OutRadius) const
```

AST · строки 492–522

```
494 Если (!bHandTrackingAvailable)
496   Возвращает false
499 Объявляет — bool gotTransform = false;
511 Объявляет — const FOpenXRHandTracking::FHandState& HandState = (Hand == EControllerHand::Left) ? GetLeftHandState() : GetRightHandState();
512 Записывает в gotTransform значение HandState.GetTransform(Keypoint, OutTransform)
513 Записывает в OutRadius значение HandState.Radii[(uint32)Keypoint]
515 Если (gotTransform)
518   Объявляет — const FTransform& TrackingToWoldTransform = XRTrackingSystem->GetTrackingToWorldTransform();
519   Обновляет OutTransform операцией *= с TrackingToWoldTransform
521 Возвращает gotTransform
```

<a id="sym-719899"></a>

## FOpenXRHandTracking::GetAllKeypointStates

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 524 · function

```
bool FOpenXRHandTracking::GetAllKeypointStates(EControllerHand Hand,TArray<FVector> & OutPositions,TArray<FQuat> & OutRotations,TArray<float> & OutRadii,bool & OutIsTracked) const
```

AST · строки 524–563

```
526 Если (!bHandTrackingAvailable)
528   Возвращает false
531 Если (Hand != EControllerHand::Left && Hand != EControllerHand::Right)
533   Возвращает false
536 Объявляет — const FOpenXRHandTracking::FHandState& HandState = (Hand == EControllerHand::Left) ? GetLeftHandState() : GetRightHandState();
538 Если (!HandState.HasReceivedJointPoses)
540   Возвращает false
543 Записывает в OutIsTracked значение HandState.bTracked
546 Вызывает OutPositions.Empty(EHandKeypointCount)
547 Вызывает OutRotations.Empty(EHandKeypointCount)
548 Объявляет — const FTransform& TrackingToWoldTransform = XRTrackingSystem->GetTrackingToWorldTransform();
549 Цикл — for (int i = 0; i < EHandKeypointCount; ++i)
551   Объявляет — FTransform KeypointWorldTransform = HandState.KeypointTransforms[i] * TrackingToWoldTransform;
552   Вызывает OutPositions.Add(KeypointWorldTransform.GetLocation())
553   Вызывает OutRotations.Add(KeypointWorldTransform.GetRotation())
556 Вызывает OutRadii.Empty(EHandKeypointCount)
557 Цикл — for (int i = 0; i < EHandKeypointCount; ++i)
559   Вызывает OutRadii.Add(HandState.Radii[i])
562 Возвращает true
```

<a id="sym-719900"></a>

## FOpenXRHandTracking::AddKeys

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 565 · function

```
void FOpenXRHandTracking::AddKeys()
```

AST · строки 565–567

```
566 Пустое тело функции.
```

<a id="sym-719901"></a>

## FOpenXRHandTracking::CreateHandTracker

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.cpp, строка 569 · function

```
void FOpenXRHandTracking::CreateHandTracker(XrSession InSession,XrHandEXT HandEXT,FHandState & HandState)
```

AST · строки 569–586

```
571 Объявляет — XrHandTrackerCreateInfoEXT CreateInfo{ XR_TYPE_HAND_TRACKER_CREATE_INFO_EXT };
572 Записывает в CreateInfo.hand значение HandEXT
573 Записывает в CreateInfo.handJointSet значение XR_HAND_JOINT_SET_DEFAULT_EXT
575 Если (XRTrackingSystem && XRTrackingSystem->GetIOpenXRHMD())
577   Объявляет — TArray<IOpenXRExtensionPlugin*> ExtensionPlugins;
578   Записывает в ExtensionPlugins значение XRTrackingSystem->GetIOpenXRHMD()->GetExtensionPlugins()
579   Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtensionPlugins)
581     Записывает в CreateInfo.next значение Plugin->OnCreateHandTracker(CreateInfo.next)
585 Вызывает XR_ENSURE(xrCreateHandTrackerEXT(InSession, &CreateInfo, &HandState.HandTracker))
```

<a id="sym-719902"></a>

## FOpenXRHandTracking::FHandState::FHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 29 · prototype

```
FOpenXRHandTracking::FHandState::FHandState()
```

[Разбор связанной реализации](symbols-0720.md#sym-719878)

<a id="sym-719903"></a>

## FOpenXRHandTracking::FHandState::GetTransform

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 43 · prototype

```
bool FOpenXRHandTracking::FHandState::GetTransform(EHandKeypoint KeyPoint,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719879)

<a id="sym-719904"></a>

## FOpenXRHandTracking::FHandState::GetTransform

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 44 · prototype

```
const FTransform & FOpenXRHandTracking::FHandState::GetTransform(EHandKeypoint KeyPoint) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719880)

<a id="sym-719905"></a>

## FOpenXRHandTracking::FOpenXRHandTracking

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 48 · prototype

```
FOpenXRHandTracking::FOpenXRHandTracking(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0720.md#sym-719871)

<a id="sym-719906"></a>

## FOpenXRHandTracking::~FOpenXRHandTracking

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 49 · prototype

```
FOpenXRHandTracking::~FOpenXRHandTracking()
```

[Разбор связанной реализации](symbols-0720.md#sym-719872)

<a id="sym-719907"></a>

## FOpenXRHandTracking::GetDisplayName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 52 · function

```
FString FOpenXRHandTracking::GetDisplayName()
```

AST · строки 52–55

```
54 Возвращает FString(TEXT("OpenXRHandTracking"))
```

<a id="sym-719908"></a>

## FOpenXRHandTracking::GetRequiredExtensions

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 56 · prototype

```
bool FOpenXRHandTracking::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0720.md#sym-719873)

<a id="sym-719909"></a>

## FOpenXRHandTracking::OnGetSystem

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 57 · prototype

```
const void * FOpenXRHandTracking::OnGetSystem(XrInstance InInstance,const void * InNext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719874)

<a id="sym-719910"></a>

## FOpenXRHandTracking::OnCreateSession

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 58 · prototype

```
const void * FOpenXRHandTracking::OnCreateSession(XrInstance InInstance,XrSystemId InSystem,const void * InNext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719875)

<a id="sym-719911"></a>

## FOpenXRHandTracking::OnBeginSession

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 59 · prototype

```
const void * FOpenXRHandTracking::OnBeginSession(XrSession InSession,const void * InNext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719876)

<a id="sym-719912"></a>

## FOpenXRHandTracking::UpdateDeviceLocations

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 60 · prototype

```
void FOpenXRHandTracking::UpdateDeviceLocations(XrSession InSession,XrTime DisplayTime,XrSpace TrackingSpace)
```

[Разбор связанной реализации](symbols-0720.md#sym-719877)

<a id="sym-719913"></a>

## FOpenXRHandTracking::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 63 · prototype

```
bool FOpenXRHandTracking::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719882)

Комментарий исходника

```
IMotionController interface
```

<a id="sym-719914"></a>

## FOpenXRHandTracking::GetControllerTrackingStatus

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 64 · prototype

```
ETrackingStatus FOpenXRHandTracking::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719883)

<a id="sym-719915"></a>

## FOpenXRHandTracking::GetMotionControllerDeviceTypeName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 65 · prototype

```
FName FOpenXRHandTracking::GetMotionControllerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719884)

<a id="sym-719916"></a>

## FOpenXRHandTracking::EnumerateSources

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 66 · prototype

```
void FOpenXRHandTracking::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719885)

<a id="sym-719917"></a>

## FOpenXRHandTracking::ReceiveClient

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 69 · prototype

```
void FOpenXRHandTracking::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0720.md#sym-719948)

Комментарий исходника

```
ILiveLinkSource interface
```

<a id="sym-719918"></a>

## FOpenXRHandTracking::IsSourceStillValid

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 70 · prototype

```
bool FOpenXRHandTracking::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719949)

<a id="sym-719919"></a>

## FOpenXRHandTracking::RequestSourceShutdown

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 71 · prototype

```
bool FOpenXRHandTracking::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0720.md#sym-719950)

<a id="sym-719920"></a>

## FOpenXRHandTracking::GetSourceMachineName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 72 · prototype

```
FText FOpenXRHandTracking::GetSourceMachineName() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719951)

<a id="sym-719921"></a>

## FOpenXRHandTracking::GetSourceStatus

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 73 · prototype

```
FText FOpenXRHandTracking::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719952)

<a id="sym-719922"></a>

## FOpenXRHandTracking::GetSourceType

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 74 · prototype

```
FText FOpenXRHandTracking::GetSourceType() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719953)

<a id="sym-719923"></a>

## FOpenXRHandTracking::Tick

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 78 · prototype

```
void FOpenXRHandTracking::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0720.md#sym-719886)

Комментарий исходника

```
IInputDevice interface
```

<a id="sym-719924"></a>

## FOpenXRHandTracking::SendControllerEvents

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 79 · prototype

```
void FOpenXRHandTracking::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0720.md#sym-719887)

<a id="sym-719925"></a>

## FOpenXRHandTracking::SetMessageHandler

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 80 · prototype

```
void FOpenXRHandTracking::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0720.md#sym-719888)

<a id="sym-719926"></a>

## FOpenXRHandTracking::Exec

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 81 · prototype

```
bool FOpenXRHandTracking::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0720.md#sym-719889)

<a id="sym-719927"></a>

## FOpenXRHandTracking::SetChannelValue

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 82 · function

```
void FOpenXRHandTracking::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

Границы Ctags · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-719928"></a>

## FOpenXRHandTracking::SetChannelValues

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 83 · function

```
void FOpenXRHandTracking::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

Границы Ctags · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-719929"></a>

## FOpenXRHandTracking::SupportsForceFeedback

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 84 · function

```
bool FOpenXRHandTracking::SupportsForceFeedback(int32 ControllerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-719930"></a>

## FOpenXRHandTracking::IsGamepadAttached

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 85 · prototype

```
bool FOpenXRHandTracking::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719890)

<a id="sym-719931"></a>

## FOpenXRHandTracking::GetHandTrackerDeviceTypeName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 88 · prototype

```
FName FOpenXRHandTracking::GetHandTrackerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719896)

Комментарий исходника

```
IHandTracker
```

<a id="sym-719932"></a>

## FOpenXRHandTracking::IsHandTrackingStateValid

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 89 · prototype

```
bool FOpenXRHandTracking::IsHandTrackingStateValid() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719897)

<a id="sym-719933"></a>

## FOpenXRHandTracking::GetKeypointState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 90 · prototype

```
bool FOpenXRHandTracking::GetKeypointState(EControllerHand Hand,EHandKeypoint Keypoint,FTransform & OutTransform,float & OutRadius) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719898)

<a id="sym-719934"></a>

## FOpenXRHandTracking::GetAllKeypointStates

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 91 · prototype

```
bool FOpenXRHandTracking::GetAllKeypointStates(EControllerHand Hand,TArray<FVector> & OutPositions,TArray<FQuat> & OutRotations,TArray<float> & OutRadii,bool & OutIsTracked) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719899)

<a id="sym-719935"></a>

## FOpenXRHandTracking::GetLeftHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 94 · prototype

```
FHandState & FOpenXRHandTracking::GetLeftHandState()
```

[Разбор связанной реализации](symbols-0720.md#sym-719891)

<a id="sym-719936"></a>

## FOpenXRHandTracking::GetRightHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 95 · prototype

```
FHandState & FOpenXRHandTracking::GetRightHandState()
```

[Разбор связанной реализации](symbols-0720.md#sym-719892)

<a id="sym-719937"></a>

## FOpenXRHandTracking::GetLeftHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 97 · prototype

```
const FHandState & FOpenXRHandTracking::GetLeftHandState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-719938"></a>

## FOpenXRHandTracking::GetRightHandState

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 98 · prototype

```
const FHandState & FOpenXRHandTracking::GetRightHandState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-719939"></a>

## FOpenXRHandTracking::IsHandTrackingSupportedByDevice

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 99 · prototype

```
bool FOpenXRHandTracking::IsHandTrackingSupportedByDevice() const
```

[Разбор связанной реализации](symbols-0720.md#sym-719895)

<a id="sym-719940"></a>

## FOpenXRHandTracking::ParseEOpenXRHandKeypointEnumName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 102 · function

```
FName FOpenXRHandTracking::ParseEOpenXRHandKeypointEnumName(FName EnumName)
```

AST · строки 102–107

```
104 Объявляет — static int32 EnumNameLength = FString(TEXT("EHandKeypoint::")).Len();
105 Объявляет — FString EnumString = EnumName.ToString();
106 Возвращает FName(*EnumString.Right(EnumString.Len() - EnumNameLength))
```

<a id="sym-719941"></a>

## FOpenXRHandTracking::AddKeys

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 110 · prototype

```
void FOpenXRHandTracking::AddKeys()
```

[Разбор связанной реализации](symbols-0720.md#sym-719900)

<a id="sym-719942"></a>

## FOpenXRHandTracking::BuildMotionSourceToKeypointMap

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 111 · prototype

```
void FOpenXRHandTracking::BuildMotionSourceToKeypointMap()
```

[Разбор связанной реализации](symbols-0720.md#sym-719881)

<a id="sym-719943"></a>

## FOpenXRHandTracking::SetupLiveLinkData

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 113 · prototype

```
void FOpenXRHandTracking::SetupLiveLinkData()
```

[Разбор связанной реализации](symbols-0720.md#sym-719954)

<a id="sym-719944"></a>

## FOpenXRHandTracking::UpdateLiveLink

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 114 · prototype

```
void FOpenXRHandTracking::UpdateLiveLink()
```

[Разбор связанной реализации](symbols-0720.md#sym-719956)

<a id="sym-719945"></a>

## FOpenXRHandTracking::UpdateLiveLinkTransforms

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 115 · prototype

```
void FOpenXRHandTracking::UpdateLiveLinkTransforms(TArray<FTransform> & OutTransforms,const FOpenXRHandTracking::FHandState & HandState)
```

[Разбор связанной реализации](symbols-0720.md#sym-719955)

<a id="sym-719946"></a>

## FOpenXRHandTracking::CreateHandTracker

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 116 · prototype

```
void FOpenXRHandTracking::CreateHandTracker(XrSession InSession,XrHandEXT HandEXT,FHandState & HandState)
```

[Разбор связанной реализации](symbols-0720.md#sym-719901)

<a id="sym-719947"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTracking.h, строка 156 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOpenXRHandTracking,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-719948"></a>

## FOpenXRHandTracking::ReceiveClient

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 10 · function

```
void FOpenXRHandTracking::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 10–22

```
12 Записывает в LiveLinkClient значение InClient
13 Записывает в LiveLinkSourceGuid значение InSourceGuid
14 Записывает в bNewLiveLinkClient значение true
16 Записывает в LiveLinkLeftHandTrackingSubjectKey.Source значение InSourceGuid
17 Записывает в LiveLinkLeftHandTrackingSubjectKey.SubjectName значение LiveLinkLeftHandTrackingSubjectName
18 Записывает в LiveLinkRightHandTrackingSubjectKey.Source значение InSourceGuid
19 Записывает в LiveLinkRightHandTrackingSubjectKey.SubjectName значение LiveLinkRightHandTrackingSubjectName
21 Вызывает UpdateLiveLink()
```

<a id="sym-719949"></a>

## FOpenXRHandTracking::IsSourceStillValid

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 24 · function

```
bool FOpenXRHandTracking::IsSourceStillValid() const
```

Результат определяет оператор != для левого операнда LiveLinkClient и правого операнда nullptr.

AST · строки 24–27

```
26 Возвращает LiveLinkClient != nullptr
```

<a id="sym-719950"></a>

## FOpenXRHandTracking::RequestSourceShutdown

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 29 · function

```
bool FOpenXRHandTracking::RequestSourceShutdown()
```

AST · строки 29–34

```
31 Записывает в LiveLinkClient значение nullptr
32 Вызывает LiveLinkSourceGuid.Invalidate()
33 Возвращает true
```

<a id="sym-719951"></a>

## FOpenXRHandTracking::GetSourceMachineName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 36 · function

```
FText FOpenXRHandTracking::GetSourceMachineName() const
```

AST · строки 36–39

```
38 Возвращает FText().FromString(FPlatformProcess::ComputerName())
```

<a id="sym-719952"></a>

## FOpenXRHandTracking::GetSourceStatus

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 41 · function

```
FText FOpenXRHandTracking::GetSourceStatus() const
```

Возвращает результат LOCTEXT с аргументами "OpenXRHandTrackingLiveLinkStatus", "Active". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("OpenXRHandTrackingLiveLinkStatus", "Active")
```

<a id="sym-719953"></a>

## FOpenXRHandTracking::GetSourceType

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 46 · function

```
FText FOpenXRHandTracking::GetSourceType() const
```

Возвращает результат LOCTEXT с аргументами "OpenXRHandTrackingLiveLinkSourceType", "OpenXR Hand Tracking". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("OpenXRHandTrackingLiveLinkSourceType", "OpenXR Hand Tracking")
```

<a id="sym-719954"></a>

## FOpenXRHandTracking::SetupLiveLinkData

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 51 · function

```
void FOpenXRHandTracking::SetupLiveLinkData()
```

AST · строки 51–108

```
53 Вызывает check(IsInGameThread())
55 Вызывает LiveLinkSkeletonStaticData.InitializeWith(FLiveLinkSkeletonStaticData::StaticStruct(), nullptr)
56 Объявляет — FLiveLinkSkeletonStaticData* SkeletonDataPtr = LiveLinkSkeletonStaticData.Cast<FLiveLinkSkeletonStaticData>();
57 Вызывает check(SkeletonDataPtr)
59 Объявляет — TArray<FName>& BoneNames = SkeletonDataPtr->BoneNames;
60 Вызывает BoneNames.Reserve(EHandKeypointCount)
62 Вызывает BoneParents.Reserve(EHandKeypointCount)
63 Вызывает BoneKeypoints.Reserve(EHandKeypointCount)
65 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/HeadMountedDisplay.EHandKeypoint"), EFindObjectFlags::ExactClass);
66 Вызывает check(EnumPtr != nullptr)
68 Цикл — for (int32 Keypoint = 0; Keypoint < EHandKeypointCount; Keypoint++)
70   Вызывает BoneKeypoints.Add((EHandKeypoint)Keypoint)
71   Вызывает BoneNames.Add(FOpenXRHandTracking::ParseEOpenXRHandKeypointEnumName(EnumPtr->GetNameByValue(Keypoint)))
75 Вызывает BoneParents.Add(1)
76 Вызывает BoneParents.Add(-1)
78 Вызывает BoneParents.Add(1)
79 Вызывает BoneParents.Add(2)
80 Вызывает BoneParents.Add(3)
81 Вызывает BoneParents.Add(4)
83 Вызывает BoneParents.Add(1)
84 Вызывает BoneParents.Add(6)
85 Вызывает BoneParents.Add(7)
86 Вызывает BoneParents.Add(8)
87 Вызывает BoneParents.Add(9)
89 Вызывает BoneParents.Add(1)
90 Вызывает BoneParents.Add(11)
91 Вызывает BoneParents.Add(12)
92 Вызывает BoneParents.Add(13)
93 Вызывает BoneParents.Add(14)
95 Вызывает BoneParents.Add(1)
96 Вызывает BoneParents.Add(16)
97 Вызывает BoneParents.Add(17)
98 Вызывает BoneParents.Add(18)
99 Вызывает BoneParents.Add(19)
101 Вызывает BoneParents.Add(1)
102 Вызывает BoneParents.Add(21)
103 Вызывает BoneParents.Add(22)
104 Вызывает BoneParents.Add(23)
105 Вызывает BoneParents.Add(24)
107 Вызывает SkeletonDataPtr->SetBoneParents(BoneParents)
```

<a id="sym-719955"></a>

## FOpenXRHandTracking::UpdateLiveLinkTransforms

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 110 · function

```
void FOpenXRHandTracking::UpdateLiveLinkTransforms(TArray<FTransform> & OutTransforms,const FOpenXRHandTracking::FHandState & HandState)
```

AST · строки 110–129

```
114 Цикл — for (int32 Index = 0; Index < EHandKeypointCount; ++Index)
116   Объявляет — const FTransform& BoneTransform = HandState.GetTransform(BoneKeypoints[Index]);
117   Объявляет — int32 ParentIndex = BoneParents[Index];
118   Если (ParentIndex < 0)
121     Записывает в OutTransforms[Index] значение BoneTransform
123   Иначе
125     Объявляет — const FTransform& ParentTransform = HandState.GetTransform(BoneKeypoints[ParentIndex]);
126     Записывает в OutTransforms[Index] значение BoneTransform * ParentTransform.Inverse()
```

<a id="sym-719956"></a>

## FOpenXRHandTracking::UpdateLiveLink

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLink.cpp, строка 131 · function

```
void FOpenXRHandTracking::UpdateLiveLink()
```

AST · строки 131–195

```
133 Вызывает check(IsInGameThread())
135 Если (LiveLinkClient)
138   Если (LeftAnimationTransforms.Num() == 0)
140     Вызывает check(EHandKeypointCount > 0)
142     Вызывает SetupLiveLinkData()
144     Вызывает LeftAnimationTransforms.Reserve(EHandKeypointCount)
145     Вызывает RightAnimationTransforms.Reserve(EHandKeypointCount)
147     Цикл — for (uint32 Count = 0; Count < EHandKeypointCount; ++Count)
149       Вызывает LeftAnimationTransforms.Add(FTransform::Identity)
150       Вызывает RightAnimationTransforms.Add(FTransform::Identity)
155   Если (bNewLiveLinkClient)
157     Объявляет — FLiveLinkStaticDataStruct SkeletalDataLeft;
158     Вызывает SkeletalDataLeft.InitializeWith(LiveLinkSkeletonStaticData)
159     Объявляет — FLiveLinkStaticDataStruct SkeletalDataRight;
160     Вызывает SkeletalDataRight.InitializeWith(LiveLinkSkeletonStaticData)
162     Вызывает LiveLinkClient->RemoveSubject_AnyThread(LiveLinkLeftHandTrackingSubjectKey)
163     Вызывает LiveLinkClient->RemoveSubject_AnyThread(LiveLinkRightHandTrackingSubjectKey)
164     Вызывает LiveLinkClient->PushSubjectStaticData_AnyThread(LiveLinkLeftHandTrackingSubjectKey, ULiveLinkAnimationRole::StaticClass(), MoveTemp(SkeletalDataLeft))
165     Вызывает LiveLinkClient->PushSubjectStaticData_AnyThread(LiveLinkRightHandTrackingSubjectKey, ULiveLinkAnimationRole::StaticClass(), MoveTemp(SkeletalDataRight))
166     Записывает в bNewLiveLinkClient значение false
172   Вызывает UpdateLiveLinkTransforms(LeftAnimationTransforms, GetLeftHandState())
173   Вызывает UpdateLiveLinkTransforms(RightAnimationTransforms, GetRightHandState())
177   Объявляет — FLiveLinkFrameDataStruct LiveLinkLeftFrameDataStruct(FLiveLinkAnimationFrameData::StaticStruct());
178   Объявляет — FLiveLinkAnimationFrameData& LiveLinkLeftAnimationFrameData = *LiveLinkLeftFrameDataStruct.Cast<FLiveLinkAnimationFrameData>();
179   Объявляет — FLiveLinkFrameDataStruct LiveLinkRightFrameDataStruct(FLiveLinkAnimationFrameData::StaticStruct());
180   Объявляет — FLiveLinkAnimationFrameData& LiveLinkRightAnimationFrameData = *LiveLinkRightFrameDataStruct.Cast<FLiveLinkAnimationFrameData>();
181   Объявляет — static FName HandednessName (TEXT("Handedness"));
182   Вызывает LiveLinkLeftAnimationFrameData.MetaData.StringMetaData.Add(HandednessName, TEXT("Left"))
183   Вызывает LiveLinkRightAnimationFrameData.MetaData.StringMetaData.Add(HandednessName, TEXT("Right"))
184   Записывает в LiveLinkLeftAnimationFrameData.WorldTime значение LiveLinkRightAnimationFrameData.WorldTime = FPlatformTime::Seconds()
187   Записывает в LiveLinkLeftAnimationFrameData.Transforms значение LeftAnimationTransforms
188   Записывает в LiveLinkRightAnimationFrameData.Transforms значение RightAnimationTransforms
191   Вызывает LiveLinkClient->PushSubjectFrameData_AnyThread(LiveLinkLeftHandTrackingSubjectKey, MoveTemp(LiveLinkLeftFrameDataStruct))
192   Вызывает LiveLinkClient->PushSubjectFrameData_AnyThread(LiveLinkRightHandTrackingSubjectKey, MoveTemp(LiveLinkRightFrameDataStruct))
```

<a id="sym-719957"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::UOpenXRHandTrackingLiveLinkRemapAsset

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.cpp, строка 11 · function

```
UOpenXRHandTrackingLiveLinkRemapAsset::UOpenXRHandTrackingLiveLinkRemapAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-719958"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::PostInitProperties

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.cpp, строка 17 · function

```
void UOpenXRHandTrackingLiveLinkRemapAsset::PostInitProperties()
```

AST · строки 17–33

```
19 Вызывает Super::PostInitProperties()
21 Если (HandTrackingBoneNameMap.Num() == 0)
24   Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/HeadMountedDisplay.EHandKeypoint"), EFindObjectFlags::ExactClass);
25   Вызывает check(EnumPtr != nullptr)
27   Цикл — for (int32 Keypoint = 0; Keypoint < EHandKeypointCount; Keypoint++)
29     Объявляет — FName BoneName = FOpenXRHandTracking::ParseEOpenXRHandKeypointEnumName(EnumPtr->GetNameByValue(Keypoint));
30     Вызывает HandTrackingBoneNameMap.Add(BoneName, BoneName)
```

<a id="sym-719959"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.cpp, строка 36 · function

```
void UOpenXRHandTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

AST · строки 36–97

```
38 Вызывает check(InSkeletonData)
39 Вызывает check(InFrameData)
42 Объявляет — const TArray<FName>& SourceBoneNames = InSkeletonData->GetBoneNames();
44 Объявляет — TArray<FName, TMemStackAllocator<>> TransformedBoneNames;
45 Вызывает TransformedBoneNames.Reserve(SourceBoneNames.Num())
47 Перебор — for (const FName& SrcBoneName : SourceBoneNames)
49   Вызывает TransformedBoneNames.Add(GetRemappedBoneName(SrcBoneName))
52 Цикл — for (int32 i = 0; i < TransformedBoneNames.Num(); ++i)
54   Объявляет — FName BoneName = TransformedBoneNames[i];
56   Объявляет — FTransform BoneTransform = GetRetargetedTransform(InFrameData, i);
58   Объявляет — int32 MeshIndex = OutPose.GetBoneContainer().GetPoseBoneIndexForBoneName(BoneName);
59   Если (MeshIndex != INDEX_NONE)
61     Объявляет — FCompactPoseBoneIndex CPIndex = OutPose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIndex));
62     Если (CPIndex != INDEX_NONE)
64       Объявляет — FQuat OldRot = BoneTransform.GetRotation();
65       Объявляет — FQuat NewRot;
66       Объявляет — FVector4 OldRotVector(OldRot.X, OldRot.Y, OldRot.Z, OldRot.W);
68       Записывает в NewRot.X значение Sign(SwizzleX) * OldRotVector[StaticCast<uint8>(SwizzleX) % 4]
69       Записывает в NewRot.Y значение Sign(SwizzleY) * OldRotVector[StaticCast<uint8>(SwizzleY) % 4]
70       Записывает в NewRot.Z значение Sign(SwizzleZ) * OldRotVector[StaticCast<uint8>(SwizzleZ) % 4]
71       Записывает в NewRot.W значение Sign(SwizzleW) * OldRotVector[StaticCast<uint8>(SwizzleW) % 4]
74       Объявляет — const FString* Handedness = InFrameData->MetaData.StringMetaData.Find(TEXT("Handedness"));
75       Если (Handedness && Handedness->Equals(TEXT("Left")))
77         Записывает в NewRot.X значение -NewRot.X
78         Записывает в NewRot.Y значение -NewRot.Y
81       Вызывает NewRot.Normalize()
83       Если (bRetargetRotationOnly)
86         Записывает в OutPose[CPIndex] значение OutPose.GetRefPose(CPIndex)
88       Иначе
90         Записывает в OutPose[CPIndex] значение BoneTransform
93       Вызывает OutPose[CPIndex].SetRotation(NewRot)
```

<a id="sym-719960"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::GetRemappedBoneName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.cpp, строка 99 · function

```
FName UOpenXRHandTrackingLiveLinkRemapAsset::GetRemappedBoneName(FName BoneName) const
```

AST · строки 99–108

```
102 Объявляет — const FName* OutName = HandTrackingBoneNameMap.Find(BoneName);
103 Если (OutName != nullptr)
105   Возвращает *OutName
107 Возвращает BoneName
```

<a id="sym-719961"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::GetRetargetedTransform

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.cpp, строка 110 · function

```
FTransform UOpenXRHandTrackingLiveLinkRemapAsset::GetRetargetedTransform(const FLiveLinkAnimationFrameData * InFrameData,int TransformIndex) const
```

AST · строки 110–128

```
112 Вызывает check(InFrameData)
114 Объявляет — FTransform OutTransform = InFrameData->Transforms[TransformIndex];
116 Если (!bHasMetacarpals && ( TransformIndex == static_cast<int>(EHandKeypoint::ThumbProximal) || TransformIndex == static_cast<int>(EHandKeypoint::IndexProximal) || TransformIndex == static_cast<int>(EHandKeypoint::MiddleProximal) || TransformIndex == static_cast<int>(EHandKeypoint::RingProximal) || TransformIndex == static_cast<int>(EHandKeypoint::LittleProximal) ))
124   Записывает в OutTransform значение InFrameData->Transforms[TransformIndex - 1] * OutTransform
127 Возвращает OutTransform
```

<a id="sym-719962"></a>

## Sign

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.cpp, строка 132 · function

```
int Sign(const EQuatSwizzleAxisB & QuatSwizzleAxis)
```

AST · строки 132–135

```
134 Возвращает (QuatSwizzleAxis > EQuatSwizzleAxisB::W) ? -1 : 1
```

<a id="sym-719963"></a>

## Sign

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.h, строка 22 · prototype

```
int Sign(const EQuatSwizzleAxisB & QuatSwizzleAxis)
```

[Разбор связанной реализации](symbols-0720.md#sym-719962)

<a id="sym-719964"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.h, строка 34 · prototype

```
void UOpenXRHandTrackingLiveLinkRemapAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-0720.md#sym-719959)

<a id="sym-719965"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::PostInitProperties

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.h, строка 58 · prototype

```
void UOpenXRHandTrackingLiveLinkRemapAsset::PostInitProperties()
```

[Разбор связанной реализации](symbols-0720.md#sym-719958)

<a id="sym-719966"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::GetRemappedBoneName

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.h, строка 62 · prototype

```
FName UOpenXRHandTrackingLiveLinkRemapAsset::GetRemappedBoneName(FName BoneName) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719960)

<a id="sym-719967"></a>

## UOpenXRHandTrackingLiveLinkRemapAsset::GetRetargetedTransform

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingLiveLinkRemapAsset.h, строка 64 · prototype

```
FTransform UOpenXRHandTrackingLiveLinkRemapAsset::GetRetargetedTransform(const FLiveLinkAnimationFrameData * InFrameData,int TransformIndex) const
```

[Разбор связанной реализации](symbols-0720.md#sym-719961)

<a id="sym-719968"></a>

## UOpenXRHandTrackingSettings::UOpenXRHandTrackingSettings

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Private/OpenXRHandTrackingSettings.cpp, строка 12 · function

```
UOpenXRHandTrackingSettings::UOpenXRHandTrackingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-719969"></a>

## IOpenXRHandTrackingModule::Get

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 26 · function

```
IOpenXRHandTrackingModule & IOpenXRHandTrackingModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IOpenXRHandTrackingModule>("OpenXRHandTracking")
```

<a id="sym-719970"></a>

## IOpenXRHandTrackingModule::IsAvailable

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 37 · function

```
bool IOpenXRHandTrackingModule::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded("OpenXRHandTracking")
```

<a id="sym-719971"></a>

## IOpenXRHandTrackingModule::GetInputDevice

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 47 · prototype

```
TSharedPtr<IInputDevice> IOpenXRHandTrackingModule::GetInputDevice()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719972"></a>

## IOpenXRHandTrackingModule::GetLiveLinkSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 54 · prototype

```
TSharedPtr<class ILiveLinkSource> IOpenXRHandTrackingModule::GetLiveLinkSource()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719973"></a>

## IOpenXRHandTrackingModule::IsLiveLinkSourceValid

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 61 · prototype

```
bool IOpenXRHandTrackingModule::IsLiveLinkSourceValid() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719974"></a>

## IOpenXRHandTrackingModule::AddLiveLinkSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 63 · prototype

```
void IOpenXRHandTrackingModule::AddLiveLinkSource()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719975"></a>

## IOpenXRHandTrackingModule::RemoveLiveLinkSource

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/Public/IOpenXRHandTrackingModule.h, строка 64 · prototype

```
void IOpenXRHandTrackingModule::RemoveLiveLinkSource()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-719976"></a>

## FOpenXRHandTrackingEditorModule::FOpenXRHandTrackingEditorModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTrackingEditor/Private/OpenXRHandTrackingEditorModule.cpp, строка 19 · function

```
FOpenXRHandTrackingEditorModule::FOpenXRHandTrackingEditorModule()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-719977"></a>

## FOpenXRHandTrackingEditorModule::~FOpenXRHandTrackingEditorModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTrackingEditor/Private/OpenXRHandTrackingEditorModule.cpp, строка 23 · function

```
FOpenXRHandTrackingEditorModule::~FOpenXRHandTrackingEditorModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-719978"></a>

## FOpenXRHandTrackingEditorModule::StartupModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTrackingEditor/Private/OpenXRHandTrackingEditorModule.cpp, строка 31 · function

```
void FOpenXRHandTrackingEditorModule::StartupModule()
```

AST · строки 31–43

```
33 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
35 Если (SettingsModule != nullptr)
37   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "OpenXRHandTracking", LOCTEXT("SettingsName", "OpenXRHandTracking"), LOCTEXT("SettingsDescription", "Settings for OpenXRHandTracking Plugin"), GetMutableDefault<UOpenXRHandTrackingSettings>() )
```

<a id="sym-719979"></a>

## FOpenXRHandTrackingEditorModule::ShutdownModule

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTrackingEditor/Private/OpenXRHandTrackingEditorModule.cpp, строка 45 · function

```
void FOpenXRHandTrackingEditorModule::ShutdownModule()
```

AST · строки 45–52

```
47 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
48 Если (SettingsModule != nullptr)
50   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "OpenXRHandTracking")
```

<a id="sym-719980"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTrackingEditor/Private/OpenXRHandTrackingEditorModule.cpp, строка 62 · prototype

```
IMPLEMENT_MODULE(FOpenXRHandTrackingEditorModule,OpenXRHandTrackingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-719981"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Private/OpenXRMsftHandInteraction.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FOpenXRMsftHandInteraction,OpenXRMsftHandInteraction)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-719982"></a>

## FOpenXRMsftHandInteraction::StartupModule

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Private/OpenXRMsftHandInteraction.cpp, строка 21 · function

```
void FOpenXRMsftHandInteraction::StartupModule()
```

AST · строки 21–32

```
23 Вызывает RegisterOpenXRExtensionModularFeature()
25 Вызывает EKeys::AddMenuCategoryDisplayInfo("OpenXRMsftHandInteraction", LOCTEXT("OpenXRMsftHandInteractionSubCategory", "OpenXR Msft Hand Interaction"), TEXT("GraphEditor.PadEvent_16x"))
27 Вызывает EKeys::AddKey(FKeyDetails(OpenXRMsftHandInteractionKeys::OpenXRMsftHandInteraction_Left_Select, LOCTEXT("OpenXRMsftHandInteraction_Left_Select_Axis", "OpenXRMsftHandInteraction (L) Select"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OpenXRMsftHandInteraction"))
28 Вызывает EKeys::AddKey(FKeyDetails(OpenXRMsftHandInteractionKeys::OpenXRMsftHandInteraction_Right_Select, LOCTEXT("OpenXRMsftHandInteraction_Right_Select_Axis", "OpenXRMsftHandInteraction (R) Select"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OpenXRMsftHandInteraction"))
30 Вызывает EKeys::AddKey(FKeyDetails(OpenXRMsftHandInteractionKeys::OpenXRMsftHandInteraction_Left_Grip, LOCTEXT("OpenXRMsftHandInteraction_Left_Grip_Axis", "OpenXRMsftHandInteraction (L) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OpenXRMsftHandInteraction"))
31 Вызывает EKeys::AddKey(FKeyDetails(OpenXRMsftHandInteractionKeys::OpenXRMsftHandInteraction_Right_Grip, LOCTEXT("OpenXRMsftHandInteraction_Right_Grip_Axis", "OpenXRMsftHandInteraction (R) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OpenXRMsftHandInteraction"))
```

<a id="sym-719983"></a>

## FOpenXRMsftHandInteraction::GetRequiredExtensions

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Private/OpenXRMsftHandInteraction.cpp, строка 34 · function

```
bool FOpenXRMsftHandInteraction::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 34–38

```
36 Вызывает OutExtensions.Add(XR_MSFT_HAND_INTERACTION_EXTENSION_NAME)
37 Возвращает true
```

<a id="sym-719984"></a>

## FOpenXRMsftHandInteraction::GetInteractionProfiles

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Private/OpenXRMsftHandInteraction.cpp, строка 40 · function

```
bool FOpenXRMsftHandInteraction::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

AST · строки 40–48

```
42 Вызывает OutKeyPrefixes.Add("OpenXRMsftHandInteraction")
43 Вызывает OutHasHaptics.Add(false)
44 Объявляет — XrPath OutPath;
45 Объявляет — XrResult Result = xrStringToPath(InInstance, "/interaction_profiles/microsoft/hand_interaction", &OutPath);
46 Вызывает OutPaths.Add(OutPath)
47 Возвращает Result == XR_SUCCESS
```

<a id="sym-719985"></a>

## FOpenXRMsftHandInteraction::StartupModule

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Public/OpenXRMsftHandInteraction.h, строка 27 · prototype

```
void FOpenXRMsftHandInteraction::StartupModule()
```

[Разбор связанной реализации](symbols-0720.md#sym-719982)

Комментарий исходника

```
*********************************************************************
```

<a id="sym-719986"></a>

## FOpenXRMsftHandInteraction::GetDisplayName

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Public/OpenXRMsftHandInteraction.h, строка 32 · function

```
FString FOpenXRMsftHandInteraction::GetDisplayName()
```

AST · строки 32–35

```
34 Возвращает FString(TEXT("OpenXRMsftHandInteraction"))
```

<a id="sym-719987"></a>

## FOpenXRMsftHandInteraction::GetRequiredExtensions

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Public/OpenXRMsftHandInteraction.h, строка 36 · prototype

```
bool FOpenXRMsftHandInteraction::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0720.md#sym-719983)

<a id="sym-719988"></a>

## FOpenXRMsftHandInteraction::GetInteractionProfiles

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/Public/OpenXRMsftHandInteraction.h, строка 37 · prototype

```
bool FOpenXRMsftHandInteraction::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

[Разбор связанной реализации](symbols-0720.md#sym-719984)

<a id="sym-719989"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOpenXRViveTracker,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-719990"></a>

## FOpenXRViveTrackerModule::FOpenXRViveTrackerModule

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 31 · function

```
FOpenXRViveTrackerModule::FOpenXRViveTrackerModule()
```

AST · строки 31–33

```
32 Инициализирует — : InputDevice(nullptr)
33 Пустое тело функции.
```

<a id="sym-719991"></a>

## FOpenXRViveTrackerModule::StartupModule

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 35 · function

```
void FOpenXRViveTrackerModule::StartupModule()
```

AST · строки 35–51

```
37 Вызывает IOpenXRViveTrackerModule::StartupModule()
38 Вызывает RegisterOpenXRExtensionModularFeature()
49 Объявляет — TSharedPtr<FGenericApplicationMessageHandler> DummyMessageHandler(new FGenericApplicationMessageHandler());
50 Вызывает CreateInputDevice(DummyMessageHandler.ToSharedRef())
```

<a id="sym-719992"></a>

## FOpenXRViveTrackerModule::ShutdownModule

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 53 · function

```
void FOpenXRViveTrackerModule::ShutdownModule()
```

Передаёт управление IOpenXRViveTrackerModule::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает IOpenXRViveTrackerModule::ShutdownModule()
```

<a id="sym-719993"></a>

## FOpenXRViveTrackerModule::CreateInputDevice

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 58 · function

```
TSharedPtr<class IInputDevice> FOpenXRViveTrackerModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 58–72

```
60 Если (!InputDevice.IsValid())
62   Объявляет — TSharedPtr<FOpenXRViveTracker> ViveTrackingInputDevice(new FOpenXRViveTracker(InMessageHandler));
63   Записывает в InputDevice значение ViveTrackingInputDevice
65   Возвращает InputDevice
67 Иначе
69   Вызывает InputDevice.Get()->SetMessageHandler(InMessageHandler)
70   Возвращает InputDevice
```

<a id="sym-719994"></a>

## FOpenXRViveTrackerModule::GetInputDevice

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 74 · function

```
TSharedPtr<IInputDevice> FOpenXRViveTrackerModule::GetInputDevice()
```

AST · строки 74–81

```
76 Если (!InputDevice.IsValid())
78   Вызывает CreateInputDevice(FSlateApplication::Get().GetPlatformApplication()->GetMessageHandler())
80 Возвращает InputDevice
```

<a id="sym-719995"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 87 · prototype

```
IMPLEMENT_MODULE(FOpenXRViveTrackerModule,OpenXRViveTracker)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-719996"></a>

## FOpenXRViveTracker::FViveTracker::FViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 89 · function

```
FOpenXRViveTracker::FViveTracker::FViveTracker(XrActionSet InActionSet,FOpenXRPath InRolePath,const char * InName)
```

Границы Ctags · строки 89–113

```
96 Объявляет — XrActionCreateInfo Info;
97 Записывает в Info.type значение XR_TYPE_ACTION_CREATE_INFO
98 Записывает в Info.next значение nullptr
99 Записывает в Info.countSubactionPaths значение 0
100 Записывает в Info.subactionPaths значение nullptr
102 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, InName, XR_MAX_ACTION_NAME_SIZE)
103 Вызывает FCStringAnsi::StrncatTruncateDest(Info.localizedActionName, XR_MAX_ACTION_NAME_SIZE, " Pose")
104 Вызывает FilterActionName(Info.localizedActionName, Info.actionName)
105 Записывает в Info.actionType значение XR_ACTION_TYPE_POSE_INPUT
106 Вызывает XR_ENSURE(xrCreateAction(ActionSet, &Info, &GripAction))
108 Вызывает FCStringAnsi::Strncpy(Info.localizedActionName, InName, XR_MAX_ACTION_NAME_SIZE)
109 Вызывает FCStringAnsi::StrncatTruncateDest(Info.localizedActionName, XR_MAX_ACTION_NAME_SIZE, " Vibration")
110 Вызывает FilterActionName(Info.localizedActionName, Info.actionName)
111 Записывает в Info.actionType значение XR_ACTION_TYPE_VIBRATION_OUTPUT
112 Вызывает XR_ENSURE(xrCreateAction(ActionSet, &Info, &VibrationAction))
```

<a id="sym-719997"></a>

## FOpenXRViveTracker::FViveTracker::AddTrackedDevices

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 115 · function

```
void FOpenXRViveTracker::FViveTracker::AddTrackedDevices(IOpenXRHMD * HMD)
```

Границы Ctags · строки 115–121

```
117 Если (HMD)
119   Записывает в DeviceId значение HMD->AddTrackedDevice(GripAction, RolePath)
```

<a id="sym-719998"></a>

## FOpenXRViveTracker::FViveTracker::GetSuggestedBindings

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 123 · function

```
void FOpenXRViveTracker::FViveTracker::GetSuggestedBindings(TArray<XrActionSuggestedBinding> & OutSuggestedBindings)
```

Границы Ctags · строки 123–127

```
125 Вызывает OutSuggestedBindings.Add(XrActionSuggestedBinding{ GripAction, RolePath / FString("input/grip/pose") })
126 Вызывает OutSuggestedBindings.Add(XrActionSuggestedBinding{ VibrationAction, RolePath / FString("output/haptic") })
```

<a id="sym-719999"></a>

## FOpenXRViveTracker::FOpenXRViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 129 · function

```
FOpenXRViveTracker::FOpenXRViveTracker(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 129–160

```
130 Инициализирует — : MessageHandler(InMessageHandler) , DeviceIndex(0) , TrackerActionSet(XR_NULL_HANDLE) , Trackers()
136 Вызывает IModularFeatures::Get().RegisterModularFeature(IMotionController::GetModularFeatureName(), static_cast<IMotionController*>(this))
137 Вызывает IModularFeatures::Get().RegisterModularFeature(IOpenXRExtensionPlugin::GetModularFeatureName(), static_cast<IOpenXRExtensionPlugin*>(this))
138 Вызывает AddKeys()
142 Если (!IOpenXRHMDModule::Get().IsAvailable())
144   Вызывает UE_LOGF(LogOpenXRViveTracker, Error, "Error - OpenXRHMDPlugin isn't available")
147 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Pad"), EControllerHand::Pad)
148 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("ExternalCamera"), EControllerHand::ExternalCamera)
149 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Gun"), EControllerHand::Gun)
150 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Chest"), EControllerHand::Chest)
151 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftShoulder"), EControllerHand::LeftShoulder)
152 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightShoulder"), EControllerHand::RightShoulder)
153 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftElbow"), EControllerHand::LeftElbow)
154 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightElbow"), EControllerHand::RightElbow)
155 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("Waist"), EControllerHand::Waist)
156 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftKnee"), EControllerHand::LeftKnee)
157 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightKnee"), EControllerHand::RightKnee)
158 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("LeftFoot"), EControllerHand::LeftFoot)
159 Вызывает MotionSourceToEControllerHandMap.Add(TEXT("RightFoot"), EControllerHand::RightFoot)
```

<a id="sym-720000"></a>

## FOpenXRViveTracker::~FOpenXRViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 162 · function

```
FOpenXRViveTracker::~FOpenXRViveTracker()
```

AST · строки 162–167

```
165 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMotionController::GetModularFeatureName(), static_cast<IMotionController*>(this))
166 Вызывает IModularFeatures::Get().UnregisterModularFeature(IOpenXRExtensionPlugin::GetModularFeatureName(), static_cast<IOpenXRExtensionPlugin*>(this))
```

