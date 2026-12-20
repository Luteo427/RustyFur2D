# Записи 720001–721000

[По модулям](README.md) · [Предыдущий том](symbols-0720.md) · [Следующий том](symbols-0722.md)

<a id="sym-720001"></a>

## FOpenXRViveTracker::GetRequiredExtensions

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 169 · function

```
bool FOpenXRViveTracker::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 169–173

```
171 Вызывает OutExtensions.Add(XR_HTCX_VIVE_TRACKER_INTERACTION_EXTENSION_NAME)
172 Возвращает true
```

<a id="sym-720002"></a>

## FOpenXRViveTracker::PostCreateInstance

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 175 · function

```
void FOpenXRViveTracker::PostCreateInstance(XrInstance InInstance)
```

AST · строки 175–179

```
178 Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrEnumerateViveTrackerPathsHTCX", (PFN_xrVoidFunction*)&xrEnumerateViveTrackerPathsHTCX))
```

<a id="sym-720003"></a>

## FOpenXRViveTracker::OnCreateSession

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 181 · function

```
const void * FOpenXRViveTracker::OnCreateSession(XrInstance InInstance,XrSystemId InSystem,const void * InNext)
```

AST · строки 181–248

```
183 Если (GEngine && GEngine->XRSystem.IsValid())
185   Записывает в XRTrackingSystem значение GEngine->XRSystem.Get()
186   Записывает в OpenXRHMD значение XRTrackingSystem->GetIOpenXRHMD()
189 Если (TrackerActionSet)
191   Вызывает XR_ENSURE(xrDestroyActionSet(TrackerActionSet))
194 Объявляет — XrActionSetCreateInfo CreateInfo = { XR_TYPE_ACTION_SET_CREATE_INFO };
195 Вызывает FCStringAnsi::Strncpy(CreateInfo.actionSetName, "trackers", XR_MAX_ACTION_SET_NAME_SIZE)
196 Вызывает FCStringAnsi::Strncpy(CreateInfo.localizedActionSetName, "Vive Trackers", XR_MAX_LOCALIZED_ACTION_SET_NAME_SIZE)
198 Вызывает XR_ENSURE(xrCreateActionSet(InInstance, &CreateInfo, &TrackerActionSet))
200 Вызывает Trackers.Add(EControllerHand::Pad, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/keyboard"), "Keyboard"))
201 Вызывает Trackers.Add(EControllerHand::ExternalCamera, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/camera"), "External Camera"))
202 Вызывает Trackers.Add(EControllerHand::Gun, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/handheld_object"), "Handheld Object"))
203 Вызывает Trackers.Add(EControllerHand::Chest, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/chest"), "Chest"))
204 Вызывает Trackers.Add(EControllerHand::LeftShoulder, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/left_shoulder"), "Left Shoulder"))
205 Вызывает Trackers.Add(EControllerHand::RightShoulder, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/right_shoulder"), "Right Shoulder"))
206 Вызывает Trackers.Add(EControllerHand::LeftElbow, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/left_elbow"), "Left Elbow"))
207 Вызывает Trackers.Add(EControllerHand::RightElbow, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/right_elbow"), "Right Elbow"))
208 Вызывает Trackers.Add(EControllerHand::Waist, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/waist"), "Waist"))
209 Вызывает Trackers.Add(EControllerHand::LeftKnee, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/left_knee"), "Left Knee"))
210 Вызывает Trackers.Add(EControllerHand::RightKnee, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/right_knee"), "Right Knee"))
211 Вызывает Trackers.Add(EControllerHand::LeftFoot, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/left_foot"), "Left Foot"))
212 Вызывает Trackers.Add(EControllerHand::RightFoot, FViveTracker(TrackerActionSet, FOpenXRPath("/user/vive_tracker_htcx/role/right_foot"), "Right Foot"))
214 Объявляет — TArray<XrActionSuggestedBinding> Bindings;
215 Перебор — for (TPair<EControllerHand, FViveTracker> Tracker : Trackers)
217   Вызывает Tracker.Value.GetSuggestedBindings(Bindings)
220 Объявляет — uint32_t PathCount = 0;
221 Объявляет — TArray<XrViveTrackerPathsHTCX> TrackerPaths;
222 Вызывает XR_ENSURE(xrEnumerateViveTrackerPathsHTCX(InInstance, 0, &PathCount, nullptr))
223 Вызывает TrackerPaths.SetNum(PathCount)
224 Вызывает XR_ENSURE(xrEnumerateViveTrackerPathsHTCX(InInstance, PathCount, &PathCount, TrackerPaths.GetData()))
225 Вызывает check(TrackerPaths.Num() == PathCount)
228 Объявляет — uint32 TrackerIndex = 0;
229 Перебор — for (const XrViveTrackerPathsHTCX& TrackerPath : TrackerPaths) //-V1078
231   Если (TrackerPath.rolePath == XR_NULL_PATH)
233     Объявляет — char Name[XR_MAX_ACTION_NAME_SIZE];
234     Вызывает FCStringAnsi::Snprintf(Name, XR_MAX_ACTION_NAME_SIZE, "Tracker %u", TrackerIndex++)
235     Объявляет — FViveTracker Tracker(TrackerActionSet, TrackerPath.persistentPath, Name);
236     Вызывает UnassignedTrackers.Add(Tracker)
237     Вызывает Tracker.GetSuggestedBindings(Bindings)
241 Объявляет — XrInteractionProfileSuggestedBinding InteractionProfile = { XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING };
242 Записывает в InteractionProfile.interactionProfile значение FOpenXRPath("/interaction_profiles/htc/vive_tracker_htcx")
243 Записывает в InteractionProfile.countSuggestedBindings значение Bindings.Num()
244 Записывает в InteractionProfile.suggestedBindings значение Bindings.GetData()
245 Вызывает XR_ENSURE(xrSuggestInteractionProfileBindings(InInstance, &InteractionProfile))
247 Возвращает InNext
```

<a id="sym-720004"></a>

## FOpenXRViveTracker::OnDestroySession

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 250 · function

```
void FOpenXRViveTracker::OnDestroySession(XrSession InSession)
```

AST · строки 250–255

```
252 Вызывает Trackers.Reset()
253 Вызывает UnassignedTrackers.Reset()
254 Записывает в bActionsAttached значение false
```

<a id="sym-720005"></a>

## FOpenXRViveTracker::AttachActionSets

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 257 · function

```
void FOpenXRViveTracker::AttachActionSets(TSet<XrActionSet> & OutActionSets)
```

AST · строки 257–272

```
259 Перебор — for (TPair<EControllerHand, FViveTracker>& Tracker : Trackers)
261   Вызывает Tracker.Value.AddTrackedDevices(OpenXRHMD)
264 Перебор — for (FViveTracker& Tracker : UnassignedTrackers)
266   Вызывает Tracker.AddTrackedDevices(OpenXRHMD)
269 Вызывает OutActionSets.Add(TrackerActionSet)
271 Записывает в bActionsAttached значение true
```

<a id="sym-720006"></a>

## FOpenXRViveTracker::GetActiveActionSetsForSync

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 274 · function

```
void FOpenXRViveTracker::GetActiveActionSetsForSync(TArray<XrActiveActionSet> & OutActiveSets)
```

AST · строки 274–278

```
276 Объявляет — XrActiveActionSet ActiveTrackerSet{ TrackerActionSet, XR_NULL_PATH };
277 Вызывает OutActiveSets.Add(ActiveTrackerSet)
```

<a id="sym-720007"></a>

## FOpenXRViveTracker::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 280 · function

```
bool FOpenXRViveTracker::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

AST · строки 280–295

```
282 Если (!bActionsAttached || OpenXRHMD == nullptr)
284   Возвращает false
287 Если (ControllerIndex == DeviceIndex && MotionSourceToEControllerHandMap.Contains(MotionSource))
289   Объявляет — FQuat Orientation;
290   Объявляет — bool Success = XRTrackingSystem->GetCurrentPose(GetDeviceIDForMotionSource(MotionSource), Orientation, OutPosition);
291   Записывает в OutOrientation значение FRotator(Orientation)
292   Возвращает Success
294 Возвращает false
```

<a id="sym-720008"></a>

## FOpenXRViveTracker::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 297 · function

```
bool FOpenXRViveTracker::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 297–303

```
300 Объявляет — FTimespan Time;
301 Объявляет — bool OutTimeWasUsed = false;
302 Возвращает GetControllerOrientationAndPositionForTime(ControllerIndex, MotionSource, Time, OutTimeWasUsed, OutOrientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale)
```

<a id="sym-720009"></a>

## FOpenXRViveTracker::GetControllerOrientationAndPositionForTime

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 305 · function

```
bool FOpenXRViveTracker::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 305–315

```
307 Если (OpenXRHMD && ControllerIndex == DeviceIndex && MotionSourceToEControllerHandMap.Contains(MotionSource))
309   Объявляет — FQuat Orientation;
310   Объявляет — bool Success = OpenXRHMD->GetPoseForTime(GetDeviceIDForMotionSource(MotionSource), Time, OutTimeWasUsed, Orientation, OutPosition, OutbProvidedLinearVelocity, OutLinearVelocity, OutbProvidedAngularVelocity, OutAngularVelocityAsAxisAndLength, OutbProvidedLinearAcceleration, OutLinearAcceleration, WorldToMetersScale);
311   Записывает в OutOrientation значение FRotator(Orientation)
312   Возвращает Success
314 Возвращает false
```

<a id="sym-720010"></a>

## FOpenXRViveTracker::GetControllerTrackingStatus

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 317 · function

```
ETrackingStatus FOpenXRViveTracker::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

AST · строки 317–353

```
319 Если (!bActionsAttached || OpenXRHMD == nullptr)
321   Возвращает ETrackingStatus::NotTracked
324 Объявляет — XrSession Session = OpenXRHMD->GetSession();
325 Если (Session == XR_NULL_HANDLE)
327   Возвращает ETrackingStatus::NotTracked
330 Если (!(ControllerIndex == DeviceIndex && MotionSourceToEControllerHandMap.Contains(MotionSource)))
332   Возвращает ETrackingStatus::NotTracked
335 Объявляет — const EControllerHand DeviceHand = MotionSourceToEControllerHandMap.FindChecked(MotionSource);
337 Объявляет — const FViveTracker* Tracker = Trackers.Find(DeviceHand);
338 Если (!Tracker)
340   Возвращает ETrackingStatus::NotTracked
343 Объявляет — XrActionStateGetInfo Info = { XR_TYPE_ACTION_STATE_GET_INFO };
344 Записывает в Info.action значение Tracker->GripAction
345 Записывает в Info.subactionPath значение XR_NULL_PATH
347 Объявляет — XrActionStatePose State = { XR_TYPE_ACTION_STATE_POSE };
348 Если (!XR_ENSURE(xrGetActionStatePose(Session, &Info, &State)))
350   Возвращает ETrackingStatus::NotTracked
352 Возвращает State.isActive ? ETrackingStatus::Tracked : ETrackingStatus::NotTracked
```

<a id="sym-720011"></a>

## FOpenXRViveTracker::GetMotionControllerDeviceTypeName

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 355 · function

```
FName FOpenXRViveTracker::GetMotionControllerDeviceTypeName() const
```

AST · строки 355–359

```
357 Объявляет — const static FName DefaultName(TEXT("OpenXRViveTracker"));
358 Возвращает DefaultName
```

<a id="sym-720012"></a>

## FOpenXRViveTracker::EnumerateSources

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 361 · function

```
void FOpenXRViveTracker::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

AST · строки 361–368

```
363 Вызывает check(IsInGameThread())
365 Объявляет — TArray<FName> Sources;
366 Вызывает MotionSourceToEControllerHandMap.GenerateKeyArray(Sources)
367 Вызывает SourcesOut.Append(Sources)
```

<a id="sym-720013"></a>

## FOpenXRViveTracker::Tick

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 370 · function

```
void FOpenXRViveTracker::Tick(float DeltaTime)
```

AST · строки 370–372

```
371 Пустое тело функции.
```

<a id="sym-720014"></a>

## FOpenXRViveTracker::SendControllerEvents

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 374 · function

```
void FOpenXRViveTracker::SendControllerEvents()
```

AST · строки 374–376

```
375 Пустое тело функции.
```

<a id="sym-720015"></a>

## FOpenXRViveTracker::SetMessageHandler

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 378 · function

```
void FOpenXRViveTracker::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-720016"></a>

## FOpenXRViveTracker::Exec

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 383 · function

```
bool FOpenXRViveTracker::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 383–386

```
385 Возвращает false
```

<a id="sym-720017"></a>

## FOpenXRViveTracker::SetChannelValue

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 388 · function

```
void FOpenXRViveTracker::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 388–397

```
391 Если ((ChannelType == FForceFeedbackChannelType::LEFT_LARGE) || (ChannelType == FForceFeedbackChannelType::RIGHT_LARGE))
394   Объявляет — FHapticFeedbackValues Values(XR_FREQUENCY_UNSPECIFIED, Value);
395   Вызывает SetHapticFeedbackValues(ControllerId, ChannelType == FForceFeedbackChannelType::LEFT_LARGE ? (int32)EControllerHand::Left : (int32)EControllerHand::Right, Values)
```

<a id="sym-720018"></a>

## FOpenXRViveTracker::SetChannelValues

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 399 · function

```
void FOpenXRViveTracker::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

AST · строки 399–417

```
401 Объявляет — FHapticFeedbackValues leftHaptics = FHapticFeedbackValues( values.LeftSmall, // frequency values.LeftLarge);
404 Объявляет — FHapticFeedbackValues rightHaptics = FHapticFeedbackValues( values.RightSmall, // frequency values.RightLarge);
408 Вызывает SetHapticFeedbackValues( ControllerId, (int32)EControllerHand::Left, leftHaptics)
413 Вызывает SetHapticFeedbackValues( ControllerId, (int32)EControllerHand::Right, rightHaptics)
```

<a id="sym-720019"></a>

## FOpenXRViveTracker::IsGamepadAttached

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 419 · function

```
bool FOpenXRViveTracker::IsGamepadAttached() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 419–422

```
421 Возвращает false
```

<a id="sym-720020"></a>

## FOpenXRViveTracker::SetHapticFeedbackValues

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 425 · function

```
void FOpenXRViveTracker::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

AST · строки 425–473

```
427 Если (!bActionsAttached || OpenXRHMD == nullptr)
429   Завершает вызов без значения
432 Объявляет — XrSession Session = OpenXRHMD->GetSession();
434 Если (Session == XR_NULL_HANDLE)
436   Завершает вызов без значения
439 Если (!OpenXRHMD->IsFocused())
441   Завершает вызов без значения
444 Объявляет — XrHapticVibration HapticValue;
445 Записывает в HapticValue.type значение XR_TYPE_HAPTIC_VIBRATION
446 Записывает в HapticValue.next значение nullptr
447 Записывает в HapticValue.duration значение XR_INFINITE_DURATION
448 Записывает в HapticValue.frequency значение Values.Frequency
449 Записывает в HapticValue.amplitude значение Values.Amplitude
451 Объявляет — FViveTracker* Tracker = Trackers.Find((EControllerHand)Hand);
452 Если (Tracker && ControllerId == DeviceIndex)
454   Объявляет — XrHapticActionInfo HapticActionInfo;
455   Записывает в HapticActionInfo.type значение XR_TYPE_HAPTIC_ACTION_INFO
456   Записывает в HapticActionInfo.next значение nullptr
457   Записывает в HapticActionInfo.subactionPath значение XR_NULL_PATH
458   Записывает в HapticActionInfo.action значение Tracker->VibrationAction
459   Если (Values.HapticBuffer == nullptr && (Values.Amplitude <= 0.0f || Values.Frequency < XR_FREQUENCY_UNSPECIFIED))
461     Вызывает XR_ENSURE(xrStopHapticFeedback(Session, &HapticActionInfo))
463   Иначе
465     Объявляет — FOpenXRExtensionChainStructPtrs ScopedExtensionChainStructs;
466     Если (Values.HapticBuffer != nullptr)
468       Вызывает OpenXRHMD->GetIOpenXRExtensionPluginDelegates().GetApplyHapticFeedbackAddChainStructsDelegate().Broadcast(&HapticValue, ScopedExtensionChainStructs, Values.HapticBuffer)
470     Вызывает XR_ENSURE(xrApplyHapticFeedback(Session, &HapticActionInfo, (const XrHapticBaseHeader*)&HapticValue))
```

<a id="sym-720021"></a>

## FOpenXRViveTracker::GetHapticFrequencyRange

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 475 · function

```
void FOpenXRViveTracker::GetHapticFrequencyRange(float & MinFrequency,float & MaxFrequency) const
```

AST · строки 475–479

```
477 Записывает в MinFrequency значение XR_FREQUENCY_UNSPECIFIED
478 Записывает в MaxFrequency значение XR_FREQUENCY_UNSPECIFIED
```

<a id="sym-720022"></a>

## FOpenXRViveTracker::GetHapticAmplitudeScale

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 481 · function

```
float FOpenXRViveTracker::GetHapticAmplitudeScale() const
```

AST · строки 481–484

```
483 Возвращает 1.0f
```

<a id="sym-720023"></a>

## FOpenXRViveTracker::AddKeys

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 486 · function

```
void FOpenXRViveTracker::AddKeys()
```

AST · строки 486–488

```
487 Пустое тело функции.
```

<a id="sym-720024"></a>

## FOpenXRViveTracker::GetActionForMotionSource

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 490 · function

```
XrAction FOpenXRViveTracker::GetActionForMotionSource(FName MotionSource) const
```

AST · строки 490–499

```
492 Объявляет — const EControllerHand* Hand = MotionSourceToEControllerHandMap.Find(MotionSource);
493 Если (Hand == nullptr || Trackers.IsEmpty())
495   Возвращает XR_NULL_HANDLE
497 Объявляет — const FViveTracker& Tracker = Trackers[*Hand];
498 Возвращает Tracker.GripAction
```

<a id="sym-720025"></a>

## FOpenXRViveTracker::GetDeviceIDForMotionSource

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 501 · function

```
int32 FOpenXRViveTracker::GetDeviceIDForMotionSource(FName MotionSource) const
```

AST · строки 501–509

```
503 Если (Trackers.IsEmpty())
505   Возвращает -1
507 Объявляет — const FViveTracker& Tracker = Trackers[MotionSourceToEControllerHandMap.FindChecked(MotionSource)];
508 Возвращает Tracker.DeviceId
```

<a id="sym-720026"></a>

## FOpenXRViveTracker::GetRolePathForMotionSource

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.cpp, строка 511 · function

```
XrPath FOpenXRViveTracker::GetRolePathForMotionSource(FName MotionSource) const
```

AST · строки 511–519

```
513 Если (Trackers.IsEmpty())
515   Возвращает XR_NULL_PATH
517 Объявляет — const FViveTracker& Tracker = Trackers[MotionSourceToEControllerHandMap.FindChecked(MotionSource)];
518 Возвращает Tracker.RolePath
```

<a id="sym-720027"></a>

## FOpenXRViveTracker::FViveTracker::FViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 34 · prototype

```
FOpenXRViveTracker::FViveTracker::FViveTracker(XrActionSet InActionSet,FOpenXRPath InRolePath,const char * InName)
```

[Разбор связанной реализации](symbols-0720.md#sym-719996)

<a id="sym-720028"></a>

## FOpenXRViveTracker::FViveTracker::AddTrackedDevices

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 36 · prototype

```
void FOpenXRViveTracker::FViveTracker::AddTrackedDevices(class IOpenXRHMD * HMD)
```

[Разбор связанной реализации](symbols-0720.md#sym-719997)

<a id="sym-720029"></a>

## FOpenXRViveTracker::FViveTracker::GetSuggestedBindings

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 37 · prototype

```
void FOpenXRViveTracker::FViveTracker::GetSuggestedBindings(TArray<XrActionSuggestedBinding> & OutSuggestedBindings)
```

[Разбор связанной реализации](symbols-0720.md#sym-719998)

<a id="sym-720030"></a>

## FOpenXRViveTracker::FOpenXRViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 41 · prototype

```
FOpenXRViveTracker::FOpenXRViveTracker(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0720.md#sym-719999)

<a id="sym-720031"></a>

## FOpenXRViveTracker::~FOpenXRViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 42 · prototype

```
FOpenXRViveTracker::~FOpenXRViveTracker()
```

[Разбор связанной реализации](symbols-0720.md#sym-720000)

<a id="sym-720032"></a>

## FOpenXRViveTracker::GetDisplayName

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 45 · function

```
FString FOpenXRViveTracker::GetDisplayName()
```

AST · строки 45–48

```
47 Возвращает FString(TEXT("OpenXRViveTracker"))
```

<a id="sym-720033"></a>

## FOpenXRViveTracker::GetRequiredExtensions

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 49 · prototype

```
bool FOpenXRViveTracker::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0721.md#sym-720001)

<a id="sym-720034"></a>

## FOpenXRViveTracker::PostCreateInstance

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 50 · prototype

```
void FOpenXRViveTracker::PostCreateInstance(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0721.md#sym-720002)

<a id="sym-720035"></a>

## FOpenXRViveTracker::OnCreateSession

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 51 · prototype

```
const void * FOpenXRViveTracker::OnCreateSession(XrInstance InInstance,XrSystemId InSystem,const void * InNext)
```

[Разбор связанной реализации](symbols-0721.md#sym-720003)

<a id="sym-720036"></a>

## FOpenXRViveTracker::OnDestroySession

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 52 · prototype

```
void FOpenXRViveTracker::OnDestroySession(XrSession InSession)
```

[Разбор связанной реализации](symbols-0721.md#sym-720004)

<a id="sym-720037"></a>

## FOpenXRViveTracker::AttachActionSets

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 53 · prototype

```
void FOpenXRViveTracker::AttachActionSets(TSet<XrActionSet> & OutActionSets)
```

[Разбор связанной реализации](symbols-0721.md#sym-720005)

<a id="sym-720038"></a>

## FOpenXRViveTracker::GetActiveActionSetsForSync

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 54 · prototype

```
void FOpenXRViveTracker::GetActiveActionSetsForSync(TArray<XrActiveActionSet> & OutActiveSets)
```

[Разбор связанной реализации](symbols-0721.md#sym-720006)

<a id="sym-720039"></a>

## FOpenXRViveTracker::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 57 · prototype

```
bool FOpenXRViveTracker::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720007)

Комментарий исходника

```
IMotionController interface
```

<a id="sym-720040"></a>

## FOpenXRViveTracker::GetControllerOrientationAndPosition

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 58 · prototype

```
bool FOpenXRViveTracker::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720008)

<a id="sym-720041"></a>

## FOpenXRViveTracker::GetControllerOrientationAndPositionForTime

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 59 · prototype

```
bool FOpenXRViveTracker::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720009)

<a id="sym-720042"></a>

## FOpenXRViveTracker::GetControllerTrackingStatus

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 60 · prototype

```
ETrackingStatus FOpenXRViveTracker::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720010)

<a id="sym-720043"></a>

## FOpenXRViveTracker::GetMotionControllerDeviceTypeName

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 61 · prototype

```
FName FOpenXRViveTracker::GetMotionControllerDeviceTypeName() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720011)

<a id="sym-720044"></a>

## FOpenXRViveTracker::EnumerateSources

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 62 · prototype

```
void FOpenXRViveTracker::EnumerateSources(TArray<FMotionControllerSource> & SourcesOut) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720012)

<a id="sym-720045"></a>

## FOpenXRViveTracker::Tick

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 65 · prototype

```
void FOpenXRViveTracker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0721.md#sym-720013)

Комментарий исходника

```
IInputDevice interface
```

<a id="sym-720046"></a>

## FOpenXRViveTracker::SendControllerEvents

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 66 · prototype

```
void FOpenXRViveTracker::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0721.md#sym-720014)

<a id="sym-720047"></a>

## FOpenXRViveTracker::SetMessageHandler

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 67 · prototype

```
void FOpenXRViveTracker::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0721.md#sym-720015)

<a id="sym-720048"></a>

## FOpenXRViveTracker::Exec

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 68 · prototype

```
bool FOpenXRViveTracker::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0721.md#sym-720016)

<a id="sym-720049"></a>

## FOpenXRViveTracker::SetChannelValue

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 69 · prototype

```
void FOpenXRViveTracker::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0721.md#sym-720017)

<a id="sym-720050"></a>

## FOpenXRViveTracker::SetChannelValues

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 70 · prototype

```
void FOpenXRViveTracker::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-0721.md#sym-720018)

<a id="sym-720051"></a>

## FOpenXRViveTracker::SupportsForceFeedback

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 71 · function

```
bool FOpenXRViveTracker::SupportsForceFeedback(int32 ControllerId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-720052"></a>

## FOpenXRViveTracker::IsGamepadAttached

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 72 · prototype

```
bool FOpenXRViveTracker::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720019)

<a id="sym-720053"></a>

## FOpenXRViveTracker::GetHapticDevice

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 75 · function

```
IHapticDevice * FOpenXRViveTracker::GetHapticDevice()
```

AST · строки 75–75

```
75 Возвращает (IHapticDevice*)this
```

<a id="sym-720054"></a>

## FOpenXRViveTracker::SetHapticFeedbackValues

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 76 · prototype

```
void FOpenXRViveTracker::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-0721.md#sym-720020)

<a id="sym-720055"></a>

## FOpenXRViveTracker::GetHapticFrequencyRange

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 78 · prototype

```
void FOpenXRViveTracker::GetHapticFrequencyRange(float & MinFrequency,float & MaxFrequency) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720021)

<a id="sym-720056"></a>

## FOpenXRViveTracker::GetHapticAmplitudeScale

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 79 · prototype

```
float FOpenXRViveTracker::GetHapticAmplitudeScale() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720022)

<a id="sym-720057"></a>

## FOpenXRViveTracker::AddKeys

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 82 · prototype

```
void FOpenXRViveTracker::AddKeys()
```

[Разбор связанной реализации](symbols-0721.md#sym-720023)

<a id="sym-720058"></a>

## FOpenXRViveTracker::GetActionForMotionSource

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 84 · prototype

```
XrAction FOpenXRViveTracker::GetActionForMotionSource(FName MotionSource) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720024)

<a id="sym-720059"></a>

## FOpenXRViveTracker::GetDeviceIDForMotionSource

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 85 · prototype

```
int32 FOpenXRViveTracker::GetDeviceIDForMotionSource(FName MotionSource) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720025)

<a id="sym-720060"></a>

## FOpenXRViveTracker::GetRolePathForMotionSource

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Private/OpenXRViveTracker.h, строка 86 · prototype

```
XrPath FOpenXRViveTracker::GetRolePathForMotionSource(FName MotionSource) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720026)

<a id="sym-720061"></a>

## IOpenXRViveTrackerModule::Get

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Public/IOpenXRViveTrackerModule.h, строка 26 · function

```
IOpenXRViveTrackerModule & IOpenXRViveTrackerModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IOpenXRViveTrackerModule>("OpenXRViveTracker")
```

<a id="sym-720062"></a>

## IOpenXRViveTrackerModule::IsAvailable

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Public/IOpenXRViveTrackerModule.h, строка 37 · function

```
bool IOpenXRViveTrackerModule::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded("OpenXRViveTracker")
```

<a id="sym-720063"></a>

## IOpenXRViveTrackerModule::GetInputDevice

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/Public/IOpenXRViveTrackerModule.h, строка 47 · prototype

```
TSharedPtr<IInputDevice> IOpenXRViveTrackerModule::GetInputDevice()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720064"></a>

## UOptionalMobileFeaturesBPLibrary::GetVolumeState

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Classes/OptionalMobileFeaturesBPLibrary.h, строка 16 · prototype

```
int UOptionalMobileFeaturesBPLibrary::GetVolumeState()
```

[Разбор связанной реализации](symbols-0721.md#sym-720070)

Комментарий исходника

```
Returns the current volume state of the device in a range of 0-100 (%)
```

<a id="sym-720065"></a>

## UOptionalMobileFeaturesBPLibrary::GetBatteryLevel

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Classes/OptionalMobileFeaturesBPLibrary.h, строка 20 · prototype

```
int UOptionalMobileFeaturesBPLibrary::GetBatteryLevel()
```

[Разбор связанной реализации](symbols-0721.md#sym-720071)

Комментарий исходника

```
Returns the current battery level of the device in a range of [0, 100]
```

<a id="sym-720066"></a>

## UOptionalMobileFeaturesBPLibrary::GetBatteryTemperature

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Classes/OptionalMobileFeaturesBPLibrary.h, строка 24 · prototype

```
float UOptionalMobileFeaturesBPLibrary::GetBatteryTemperature()
```

[Разбор связанной реализации](symbols-0721.md#sym-720072)

Комментарий исходника

```
Returns the device's temperature, in Celsius
```

<a id="sym-720067"></a>

## UOptionalMobileFeaturesBPLibrary::AreHeadphonesPluggedIn

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Classes/OptionalMobileFeaturesBPLibrary.h, строка 28 · prototype

```
bool UOptionalMobileFeaturesBPLibrary::AreHeadphonesPluggedIn()
```

[Разбор связанной реализации](symbols-0721.md#sym-720073)

Комментарий исходника

```
Returns if headphones are plugged into the device
```

<a id="sym-720068"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibrary.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOptionalMobileBPLib,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-720069"></a>

## UOptionalMobileFeaturesBPLibrary::UOptionalMobileFeaturesBPLibrary

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibrary.cpp, строка 7 · function

```
UOptionalMobileFeaturesBPLibrary::UOptionalMobileFeaturesBPLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-720070"></a>

## UOptionalMobileFeaturesBPLibrary::GetVolumeState

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibrary.cpp, строка 12 · function

```
int UOptionalMobileFeaturesBPLibrary::GetVolumeState()
```

AST · строки 12–24

```
14 Ветка препроцессора — #if PLATFORM_ANDROID
16   Объявляет — int baseVolume = FAndroidMisc::GetVolumeState();
17   Объявляет — int scaledVolume = (baseVolume * 100) / 15;
18   Возвращает scaledVolume
19   Ветка препроцессора — #elif PLATFORM_IOS
20     Возвращает FPlatformMisc::GetDeviceVolume()
21     Ветка препроцессора — #else
22       Возвращает 0
```

<a id="sym-720071"></a>

## UOptionalMobileFeaturesBPLibrary::GetBatteryLevel

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibrary.cpp, строка 26 · function

```
int UOptionalMobileFeaturesBPLibrary::GetBatteryLevel()
```

AST · строки 26–35

```
28 Ветка препроцессора — #if PLATFORM_ANDROID
29   Возвращает FAndroidMisc::GetBatteryState().Level
30   Ветка препроцессора — #elif PLATFORM_IOS
31     Возвращает FIOSPlatformMisc::GetBatteryLevel()
32     Ветка препроцессора — #else
33       Возвращает 0
```

<a id="sym-720072"></a>

## UOptionalMobileFeaturesBPLibrary::GetBatteryTemperature

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibrary.cpp, строка 37 · function

```
float UOptionalMobileFeaturesBPLibrary::GetBatteryTemperature()
```

AST · строки 37–47

```
39 Ветка препроцессора — #if PLATFORM_ANDROID
40   Возвращает FAndroidMisc::GetBatteryState().Temperature
41   Ветка препроцессора — #elif PLATFORM_IOS
43     Возвращает 0.0f
44     Ветка препроцессора — #else
45       Возвращает 0.0f
```

<a id="sym-720073"></a>

## UOptionalMobileFeaturesBPLibrary::AreHeadphonesPluggedIn

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibrary.cpp, строка 49 · function

```
bool UOptionalMobileFeaturesBPLibrary::AreHeadphonesPluggedIn()
```

AST · строки 49–58

```
51 Ветка препроцессора — #if PLATFORM_ANDROID
52   Возвращает FAndroidMisc::AreHeadPhonesPluggedIn()
53   Ветка препроцессора — #elif PLATFORM_IOS
54     Возвращает FIOSPlatformMisc::AreHeadphonesPluggedIn()
55     Ветка препроцессора — #else
56       Возвращает false
```

<a id="sym-720074"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibraryModule.cpp, строка 5 · function

```
IMPLEMENT_MODULE(FOptionalMobileFeaturesBPLibraryModule,OptionalMobileFeaturesBPLibrary)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-720075"></a>

## FOptionalMobileFeaturesBPLibraryModule::ShutdownModule

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Private/OptionalMobileFeaturesBPLibraryModule.cpp, строка 11 · function

```
void FOptionalMobileFeaturesBPLibraryModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-720076"></a>

## FOptionalMobileFeaturesBPLibraryModule::Get

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Public/OptionalMobileFeaturesBPLibraryModule.h, строка 23 · function

```
FOptionalMobileFeaturesBPLibraryModule & FOptionalMobileFeaturesBPLibraryModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< FOptionalMobileFeaturesBPLibraryModule >( "OptionalMobileFeaturesBPLibrary" )
```

<a id="sym-720077"></a>

## FOptionalMobileFeaturesBPLibraryModule::StartupModule

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Public/OptionalMobileFeaturesBPLibraryModule.h, строка 29 · prototype

```
void FOptionalMobileFeaturesBPLibraryModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-720078"></a>

## FOptionalMobileFeaturesBPLibraryModule::ShutdownModule

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/Public/OptionalMobileFeaturesBPLibraryModule.h, строка 30 · prototype

```
void FOptionalMobileFeaturesBPLibraryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720075)

<a id="sym-720079"></a>

## FPICOControllerModule::StartupModule

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.cpp, строка 45 · function

```
void FPICOControllerModule::StartupModule()
```

AST · строки 45–84

```
47 Вызывает RegisterOpenXRExtensionModularFeature()
50 Вызывает EKeys::AddMenuCategoryDisplayInfo("PICO", LOCTEXT("PICOSubCategory", "PICO Controller"), TEXT("GraphEditor.PadEvent_16x"))
53 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_X_Click, LOCTEXT("PICO_Left_X_Click", "PICO (L) X Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
54 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Y_Click, LOCTEXT("PICO_Left_Y_Click", "PICO (L) Y Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
55 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_X_Touch, LOCTEXT("PICO_Left_X_Touch", "PICO (L) X Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
56 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Y_Touch, LOCTEXT("PICO_Left_Y_Touch", "PICO (L) Y Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
57 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Menu_Click, LOCTEXT("PICO_Left_Menu_Click", "PICO (L) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
58 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Grip_Click, LOCTEXT("PICO_Left_Grip_Click", "PICO (L) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
59 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Grip_Axis, LOCTEXT("PICO_Left_Grip_Axis", "PICO (L) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
60 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Trigger_Click, LOCTEXT("PICO_Left_Trigger_Click", "PICO (L) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
61 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Trigger_Axis, LOCTEXT("PICO_Left_Trigger_Axis", "PICO (L) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
62 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Trigger_Touch, LOCTEXT("PICO_Left_Trigger_Touch", "PICO (L) Trigger Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
63 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Thumbstick_X, LOCTEXT("PICO_Left_Thumbstick_X", "PICO (L) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
64 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Thumbstick_Y, LOCTEXT("PICO_Left_Thumbstick_Y", "PICO (L) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
65 Вызывает EKeys::AddPairedKey(FKeyDetails(PICO_Left_Thumbstick_2D, LOCTEXT("PICO_Left_Thumbstick_2D", "PICO (L) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "PICO"), PICO_Left_Thumbstick_X, PICO_Left_Thumbstick_Y)
66 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Thumbstick_Click, LOCTEXT("PICO_Left_Thumbstick_Click", "PICO (L) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
67 Вызывает EKeys::AddKey(FKeyDetails(PICO_Left_Thumbstick_Touch, LOCTEXT("PICO_Left_Thumbstick_Touch", "PICO (L) Thumbstick Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
70 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_A_Click, LOCTEXT("PICO_Right_A_Click", "PICO (R) A Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
71 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_B_Click, LOCTEXT("PICO_Right_B_Click", "PICO (R) B Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
72 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_A_Touch, LOCTEXT("PICO_Right_A_Touch", "PICO (R) A Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
73 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_B_Touch, LOCTEXT("PICO_Right_B_Touch", "PICO (R) B Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
74 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Grip_Click, LOCTEXT("PICO_Right_Grip_Click", "PICO (R) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
75 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Grip_Axis, LOCTEXT("PICO_Right_Grip_Axis", "PICO (R) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
76 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Trigger_Click, LOCTEXT("PICO_Right_Trigger_Click", "PICO (R) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
77 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Trigger_Axis, LOCTEXT("PICO_Right_Trigger_Axis", "PICO (R) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
78 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Trigger_Touch, LOCTEXT("PICO_Right_Trigger_Touch", "PICO (R) Trigger Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
79 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Thumbstick_X, LOCTEXT("PICO_Right_Thumbstick_X", "PICO (R) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
80 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Thumbstick_Y, LOCTEXT("PICO_Right_Thumbstick_Y", "PICO (R) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "PICO"))
81 Вызывает EKeys::AddPairedKey(FKeyDetails(PICO_Right_Thumbstick_2D, LOCTEXT("PICO_Right_Thumbstick_2D", "PICO (R) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "PICO"), PICO_Right_Thumbstick_X, PICO_Right_Thumbstick_Y)
82 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Thumbstick_Click, LOCTEXT("PICO_Right_Thumbstick_Click", "PICO (R) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
83 Вызывает EKeys::AddKey(FKeyDetails(PICO_Right_Thumbstick_Touch, LOCTEXT("PICO_Right_Thumbstick_Touch", "PICO (R) Thumbstick Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "PICO"))
```

<a id="sym-720080"></a>

## FPICOControllerModule::ShutdownModule

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.cpp, строка 86 · function

```
void FPICOControllerModule::ShutdownModule()
```

AST · строки 86–89

```
88 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-720081"></a>

## FPICOControllerModule::GetRequiredExtensions

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.cpp, строка 91 · function

```
bool FPICOControllerModule::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 91–95

```
93 Вызывает OutExtensions.Add("XR_BD_controller_interaction")
94 Возвращает true
```

<a id="sym-720082"></a>

## FPICOControllerModule::GetOptionalExtensions

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.cpp, строка 97 · function

```
bool FPICOControllerModule::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 97–101

```
99 Вызывает OutExtensions.Add("XR_BD_ultra_controller_interaction")
100 Возвращает true
```

<a id="sym-720083"></a>

## FPICOControllerModule::GetInteractionProfiles

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.cpp, строка 103 · function

```
bool FPICOControllerModule::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

AST · строки 103–125

```
105 Объявляет — XrPath PICOInteractionProfile = XR_NULL_PATH;
106 Объявляет — XrResult Result = XR_ERROR_VALIDATION_FAILURE;
107 Если (IOpenXRHMDModule::Get().IsExtensionEnabled("XR_BD_ultra_controller_interaction"))
109   Записывает в Result значение xrStringToPath(InInstance, "/interaction_profiles/bytedance/pico_ultra_controller_bd", &PICOInteractionProfile)
111 Иначе
113   Записывает в Result значение xrStringToPath(InInstance, "/interaction_profiles/bytedance/pico4_controller", &PICOInteractionProfile)
116 Если (XR_SUCCEEDED(Result) && PICOInteractionProfile != XR_NULL_PATH)
118   Вызывает OutKeyPrefixes.Add("PICO")
119   Вызывает OutPaths.Add(PICOInteractionProfile)
120   Вызывает OutHasHaptics.Add(true)
121   Возвращает true
124 Возвращает false
```

<a id="sym-720084"></a>

## FPICOControllerModule::FPICOControllerModule

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 13 · function

```
FPICOControllerModule::FPICOControllerModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-720085"></a>

## FPICOControllerModule::StartupModule

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 15 · prototype

```
void FPICOControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720079)

<a id="sym-720086"></a>

## FPICOControllerModule::ShutdownModule

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 16 · prototype

```
void FPICOControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720080)

<a id="sym-720087"></a>

## FPICOControllerModule::GetDisplayName

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 18 · function

```
FString FPICOControllerModule::GetDisplayName()
```

AST · строки 18–21

```
20 Возвращает FString(TEXT("PICO Controller"))
```

<a id="sym-720088"></a>

## FPICOControllerModule::GetRequiredExtensions

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 23 · prototype

```
bool FPICOControllerModule::GetRequiredExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0721.md#sym-720081)

<a id="sym-720089"></a>

## FPICOControllerModule::GetOptionalExtensions

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 24 · prototype

```
bool FPICOControllerModule::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0721.md#sym-720082)

<a id="sym-720090"></a>

## FPICOControllerModule::GetInteractionProfiles

Plugins/Runtime/PICOController/Source/PICOController/Private/PICOController.h, строка 25 · prototype

```
bool FPICOControllerModule::GetInteractionProfiles(XrInstance InInstance,TArray<FString> & OutKeyPrefixes,TArray<XrPath> & OutPaths,TArray<bool> & OutHasHaptics)
```

[Разбор связанной реализации](symbols-0721.md#sym-720083)

<a id="sym-720091"></a>

## LexToString

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMFaultHandler.cpp, строка 19 · function

```
const TCHAR * LexToString(EAESGCMNetResult Enum)
```

AST с фрагментами · строки 19–36

```
21 Объявляет — const TCHAR* ReturnVal = TEXT("::Invalid");
23 Выбор ветви — switch (Enum)
25   Вызывает FOREACH_ENUM_EAESGCMNETRESULT(CASE_ENUM_TO_TEXT_RET)
28 Цикл с условием — while (*ReturnVal != ':')
30   Операция — ReturnVal++
33 Обновляет ReturnVal операцией += с 2
35 Возвращает ReturnVal
```

<a id="sym-720092"></a>

## FAESGCMFaultHandler::InitFaultRecovery

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMFaultHandler.cpp, строка 43 · function

```
void FAESGCMFaultHandler::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

AST · строки 43–60

```
45 Объявляет — using namespace UE::Net;
47 Если (FaultRecovery == nullptr)
49   Записывает в FaultRecovery значение InFaultRecovery
51   Если (FaultRecovery != nullptr && CounterIndex == INDEX_NONE)
53     Вызывает FaultRecovery->GetFaultManager().AddResultHandlerPtr(this)
55     Записывает в CounterIndex значение FaultRecovery->AddNewCounter()
57     Вызывает FaultRecovery->RegisterCounterCategory(ENetFaultCounterCategory::NetworkCorruption, CounterIndex)
```

<a id="sym-720093"></a>

## FAESGCMFaultHandler::HandleNetResult

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMFaultHandler.cpp, строка 62 · function

```
UE::Net::EHandleNetResult FAESGCMFaultHandler::HandleNetResult(UE::Net::FNetResult && InResult)
```

AST · строки 62–104

```
64 Объявляет — using namespace UE::Net;
65 Операция — using FNetFaultEscalationHandler = FNetConnectionFaultRecoveryBase::FNetFaultEscalationHandler;
67 Объявляет — EHandleNetResult ReturnVal = EHandleNetResult::Handled;
68 Объявляет — TNetResult<EAESGCMNetResult>* CastedResult = Cast<EAESGCMNetResult>(&InResult);
69 Объявляет — EAESGCMNetResult AESGCMResult = (CastedResult != nullptr ? CastedResult->GetResult() : EAESGCMNetResult::Unknown);
70 Объявляет — FEscalationCounter CounterIncrement;
72 Выбор ветви — switch (AESGCMResult)
74   Ветка EAESGCMNetResult::AESMissingIV
75   Ветка EAESGCMNetResult::AESMissingAuthTag
76   Ветка EAESGCMNetResult::AESMissingPayload
77   Ветка EAESGCMNetResult::AESDecryptionFailed
78   Ветка EAESGCMNetResult::AESZeroLastByte
80     Операция — CounterIncrement.Counter++
82     Выходит из ближайшего цикла или switch — break;
85   Ветка default
87     Записывает в ReturnVal значение EHandleNetResult::NotHandled
89     Выходит из ближайшего цикла или switch — break;
94 Если (ReturnVal != EHandleNetResult::NotHandled && CounterIndex != INDEX_NONE)
96   Объявляет — FEscalationCounter& FrameCounter = FaultRecovery->GetFrameCounter(CounterIndex);
98   Вызывает FrameCounter.AccumulateCounter(CounterIncrement)
100   Записывает в ReturnVal значение FaultRecovery->NotifyHandledFault(MoveTemp(InResult))
103 Возвращает ReturnVal
```

<a id="sym-720094"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FAESGCMHandlerComponentModule,AESGCMHandlerComponent) const
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-720095"></a>

## FAESGCMHandlerComponentModule::CreateComponentInstance

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 15 · function

```
TSharedPtr<HandlerComponent> FAESGCMHandlerComponentModule::CreateComponentInstance(FString & Options)
```

AST · строки 15–18

```
17 Возвращает MakeShared<FAESGCMHandlerComponent>()
```

<a id="sym-720096"></a>

## FAESGCMHandlerComponent::FAESGCMHandlerComponent

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 21 · function

```
FAESGCMHandlerComponent::FAESGCMHandlerComponent()
```

AST · строки 21–26

```
22 Инициализирует — : FEncryptionComponent(FName(TEXT("AESGCMHandlerComponent"))) , bEncryptionEnabled(false)
25 Записывает в EncryptionContext значение IPlatformCrypto::Get().CreateContext()
```

<a id="sym-720097"></a>

## FAESGCMHandlerComponent::SetEncryptionData

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 28 · function

```
void FAESGCMHandlerComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

AST · строки 28–56

```
30 Вызывает Decryptor.Reset(nullptr)
31 Вызывает Encryptor.Reset(nullptr)
33 Если (EncryptionData.Key.Num() != KeySizeInBytes)
35   Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::SetEncryptionData. NewKey is not %d bytes long, ignoring.", KeySizeInBytes)
36   Завершает вызов без значения
40 Тело цикла — do
42   Объявляет — EPlatformCryptoResult RandResult = EncryptionContext->CreateRandomBytes(OutIV);
43   Если (RandResult == EPlatformCryptoResult::Failure)
45     Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::SetEncryptionData: failed to generate IV.")
46     Завершает вызов без значения
40 Условие продолжения — (OutIV[0] == 0)
52 Объявляет — uint8 DummyIV[IVSizeInBytes] = { 0 };
53 Объявляет — uint8 DummyAuth[AuthTagSizeInBytes] = { 0 };
54 Записывает в Decryptor значение EncryptionContext->CreateDecryptor_AES_256_GCM(EncryptionData.Key, DummyIV, DummyAuth)
55 Записывает в Encryptor значение EncryptionContext->CreateEncryptor_AES_256_GCM(EncryptionData.Key, DummyIV)
```

<a id="sym-720098"></a>

## FAESGCMHandlerComponent::EnableEncryption

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 58 · function

```
void FAESGCMHandlerComponent::EnableEncryption()
```

Выполняет присваивание bEncryptionEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в bEncryptionEnabled значение true
```

<a id="sym-720099"></a>

## FAESGCMHandlerComponent::DisableEncryption

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 63 · function

```
void FAESGCMHandlerComponent::DisableEncryption()
```

Выполняет присваивание bEncryptionEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в bEncryptionEnabled значение false
```

<a id="sym-720100"></a>

## FAESGCMHandlerComponent::IsEncryptionEnabled

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 68 · function

```
bool FAESGCMHandlerComponent::IsEncryptionEnabled() const
```

AST · строки 68–71

```
70 Возвращает bEncryptionEnabled
```

<a id="sym-720101"></a>

## FAESGCMHandlerComponent::Initialize

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 73 · function

```
void FAESGCMHandlerComponent::Initialize()
```

AST · строки 73–78

```
75 Вызывает SetActive(true)
76 Вызывает SetState(UE::Handler::Component::State::Initialized)
77 Вызывает Initialized()
```

<a id="sym-720102"></a>

## FAESGCMHandlerComponent::InitFaultRecovery

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 80 · function

```
void FAESGCMHandlerComponent::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

Передаёт управление AESGCMFaultHandler.InitFaultRecovery с аргументами InFaultRecovery. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает AESGCMFaultHandler.InitFaultRecovery(InFaultRecovery)
```

<a id="sym-720103"></a>

## FAESGCMHandlerComponent::IsValid

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 85 · function

```
bool FAESGCMHandlerComponent::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-720104"></a>

## FAESGCMHandlerComponent::Incoming

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 104 · function

```
void FAESGCMHandlerComponent::Incoming(FIncomingPacketRef PacketRef)
```

AST · строки 104–201

```
106 Объявляет — using namespace UE::Net;
108 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler AESGCM Decrypt"), STAT_PacketHandler_AESGCM_Decrypt, STATGROUP_Net)
110 Объявляет — FBitReader& Packet = PacketRef.Packet;
111 Объявляет — FInPacketTraits& Traits = PacketRef.Traits;
113 Объявляет — int64 PacketBytes = Packet.GetNumBytes();
116 Если (IsValid() && PacketBytes > 0)
118   Объявляет — uint8* PacketData = Packet.GetData();
121   Если (PacketData[0] != 0)
124     Если (!Decryptor.IsValid())
126       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::Incoming: received encrypted packet before key was set, ignoring.")
127       Вызывает Packet.SetData(nullptr, 0)
128       Завершает вызов без значения
132     Объявляет — TArrayView<uint8> IV { PacketData, IVSizeInBytes };
133     Если (PacketBytes >= IV.Num())
135       Обновляет PacketData операцией += с IV.Num()
136       Обновляет PacketBytes операцией -= с IV.Num()
138     Иначе
140       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::Incoming: missing IV")
142       Вызывает Packet.SetError()
143       Вызывает AddToChainResultPtr(Traits.ExtendedError, EAESGCMNetResult::AESMissingIV)
145       Завершает вызов без значения
149     Объявляет — TArrayView<uint8> AuthTag { PacketData, AuthTagSizeInBytes };
150     Если (PacketBytes >= AuthTag.Num())
152       Обновляет PacketData операцией += с AuthTag.Num()
153       Обновляет PacketBytes операцией -= с AuthTag.Num()
155     Иначе
157       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::Incoming: missing auth tag")
159       Вызывает Packet.SetError()
160       Вызывает AddToChainResultPtr(Traits.ExtendedError, EAESGCMNetResult::AESMissingAuthTag)
162       Завершает вызов без значения
165     Если (PacketBytes == 0)
167       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::Incoming: missing ciphertext")
169       Вызывает Packet.SetError()
170       Вызывает AddToChainResultPtr(Traits.ExtendedError, EAESGCMNetResult::AESMissingPayload)
172       Завершает вызов без значения
176     Объявляет — TArrayView<uint8> CipherText { PacketData, static_cast<int32>(PacketBytes) };
178     Вызывает UE_LOGF(PacketHandlerLog, VeryVerbose, "AESGCM packet handler received %d bytes before decryption.", CipherText.Num())
179     Объявляет — uint8 PlainText[MAX_PACKET_SIZE];
182     Объявляет — EPlatformCryptoResult DecryptResult = Decrypt(PlainText, CipherText, IV, AuthTag);
183     Если (DecryptResult == EPlatformCryptoResult::Failure)
185       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::Incoming: failed to decrypt packet.")
187       Вызывает Packet.SetError()
188       Вызывает AddToChainResultPtr(Traits.ExtendedError, EAESGCMNetResult::AESDecryptionFailed)
190       Завершает вызов без значения
193     Вызывает Packet.SetData(PlainText, CipherText.Num() * 8)
195   Иначе
198     Вызывает Packet.Skip(8)
```

<a id="sym-720105"></a>

## FAESGCMHandlerComponent::Outgoing

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 203 · function

```
void FAESGCMHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST с фрагментами · строки 203–286

```
205 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler AESGCM Encrypt"), STAT_PacketHandler_AESGCM_Encrypt, STATGROUP_Net)
208 Если (IsValid() && Packet.GetNumBytes() > 0)
210   Если (bEncryptionEnabled)
212     Вызывает UE_LOGF(PacketHandlerLog, VeryVerbose, "AESGCM packet handler sending %lld bits before encryption.", Packet.GetNumBits())
214     Объявляет — TStaticArray<uint8, AuthTagSizeInBytes> AuthTag;
215     Объявляет — TArrayView<uint8> Payload { Packet.GetData(), static_cast<int32>(Packet.GetNumBytes()) };
220     Объявляет — uint8* CounterLocation = OutIV.GetData() + 1;
224     Объявляет — uint64 Counter = INTEL_ORDER64(FPlatformMemory::ReadUnaligned<uint64>(CounterLocation));
225     Вызывает FPlatformMemory::WriteUnaligned(CounterLocation, INTEL_ORDER64(Counter + 1))
228     Объявляет — TArrayView<uint8> PlainText = { Packet.GetData(), static_cast<int32>(Packet.GetNumBytes()) };
229     Объявляет — uint8 CipherText[MAX_PACKET_SIZE];
232     Объявляет — EPlatformCryptoResult EncryptResult = Encrypt(CipherText, PlainText, OutIV, AuthTag);
233     Если (EncryptResult == EPlatformCryptoResult::Failure)
235       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESGCMHandlerComponent::Outgoing: failed to encrypt packet.")
236       Вызывает Packet.SetError()
237       Завершает вызов без значения
241     Объявляет — int64 NewPacketByteCount = IVSizeInBytes + AuthTagSizeInBytes + PlainText.Num();
242     Если (NewPacketByteCount * 8 > Packet.GetMaxBits())
245       Вызывает check(NewPacketByteCount <= MAX_PACKET_SIZE)
246       Записывает в Packet значение FBitWriter(MAX_PACKET_SIZE * 8)
249     Объявляет — uint8* NewPacketData = Packet.GetData();
252     Вызывает FPlatformMemory::Memcpy(NewPacketData, OutIV.GetData(), OutIV.Num())
253     Обновляет NewPacketData операцией += с OutIV.Num()
255     Вызывает FPlatformMemory::Memcpy(NewPacketData, AuthTag.GetData(), AuthTag.Num())
256     Обновляет NewPacketData операцией += с AuthTag.Num()
258     Вызывает FPlatformMemory::Memcpy(NewPacketData, CipherText, PlainText.Num())
261     Вызывает Packet.SetNumBits(NewPacketByteCount * 8)
263     Вызывает UE_LOG(PacketHandlerLog, VeryVerbose, TEXT("  AESGCM packet handler sending %" INT64_FMT " bytes after encryption."), Packet.GetNumBytes())
265   Иначе
268     Если (Packet.AllowAppend(8))
271       Объявляет — uint8* PacketData = Packet.GetData();
272       Вызывает FPlatformMemory::Memmove(PacketData + 1, PacketData, Packet.GetNumBytes())
275       Записывает в PacketData[0] значение 0
278       Вызывает Packet.SetNumBits(8 + Packet.GetNumBits())
280     Иначе
282       Вызывает Packet.SetOverflowed(Packet.GetNumBits())
```

<a id="sym-720106"></a>

## FAESGCMHandlerComponent::Decrypt

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 288 · function

```
EPlatformCryptoResult FAESGCMHandlerComponent::Decrypt(TArrayView<uint8> OutPlaintext,const TArrayView<const uint8> InCiphertext,const TArrayView<const uint8> IV,const TArrayView<const uint8> AuthTag)
```

AST · строки 288–330

```
290 Объявляет — EPlatformCryptoResult Result = Decryptor->Reset(IV);
292 Если (Result != EPlatformCryptoResult::Success)
294   Возвращает Result
297 Записывает в Result значение Decryptor->SetAuthTag(AuthTag)
298 Если (Result != EPlatformCryptoResult::Success)
300   Возвращает Result
303 Если (OutPlaintext.Num() < InCiphertext.Num())
306   Возвращает EPlatformCryptoResult::Failure
309 Объявляет — int32 UpdateBytesWritten = 0;
310 Записывает в Result значение Decryptor->Update(InCiphertext, OutPlaintext, UpdateBytesWritten)
311 Если (Result != EPlatformCryptoResult::Success)
313   Возвращает Result
316 Объявляет — int32 FinalizeBytesWritten = 0;
317 Записывает в Result значение Decryptor->Finalize(TArrayView<uint8>(OutPlaintext.GetData() + UpdateBytesWritten, OutPlaintext.Num() - UpdateBytesWritten), FinalizeBytesWritten)
318 Если (Result != EPlatformCryptoResult::Success)
320   Возвращает Result
323 Если (UpdateBytesWritten + FinalizeBytesWritten != InCiphertext.Num())
326   Возвращает EPlatformCryptoResult::Failure
329 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-720107"></a>

## FAESGCMHandlerComponent::Encrypt

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 332 · function

```
EPlatformCryptoResult FAESGCMHandlerComponent::Encrypt(TArrayView<uint8> OutCipherText,const TArrayView<const uint8> InPlaintext,const TArrayView<const uint8> IV,TArrayView<uint8> OutAuthTag)
```

AST · строки 332–375

```
334 Объявляет — EPlatformCryptoResult Result = Encryptor->Reset(IV);
336 Если (Result != EPlatformCryptoResult::Success)
338   Возвращает Result
341 Если (OutCipherText.Num() < InPlaintext.Num())
344   Возвращает EPlatformCryptoResult::Failure
347 Объявляет — int32 UpdateBytesWritten = 0;
348 Записывает в Result значение Encryptor->Update(InPlaintext, OutCipherText, UpdateBytesWritten)
349 Если (Result != EPlatformCryptoResult::Success)
351   Возвращает Result
354 Объявляет — int32 FinalizeBytesWritten = 0;
355 Записывает в Result значение Encryptor->Finalize(TArrayView<uint8>(OutCipherText.GetData() + UpdateBytesWritten, OutCipherText.Num() - UpdateBytesWritten), FinalizeBytesWritten)
356 Если (Result != EPlatformCryptoResult::Success)
358   Возвращает Result
361 Объявляет — int32 AuthTagBytesWritten = 0;
362 Записывает в Result значение Encryptor->GenerateAuthTag(OutAuthTag, AuthTagBytesWritten)
363 Если (Result != EPlatformCryptoResult::Success)
365   Возвращает Result
368 Если (UpdateBytesWritten + FinalizeBytesWritten != InPlaintext.Num())
371   Возвращает EPlatformCryptoResult::Failure
374 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-720108"></a>

## FAESGCMHandlerComponent::GetReservedPacketBits

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 377 · function

```
int32 FAESGCMHandlerComponent::GetReservedPacketBits() const
```

AST · строки 377–382

```
381 Возвращает 7 + (IVSizeInBytes + AuthTagSizeInBytes) * 8
```

<a id="sym-720109"></a>

## FAESGCMHandlerComponent::CountBytes

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 384 · function

```
void FAESGCMHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 384–400

```
386 Вызывает FEncryptionComponent::CountBytes(Ar)
388 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(FEncryptionComponent);
389 Вызывает Ar.CountBytes(SizeOfThis, SizeOfThis)
```

<a id="sym-720110"></a>

## FAESGCMHandlerComponent::SupportsParallelConnectionOutgoing

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Private/AESGCMHandlerComponent.cpp, строка 402 · function

```
bool FAESGCMHandlerComponent::SupportsParallelConnectionOutgoing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 402–405

```
404 Возвращает true
```

<a id="sym-720111"></a>

## DECLARE_NETRESULT_ENUM

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMFaultHandler.h, строка 45 · prototype

```
DECLARE_NETRESULT_ENUM(EAESGCMNetResult)
```

[Одноимённые определения макроса](macros.md#macro-344)

<a id="sym-720112"></a>

## LexToString

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMFaultHandler.h, строка 47 · prototype

```
const TCHAR * LexToString(EAESGCMNetResult Enum)
```

[Разбор связанной реализации](symbols-0721.md#sym-720091)

<a id="sym-720113"></a>

## FAESGCMFaultHandler::InitFaultRecovery

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMFaultHandler.h, строка 59 · prototype

```
void FAESGCMFaultHandler::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

[Разбор связанной реализации](symbols-0721.md#sym-720092)

<a id="sym-720114"></a>

## FAESGCMFaultHandler::HandleNetResult

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMFaultHandler.h, строка 61 · prototype

```
UE::Net::EHandleNetResult FAESGCMFaultHandler::HandleNetResult(UE::Net::FNetResult && InResult)
```

[Разбор связанной реализации](symbols-0721.md#sym-720093)

<a id="sym-720115"></a>

## FAESGCMHandlerComponent::FAESGCMHandlerComponent

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 26 · prototype

```
FAESGCMHandlerComponent::FAESGCMHandlerComponent()
```

[Разбор связанной реализации](symbols-0721.md#sym-720096)

Комментарий исходника

```
Default constructor that leaves the Key empty, and encryption disabled.
You must set the key before enabling encryption, or before receiving encrypted
packets, or those operations will fail.
```

<a id="sym-720116"></a>

## FAESGCMHandlerComponent::SetEncryptionData

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 38 · prototype

```
void FAESGCMHandlerComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

[Разбор связанной реализации](symbols-0721.md#sym-720097)

Комментарий исходника

```
Replace the key used for encryption with NewKey if NewKey is exactly KeySizeInBytes long.
```

<a id="sym-720117"></a>

## FAESGCMHandlerComponent::EnableEncryption

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 41 · prototype

```
void FAESGCMHandlerComponent::EnableEncryption()
```

[Разбор связанной реализации](symbols-0721.md#sym-720098)

Комментарий исходника

```
After calling this, future outgoing packets will be encrypted (until a call to DisableEncryption).
```

<a id="sym-720118"></a>

## FAESGCMHandlerComponent::DisableEncryption

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 44 · prototype

```
void FAESGCMHandlerComponent::DisableEncryption()
```

[Разбор связанной реализации](symbols-0721.md#sym-720099)

Комментарий исходника

```
After calling this, future outgoing packets will not be encrypted (until a call to DisableEncryption).
```

<a id="sym-720119"></a>

## FAESGCMHandlerComponent::IsEncryptionEnabled

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 47 · prototype

```
bool FAESGCMHandlerComponent::IsEncryptionEnabled() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720100)

Комментарий исходника

```
Returns true if encryption is currently enabled.
```

<a id="sym-720120"></a>

## FAESGCMHandlerComponent::Initialize

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 50 · prototype

```
void FAESGCMHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-0721.md#sym-720101)

Комментарий исходника

```
HandlerComponent interface
```

<a id="sym-720121"></a>

## FAESGCMHandlerComponent::InitFaultRecovery

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 51 · prototype

```
void FAESGCMHandlerComponent::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

[Разбор связанной реализации](symbols-0721.md#sym-720102)

<a id="sym-720122"></a>

## FAESGCMHandlerComponent::IsValid

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 52 · prototype

```
bool FAESGCMHandlerComponent::IsValid() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720103)

<a id="sym-720123"></a>

## FAESGCMHandlerComponent::Incoming

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 53 · prototype

```
void FAESGCMHandlerComponent::Incoming(FIncomingPacketRef PacketRef)
```

[Разбор связанной реализации](symbols-0721.md#sym-720104)

<a id="sym-720124"></a>

## FAESGCMHandlerComponent::Outgoing

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 54 · prototype

```
void FAESGCMHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0721.md#sym-720105)

<a id="sym-720125"></a>

## FAESGCMHandlerComponent::GetReservedPacketBits

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 55 · prototype

```
int32 FAESGCMHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720108)

<a id="sym-720126"></a>

## FAESGCMHandlerComponent::CountBytes

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 56 · prototype

```
void FAESGCMHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720109)

<a id="sym-720127"></a>

## FAESGCMHandlerComponent::SupportsParallelConnectionOutgoing

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 59 · prototype

```
bool FAESGCMHandlerComponent::SupportsParallelConnectionOutgoing() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720110)

Комментарий исходника

```
Whether or not this HandlerComponent supports running its Outgoing logic on multiple separate connections simultaneously.
```

<a id="sym-720128"></a>

## FAESGCMHandlerComponent::Decrypt

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 75 · prototype

```
EPlatformCryptoResult FAESGCMHandlerComponent::Decrypt(TArrayView<uint8> OutPlainText,const TArrayView<const uint8> InCiphertext,const TArrayView<const uint8> IV,const TArrayView<const uint8> AuthTag)
```

[Разбор связанной реализации](symbols-0721.md#sym-720106)

<a id="sym-720129"></a>

## FAESGCMHandlerComponent::Encrypt

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 76 · prototype

```
EPlatformCryptoResult FAESGCMHandlerComponent::Encrypt(TArrayView<uint8> OutCipherText,const TArrayView<const uint8> InPlaintext,const TArrayView<const uint8> IV,TArrayView<uint8> OutAuthTag)
```

[Разбор связанной реализации](symbols-0721.md#sym-720107)

<a id="sym-720130"></a>

## FAESGCMHandlerComponentModule::CreateComponentInstance

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Public/AESGCMHandlerComponent.h, строка 87 · prototype

```
TSharedPtr<HandlerComponent> FAESGCMHandlerComponentModule::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-0721.md#sym-720095)

Комментарий исходника

```
Creates an instance of this component
```

<a id="sym-720131"></a>

## FAESGCMHandlerComponentTests::FAESGCMHandlerComponentTests

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 163 · function

```
FAESGCMHandlerComponentTests::FAESGCMHandlerComponentTests()
```

AST · строки 163–177

```
166 Вызывает REQUIRE(Component.GetReservedPacketBits() == 8 * (sizeof(TestIV) + sizeof(TestAuthTag)))
167 Вызывает REQUIRE(sizeof(TestIV) + sizeof(TestAuthTag) + sizeof(TestCipherText) == MAX_PACKET_SIZE)
171 Объявляет — TArray<uint8> Key{ TestKey, sizeof(TestKey) };
172 Объявляет — FEncryptionData EncryptionData = { Key };
174 Вызывает Component.SetEncryptionData(EncryptionData)
175 Вызывает Component.EnableEncryption()
```

<a id="sym-720132"></a>

## FAESGCMHandlerComponentTests::EncryptTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 180 · function

```
void FAESGCMHandlerComponentTests::EncryptTest()
```

AST · строки 180–190

```
182 Объявляет — uint8 CipherText[sizeof(TestCipherText)] = { 0 };
183 Объявляет — uint8 AuthTag[sizeof(TestAuthTag)] = { 0 };
185 Объявляет — EPlatformCryptoResult Result = Component.Encrypt(CipherText, TestPlainText, TestIV, AuthTag);
187 Вызывает REQUIRE(Result == EPlatformCryptoResult::Success)
188 Вызывает REQUIRE(FMemory::Memcmp(CipherText, TestCipherText, sizeof(TestCipherText)) == 0)
189 Вызывает REQUIRE(FMemory::Memcmp(AuthTag, TestAuthTag, sizeof(TestAuthTag)) == 0)
```

<a id="sym-720133"></a>

## FAESGCMHandlerComponentTests::DecryptTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 193 · function

```
void FAESGCMHandlerComponentTests::DecryptTest()
```

AST · строки 193–201

```
195 Объявляет — uint8 PlainText[sizeof(TestPlainText)] = { 0 };
197 Объявляет — EPlatformCryptoResult Result = Component.Decrypt(PlainText, TestCipherText, TestIV, TestAuthTag);
199 Вызывает REQUIRE(Result == EPlatformCryptoResult::Success)
200 Вызывает REQUIRE(FMemory::Memcmp(PlainText, TestPlainText, sizeof(TestPlainText)) == 0)
```

<a id="sym-720134"></a>

## FAESGCMHandlerComponentTests::IncomingTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 204 · function

```
void FAESGCMHandlerComponentTests::IncomingTest()
```

AST · строки 204–240

```
206 Объявляет — TStaticArray<uint8, MAX_PACKET_SIZE> Bytes;
210 Объявляет — uint8_t* DataPtr = Bytes.GetData();
212 Вызывает FMemory::Memcpy(DataPtr, TestIV, sizeof(TestIV))
213 Обновляет DataPtr операцией += с sizeof(TestIV)
215 Вызывает FMemory::Memcpy(DataPtr, TestAuthTag, sizeof(TestAuthTag))
216 Обновляет DataPtr операцией += с sizeof(TestAuthTag)
218 Вызывает FMemory::Memcpy(DataPtr, TestCipherText, sizeof(TestCipherText))
219 Обновляет DataPtr операцией += с sizeof(TestCipherText)
222 Вызывает REQUIRE(DataPtr - Bytes.GetData() == MAX_PACKET_SIZE)
225 Объявляет — FBitReader Packet{ Bytes.GetData(), 8 * Bytes.Num() };
229 Объявляет — TSharedPtr<const FInternetAddr> Address;
230 Объявляет — FInPacketTraits Traits;
231 Объявляет — FIncomingPacketRef PacketRef = { Packet, Address, Traits };
233 Вызывает Component.Incoming(PacketRef)
237 Вызывает REQUIRE(Packet.GetPosBits() == 0)
238 Вызывает REQUIRE(Packet.GetNumBytes() == sizeof(TestPlainText))
239 Вызывает REQUIRE(FMemory::Memcmp(Packet.GetData(), TestPlainText, sizeof(TestPlainText)) == 0)
```

<a id="sym-720135"></a>

## FAESGCMHandlerComponentTests::OutgoingTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 243 · function

```
void FAESGCMHandlerComponentTests::OutgoingTest()
```

AST · строки 243–273

```
246 Вызывает FMemory::Memcpy(Component.OutIV.GetData(), TestIV, sizeof(TestIV))
247 Обновляет Component.OutIV[1] операцией -= с 1
249 Объявляет — FBitWriter Packet { 8 * MAX_PACKET_SIZE, false };
252 Вызывает FMemory::Memcpy(Packet.GetData(), TestPlainText, sizeof(TestPlainText))
253 Вызывает Packet.SetNumBits(8 * sizeof(TestPlainText))
257 Объявляет — FOutPacketTraits Traits;
258 Вызывает Component.Outgoing(Packet, Traits)
262 Вызывает REQUIRE(Packet.GetNumBits() == 8 * MAX_PACKET_SIZE)
266 Объявляет — const uint8* OutIV = Packet.GetData();
267 Объявляет — const uint8* OutAuthTag = OutIV + sizeof(TestIV);
268 Объявляет — const uint8* OutCipherText = OutAuthTag + sizeof(TestAuthTag);
270 Вызывает REQUIRE(FMemory::Memcmp(OutIV, TestIV, sizeof(TestIV)) == 0)
271 Вызывает REQUIRE(FMemory::Memcmp(OutAuthTag, TestAuthTag, sizeof(TestAuthTag)) == 0)
272 Вызывает REQUIRE(FMemory::Memcmp(OutCipherText, TestCipherText, sizeof(TestCipherText)) == 0)
```

<a id="sym-720136"></a>

## EncryptTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 280 · prototype

```
Tests. EncryptTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-720137"></a>

## DecryptTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 281 · prototype

```
Tests. DecryptTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-720138"></a>

## IncomingTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 283 · prototype

```
Tests. IncomingTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-720139"></a>

## OutgoingTest

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/Tests/AESGCMHandlerComponentTest.cpp, строка 284 · prototype

```
Tests. OutgoingTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-720140"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 9 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_MODULE(FAESHandlerComponentModule,AESHandlerComponent) const
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-720141"></a>

## FAESHandlerComponentModule::CreateComponentInstance

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 15 · function

```
TSharedPtr<HandlerComponent> FAESHandlerComponentModule::CreateComponentInstance(FString & Options)
```

AST · строки 15–22

```
17 Объявляет — TSharedPtr<HandlerComponent> ReturnVal = NULL;
19 Записывает в ReturnVal значение MakeShared<FAESHandlerComponent>()
21 Возвращает ReturnVal
```

<a id="sym-720142"></a>

## FAESHandlerComponent::FAESHandlerComponent

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 25 · function

```
FAESHandlerComponent::FAESHandlerComponent()
```

AST · строки 25–30

```
26 Инициализирует — : FEncryptionComponent(FName(TEXT("AESHandlerComponent"))) , bEncryptionEnabled(false)
29 Записывает в EncryptionContext значение IPlatformCrypto::Get().CreateContext()
```

<a id="sym-720143"></a>

## FAESHandlerComponent::SetEncryptionData

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 32 · function

```
void FAESHandlerComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

AST · строки 32–42

```
34 Если (EncryptionData.Key.Num() != KeySizeInBytes)
36   Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::SetEncryptionKey. NewKey is not %d bytes long, ignoring.", KeySizeInBytes)
37   Завершает вызов без значения
40 Вызывает Key.Reset(KeySizeInBytes)
41 Вызывает Key.Append(EncryptionData.Key.GetData(), EncryptionData.Key.Num())
```

<a id="sym-720144"></a>

## FAESHandlerComponent::EnableEncryption

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 44 · function

```
void FAESHandlerComponent::EnableEncryption()
```

Выполняет присваивание bEncryptionEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в bEncryptionEnabled значение true
```

<a id="sym-720145"></a>

## FAESHandlerComponent::DisableEncryption

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 49 · function

```
void FAESHandlerComponent::DisableEncryption()
```

Выполняет присваивание bEncryptionEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bEncryptionEnabled значение false
```

<a id="sym-720146"></a>

## FAESHandlerComponent::IsEncryptionEnabled

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 54 · function

```
bool FAESHandlerComponent::IsEncryptionEnabled() const
```

AST · строки 54–57

```
56 Возвращает bEncryptionEnabled
```

<a id="sym-720147"></a>

## FAESHandlerComponent::Initialize

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 59 · function

```
void FAESHandlerComponent::Initialize()
```

AST · строки 59–64

```
61 Вызывает SetActive(true)
62 Вызывает SetState(UE::Handler::Component::State::Initialized)
63 Вызывает Initialized()
```

<a id="sym-720148"></a>

## FAESHandlerComponent::IsValid

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 66 · function

```
bool FAESHandlerComponent::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-720149"></a>

## FAESHandlerComponent::Incoming

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 71 · function

```
void FAESHandlerComponent::Incoming(FBitReader & Packet)
```

AST · строки 71–148

```
73 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler AES Decrypt"), STAT_PacketHandler_AES_Decrypt, STATGROUP_Net)
76 Если (IsValid() && Packet.GetNumBytes() > 0)
79   Если (Packet.ReadBit() != 0)
82     Если (Key.Num() == 0)
84       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Incoming: received encrypted packet before key was set, ignoring.")
85       Вызывает Packet.SetData(nullptr, 0)
86       Завершает вызов без значения
90     Если (Packet.GetBytesLeft() > 0)
92       Вызывает Ciphertext.Reset()
93       Вызывает Ciphertext.AddUninitialized(Packet.GetBytesLeft())
94       Записывает в Ciphertext[Ciphertext.Num() - 1] значение 0
96     Иначе
98       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Incoming: missing ciphertext")
99       Вызывает Packet.SetError()
100       Завершает вызов без значения
103     Вызывает Packet.SerializeBits(Ciphertext.GetData(), Packet.GetBitsLeft())
105     Вызывает UE_LOGF(PacketHandlerLog, VeryVerbose, "AES packet handler received %ld bytes before decryption.", Ciphertext.Num())
107     Объявляет — EPlatformCryptoResult DecryptResult = EPlatformCryptoResult::Failure;
108     Объявляет — TArray<uint8> Plaintext = EncryptionContext->Decrypt_AES_256_ECB(Ciphertext, Key, DecryptResult);
110     Если (DecryptResult == EPlatformCryptoResult::Failure)
112       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Incoming: failed to decrypt packet.")
113       Вызывает Packet.SetError()
114       Завершает вызов без значения
117     Если (Plaintext.Num() == 0)
119       Вызывает Packet.SetData(nullptr, 0)
120       Завершает вызов без значения
124     Объявляет — uint8 LastByte = Plaintext.Last();
126     Если (LastByte != 0)
128       Объявляет — int32 BitSize = (Plaintext.Num() * 8) - 1;
131       Цикл с условием — while (!(LastByte & 0x80))
133         Обновляет LastByte операцией *= с 2
134         Операция — BitSize--
137       Вызывает UE_LOGF(PacketHandlerLog, VeryVerbose, "  Have %d bits after decryption.", BitSize)
139       Вызывает Packet.SetData(MoveTemp(Plaintext), BitSize)
141     Иначе
143       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Incoming: malformed packet, last byte was 0.")
144       Вызывает Packet.SetError()
```

<a id="sym-720150"></a>

## FAESHandlerComponent::Outgoing

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 150 · function

```
void FAESHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 150–212

```
152 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler AES Encrypt"), STAT_PacketHandler_AES_Encrypt, STATGROUP_Net)
155 Если (IsValid() && Packet.GetNumBytes() > 0)
158   Объявляет — FBitWriter NewPacket(Packet.GetNumBits() + 2, true);
159   Вызывает NewPacket.WriteBit(bEncryptionEnabled ? 1 : 0)
161   Если (NewPacket.IsError())
163     Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Outgoing: failed to write encryption bit.")
164     Вызывает Packet.SetError()
165     Завершает вызов без значения
168   Если (bEncryptionEnabled)
170     Вызывает UE_LOGF(PacketHandlerLog, VeryVerbose, "AES packet handler sending %lld bits before encryption.", Packet.GetNumBits())
174     Вызывает Packet.WriteBit(1)
176     Если (Packet.IsError())
178       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Outgoing: failed to write termination bit.")
179       Завершает вызов без значения
182     Объявляет — EPlatformCryptoResult EncryptResult = EPlatformCryptoResult::Failure;
183     Объявляет — TArray<uint8> OutCiphertext = EncryptionContext->Encrypt_AES_256_ECB(TArrayView<uint8>(Packet.GetData(), Packet.GetNumBytes()), Key, EncryptResult);
185     Если (EncryptResult == EPlatformCryptoResult::Failure)
187       Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Outgoing: failed to encrypt packet.")
188       Вызывает Packet.SetError()
189       Завершает вызов без значения
191     Иначе
193       Вызывает NewPacket.Serialize(OutCiphertext.GetData(), OutCiphertext.Num())
195       Если (NewPacket.IsError())
197         Вызывает UE_LOGF(PacketHandlerLog, Log, "FAESHandlerComponent::Outgoing: failed to write ciphertext to packet.")
198         Вызывает Packet.SetError()
199         Завершает вызов без значения
202       Вызывает UE_LOGF(PacketHandlerLog, VeryVerbose, "  AES packet handler sending %lld bytes after encryption.", NewPacket.GetNumBytes())
205   Иначе
207     Вызывает NewPacket.SerializeBits(Packet.GetData(), Packet.GetNumBits())
210   Записывает в Packet значение MoveTemp(NewPacket)
```

<a id="sym-720151"></a>

## FAESHandlerComponent::GetReservedPacketBits

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 214 · function

```
int32 FAESHandlerComponent::GetReservedPacketBits() const
```

AST · строки 214–218

```
217 Возвращает 2 + 7 + (BlockSizeInBytes * 8)
```

<a id="sym-720152"></a>

## FAESHandlerComponent::CountBytes

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Private/AESHandlerComponent.cpp, строка 220 · function

```
void FAESHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 220–239

```
222 Вызывает FEncryptionComponent::CountBytes(Ar)
224 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(FEncryptionComponent);
225 Вызывает Ar.CountBytes(SizeOfThis, SizeOfThis)
237 Вызывает Key.CountBytes(Ar)
238 Вызывает Ciphertext.CountBytes(Ar)
```

<a id="sym-720153"></a>

## FAESHandlerComponent::FAESHandlerComponent

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 21 · prototype

```
FAESHandlerComponent::FAESHandlerComponent()
```

[Разбор связанной реализации](symbols-0721.md#sym-720142)

Комментарий исходника

```
Default constructor that leaves the Key empty, and encryption disabled.
You must set the key before enabling encryption, or before receiving encrypted
packets, or those operations will fail.
```

<a id="sym-720154"></a>

## FAESHandlerComponent::SetEncryptionData

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 30 · prototype

```
void FAESHandlerComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

[Разбор связанной реализации](symbols-0721.md#sym-720143)

Комментарий исходника

```
Replace the key used for encryption with NewKey if NewKey is exactly KeySizeInBytes long.
```

<a id="sym-720155"></a>

## FAESHandlerComponent::EnableEncryption

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 33 · prototype

```
void FAESHandlerComponent::EnableEncryption()
```

[Разбор связанной реализации](symbols-0721.md#sym-720144)

Комментарий исходника

```
After calling this, future outgoing packets will be encrypted (until a call to DisableEncryption).
```

<a id="sym-720156"></a>

## FAESHandlerComponent::DisableEncryption

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 36 · prototype

```
void FAESHandlerComponent::DisableEncryption()
```

[Разбор связанной реализации](symbols-0721.md#sym-720145)

Комментарий исходника

```
After calling this, future outgoing packets will not be encrypted (until a call to DisableEncryption).
```

<a id="sym-720157"></a>

## FAESHandlerComponent::IsEncryptionEnabled

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 39 · prototype

```
bool FAESHandlerComponent::IsEncryptionEnabled() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720146)

Комментарий исходника

```
Returns true if encryption is currently enabled.
```

<a id="sym-720158"></a>

## FAESHandlerComponent::Initialize

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 42 · prototype

```
void FAESHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-0721.md#sym-720147)

Комментарий исходника

```
HandlerComponent interface
```

<a id="sym-720159"></a>

## FAESHandlerComponent::IsValid

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 43 · prototype

```
bool FAESHandlerComponent::IsValid() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720148)

<a id="sym-720160"></a>

## FAESHandlerComponent::Incoming

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 44 · prototype

```
void FAESHandlerComponent::Incoming(FBitReader & Packet)
```

[Разбор связанной реализации](symbols-0721.md#sym-720149)

<a id="sym-720161"></a>

## FAESHandlerComponent::Outgoing

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 45 · prototype

```
void FAESHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0721.md#sym-720150)

<a id="sym-720162"></a>

## FAESHandlerComponent::GetReservedPacketBits

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 46 · prototype

```
int32 FAESHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720151)

<a id="sym-720163"></a>

## FAESHandlerComponent::CountBytes

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 47 · prototype

```
void FAESHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720152)

<a id="sym-720164"></a>

## FAESHandlerComponentModule::CreateComponentInstance

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/Public/AESHandlerComponent.h, строка 67 · prototype

```
TSharedPtr<HandlerComponent> FAESHandlerComponentModule::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-0721.md#sym-720141)

Комментарий исходника

```
Creates an instance of this component
```

<a id="sym-720165"></a>

## FDTLSCertStore::Get

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 17 · function

```
FDTLSCertStore & FDTLSCertStore::Get()
```

Границы Ctags · строки 17–25

```
19 Если (!Instance.IsValid())
21   Записывает в Instance значение MakeUnique<FDTLSCertStore>()
24 Возвращает *Instance.Get()
```

<a id="sym-720166"></a>

## FDTLSCertStore::CreateCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 27 · function

```
TSharedPtr<FDTLSCertificate> FDTLSCertStore::CreateCert(const FTimespan & Lifetime)
```

AST · строки 27–37

```
29 Объявляет — TSharedRef<FDTLSCertificate> Cert = MakeShared<FDTLSCertificate>();
30 Если (Cert->GenerateCertificate(Lifetime))
32   Возвращает Cert
35 Вызывает UE_LOGF(LogDTLSHandler, Error, "CreateCert: Failed to create certificate")
36 Возвращает nullptr
```

<a id="sym-720167"></a>

## FDTLSCertStore::CreateCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 39 · function

```
TSharedPtr<FDTLSCertificate> FDTLSCertStore::CreateCert(const FTimespan & Lifetime,const FString & Identifier)
```

AST · строки 39–58

```
41 Объявляет — TSharedPtr<FDTLSCertificate> Cert = CreateCert(Lifetime);
42 Если (Cert.IsValid() && !Identifier.IsEmpty())
44   Вызывает CertMap.Emplace(Identifier, Cert)
46   Ветка препроцессора — #if !UE_BUILD_SHIPPING
47     Объявляет — const bool bDebugFingerprints = (CVarDTLSDebugFingerprints.GetValueOnAnyThread() != 0);
49     Если (bDebugFingerprints)
51       Объявляет — FString DebugFilename = FString::Printf(TEXT("%s%s.bin"), *FPaths::ProjectLogDir(), *FPaths::MakeValidFileName(Identifier));
52       Вызывает FFileHelper::SaveArrayToFile(Cert->GetFingerprint(), *DebugFilename)
57 Возвращает Cert
```

<a id="sym-720168"></a>

## FDTLSCertStore::GetCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 60 · function

```
TSharedPtr<FDTLSCertificate> FDTLSCertStore::GetCert(const FString & Identifier) const
```

Возвращает результат CertMap.FindRef с аргументами Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает CertMap.FindRef(Identifier)
```

<a id="sym-720169"></a>

## FDTLSCertStore::ImportCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 65 · function

```
TSharedPtr<FDTLSCertificate> FDTLSCertStore::ImportCert(const FString & CertPath) const
```

AST · строки 65–75

```
67 Объявляет — TSharedRef<FDTLSCertificate> Cert = MakeShared<FDTLSCertificate>();
68 Если (Cert->ImportCertificate(CertPath))
70   Возвращает Cert
73 Вызывает UE_LOGF(LogDTLSHandler, Error, "ImportCert: Failed to import certificate")
74 Возвращает nullptr
```

<a id="sym-720170"></a>

## FDTLSCertStore::ImportCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 77 · function

```
TSharedPtr<FDTLSCertificate> FDTLSCertStore::ImportCert(const FString & CertPath,const FString & Identifier)
```

AST · строки 77–89

```
79 Объявляет — TSharedRef<FDTLSCertificate> Cert = MakeShared<FDTLSCertificate>();
80 Если (Cert->ImportCertificate(CertPath) && !Identifier.IsEmpty())
82   Вызывает CertMap.Emplace(Identifier, Cert)
84   Возвращает Cert
87 Вызывает UE_LOGF(LogDTLSHandler, Error, "ImportCert: Failed to import certificate")
88 Возвращает nullptr
```

<a id="sym-720171"></a>

## FDTLSCertStore::RemoveCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertStore.cpp, строка 91 · function

```
bool FDTLSCertStore::RemoveCert(const FString & Identifier)
```

AST · строки 91–94

```
93 Возвращает (CertMap.Remove(Identifier) != 0)
```

<a id="sym-720172"></a>

## FDTLSCertificate::FDTLSCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 26 · function

```
FDTLSCertificate::FDTLSCertificate()
```

AST · строки 26–30

```
27 Инициализирует — : PKey(nullptr) , Certificate(nullptr)
29 Пустое тело функции.
```

<a id="sym-720173"></a>

## FDTLSCertificate::~FDTLSCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 32 · function

```
FDTLSCertificate::~FDTLSCertificate()
```

Передаёт управление FreeCertificate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FreeCertificate()
```

<a id="sym-720174"></a>

## FDTLSCertificate::FreeCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 37 · function

```
void FDTLSCertificate::FreeCertificate()
```

AST · строки 37–52

```
39 Если (Certificate)
41   Вызывает X509_free(Certificate)
42   Записывает в Certificate значение nullptr
45 Если (PKey)
47   Вызывает EVP_PKEY_free(PKey)
48   Записывает в PKey значение nullptr
51 Вызывает Fingerprint.Reset()
```

<a id="sym-720175"></a>

## FDTLSCertificate::ExportCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 54 · function

```
bool FDTLSCertificate::ExportCertificate(const FString & CertPath)
```

AST · строки 54–94

```
56 Если (Certificate)
58   Если (!CertPath.IsEmpty())
60     Объявляет — BIO* CertificateBio = BIO_new(BIO_s_mem());
61     Вызывает PEM_write_bio_X509(CertificateBio, Certificate)
63     Объявляет — TArray<uint8> MemBuffer;
64     Объявляет — uint64 MemBufferSize = BIO_number_written(CertificateBio);
65     Вызывает MemBuffer.AddUninitialized(MemBufferSize)
67     Вызывает BIO_read(CertificateBio, MemBuffer.GetData(), MemBufferSize)
68     Вызывает BIO_free(CertificateBio)
69     Записывает в CertificateBio значение nullptr
71     Объявляет — TUniquePtr<FArchive> ExportAr(IFileManager::Get().CreateFileWriter(*CertPath));
73     Если (ExportAr.IsValid())
75       Вызывает ExportAr->Serialize(MemBuffer.GetData(), MemBuffer.Num())
76       Возвращает true
78     Иначе
80       Вызывает UE_LOGF(LogDTLSHandler, Error, "ExportCertificate: Unable to create file writer for: %ls", *CertPath)
83   Иначе
85     Вызывает UE_LOGF(LogDTLSHandler, Error, "ExportCertificate: Empty cert path")
88 Иначе
90   Вызывает UE_LOGF(LogDTLSHandler, Error, "ExportCertificate: Cert not valid")
93 Возвращает false
```

<a id="sym-720176"></a>

## FDTLSCertificate::ImportCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 96 · function

```
bool FDTLSCertificate::ImportCertificate(const FString & CertPath)
```

AST · строки 96–143

```
98 Если (Certificate == nullptr)
100   Если (!CertPath.IsEmpty())
102     Объявляет — TUniquePtr<FArchive> ImportAr(IFileManager::Get().CreateFileReader(*CertPath));
103     Если (ImportAr.IsValid())
105       Объявляет — const int64 MemBufferSize = ImportAr->TotalSize();
107       Объявляет — TArray<uint8> MemBuffer;
108       Вызывает MemBuffer.AddUninitialized(MemBufferSize + 1)
109       Вызывает ImportAr->Serialize(MemBuffer.GetData(), MemBufferSize)
110       Записывает в MemBuffer[MemBufferSize] значение '\0'
112       Объявляет — BIO* CertificateBio = BIO_new_mem_buf(MemBuffer.GetData(), -1);
113       Записывает в Certificate значение PEM_read_bio_X509(CertificateBio, nullptr, 0, nullptr)
115       Вызывает BIO_free(CertificateBio)
116       Записывает в CertificateBio значение nullptr
118       Если (Certificate)
120         Возвращает GenerateFingerprint()
122       Иначе
124         Вызывает UE_LOGF(LogDTLSHandler, Error, "ImportCertificate: Unable to read valid x509 certifcate")
127     Иначе
129       Вызывает UE_LOGF(LogDTLSHandler, Error, "ImportCertificate: Unable to create file reader for: %ls", *CertPath)
132   Иначе
134     Вызывает UE_LOGF(LogDTLSHandler, Error, "ImportCertificate: Empty cert path")
137 Иначе
139   Вызывает UE_LOGF(LogDTLSHandler, Error, "ImportCertificate: Cert already exists")
142 Возвращает false
```

<a id="sym-720177"></a>

## FDTLSCertificate::GenerateCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 145 · function

```
bool FDTLSCertificate::GenerateCertificate(const FTimespan & Lifetime)
```

AST с фрагментами · строки 145–221

```
147 Объявляет — bool bSuccess = false;
149 Операция — ON_SCOPE_EXIT { if (!bSuccess) { FreeCertificate(); } }
157 Вызывает check(!PKey && !Certificate)
159 Записывает в PKey значение EVP_PKEY_new()
160 Записывает в Certificate значение X509_new()
163 Объявляет — RSA* RSAKey = RSA_new();
166 Объявляет — BIGNUM* BigNum = BN_new();
167 Вызывает BN_set_word(BigNum, RSA_F4)
168 Вызывает RSA_generate_key_ex(RSAKey, 2048, BigNum, nullptr)
169 Вызывает BN_free(BigNum)
172 Вызывает EVP_PKEY_assign_RSA(PKey, RSAKey)
174 Вызывает X509_set_version(Certificate, 2)
176 Объявляет — ASN1_INTEGER* SerialNumber = ASN1_INTEGER_new();
179 Объявляет — BIGNUM* BigNumTemp = BN_new();
180 Вызывает BN_rand(BigNumTemp, 159, BN_RAND_TOP_ANY, BN_RAND_BOTTOM_ANY)
181 Вызывает BN_to_ASN1_INTEGER(BigNumTemp, SerialNumber)
182 Вызывает BN_free(BigNumTemp)
185 Объявляет — int32 ResultCode = X509_set_serialNumber(Certificate, SerialNumber);
186 Если (ResultCode == 0)
188   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to set serial number on cert: %d", ResultCode)
189   Возвращает bSuccess
192 Вызывает ASN1_INTEGER_free(SerialNumber)
194 Вызывает X509_gmtime_adj(X509_get_notBefore(Certificate), 0)
195 Вызывает X509_gmtime_adj(X509_get_notAfter(Certificate), (long)Lifetime.GetTotalSeconds())
197 Вызывает X509_set_pubkey(Certificate, PKey)
199 Объявляет — X509_NAME* SubjectName = X509_get_subject_name(Certificate);
201 Вызывает X509_NAME_add_entry_by_txt(SubjectName, "C", MBSTRING_ASC, (unsigned char *)"US", -1, -1, 0)
202 Вызывает X509_NAME_add_entry_by_txt(SubjectName, "CN", MBSTRING_ASC, (unsigned char *)"Unreal Engine", -1, -1, 0)
204 Записывает в ResultCode значение X509_set_issuer_name(Certificate, SubjectName)
205 Если (ResultCode == 0)
207   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to set issuer name")
208   Возвращает bSuccess
211 Записывает в ResultCode значение X509_sign(Certificate, PKey, EVP_sha256())
212 Если (ResultCode <= 0)
214   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to sign cert: %d", ResultCode)
215   Возвращает bSuccess
218 Записывает в bSuccess значение GenerateFingerprint()
220 Возвращает bSuccess
```

<a id="sym-720178"></a>

## FDTLSCertificate::GenerateFingerprint

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSCertificate.cpp, строка 223 · function

```
bool FDTLSCertificate::GenerateFingerprint()
```

AST · строки 223–237

```
225 Вызывает Fingerprint.Reset()
227 Объявляет — uint32 HashLen = FDTLSFingerprint::Length;
229 Объявляет — int32 ResultCode = X509_digest(Certificate, EVP_sha256(), Fingerprint.Data, &HashLen);
230 Если (ResultCode <= 0)
232   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to hash cert: %d", ResultCode)
233   Возвращает false
236 Возвращает true
```

<a id="sym-720179"></a>

## LexToString

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 33 · function

```
const TCHAR * LexToString(EDTLSContextType ContextType)
```

AST · строки 33–44

```
35 Выбор ветви — switch (ContextType)
37   Ветка EDTLSContextType::Server
38     Возвращает TEXT("Server")
39   Ветка EDTLSContextType::Client
40     Возвращает TEXT("Client")
41   Ветка default
42     Возвращает TEXT("Unknown")
```

<a id="sym-720180"></a>

## DTLSTimerCallback

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 46 · function

```
unsigned int DTLSTimerCallback(SSL * SSlPtr,unsigned int TimerInUS)
```

AST · строки 46–49

```
48 Возвращает DTLSContext::CVarHandshakeRetry.GetValueOnAnyThread() * 1000
```

<a id="sym-720181"></a>

## DTLSCertVerifyCallback

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 51 · function

```
int DTLSCertVerifyCallback(X509_STORE_CTX * Context,void * UserData)
```

AST · строки 51–135

```
53 Объявляет — FDTLSContext* DTLSContext = static_cast<FDTLSContext*>(UserData);
55 Объявляет — X509* RemoteCert = X509_STORE_CTX_get0_cert(Context);
56 Если (RemoteCert)
58   Объявляет — int32 CmpTimeResult = X509_cmp_current_time(X509_get_notBefore(RemoteCert));
59   Если (CmpTimeResult >= 0)
61     Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Remote certificate times are not valid.")
62     Возвращает 0
65   Записывает в CmpTimeResult значение X509_cmp_current_time(X509_get_notAfter(RemoteCert))
66   Если (CmpTimeResult <= 0)
68     Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Remote certificate times are not valid.")
69     Возвращает 0
73   Объявляет — X509_NAME* IssuerName = X509_get_issuer_name(RemoteCert);
74   Объявляет — X509_NAME* SubjectName = X509_get_subject_name(RemoteCert);
76   Если (X509_NAME_cmp(IssuerName, SubjectName) != 0)
78     Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Remote certificate is not self signed.")
79     Возвращает 0
83   Если (DTLSContext && (DTLSContext->GetContextType() == EDTLSContextType::Client))
86     Объявляет — FDTLSFingerprint Fingerprint;
87     Объявляет — uint32 HashLen = FDTLSFingerprint::Length;
89     Объявляет — int32 ResultCode = X509_digest(RemoteCert, EVP_sha256(), Fingerprint.Data, &HashLen);
90     Если (ResultCode <= 0)
92       Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Unable to compute fingerprint")
93       Возвращает 0
96     Если (SSL* SSLPtr = static_cast<SSL*>(X509_STORE_CTX_get_ex_data(Context, SSL_get_ex_data_X509_STORE_CTX_idx())))
98       Если (const FDTLSHandlerComponent* Handler = static_cast<FDTLSHandlerComponent*>(SSL_get_app_data(SSLPtr)))
100         Если (const FDTLSFingerprint* RemoteFingerprint = Handler->GetRemoteFingerprint())
102           Если (FMemory::Memcmp(Fingerprint.Data, RemoteFingerprint->Data, HashLen) != 0)
104             Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Fingerprint validation failure")
105             Возвращает 0
108         Иначе
110           Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Unable to retrieve remote fingerprint")
111           Возвращает 0
114       Иначе
116         Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Unable to retrieve handler")
117         Возвращает 0
120     Иначе
122       Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Unable to retrieve ssl context")
123       Возвращает 0
127 Иначе
129   Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSCertVerifyCallback: Unable to retrieve remote cert")
130   Возвращает 1
133 Вызывает UE_LOGF(LogDTLSHandler, Log, "DTLSCertVerifyCallback: Verified")
134 Возвращает 1
```

<a id="sym-720182"></a>

## DTLSInfoCallback

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 137 · function

```
void DTLSInfoCallback(const SSL * SSLPtr,int InfoType,int Value)
```

AST · строки 137–145

```
139 Вызывает UE_LOGF(LogDTLSHandler, Verbose, "SSL Info State: %ls", ANSI_TO_TCHAR(SSL_state_string_long(SSLPtr)))
141 Если (InfoType & SSL_CB_ALERT)
143   Вызывает UE_LOGF(LogDTLSHandler, Warning, "    Alert: %ls Desc: %ls", ANSI_TO_TCHAR(SSL_alert_type_string_long(Value)), ANSI_TO_TCHAR(SSL_alert_desc_string_long(Value)))
```

<a id="sym-720183"></a>

## DTLSPSKClientCallback

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 147 · function

```
unsigned int DTLSPSKClientCallback(SSL * SSLPtr,const char * Hint,char * Identity,unsigned int MaxIdentityLength,unsigned char * PSK,unsigned int MaxPSKLength)
```

AST · строки 147–183

```
149 Если (FDTLSHandlerComponent* Handler = static_cast<FDTLSHandlerComponent*>(SSL_get_app_data(SSLPtr)))
151   Если (const FDTLSPreSharedKey* PreSharedKey = Handler->GetPreSharedKey())
153     Объявляет — const FString& PSKIdentity = PreSharedKey->GetIdentity();
154     Если (!PSKIdentity.IsEmpty())
156       Объявляет — auto IdentityAnsi = StringCast<ANSICHAR>(*PSKIdentity);
157       Объявляет — int32 IdentityLen = FCStringAnsi::Strlen(IdentityAnsi.Get()) + 1;
159       Вызывает check(IdentityLen <= (int32)MaxIdentityLength)
160       Вызывает FCStringAnsi::Strncpy(Identity, IdentityAnsi.Get(), IdentityLen)
163     Объявляет — TArrayView<const uint8> KeyView = PreSharedKey->GetKey();
165     Вызывает check(KeyView.Num() <= (int32)MaxPSKLength)
166     Вызывает FMemory::Memcpy(PSK, KeyView.GetData(), KeyView.Num())
168     Вызывает UE_LOGF(LogDTLSHandler, Log, "DTLSPSKClientCallback: Key successfully set, Identity: %ls", ANSI_TO_TCHAR(Identity))
170     Возвращает KeyView.Num()
172   Иначе
174     Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSPSKClientCallback:  Invalid key")
177 Иначе
179   Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSPSKClientCallback:  Invalid owner")
182 Возвращает 0
```

<a id="sym-720184"></a>

## DTLSPSKServerCallback

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 185 · function

```
unsigned int DTLSPSKServerCallback(SSL * SSLPtr,const char * Identity,unsigned char * PSK,unsigned int MaxPSKLength)
```

AST · строки 185–224

```
187 Если (FDTLSHandlerComponent* Handler = static_cast<FDTLSHandlerComponent*>(SSL_get_app_data(SSLPtr)))
189   Если (const FDTLSPreSharedKey* PreSharedKey = Handler->GetPreSharedKey())
191     Объявляет — const FString& PSKIdentity = PreSharedKey->GetIdentity();
193     Если (!PSKIdentity.IsEmpty() && Identity)
195       Объявляет — auto IdentityAnsi = StringCast<ANSICHAR>(*PSKIdentity);
197       Если (FCStringAnsi::Strcmp(Identity, IdentityAnsi.Get()) != 0)
199         Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSPSKServerCallback: Unexpected identity: %ls Expected: %ls", ANSI_TO_TCHAR(Identity), *PSKIdentity)
200         Возвращает 0
204     Объявляет — TArrayView<const uint8> KeyView = PreSharedKey->GetKey();
206     Вызывает check(KeyView.Num() <= (int32)MaxPSKLength)
207     Вызывает FMemory::Memcpy(PSK, KeyView.GetData(), KeyView.Num())
209     Вызывает UE_LOGF(LogDTLSHandler, Log, "DTLSPSKServerCallback: Key successfully set")
211     Возвращает KeyView.Num()
213   Иначе
215     Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSPSKServerCallback:  Invalid key")
218 Иначе
220   Вызывает UE_LOGF(LogDTLSHandler, Error, "DTLSPSKServerCallback:  Invalid owner")
223 Возвращает 0
```

<a id="sym-720185"></a>

## FMTUFilter::Create

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 226 · function

```
int FMTUFilter::Create(BIO * BIOPtr)
```

AST · строки 226–235

```
228 Объявляет — FMTUFilter* MTUFilter = new FMTUFilter();
230 Вызывает BIO_set_init(BIOPtr, 1)
231 Вызывает BIO_set_data(BIOPtr, MTUFilter)
232 Вызывает BIO_set_flags(BIOPtr, 0)
234 Возвращает 1
```

<a id="sym-720186"></a>

## FMTUFilter::Destroy

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 237 · function

```
int FMTUFilter::Destroy(BIO * BIOPtr)
```

AST · строки 237–255

```
239 Если (BIOPtr == nullptr)
241   Возвращает 0
244 Объявляет — FMTUFilter* MTUFilter = static_cast<FMTUFilter*>(BIO_get_data(BIOPtr));
245 Если (MTUFilter != nullptr)
247   Операция — delete MTUFilter
250 Вызывает BIO_set_data(BIOPtr, nullptr)
251 Вызывает BIO_set_init(BIOPtr, 0)
252 Вызывает BIO_set_flags(BIOPtr, 0)
254 Возвращает 1
```

<a id="sym-720187"></a>

## FMTUFilter::Write

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 257 · function

```
int FMTUFilter::Write(BIO * BIOPtr,const char * Data,int DataLen)
```

AST · строки 257–270

```
259 Вызывает check(IsInGameThread())
261 Объявляет — int WriteResult = BIO_write(BIO_next(BIOPtr), Data, DataLen);
263 Объявляет — FMTUFilter* MTUFilter = static_cast<FMTUFilter*>(BIO_get_data(BIOPtr));
264 Если (MTUFilter != nullptr)
266   Вызывает MTUFilter->FragmentSizes.Add(WriteResult)
269 Возвращает WriteResult
```

<a id="sym-720188"></a>

## FMTUFilter::Ctrl

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 272 · function

```
long FMTUFilter::Ctrl(BIO * BIOPtr,int CtrlCommand,long,void *)
```

AST · строки 272–309

```
274 Вызывает check(IsInGameThread())
276 Объявляет — FMTUFilter* MTUFilter = static_cast<FMTUFilter*>(BIO_get_data(BIOPtr));
278 Выбор ветви — switch (CtrlCommand)
280   Ветка BIO_CTRL_FLUSH
281     Возвращает 1
282   Ветка BIO_CTRL_DGRAM_QUERY_MTU
283     Вызывает ensureMsgf(0, TEXT("Filter BIO received an MTU query, this should have been disabled on the context."))
284     Возвращает 0
285   Ветка BIO_CTRL_DGRAM_GET_MTU_OVERHEAD
286     Возвращает 0
287   Ветка BIO_CTRL_WPENDING
288     Возвращает 0
289   Ветка BIO_CTRL_PENDING
291     Если (MTUFilter == nullptr || MTUFilter->FragmentSizes.Num() == 0)
293       Возвращает 0
296     Объявляет — long FragmentSize = MTUFilter->FragmentSizes[0];
297     Вызывает MTUFilter->FragmentSizes.RemoveAt(0)
298     Возвращает FragmentSize
300   Ветка BIO_CTRL_PUSH
301   Ветка BIO_CTRL_POP
302     Возвращает 0
303   Ветка default
304     Вызывает UE_LOGF(LogDTLSHandler, Warning, "FMTUFilter::Ctrl Unhandled command: %d", CtrlCommand)
305     Выходит из ближайшего цикла или switch — break;
308 Возвращает 0
```

<a id="sym-720189"></a>

## FDTLSContext::FDTLSContext

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 311 · function

```
FDTLSContext::FDTLSContext(EDTLSContextType InContextType)
```

AST · строки 311–319

```
312 Инициализирует — : ContextType(InContextType) , SSLContext(nullptr) , SSLPtr(nullptr) , InBIO(nullptr) , OutBIO(nullptr) , MTUFilterMethod(nullptr)
318 Пустое тело функции.
```

<a id="sym-720190"></a>

## FDTLSContext::~FDTLSContext

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 321 · function

```
FDTLSContext::~FDTLSContext()
```

AST · строки 321–339

```
323 Если (MTUFilterMethod)
325   Вызывает BIO_meth_free(MTUFilterMethod)
330 Если (SSLPtr)
332   Вызывает SSL_free(SSLPtr)
335 Если (SSLContext)
337   Вызывает SSL_CTX_free(SSLContext)
```

<a id="sym-720191"></a>

## FDTLSContext::Initialize

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 341 · function

```
bool FDTLSContext::Initialize(const int32 MaxPacketSize,const FString & CertId,FDTLSHandlerComponent * Handler)
```

AST · строки 341–456

```
343 Записывает в SSLContext значение SSL_CTX_new(DTLS_method())
344 Если (!SSLContext)
346   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to create SSL context.")
347   Возвращает false
350 Вызывает SSL_CTX_set_min_proto_version(SSLContext, DTLS1_2_VERSION)
352 Вызывает FSslModule::Get().GetCertificateManager().AddCertificatesToSslContext(SSLContext)
354 Объявляет — const bool bPreSharedKeys = (CVarPreSharedKeys.GetValueOnAnyThread() != 0);
356 Объявляет — const char* CipherList = bPreSharedKeys ? DTLSContext::CipherListPSK : DTLSContext::CipherListCert;
358 Объявляет — int32 Result = SSL_CTX_set_cipher_list(SSLContext, CipherList);
359 Если (Result == 0)
361   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to set cipher list on SSL context: %d", Result)
362   Возвращает false
365 Вызывает SSL_CTX_set_app_data(SSLContext, this)
367 Вызывает SSL_CTX_set_mode(SSLContext, SSL_MODE_AUTO_RETRY)
369 Вызывает SSL_CTX_set_options(SSLContext, SSL_OP_NO_QUERY_MTU)
370 Вызывает SSL_CTX_set_options(SSLContext, SSL_OP_CIPHER_SERVER_PREFERENCE)
372 Если (bPreSharedKeys)
374   Вызывает SSL_CTX_set_psk_client_callback(SSLContext, DTLSPSKClientCallback)
375   Вызывает SSL_CTX_set_psk_server_callback(SSLContext, DTLSPSKServerCallback)
377 Иначе
379   Вызывает SSL_CTX_set_verify(SSLContext, SSL_VERIFY_PEER | SSL_VERIFY_FAIL_IF_NO_PEER_CERT, nullptr)
380   Вызывает SSL_CTX_set_cert_verify_callback(SSLContext, DTLSCertVerifyCallback, this)
382   Если (!CertId.IsEmpty())
384     Записывает в Cert значение FDTLSCertStore::Get().GetCert(CertId)
386   Иначе
388     Вызывает UE_LOGF(LogDTLSHandler, Warning, "Empty certificate identifier")
390     Объявляет — FTimespan Lifetime = FTimespan::FromSeconds(DTLSContext::CVarCertLifetime.GetValueOnAnyThread());
392     Записывает в Cert значение FDTLSCertStore::Get().CreateCert(Lifetime)
395   Если (Cert.IsValid())
397     Вызывает SSL_CTX_use_certificate(SSLContext, Cert->GetCertificate())
398     Вызывает SSL_CTX_use_PrivateKey(SSLContext, Cert->GetPKey())
400     Записывает в Result значение SSL_CTX_check_private_key(SSLContext)
401     Если (Result != 1)
403       Вызывает UE_LOGF(LogDTLSHandler, Error, "Private key check failed: %d", Result)
404       Возвращает false
407   Иначе
409     Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to retrieve certificate")
410     Возвращает false
414 Записывает в SSLPtr значение SSL_new(SSLContext)
415 Если (!SSLPtr)
417   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to create SSL session.")
418   Возвращает false
421 Вызывает SSL_set_app_data(SSLPtr, Handler)
422 Вызывает SSL_set_info_callback(SSLPtr, DTLSInfoCallback)
423 Вызывает SSL_set_mtu(SSLPtr, MaxPacketSize)
425 Записывает в MTUFilterMethod значение BIO_meth_new(BIO_TYPE_FILTER, "MTUFilter")
426 Если (!MTUFilterMethod)
428   Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to create SSL MTU filter.")
429   Возвращает false
432 Вызывает BIO_meth_set_create(MTUFilterMethod, &FMTUFilter::Create)
433 Вызывает BIO_meth_set_destroy(MTUFilterMethod, &FMTUFilter::Destroy)
434 Вызывает BIO_meth_set_write(MTUFilterMethod, &FMTUFilter::Write)
435 Вызывает BIO_meth_set_ctrl(MTUFilterMethod, &FMTUFilter::Ctrl)
437 Записывает в InBIO значение BIO_new(BIO_s_mem())
438 Записывает в OutBIO значение BIO_new(BIO_s_mem())
439 Записывает в FilterBIO значение BIO_new(MTUFilterMethod)
441 Вызывает BIO_push(FilterBIO, OutBIO)
442 Вызывает SSL_set_bio(SSLPtr, InBIO, FilterBIO)
444 Если (ContextType == EDTLSContextType::Server)
446   Вызывает SSL_set_accept_state(SSLPtr)
448 Иначе
450   Вызывает SSL_set_connect_state(SSLPtr)
453 Вызывает DTLS_set_timer_cb(SSLPtr, DTLSTimerCallback)
455 Возвращает true
```

<a id="sym-720192"></a>

## FDTLSContext::IsHandshakeComplete

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSContext.cpp, строка 458 · function

```
bool FDTLSContext::IsHandshakeComplete() const
```

AST · строки 458–461

```
460 Возвращает (SSLPtr != nullptr) && SSL_is_init_finished(SSLPtr)
```

<a id="sym-720193"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogDTLSHandler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-720194"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 31 · function

```
IMPLEMENT_MODULE(FDTLSHandlerComponentModule,DTLSHandlerComponent)
```

Границы Ctags · строки 31–46

```
35 Вызывает FPacketHandlerComponentModuleInterface::StartupModule()
37 Ветка препроцессора — #if WITH_SSL
38   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
39   Если (!SslModule.GetSslManager().InitializeSsl())
41     Вызывает SSL_library_init()
42     Вызывает SSL_load_error_strings()
43     Вызывает OpenSSL_add_all_algorithms()
```

<a id="sym-720195"></a>

## FDTLSHandlerComponentModule::ShutdownModule

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 48 · function

```
void FDTLSHandlerComponentModule::ShutdownModule()
```

AST · строки 48–56

```
50 Ветка препроцессора — #if WITH_SSL
51   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
52   Вызывает SslModule.GetSslManager().ShutdownSsl()
55 Вызывает FPacketHandlerComponentModuleInterface::ShutdownModule()
```

<a id="sym-720196"></a>

## FDTLSHandlerComponentModule::CreateComponentInstance

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 58 · function

```
TSharedPtr<HandlerComponent> FDTLSHandlerComponentModule::CreateComponentInstance(FString & Options)
```

AST · строки 58–67

```
60 Ветка препроцессора — #if WITH_SSL
61   Объявляет — TSharedRef<HandlerComponent> ReturnVal = MakeShared<FDTLSHandlerComponent>();
63   Возвращает ReturnVal
64   Ветка препроцессора — #else
65     Возвращает nullptr
```

<a id="sym-720197"></a>

## FDTLSHandlerComponent::FDTLSHandlerComponent

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 70 · function

```
FDTLSHandlerComponent::FDTLSHandlerComponent()
```

AST · строки 70–75

```
71 Инициализирует — : FEncryptionComponent(FName(TEXT("DTLSHandlerComponent"))) , InternalState(EDTLSHandlerState::Unencrypted) , bPendingHandshakeData(false)
74 Пустое тело функции.
```

<a id="sym-720198"></a>

## FDTLSHandlerComponent::~FDTLSHandlerComponent

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 77 · function

```
FDTLSHandlerComponent::~FDTLSHandlerComponent()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-720199"></a>

## FDTLSHandlerComponent::SetEncryptionData

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 81 · function

```
void FDTLSHandlerComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

AST · строки 81–109

```
83 Объявляет — const bool bPreSharedKeys = (CVarPreSharedKeys.GetValueOnAnyThread() != 0);
85 Если (bPreSharedKeys)
87   Записывает в PreSharedKey значение MakeUnique<FDTLSPreSharedKey>()
88   Вызывает PreSharedKey->SetPreSharedKey(EncryptionData.Key)
89   Вызывает PreSharedKey->SetIdentity(EncryptionData.Identifier)
91 Иначе
93   Записывает в CertId значение EncryptionData.Identifier
95   Если (Handler->Mode == UE::Handler::Mode::Client)
97     Записывает в RemoteFingerprint значение MakeUnique<FDTLSFingerprint>()
99     Если (EncryptionData.Fingerprint.Num() == FDTLSFingerprint::Length)
101       Вызывает FMemory::Memcpy(RemoteFingerprint->Data, EncryptionData.Fingerprint.GetData(), EncryptionData.Fingerprint.Num())
103     Иначе
105       Вызывает UE_LOGF(LogDTLSHandler, Error, "SetEncryptionData: Invalid fingerprint size: got %d expected %d", EncryptionData.Fingerprint.Num(), FDTLSFingerprint::Length)
```

<a id="sym-720200"></a>

## FDTLSHandlerComponent::EnableEncryption

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 111 · function

```
void FDTLSHandlerComponent::EnableEncryption()
```

AST · строки 111–143

```
113 Объявляет — EDTLSContextType ContextType = (Handler->Mode == UE::Handler::Mode::Server) ? EDTLSContextType::Server : EDTLSContextType::Client;
115 Вызывает UE_LOGF(LogDTLSHandler, Log, "EnableEncryption: %ls", LexToString(ContextType))
117 Записывает в DTLSContext значение MakeUnique<FDTLSContext>(ContextType)
118 Если (DTLSContext.IsValid())
120   Вызывает check(Handler)
122   Объявляет — const int32 MaxPacketSize = (MaxOutgoingBits - GetReservedPacketBits()) / 8;
124   Если (DTLSContext->Initialize(MaxPacketSize, CertId, this))
128     Если (ContextType == EDTLSContextType::Client)
130       Записывает в InternalState значение EDTLSHandlerState::Handshaking
133   Иначе
135     Вызывает UE_LOGF(LogDTLSHandler, Error, "EnableEncryption: Failed to initialize context.")
136     Вызывает DTLSContext.Reset()
139 Иначе
141   Вызывает UE_LOGF(LogDTLSHandler, Error, "EnableEncryption: Invalid context.")
```

<a id="sym-720201"></a>

## FDTLSHandlerComponent::DisableEncryption

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 145 · function

```
void FDTLSHandlerComponent::DisableEncryption()
```

AST · строки 145–150

```
147 Вызывает UE_LOGF(LogDTLSHandler, Log, "DisableEncryption")
149 Вызывает DTLSContext.Reset()
```

<a id="sym-720202"></a>

## FDTLSHandlerComponent::IsEncryptionEnabled

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 152 · function

```
bool FDTLSHandlerComponent::IsEncryptionEnabled() const
```

Возвращает результат DTLSContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает DTLSContext.IsValid()
```

<a id="sym-720203"></a>

## FDTLSHandlerComponent::Initialize

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 157 · function

```
void FDTLSHandlerComponent::Initialize()
```

AST · строки 157–162

```
159 Вызывает SetActive(true)
160 Вызывает SetState(UE::Handler::Component::State::Initialized)
161 Вызывает Initialized()
```

<a id="sym-720204"></a>

## FDTLSHandlerComponent::IsValid

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 164 · function

```
bool FDTLSHandlerComponent::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–167

```
166 Возвращает true
```

<a id="sym-720205"></a>

## FDTLSHandlerComponent::Incoming

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 169 · function

```
void FDTLSHandlerComponent::Incoming(FBitReader & Packet)
```

AST · строки 169–290

```
171 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler DTLS Decrypt"), STAT_PacketHandler_DTLS_Decrypt, STATGROUP_Net)
174 Если (Packet.ReadBit() != 0)
176   Если (DTLSContext.IsValid())
178     Объявляет — const int32 HandshakeBit = Packet.ReadBit();
179     Объявляет — const int32 PayloadBytes = Packet.GetBytesLeft();
181     Если (PayloadBytes > 0 && PayloadBytes <= sizeof(TempBuffer))
183       Записывает в TempBuffer[PayloadBytes - 1] значение 0
185     Иначе
187       Вызывает UE_LOGF(LogDTLSHandler, Log, "FDTLSHandlerComponent::Incoming: invalid payload size")
188       Вызывает Packet.SetError()
189       Завершает вызов без значения
192     Вызывает Packet.SerializeBits(TempBuffer, Packet.GetBitsLeft())
194     Если (HandshakeBit == 1)
197       Объявляет — const int32 BytesWritten = BIO_write(DTLSContext->GetInBIO(), TempBuffer, PayloadBytes);
198       Если (BytesWritten != PayloadBytes)
200         Вызывает UE_LOGF(LogDTLSHandler, Warning, "Failed to write entire incoming packet to input BIO: %d / %d", BytesWritten, PayloadBytes)
201         Вызывает Packet.SetError()
202         Завершает вызов без значения
205       Если (InternalState == EDTLSHandlerState::Unencrypted)
208         Вызывает check(Handler->Mode == UE::Handler::Mode::Server)
209         Записывает в InternalState значение EDTLSHandlerState::Handshaking
212       Если (InternalState != EDTLSHandlerState::Handshaking)
214         Записывает в bPendingHandshakeData значение true
217     Иначе
219       Если (InternalState == EDTLSHandlerState::Handshaking)
221         Вызывает UE_LOGF(LogDTLSHandler, Verbose, "Ignoring non-handshake packet while handshake is still in progress.")
222         Вызывает Packet.SetData(nullptr, 0)
223         Завершает вызов без значения
225       Иначе
225         Если (InternalState == EDTLSHandlerState::Encrypted)
227           Объявляет — const int32 BytesWritten = BIO_write(DTLSContext->GetInBIO(), TempBuffer, PayloadBytes);
228           Если (BytesWritten == PayloadBytes)
230             Объявляет — const int32 BytesRead = SSL_read(DTLSContext->GetSSLPtr(), TempBuffer, sizeof(TempBuffer));
231             Если (BytesRead > 0)
234               Объявляет — uint8 LastByte = TempBuffer[BytesRead - 1];
235               Если (LastByte != 0)
237                 Объявляет — int32 BitSize = (BytesRead * 8) - 1;
240                 Цикл с условием — while (!(LastByte & 0x80))
242                   Обновляет LastByte операцией *= с 2
243                   Операция — BitSize--
246                 Вызывает Packet.SetData(TempBuffer, BitSize)
248               Иначе
250                 Вызывает UE_LOGF(LogTemp, Log, "DTLS Error")
251                 Вызывает Packet.SetError()
254             Иначе
256               Объявляет — int32 SSLError = SSL_get_error(DTLSContext->GetSSLPtr(), BytesRead);
258               Если (SSLError == SSL_ERROR_WANT_READ)
260                 Вызывает UE_LOGF(LogDTLSHandler, Verbose, "Ignoring non-handshake packet due to pending handshake data.")
261                 Вызывает Packet.SetData(nullptr, 0)
262                 Завершает вызов без значения
264               Иначе
266                 Вызывает UE_LOGF(LogDTLSHandler, Error, "SSL_read error: %d", SSLError)
267                 Вызывает Packet.SetError()
271           Иначе
273             Вызывает UE_LOGF(LogDTLSHandler, Error, "Failed to write entire incoming packet to input BIO: %d / %d", BytesWritten, PayloadBytes)
274             Вызывает Packet.SetError()
277         Иначе
279           Вызывает UE_LOGF(LogDTLSHandler, Error, "Attempted to process packet with handler in invalid state")
280           Вызывает Packet.SetError()
284   Иначе
286     Вызывает UE_LOGF(LogDTLSHandler, Verbose, "Ignoring encrypted packet before handler has been enabled.")
287     Вызывает Packet.SetData(nullptr, 0)
```

<a id="sym-720206"></a>

## FDTLSHandlerComponent::DoHandshake

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 292 · function

```
void FDTLSHandlerComponent::DoHandshake()
```

AST · строки 292–383

```
294 Объявляет — SSL* SSLPtr = DTLSContext->GetSSLPtr();
296 Объявляет — const int32 HandshakeResult = SSL_do_handshake(SSLPtr);
297 Если (HandshakeResult == 0)
299   Вызывает LogError(TEXT("SSL_do_handshake"), HandshakeResult)
300   Вызывает DTLSContext.Reset()
301   Завершает вызов без значения
303 Иначе
303   Если (HandshakeResult < 0)
305     Объявляет — int SSLError = SSL_get_error(SSLPtr, HandshakeResult);
307     Если (SSLError != SSL_ERROR_NONE && SSLError != SSL_ERROR_WANT_READ && SSLError != SSL_ERROR_WANT_WRITE)
309       Вызывает UE_LOGF(LogDTLSHandler, Error, "DoHandshake:  Handshaking failed with result: %d error: %d", HandshakeResult, SSLError)
310       Вызывает DTLSContext.Reset()
311       Завершает вызов без значения
315 Объявляет — struct FDTLSTimeout { long sec; long usec; } TimeLeft;
321 Объявляет — const int32 GetTimeoutResult = DTLSv1_get_timeout(SSLPtr, &TimeLeft);
322 Если (GetTimeoutResult != 0)
324   Вызывает UE_LOGF(LogDTLSHandler, VeryVerbose, "DoHandshake:  Timeout: %ld / %ld", TimeLeft.sec, TimeLeft.usec)
326   Если (TimeLeft.sec <= 0 && TimeLeft.usec <= 0)
328     Вызывает UE_LOGF(LogDTLSHandler, Log, "DoHandshake:  Handshaking timeout occurred, retrying.")
330     Объявляет — const int32 HandleTimeoutResult = DTLSv1_handle_timeout(SSLPtr);
331     Если (HandleTimeoutResult < 0)
333       Вызывает LogError(TEXT("DTLSv1_handle_timeout"), HandleTimeoutResult)
334       Вызывает DTLSContext.Reset()
335       Завершает вызов без значения
340 Объявляет — int32 Pending = BIO_ctrl_pending(DTLSContext->GetFilterBIO());
341 Цикл с условием — while (Pending > 0)
343   Если (Pending <= sizeof(TempBuffer))
345     Объявляет — const int32 BytesRead = BIO_read(DTLSContext->GetOutBIO(), TempBuffer, Pending);
346     Если (BytesRead > 0)
348       Если (BytesRead == Pending)
350         Объявляет — FBitWriter OutPacket(0, true);
351         Вызывает OutPacket.WriteBit(1)
352         Вызывает OutPacket.WriteBit(1)
353         Вызывает OutPacket.SerializeBits(TempBuffer, BytesRead * 8)
355         Вызывает UE_LOGF(LogDTLSHandler, Verbose, "DoHandshake:  Sending handshake packet: %d bytes", BytesRead)
358         Объявляет — FOutPacketTraits Traits;
359         Вызывает Handler->SendHandlerPacket(this, OutPacket, Traits)
361       Иначе
363         Вызывает DTLSContext.Reset()
364         Вызывает UE_LOGF(LogDTLSHandler, Error, "Unexpected value from BIO_read: Read: %d Pending: %d", BytesRead, Pending)
365         Завершает вызов без значения
368     Иначе
370       Вызывает UE_LOGF(LogDTLSHandler, Error, "BIO_read error: %d", BytesRead)
371       Завершает вызов без значения
374   Иначе
376     Вызывает DTLSContext.Reset()
377     Вызывает UE_LOGF(LogDTLSHandler, Error, "BIO_ctrl_pending returned value out of range: %d", Pending)
378     Завершает вызов без значения
381   Записывает в Pending значение BIO_ctrl_pending(DTLSContext->GetFilterBIO())
```

<a id="sym-720207"></a>

## FDTLSHandlerComponent::TickHandshake

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 385 · function

```
void FDTLSHandlerComponent::TickHandshake()
```

AST · строки 385–406

```
387 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler DTLS Handshake"), STAT_PacketHandler_DTLS_Handshake, STATGROUP_Net)
389 Если ((InternalState == EDTLSHandlerState::Handshaking) || bPendingHandshakeData)
392   Если (DTLSContext.IsValid())
394     Вызывает DoHandshake()
398   Если (DTLSContext.IsValid() && DTLSContext->IsHandshakeComplete() && (InternalState == EDTLSHandlerState::Handshaking))
400     Записывает в InternalState значение EDTLSHandlerState::Encrypted
401     Вызывает UE_LOGF(LogDTLSHandler, Log, "UpdateHandshake:  Handshaking completed")
404   Записывает в bPendingHandshakeData значение false
```

<a id="sym-720208"></a>

## FDTLSHandlerComponent::Outgoing

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 408 · function

```
void FDTLSHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 408–497

```
410 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("PacketHandler DTLS Encrypt"), STAT_PacketHandler_DTLS_Encrypt, STATGROUP_Net)
412 Объявляет — const bool bEncryptionEnabled = (InternalState != EDTLSHandlerState::Unencrypted);
414 Объявляет — FBitWriter NewPacket(Packet.GetNumBits() + 2, true);
415 Вызывает NewPacket.WriteBit(bEncryptionEnabled ? 1 : 0)
417 Если (bEncryptionEnabled)
419   Если (DTLSContext.IsValid())
421     Если (InternalState == EDTLSHandlerState::Encrypted)
423       Вызывает NewPacket.WriteBit(0)
426       Вызывает Packet.WriteBit(1)
428       Объявляет — const int32 BytesWritten = SSL_write(DTLSContext->GetSSLPtr(), Packet.GetData(), Packet.GetNumBytes());
429       Если (BytesWritten <= 0)
431         Вызывает LogError(TEXT("SSL_write"), BytesWritten)
432         Вызывает Packet.SetError()
433         Завершает вызов без значения
435       Иначе
435         Если (BytesWritten != Packet.GetNumBytes())
437           Вызывает UE_LOGF(LogDTLSHandler, Warning, "Failed to write entire outgoing packet to SSL: %d / %lld", BytesWritten, Packet.GetNumBytes())
438           Вызывает Packet.SetError()
439           Завершает вызов без значения
442       Объявляет — int32 Pending = BIO_ctrl_pending(DTLSContext->GetFilterBIO());
443       Если (Pending > 0)
445         Если (Pending <= sizeof(TempBuffer))
447           Объявляет — const int32 BytesRead = BIO_read(DTLSContext->GetOutBIO(), TempBuffer, Pending);
448           Если (ensure(BytesRead == Pending))
450             Вызывает NewPacket.SerializeBits(TempBuffer, BytesRead * 8)
452           Иначе
454             Вызывает UE_LOGF(LogDTLSHandler, Error, "BIO_read error: %d", BytesRead)
455             Вызывает Packet.SetError()
458         Иначе
460           Вызывает UE_LOGF(LogDTLSHandler, Error, "BIO_ctrl_pending returned value out of range: %d", Pending)
461           Вызывает Packet.SetError()
464       Иначе
466         Вызывает UE_LOGF(LogDTLSHandler, Error, "BIO_ctrl_pending error: %d", Pending)
467         Вызывает Packet.SetError()
470     Иначе
470       Если (InternalState == EDTLSHandlerState::Handshaking)
472         Вызывает UE_LOGF(LogDTLSHandler, Verbose, "Attempted to send packet during handshaking, dropping.")
473         Вызывает Packet.Reset()
474         Завершает вызов без значения
476       Иначе
478         Вызывает UE_LOGF(LogDTLSHandler, Log, "Attempted to send packet while handler was in invalid state")
479         Вызывает Packet.SetError()
482   Иначе
484     Вызывает UE_LOGF(LogDTLSHandler, Verbose, "Outgoing: Invalid DTLS context.")
485     Вызывает Packet.SetError()
488 Иначе
490   Вызывает NewPacket.SerializeBits(Packet.GetData(), Packet.GetNumBits())
493 Если (!Packet.IsError())
495   Записывает в Packet значение MoveTemp(NewPacket)
```

<a id="sym-720209"></a>

## FDTLSHandlerComponent::Tick

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 499 · function

```
void FDTLSHandlerComponent::Tick(float DeltaTime)
```

Передаёт управление TickHandshake без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает TickHandshake()
```

<a id="sym-720210"></a>

## FDTLSHandlerComponent::GetReservedPacketBits

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 504 · function

```
int32 FDTLSHandlerComponent::GetReservedPacketBits() const
```

AST · строки 504–510

```
506 Объявляет — const int32 BlockSizeInBytes = 32;
509 Возвращает 3 + 7 + (BlockSizeInBytes * 8) + FMath::Max(DTLS1_RT_HEADER_LENGTH, DTLS1_HM_HEADER_LENGTH) * 8
```

<a id="sym-720211"></a>

## FDTLSHandlerComponent::CountBytes

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 512 · function

```
void FDTLSHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 512–518

```
514 Вызывает FEncryptionComponent::CountBytes(Ar)
516 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(FEncryptionComponent);
517 Вызывает Ar.CountBytes(SizeOfThis, SizeOfThis)
```

<a id="sym-720212"></a>

## FDTLSHandlerComponent::LogError

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Private/DTLSHandlerComponent.cpp, строка 520 · function

```
void FDTLSHandlerComponent::LogError(const TCHAR * Context,int32 Result)
```

AST · строки 520–540

```
522 Если (DTLSContext.IsValid())
524   Объявляет — const int32 SSLErrorCode = SSL_get_error(DTLSContext->GetSSLPtr(), Result);
526   Вызывает UE_LOGF(LogDTLSHandler, Error, "%ls: SSL_get_error: %d", Context, SSLErrorCode)
528   Объявляет — BIO* MemBIO = BIO_new(BIO_s_mem());
529   Вызывает ERR_print_errors(MemBIO)
531   Объявляет — char* ErrorBuffer = nullptr;
532   Объявляет — size_t BufferLength = BIO_get_mem_data(MemBIO, &ErrorBuffer);
534   Объявляет — FString ErrorString = FString::ConstructFromPtrSize(ErrorBuffer, BufferLength);
536   Вызывает BIO_free(MemBIO)
538   Вызывает UE_LOGF(LogDTLSHandler, Error, "%ls: ERR_print_errors: %ls", Context, *ErrorString)
```

<a id="sym-720213"></a>

## FDTLSCertStore::Get

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 23 · prototype

```
UE_API FDTLSCertStore & FDTLSCertStore::Get()
```

[Разбор связанной реализации](symbols-0721.md#sym-720165)

Комментарий исходника

```
Retrieve cert store

@return singleton cert store reference
```

<a id="sym-720214"></a>

## FDTLSCertStore::CreateCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 32 · prototype

```
UE_API TSharedPtr<FDTLSCertificate> FDTLSCertStore::CreateCert(const FTimespan & Lifetime)
```

[Разбор связанной реализации](symbols-0721.md#sym-720166)

Комментарий исходника

```
Create a new certificate

@Param Lifetime time in seconds until expiration of certificate

@return shared pointer to certificate, valid if creation succeeded
```

<a id="sym-720215"></a>

## FDTLSCertStore::CreateCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 42 · prototype

```
UE_API TSharedPtr<FDTLSCertificate> FDTLSCertStore::CreateCert(const FTimespan & Lifetime,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0721.md#sym-720167)

Комментарий исходника

```
Create a new certificate and store internally

@Param Lifetime time in seconds until expiration of certificate
@Param Identifier name to use when storing certificate for later use

@return shared pointer to certificate, valid if creation succeeded
```

<a id="sym-720216"></a>

## FDTLSCertStore::GetCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 51 · prototype

```
UE_API TSharedPtr<FDTLSCertificate> FDTLSCertStore::GetCert(const FString & Identifier) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720168)

Комментарий исходника

```
Retrieve a certificate using unique identifier

@Param Identifier unique identifier used when cert was added

@return shared pointer to certificate, valid if it was found
```

<a id="sym-720217"></a>

## FDTLSCertStore::ImportCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 60 · prototype

```
UE_API TSharedPtr<FDTLSCertificate> FDTLSCertStore::ImportCert(const FString & CertPath) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720169)

Комментарий исходника

```
Import a certificate from file

@Param CertPath path to certificate file

@return shared pointer to certificate, valid if import succeeded
```

<a id="sym-720218"></a>

## FDTLSCertStore::ImportCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 70 · prototype

```
UE_API TSharedPtr<FDTLSCertificate> FDTLSCertStore::ImportCert(const FString & CertPath,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0721.md#sym-720170)

Комментарий исходника

```
Import a certificate from file and store internally

@Param CertPath path to certificate file
@Param Identifier name to use when storing certificate for later use

@return shared pointer to certificate, valid if import succeeded
```

<a id="sym-720219"></a>

## FDTLSCertStore::RemoveCert

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertStore.h, строка 79 · prototype

```
UE_API bool FDTLSCertStore::RemoveCert(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0721.md#sym-720171)

Комментарий исходника

```
Remove a certificate using unique identifier

@Param Identifier unique identifier used when cert was added

@return true if a certificate was removed
```

<a id="sym-720220"></a>

## FDTLSFingerprint::FDTLSFingerprint

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 21 · function

```
FDTLSFingerprint::FDTLSFingerprint()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Reset()
```

<a id="sym-720221"></a>

## FDTLSFingerprint::FDTLSFingerprint

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 26 · prototype

```
FDTLSFingerprint::FDTLSFingerprint(const FDTLSFingerprint &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-720222"></a>

## FDTLSFingerprint::operator =

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 27 · prototype

```
FDTLSFingerprint & FDTLSFingerprint::operator =(const FDTLSFingerprint &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-720223"></a>

## FDTLSFingerprint::Reset

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 30 · function

```
void FDTLSFingerprint::Reset()
```

Передаёт управление FMemory::Memzero с аргументами Data, Length. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FMemory::Memzero(Data, Length)
```

<a id="sym-720224"></a>

## FDTLSFingerprint::GetData

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 36 · function

```
TArrayView<const uint8> FDTLSFingerprint::GetData() const
```

Возвращает результат MakeArrayView с аргументами Data, FDTLSFingerprint::Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает MakeArrayView(Data, FDTLSFingerprint::Length)
```

<a id="sym-720225"></a>

## FDTLSCertificate::FDTLSCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 47 · prototype

```
UE_API FDTLSCertificate::FDTLSCertificate()
```

[Разбор связанной реализации](symbols-0721.md#sym-720172)

<a id="sym-720226"></a>

## FDTLSCertificate::~FDTLSCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 48 · prototype

```
UE_API FDTLSCertificate::~FDTLSCertificate()
```

[Разбор связанной реализации](symbols-0721.md#sym-720173)

<a id="sym-720227"></a>

## FDTLSCertificate::FDTLSCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 50 · prototype

```
FDTLSCertificate::FDTLSCertificate(const FDTLSCertificate &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-720228"></a>

## FDTLSCertificate::operator =

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 51 · prototype

```
FDTLSCertificate & FDTLSCertificate::operator =(const FDTLSCertificate &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-720229"></a>

## FDTLSCertificate::FDTLSCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 52 · prototype

```
FDTLSCertificate::FDTLSCertificate(FDTLSCertificate &&)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-720230"></a>

## FDTLSCertificate::operator =

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 53 · prototype

```
FDTLSCertificate & FDTLSCertificate::operator =(FDTLSCertificate &&)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-720231"></a>

## FDTLSCertificate::GetPKey

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 56 · function

```
EVP_PKEY * FDTLSCertificate::GetPKey() const
```

AST · строки 56–56

```
56 Возвращает PKey
```

<a id="sym-720232"></a>

## FDTLSCertificate::GetCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 59 · function

```
X509 * FDTLSCertificate::GetCertificate() const
```

AST · строки 59–59

```
59 Возвращает Certificate
```

<a id="sym-720233"></a>

## FDTLSCertificate::GetFingerprint

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 62 · function

```
TArrayView<const uint8> FDTLSCertificate::GetFingerprint() const
```

Возвращает результат Fingerprint.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает Fingerprint.GetData()
```

<a id="sym-720234"></a>

## FDTLSCertificate::GenerateCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 70 · prototype

```
UE_API bool FDTLSCertificate::GenerateCertificate(const FTimespan & Lifetime)
```

[Разбор связанной реализации](symbols-0721.md#sym-720177)

Комментарий исходника

```
Generate a self-signed certificate

@param Lifetime number of seconds until the certificate should expire
@return true if creation succeeded
```

<a id="sym-720235"></a>

## FDTLSCertificate::ExportCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 78 · prototype

```
UE_API bool FDTLSCertificate::ExportCertificate(const FString & CertPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720175)

Комментарий исходника

```
Export current certificate to PEM file format

@param CertPath path to output file
@return true if export succeeded
```

<a id="sym-720236"></a>

## FDTLSCertificate::ImportCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 86 · prototype

```
UE_API bool FDTLSCertificate::ImportCertificate(const FString & CertPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720176)

Комментарий исходника

```
Import certificate from PEM file format

@param CertPath path to input file
@return true if import succeeded
```

<a id="sym-720237"></a>

## FDTLSCertificate::FreeCertificate

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 89 · prototype

```
UE_API void FDTLSCertificate::FreeCertificate()
```

[Разбор связанной реализации](symbols-0721.md#sym-720174)

<a id="sym-720238"></a>

## FDTLSCertificate::GenerateFingerprint

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSCertificate.h, строка 90 · prototype

```
UE_API bool FDTLSCertificate::GenerateFingerprint()
```

[Разбор связанной реализации](symbols-0721.md#sym-720178)

<a id="sym-720239"></a>

## FDTLSPreSharedKey::FDTLSPreSharedKey

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 18 · function

```
FDTLSPreSharedKey::FDTLSPreSharedKey()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-720240"></a>

## FDTLSPreSharedKey::FDTLSPreSharedKey

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 20 · prototype

```
FDTLSPreSharedKey::FDTLSPreSharedKey(const FDTLSPreSharedKey &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-720241"></a>

## FDTLSPreSharedKey::operator =

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 21 · prototype

```
FDTLSPreSharedKey & FDTLSPreSharedKey::operator =(const FDTLSPreSharedKey &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-720242"></a>

## FDTLSPreSharedKey::GetKey

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 23 · function

```
TArrayView<const uint8> FDTLSPreSharedKey::GetKey() const
```

Возвращает результат MakeArrayView с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeArrayView(Key)
```

<a id="sym-720243"></a>

## FDTLSPreSharedKey::GetIdentity

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 28 · function

```
const FString & FDTLSPreSharedKey::GetIdentity() const
```

Границы Ctags · строки 28–31

```
30 Возвращает Identity
```

<a id="sym-720244"></a>

## FDTLSPreSharedKey::SetPreSharedKey

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 33 · function

```
void FDTLSPreSharedKey::SetPreSharedKey(TArrayView<const uint8> KeyView)
```

AST · строки 33–36

```
35 Вызывает Key.Append(KeyView.begin(), KeyView.Num())
```

<a id="sym-720245"></a>

## FDTLSPreSharedKey::SetIdentity

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 38 · function

```
void FDTLSPreSharedKey::SetIdentity(const FString & InIdentity)
```

Выполняет присваивание Identity из InIdentity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в Identity значение InIdentity
```

<a id="sym-720246"></a>

## FMTUFilter::Create

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 54 · prototype

```
int FMTUFilter::Create(BIO * BIOPtr)
```

[Разбор связанной реализации](symbols-0721.md#sym-720185)

<a id="sym-720247"></a>

## FMTUFilter::Destroy

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 55 · prototype

```
int FMTUFilter::Destroy(BIO * BIOPtr)
```

[Разбор связанной реализации](symbols-0721.md#sym-720186)

<a id="sym-720248"></a>

## FMTUFilter::Write

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 56 · prototype

```
int FMTUFilter::Write(BIO * BIOPtr,const char * Data,int DataLen)
```

[Разбор связанной реализации](symbols-0721.md#sym-720187)

<a id="sym-720249"></a>

## FMTUFilter::Ctrl

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 57 · prototype

```
long FMTUFilter::Ctrl(BIO * BIOPtr,int CtrlCommand,long,void *)
```

[Разбор связанной реализации](symbols-0721.md#sym-720188)

<a id="sym-720250"></a>

## FDTLSContext::FDTLSContext

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 69 · prototype

```
FDTLSContext::FDTLSContext()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-720251"></a>

## FDTLSContext::FDTLSContext

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 70 · prototype

```
FDTLSContext::FDTLSContext(EDTLSContextType InContextType)
```

[Разбор связанной реализации](symbols-0721.md#sym-720189)

<a id="sym-720252"></a>

## FDTLSContext::~FDTLSContext

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 71 · prototype

```
FDTLSContext::~FDTLSContext()
```

[Разбор связанной реализации](symbols-0721.md#sym-720190)

<a id="sym-720253"></a>

## FDTLSContext::Initialize

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 82 · prototype

```
bool FDTLSContext::Initialize(const int32 MaxPacketSize,const FString & CertId,FDTLSHandlerComponent * Handler)
```

[Разбор связанной реализации](symbols-0721.md#sym-720191)

Комментарий исходника

```
Initialize the context

@param MaxPacketSize the MTU to respect when processing handshake packets
@param CertId unique identifier of certificate to use, retrieved from FDTLSCertStore
@param Handler the packet handler component that owns this context

@return false if initialization process failed for any reason
```

<a id="sym-720254"></a>

## FDTLSContext::GetSSLPtr

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 85 · function

```
SSL * FDTLSContext::GetSSLPtr() const
```

AST · строки 85–85

```
85 Возвращает SSLPtr
```

<a id="sym-720255"></a>

## FDTLSContext::GetInBIO

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 88 · function

```
BIO * FDTLSContext::GetInBIO() const
```

AST · строки 88–88

```
88 Возвращает InBIO
```

<a id="sym-720256"></a>

## FDTLSContext::GetOutBIO

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 91 · function

```
BIO * FDTLSContext::GetOutBIO() const
```

AST · строки 91–91

```
91 Возвращает OutBIO
```

<a id="sym-720257"></a>

## FDTLSContext::GetFilterBIO

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 94 · function

```
BIO * FDTLSContext::GetFilterBIO() const
```

AST · строки 94–94

```
94 Возвращает FilterBIO
```

<a id="sym-720258"></a>

## FDTLSContext::GetContextType

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 101 · function

```
EDTLSContextType FDTLSContext::GetContextType() const
```

AST · строки 101–101

```
101 Возвращает ContextType
```

<a id="sym-720259"></a>

## FDTLSContext::IsHandshakeComplete

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSContext.h, строка 108 · prototype

```
bool FDTLSContext::IsHandshakeComplete() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720192)

Комментарий исходника

```
Query for handshaking status

@return true if the DTLS handshake has completed
```

<a id="sym-720260"></a>

## FDTLSHandlerComponent::FDTLSHandlerComponent

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 24 · prototype

```
UE_API FDTLSHandlerComponent::FDTLSHandlerComponent()
```

[Разбор связанной реализации](symbols-0721.md#sym-720197)

<a id="sym-720261"></a>

## FDTLSHandlerComponent::~FDTLSHandlerComponent

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 25 · prototype

```
UE_API FDTLSHandlerComponent::~FDTLSHandlerComponent()
```

[Разбор связанной реализации](symbols-0721.md#sym-720198)

<a id="sym-720262"></a>

## FDTLSHandlerComponent::SetEncryptionData

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 27 · prototype

```
UE_API void FDTLSHandlerComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

[Разбор связанной реализации](symbols-0721.md#sym-720199)

<a id="sym-720263"></a>

## FDTLSHandlerComponent::EnableEncryption

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 30 · prototype

```
UE_API void FDTLSHandlerComponent::EnableEncryption()
```

[Разбор связанной реализации](symbols-0721.md#sym-720200)

Комментарий исходника

```
After calling this, future outgoing packets will be encrypted (until a call to DisableEncryption).
```

<a id="sym-720264"></a>

## FDTLSHandlerComponent::DisableEncryption

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 33 · prototype

```
UE_API void FDTLSHandlerComponent::DisableEncryption()
```

[Разбор связанной реализации](symbols-0721.md#sym-720201)

Комментарий исходника

```
After calling this, future outgoing packets will not be encrypted (until a call to DisableEncryption).
```

<a id="sym-720265"></a>

## FDTLSHandlerComponent::IsEncryptionEnabled

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 36 · prototype

```
UE_API bool FDTLSHandlerComponent::IsEncryptionEnabled() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720202)

Комментарий исходника

```
Returns true if encryption is currently enabled.
```

<a id="sym-720266"></a>

## FDTLSHandlerComponent::Initialize

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 39 · prototype

```
UE_API void FDTLSHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-0721.md#sym-720203)

Комментарий исходника

```
HandlerComponent interface
```

<a id="sym-720267"></a>

## FDTLSHandlerComponent::IsValid

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 40 · prototype

```
UE_API bool FDTLSHandlerComponent::IsValid() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720204)

<a id="sym-720268"></a>

## FDTLSHandlerComponent::Incoming

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 41 · prototype

```
UE_API void FDTLSHandlerComponent::Incoming(FBitReader & Packet)
```

[Разбор связанной реализации](symbols-0721.md#sym-720205)

<a id="sym-720269"></a>

## FDTLSHandlerComponent::Outgoing

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 42 · prototype

```
UE_API void FDTLSHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0721.md#sym-720208)

<a id="sym-720270"></a>

## FDTLSHandlerComponent::GetReservedPacketBits

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 43 · prototype

```
UE_API int32 FDTLSHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720210)

<a id="sym-720271"></a>

## FDTLSHandlerComponent::CountBytes

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 44 · prototype

```
UE_API void FDTLSHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720211)

<a id="sym-720272"></a>

## FDTLSHandlerComponent::Tick

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 46 · prototype

```
UE_API void FDTLSHandlerComponent::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0721.md#sym-720209)

<a id="sym-720273"></a>

## FDTLSHandlerComponent::GetPreSharedKey

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 56 · function

```
const FDTLSPreSharedKey * FDTLSHandlerComponent::GetPreSharedKey() const
```

Возвращает результат PreSharedKey.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает PreSharedKey.Get()
```

<a id="sym-720274"></a>

## FDTLSHandlerComponent::GetRemoteFingerprint

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 59 · function

```
const FDTLSFingerprint * FDTLSHandlerComponent::GetRemoteFingerprint() const
```

Возвращает результат RemoteFingerprint.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает RemoteFingerprint.Get()
```

<a id="sym-720275"></a>

## FDTLSHandlerComponent::TickHandshake

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 63 · prototype

```
UE_API void FDTLSHandlerComponent::TickHandshake()
```

[Разбор связанной реализации](symbols-0721.md#sym-720207)

Комментарий исходника

```
Process DTLS handshake
```

<a id="sym-720276"></a>

## FDTLSHandlerComponent::DoHandshake

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 64 · prototype

```
UE_API void FDTLSHandlerComponent::DoHandshake()
```

[Разбор связанной реализации](symbols-0721.md#sym-720206)

<a id="sym-720277"></a>

## FDTLSHandlerComponent::LogError

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 66 · prototype

```
UE_API void FDTLSHandlerComponent::LogError(const TCHAR * Context,int32 Result)
```

[Разбор связанной реализации](symbols-0721.md#sym-720212)

<a id="sym-720278"></a>

## FDTLSHandlerComponentModule::StartupModule

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 90 · prototype

```
void FDTLSHandlerComponentModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-720279"></a>

## FDTLSHandlerComponentModule::ShutdownModule

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 91 · prototype

```
void FDTLSHandlerComponentModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720195)

<a id="sym-720280"></a>

## FDTLSHandlerComponentModule::CreateComponentInstance

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerComponent.h, строка 94 · prototype

```
TSharedPtr<HandlerComponent> FDTLSHandlerComponentModule::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-0721.md#sym-720196)

Комментарий исходника

```
Creates an instance of this component
```

<a id="sym-720281"></a>

## LexToString

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerTypes.h, строка 34 · prototype

```
const TCHAR * LexToString(EDTLSContextType ContextType)
```

Реализация для этой записи пока не установлена.

<a id="sym-720282"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/Public/DTLSHandlerTypes.h, строка 38 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDTLSHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-720283"></a>

## FPreLoadMoviePlayerScreenModuleBase::RegisterMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerModuleBase.cpp, строка 10 · function

```
void FPreLoadMoviePlayerScreenModuleBase::RegisterMovieStreamer(TSharedPtr<class IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

AST · строки 10–17

```
12 Если (MoviePreLoadScreen.IsValid())
15   Вызывает MoviePreLoadScreen->RegisterMovieStreamer(InMovieStreamer)
```

<a id="sym-720284"></a>

## FPreLoadMoviePlayerScreenModuleBase::UnRegisterMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerModuleBase.cpp, строка 19 · function

```
void FPreLoadMoviePlayerScreenModuleBase::UnRegisterMovieStreamer(TSharedPtr<class IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

Передаёт управление CleanUpMovieStreamer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает CleanUpMovieStreamer()
```

<a id="sym-720285"></a>

## FPreLoadMoviePlayerScreenModuleBase::CleanUpMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerModuleBase.cpp, строка 24 · function

```
void FPreLoadMoviePlayerScreenModuleBase::CleanUpMovieStreamer()
```

AST · строки 24–32

```
26 Если (MoviePreLoadScreen.IsValid())
28   Вызывает MoviePreLoadScreen->CleanUp()
31 Вызывает MoviePreLoadScreen.Reset()
```

<a id="sym-720286"></a>

## FPreLoadMoviePlayerScreenModuleBase::StartupModule

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerModuleBase.cpp, строка 34 · function

```
void FPreLoadMoviePlayerScreenModuleBase::StartupModule()
```

AST · строки 34–45

```
36 Записывает в MoviePreLoadScreen значение MakeShared<FPreLoadMoviePlayerScreenBase>()
38 Если (FPreLoadScreenManager::Get())
40   Вызывает FPreLoadScreenManager::Get()->RegisterPreLoadScreen(MoviePreLoadScreen)
43 Вызывает FCoreDelegates::RegisterMovieStreamerDelegate.AddRaw(this, &FPreLoadMoviePlayerScreenModuleBase::RegisterMovieStreamer)
44 Вызывает FCoreDelegates::UnRegisterMovieStreamerDelegate.AddRaw(this, &FPreLoadMoviePlayerScreenModuleBase::UnRegisterMovieStreamer)
```

<a id="sym-720287"></a>

## FPreLoadMoviePlayerScreenModuleBase::ShutdownModule

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerModuleBase.cpp, строка 47 · function

```
void FPreLoadMoviePlayerScreenModuleBase::ShutdownModule()
```

Передаёт управление CleanUpMovieStreamer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает CleanUpMovieStreamer()
```

<a id="sym-720288"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerModuleBase.cpp, строка 52 · prototype

```
IMPLEMENT_MODULE(FPreLoadMoviePlayerScreenModuleBase,PreLoadScreenMoviePlayer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-720289"></a>

## SDefaultPreLoadScreenMovieBorder::SLATE_BEGIN_ARGS

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 23 · function

```
SDefaultPreLoadScreenMovieBorder::SLATE_BEGIN_ARGS(SDefaultPreLoadScreenMovieBorder)
```

AST · строки 23–25

```
24 Инициализирует — : _OnKeyDown()
25 Пустое тело функции.
```

<a id="sym-720290"></a>

## SDefaultPreLoadScreenMovieBorder::SLATE_EVENT

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 27 · function

```
SDefaultPreLoadScreenMovieBorder::SLATE_EVENT(FPointerEventHandler,OnMouseButtonDown)
```

Границы Ctags · строки 27–47

```
40 Записывает в OnKeyDownHandler значение InArgs._OnKeyDown
42 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FCoreStyle::Get().GetBrush(TEXT("BlackBrush"))) .OnMouseButtonDown(InArgs._OnMouseButtonDown) .Padding(0)[InArgs._Content.Widget])
```

<a id="sym-720291"></a>

## SDefaultPreLoadScreenMovieBorder::SetOnOnKeyDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 54 · function

```
void SDefaultPreLoadScreenMovieBorder::SetOnOnKeyDown(const FOnKeyDown & InHandler)
```

Выполняет присваивание OnKeyDownHandler из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в OnKeyDownHandler значение InHandler
```

<a id="sym-720292"></a>

## SDefaultPreLoadScreenMovieBorder::OnKeyDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 63 · function

```
FReply SDefaultPreLoadScreenMovieBorder::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 63–71

```
65 Если (OnKeyDownHandler.IsBound())
68   Возвращает OnKeyDownHandler.Execute(MyGeometry, InKeyEvent)
70 Возвращает SBorder::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-720293"></a>

## SDefaultPreLoadScreenMovieBorder::SupportsKeyboardFocus

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 77 · function

```
bool SDefaultPreLoadScreenMovieBorder::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-720294"></a>

## FPreLoadMoviePlayerScreenBase::Init

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 87 · function

```
void FPreLoadMoviePlayerScreenBase::Init()
```

AST · строки 87–144

```
89 Если (bInitialized || !MovieStreamer.IsValid())
91   Вызывает UE_LOGF(LogPreloadMoviePlayer, Log, "Init failed for PreLoadMoviePlayerScreenBase")
92   Завершает вызов без значения
95 Вызывает InitSettingsFromConfig(GGameIni)
96 Если (MovieAttributes.MoviePaths.IsEmpty())
98   Вызывает UE_LOGF(LogPreloadMoviePlayer, Log, "Init failed for PreLoadMoviePlayerScreenBase, no MoviePaths defined.")
99   Завершает вызов без значения
103 Если (!FPlatformProperties::RequiresCookedData())
105   Объявляет — TArray<int32> ShaderMapIds;
106   Вызывает ShaderMapIds.Add(GlobalShaderMapId)
107   Вызывает GShaderCompilingManager->FinishCompilation(TEXT("Global"), ShaderMapIds)
110 Записывает в bInitialized значение true
112 Записывает в MoviePlayerContents значение SNew(SDefaultPreLoadScreenMovieBorder) .OnKeyDown(this, &FPreLoadMoviePlayerScreenBase::OnLoadingScreenKeyDown) .OnMouseButtonDown(this, &FPreLoadMoviePlayerScreenBase::OnLoadingScreenMouseButtonDown) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(this, &FPreLoadMoviePlayerScreenBase::GetMovieWidth) .HeightOverride(this, &FPreLoadMoviePlayerScreenBase::GetMovieHeight) [ SAssignNew(MovieViewport, SViewport) .EnableGammaCorrection(false) .Visibility(this, &FPreLoadMoviePlayerScreenBase::GetViewportVisibility) ] ] ]
132 Вызывает MovieStreamer->Init(MovieAttributes.MoviePaths, ((EMoviePlaybackType)((int)MovieAttributes.PlaybackType)))
134 Вызывает MovieViewport->SetViewportInterface(MovieStreamer->GetViewportInterface().ToSharedRef())
135 Вызывает MovieViewport->SetActive(true)
138 Если (!FPlatformProperties::SupportsWindowedMode())
140   Вызывает FSlateApplication::Get().RegisterGameViewport(MovieViewport.ToSharedRef())
143 Вызывает UE_LOGF(LogPreloadMoviePlayer, Log, "Init completed for PreLoadMoviePlayerScreenBase")
```

<a id="sym-720295"></a>

## FPreLoadMoviePlayerScreenBase::OnPlay

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 146 · function

```
void FPreLoadMoviePlayerScreenBase::OnPlay(TWeakPtr<SWindow> TargetWindow)
```

AST · строки 146–156

```
148 Вызывает FPreLoadScreenBase::OnPlay(TargetWindow)
150 Если (!bInitialized)
152   Вызывает Init()
155 Записывает в LastPlayTime значение FPlatformTime::Seconds()
```

<a id="sym-720296"></a>

## FPreLoadMoviePlayerScreenBase::OnStop

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 158 · function

```
void FPreLoadMoviePlayerScreenBase::OnStop()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает CleanUp()
```

<a id="sym-720297"></a>

## FPreLoadMoviePlayerScreenBase::CleanUp

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 163 · function

```
void FPreLoadMoviePlayerScreenBase::CleanUp()
```

AST · строки 163–185

```
165 Если (MovieStreamer.IsValid())
167   Вызывает MovieStreamer->ForceCompletion()
168   Вызывает MovieStreamer->Cleanup()
171 Вызывает MovieStreamer.Reset()
172 Вызывает MoviePlayerContents.Reset()
174 Если (MovieViewport.IsValid())
176   Вызывает MovieViewport.Reset()
179 Вызывает MovieStreamingIsDone.Set(1)
181 Если (MovieAttributes.IsValid())
183   Записывает в MovieAttributes значение FPreLoadMovieAttributes()
```

<a id="sym-720298"></a>

## FPreLoadMoviePlayerScreenBase::Tick

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 187 · function

```
void FPreLoadMoviePlayerScreenBase::Tick(float DeltaTime)
```

AST · строки 187–209

```
190 Если (MoviePlayerContents.IsValid() && !MoviePlayerContents->HasAnyUserFocus())
192   Вызывает FSlateApplication::Get().SetAllUserFocus(MoviePlayerContents)
195 Объявляет — const bool bAutoCompleteWhenLoadingCompletes = MovieAttributes.bAutoCompleteWhenLoadingCompletes;
196 Объявляет — const bool bWaitForManualStop = MovieAttributes.bWaitForManualStop;
197 Объявляет — const bool bEnforceMinimumTime = MovieAttributes.MinimumLoadingScreenDisplayTime >= 0.0f;
200 Если ( IsEngineExitRequested() || ((bWaitForManualStop && bUserCalledFinish) || (!bEnforceMinimumTime && bAutoCompleteWhenLoadingCompletes && bIsEngineLoadingFinished) || (bEnforceMinimumTime && (FPlatformTime::Seconds() - LastPlayTime) >= MovieAttributes.MinimumLoadingScreenDisplayTime) ) )
207   Вызывает MovieStreamingIsDone.Set(1)
```

<a id="sym-720299"></a>

## FPreLoadMoviePlayerScreenBase::RenderTick

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 211 · function

```
void FPreLoadMoviePlayerScreenBase::RenderTick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

AST · строки 211–225

```
213 Если (MovieStreamingIsPrepared())
215   Вызывает MovieStreamer->TickPreEngine()
216   Вызывает MovieStreamer->TickPostEngine()
218   Объявляет — const bool bMovieIsDone = MovieStreamer->Tick(RHICmdList, DeltaTime);
219   Если (bMovieIsDone)
221     Вызывает MovieStreamingIsDone.Set(1)
223   Вызывает MovieStreamer->TickPostRender()
```

<a id="sym-720300"></a>

## FPreLoadMoviePlayerScreenBase::MovieStreamingIsPrepared

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 227 · function

```
bool FPreLoadMoviePlayerScreenBase::MovieStreamingIsPrepared() const
```

AST · строки 227–230

```
229 Возвращает MovieStreamer.IsValid() && MovieAttributes.IsValid()
```

<a id="sym-720301"></a>

## FPreLoadMoviePlayerScreenBase::GetMovieSize

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 232 · function

```
FVector2D FPreLoadMoviePlayerScreenBase::GetMovieSize() const
```

AST · строки 232–251

```
234 Объявляет — const FVector2D ScreenSize = OwningWindow.IsValid() ? OwningWindow.Pin()->GetClientSizeInScreen() : FVector2D::ZeroVector;
235 Если (MovieStreamingIsPrepared())
237   Объявляет — const float MovieAspectRatio = MovieStreamer->GetAspectRatio();
238   Объявляет — const float ScreenAspectRatio = ScreenSize.X / ScreenSize.Y;
239   Если (MovieAspectRatio < ScreenAspectRatio)
241     Возвращает FVector2D(ScreenSize.Y * MovieAspectRatio, ScreenSize.Y)
243   Иначе
245     Возвращает FVector2D(ScreenSize.X, ScreenSize.X / MovieAspectRatio)
250 Возвращает ScreenSize
```

<a id="sym-720302"></a>

## FPreLoadMoviePlayerScreenBase::GetMovieWidth

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 253 · function

```
FOptionalSize FPreLoadMoviePlayerScreenBase::GetMovieWidth() const
```

AST · строки 253–256

```
255 Возвращает GetMovieSize().X
```

<a id="sym-720303"></a>

## FPreLoadMoviePlayerScreenBase::GetMovieHeight

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 258 · function

```
FOptionalSize FPreLoadMoviePlayerScreenBase::GetMovieHeight() const
```

AST · строки 258–261

```
260 Возвращает GetMovieSize().Y
```

<a id="sym-720304"></a>

## FPreLoadMoviePlayerScreenBase::GetSlateBackgroundVisibility

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 263 · function

```
EVisibility FPreLoadMoviePlayerScreenBase::GetSlateBackgroundVisibility() const
```

AST · строки 263–266

```
265 Возвращает MovieStreamingIsPrepared() && !IsMovieStreamingFinished() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-720305"></a>

## FPreLoadMoviePlayerScreenBase::GetViewportVisibility

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 268 · function

```
EVisibility FPreLoadMoviePlayerScreenBase::GetViewportVisibility() const
```

AST · строки 268–271

```
270 Возвращает MovieStreamingIsPrepared() && !IsMovieStreamingFinished() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-720306"></a>

## FPreLoadMoviePlayerScreenBase::OnLoadingScreenMouseButtonDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 273 · function

```
FReply FPreLoadMoviePlayerScreenBase::OnLoadingScreenMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

Возвращает результат OnAnyDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает OnAnyDown()
```

<a id="sym-720307"></a>

## FPreLoadMoviePlayerScreenBase::OnLoadingScreenKeyDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 278 · function

```
FReply FPreLoadMoviePlayerScreenBase::OnLoadingScreenKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

Возвращает результат OnAnyDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает OnAnyDown()
```

<a id="sym-720308"></a>

## FPreLoadMoviePlayerScreenBase::OnAnyDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 283 · function

```
FReply FPreLoadMoviePlayerScreenBase::OnAnyDown()
```

AST · строки 283–300

```
285 Если (MovieAttributes.bMoviesAreSkippable)
287   Вызывает MovieStreamingIsDone.Set(1)
288   Если (MovieStreamer.IsValid())
290     Вызывает MovieStreamer->ForceCompletion()
294 Если (IsMovieStreamingFinished())
296   Записывает в bUserCalledFinish значение true
299 Возвращает FReply::Handled()
```

<a id="sym-720309"></a>

## FPreLoadMoviePlayerScreenBase::IsMovieStreamingFinished

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 302 · function

```
bool FPreLoadMoviePlayerScreenBase::IsMovieStreamingFinished() const
```

AST · строки 302–305

```
304 Возвращает MovieStreamingIsDone.GetValue() != 0
```

<a id="sym-720310"></a>

## FPreLoadMoviePlayerScreenBase::InitSettingsFromConfig

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 307 · function

```
void FPreLoadMoviePlayerScreenBase::InitSettingsFromConfig(const FString & ConfigFileName)
```

AST · строки 307–354

```
310 Объявляет — FPreLoadMovieAttributes MovieScreen;
312 Объявляет — bool bWaitForMoviesToComplete = false;
314 Вызывает GConfig->GetBool(TEXT("/Script/MoviePlayer.MoviePlayerSettings"), TEXT("bWaitForMoviesToComplete"), bWaitForMoviesToComplete, GGameIni)
315 Вызывает GConfig->GetBool(TEXT("/Script/MoviePlayer.MoviePlayerSettings"), TEXT("bMoviesAreSkippable"), MovieScreen.bMoviesAreSkippable, GGameIni)
317 Записывает в MovieScreen.bAutoCompleteWhenLoadingCompletes значение !bWaitForMoviesToComplete
319 Объявляет — TArray<FString> StartupMovies;
320 Вызывает GConfig->GetArray(TEXT("/Script/MoviePlayer.MoviePlayerSettings"), TEXT("StartupMovies"), StartupMovies, GGameIni)
322 Если (StartupMovies.Num() == 0)
324   Вызывает StartupMovies.Add(TEXT("Default_Startup"))
330 Объявляет — TArray<FString> ExistingMovieFiles;
331 Вызывает IFileManager::Get().FindFiles(ExistingMovieFiles, *(FPaths::ProjectContentDir() + TEXT("Movies")))
333 Объявляет — bool bHasValidMovie = false;
334 Перебор — for (const FString& Movie : StartupMovies)
336   Объявляет — bool bFound = ExistingMovieFiles.ContainsByPredicate( [&Movie](const FString& ExistingMovie) { return ExistingMovie.Contains(Movie); });
342   Если (bFound)
344     Записывает в bHasValidMovie значение true
345     Вызывает MovieScreen.MoviePaths.Add(Movie)
349 Если (bHasValidMovie)
352   Записывает в MovieAttributes значение MovieScreen
```

<a id="sym-720311"></a>

## FPreLoadMoviePlayerScreenBase::InitSettingsFromConfig::__anon914753f90102

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 338 · function

```
FPreLoadMoviePlayerScreenBase::InitSettingsFromConfig::__anon914753f90102(const FString& ExistingMovie)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [&Movie]
339 Возвращает ExistingMovie.Contains(Movie)
```

<a id="sym-720312"></a>

## FPreLoadMoviePlayerScreenBase::RegisterMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Private/PreLoadMoviePlayerScreenBase.cpp, строка 356 · function

```
void FPreLoadMoviePlayerScreenBase::RegisterMovieStreamer(TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> MovieStreamerIn)
```

Выполняет присваивание MovieStreamer из MovieStreamerIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в MovieStreamer значение MovieStreamerIn
```

<a id="sym-720313"></a>

## FPreLoadMovieAttributes::FPreLoadMovieAttributes

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/MoviePlayerAttributes.h, строка 25 · function

```
FPreLoadMovieAttributes::FPreLoadMovieAttributes()
```

AST · строки 25–30

```
26 Инициализирует — : MinimumLoadingScreenDisplayTime(-1.0f) , bAutoCompleteWhenLoadingCompletes(true) , bMoviesAreSkippable(true) , bWaitForManualStop(false) , PlaybackType(EMovieScreenPlaybackType::MT_MS_Normal)
30 Пустое тело функции.
```

<a id="sym-720314"></a>

## FPreLoadMovieAttributes::IsValid

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/MoviePlayerAttributes.h, строка 51 · function

```
bool FPreLoadMovieAttributes::IsValid() const
```

AST · строки 51–51

```
51 Возвращает (MoviePaths.Num() > 0)
```

<a id="sym-720315"></a>

## IPreLoadMoviePlayerScreenModule::Get

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModule.h, строка 23 · function

```
IPreLoadMoviePlayerScreenModule & IPreLoadMoviePlayerScreenModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IPreLoadMoviePlayerScreenModule >(GetModuleName())
```

<a id="sym-720316"></a>

## IPreLoadMoviePlayerScreenModule::IsAvailable

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModule.h, строка 33 · function

```
bool IPreLoadMoviePlayerScreenModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(GetModuleName())
```

<a id="sym-720317"></a>

## IPreLoadMoviePlayerScreenModule::GetModuleName

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModule.h, строка 42 · function

```
const FName IPreLoadMoviePlayerScreenModule::GetModuleName()
```

AST · строки 42–46

```
44 Объявляет — static const FName ModuleName = TEXT("PreLoadMoviePlayerScreen");
45 Возвращает ModuleName
```

<a id="sym-720318"></a>

## FPreLoadMoviePlayerScreenModuleBase::StartupModule

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModuleBase.h, строка 13 · prototype

```
void FPreLoadMoviePlayerScreenModuleBase::StartupModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720286)

Комментарий исходника

```
IPreLoadMoviePlayerScreenModule Interface
```

<a id="sym-720319"></a>

## FPreLoadMoviePlayerScreenModuleBase::ShutdownModule

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModuleBase.h, строка 14 · prototype

```
void FPreLoadMoviePlayerScreenModuleBase::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720287)

<a id="sym-720320"></a>

## FPreLoadMoviePlayerScreenModuleBase::IsGameModule

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModuleBase.h, строка 16 · function

```
bool FPreLoadMoviePlayerScreenModuleBase::IsGameModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-720321"></a>

## FPreLoadMoviePlayerScreenModuleBase::RegisterMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModuleBase.h, строка 21 · prototype

```
void FPreLoadMoviePlayerScreenModuleBase::RegisterMovieStreamer(TSharedPtr<class IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

[Разбор связанной реализации](symbols-0721.md#sym-720283)

<a id="sym-720322"></a>

## FPreLoadMoviePlayerScreenModuleBase::UnRegisterMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModuleBase.h, строка 22 · prototype

```
void FPreLoadMoviePlayerScreenModuleBase::UnRegisterMovieStreamer(TSharedPtr<class IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

[Разбор связанной реализации](symbols-0721.md#sym-720284)

<a id="sym-720323"></a>

## FPreLoadMoviePlayerScreenModuleBase::CleanUpMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerModuleBase.h, строка 23 · prototype

```
void FPreLoadMoviePlayerScreenModuleBase::CleanUpMovieStreamer()
```

[Разбор связанной реализации](symbols-0721.md#sym-720285)

<a id="sym-720324"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPreloadMoviePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-720325"></a>

## FPreLoadMoviePlayerScreenBase::OnPlay

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 19 · prototype

```
void FPreLoadMoviePlayerScreenBase::OnPlay(TWeakPtr<SWindow> TargetWindow)
```

[Разбор связанной реализации](symbols-0721.md#sym-720295)

<a id="sym-720326"></a>

## FPreLoadMoviePlayerScreenBase::OnStop

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 20 · prototype

```
void FPreLoadMoviePlayerScreenBase::OnStop()
```

[Разбор связанной реализации](symbols-0721.md#sym-720296)

<a id="sym-720327"></a>

## FPreLoadMoviePlayerScreenBase::Tick

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 21 · prototype

```
void FPreLoadMoviePlayerScreenBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0721.md#sym-720298)

<a id="sym-720328"></a>

## FPreLoadMoviePlayerScreenBase::RenderTick

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 22 · prototype

```
void FPreLoadMoviePlayerScreenBase::RenderTick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-0721.md#sym-720299)

<a id="sym-720329"></a>

## FPreLoadMoviePlayerScreenBase::Init

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 24 · prototype

```
void FPreLoadMoviePlayerScreenBase::Init()
```

[Разбор связанной реализации](symbols-0721.md#sym-720294)

<a id="sym-720330"></a>

## FPreLoadMoviePlayerScreenBase::GetWidget

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 26 · function

```
TSharedPtr<SWidget> FPreLoadMoviePlayerScreenBase::GetWidget()
```

AST · строки 26–26

```
26 Возвращает MoviePlayerContents
```

<a id="sym-720331"></a>

## FPreLoadMoviePlayerScreenBase::GetWidget

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 27 · function

```
const TSharedPtr<const SWidget> FPreLoadMoviePlayerScreenBase::GetWidget() const
```

AST · строки 27–27

```
27 Возвращает MoviePlayerContents
```

<a id="sym-720332"></a>

## FPreLoadMoviePlayerScreenBase::CleanUp

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 29 · prototype

```
void FPreLoadMoviePlayerScreenBase::CleanUp()
```

[Разбор связанной реализации](symbols-0721.md#sym-720297)

<a id="sym-720333"></a>

## FPreLoadMoviePlayerScreenBase::SetMovieAttributes

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 31 · function

```
void FPreLoadMoviePlayerScreenBase::SetMovieAttributes(const FPreLoadMovieAttributes & MovieAttributesIn)
```

Выполняет присваивание MovieAttributes из MovieAttributesIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в MovieAttributes значение MovieAttributesIn
```

<a id="sym-720334"></a>

## FPreLoadMoviePlayerScreenBase::IsDone

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 34 · function

```
bool FPreLoadMoviePlayerScreenBase::IsDone() const
```

Возвращает результат IsMovieStreamingFinished без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает IsMovieStreamingFinished()
```

<a id="sym-720335"></a>

## FPreLoadMoviePlayerScreenBase::MovieStreamingIsPrepared

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 36 · prototype

```
bool FPreLoadMoviePlayerScreenBase::MovieStreamingIsPrepared() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720300)

<a id="sym-720336"></a>

## FPreLoadMoviePlayerScreenBase::OnLoadingScreenMouseButtonDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 37 · prototype

```
FReply FPreLoadMoviePlayerScreenBase::OnLoadingScreenMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0721.md#sym-720306)

<a id="sym-720337"></a>

## FPreLoadMoviePlayerScreenBase::OnLoadingScreenKeyDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 38 · prototype

```
FReply FPreLoadMoviePlayerScreenBase::OnLoadingScreenKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0721.md#sym-720307)

<a id="sym-720338"></a>

## FPreLoadMoviePlayerScreenBase::GetMovieSize

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 41 · prototype

```
FVector2D FPreLoadMoviePlayerScreenBase::GetMovieSize() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720301)

Комментарий исходника

```
Callbacks for movie viewport
```

<a id="sym-720339"></a>

## FPreLoadMoviePlayerScreenBase::GetMovieWidth

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 42 · prototype

```
FOptionalSize FPreLoadMoviePlayerScreenBase::GetMovieWidth() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720302)

<a id="sym-720340"></a>

## FPreLoadMoviePlayerScreenBase::GetMovieHeight

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 43 · prototype

```
FOptionalSize FPreLoadMoviePlayerScreenBase::GetMovieHeight() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720303)

<a id="sym-720341"></a>

## FPreLoadMoviePlayerScreenBase::GetSlateBackgroundVisibility

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 44 · prototype

```
EVisibility FPreLoadMoviePlayerScreenBase::GetSlateBackgroundVisibility() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720304)

<a id="sym-720342"></a>

## FPreLoadMoviePlayerScreenBase::GetViewportVisibility

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 45 · prototype

```
EVisibility FPreLoadMoviePlayerScreenBase::GetViewportVisibility() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720305)

<a id="sym-720343"></a>

## FPreLoadMoviePlayerScreenBase::IsMovieStreamingFinished

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 47 · prototype

```
bool FPreLoadMoviePlayerScreenBase::IsMovieStreamingFinished() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720309)

<a id="sym-720344"></a>

## FPreLoadMoviePlayerScreenBase::FPreLoadMoviePlayerScreenBase

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 49 · function

```
FPreLoadMoviePlayerScreenBase::FPreLoadMoviePlayerScreenBase()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-720345"></a>

## FPreLoadMoviePlayerScreenBase::~FPreLoadMoviePlayerScreenBase

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 50 · function

```
FPreLoadMoviePlayerScreenBase::~FPreLoadMoviePlayerScreenBase()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-720346"></a>

## FPreLoadMoviePlayerScreenBase::InitSettingsFromConfig

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 52 · prototype

```
void FPreLoadMoviePlayerScreenBase::InitSettingsFromConfig(const FString & ConfigFileName)
```

[Разбор связанной реализации](symbols-0721.md#sym-720310)

<a id="sym-720347"></a>

## FPreLoadMoviePlayerScreenBase::RegisterMovieStreamer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 54 · prototype

```
void FPreLoadMoviePlayerScreenBase::RegisterMovieStreamer(TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> MovieStreamerIn)
```

[Разбор связанной реализации](symbols-0721.md#sym-720312)

<a id="sym-720348"></a>

## FPreLoadMoviePlayerScreenBase::OnAnyDown

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/Public/PreLoadMoviePlayerScreenBase.h, строка 57 · prototype

```
FReply FPreLoadMoviePlayerScreenBase::OnAnyDown()
```

[Разбор связанной реализации](symbols-0721.md#sym-720308)

<a id="sym-720349"></a>

## UKismetProceduralMeshLibrary::ConvertQuadToTriangles

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 23 · function

```
void UKismetProceduralMeshLibrary::ConvertQuadToTriangles(TArray<int32> & Triangles,int32 Vert0,int32 Vert1,int32 Vert2,int32 Vert3)
```

AST · строки 23–32

```
25 Вызывает Triangles.Add(Vert0)
26 Вызывает Triangles.Add(Vert1)
27 Вызывает Triangles.Add(Vert3)
29 Вызывает Triangles.Add(Vert1)
30 Вызывает Triangles.Add(Vert2)
31 Вызывает Triangles.Add(Vert3)
```

<a id="sym-720350"></a>

## UKismetProceduralMeshLibrary::CreateGridMeshTriangles

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 34 · function

```
void UKismetProceduralMeshLibrary::CreateGridMeshTriangles(int32 NumX,int32 NumY,bool bWinding,TArray<int32> & Triangles)
```

AST · строки 34–61

```
36 Вызывает Triangles.Reset()
38 Если (NumX >= 2 && NumY >= 2)
41   Цикл — for (int XIdx = 0; XIdx < NumX - 1; XIdx++)
43     Цикл — for (int YIdx = 0; YIdx < NumY - 1; YIdx++)
45       Объявляет — const int32 I0 = (XIdx + 0)*NumY + (YIdx + 0);
46       Объявляет — const int32 I1 = (XIdx + 1)*NumY + (YIdx + 0);
47       Объявляет — const int32 I2 = (XIdx + 1)*NumY + (YIdx + 1);
48       Объявляет — const int32 I3 = (XIdx + 0)*NumY + (YIdx + 1);
50       Если (bWinding)
52         Вызывает ConvertQuadToTriangles(Triangles, I0, I1, I2, I3)
54       Иначе
56         Вызывает ConvertQuadToTriangles(Triangles, I0, I3, I2, I1)
```

<a id="sym-720351"></a>

## UKismetProceduralMeshLibrary::CreateGridMeshWelded

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 63 · function

```
void UKismetProceduralMeshLibrary::CreateGridMeshWelded(int32 NumX,int32 NumY,TArray<int32> & Triangles,TArray<FVector> & Vertices,TArray<FVector2D> & UVs,float GridSpacing)
```

AST · строки 63–97

```
65 Вызывает Triangles.Empty()
66 Вызывает Vertices.Empty()
67 Вызывает UVs.Empty()
69 Если (NumX >= 2 && NumY >= 2)
71   Объявляет — FVector2D Extent = FVector2D((NumX - 1)* GridSpacing, (NumY - 1) * GridSpacing) / 2;
73   Цикл — for (int i = 0; i < NumY; i++)
75     Цикл — for (int j = 0; j < NumX; j++)
77       Вызывает Vertices.Add(FVector((float)j * GridSpacing - Extent.X, (float)i * GridSpacing - Extent.Y, 0))
78       Вызывает UVs.Add(FVector2D((float)j / ((float)NumX - 1), (float)i / ((float)NumY - 1)))
82   Цикл — for (int i = 0; i < NumY - 1; i++)
84     Цикл — for (int j = 0; j < NumX - 1; j++)
86       Объявляет — int idx = j + (i * NumX);
87       Вызывает Triangles.Add(idx)
88       Вызывает Triangles.Add(idx + NumX)
89       Вызывает Triangles.Add(idx + 1)
91       Вызывает Triangles.Add(idx + 1)
92       Вызывает Triangles.Add(idx + NumX)
93       Вызывает Triangles.Add(idx + NumX + 1)
```

<a id="sym-720352"></a>

## UKismetProceduralMeshLibrary::CreateGridMeshSplit

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 99 · function

```
void UKismetProceduralMeshLibrary::CreateGridMeshSplit(int32 NumX,int32 NumY,TArray<int32> & Triangles,TArray<FVector> & Vertices,TArray<FVector2D> & UVs,TArray<FVector2D> & UV1s,float GridSpacing)
```

AST · строки 99–145

```
101 Вызывает Triangles.Empty()
102 Вызывает Vertices.Empty()
103 Вызывает UVs.Empty()
104 Вызывает UV1s.Empty()
106 Если (NumX >= 2 && NumY >= 2)
109   Объявляет — FVector2D Extent = FVector2D(NumX * GridSpacing, NumY * GridSpacing) / 2;
111   Цикл — for (int i = 0; i < NumY - 1; i++)
113     Цикл — for (int j = 0; j < NumX - 1; j++)
115       Объявляет — int idx = j + (i * (NumX - 1));
116       Вызывает Triangles.Add(idx * 4 + 3)
117       Вызывает Triangles.Add(idx * 4 + 1)
118       Вызывает Triangles.Add(idx * 4)
120       Вызывает Triangles.Add(idx * 4 + 3)
121       Вызывает Triangles.Add(idx * 4 + 2)
122       Вызывает Triangles.Add(idx * 4 + 1)
124       Объявляет — float Z = FMath::Fmod(idx, 5.f) * GridSpacing;
125       Объявляет — FVector CornerVert = FVector((float)j * GridSpacing - Extent.X, (float)i * GridSpacing - Extent.Y, Z);
126       Вызывает Vertices.Add(CornerVert)
127       Вызывает Vertices.Add(CornerVert + FVector(GridSpacing, 0, 0))
128       Вызывает Vertices.Add(CornerVert + FVector(GridSpacing, GridSpacing, 0))
129       Вызывает Vertices.Add(CornerVert + FVector(0, GridSpacing, 0))
131       Объявляет — FVector2D UVCorner = FVector2D((float)j / ((float)NumX - 1), (float)i / ((float)NumY - 1));
132       Вызывает UVs.Add(FVector2D(0, 0))
133       Вызывает UVs.Add(FVector2D(1, 0))
134       Вызывает UVs.Add(FVector2D(1, 1))
135       Вызывает UVs.Add(FVector2D(0, 1))
137       Объявляет — FVector2D QuadCenter = FVector2D(((float)j + 0.5) / ((float)NumX), ((float)i + 0.5) / ((float)NumY));
138       Вызывает UV1s.Add(QuadCenter)
139       Вызывает UV1s.Add(QuadCenter)
140       Вызывает UV1s.Add(QuadCenter)
141       Вызывает UV1s.Add(QuadCenter)
```

<a id="sym-720353"></a>

## UKismetProceduralMeshLibrary::GenerateBoxMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 148 · function

```
void UKismetProceduralMeshLibrary::GenerateBoxMesh(FVector BoxRadius,TArray<FVector> & Vertices,TArray<int32> & Triangles,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

AST · строки 148–232

```
151 Объявляет — FVector BoxVerts[8];
152 Записывает в BoxVerts[0] значение FVector(-BoxRadius.X, BoxRadius.Y, BoxRadius.Z)
153 Записывает в BoxVerts[1] значение FVector(BoxRadius.X, BoxRadius.Y, BoxRadius.Z)
154 Записывает в BoxVerts[2] значение FVector(BoxRadius.X, -BoxRadius.Y, BoxRadius.Z)
155 Записывает в BoxVerts[3] значение FVector(-BoxRadius.X, -BoxRadius.Y, BoxRadius.Z)
157 Записывает в BoxVerts[4] значение FVector(-BoxRadius.X, BoxRadius.Y, -BoxRadius.Z)
158 Записывает в BoxVerts[5] значение FVector(BoxRadius.X, BoxRadius.Y, -BoxRadius.Z)
159 Записывает в BoxVerts[6] значение FVector(BoxRadius.X, -BoxRadius.Y, -BoxRadius.Z)
160 Записывает в BoxVerts[7] значение FVector(-BoxRadius.X, -BoxRadius.Y, -BoxRadius.Z)
163 Вызывает Triangles.Reset()
165 Объявляет — const int32 NumVerts = 24;
167 Вызывает Vertices.Reset()
168 Вызывает Vertices.AddUninitialized(NumVerts)
170 Вызывает Normals.Reset()
171 Вызывает Normals.AddUninitialized(NumVerts)
173 Вызывает Tangents.Reset()
174 Вызывает Tangents.AddUninitialized(NumVerts)
176 Записывает в Vertices[0] значение BoxVerts[0]
177 Записывает в Vertices[1] значение BoxVerts[1]
178 Записывает в Vertices[2] значение BoxVerts[2]
179 Записывает в Vertices[3] значение BoxVerts[3]
180 Вызывает ConvertQuadToTriangles(Triangles, 0, 1, 2, 3)
181 Записывает в Normals[0] значение Normals[1] = Normals[2] = Normals[3] = FVector(0, 0, 1)
182 Записывает в Tangents[0] значение Tangents[1] = Tangents[2] = Tangents[3] = FProcMeshTangent(0.f, -1.f, 0.f)
184 Записывает в Vertices[4] значение BoxVerts[4]
185 Записывает в Vertices[5] значение BoxVerts[0]
186 Записывает в Vertices[6] значение BoxVerts[3]
187 Записывает в Vertices[7] значение BoxVerts[7]
188 Вызывает ConvertQuadToTriangles(Triangles, 4, 5, 6, 7)
189 Записывает в Normals[4] значение Normals[5] = Normals[6] = Normals[7] = FVector(-1, 0, 0)
190 Записывает в Tangents[4] значение Tangents[5] = Tangents[6] = Tangents[7] = FProcMeshTangent(0.f, -1.f, 0.f)
192 Записывает в Vertices[8] значение BoxVerts[5]
193 Записывает в Vertices[9] значение BoxVerts[1]
194 Записывает в Vertices[10] значение BoxVerts[0]
195 Записывает в Vertices[11] значение BoxVerts[4]
196 Вызывает ConvertQuadToTriangles(Triangles, 8, 9, 10, 11)
197 Записывает в Normals[8] значение Normals[9] = Normals[10] = Normals[11] = FVector(0, 1, 0)
198 Записывает в Tangents[8] значение Tangents[9] = Tangents[10] = Tangents[11] = FProcMeshTangent(-1.f, 0.f, 0.f)
200 Записывает в Vertices[12] значение BoxVerts[6]
201 Записывает в Vertices[13] значение BoxVerts[2]
202 Записывает в Vertices[14] значение BoxVerts[1]
203 Записывает в Vertices[15] значение BoxVerts[5]
204 Вызывает ConvertQuadToTriangles(Triangles, 12, 13, 14, 15)
205 Записывает в Normals[12] значение Normals[13] = Normals[14] = Normals[15] = FVector(1, 0, 0)
206 Записывает в Tangents[12] значение Tangents[13] = Tangents[14] = Tangents[15] = FProcMeshTangent(0.f, 1.f, 0.f)
208 Записывает в Vertices[16] значение BoxVerts[7]
209 Записывает в Vertices[17] значение BoxVerts[3]
210 Записывает в Vertices[18] значение BoxVerts[2]
211 Записывает в Vertices[19] значение BoxVerts[6]
212 Вызывает ConvertQuadToTriangles(Triangles, 16, 17, 18, 19)
213 Записывает в Normals[16] значение Normals[17] = Normals[18] = Normals[19] = FVector(0, -1, 0)
214 Записывает в Tangents[16] значение Tangents[17] = Tangents[18] = Tangents[19] = FProcMeshTangent(1.f, 0.f, 0.f)
216 Записывает в Vertices[20] значение BoxVerts[7]
217 Записывает в Vertices[21] значение BoxVerts[6]
218 Записывает в Vertices[22] значение BoxVerts[5]
219 Записывает в Vertices[23] значение BoxVerts[4]
220 Вызывает ConvertQuadToTriangles(Triangles, 20, 21, 22, 23)
221 Записывает в Normals[20] значение Normals[21] = Normals[22] = Normals[23] = FVector(0, 0, -1)
222 Записывает в Tangents[20] значение Tangents[21] = Tangents[22] = Tangents[23] = FProcMeshTangent(0.f, 1.f, 0.f)
225 Вызывает UVs.Reset()
226 Вызывает UVs.AddUninitialized(NumVerts)
228 Записывает в UVs[0] значение UVs[4] = UVs[8] = UVs[12] = UVs[16] = UVs[20] = FVector2D(0.f, 0.f)
229 Записывает в UVs[1] значение UVs[5] = UVs[9] = UVs[13] = UVs[17] = UVs[21] = FVector2D(0.f, 1.f)
230 Записывает в UVs[2] значение UVs[6] = UVs[10] = UVs[14] = UVs[18] = UVs[22] = FVector2D(1.f, 1.f)
231 Записывает в UVs[3] значение UVs[7] = UVs[11] = UVs[15] = UVs[19] = UVs[23] = FVector2D(1.f, 0.f)
```

<a id="sym-720354"></a>

## FindVertOverlaps

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 234 · function

```
void FindVertOverlaps(int32 TestVertIndex,const TArray<FVector> & Verts,TArray<int32> & VertOverlaps)
```

AST · строки 234–251

```
237 Если (TestVertIndex < Verts.Num())
239   Объявляет — const FVector TestVert = Verts[TestVertIndex];
241   Цикл — for (int32 VertIdx = 0; VertIdx < Verts.Num(); VertIdx++)
244     Если (TestVert.Equals(Verts[VertIdx]))
247       Вызывает VertOverlaps.Add(VertIdx)
```

<a id="sym-720355"></a>

## UKismetProceduralMeshLibrary::CalculateTangentsForMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 253 · function

```
void UKismetProceduralMeshLibrary::CalculateTangentsForMesh(const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector2D> & UVs,TArray<FVector> & Normals,TArray<FProcMeshTangent> & Tangents)
```

AST · строки 253–420

```
255 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_CalcTangents)
257 Если (Vertices.Num() == 0)
259   Завершает вызов без значения
263 Объявляет — const int32 NumTris = Triangles.Num() / 3;
265 Объявляет — const int32 NumVerts = Vertices.Num();
268 Объявляет — TMultiMap<int32, int32> VertToTriMap;
270 Объявляет — TMultiMap<int32, int32> VertToTriSmoothMap;
273 Объявляет — TArray<FVector3f> FaceTangentX, FaceTangentY, FaceTangentZ;
274 Вызывает FaceTangentX.AddUninitialized(NumTris)
275 Вызывает FaceTangentY.AddUninitialized(NumTris)
276 Вызывает FaceTangentZ.AddUninitialized(NumTris)
279 Цикл — for (int TriIdx = 0; TriIdx < NumTris; TriIdx++)
281   Объявляет — int32 CornerIndex[3];
282   Объявляет — FVector3f P[3];
284   Цикл — for (int32 CornerIdx = 0; CornerIdx < 3; CornerIdx++)
287     Объявляет — int32 VertIndex = FMath::Min(Triangles[(TriIdx * 3) + CornerIdx], NumVerts - 1);
289     Записывает в CornerIndex[CornerIdx] значение VertIndex
290     Записывает в P[CornerIdx] значение (FVector3f)Vertices[VertIndex]
293     Объявляет — TArray<int32> VertOverlaps;
294     Вызывает FindVertOverlaps(VertIndex, Vertices, VertOverlaps)
297     Вызывает VertToTriMap.AddUnique(VertIndex, TriIdx)
298     Вызывает VertToTriSmoothMap.AddUnique(VertIndex, TriIdx)
301     Цикл — for (int32 OverlapIdx = 0; OverlapIdx < VertOverlaps.Num(); OverlapIdx++)
304       Объявляет — int32 OverlapVertIdx = VertOverlaps[OverlapIdx];
307       Вызывает VertToTriSmoothMap.AddUnique(OverlapVertIdx, TriIdx)
310       Объявляет — TArray<int32> OverlapTris;
311       Вызывает VertToTriMap.MultiFind(OverlapVertIdx, OverlapTris)
312       Цикл — for (int32 OverlapTriIdx = 0; OverlapTriIdx < OverlapTris.Num(); OverlapTriIdx++)
314         Вызывает VertToTriSmoothMap.AddUnique(VertIndex, OverlapTris[OverlapTriIdx])
320   Объявляет — const FVector3f Edge21 = P[1] - P[2];
321   Объявляет — const FVector3f Edge20 = P[0] - P[2];
322   Объявляет — const FVector3f TriNormal = (Edge21 ^ Edge20).GetSafeNormal();
325   Если (UVs.Num() == Vertices.Num())
327     Объявляет — const FVector2D T1 = UVs[CornerIndex[0]];
328     Объявляет — const FVector2D T2 = UVs[CornerIndex[1]];
329     Объявляет — const FVector2D T3 = UVs[CornerIndex[2]];
331     Объявляет — FMatrix ParameterToLocal( FPlane(P[1].X - P[0].X, P[1].Y - P[0].Y, P[1].Z - P[0].Z, 0), FPlane(P[2].X - P[0].X, P[2].Y - P[0].Y, P[2].Z - P[0].Z, 0), FPlane(P[0].X, P[0].Y, P[0].Z, 0), FPlane(0, 0, 0, 1) );
338     Объявляет — FMatrix ParameterToTexture( FPlane(T2.X - T1.X, T2.Y - T1.Y, 0, 0), FPlane(T3.X - T1.X, T3.Y - T1.Y, 0, 0), FPlane(T1.X, T1.Y, 1, 0), FPlane(0, 0, 0, 1) );
346     Объявляет — const FMatrix TextureToLocal = ParameterToTexture.Inverse() * ParameterToLocal;
348     Записывает в FaceTangentX[TriIdx] значение FVector4f(TextureToLocal.TransformVector(FVector(1, 0, 0)).GetSafeNormal())
349     Записывает в FaceTangentY[TriIdx] значение FVector4f(TextureToLocal.TransformVector(FVector(0, 1, 0)).GetSafeNormal())
351   Иначе
353     Записывает в FaceTangentX[TriIdx] значение Edge20.GetSafeNormal()
354     Записывает в FaceTangentY[TriIdx] значение (FaceTangentX[TriIdx] ^ TriNormal).GetSafeNormal()
357   Записывает в FaceTangentZ[TriIdx] значение TriNormal
362 Объявляет — TArray<FVector3f> VertexTangentXSum, VertexTangentYSum, VertexTangentZSum;
363 Вызывает VertexTangentXSum.AddZeroed(NumVerts)
364 Вызывает VertexTangentYSum.AddZeroed(NumVerts)
365 Вызывает VertexTangentZSum.AddZeroed(NumVerts)
368 Цикл — for (int VertxIdx = 0; VertxIdx < Vertices.Num(); VertxIdx++)
371   Объявляет — TArray<int32> SmoothTris;
372   Вызывает VertToTriSmoothMap.MultiFind(VertxIdx, SmoothTris)
374   Цикл — for (int i = 0; i < SmoothTris.Num(); i++)
376     Объявляет — int32 TriIdx = SmoothTris[i];
377     Обновляет VertexTangentZSum[VertxIdx] операцией += с FaceTangentZ[TriIdx]
381   Объявляет — TArray<int32> TangentTris;
382   Вызывает VertToTriMap.MultiFind(VertxIdx, TangentTris)
384   Цикл — for (int i = 0; i < TangentTris.Num(); i++)
386     Объявляет — int32 TriIdx = TangentTris[i];
387     Обновляет VertexTangentXSum[VertxIdx] операцией += с FaceTangentX[TriIdx]
388     Обновляет VertexTangentYSum[VertxIdx] операцией += с FaceTangentY[TriIdx]
394 Вызывает Normals.Reset()
395 Вызывает Normals.AddUninitialized(NumVerts)
397 Вызывает Tangents.Reset()
398 Вызывает Tangents.AddUninitialized(NumVerts)
400 Цикл — for (int VertxIdx = 0; VertxIdx < NumVerts; VertxIdx++)
402   Объявляет — FVector3f& TangentX = VertexTangentXSum[VertxIdx];
403   Объявляет — FVector3f& TangentY = VertexTangentYSum[VertxIdx];
404   Объявляет — FVector3f& TangentZ = VertexTangentZSum[VertxIdx];
406   Вызывает TangentX.Normalize()
407   Вызывает TangentZ.Normalize()
409   Записывает в Normals[VertxIdx] значение (FVector)TangentZ
412   Обновляет TangentX операцией -= с TangentZ * (TangentZ | TangentX)
413   Вызывает TangentX.Normalize()
416   Объявляет — const bool bFlipBitangent = ((TangentZ ^ TangentX) | TangentY) < 0.f;
418   Записывает в Tangents[VertxIdx] значение FProcMeshTangent((FVector)TangentX, bFlipBitangent)
```

<a id="sym-720356"></a>

## GetNewIndexForOldVertIndex

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 422 · function

```
int32 GetNewIndexForOldVertIndex(int32 MeshVertIndex,TMap<int32,int32> & MeshToSectionVertMap,const FStaticMeshVertexBuffers & VertexBuffers,TArray<FVector> & Vertices,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

AST · строки 422–452

```
424 Объявляет — int32* NewIndexPtr = MeshToSectionVertMap.Find(MeshVertIndex);
425 Если (NewIndexPtr != nullptr)
427   Возвращает *NewIndexPtr
429 Иначе
432   Объявляет — int32 SectionVertIndex = Vertices.Add((FVector)VertexBuffers.PositionVertexBuffer.VertexPosition(MeshVertIndex));
435   Вызывает Normals.Add(FVector4(VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(MeshVertIndex)))
436   Вызывает check(Normals.Num() == Vertices.Num())
439   Вызывает UVs.Add(FVector2D(VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(MeshVertIndex, 0)))
440   Вызывает check(UVs.Num() == Vertices.Num())
443   Объявляет — FVector4 TangentX = (FVector4)VertexBuffers.StaticMeshVertexBuffer.VertexTangentX(MeshVertIndex);
444   Объявляет — FProcMeshTangent NewTangent(TangentX, TangentX.W < 0.f);
445   Вызывает Tangents.Add(NewTangent)
446   Вызывает check(Tangents.Num() == Vertices.Num())
448   Вызывает MeshToSectionVertMap.Add(MeshVertIndex, SectionVertIndex)
450   Возвращает SectionVertIndex
```

<a id="sym-720357"></a>

## UKismetProceduralMeshLibrary::GetSectionFromStaticMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 454 · function

```
void UKismetProceduralMeshLibrary::GetSectionFromStaticMesh(UStaticMesh * InMesh,int32 LODIndex,int32 SectionIndex,TArray<FVector> & Vertices,TArray<int32> & Triangles,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

AST · строки 454–499

```
456 Если ( InMesh != nullptr )
458   Если (!InMesh->bAllowCPUAccess)
460     Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("GetSectionFromStaticMeshStart", "Calling GetSectionFromStaticMesh on"))) ->AddToken(FUObjectToken::Create(InMesh)) ->AddToken(FTextToken::Create(LOCTEXT("GetSectionFromStaticMeshEnd", "but 'Allow CPU Access' is not enabled. This is required for converting StaticMesh to ProceduralMeshComponent in cooked builds.")))
466   Если (InMesh->GetRenderData() != nullptr && InMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
468     Объявляет — const FStaticMeshLODResources& LOD = InMesh->GetRenderData()->LODResources[LODIndex];
469     Если (LOD.Sections.IsValidIndex(SectionIndex))
472       Вызывает Vertices.Reset()
473       Вызывает Triangles.Reset()
474       Вызывает Normals.Reset()
475       Вызывает UVs.Reset()
476       Вызывает Tangents.Reset()
479       Объявляет — TMap<int32, int32> MeshToSectionVertMap;
481       Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
482       Объявляет — const uint32 OnePastLastIndex = Section.FirstIndex + Section.NumTriangles * 3;
483       Объявляет — FIndexArrayView Indices = LOD.IndexBuffer.GetArrayView();
486       Цикл — for (uint32 i = Section.FirstIndex; i < OnePastLastIndex; i++)
488         Объявляет — uint32 MeshVertIndex = Indices[i];
491         Объявляет — int32 SectionVertIndex = GetNewIndexForOldVertIndex(MeshVertIndex, MeshToSectionVertMap, LOD.VertexBuffers, Vertices, Normals, UVs, Tangents);
494         Вызывает Triangles.Add(SectionVertIndex)
```

<a id="sym-720358"></a>

## UKismetProceduralMeshLibrary::CopyProceduralMeshFromStaticMeshComponent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 501 · function

```
void UKismetProceduralMeshLibrary::CopyProceduralMeshFromStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,UProceduralMeshComponent * ProcMeshComponent,bool bCreateCollision)
```

AST · строки 501–556

```
503 Если ( StaticMeshComponent != nullptr && StaticMeshComponent->GetStaticMesh() != nullptr && ProcMeshComponent != nullptr )
507   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
511   Объявляет — int32 NumSections = StaticMesh->GetNumSections(LODIndex);
512   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
515     Объявляет — TArray<FVector> Vertices;
516     Объявляет — TArray<int32> Triangles;
517     Объявляет — TArray<FVector> Normals;
518     Объявляет — TArray<FVector2D> UVs;
519     Объявляет — TArray<FVector2D> UVs1;
520     Объявляет — TArray<FVector2D> UVs2;
521     Объявляет — TArray<FVector2D> UVs3;
522     Объявляет — TArray<FProcMeshTangent> Tangents;
525     Вызывает GetSectionFromStaticMesh(StaticMesh, LODIndex, SectionIndex, Vertices, Triangles, Normals, UVs, Tangents)
528     Объявляет — TArray<FLinearColor> DummyColors;
529     Вызывает ProcMeshComponent->CreateMeshSection_LinearColor(SectionIndex, Vertices, Triangles, Normals, UVs, UVs1, UVs2, UVs3, DummyColors, Tangents, bCreateCollision)
535   Вызывает ProcMeshComponent->ClearCollisionConvexMeshes()
537   Если (StaticMesh->GetBodySetup() != nullptr)
540     Объявляет — const int32 NumConvex = StaticMesh->GetBodySetup()->AggGeom.ConvexElems.Num();
541     Цикл — for (int ConvexIndex = 0; ConvexIndex < NumConvex; ConvexIndex++)
544       Объявляет — FKConvexElem& MeshConvex = StaticMesh->GetBodySetup()->AggGeom.ConvexElems[ConvexIndex];
545       Вызывает ProcMeshComponent->AddCollisionConvexMesh(MeshConvex.VertexData)
551   Цикл — for (int32 MatIndex = 0; MatIndex < StaticMeshComponent->GetNumMaterials(); MatIndex++)
553     Вызывает ProcMeshComponent->SetMaterial(MatIndex, StaticMeshComponent->GetMaterial(MatIndex))
```

<a id="sym-720359"></a>

## UKismetProceduralMeshLibrary::GetSectionFromProceduralMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 558 · function

```
void UKismetProceduralMeshLibrary::GetSectionFromProceduralMesh(UProceduralMeshComponent * InProcMesh,int32 SectionIndex,TArray<FVector> & Vertices,TArray<int32> & Triangles,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

AST · строки 558–589

```
560 Если (InProcMesh && SectionIndex >= 0 && SectionIndex < InProcMesh->GetNumSections())
562   Объявляет — const FProcMeshSection* Section = InProcMesh->GetProcMeshSection(SectionIndex);
564   Объявляет — const int32 NumOutputVerts = Section->ProcVertexBuffer.Num();
567   Вызывает Vertices.SetNumUninitialized(NumOutputVerts)
568   Вызывает Normals.SetNumUninitialized(NumOutputVerts)
569   Вызывает UVs.SetNumUninitialized(NumOutputVerts)
570   Вызывает Tangents.SetNumUninitialized(NumOutputVerts)
572   Цикл — for (int32 VertIdx = 0; VertIdx < NumOutputVerts; VertIdx++)
574     Объявляет — const FProcMeshVertex& Vert = Section->ProcVertexBuffer[VertIdx];
575     Записывает в Vertices[VertIdx] значение Vert.Position
576     Записывает в Normals[VertIdx] значение Vert.Normal
577     Записывает в UVs[VertIdx] значение Vert.UV0
578     Записывает в Tangents[VertIdx] значение Vert.Tangent
582   Объявляет — const int32 NumIndices = Section->ProcIndexBuffer.Num();
583   Вызывает Triangles.SetNumUninitialized(NumIndices)
584   Цикл — for (int32 IndexIdx = 0; IndexIdx < NumIndices; IndexIdx++)
586     Записывает в Triangles[IndexIdx] значение Section->ProcIndexBuffer[IndexIdx]
```

<a id="sym-720360"></a>

## BoxPlaneCompare

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 595 · function

```
int32 BoxPlaneCompare(FBox InBox,const FPlane & InPlane)
```

AST · строки 595–618

```
597 Объявляет — FVector BoxCenter, BoxExtents;
598 Вызывает InBox.GetCenterAndExtents(BoxCenter, BoxExtents)
601 Объявляет — FVector::FReal BoxCenterDist = InPlane.PlaneDot(BoxCenter);
604 Объявляет — FVector::FReal BoxSize = FVector::BoxPushOut(InPlane, BoxExtents);
606 Если (BoxCenterDist > BoxSize)
608   Возвращает 1
610 Иначе
610   Если (BoxCenterDist < -BoxSize)
612     Возвращает -1
614   Иначе
616     Возвращает 0
```

<a id="sym-720361"></a>

## InterpolateVert

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 621 · function

```
FProcMeshVertex InterpolateVert(const FProcMeshVertex & V0,const FProcMeshVertex & V1,float Alpha)
```

AST · строки 621–647

```
623 Объявляет — FProcMeshVertex Result;
626 Если (FMath::IsNaN(Alpha) || !FMath::IsFinite(Alpha))
628   Записывает в Result значение V1
629   Возвращает Result
632 Записывает в Result.Position значение FMath::Lerp(V0.Position, V1.Position, Alpha)
634 Записывает в Result.Normal значение FMath::Lerp(V0.Normal, V1.Normal, Alpha)
636 Записывает в Result.Tangent.TangentX значение FMath::Lerp(V0.Tangent.TangentX, V1.Tangent.TangentX, Alpha)
637 Записывает в Result.Tangent.bFlipTangentY значение V0.Tangent.bFlipTangentY
639 Записывает в Result.UV0 значение FMath::Lerp(V0.UV0, V1.UV0, Alpha)
641 Записывает в Result.Color.R значение FMath::Clamp(FMath::TruncToInt(FMath::Lerp(float(V0.Color.R), float(V1.Color.R), Alpha)), 0, 255)
642 Записывает в Result.Color.G значение FMath::Clamp(FMath::TruncToInt(FMath::Lerp(float(V0.Color.G), float(V1.Color.G), Alpha)), 0, 255)
643 Записывает в Result.Color.B значение FMath::Clamp(FMath::TruncToInt(FMath::Lerp(float(V0.Color.B), float(V1.Color.B), Alpha)), 0, 255)
644 Записывает в Result.Color.A значение FMath::Clamp(FMath::TruncToInt(FMath::Lerp(float(V0.Color.A), float(V1.Color.A), Alpha)), 0, 255)
646 Возвращает Result
```

<a id="sym-720362"></a>

## Transform2DPolygonTo3D

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 650 · function

```
void Transform2DPolygonTo3D(const FUtilPoly2D & InPoly,const FMatrix & InMatrix,TArray<FProcMeshVertex> & OutVerts,FBox & OutBox)
```

AST · строки 650–672

```
652 Объявляет — FVector3f PolyNormal = (FVector3f)-InMatrix.GetUnitAxis(EAxis::Z);
653 Объявляет — FProcMeshTangent PolyTangent(InMatrix.GetUnitAxis(EAxis::X), false);
655 Цикл — for (int32 VertexIndex = 0; VertexIndex < InPoly.Verts.Num(); VertexIndex++)
657   Объявляет — const FUtilVertex2D& InVertex = InPoly.Verts[VertexIndex];
659   Объявляет — FProcMeshVertex NewVert;
661   Записывает в NewVert.Position значение InMatrix.TransformPosition(FVector(InVertex.Pos.X, InVertex.Pos.Y, 0.f))
662   Записывает в NewVert.Normal значение (FVector)PolyNormal
663   Записывает в NewVert.Tangent значение PolyTangent
664   Записывает в NewVert.Color значение InVertex.Color
665   Записывает в NewVert.UV0 значение InVertex.UV
667   Вызывает OutVerts.Add(NewVert)
670   Обновляет OutBox операцией += с NewVert.Position
```

<a id="sym-720363"></a>

## TriangulatePoly

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 675 · function

```
bool TriangulatePoly(TArray<uint32> & OutTris,const TArray<FProcMeshVertex> & PolyVerts,int32 VertBase,const FVector3f & PolyNormal)
```

AST · строки 675–765

```
678 Объявляет — int32 NumVerts = PolyVerts.Num() - VertBase;
679 Если (NumVerts < 3)
681   Вызывает OutTris.Add(0)
682   Вызывает OutTris.Add(2)
683   Вызывает OutTris.Add(1)
686   Возвращает true
690 Объявляет — const int32 TriBase = OutTris.Num();
693 Объявляет — TArray<int32> VertIndices;
694 Вызывает VertIndices.AddUninitialized(NumVerts)
695 Цикл — for (int VertIndex = 0; VertIndex < NumVerts; VertIndex++)
697   Записывает в VertIndices[VertIndex] значение VertBase + VertIndex
701 Цикл с условием — while (VertIndices.Num() >= 3)
704   Объявляет — bool bFoundEar = false;
705   Цикл — for (int32 EarVertexIndex = 0; EarVertexIndex < VertIndices.Num(); EarVertexIndex++)
708     Объявляет — const int32 AIndex = (EarVertexIndex == 0) ? VertIndices.Num() - 1 : EarVertexIndex - 1;
709     Объявляет — const int32 BIndex = EarVertexIndex;
710     Объявляет — const int32 CIndex = (EarVertexIndex + 1) % VertIndices.Num();
712     Объявляет — const FProcMeshVertex& AVert = PolyVerts[VertIndices[AIndex]];
713     Объявляет — const FProcMeshVertex& BVert = PolyVerts[VertIndices[BIndex]];
714     Объявляет — const FProcMeshVertex& CVert = PolyVerts[VertIndices[CIndex]];
717     Объявляет — const FVector3f ABEdge = FVector3f(BVert.Position - AVert.Position);
718     Объявляет — const FVector3f ACEdge = FVector3f(CVert.Position - AVert.Position);
719     Объявляет — const float TriangleDeterminant = (ABEdge ^ ACEdge) | PolyNormal;
720     Если (TriangleDeterminant > 0.f)
722       Переходит к следующей итерации — continue;
725     Объявляет — bool bFoundVertInside = false;
727     Цикл — for (int32 VertexIndex = 0; VertexIndex < VertIndices.Num(); VertexIndex++)
729       Объявляет — const FProcMeshVertex& TestVert = PolyVerts[VertIndices[VertexIndex]];
731       Если ( VertexIndex != AIndex && VertexIndex != BIndex && VertexIndex != CIndex && FGeomTools::PointInTriangle((FVector3f)AVert.Position, (FVector3f)BVert.Position, (FVector3f)CVert.Position, (FVector3f)TestVert.Position) )
736         Записывает в bFoundVertInside значение true
737         Выходит из ближайшего цикла или switch — break;
742     Если (!bFoundVertInside)
744       Вызывает OutTris.Add(VertIndices[AIndex])
745       Вызывает OutTris.Add(VertIndices[CIndex])
746       Вызывает OutTris.Add(VertIndices[BIndex])
749       Вызывает VertIndices.RemoveAt(EarVertexIndex)
751       Записывает в bFoundEar значение true
752       Выходит из ближайшего цикла или switch — break;
757   Если (!bFoundEar)
759     Вызывает OutTris.SetNum(TriBase, EAllowShrinking::Yes)
760     Возвращает false
764 Возвращает true
```

<a id="sym-720364"></a>

## SliceConvexElem

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 768 · function

```
void SliceConvexElem(const FKConvexElem & InConvex,const FPlane & SlicePlane,TArray<FVector> & OutConvexVerts)
```

AST · строки 768–787

```
771 Объявляет — TArray<FPlane> ConvexPlanes;
772 Вызывает InConvex.GetPlanes(ConvexPlanes)
774 Если (ConvexPlanes.Num() >= 4)
777   Вызывает ConvexPlanes.Add(SlicePlane.Flip())
780   Объявляет — FKConvexElem SlicedElem;
781   Объявляет — bool bSuccess = SlicedElem.HullFromPlanes(ConvexPlanes, InConvex.VertexData);
782   Если (bSuccess)
784     Записывает в OutConvexVerts значение SlicedElem.VertexData
```

<a id="sym-720365"></a>

## UKismetProceduralMeshLibrary::SliceProceduralMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/KismetProceduralMeshLibrary.cpp, строка 789 · function

```
void UKismetProceduralMeshLibrary::SliceProceduralMesh(UProceduralMeshComponent * InProcMesh,FVector PlanePosition,FVector PlaneNormal,bool bCreateOtherHalf,UProceduralMeshComponent * & OutOtherHalfProcMesh,EProcMeshSliceCapOption CapOption,UMaterialInterface * CapMaterial)
```

AST · строки 789–1236

```
791 Если (InProcMesh != nullptr)
794   Объявляет — FTransform ProcCompToWorld = InProcMesh->GetComponentToWorld();
795   Объявляет — FVector LocalPlanePos = ProcCompToWorld.InverseTransformPosition(PlanePosition);
796   Объявляет — FVector LocalPlaneNormal = ProcCompToWorld.GetScale3D() * ProcCompToWorld.InverseTransformVectorNoScale(PlaneNormal);
797   Записывает в LocalPlaneNormal значение LocalPlaneNormal.GetSafeNormal()
799   Объявляет — FPlane SlicePlane(LocalPlanePos, LocalPlaneNormal);
802   Объявляет — TArray<FProcMeshSection> OtherSections;
804   Объявляет — TArray<UMaterialInterface*> OtherMaterials;
807   Объявляет — TArray<FUtilEdge3D> ClipEdges;
809   Цикл — for (int32 SectionIndex = 0; SectionIndex < InProcMesh->GetNumSections(); SectionIndex++)
811     Объявляет — FProcMeshSection* BaseSection = InProcMesh->GetProcMeshSection(SectionIndex);
813     Если (BaseSection != nullptr && BaseSection->ProcIndexBuffer.Num() > 0 && BaseSection->ProcVertexBuffer.Num() > 0)
816       Объявляет — int32 BoxCompare = BoxPlaneCompare(BaseSection->SectionLocalBox, SlicePlane);
819       Если (BoxCompare == -1)
822         Если (bCreateOtherHalf)
824           Вызывает OtherSections.Add(*BaseSection)
825           Вызывает OtherMaterials.Add(InProcMesh->GetMaterial(SectionIndex))
828         Вызывает InProcMesh->ClearMeshSection(SectionIndex)
831       Иначе
831         Если (BoxCompare == 1)
836         Иначе
839           Объявляет — FProcMeshSection NewSection;
842           Объявляет — FProcMeshSection* NewOtherSection = nullptr;
843           Если (bCreateOtherHalf)
845             Объявляет — int32 OtherSectionIndex = OtherSections.Add(FProcMeshSection());
846             Записывает в NewOtherSection значение &OtherSections[OtherSectionIndex]
848             Вызывает OtherMaterials.Add(InProcMesh->GetMaterial(SectionIndex))
852           Объявляет — TMap<int32, int32> BaseToSlicedVertIndex;
853           Объявляет — TMap<int32, int32> BaseToOtherSlicedVertIndex;
855           Объявляет — const int32 NumBaseVerts = BaseSection->ProcVertexBuffer.Num();
858           Объявляет — TArray<float> VertDistance;
859           Вызывает VertDistance.AddUninitialized(NumBaseVerts)
862           Цикл — for (int32 BaseVertIndex = 0; BaseVertIndex < NumBaseVerts; BaseVertIndex++)
864             Объявляет — FProcMeshVertex& BaseVert = BaseSection->ProcVertexBuffer[BaseVertIndex];
867             Записывает в VertDistance[BaseVertIndex] значение SlicePlane.PlaneDot(BaseVert.Position)
870             Если (VertDistance[BaseVertIndex] > 0.f)
873               Объявляет — int32 SlicedVertIndex = NewSection.ProcVertexBuffer.Add(BaseVert);
875               Обновляет NewSection.SectionLocalBox операцией += с BaseVert.Position
877               Вызывает BaseToSlicedVertIndex.Add(BaseVertIndex, SlicedVertIndex)
880             Иначе
880               Если (NewOtherSection != nullptr)
882                 Объявляет — int32 SlicedVertIndex = NewOtherSection->ProcVertexBuffer.Add(BaseVert);
883                 Обновляет NewOtherSection->SectionLocalBox операцией += с BaseVert.Position
884                 Вызывает BaseToOtherSlicedVertIndex.Add(BaseVertIndex, SlicedVertIndex)
890           Цикл — for (int32 BaseIndex = 0; BaseIndex < BaseSection->ProcIndexBuffer.Num(); BaseIndex += 3)
892             Объявляет — int32 BaseV[3];
893             Объявляет — int32* SlicedV[3];
894             Объявляет — int32* SlicedOtherV[3];
897             Цикл — for (int32 i = 0; i < 3; i++)
900               Записывает в BaseV[i] значение BaseSection->ProcIndexBuffer[BaseIndex + i]
902               Записывает в SlicedV[i] значение BaseToSlicedVertIndex.Find(BaseV[i])
904               Если (bCreateOtherHalf)
906                 Записывает в SlicedOtherV[i] значение BaseToOtherSlicedVertIndex.Find(BaseV[i])
908                 Вызывает check((SlicedV[i] != nullptr) != (SlicedOtherV[i] != nullptr))
913             Если (SlicedV[0] != nullptr && SlicedV[1] != nullptr && SlicedV[2] != nullptr)
915               Вызывает NewSection.ProcIndexBuffer.Add(*SlicedV[0])
916               Вызывает NewSection.ProcIndexBuffer.Add(*SlicedV[1])
917               Вызывает NewSection.ProcIndexBuffer.Add(*SlicedV[2])
920             Иначе
920               Если (SlicedV[0] == nullptr && SlicedV[1] == nullptr && SlicedV[2] == nullptr)
923                 Если (NewOtherSection != nullptr)
925                   Вызывает NewOtherSection->ProcIndexBuffer.Add(*SlicedOtherV[0])
926                   Вызывает NewOtherSection->ProcIndexBuffer.Add(*SlicedOtherV[1])
927                   Вызывает NewOtherSection->ProcIndexBuffer.Add(*SlicedOtherV[2])
931               Иначе
933                 Объявляет — int32 FinalVerts[4];
934                 Объявляет — int32 NumFinalVerts = 0;
936                 Объявляет — int32 OtherFinalVerts[4];
937                 Объявляет — int32 NumOtherFinalVerts = 0;
939                 Объявляет — FUtilEdge3D NewClipEdge;
940                 Объявляет — int32 ClippedEdges = 0;
942                 Объявляет — float PlaneDist[3];
943                 Записывает в PlaneDist[0] значение VertDistance[BaseV[0]]
944                 Записывает в PlaneDist[1] значение VertDistance[BaseV[1]]
945                 Записывает в PlaneDist[2] значение VertDistance[BaseV[2]]
947                 Цикл — for (int32 EdgeIdx = 0; EdgeIdx < 3; EdgeIdx++)
949                   Объявляет — int32 ThisVert = EdgeIdx;
952                   Если (SlicedV[ThisVert] != nullptr)
954                     Вызывает check(NumFinalVerts < 4)
955                     Записывает в FinalVerts[NumFinalVerts++] значение *SlicedV[ThisVert]
958                   Иначе
958                     Если (bCreateOtherHalf)
960                       Вызывает check(NumOtherFinalVerts < 4)
961                       Записывает в OtherFinalVerts[NumOtherFinalVerts++] значение *SlicedOtherV[ThisVert]
965                   Объявляет — int32 NextVert = (EdgeIdx + 1) % 3;
967                   Если ((SlicedV[EdgeIdx] == nullptr) != (SlicedV[NextVert] == nullptr))
970                     Объявляет — float Alpha = -PlaneDist[ThisVert] / (PlaneDist[NextVert] - PlaneDist[ThisVert]);
972                     Объявляет — FProcMeshVertex InterpVert = InterpolateVert(BaseSection->ProcVertexBuffer[BaseV[ThisVert]], BaseSection->ProcVertexBuffer[BaseV[NextVert]], FMath::Clamp(Alpha, 0.0f, 1.0f));
975                     Объявляет — int32 InterpVertIndex = NewSection.ProcVertexBuffer.Add(InterpVert);
977                     Обновляет NewSection.SectionLocalBox операцией += с InterpVert.Position
980                     Вызывает check(NumFinalVerts < 4)
981                     Записывает в FinalVerts[NumFinalVerts++] значение InterpVertIndex
984                     Если (NewOtherSection != nullptr)
986                       Объявляет — int32 OtherInterpVertIndex = NewOtherSection->ProcVertexBuffer.Add(InterpVert);
987                       Обновляет NewOtherSection->SectionLocalBox операцией += с InterpVert.Position
988                       Вызывает check(NumOtherFinalVerts < 4)
989                       Записывает в OtherFinalVerts[NumOtherFinalVerts++] значение OtherInterpVertIndex
993                     Вызывает check(ClippedEdges < 2)
994                     Если (ClippedEdges == 0)
996                       Записывает в NewClipEdge.V0 значение (FVector3f)InterpVert.Position
998                     Иначе
1000                       Записывает в NewClipEdge.V1 значение (FVector3f)InterpVert.Position
1003                     Операция — ClippedEdges++
1008                 Цикл — for (int32 VertexIndex = 2; VertexIndex < NumFinalVerts; VertexIndex++)
1010                   Вызывает NewSection.ProcIndexBuffer.Add(FinalVerts[0])
1011                   Вызывает NewSection.ProcIndexBuffer.Add(FinalVerts[VertexIndex - 1])
1012                   Вызывает NewSection.ProcIndexBuffer.Add(FinalVerts[VertexIndex])
1016                 Если (NewOtherSection != nullptr)
1018                   Цикл — for (int32 VertexIndex = 2; VertexIndex < NumOtherFinalVerts; VertexIndex++)
1020                     Вызывает NewOtherSection->ProcIndexBuffer.Add(OtherFinalVerts[0])
1021                     Вызывает NewOtherSection->ProcIndexBuffer.Add(OtherFinalVerts[VertexIndex - 1])
1022                     Вызывает NewOtherSection->ProcIndexBuffer.Add(OtherFinalVerts[VertexIndex])
1026                 Вызывает check(ClippedEdges != 1)
1029                 Если (ClippedEdges == 2)
1031                   Вызывает ClipEdges.Add(NewClipEdge)
1037           Если (NewOtherSection != nullptr && (NewOtherSection->ProcIndexBuffer.Num() == 0 || NewOtherSection->ProcVertexBuffer.Num() == 0))
1039             Вызывает OtherSections.RemoveAt(OtherSections.Num() - 1)
1043           Если (NewSection.ProcIndexBuffer.Num() > 0 && NewSection.ProcVertexBuffer.Num() > 0)
1046             Вызывает InProcMesh->SetProcMeshSection(SectionIndex, NewSection)
1049           Иначе
1051             Вызывает InProcMesh->ClearMeshSection(SectionIndex)
1058   Если (CapOption != EProcMeshSliceCapOption::NoCap && ClipEdges.Num() > 0)
1060     Объявляет — FProcMeshSection CapSection;
1061     Объявляет — int32 CapSectionIndex = INDEX_NONE;
1064     Если (CapOption == EProcMeshSliceCapOption::UseLastSectionForCap)
1066       Записывает в CapSectionIndex значение InProcMesh->GetNumSections() - 1
1067       Записывает в CapSection значение *InProcMesh->GetProcMeshSection(CapSectionIndex)
1070     Иначе
1072       Записывает в CapSectionIndex значение InProcMesh->GetNumSections()
1076     Объявляет — TArray<FUtilEdge2D> Edges2D;
1077     Объявляет — FUtilPoly2DSet PolySet;
1078     Вызывает FGeomTools::ProjectEdges(Edges2D, PolySet.PolyToWorld, ClipEdges, SlicePlane)
1081     Вызывает FGeomTools::Buid2DPolysFromEdges(PolySet.Polys, Edges2D, FColor(255, 255, 255, 255))
1084     Объявляет — int32 CapVertBase = CapSection.ProcVertexBuffer.Num();
1085     Объявляет — int32 CapIndexBase = CapSection.ProcIndexBuffer.Num();
1088     Цикл — for (int32 PolyIdx = 0; PolyIdx < PolySet.Polys.Num(); PolyIdx++)
1091       Вызывает FGeomTools::GeneratePlanarTilingPolyUVs(PolySet.Polys[PolyIdx], 64.f)
1094       Объявляет — int32 PolyVertBase = CapSection.ProcVertexBuffer.Num();
1097       Вызывает Transform2DPolygonTo3D(PolySet.Polys[PolyIdx], PolySet.PolyToWorld, CapSection.ProcVertexBuffer, CapSection.SectionLocalBox)
1100       Вызывает TriangulatePoly(CapSection.ProcIndexBuffer, CapSection.ProcVertexBuffer, PolyVertBase, (FVector3f)LocalPlaneNormal)
1104     Вызывает InProcMesh->SetProcMeshSection(CapSectionIndex, CapSection)
1107     Если (CapOption == EProcMeshSliceCapOption::CreateNewSectionForCap)
1109       Вызывает InProcMesh->SetMaterial(CapSectionIndex, CapMaterial)
1113     Если (bCreateOtherHalf)
1116       Объявляет — FProcMeshSection* OtherCapSection;
1117       Если (CapOption == EProcMeshSliceCapOption::CreateNewSectionForCap)
1119         Вызывает OtherSections.Add(FProcMeshSection())
1120         Вызывает OtherMaterials.Add(CapMaterial)
1122       Записывает в OtherCapSection значение &OtherSections.Last()
1125       Объявляет — int32 OtherCapVertBase = OtherCapSection->ProcVertexBuffer.Num();
1128       Цикл — for (int32 VertIdx = CapVertBase; VertIdx < CapSection.ProcVertexBuffer.Num(); VertIdx++)
1130         Объявляет — FProcMeshVertex OtherCapVert = CapSection.ProcVertexBuffer[VertIdx];
1133         Обновляет OtherCapVert.Normal операцией *= с -1.f
1134         Обновляет OtherCapVert.Tangent.TangentX операцией *= с -1.f
1137         Вызывает OtherCapSection->ProcVertexBuffer.Add(OtherCapVert)
1139         Обновляет OtherCapSection->SectionLocalBox операцией += с OtherCapVert.Position
1143       Объявляет — int32 VertOffset = OtherCapVertBase - CapVertBase;
1146       Цикл — for (int32 IndexIdx = CapIndexBase; IndexIdx < CapSection.ProcIndexBuffer.Num(); IndexIdx += 3)
1149         Вызывает OtherCapSection->ProcIndexBuffer.Add(CapSection.ProcIndexBuffer[IndexIdx + 0] + VertOffset)
1150         Вызывает OtherCapSection->ProcIndexBuffer.Add(CapSection.ProcIndexBuffer[IndexIdx + 2] + VertOffset)
1151         Вызывает OtherCapSection->ProcIndexBuffer.Add(CapSection.ProcIndexBuffer[IndexIdx + 1] + VertOffset)
1157   Объявляет — TArray< TArray<FVector> > SlicedCollision;
1158   Объявляет — TArray< TArray<FVector> > OtherSlicedCollision;
1160   Объявляет — UBodySetup* ProcMeshBodySetup = InProcMesh->GetBodySetup();
1162   Цикл — for (int32 ConvexIndex = 0; ConvexIndex < ProcMeshBodySetup->AggGeom.ConvexElems.Num(); ConvexIndex++)
1164     Объявляет — FKConvexElem& BaseConvex = ProcMeshBodySetup->AggGeom.ConvexElems[ConvexIndex];
1166     Объявляет — int32 BoxCompare = BoxPlaneCompare(BaseConvex.ElemBox, SlicePlane);
1169     Если (BoxCompare == -1)
1171       Если (bCreateOtherHalf)
1173         Вызывает OtherSlicedCollision.Add(BaseConvex.VertexData)
1177     Иначе
1177       Если (BoxCompare == 1)
1179         Вызывает SlicedCollision.Add(BaseConvex.VertexData)
1182       Иначе
1184         Объявляет — TArray<FVector> SlicedConvexVerts;
1185         Вызывает SliceConvexElem(BaseConvex, SlicePlane, SlicedConvexVerts)
1187         Если (SlicedConvexVerts.Num() >= 4)
1189           Вызывает SlicedCollision.Add(SlicedConvexVerts)
1193         Если (bCreateOtherHalf)
1195           Объявляет — TArray<FVector> OtherSlicedConvexVerts;
1196           Вызывает SliceConvexElem(BaseConvex, SlicePlane.Flip(), OtherSlicedConvexVerts)
1197           Если (OtherSlicedConvexVerts.Num() >= 4)
1199             Вызывает OtherSlicedCollision.Add(OtherSlicedConvexVerts)
1206   Вызывает InProcMesh->SetCollisionConvexMeshes(SlicedCollision)
1209   Если (bCreateOtherHalf)
1212     Записывает в OutOtherHalfProcMesh значение NewObject<UProceduralMeshComponent>(InProcMesh->GetOuter())
1215     Вызывает OutOtherHalfProcMesh->SetWorldTransform(InProcMesh->GetComponentTransform())
1218     Цикл — for (int32 SectionIndex = 0; SectionIndex < OtherSections.Num(); SectionIndex++)
1220       Вызывает OutOtherHalfProcMesh->SetProcMeshSection(SectionIndex, OtherSections[SectionIndex])
1221       Вызывает OutOtherHalfProcMesh->SetMaterial(SectionIndex, OtherMaterials[SectionIndex])
1225     Вызывает OutOtherHalfProcMesh->SetCollisionProfileName(InProcMesh->GetCollisionProfileName())
1226     Вызывает OutOtherHalfProcMesh->SetCollisionEnabled(InProcMesh->GetCollisionEnabled())
1227     Записывает в OutOtherHalfProcMesh->bUseComplexAsSimpleCollision значение InProcMesh->bUseComplexAsSimpleCollision
1230     Вызывает OutOtherHalfProcMesh->SetCollisionConvexMeshes(OtherSlicedCollision)
1233     Вызывает OutOtherHalfProcMesh->RegisterComponent()
```

<a id="sym-720366"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProceduralComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-720367"></a>

## FProcMeshProxySection::FProcMeshProxySection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 58 · function

```
FProcMeshProxySection::FProcMeshProxySection(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 58–62

```
59 Инициализирует — : Material(NULL) , VertexFactory(InFeatureLevel, "FProcMeshProxySection") , bSectionVisible(true)
62 Пустое тело функции.
```

<a id="sym-720368"></a>

## ConvertProcMeshToDynMeshVertex

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 78 · function

```
void ConvertProcMeshToDynMeshVertex(FDynamicMeshVertex & Vert,const FProcMeshVertex & ProcVert)
```

AST · строки 78–89

```
80 Записывает в Vert.Position значение (FVector3f)ProcVert.Position
81 Записывает в Vert.Color значение ProcVert.Color
82 Записывает в Vert.TextureCoordinate[0] значение FVector2f(ProcVert.UV0)
83 Записывает в Vert.TextureCoordinate[1] значение FVector2f(ProcVert.UV1)
84 Записывает в Vert.TextureCoordinate[2] значение FVector2f(ProcVert.UV2)
85 Записывает в Vert.TextureCoordinate[3] значение FVector2f(ProcVert.UV3)
86 Записывает в Vert.TangentX значение ProcVert.Tangent.TangentX
87 Записывает в Vert.TangentZ значение ProcVert.Normal
88 Записывает в Vert.TangentZ.Vector.W значение ProcVert.Tangent.bFlipTangentY ? -127 : 127
```

<a id="sym-720369"></a>

## FProceduralMeshSceneProxy::GetTypeHash

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 95 · function

```
SIZE_T FProceduralMeshSceneProxy::GetTypeHash() const
```

AST · строки 95–99

```
97 Объявляет — static size_t UniquePointer;
98 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-720370"></a>

## FProceduralMeshSceneProxy::FProceduralMeshSceneProxy

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 101 · function

```
FProceduralMeshSceneProxy::FProceduralMeshSceneProxy(UProceduralMeshComponent * Component)
```

AST · строки 101–184

```
102 Инициализирует — : FPrimitiveSceneProxy(Component) , BodySetup(Component->GetBodySetup()) , MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform()))
107 Объявляет — const int32 NumSections = Component->ProcMeshSections.Num();
108 Вызывает Sections.AddZeroed(NumSections)
109 Цикл — for (int SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
111   Объявляет — FProcMeshSection& SrcSection = Component->ProcMeshSections[SectionIdx];
112   Если (SrcSection.ProcIndexBuffer.Num() > 0 && SrcSection.ProcVertexBuffer.Num() > 0)
114     Объявляет — FProcMeshProxySection* NewSection = new FProcMeshProxySection(GetScene().GetFeatureLevel());
117     Объявляет — const int32 NumVerts = SrcSection.ProcVertexBuffer.Num();
121     Объявляет — TArray<FDynamicMeshVertex> Vertices;
122     Вызывает Vertices.SetNumUninitialized(NumVerts)
124     Цикл — for (int VertIdx = 0; VertIdx < NumVerts; VertIdx++)
126       Объявляет — const FProcMeshVertex& ProcVert = SrcSection.ProcVertexBuffer[VertIdx];
127       Объявляет — FDynamicMeshVertex& Vert = Vertices[VertIdx];
128       Вызывает ConvertProcMeshToDynMeshVertex(Vert, ProcVert)
132     Записывает в NewSection->IndexBuffer.Indices значение SrcSection.ProcIndexBuffer
134     Вызывает NewSection->VertexBuffers.InitFromDynamicVertex(&NewSection->VertexFactory, Vertices, 4)
137     Вызывает BeginInitResource(&NewSection->VertexBuffers.PositionVertexBuffer)
138     Вызывает BeginInitResource(&NewSection->VertexBuffers.StaticMeshVertexBuffer)
139     Вызывает BeginInitResource(&NewSection->VertexBuffers.ColorVertexBuffer)
140     Вызывает BeginInitResource(&NewSection->IndexBuffer)
141     Вызывает BeginInitResource(&NewSection->VertexFactory)
144     Записывает в NewSection->Material значение Component->GetMaterial(SectionIdx)
145     Если (NewSection->Material == NULL)
147       Записывает в NewSection->Material значение UMaterial::GetDefaultMaterial(MD_Surface)
151     Записывает в NewSection->bSectionVisible значение SrcSection.bSectionVisible
154     Записывает в Sections[SectionIdx] значение NewSection
156     Ветка препроцессора — #if RHI_RAYTRACING
157       Если (IsRayTracingEnabled())
159         Вызывает ENQUEUE_RENDER_COMMAND(InitProceduralMeshRayTracingGeometry)( [this, DebugName = Component->GetFName(), NewSection](FRHICommandListImmediate& RHICmdList) { FRayTracingGeometryInitializer Initializer; Initializer.DebugName = DebugName; Initializer.IndexBuffer = NewSection->IndexBuffer.IndexBufferRHI; Initializer.TotalPrimitiveCount = NewSection->IndexBuffer.Indices.Num() / 3; Initializer.GeometryType = RTGT_Triangles; Initializer.bFastBuild = true; Initializer.bAllowUpdate = false; FRayTracingGeometrySegment Segment; Segment.VertexBuffer = NewSection->VertexBuffers.PositionVertexBuffer.VertexBufferRHI; Segment.MaxVertices = NewSection->VertexBuffers.PositionVertexBuffer.GetNumVertices(); Segment.NumPrimitives = Initializer.TotalPrimitiveCount; Initializer.Segments.Add(Segment); NewSection->RayTracingGeometry.SetInitializer(Initializer); NewSection->RayTracingGeometry.InitResource(RHICmdList); })
```

<a id="sym-720371"></a>

## FProceduralMeshSceneProxy::FProceduralMeshSceneProxy::__anonddd8e6350102

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 161 · function

```
FProceduralMeshSceneProxy::FProceduralMeshSceneProxy::__anonddd8e6350102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 161–179

```
160 Захват лямбды — [this, DebugName = Component->GetFName(), NewSection]
162 Объявляет — FRayTracingGeometryInitializer Initializer;
163 Записывает в Initializer.DebugName значение DebugName
164 Записывает в Initializer.IndexBuffer значение NewSection->IndexBuffer.IndexBufferRHI
165 Записывает в Initializer.TotalPrimitiveCount значение NewSection->IndexBuffer.Indices.Num() / 3
166 Записывает в Initializer.GeometryType значение RTGT_Triangles
167 Записывает в Initializer.bFastBuild значение true
168 Записывает в Initializer.bAllowUpdate значение false
170 Объявляет — FRayTracingGeometrySegment Segment;
171 Записывает в Segment.VertexBuffer значение NewSection->VertexBuffers.PositionVertexBuffer.VertexBufferRHI
172 Записывает в Segment.MaxVertices значение NewSection->VertexBuffers.PositionVertexBuffer.GetNumVertices()
173 Записывает в Segment.NumPrimitives значение Initializer.TotalPrimitiveCount
175 Вызывает Initializer.Segments.Add(Segment)
177 Вызывает NewSection->RayTracingGeometry.SetInitializer(Initializer)
178 Вызывает NewSection->RayTracingGeometry.InitResource(RHICmdList)
```

<a id="sym-720372"></a>

## FProceduralMeshSceneProxy::~FProceduralMeshSceneProxy

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 186 · function

```
FProceduralMeshSceneProxy::~FProceduralMeshSceneProxy()
```

AST · строки 186–205

```
188 Перебор — for (FProcMeshProxySection* Section : Sections)
190   Если (Section != nullptr)
192     Вызывает Section->VertexBuffers.PositionVertexBuffer.ReleaseResource()
193     Вызывает Section->VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
194     Вызывает Section->VertexBuffers.ColorVertexBuffer.ReleaseResource()
195     Вызывает Section->IndexBuffer.ReleaseResource()
196     Вызывает Section->VertexFactory.ReleaseResource()
198     Ветка препроцессора — #if RHI_RAYTRACING
199       Вызывает Section->RayTracingGeometry.ReleaseResource()
202     Операция — delete Section
```

<a id="sym-720373"></a>

## FProceduralMeshSceneProxy::UpdateSection_RenderThread

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 208 · function

```
void FProceduralMeshSceneProxy::UpdateSection_RenderThread(FRHICommandListBase & RHICmdList,FProcMeshSectionUpdateData * SectionData)
```

AST · строки 208–296

```
210 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_UpdateSectionRT)
213 Если ( SectionData != nullptr)
216   Если (SectionData->TargetSection < Sections.Num() && Sections[SectionData->TargetSection] != nullptr)
219     Объявляет — FProcMeshProxySection* Section = Sections[SectionData->TargetSection];
222     Объявляет — const int32 NumVerts = SectionData->NewVertexBuffer.Num();
225     Цикл — for(int32 i=0; i<NumVerts; i++)
227       Объявляет — const FProcMeshVertex& ProcVert = SectionData->NewVertexBuffer[i];
228       Объявляет — FDynamicMeshVertex Vertex;
229       Вызывает ConvertProcMeshToDynMeshVertex(Vertex, ProcVert)
231       Записывает в Section->VertexBuffers.PositionVertexBuffer.VertexPosition(i) значение Vertex.Position
232       Вызывает Section->VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(i, Vertex.TangentX.ToFVector3f(), Vertex.GetTangentY(), Vertex.TangentZ.ToFVector3f())
233       Вызывает Section->VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(i, 0, Vertex.TextureCoordinate[0])
234       Вызывает Section->VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(i, 1, Vertex.TextureCoordinate[1])
235       Вызывает Section->VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(i, 2, Vertex.TextureCoordinate[2])
236       Вызывает Section->VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(i, 3, Vertex.TextureCoordinate[3])
237       Записывает в Section->VertexBuffers.ColorVertexBuffer.VertexColor(i) значение Vertex.Color
241     Объявляет — auto& VertexBuffer = Section->VertexBuffers.PositionVertexBuffer;
242     Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetNumVertices() * VertexBuffer.GetStride(), RLM_WriteOnly);
243     Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetVertexData(), VertexBuffer.GetNumVertices() * VertexBuffer.GetStride())
244     Вызывает RHICmdList.UnlockBuffer(VertexBuffer.VertexBufferRHI)
248     Объявляет — auto& VertexBuffer = Section->VertexBuffers.ColorVertexBuffer;
249     Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetNumVertices() * VertexBuffer.GetStride(), RLM_WriteOnly);
250     Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetVertexData(), VertexBuffer.GetNumVertices() * VertexBuffer.GetStride())
251     Вызывает RHICmdList.UnlockBuffer(VertexBuffer.VertexBufferRHI)
255     Объявляет — auto& VertexBuffer = Section->VertexBuffers.StaticMeshVertexBuffer;
256     Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.TangentsVertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetTangentSize(), RLM_WriteOnly);
257     Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetTangentData(), VertexBuffer.GetTangentSize())
258     Вызывает RHICmdList.UnlockBuffer(VertexBuffer.TangentsVertexBuffer.VertexBufferRHI)
262     Объявляет — auto& VertexBuffer = Section->VertexBuffers.StaticMeshVertexBuffer;
263     Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.TexCoordVertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetTexCoordSize(), RLM_WriteOnly);
264     Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetTexCoordData(), VertexBuffer.GetTexCoordSize())
265     Вызывает RHICmdList.UnlockBuffer(VertexBuffer.TexCoordVertexBuffer.VertexBufferRHI)
268     Ветка препроцессора — #if RHI_RAYTRACING
269       Если (IsRayTracingEnabled())
271         Вызывает Section->RayTracingGeometry.ReleaseResource()
273         Объявляет — FRayTracingGeometryInitializer Initializer;
274         Записывает в Initializer.IndexBuffer значение Section->IndexBuffer.IndexBufferRHI
275         Записывает в Initializer.TotalPrimitiveCount значение Section->IndexBuffer.Indices.Num() / 3
276         Записывает в Initializer.GeometryType значение RTGT_Triangles
277         Записывает в Initializer.bFastBuild значение true
278         Записывает в Initializer.bAllowUpdate значение false
280         Объявляет — FRayTracingGeometrySegment Segment;
281         Записывает в Segment.VertexBuffer значение Section->VertexBuffers.PositionVertexBuffer.VertexBufferRHI
282         Записывает в Segment.MaxVertices значение Section->VertexBuffers.PositionVertexBuffer.GetNumVertices()
283         Записывает в Segment.NumPrimitives значение Initializer.TotalPrimitiveCount
285         Вызывает Initializer.Segments.Add(Segment)
287         Вызывает Section->RayTracingGeometry.SetInitializer(Initializer)
288         Вызывает Section->RayTracingGeometry.InitResource(RHICmdList)
294   Операция — delete SectionData
```

<a id="sym-720374"></a>

## FProceduralMeshSceneProxy::SetSectionVisibility_RenderThread

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 298 · function

```
void FProceduralMeshSceneProxy::SetSectionVisibility_RenderThread(int32 SectionIndex,bool bNewVisibility)
```

AST · строки 298–307

```
300 Вызывает check(IsInRenderingThread())
302 Если ( SectionIndex < Sections.Num() && Sections[SectionIndex] != nullptr)
305   Записывает в Sections[SectionIndex]->bSectionVisible значение bNewVisibility
```

<a id="sym-720375"></a>

## FProceduralMeshSceneProxy::GetDynamicMeshElements

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 309 · function

```
void FProceduralMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 309–388

```
311 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_GetMeshElements)
315 Объявляет — const bool bWireframe = AllowDebugViewmodes() && ViewFamily.EngineShowFlags.Wireframe;
317 Объявляет — FColoredMaterialRenderProxy* WireframeMaterialInstance = NULL;
318 Если (bWireframe)
320   Записывает в WireframeMaterialInstance значение new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : NULL, FLinearColor(0, 0.5f, 1.f) )
325   Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
329 Перебор — for (const FProcMeshProxySection* Section : Sections)
331   Если (Section != nullptr && Section->bSectionVisible)
333     Объявляет — FMaterialRenderProxy* MaterialProxy = bWireframe ? WireframeMaterialInstance : Section->Material->GetRenderProxy();
336     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
338       Если (VisibilityMap & (1 << ViewIndex))
340         Объявляет — const FSceneView* View = Views[ViewIndex];
342         Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
343         Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
344         Записывает в BatchElement.IndexBuffer значение &Section->IndexBuffer
345         Записывает в Mesh.bWireframe значение bWireframe
346         Записывает в Mesh.VertexFactory значение &Section->VertexFactory
347         Записывает в Mesh.MaterialRenderProxy значение MaterialProxy
349         Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
350         Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
351         Вызывает BuildUniformShaderParameters(Builder)
352         Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
354         Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
356         Записывает в BatchElement.FirstIndex значение 0
357         Записывает в BatchElement.NumPrimitives значение Section->IndexBuffer.Indices.Num() / 3
358         Записывает в BatchElement.MinVertexIndex значение 0
359         Записывает в BatchElement.MaxVertexIndex значение Section->VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
360         Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
361         Записывает в Mesh.Type значение PT_TriangleList
362         Записывает в Mesh.DepthPriorityGroup значение SDPG_World
363         Записывает в Mesh.bCanApplyViewModeOverrides значение false
364         Вызывает Collector.AddMesh(ViewIndex, Mesh)
371 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
372   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
374     Если (VisibilityMap & (1 << ViewIndex))
377       Если (ViewFamily.EngineShowFlags.Collision && IsCollisionEnabled() && BodySetup->GetCollisionTraceFlag() != ECollisionTraceFlag::CTF_UseComplexAsSimple)
379         Объявляет — FTransform GeomTransform(GetLocalToWorld());
380         Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(FColor(157, 149, 223, 255), IsSelected(), IsHovered()).ToFColor(true), NULL, false, false, AlwaysHasVelocity(), ViewIndex, Collector)
384       Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-720376"></a>

## FProceduralMeshSceneProxy::GetViewRelevance

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 390 · function

```
FPrimitiveViewRelevance FProceduralMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 390–403

```
392 Объявляет — FPrimitiveViewRelevance Result;
393 Записывает в Result.bDrawRelevance значение IsShown(View)
394 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
395 Записывает в Result.bDynamicRelevance значение true
396 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
397 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
398 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
399 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
400 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
401 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
402 Возвращает Result
```

<a id="sym-720377"></a>

## FProceduralMeshSceneProxy::CanBeOccluded

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 405 · function

```
bool FProceduralMeshSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 405–408

```
407 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-720378"></a>

## FProceduralMeshSceneProxy::GetMemoryFootprint

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 410 · function

```
uint32 FProceduralMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 410–413

```
412 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-720379"></a>

## FProceduralMeshSceneProxy::GetAllocatedSize

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 415 · function

```
uint32 FProceduralMeshSceneProxy::GetAllocatedSize(void) const
```

AST · строки 415–418

```
417 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-720380"></a>

## FProceduralMeshSceneProxy::IsRayTracingRelevant

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 422 · function

```
bool FProceduralMeshSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 422–422

```
422 Возвращает true
```

<a id="sym-720381"></a>

## FProceduralMeshSceneProxy::HasRayTracingRepresentation

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 424 · function

```
bool FProceduralMeshSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 424–424

```
424 Возвращает true
```

<a id="sym-720382"></a>

## FProceduralMeshSceneProxy::GetDynamicRayTracingInstances

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 426 · function

```
void FProceduralMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 426–499

```
428 Если (!CVarRayTracingProceduralMesh.GetValueOnRenderThread())
430   Завершает вызов без значения
433 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
434 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
438 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
439 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
441 Объявляет — const FSceneView* FirstActiveView = Views[FirstActiveViewIndex];
443 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Sections.Num(); ++SegmentIndex)
445   Объявляет — const FProcMeshProxySection* Section = Sections[SegmentIndex];
446   Если (Section != nullptr && Section->bSectionVisible)
448     Объявляет — FMaterialRenderProxy* MaterialProxy = Section->Material->GetRenderProxy();
450     Если (Section->RayTracingGeometry.IsValid())
452       Вызывает check(Section->RayTracingGeometry.GetInitializer().IndexBuffer.IsValid())
454       Объявляет — FRayTracingInstance RayTracingInstance;
455       Записывает в RayTracingInstance.Geometry значение &Section->RayTracingGeometry
456       Вызывает RayTracingInstance.InstanceTransforms.Add(GetLocalToWorld())
458       Объявляет — uint32 SectionIdx = 0;
459       Объявляет — FMeshBatch MeshBatch;
461       Записывает в MeshBatch.VertexFactory значение &Section->VertexFactory
462       Записывает в MeshBatch.SegmentIndex значение 0
463       Записывает в MeshBatch.MaterialRenderProxy значение Section->Material->GetRenderProxy()
464       Записывает в MeshBatch.ReverseCulling значение IsLocalToWorldDeterminantNegative()
465       Записывает в MeshBatch.Type значение PT_TriangleList
466       Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
467       Записывает в MeshBatch.bCanApplyViewModeOverrides значение false
468       Записывает в MeshBatch.CastRayTracedShadow значение IsShadowCast(FirstActiveView)
470       Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
471       Записывает в BatchElement.IndexBuffer значение &Section->IndexBuffer
473       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
474       Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
475       Вызывает BuildUniformShaderParameters(Builder)
476       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
478       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
480       Записывает в BatchElement.FirstIndex значение 0
481       Записывает в BatchElement.NumPrimitives значение Section->IndexBuffer.Indices.Num() / 3
482       Записывает в BatchElement.MinVertexIndex значение 0
483       Записывает в BatchElement.MaxVertexIndex значение Section->VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
485       Вызывает RayTracingInstance.Materials.Add(MeshBatch)
487       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
489         Если ((VisibilityMap & (1 << ViewIndex)) == 0)
491           Переходит к следующей итерации — continue;
494         Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-720383"></a>

## UProceduralMeshComponent::UProceduralMeshComponent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 515 · function

```
UProceduralMeshComponent::UProceduralMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 515–519

```
516 Инициализирует — : Super(ObjectInitializer)
518 Записывает в bUseComplexAsSimpleCollision значение true
```

<a id="sym-720384"></a>

## UProceduralMeshComponent::PostLoad

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 521 · function

```
void UProceduralMeshComponent::PostLoad()
```

AST · строки 521–529

```
523 Вызывает Super::PostLoad()
525 Если (ProcMeshBodySetup && IsTemplate())
527   Вызывает ProcMeshBodySetup->SetFlags(RF_Public | RF_ArchetypeObject)
```

<a id="sym-720385"></a>

## UProceduralMeshComponent::CreateMeshSection_LinearColor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 531 · function

```
void UProceduralMeshComponent::CreateMeshSection_LinearColor(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FLinearColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bCreateCollision,bool bSRGBConversion)
```

AST · строки 531–546

```
534 Объявляет — TArray<FColor> Colors;
535 Если (VertexColors.Num() > 0)
537   Вызывает Colors.SetNum(VertexColors.Num())
539   Цикл — for (int32 ColorIdx = 0; ColorIdx < VertexColors.Num(); ColorIdx++)
541     Записывает в Colors[ColorIdx] значение VertexColors[ColorIdx].ToFColor(bSRGBConversion)
545 Вызывает CreateMeshSection(SectionIndex, Vertices, Triangles, Normals, UV0, UV1, UV2, UV3, Colors, Tangents, bCreateCollision)
```

<a id="sym-720386"></a>

## UProceduralMeshComponent::CreateMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 548 · function

```
void UProceduralMeshComponent::CreateMeshSection(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bCreateCollision)
```

AST · строки 548–636

```
550 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_CreateMeshSection)
553 Если (SectionIndex >= ProcMeshSections.Num())
555   Вызывает ProcMeshSections.SetNum(SectionIndex + 1, EAllowShrinking::No)
559 Объявляет — FProcMeshSection& NewSection = ProcMeshSections[SectionIndex];
560 Вызывает NewSection.Reset()
563 Объявляет — const int32 NumVerts = Vertices.Num();
564 Вызывает NewSection.ProcVertexBuffer.Reset()
565 Вызывает NewSection.ProcVertexBuffer.AddUninitialized(NumVerts)
566 Цикл — for (int32 VertIdx = 0; VertIdx < NumVerts; VertIdx++)
568   Объявляет — FProcMeshVertex& Vertex = NewSection.ProcVertexBuffer[VertIdx];
570   Записывает в Vertex.Position значение Vertices[VertIdx]
571   Записывает в Vertex.Normal значение (Normals.Num() == NumVerts) ? Normals[VertIdx] : FVector(0.f, 0.f, 1.f)
572   Записывает в Vertex.UV0 значение (UV0.Num() == NumVerts) ? UV0[VertIdx] : FVector2D(0.f, 0.f)
573   Записывает в Vertex.UV1 значение (UV1.Num() == NumVerts) ? UV1[VertIdx] : FVector2D(0.f, 0.f)
574   Записывает в Vertex.UV2 значение (UV2.Num() == NumVerts) ? UV2[VertIdx] : FVector2D(0.f, 0.f)
575   Записывает в Vertex.UV3 значение (UV3.Num() == NumVerts) ? UV3[VertIdx] : FVector2D(0.f, 0.f)
576   Записывает в Vertex.Color значение (VertexColors.Num() == NumVerts) ? VertexColors[VertIdx] : FColor(255, 255, 255)
577   Записывает в Vertex.Tangent значение (Tangents.Num() == NumVerts) ? Tangents[VertIdx] : FProcMeshTangent()
580   Обновляет NewSection.SectionLocalBox операцией += с Vertex.Position
584 Объявляет — const int32 MaxIndex = NumVerts - 1;
585 Объявляет — const auto GetTriIndices = [&Triangles, MaxIndex](int32 Idx) { return TTuple<int32, int32, int32>(FMath::Min(Triangles[Idx ], MaxIndex), FMath::Min(Triangles[Idx + 1], MaxIndex), FMath::Min(Triangles[Idx + 2], MaxIndex)); };
592 Объявляет — const int32 NumTriIndices = (Triangles.Num() / 3) * 3;
595 Объявляет — int32 NumDegenerateTriangles = 0;
596 Цикл — for (int32 IndexIdx = 0; IndexIdx < NumTriIndices; IndexIdx += 3)
598   Объявляет — int32 a, b, c;
599   Записывает в Tie(a, b, c) значение GetTriIndices(IndexIdx)
600   Обновляет NumDegenerateTriangles операцией += с a == b || a == c || b == c
602 Если (NumDegenerateTriangles > 0)
604   Вызывает UE_LOGF(LogProceduralComponent, Warning, "Detected %d degenerate triangle%ls with non-unique vertex indices for created mesh section in '%ls'; degenerate triangles will be dropped.", NumDegenerateTriangles, NumDegenerateTriangles > 1 ? TEXT("s") : TEXT(""), *GetFullName())
609 Вызывает NewSection.ProcIndexBuffer.Reset()
610 Вызывает NewSection.ProcIndexBuffer.AddUninitialized(NumTriIndices - NumDegenerateTriangles * 3)
611 Объявляет — int32 CopyIndexIdx = 0;
612 Цикл — for (int32 IndexIdx = 0; IndexIdx < NumTriIndices; IndexIdx += 3)
614   Объявляет — int32 a, b, c;
615   Записывает в Tie(a, b, c) значение GetTriIndices(IndexIdx)
617   Если (a != b && a != c && b != c)
619     Записывает в NewSection.ProcIndexBuffer[CopyIndexIdx++] значение a
620     Записывает в NewSection.ProcIndexBuffer[CopyIndexIdx++] значение b
621     Записывает в NewSection.ProcIndexBuffer[CopyIndexIdx++] значение c
623   Иначе
625     Операция — --NumDegenerateTriangles
628 Вызывает check(NumDegenerateTriangles == 0)
629 Вызывает check(CopyIndexIdx == NewSection.ProcIndexBuffer.Num())
631 Записывает в NewSection.bEnableCollision значение bCreateCollision
633 Вызывает UpdateLocalBounds()
634 Вызывает UpdateCollision()
635 Вызывает MarkRenderStateDirty()
```

<a id="sym-720387"></a>

## UProceduralMeshComponent::CreateMeshSection::__anonddd8e6350202

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 586 · function

```
UProceduralMeshComponent::CreateMeshSection::__anonddd8e6350202(int32 Idx)
```

Лямбда AST · строки 586–590

```
585 Захват лямбды — [&Triangles, MaxIndex]
587 Возвращает TTuple<int32, int32, int32>(FMath::Min(Triangles[Idx ], MaxIndex), FMath::Min(Triangles[Idx + 1], MaxIndex), FMath::Min(Triangles[Idx + 2], MaxIndex))
```

<a id="sym-720388"></a>

## UProceduralMeshComponent::UpdateMeshSection_LinearColor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 638 · function

```
void UProceduralMeshComponent::UpdateMeshSection_LinearColor(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FLinearColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bSRGBConversion)
```

AST · строки 638–653

```
641 Объявляет — TArray<FColor> Colors;
642 Если (VertexColors.Num() > 0)
644   Вызывает Colors.SetNum(VertexColors.Num())
646   Цикл — for (int32 ColorIdx = 0; ColorIdx < VertexColors.Num(); ColorIdx++)
648     Записывает в Colors[ColorIdx] значение VertexColors[ColorIdx].ToFColor(bSRGBConversion)
652 Вызывает UpdateMeshSection(SectionIndex, Vertices, Normals, UV0, UV1, UV2, UV3, Colors, Tangents)
```

<a id="sym-720389"></a>

## UProceduralMeshComponent::UpdateMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 655 · function

```
void UProceduralMeshComponent::UpdateMeshSection(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents)
```

AST · строки 655–768

```
657 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_UpdateSectionGT)
659 Если (SectionIndex < ProcMeshSections.Num())
661   Объявляет — FProcMeshSection& Section = ProcMeshSections[SectionIndex];
662   Объявляет — const int32 NumVerts = Vertices.Num();
663   Объявляет — const int32 PreviousNumVerts = Section.ProcVertexBuffer.Num();
666   Объявляет — const bool bSameVertexCount = PreviousNumVerts == NumVerts;
669   Если (bSameVertexCount)
671     Записывает в Section.SectionLocalBox значение Vertices.Num() ? FBox(Vertices) : FBox(EForceInit::ForceInit)
674     Цикл — for (int32 VertIdx = 0; VertIdx < NumVerts; VertIdx++)
676       Объявляет — FProcMeshVertex& ModifyVert = Section.ProcVertexBuffer[VertIdx];
679       Если (Vertices.Num() == NumVerts)
681         Записывает в ModifyVert.Position значение Vertices[VertIdx]
685       Если (Normals.Num() == NumVerts)
687         Записывает в ModifyVert.Normal значение Normals[VertIdx]
691       Если (Tangents.Num() == NumVerts)
693         Записывает в ModifyVert.Tangent значение Tangents[VertIdx]
697       Если (UV0.Num() == NumVerts)
699         Записывает в ModifyVert.UV0 значение UV0[VertIdx]
702       Если (UV1.Num() == NumVerts)
704         Записывает в ModifyVert.UV1 значение UV1[VertIdx]
707       Если (UV2.Num() == NumVerts)
709         Записывает в ModifyVert.UV2 значение UV2[VertIdx]
712       Если (UV3.Num() == NumVerts)
714         Записывает в ModifyVert.UV3 значение UV3[VertIdx]
718       Если (VertexColors.Num() == NumVerts)
720         Записывает в ModifyVert.Color значение VertexColors[VertIdx]
725     Если (Section.bEnableCollision)
727       Объявляет — TArray<FVector> CollisionPositions;
730       Перебор — for (const FProcMeshSection& CollisionSection : ProcMeshSections)
733         Если (CollisionSection.bEnableCollision)
735           Цикл — for (int32 VertIdx = 0; VertIdx < CollisionSection.ProcVertexBuffer.Num(); VertIdx++)
737             Вызывает CollisionPositions.Add(CollisionSection.ProcVertexBuffer[VertIdx].Position)
743       Вызывает BodyInstance.UpdateTriMeshVertices(CollisionPositions)
747     Если (SceneProxy && !IsRenderStateDirty())
750       Объявляет — FProcMeshSectionUpdateData* SectionData = new FProcMeshSectionUpdateData;
751       Записывает в SectionData->TargetSection значение SectionIndex
752       Записывает в SectionData->NewVertexBuffer значение Section.ProcVertexBuffer
755       Объявляет — FProceduralMeshSceneProxy* ProcMeshSceneProxy = (FProceduralMeshSceneProxy*)SceneProxy;
756       Вызывает ENQUEUE_RENDER_COMMAND(FProcMeshSectionUpdate) ([ProcMeshSceneProxy, SectionData](FRHICommandListImmediate& RHICmdList) { ProcMeshSceneProxy->UpdateSection_RenderThread(RHICmdList, SectionData); })
760     Вызывает UpdateLocalBounds()
761     Вызывает MarkRenderTransformDirty()
763   Иначе
765     Вызывает UE_LOGF(LogProceduralComponent, Error, "Trying to update a procedural mesh component section with a different number of vertices [Previous: %i, New: %i] (clear and recreate mesh section instead)", PreviousNumVerts, NumVerts)
```

<a id="sym-720390"></a>

## UProceduralMeshComponent::UpdateMeshSection::__anonddd8e6350302

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 757 · function

```
UProceduralMeshComponent::UpdateMeshSection::__anonddd8e6350302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 757–757

```
757 Захват лямбды — [ProcMeshSceneProxy, SectionData]
757 Вызывает ProcMeshSceneProxy->UpdateSection_RenderThread(RHICmdList, SectionData)
```

<a id="sym-720391"></a>

## UProceduralMeshComponent::ClearMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 770 · function

```
void UProceduralMeshComponent::ClearMeshSection(int32 SectionIndex)
```

AST · строки 770–779

```
772 Если (SectionIndex < ProcMeshSections.Num())
774   Вызывает ProcMeshSections[SectionIndex].Reset()
775   Вызывает UpdateLocalBounds()
776   Вызывает UpdateCollision()
777   Вызывает MarkRenderStateDirty()
```

<a id="sym-720392"></a>

## UProceduralMeshComponent::ClearAllMeshSections

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 781 · function

```
void UProceduralMeshComponent::ClearAllMeshSections()
```

AST · строки 781–787

```
783 Вызывает ProcMeshSections.Empty()
784 Вызывает UpdateLocalBounds()
785 Вызывает UpdateCollision()
786 Вызывает MarkRenderStateDirty()
```

<a id="sym-720393"></a>

## UProceduralMeshComponent::SetMeshSectionVisible

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 789 · function

```
void UProceduralMeshComponent::SetMeshSectionVisible(int32 SectionIndex,bool bNewVisibility)
```

AST · строки 789–807

```
791 Если (SectionIndex < ProcMeshSections.Num())
794   Записывает в ProcMeshSections[SectionIndex].bSectionVisible значение bNewVisibility
796   Если (SceneProxy)
799     Объявляет — FProceduralMeshSceneProxy* ProcMeshSceneProxy = (FProceduralMeshSceneProxy*)SceneProxy;
800     Вызывает ENQUEUE_RENDER_COMMAND(FProcMeshSectionVisibilityUpdate)( [ProcMeshSceneProxy, SectionIndex, bNewVisibility](FRHICommandListImmediate& RHICmdList) { ProcMeshSceneProxy->SetSectionVisibility_RenderThread(SectionIndex, bNewVisibility); })
```

<a id="sym-720394"></a>

## UProceduralMeshComponent::SetMeshSectionVisible::__anonddd8e6350402

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 802 · function

```
UProceduralMeshComponent::SetMeshSectionVisible::__anonddd8e6350402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — [ProcMeshSceneProxy, SectionIndex, bNewVisibility]
803 Вызывает ProcMeshSceneProxy->SetSectionVisibility_RenderThread(SectionIndex, bNewVisibility)
```

<a id="sym-720395"></a>

## UProceduralMeshComponent::IsMeshSectionVisible

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 809 · function

```
bool UProceduralMeshComponent::IsMeshSectionVisible(int32 SectionIndex) const
```

AST · строки 809–812

```
811 Возвращает (SectionIndex < ProcMeshSections.Num()) ? ProcMeshSections[SectionIndex].bSectionVisible : false
```

<a id="sym-720396"></a>

## UProceduralMeshComponent::GetNumSections

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 814 · function

```
int32 UProceduralMeshComponent::GetNumSections() const
```

Возвращает результат ProcMeshSections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–817

```
816 Возвращает ProcMeshSections.Num()
```

<a id="sym-720397"></a>

## UProceduralMeshComponent::AddCollisionConvexMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 819 · function

```
void UProceduralMeshComponent::AddCollisionConvexMesh(TArray<FVector> ConvexVerts)
```

AST · строки 819–834

```
821 Если (ConvexVerts.Num() >= 4)
824   Объявляет — FKConvexElem NewConvexElem;
826   Записывает в NewConvexElem.VertexData значение ConvexVerts
828   Записывает в NewConvexElem.ElemBox значение FBox(ConvexVerts)
830   Вызывает CollisionConvexElems.Add(NewConvexElem)
832   Вызывает UpdateCollision()
```

<a id="sym-720398"></a>

## UProceduralMeshComponent::ClearCollisionConvexMeshes

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 836 · function

```
void UProceduralMeshComponent::ClearCollisionConvexMeshes()
```

AST · строки 836–842

```
839 Вызывает CollisionConvexElems.Empty()
841 Вызывает UpdateCollision()
```

<a id="sym-720399"></a>

## UProceduralMeshComponent::SetCollisionConvexMeshes

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 844 · function

```
void UProceduralMeshComponent::SetCollisionConvexMeshes(const TArray<TArray<FVector>> & ConvexMeshes)
```

AST · строки 844–859

```
846 Вызывает CollisionConvexElems.Reset()
849 Цикл — for (int32 ConvexIndex = 0; ConvexIndex < ConvexMeshes.Num(); ConvexIndex++)
851   Объявляет — FKConvexElem NewConvexElem;
852   Записывает в NewConvexElem.VertexData значение ConvexMeshes[ConvexIndex]
853   Записывает в NewConvexElem.ElemBox значение FBox(NewConvexElem.VertexData)
855   Вызывает CollisionConvexElems.Add(NewConvexElem)
858 Вызывает UpdateCollision()
```

<a id="sym-720400"></a>

## UProceduralMeshComponent::UpdateLocalBounds

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 862 · function

```
void UProceduralMeshComponent::UpdateLocalBounds()
```

AST · строки 862–877

```
864 Объявляет — FBox LocalBox(ForceInit);
866 Перебор — for (const FProcMeshSection& Section : ProcMeshSections)
868   Обновляет LocalBox операцией += с Section.SectionLocalBox
871 Записывает в LocalBounds значение LocalBox.IsValid ? FBoxSphereBounds(LocalBox) : FBoxSphereBounds(FVector::ZeroVector, FVector::ZeroVector, 0)
874 Вызывает UpdateBounds()
876 Вызывает MarkRenderTransformDirty()
```

<a id="sym-720401"></a>

## UProceduralMeshComponent::CreateSceneProxy

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 879 · function

```
FPrimitiveSceneProxy * UProceduralMeshComponent::CreateSceneProxy()
```

AST · строки 879–884

```
881 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_CreateSceneProxy)
883 Возвращает new FProceduralMeshSceneProxy(this)
```

<a id="sym-720402"></a>

## UProceduralMeshComponent::GetNumMaterials

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 886 · function

```
int32 UProceduralMeshComponent::GetNumMaterials() const
```

Возвращает результат ProcMeshSections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает ProcMeshSections.Num()
```

<a id="sym-720403"></a>

## UProceduralMeshComponent::GetProcMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 892 · function

```
FProcMeshSection * UProceduralMeshComponent::GetProcMeshSection(int32 SectionIndex)
```

AST · строки 892–902

```
894 Если (SectionIndex < ProcMeshSections.Num())
896   Возвращает &ProcMeshSections[SectionIndex]
898 Иначе
900   Возвращает nullptr
```

<a id="sym-720404"></a>

## UProceduralMeshComponent::SetProcMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 905 · function

```
void UProceduralMeshComponent::SetProcMeshSection(int32 SectionIndex,const FProcMeshSection & Section)
```

AST · строки 905–918

```
908 Если (SectionIndex >= ProcMeshSections.Num())
910   Вызывает ProcMeshSections.SetNum(SectionIndex + 1, EAllowShrinking::No)
913 Записывает в ProcMeshSections[SectionIndex] значение Section
915 Вызывает UpdateLocalBounds()
916 Вызывает UpdateCollision()
917 Вызывает MarkRenderStateDirty()
```

<a id="sym-720405"></a>

## UProceduralMeshComponent::CalcBounds

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 920 · function

```
FBoxSphereBounds UProceduralMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 920–928

```
922 Объявляет — FBoxSphereBounds Ret(LocalBounds.TransformBy(LocalToWorld));
924 Обновляет Ret.BoxExtent операцией *= с BoundsScale
925 Обновляет Ret.SphereRadius операцией *= с BoundsScale
927 Возвращает Ret
```

<a id="sym-720406"></a>

## UProceduralMeshComponent::GetTriMeshSizeEstimates

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 930 · function

```
bool UProceduralMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 930–941

```
932 Перебор — for (const FProcMeshSection& Section : ProcMeshSections)
934   Если (Section.bEnableCollision)
936     Обновляет OutTriMeshEstimates.VerticeCount операцией += с Section.ProcVertexBuffer.Num()
940 Возвращает true
```

<a id="sym-720407"></a>

## UProceduralMeshComponent::GetPhysicsTriMeshData

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 943 · function

```
bool UProceduralMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

AST · строки 943–998

```
945 Объявляет — int32 VertexBase = 0;
948 Объявляет — bool bCopyUVs = UPhysicsSettings::Get()->bSupportUVFromHitResults;
949 Если (bCopyUVs)
951   Вызывает CollisionData->UVs.AddZeroed(1)
955 Цикл — for (int32 SectionIdx = 0; SectionIdx < ProcMeshSections.Num(); SectionIdx++)
957   Объявляет — FProcMeshSection& Section = ProcMeshSections[SectionIdx];
959   Если (Section.bEnableCollision)
962     Цикл — for (int32 VertIdx = 0; VertIdx < Section.ProcVertexBuffer.Num(); VertIdx++)
964       Вызывает CollisionData->Vertices.Add((FVector3f)Section.ProcVertexBuffer[VertIdx].Position)
967       Если (bCopyUVs)
969         Вызывает CollisionData->UVs[0].Add(Section.ProcVertexBuffer[VertIdx].UV0)
974     Объявляет — const int32 NumTriangles = Section.ProcIndexBuffer.Num() / 3;
975     Цикл — for (int32 TriIdx = 0; TriIdx < NumTriangles; TriIdx++)
978       Объявляет — FTriIndices Triangle;
979       Записывает в Triangle.v0 значение Section.ProcIndexBuffer[(TriIdx * 3) + 0] + VertexBase
980       Записывает в Triangle.v1 значение Section.ProcIndexBuffer[(TriIdx * 3) + 1] + VertexBase
981       Записывает в Triangle.v2 значение Section.ProcIndexBuffer[(TriIdx * 3) + 2] + VertexBase
982       Вызывает CollisionData->Indices.Add(Triangle)
985       Вызывает CollisionData->MaterialIndices.Add(SectionIdx)
989     Записывает в VertexBase значение CollisionData->Vertices.Num()
993 Записывает в CollisionData->bFlipNormals значение true
994 Записывает в CollisionData->bDeformableMesh значение true
995 Записывает в CollisionData->bFastCook значение true
997 Возвращает true
```

<a id="sym-720408"></a>

## UProceduralMeshComponent::ContainsPhysicsTriMeshData

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1000 · function

```
bool UProceduralMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

AST · строки 1000–1011

```
1002 Перебор — for (const FProcMeshSection& Section : ProcMeshSections)
1004   Если (Section.ProcIndexBuffer.Num() >= 3 && Section.bEnableCollision)
1006     Возвращает true
1010 Возвращает false
```

<a id="sym-720409"></a>

## UProceduralMeshComponent::CreateBodySetupHelper

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1013 · function

```
UBodySetup * UProceduralMeshComponent::CreateBodySetupHelper()
```

AST · строки 1013–1024

```
1016 Объявляет — UBodySetup* NewBodySetup = NewObject<UBodySetup>(this, NAME_None, (IsTemplate() ? RF_Public | RF_ArchetypeObject : RF_NoFlags));
1017 Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
1019 Записывает в NewBodySetup->bGenerateMirroredCollision значение false
1020 Записывает в NewBodySetup->bDoubleSidedGeometry значение true
1021 Записывает в NewBodySetup->CollisionTraceFlag значение bUseComplexAsSimpleCollision ? CTF_UseComplexAsSimple : CTF_UseDefault
1023 Возвращает NewBodySetup
```

<a id="sym-720410"></a>

## UProceduralMeshComponent::CreateProcMeshBodySetup

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1026 · function

```
void UProceduralMeshComponent::CreateProcMeshBodySetup()
```

AST · строки 1026–1032

```
1028 Если (ProcMeshBodySetup == nullptr)
1030   Записывает в ProcMeshBodySetup значение CreateBodySetupHelper()
```

<a id="sym-720411"></a>

## UProceduralMeshComponent::UpdateCollision

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1034 · function

```
void UProceduralMeshComponent::UpdateCollision()
```

AST · строки 1034–1079

```
1036 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcMesh_UpdateCollision)
1038 Объявляет — UWorld* World = GetWorld();
1039 Объявляет — const bool bUseAsyncCook = World && World->IsGameWorld() && bUseAsyncCooking;
1041 Если (bUseAsyncCook)
1044   Перебор — for (UBodySetup* OldBody : AsyncBodySetupQueue)
1046     Вызывает OldBody->AbortPhysicsMeshAsyncCreation()
1049   Вызывает AsyncBodySetupQueue.Add(CreateBodySetupHelper())
1051 Иначе
1053   Вызывает AsyncBodySetupQueue.Empty()
1054   Вызывает CreateProcMeshBodySetup()
1057 Объявляет — UBodySetup* UseBodySetup = bUseAsyncCook ? AsyncBodySetupQueue.Last() : ProcMeshBodySetup;
1060 Записывает в UseBodySetup->AggGeom.ConvexElems значение CollisionConvexElems
1063 Записывает в UseBodySetup->CollisionTraceFlag значение bUseComplexAsSimpleCollision ? CTF_UseComplexAsSimple : CTF_UseDefault
1065 Если (bUseAsyncCook)
1067   Вызывает UseBodySetup->CreatePhysicsMeshesAsync(FOnAsyncPhysicsCookFinished::CreateUObject(this, &UProceduralMeshComponent::FinishPhysicsAsyncCook, UseBodySetup))
1069 Иначе
1072   Записывает в UseBodySetup->BodySetupGuid значение FGuid::NewGuid()
1074   Записывает в UseBodySetup->bHasCookedCollisionData значение true
1075   Вызывает UseBodySetup->InvalidatePhysicsData()
1076   Вызывает UseBodySetup->CreatePhysicsMeshes()
1077   Вызывает RecreatePhysicsState()
```

<a id="sym-720412"></a>

## UProceduralMeshComponent::FinishPhysicsAsyncCook

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1081 · function

```
void UProceduralMeshComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

AST · строки 1081–1119

```
1083 Объявляет — TArray<UBodySetup*> NewQueue;
1084 Вызывает NewQueue.Reserve(AsyncBodySetupQueue.Num())
1086 Объявляет — int32 FoundIdx;
1087 Если (AsyncBodySetupQueue.Find(FinishedBodySetup, FoundIdx))
1093   Объявляет — const ECollisionTraceFlag BodyCollisionType = FinishedBodySetup->GetCollisionTraceFlag();
1094   Объявляет — const bool bEmptySimpleCollision = FinishedBodySetup->AggGeom.ConvexElems.Num() == 0;
1095   Объявляет — const bool bEmptyComplexCollision = !ContainsPhysicsTriMeshData(false);
1096   Объявляет — const bool bNoCookNeeded = (BodyCollisionType == CTF_UseSimpleAsComplex && bEmptySimpleCollision) || (BodyCollisionType == CTF_UseComplexAsSimple && bEmptyComplexCollision) || (BodyCollisionType == CTF_UseSimpleAndComplex && bEmptySimpleCollision && bEmptyComplexCollision);
1100   Если (bSuccess || bNoCookNeeded)
1103     Записывает в ProcMeshBodySetup значение FinishedBodySetup
1104     Вызывает RecreatePhysicsState()
1107     Цикл — for (int32 AsyncIdx = FoundIdx + 1; AsyncIdx < AsyncBodySetupQueue.Num(); ++AsyncIdx)
1109       Вызывает NewQueue.Add(AsyncBodySetupQueue[AsyncIdx])
1112     Записывает в AsyncBodySetupQueue значение NewQueue
1114   Иначе
1116     Вызывает AsyncBodySetupQueue.RemoveAt(FoundIdx)
```

<a id="sym-720413"></a>

## UProceduralMeshComponent::GetBodySetup

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1121 · function

```
UBodySetup * UProceduralMeshComponent::GetBodySetup()
```

AST · строки 1121–1125

```
1123 Вызывает CreateProcMeshBodySetup()
1124 Возвращает ProcMeshBodySetup
```

<a id="sym-720414"></a>

## UProceduralMeshComponent::GetMaterialFromCollisionFaceIndex

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponent.cpp, строка 1127 · function

```
UMaterialInterface * UProceduralMeshComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

AST · строки 1127–1153

```
1129 Объявляет — UMaterialInterface* Result = nullptr;
1130 Записывает в SectionIndex значение 0
1132 Если (FaceIndex >= 0)
1135   Объявляет — int32 TotalFaceCount = 0;
1136   Цикл — for (int32 SectionIdx = 0; SectionIdx < ProcMeshSections.Num(); SectionIdx++)
1138     Объявляет — const FProcMeshSection& Section = ProcMeshSections[SectionIdx];
1139     Объявляет — int32 NumFaces = Section.ProcIndexBuffer.Num() / 3;
1140     Обновляет TotalFaceCount операцией += с NumFaces
1142     Если (FaceIndex < TotalFaceCount)
1145       Записывает в Result значение GetMaterial(SectionIdx)
1146       Записывает в SectionIndex значение SectionIdx
1147       Выходит из ближайшего цикла или switch — break;
1152 Возвращает Result
```

<a id="sym-720415"></a>

## FProceduralMeshComponentPlugin::StartupModule

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponentPlugin.cpp, строка 8 · prototype

```
void FProceduralMeshComponentPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-720416"></a>

## FProceduralMeshComponentPlugin::ShutdownModule

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponentPlugin.cpp, строка 9 · prototype

```
void FProceduralMeshComponentPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720418)

<a id="sym-720417"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponentPlugin.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FProceduralMeshComponentPlugin,ProceduralMeshComponent)
```

Границы Ctags · строки 12–19

```
17 Пустое тело функции.
```

<a id="sym-720418"></a>

## FProceduralMeshComponentPlugin::ShutdownModule

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshComponentPlugin.cpp, строка 22 · function

```
void FProceduralMeshComponentPlugin::ShutdownModule()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-720419"></a>

## BuildMaterialMap

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshConversion.cpp, строка 10 · function

```
TMap<UMaterialInterface *,FPolygonGroupID> BuildMaterialMap(UProceduralMeshComponent * ProcMeshComp,FMeshDescription & MeshDescription)
```

AST · строки 10–36

```
12 Объявляет — TMap<UMaterialInterface*, FPolygonGroupID> UniqueMaterials;
13 Объявляет — const int32 NumSections = ProcMeshComp->GetNumSections();
14 Вызывает UniqueMaterials.Reserve(NumSections)
16 Объявляет — FStaticMeshAttributes AttributeGetter(MeshDescription);
17 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupNames = AttributeGetter.GetPolygonGroupMaterialSlotNames();
18 Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
20   Объявляет — FProcMeshSection *ProcSection = ProcMeshComp->GetProcMeshSection(SectionIdx);
22   Объявляет — UMaterialInterface *Material = ProcMeshComp->GetMaterial(SectionIdx);
23   Если (Material == nullptr)
25     Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
28   Если (!UniqueMaterials.Contains(Material))
30     Объявляет — FPolygonGroupID NewPolygonGroup = MeshDescription.CreatePolygonGroup();
31     Вызывает UniqueMaterials.Add(Material, NewPolygonGroup)
32     Записывает в PolygonGroupNames[NewPolygonGroup] значение Material->GetFName()
35 Возвращает UniqueMaterials
```

<a id="sym-720420"></a>

## MeshDescriptionToProcMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshConversion.cpp, строка 52 · function

```
void MeshDescriptionToProcMesh(const FMeshDescription & MeshDescription,UProceduralMeshComponent * ProcMeshComp)
```

AST · строки 52–104

```
54 Вызывает ProcMeshComp->ClearAllMeshSections()
56 Объявляет — FStaticMeshConstAttributes AttributeGetter(MeshDescription);
57 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupNames = AttributeGetter.GetPolygonGroupMaterialSlotNames();
58 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = AttributeGetter.GetVertexPositions();
59 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> Tangents = AttributeGetter.GetVertexInstanceTangents();
60 Объявляет — TVertexInstanceAttributesConstRef<float> BinormalSigns = AttributeGetter.GetVertexInstanceBinormalSigns();
61 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> Normals = AttributeGetter.GetVertexInstanceNormals();
62 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> Colors = AttributeGetter.GetVertexInstanceColors();
63 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> UVs = AttributeGetter.GetVertexInstanceUVs();
65 Объявляет — const int32 NumSections = ProcMeshComp->GetNumSections();
67 Объявляет — TMap<FPolygonGroupID, FMeshSectionAttributeData> GroupedData;
68 Перебор — for ( const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs() )
70   Объявляет — FPolygonGroupID PolygonGroupID = MeshDescription.GetTrianglePolygonGroup( TriangleID );
71   Объявляет — FMeshSectionAttributeData& SectionData = GroupedData.FindOrAdd(PolygonGroupID);
72   Перебор — for ( const FVertexInstanceID& VertexInstanceID : MeshDescription.GetTriangleVertexInstances( TriangleID ) )
74     Объявляет — auto* FoundVertexIndex = SectionData.IndexOfInstances.Find( VertexInstanceID );
75     Если ( FoundVertexIndex )
76       Вызывает SectionData.Triangles.Add( *FoundVertexIndex )
78     Иначе
80       Объявляет — FVertexID VertexID = MeshDescription.GetVertexInstanceVertex( VertexInstanceID );
81       Объявляет — int32 NewVertexIndex = SectionData.IndexOfInstances.Num();
82       Вызывает SectionData.IndexOfInstances.Add( VertexInstanceID, NewVertexIndex )
83       Вызывает SectionData.Positions.Add( (FVector)VertexPositions[VertexID] )
84       Вызывает SectionData.Triangles.Add( NewVertexIndex )
85       Вызывает SectionData.Normals.Add( (FVector)Normals[VertexInstanceID] )
86       Вызывает SectionData.UV0.Add( FVector2D(UVs[VertexInstanceID]) )
87       Вызывает SectionData.Tangents.Add( FProcMeshTangent( (FVector)Tangents[VertexInstanceID], BinormalSigns[VertexInstanceID] < 0.f ) )
91 Объявляет — int32 SectionIndex{0};
92 Перебор — for ( auto& MapEntry : GroupedData )
94   Объявляет — auto& SectionData = MapEntry.Value;
95   Вызывает ProcMeshComp->CreateMeshSection(SectionIndex++, SectionData.Positions, SectionData.Triangles, SectionData.Normals, SectionData.UV0, SectionData.VertexColors, SectionData.Tangents, true)
```

<a id="sym-720421"></a>

## BuildMeshDescription

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Private/ProceduralMeshConversion.cpp, строка 106 · function

```
FMeshDescription BuildMeshDescription(UProceduralMeshComponent * ProcMeshComp)
```

AST · строки 106–229

```
108 Объявляет — FMeshDescription MeshDescription;
110 Объявляет — FStaticMeshAttributes AttributeGetter(MeshDescription);
111 Вызывает AttributeGetter.Register()
113 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupNames = AttributeGetter.GetPolygonGroupMaterialSlotNames();
114 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = AttributeGetter.GetVertexPositions();
115 Объявляет — TVertexInstanceAttributesRef<FVector3f> Tangents = AttributeGetter.GetVertexInstanceTangents();
116 Объявляет — TVertexInstanceAttributesRef<float> BinormalSigns = AttributeGetter.GetVertexInstanceBinormalSigns();
117 Объявляет — TVertexInstanceAttributesRef<FVector3f> Normals = AttributeGetter.GetVertexInstanceNormals();
118 Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = AttributeGetter.GetVertexInstanceColors();
119 Объявляет — TVertexInstanceAttributesRef<FVector2f> UVs = AttributeGetter.GetVertexInstanceUVs();
122 Объявляет — const int32 NumSections = ProcMeshComp->GetNumSections();
123 Объявляет — int32 VertexCount = 0;
124 Объявляет — int32 VertexInstanceCount = 0;
125 Объявляет — int32 PolygonCount = 0;
127 Объявляет — TMap<UMaterialInterface*, FPolygonGroupID> UniqueMaterials = BuildMaterialMap(ProcMeshComp, MeshDescription);
128 Объявляет — TArray<FPolygonGroupID> PolygonGroupForSection;
129 Вызывает PolygonGroupForSection.Reserve(NumSections)
132 Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
134   Объявляет — FProcMeshSection *ProcSection = ProcMeshComp->GetProcMeshSection(SectionIdx);
136   Обновляет VertexCount операцией += с ProcSection->ProcVertexBuffer.Num()
137   Обновляет VertexInstanceCount операцией += с ProcSection->ProcIndexBuffer.Num()
138   Обновляет PolygonCount операцией += с ProcSection->ProcIndexBuffer.Num() / 3
140 Вызывает MeshDescription.ReserveNewVertices(VertexCount)
141 Вызывает MeshDescription.ReserveNewVertexInstances(VertexInstanceCount)
142 Вызывает MeshDescription.ReserveNewPolygons(PolygonCount)
143 Вызывает MeshDescription.ReserveNewEdges(PolygonCount * 2)
144 Вызывает UVs.SetNumChannels(4)
147 Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
149   Объявляет — FProcMeshSection *ProcSection = ProcMeshComp->GetProcMeshSection(SectionIdx);
151   Объявляет — UMaterialInterface *Material = ProcMeshComp->GetMaterial(SectionIdx);
152   Если (Material == nullptr)
154     Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
157   Объявляет — FPolygonGroupID *PolygonGroupID = UniqueMaterials.Find(Material);
158   Вызывает check(PolygonGroupID != nullptr)
159   Вызывает PolygonGroupForSection.Add(*PolygonGroupID)
164 Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
166   Объявляет — FProcMeshSection *ProcSection = ProcMeshComp->GetProcMeshSection(SectionIdx);
168   Объявляет — FPolygonGroupID PolygonGroupID = PolygonGroupForSection[SectionIdx];
170   Объявляет — int32 NumVertex = ProcSection->ProcVertexBuffer.Num();
171   Объявляет — TMap<int32, FVertexID> VertexIndexToVertexID;
172   Вызывает VertexIndexToVertexID.Reserve(NumVertex)
173   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertex; ++VertexIndex)
175     Объявляет — FProcMeshVertex &Vert = ProcSection->ProcVertexBuffer[VertexIndex];
176     Объявляет — const FVertexID VertexID = MeshDescription.CreateVertex();
177     Записывает в VertexPositions[VertexID] значение (FVector3f)Vert.Position
178     Вызывает VertexIndexToVertexID.Add(VertexIndex, VertexID)
181   Объявляет — int32 NumIndices = ProcSection->ProcIndexBuffer.Num();
182   Объявляет — int32 NumTri = NumIndices / 3;
183   Объявляет — TMap<int32, FVertexInstanceID> IndiceIndexToVertexInstanceID;
184   Вызывает IndiceIndexToVertexInstanceID.Reserve(NumVertex)
185   Цикл — for (int32 IndiceIndex = 0; IndiceIndex < NumIndices; IndiceIndex++)
187     Объявляет — const int32 VertexIndex = ProcSection->ProcIndexBuffer[IndiceIndex];
188     Объявляет — const FVertexID VertexID = VertexIndexToVertexID[VertexIndex];
189     Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription.CreateVertexInstance(VertexID);
191     Вызывает IndiceIndexToVertexInstanceID.Add(IndiceIndex, VertexInstanceID)
193     Объявляет — FProcMeshVertex &ProcVertex = ProcSection->ProcVertexBuffer[VertexIndex];
195     Записывает в Tangents[VertexInstanceID] значение (FVector3f)ProcVertex.Tangent.TangentX
196     Записывает в Normals[VertexInstanceID] значение (FVector3f)ProcVertex.Normal
197     Записывает в BinormalSigns[VertexInstanceID] значение ProcVertex.Tangent.bFlipTangentY ? -1.f : 1.f
200     Записывает в Colors[VertexInstanceID] значение FLinearColor(ProcVertex.Color)
202     Вызывает UVs.Set(VertexInstanceID, 0, FVector2f(ProcVertex.UV0))
203     Вызывает UVs.Set(VertexInstanceID, 1, FVector2f(ProcVertex.UV1))
204     Вызывает UVs.Set(VertexInstanceID, 2, FVector2f(ProcVertex.UV2))
205     Вызывает UVs.Set(VertexInstanceID, 3, FVector2f(ProcVertex.UV3))
209   Цикл — for (int32 TriIdx = 0; TriIdx < NumTri; TriIdx++)
211     Объявляет — FVertexID VertexIndexes[3];
212     Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
213     Вызывает VertexInstanceIDs.SetNum(3)
215     Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
217       Объявляет — const int32 IndiceIndex = (TriIdx * 3) + CornerIndex;
218       Объявляет — const int32 VertexIndex = ProcSection->ProcIndexBuffer[IndiceIndex];
219       Записывает в VertexIndexes[CornerIndex] значение VertexIndexToVertexID[VertexIndex]
220       Записывает в VertexInstanceIDs[CornerIndex] значение IndiceIndexToVertexInstanceID[IndiceIndex]
225     Вызывает MeshDescription.CreatePolygon(PolygonGroupID, VertexInstanceIDs)
228 Возвращает MeshDescription
```

<a id="sym-720422"></a>

## IProceduralMeshComponentPlugin::Get

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/IProceduralMeshComponentPlugin.h, строка 22 · function

```
IProceduralMeshComponentPlugin & IProceduralMeshComponentPlugin::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked< IProceduralMeshComponentPlugin >( "ProceduralMeshComponentPlugin" )
```

<a id="sym-720423"></a>

## IProceduralMeshComponentPlugin::IsAvailable

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/IProceduralMeshComponentPlugin.h, строка 32 · function

```
bool IProceduralMeshComponentPlugin::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded( "ProceduralMeshComponentPlugin" )
```

<a id="sym-720424"></a>

## UKismetProceduralMeshLibrary::GenerateBoxMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 37 · prototype

```
UE_API void UKismetProceduralMeshLibrary::GenerateBoxMesh(FVector BoxRadius,TArray<FVector> & Vertices,TArray<int32> & Triangles,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

[Разбор связанной реализации](symbols-0721.md#sym-720353)

Комментарий исходника

```
Generate vertex and index buffer for a simple box, given the supplied dimensions. Normals, UVs and tangents are also generated for each vertex.
```

<a id="sym-720425"></a>

## UKismetProceduralMeshLibrary::CalculateTangentsForMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 44 · prototype

```
UE_API void UKismetProceduralMeshLibrary::CalculateTangentsForMesh(const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector2D> & UVs,TArray<FVector> & Normals,TArray<FProcMeshTangent> & Tangents)
```

[Разбор связанной реализации](symbols-0721.md#sym-720355)

Комментарий исходника

```
Automatically generate normals and tangent vectors for a mesh
UVs are required for correct tangent generation.
```

<a id="sym-720426"></a>

## UKismetProceduralMeshLibrary::ConvertQuadToTriangles

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 48 · prototype

```
UE_API void UKismetProceduralMeshLibrary::ConvertQuadToTriangles(TArray<int32> & Triangles,int32 Vert0,int32 Vert1,int32 Vert2,int32 Vert3)
```

[Разбор связанной реализации](symbols-0721.md#sym-720349)

Комментарий исходника

```
Add a quad, specified by four indices, to a triangle index buffer as two triangles.
```

<a id="sym-720427"></a>

## UKismetProceduralMeshLibrary::CreateGridMeshTriangles

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 58 · prototype

```
UE_API void UKismetProceduralMeshLibrary::CreateGridMeshTriangles(int32 NumX,int32 NumY,bool bWinding,TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0721.md#sym-720350)

Комментарий исходника

```
Generate an index buffer for a grid of quads. 
@param	NumX			Number of vertices in X direction (must be >= 2)
@param	NumY			Number of vertices in y direction (must be >= 2)
@param	bWinding		Reverses winding of indices generated for each quad
@out	Triangles		Output index buffer
```

<a id="sym-720428"></a>

## UKismetProceduralMeshLibrary::CreateGridMeshWelded

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 70 · prototype

```
UE_API void UKismetProceduralMeshLibrary::CreateGridMeshWelded(int32 NumX,int32 NumY,TArray<int32> & Triangles,TArray<FVector> & Vertices,TArray<FVector2D> & UVs,float GridSpacing=16.0f)
```

[Разбор связанной реализации](symbols-0721.md#sym-720351)

Комментарий исходника

```
Generate a vertex buffer, index buffer and UVs for a tessellated grid mesh.
@param	NumX			Number of vertices in X direction (must be >= 2)
@param	NumY			Number of vertices in y direction (must be >= 2)
@out	Triangles		Output index buffer
@out	Vertices		Output vertex buffer
@out	UVs				Out UVs
@param	GridSpacing		Size of each quad in world units
```

<a id="sym-720429"></a>

## UKismetProceduralMeshLibrary::CreateGridMeshSplit

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 83 · prototype

```
UE_API void UKismetProceduralMeshLibrary::CreateGridMeshSplit(int32 NumX,int32 NumY,TArray<int32> & Triangles,TArray<FVector> & Vertices,TArray<FVector2D> & UVs,TArray<FVector2D> & UV1s,float GridSpacing=16.0f)
```

[Разбор связанной реализации](symbols-0721.md#sym-720352)

Комментарий исходника

```
Generate a vertex buffer, index buffer and UVs for a grid mesh where each quad is split, with standard 0-1 UVs on UV0 and point sampled texel center UVs for UV1.
@param	NumX			Number of vertices in X direction (must be >= 2)
@param	NumY			Number of vertices in y direction (must be >= 2)
@out	Triangles		Output index buffer
@out	Vertices		Output vertex buffer
@out	UVs				Out UVs
@out	UV1s			Out UV1s
@param	GridSpacing		Size of each quad in world units
```

<a id="sym-720430"></a>

## UKismetProceduralMeshLibrary::GetSectionFromStaticMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 87 · prototype

```
UE_API void UKismetProceduralMeshLibrary::GetSectionFromStaticMesh(UStaticMesh * InMesh,int32 LODIndex,int32 SectionIndex,TArray<FVector> & Vertices,TArray<int32> & Triangles,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

[Разбор связанной реализации](symbols-0721.md#sym-720357)

Комментарий исходника

```
Grab geometry data from a StaticMesh asset.
```

<a id="sym-720431"></a>

## UKismetProceduralMeshLibrary::CopyProceduralMeshFromStaticMeshComponent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 91 · prototype

```
UE_API void UKismetProceduralMeshLibrary::CopyProceduralMeshFromStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,UProceduralMeshComponent * ProcMeshComponent,bool bCreateCollision)
```

[Разбор связанной реализации](symbols-0721.md#sym-720358)

Комментарий исходника

```
Copy materials from StaticMeshComponent to ProceduralMeshComponent.
```

<a id="sym-720432"></a>

## UKismetProceduralMeshLibrary::GetSectionFromProceduralMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 95 · prototype

```
UE_API void UKismetProceduralMeshLibrary::GetSectionFromProceduralMesh(UProceduralMeshComponent * InProcMesh,int32 SectionIndex,TArray<FVector> & Vertices,TArray<int32> & Triangles,TArray<FVector> & Normals,TArray<FVector2D> & UVs,TArray<FProcMeshTangent> & Tangents)
```

[Разбор связанной реализации](symbols-0721.md#sym-720359)

Комментарий исходника

```
Grab geometry data from a ProceduralMeshComponent.
```

<a id="sym-720433"></a>

## UKismetProceduralMeshLibrary::SliceProceduralMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/KismetProceduralMeshLibrary.h, строка 109 · prototype

```
UE_API void UKismetProceduralMeshLibrary::SliceProceduralMesh(UProceduralMeshComponent * InProcMesh,FVector PlanePosition,FVector PlaneNormal,bool bCreateOtherHalf,UProceduralMeshComponent * & OutOtherHalfProcMesh,EProcMeshSliceCapOption CapOption,UMaterialInterface * CapMaterial)
```

[Разбор связанной реализации](symbols-0721.md#sym-720365)

Комментарий исходника

```
Slice the ProceduralMeshComponent (including simple convex collision) using a plane. Optionally create 'cap' geometry. 
@param	InProcMesh				ProceduralMeshComponent to slice
@param	PlanePosition			Point on the plane to use for slicing, in world space
@param	PlaneNormal				Normal of plane used for slicing. Geometry on the positive side of the plane will be kept.
@param	bCreateOtherHalf		If true, an additional ProceduralMeshComponent (OutOtherHalfProcMesh) will be created using the other half of the sliced geometry
@param	OutOtherHalfProcMesh	If bCreateOtherHalf is set, this is the new component created. Its owner will be the same as the supplied InProcMesh.
@param	CapOption				If and how to create 'cap' geometry on the slicing plane
@param	CapMaterial				If creating a new section for the cap, assign this material to that section
```

<a id="sym-720434"></a>

## FProcMeshTangent::FProcMeshTangent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 33 · function

```
FProcMeshTangent::FProcMeshTangent()
```

AST · строки 33–36

```
34 Инициализирует — : TangentX(1.f, 0.f, 0.f) , bFlipTangentY(false)
36 Пустое тело функции.
```

<a id="sym-720435"></a>

## FProcMeshTangent::FProcMeshTangent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 38 · function

```
FProcMeshTangent::FProcMeshTangent(float X,float Y,float Z)
```

AST · строки 38–41

```
39 Инициализирует — : TangentX(X, Y, Z) , bFlipTangentY(false)
41 Пустое тело функции.
```

<a id="sym-720436"></a>

## FProcMeshTangent::FProcMeshTangent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 43 · function

```
FProcMeshTangent::FProcMeshTangent(FVector InTangentX,bool bInFlipTangentY)
```

AST · строки 43–46

```
44 Инициализирует — : TangentX(InTangentX) , bFlipTangentY(bInFlipTangentY)
46 Пустое тело функции.
```

<a id="sym-720437"></a>

## FProcMeshVertex::FProcMeshVertex

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 89 · function

```
FProcMeshVertex::FProcMeshVertex()
```

AST · строки 89–98

```
90 Инициализирует — : Position(0.f, 0.f, 0.f) , Normal(0.f, 0.f, 1.f) , Tangent(FVector(1.f, 0.f, 0.f), false) , Color(255, 255, 255) , UV0(0.f, 0.f) , UV1(0.f, 0.f) , UV2(0.f, 0.f) , UV3(0.f, 0.f)
98 Пустое тело функции.
```

<a id="sym-720438"></a>

## FProcMeshSection::FProcMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 127 · function

```
FProcMeshSection::FProcMeshSection()
```

AST · строки 127–131

```
128 Инициализирует — : SectionLocalBox(ForceInit) , bEnableCollision(false) , bSectionVisible(true)
131 Пустое тело функции.
```

<a id="sym-720439"></a>

## FProcMeshSection::Reset

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 134 · function

```
void FProcMeshSection::Reset()
```

AST · строки 134–141

```
136 Вызывает ProcVertexBuffer.Empty()
137 Вызывает ProcIndexBuffer.Empty()
138 Вызывает SectionLocalBox.Init()
139 Записывает в bEnableCollision значение false
140 Записывает в bSectionVisible значение true
```

<a id="sym-720440"></a>

## UProceduralMeshComponent::UProceduralMeshComponent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 154 · prototype

```
UE_API UProceduralMeshComponent::UProceduralMeshComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0721.md#sym-720383)

<a id="sym-720441"></a>

## UProceduralMeshComponent::CreateMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 169 · function

```
void UProceduralMeshComponent::CreateMeshSection(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bCreateCollision)
```

AST · строки 169–173

```
171 Объявляет — TArray<FVector2D> EmptyArray;
172 Вызывает CreateMeshSection(SectionIndex, Vertices, Triangles, Normals, UV0, EmptyArray, EmptyArray, EmptyArray, VertexColors, Tangents, bCreateCollision)
```

<a id="sym-720442"></a>

## UProceduralMeshComponent::CreateMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 175 · prototype

```
UE_API void UProceduralMeshComponent::CreateMeshSection(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bCreateCollision)
```

[Разбор связанной реализации](symbols-0721.md#sym-720386)

<a id="sym-720443"></a>

## UProceduralMeshComponent::CreateMeshSection_LinearColor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 190 · prototype

```
UE_API void UProceduralMeshComponent::CreateMeshSection_LinearColor(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FLinearColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bCreateCollision,bool bSRGBConversion=false)
```

[Разбор связанной реализации](symbols-0721.md#sym-720385)

Комментарий исходника

```
Create/replace a section for this procedural mesh component.
@param	SectionIndex		Index of the section to create or replace.
@param	Vertices			Vertex buffer of all vertex positions to use for this mesh section.
@param	Triangles			Index buffer indicating which vertices make up each triangle. Length must be a multiple of 3.
@param	Normals				Optional array of normal vectors for each vertex. If supplied, must be same length as Vertices array.
@param	UV0					Optional array of texture co-ordinates for each vertex. If supplied, must be same length as Vertices array.
@param	VertexColors		Optional array of colors for each vertex. If supplied, must be same length as Vertices array.
@param	Tangents			Optional array of tangent vector for each vertex. If supplied, must be same length as Vertices array.
@param	bCreateCollision	Indicates whether collision should be created for this section. This adds significant cost.
@param	bSRGBConversion		Whether to do sRGB conversion when converting FLinearColor to FColor
```

<a id="sym-720444"></a>

## UProceduralMeshComponent::CreateMeshSection_LinearColor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 193 · function

```
void UProceduralMeshComponent::CreateMeshSection_LinearColor(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<int32> & Triangles,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FLinearColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bCreateCollision,bool bSRGBConversion=false)
```

AST · строки 193–197

```
195 Объявляет — TArray<FVector2D> EmptyArray;
196 Вызывает CreateMeshSection_LinearColor(SectionIndex, Vertices, Triangles, Normals, UV0, EmptyArray, EmptyArray, EmptyArray, VertexColors, Tangents, bCreateCollision, bSRGBConversion)
```

<a id="sym-720445"></a>

## UProceduralMeshComponent::UpdateMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 209 · function

```
void UProceduralMeshComponent::UpdateMeshSection(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents)
```

AST · строки 209–213

```
211 Объявляет — TArray<FVector2D> EmptyArray;
212 Вызывает UpdateMeshSection(SectionIndex, Vertices, Normals, UV0, EmptyArray, EmptyArray, EmptyArray, VertexColors, Tangents)
```

<a id="sym-720446"></a>

## UProceduralMeshComponent::UpdateMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 215 · prototype

```
UE_API void UProceduralMeshComponent::UpdateMeshSection(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents)
```

[Разбор связанной реализации](symbols-0721.md#sym-720389)

<a id="sym-720447"></a>

## UProceduralMeshComponent::UpdateMeshSection_LinearColor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 227 · prototype

```
UE_API void UProceduralMeshComponent::UpdateMeshSection_LinearColor(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FVector2D> & UV1,const TArray<FVector2D> & UV2,const TArray<FVector2D> & UV3,const TArray<FLinearColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bSRGBConversion=true)
```

[Разбор связанной реализации](symbols-0721.md#sym-720388)

Комментарий исходника

```
Updates a section of this procedural mesh component. This is faster than CreateMeshSection, but does not let you change topology. Collision info is also updated.
@param	Vertices			Vertex buffer of all vertex positions to use for this mesh section.
@param	Normals				Optional array of normal vectors for each vertex. If supplied, must be same length as Vertices array.
@param	UV0					Optional array of texture co-ordinates for each vertex. If supplied, must be same length as Vertices array.
@param	VertexColors		Optional array of colors for each vertex. If supplied, must be same length as Vertices array.
@param	Tangents			Optional array of tangent vector for each vertex. If supplied, must be same length as Vertices array.
@param	bSRGBConversion		Whether to do sRGB conversion when converting FLinearColor to FColor
```

<a id="sym-720448"></a>

## UProceduralMeshComponent::UpdateMeshSection_LinearColor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 230 · function

```
void UProceduralMeshComponent::UpdateMeshSection_LinearColor(int32 SectionIndex,const TArray<FVector> & Vertices,const TArray<FVector> & Normals,const TArray<FVector2D> & UV0,const TArray<FLinearColor> & VertexColors,const TArray<FProcMeshTangent> & Tangents,bool bSRGBConversion=true)
```

AST · строки 230–234

```
232 Объявляет — TArray<FVector2D> EmptyArray;
233 Вызывает UpdateMeshSection_LinearColor(SectionIndex, Vertices, Normals, UV0, EmptyArray, EmptyArray, EmptyArray, VertexColors, Tangents, bSRGBConversion)
```

<a id="sym-720449"></a>

## UProceduralMeshComponent::ClearMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 238 · prototype

```
UE_API void UProceduralMeshComponent::ClearMeshSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0721.md#sym-720391)

Комментарий исходника

```
Clear a section of the procedural mesh. Other sections do not change index.
```

<a id="sym-720450"></a>

## UProceduralMeshComponent::ClearAllMeshSections

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 242 · prototype

```
UE_API void UProceduralMeshComponent::ClearAllMeshSections()
```

[Разбор связанной реализации](symbols-0721.md#sym-720392)

Комментарий исходника

```
Clear all mesh sections and reset to empty state
```

<a id="sym-720451"></a>

## UProceduralMeshComponent::SetMeshSectionVisible

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 246 · prototype

```
UE_API void UProceduralMeshComponent::SetMeshSectionVisible(int32 SectionIndex,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0721.md#sym-720393)

Комментарий исходника

```
Control visibility of a particular section
```

<a id="sym-720452"></a>

## UProceduralMeshComponent::IsMeshSectionVisible

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 250 · prototype

```
UE_API bool UProceduralMeshComponent::IsMeshSectionVisible(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720395)

Комментарий исходника

```
Returns whether a particular section is currently visible
```

<a id="sym-720453"></a>

## UProceduralMeshComponent::GetNumSections

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 254 · prototype

```
UE_API int32 UProceduralMeshComponent::GetNumSections() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720396)

Комментарий исходника

```
Returns number of sections currently created for this component
```

<a id="sym-720454"></a>

## UProceduralMeshComponent::AddCollisionConvexMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 258 · prototype

```
UE_API void UProceduralMeshComponent::AddCollisionConvexMesh(TArray<FVector> ConvexVerts)
```

[Разбор связанной реализации](symbols-0721.md#sym-720397)

Комментарий исходника

```
Add simple collision convex to this component
```

<a id="sym-720455"></a>

## UProceduralMeshComponent::ClearCollisionConvexMeshes

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 262 · prototype

```
UE_API void UProceduralMeshComponent::ClearCollisionConvexMeshes()
```

[Разбор связанной реализации](symbols-0721.md#sym-720398)

Комментарий исходника

```
Remove collision meshes from this component
```

<a id="sym-720456"></a>

## UProceduralMeshComponent::SetCollisionConvexMeshes

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 265 · prototype

```
UE_API void UProceduralMeshComponent::SetCollisionConvexMeshes(const TArray<TArray<FVector>> & ConvexMeshes)
```

[Разбор связанной реализации](symbols-0721.md#sym-720399)

Комментарий исходника

```
Function to replace _all_ simple collision in one go
```

<a id="sym-720457"></a>

## UProceduralMeshComponent::GetTriMeshSizeEstimates

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 268 · prototype

```
UE_API bool UProceduralMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720406)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-720458"></a>

## UProceduralMeshComponent::GetPhysicsTriMeshData

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 269 · prototype

```
UE_API bool UProceduralMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-0721.md#sym-720407)

<a id="sym-720459"></a>

## UProceduralMeshComponent::ContainsPhysicsTriMeshData

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 270 · prototype

```
UE_API bool UProceduralMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720408)

<a id="sym-720460"></a>

## UProceduralMeshComponent::WantsNegXTriMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 271 · function

```
bool UProceduralMeshComponent::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–271

```
271 Возвращает false
```

<a id="sym-720461"></a>

## UProceduralMeshComponent::GetProcMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 295 · prototype

```
UE_API FProcMeshSection * UProceduralMeshComponent::GetProcMeshSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0721.md#sym-720403)

Комментарий исходника

```
Get pointer to internal data for one section of this procedural mesh component. 
Note that pointer will becomes invalid if sections are added or removed.
```

<a id="sym-720462"></a>

## UProceduralMeshComponent::SetProcMeshSection

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 298 · prototype

```
UE_API void UProceduralMeshComponent::SetProcMeshSection(int32 SectionIndex,const FProcMeshSection & Section)
```

[Разбор связанной реализации](symbols-0721.md#sym-720404)

Комментарий исходника

```
Replace a section with new section geometry
```

<a id="sym-720463"></a>

## UProceduralMeshComponent::CreateSceneProxy

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 301 · prototype

```
UE_API FPrimitiveSceneProxy * UProceduralMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0721.md#sym-720401)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-720464"></a>

## UProceduralMeshComponent::GetBodySetup

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 302 · prototype

```
UE_API class UBodySetup * UProceduralMeshComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0721.md#sym-720413)

<a id="sym-720465"></a>

## UProceduralMeshComponent::GetMaterialFromCollisionFaceIndex

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 303 · prototype

```
UE_API UMaterialInterface * UProceduralMeshComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720414)

<a id="sym-720466"></a>

## UProceduralMeshComponent::GetNumMaterials

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 307 · prototype

```
UE_API int32 UProceduralMeshComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720402)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-720467"></a>

## UProceduralMeshComponent::PostLoad

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 311 · prototype

```
UE_API void UProceduralMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0721.md#sym-720384)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-720468"></a>

## UProceduralMeshComponent::CalcBounds

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 315 · prototype

```
UE_API FBoxSphereBounds UProceduralMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720405)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-720469"></a>

## UProceduralMeshComponent::UpdateLocalBounds

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 321 · prototype

```
UE_API void UProceduralMeshComponent::UpdateLocalBounds()
```

[Разбор связанной реализации](symbols-0721.md#sym-720400)

Комментарий исходника

```
Update LocalBounds member from the local box of each section
```

<a id="sym-720470"></a>

## UProceduralMeshComponent::CreateProcMeshBodySetup

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 323 · prototype

```
UE_API void UProceduralMeshComponent::CreateProcMeshBodySetup()
```

[Разбор связанной реализации](symbols-0721.md#sym-720410)

Комментарий исходника

```
Ensure ProcMeshBodySetup is allocated and configured
```

<a id="sym-720471"></a>

## UProceduralMeshComponent::UpdateCollision

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 325 · prototype

```
UE_API void UProceduralMeshComponent::UpdateCollision()
```

[Разбор связанной реализации](symbols-0721.md#sym-720411)

Комментарий исходника

```
Mark collision data as dirty, and re-create on instance if necessary
```

<a id="sym-720472"></a>

## UProceduralMeshComponent::FinishPhysicsAsyncCook

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 327 · prototype

```
UE_API void UProceduralMeshComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

[Разбор связанной реализации](symbols-0721.md#sym-720412)

Комментарий исходника

```
Once async physics cook is done, create needed state
```

<a id="sym-720473"></a>

## UProceduralMeshComponent::CreateBodySetupHelper

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshComponent.h, строка 330 · prototype

```
UE_API UBodySetup * UProceduralMeshComponent::CreateBodySetupHelper()
```

[Разбор связанной реализации](symbols-0721.md#sym-720409)

Комментарий исходника

```
Helper to create new body setup objects
```

<a id="sym-720474"></a>

## BuildMeshDescription

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshConversion.h, строка 13 · prototype

```
FMeshDescription BuildMeshDescription(UProceduralMeshComponent * ProcMeshComp)
```

[Разбор связанной реализации](symbols-0721.md#sym-720421)

<a id="sym-720475"></a>

## MeshDescriptionToProcMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/Public/ProceduralMeshConversion.h, строка 17 · prototype

```
void MeshDescriptionToProcMesh(const FMeshDescription & MeshDescription,UProceduralMeshComponent * ProcMeshComp)
```

[Разбор связанной реализации](symbols-0721.md#sym-720420)

<a id="sym-720476"></a>

## FProceduralMeshComponentDetails::MakeInstance

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FProceduralMeshComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FProceduralMeshComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FProceduralMeshComponentDetails)
```

<a id="sym-720477"></a>

## FProceduralMeshComponentDetails::CustomizeDetails

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.cpp, строка 29 · function

```
void FProceduralMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–58

```
31 Объявляет — IDetailCategoryBuilder& ProcMeshCategory = DetailBuilder.EditCategory("ProceduralMesh");
33 Объявляет — const FText ConvertToStaticMeshText = LOCTEXT("ConvertToStaticMesh", "Create StaticMesh");
36 Записывает в SelectedObjectsList значение DetailBuilder.GetSelectedObjects()
38 Операция — ProcMeshCategory.AddCustomRow(ConvertToStaticMeshText, false) .NameContent() [ SNullWidget::NullWidget ] .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SButton) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("ConvertToStaticMeshTooltip", "Create a new StaticMesh asset using current geometry from this ProceduralMeshComponent. Does not modify instance.")) .OnClicked(this, &FProceduralMeshComponentDetails::ClickedOnConvertToStaticMesh) .IsEnabled(this, &FProceduralMeshComponentDetails::ConvertToStaticMeshEnabled) .Content() [ SNew(STextBlock) .Text(ConvertToStaticMeshText) ] ]
```

<a id="sym-720478"></a>

## FProceduralMeshComponentDetails::GetFirstSelectedProcMeshComp

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.cpp, строка 60 · function

```
UProceduralMeshComponent * FProceduralMeshComponentDetails::GetFirstSelectedProcMeshComp() const
```

AST · строки 60–76

```
63 Объявляет — UProceduralMeshComponent* ProcMeshComp = nullptr;
64 Перебор — for (const TWeakObjectPtr<UObject>& Object : SelectedObjectsList)
66   Объявляет — UProceduralMeshComponent* TestProcComp = Cast<UProceduralMeshComponent>(Object.Get());
68   Если (TestProcComp != nullptr && !TestProcComp->IsTemplate())
70     Записывает в ProcMeshComp значение TestProcComp
71     Выходит из ближайшего цикла или switch — break;
75 Возвращает ProcMeshComp
```

<a id="sym-720479"></a>

## FProceduralMeshComponentDetails::ConvertToStaticMeshEnabled

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.cpp, строка 78 · function

```
bool FProceduralMeshComponentDetails::ConvertToStaticMeshEnabled() const
```

AST · строки 78–81

```
80 Возвращает GetFirstSelectedProcMeshComp() != nullptr
```

<a id="sym-720480"></a>

## FProceduralMeshComponentDetails::ClickedOnConvertToStaticMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.cpp, строка 83 · function

```
FReply FProceduralMeshComponentDetails::ClickedOnConvertToStaticMesh()
```

AST · строки 83–195

```
86 Объявляет — UProceduralMeshComponent* ProcMeshComp = GetFirstSelectedProcMeshComp();
87 Если (ProcMeshComp != nullptr)
89   Объявляет — FString NewNameSuggestion = FString(TEXT("ProcMesh"));
90   Объявляет — FString DefaultPath;
91   Объявляет — const FString DefaultDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
92   Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultDirectory, DefaultPath)
94   Если (DefaultPath.IsEmpty())
96     Записывает в DefaultPath значение TEXT("/Game/Meshes")
99   Объявляет — FString PackageName = DefaultPath / NewNameSuggestion;
100   Объявляет — FString Name;
101   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
102   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, Name)
104   Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("ConvertToStaticMeshPickName", "Choose New StaticMesh Location")) .DefaultAssetPath(FText::FromString(PackageName));
109   Если (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok)
112     Объявляет — FString UserPackageName = PickAssetPathWidget->GetFullAssetPath().ToString();
113     Объявляет — FName MeshName(*FPackageName::GetLongPackageAssetName(UserPackageName));
116     Если (MeshName == NAME_None)
119       Записывает в UserPackageName значение PackageName
120       Записывает в MeshName значение *Name
124     Объявляет — FMeshDescription MeshDescription = BuildMeshDescription(ProcMeshComp);
127     Если (MeshDescription.Polygons().Num() > 0)
130       Объявляет — UPackage* Package = CreatePackage(*UserPackageName);
131       Вызывает check(Package)
134       Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(Package, MeshName, RF_Public | RF_Standalone);
135       Вызывает StaticMesh->InitResources()
137       Вызывает StaticMesh->SetLightingGuid()
140       Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->AddSourceModel();
141       Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
142       Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
143       Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение false
144       Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
145       Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение false
146       Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение true
147       Записывает в SrcModel.BuildSettings.SrcLightmapIndex значение 0
148       Записывает в SrcModel.BuildSettings.DstLightmapIndex значение 1
149       Вызывает StaticMesh->CreateMeshDescription(0, MoveTemp(MeshDescription))
150       Вызывает StaticMesh->CommitMeshDescription(0)
153       Если (!ProcMeshComp->bUseComplexAsSimpleCollision )
155         Вызывает StaticMesh->CreateBodySetup()
156         Объявляет — UBodySetup* NewBodySetup = StaticMesh->GetBodySetup();
157         Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
158         Записывает в NewBodySetup->AggGeom.ConvexElems значение ProcMeshComp->ProcMeshBodySetup->AggGeom.ConvexElems
159         Записывает в NewBodySetup->bGenerateMirroredCollision значение false
160         Записывает в NewBodySetup->bDoubleSidedGeometry значение true
161         Записывает в NewBodySetup->CollisionTraceFlag значение CTF_UseDefault
162         Вызывает NewBodySetup->CreatePhysicsMeshes()
166       Объявляет — TSet<UMaterialInterface*> UniqueMaterials;
167       Объявляет — const int32 NumSections = ProcMeshComp->GetNumSections();
168       Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
170         Объявляет — FProcMeshSection *ProcSection = ProcMeshComp->GetProcMeshSection(SectionIdx);
172         Объявляет — UMaterialInterface *Material = ProcMeshComp->GetMaterial(SectionIdx);
173         Вызывает UniqueMaterials.Add(Material)
176       Перебор — for (auto* Material : UniqueMaterials)
178         Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material))
182       Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
185       Вызывает StaticMesh->Build(false)
186       Вызывает StaticMesh->PostEditChange()
189       Вызывает FAssetRegistryModule::AssetCreated(StaticMesh)
194 Возвращает FReply::Handled()
```

<a id="sym-720481"></a>

## FProceduralMeshComponentDetails::MakeInstance

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FProceduralMeshComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0721.md#sym-720476)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-720482"></a>

## FProceduralMeshComponentDetails::CustomizeDetails

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.h, строка 20 · prototype

```
void FProceduralMeshComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0721.md#sym-720477)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-720483"></a>

## FProceduralMeshComponentDetails::ClickedOnConvertToStaticMesh

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.h, строка 23 · prototype

```
FReply FProceduralMeshComponentDetails::ClickedOnConvertToStaticMesh()
```

[Разбор связанной реализации](symbols-0721.md#sym-720480)

Комментарий исходника

```
Handle clicking the convert button
```

<a id="sym-720484"></a>

## FProceduralMeshComponentDetails::ConvertToStaticMeshEnabled

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.h, строка 26 · prototype

```
bool FProceduralMeshComponentDetails::ConvertToStaticMeshEnabled() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720479)

Комментарий исходника

```
Is the convert button enabled
```

<a id="sym-720485"></a>

## FProceduralMeshComponentDetails::GetFirstSelectedProcMeshComp

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentDetails.h, строка 29 · prototype

```
UProceduralMeshComponent * FProceduralMeshComponentDetails::GetFirstSelectedProcMeshComp() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720478)

Комментарий исходника

```
Util to get the ProcMeshComp we want to convert
```

<a id="sym-720486"></a>

## FProceduralMeshComponentEditorPlugin::StartupModule

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentEditorPlugin.cpp, строка 14 · prototype

```
void FProceduralMeshComponentEditorPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-720487"></a>

## FProceduralMeshComponentEditorPlugin::ShutdownModule

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentEditorPlugin.cpp, строка 15 · prototype

```
void FProceduralMeshComponentEditorPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720489)

<a id="sym-720488"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentEditorPlugin.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FProceduralMeshComponentEditorPlugin,ProceduralMeshComponentEditor)
```

Границы Ctags · строки 18–28

```
25 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
26 Вызывает PropertyModule.RegisterCustomClassLayout(UProceduralMeshComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FProceduralMeshComponentDetails::MakeInstance))
```

<a id="sym-720489"></a>

## FProceduralMeshComponentEditorPlugin::ShutdownModule

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Private/ProceduralMeshComponentEditorPlugin.cpp, строка 31 · function

```
void FProceduralMeshComponentEditorPlugin::ShutdownModule()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-720490"></a>

## IProceduralMeshComponentEditorPlugin::Get

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Public/IProceduralMeshComponentEditorPlugin.h, строка 22 · function

```
IProceduralMeshComponentEditorPlugin & IProceduralMeshComponentEditorPlugin::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked< IProceduralMeshComponentEditorPlugin >( "ProceduralMeshComponentEditorPlugin" )
```

<a id="sym-720491"></a>

## IProceduralMeshComponentEditorPlugin::IsAvailable

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/Public/IProceduralMeshComponentEditorPlugin.h, строка 32 · function

```
bool IProceduralMeshComponentEditorPlugin::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded( "ProceduralMeshComponentEditorPlugin" )
```

<a id="sym-720492"></a>

## FPropertyAccessEditorSystem::FResolveSegmentsContext::FResolveSegmentsContext

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 17 · function

```
FPropertyAccessEditorSystem::FResolveSegmentsContext::FResolveSegmentsContext(const UStruct * InStruct,TArrayView<const FString> InPath,FPropertyAccessPath & InAccessPath)
```

AST · строки 17–22

```
18 Инициализирует — : Struct(InStruct) , CurrentStruct(InStruct) , Path(InPath) , AccessPath(InAccessPath)
22 Пустое тело функции.
```

<a id="sym-720493"></a>

## FPropertyAccessEditorSystem::ResolveSegments_CheckProperty

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 69 · function

```
ESegmentResolveResult FPropertyAccessEditorSystem::ResolveSegments_CheckProperty(FPropertyAccessSegment & InSegment,FProperty * InProperty,FResolveSegmentsContext & InContext,bool & bOutThreadSafe)
```

AST · строки 69–154

```
71 Записывает в InSegment.Property значение InProperty
74 Если (InContext.bPerformValidation && InProperty && !InProperty->HasAnyPropertyFlags(CPF_ReturnParm) && !GetDefault<UPersonaOptions>()->IsAllowedProperty(InProperty))
76   Записывает в InContext.ErrorMessage значение FText::Format(LOCTEXT("PropertyIsDisallowedByPermissions", "Property '{0}' is not allowed for property access for @@"), FText::FromName(InProperty->GetFName()))
77   Возвращает ESegmentResolveResult::Failed
81 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty);
82 Если (ArrayProperty != nullptr && InSegment.ArrayIndex != INDEX_NONE)
85   Если (FStructProperty* ArrayOfStructsProperty = CastField<FStructProperty>(ArrayProperty->Inner))
87     Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::ArrayOfStructs
88     Записывает в InSegment.Struct значение ArrayOfStructsProperty->Struct
91   Иначе
91     Если (FObjectPropertyBase* ArrayOfObjectsProperty = CastField<FObjectPropertyBase>(ArrayProperty->Inner))
93       Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::ArrayOfObjects
94       Записывает в InSegment.Struct значение ArrayOfObjectsProperty->PropertyClass
95       Если (!InContext.bFinalSegment)
97         Записывает в bOutThreadSafe значение false
100     Иначе
102       Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::Array
106 Иначе
106   Если (InContext.bFinalSegment)
108     Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::Leaf
109     Записывает в InSegment.Struct значение nullptr
112   Иначе
112     Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
114       Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::Struct
115       Записывает в InSegment.Struct значение StructProperty->Struct
118     Иначе
118       Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
120         Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::Object
121         Записывает в InSegment.Struct значение ObjectProperty->PropertyClass
122         Если (!InContext.bFinalSegment)
124           Записывает в bOutThreadSafe значение false
128       Иначе
128         Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(InProperty))
130           Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::WeakObject
131           Записывает в InSegment.Struct значение WeakObjectProperty->PropertyClass
132           Если (!InContext.bFinalSegment)
134             Записывает в bOutThreadSafe значение false
138         Иначе
138           Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InProperty))
140             Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::SoftObject
141             Записывает в InSegment.Struct значение SoftObjectProperty->PropertyClass
142             Если (!InContext.bFinalSegment)
144               Записывает в bOutThreadSafe значение false
147           Иначе
149             Записывает в InContext.ErrorMessage значение FText::Format(LOCTEXT("UnrecognisedProperty", "Property '{0}' is unrecognised in property path for @@"), InProperty ? FText::FromName(InProperty->GetFName()) : LOCTEXT("Null", "Null"))
150             Возвращает ESegmentResolveResult::Failed
153 Возвращает ESegmentResolveResult::Succeeded
```

<a id="sym-720494"></a>

## FPropertyAccessEditorSystem::ResolveSegments_CheckFunction

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 156 · function

```
ESegmentResolveResult FPropertyAccessEditorSystem::ResolveSegments_CheckFunction(FPropertyAccessSegment & InSegment,UFunction * InFunction,FResolveSegmentsContext & InContext)
```

AST · строки 156–198

```
158 Вызывает check(InFunction)
160 Записывает в InSegment.Function значение InFunction
161 Обновляет InSegment.Flags операцией |= с (uint16)EPropertyAccessSegmentFlags::Function
163 Если (InContext.bPerformValidation && !FBlueprintActionDatabase::IsFunctionAllowed(InFunction, FBlueprintActionDatabase::EPermissionsContext::Property))
165   Записывает в InContext.ErrorMessage значение FText::Format(LOCTEXT("FunctionIsDisallowedByPermissions", "Function '{0}' is not allowed for property access for @@"), FText::FromName(InFunction->GetFName()))
166   Возвращает ESegmentResolveResult::Failed
170 Если (InFunction->NumParms != 1)
172   Записывает в InContext.ErrorMessage значение FText::Format(LOCTEXT("FunctionHasTooManyParameters", "Function '{0}' has too many parameters in property path for @@"), FText::FromName(InFunction->GetFName()))
173   Возвращает ESegmentResolveResult::Failed
176 Объявляет — FProperty* ReturnProperty = InFunction->GetReturnProperty();
177 Если (ReturnProperty == nullptr)
179   Записывает в InContext.ErrorMessage значение FText::Format(LOCTEXT("FunctionHasNoReturnValue", "Function '{0}' has no return value in property path for @@"), FText::FromName(InFunction->GetFName()))
180   Возвращает ESegmentResolveResult::Failed
184 Объявляет — bool bThreadSafeProperty = true;
185 Объявляет — const ESegmentResolveResult Result = ResolveSegments_CheckProperty(InSegment, ReturnProperty, InContext, bThreadSafeProperty);
186 Если (Result != ESegmentResolveResult::Failed)
193   Объявляет — const bool bThreadSafeFunction = FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(InFunction);
194   Обновляет InContext.bWasThreadSafe операцией &= с (bThreadSafeProperty && bThreadSafeFunction) || (!bThreadSafeProperty && bThreadSafeFunction)
197 Возвращает Result
```

<a id="sym-720495"></a>

## FPropertyAccessEditorSystem::ResolveSegments

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 201 · function

```
EPropertyAccessResolveResult FPropertyAccessEditorSystem::ResolveSegments(FResolveSegmentsContext & InContext)
```

AST · строки 201–278

```
203 Вызывает check(InContext.Struct)
205 Если (InContext.Path.Num() > 0)
207   Цикл — for(int32 SegmentIndex = 0; SegmentIndex < InContext.Path.Num(); ++SegmentIndex)
209     Объявляет — const FString& SegmentString = InContext.Path[SegmentIndex];
211     Объявляет — FPropertyAccessSegment& Segment = InContext.Segments.AddDefaulted_GetRef();
212     Объявляет — const TCHAR* PropertyNamePtr = nullptr;
213     Объявляет — int32 PropertyNameLength = 0;
214     Объявляет — int32 ArrayIndex = INDEX_NONE;
215     Вызывает PropertyPathHelpers::FindFieldNameAndArrayIndex(SegmentString.Len(), *SegmentString, PropertyNameLength, &PropertyNamePtr, ArrayIndex)
216     Вызывает ensure(PropertyNamePtr != nullptr)
217     Объявляет — FString PropertyNameString = FString::ConstructFromPtrSize(PropertyNamePtr, PropertyNameLength);
218     Записывает в Segment.Name значение FName(*PropertyNameString, FNAME_Find)
219     Записывает в Segment.ArrayIndex значение ArrayIndex
221     Записывает в InContext.SegmentIndex значение SegmentIndex
222     Записывает в InContext.bFinalSegment значение SegmentIndex == InContext.Path.Num() - 1
224     Если (InContext.CurrentStruct == nullptr)
226       Записывает в InContext.ErrorMessage значение LOCTEXT("MalformedPath", "Malformed property path for @@")
227       Возвращает EPropertyAccessResolveResult::Failed
231     Объявляет — FFieldVariant Field = FindUFieldOrFProperty(InContext.CurrentStruct, Segment.Name);
232     Если (!Field.IsValid())
234       Записывает в InContext.ErrorMessage значение FText::Format(LOCTEXT("InvalidField", "Invalid field '{0}' found in property path for @@"), FText::FromName(Segment.Name))
235       Возвращает EPropertyAccessResolveResult::Failed
238     Если (FProperty* Property = Field.Get<FProperty>())
240       Если (ResolveSegments_CheckProperty(Segment, Property, InContext, InContext.bWasThreadSafe) == ESegmentResolveResult::Failed)
242         Возвращает EPropertyAccessResolveResult::Failed
245     Иначе
245       Если (UFunction* Function = Field.Get<UFunction>())
247         Если (ResolveSegments_CheckFunction(Segment, Function, InContext) == ESegmentResolveResult::Failed)
249           Возвращает EPropertyAccessResolveResult::Failed
253     Записывает в InContext.CurrentStruct значение Segment.Struct
254     Ветка препроцессора — #if WITH_EDITOR
255       Если (InContext.bUseMostUpToDateClasses && InContext.CurrentStruct && InContext.CurrentStruct->IsA<UClass>())
258         Записывает в InContext.CurrentStruct значение FBlueprintEditorUtils::GetMostUpToDateClass(CastChecked<UClass>(InContext.CurrentStruct))
263   Если (InContext.Segments.Num() > 0)
265     Возвращает EPropertyAccessResolveResult::Succeeded
267   Иначе
269     Записывает в InContext.ErrorMessage значение LOCTEXT("NoSegments", "Unable to resolve any property path segments for @@")
270     Возвращает EPropertyAccessResolveResult::Failed
273 Иначе
275   Записывает в InContext.ErrorMessage значение LOCTEXT("InvalidPath", "Invalid path found for @@")
276   Возвращает EPropertyAccessResolveResult::Failed
```

<a id="sym-720496"></a>

## FPropertyAccessEditorSystem::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 280 · function

```
FPropertyAccessResolveResult FPropertyAccessEditorSystem::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,FProperty * & OutProperty,int32 & OutArrayIndex)
```

AST · строки 280–295

```
282 Объявляет — FPropertyAccessPath AccessPath;
283 Объявляет — FResolveSegmentsContext Context(InStruct, InPath, AccessPath);
284 Объявляет — FPropertyAccessResolveResult Result;
285 Записывает в Result.Result значение ResolveSegments(Context)
286 Записывает в Result.bIsThreadSafe значение Context.bWasThreadSafe
287 Если (Result.Result != EPropertyAccessResolveResult::Failed)
289   Объявляет — const FPropertyAccessSegment& LeafSegment = Context.Segments.Last();
290   Записывает в OutProperty значение LeafSegment.Property.Get()
291   Записывает в OutArrayIndex значение LeafSegment.ArrayIndex
294 Возвращает Result
```

<a id="sym-720497"></a>

## FPropertyAccessEditorSystem::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 297 · function

```
FPropertyAccessResolveResult FPropertyAccessEditorSystem::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,const IPropertyAccessEditor::FResolvePropertyAccessArgs & InArgs)
```

AST · строки 297–356

```
299 Объявляет — FPropertyAccessPath AccessPath;
300 Объявляет — FResolveSegmentsContext Context(InStruct, InPath, AccessPath);
301 Записывает в Context.bUseMostUpToDateClasses значение InArgs.bUseMostUpToDateClasses
302 Объявляет — FPropertyAccessResolveResult Result;
303 Записывает в Result.Result значение ResolveSegments(Context)
304 Записывает в Result.bIsThreadSafe значение Context.bWasThreadSafe
305 Если (Result.Result != EPropertyAccessResolveResult::Failed)
307   Цикл — for(int32 SegmentIndex = 0; SegmentIndex < Context.Segments.Num(); ++SegmentIndex)
309     Объявляет — const FPropertyAccessSegment& Segment = Context.Segments[SegmentIndex];
310     Если (EnumHasAllFlags((EPropertyAccessSegmentFlags)Segment.Flags, EPropertyAccessSegmentFlags::Function))
312       Если (InArgs.FunctionFunction != nullptr)
314         Вызывает check(Segment.Function != nullptr)
315         Вызывает check(Segment.Property.Get())
316         Вызывает InArgs.FunctionFunction(SegmentIndex, Segment.Function, Segment.Property.Get())
319     Иначе
321       Выбор ветви — switch((EPropertyAccessSegmentFlags)Segment.Flags & ~EPropertyAccessSegmentFlags::ModifierFlags)
323         Ветка EPropertyAccessSegmentFlags::Struct
324         Ветка EPropertyAccessSegmentFlags::Leaf
325         Ветка EPropertyAccessSegmentFlags::Object
326         Ветка EPropertyAccessSegmentFlags::WeakObject
327         Ветка EPropertyAccessSegmentFlags::SoftObject
329           Если (InArgs.PropertyFunction != nullptr)
331             Вызывает check(Segment.Property.Get())
332             Вызывает InArgs.PropertyFunction(SegmentIndex, Segment.Property.Get(), Segment.ArrayIndex)
334           Выходит из ближайшего цикла или switch — break;
336         Ветка EPropertyAccessSegmentFlags::Array
337         Ветка EPropertyAccessSegmentFlags::ArrayOfStructs
338         Ветка EPropertyAccessSegmentFlags::ArrayOfObjects
340           Если (InArgs.ArrayFunction != nullptr)
342             Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Segment.Property.Get());
343             Вызывает InArgs.ArrayFunction(SegmentIndex, ArrayProperty, Segment.ArrayIndex)
345           Выходит из ближайшего цикла или switch — break;
347         Ветка default
348           Вызывает check(false)
349           Выходит из ближайшего цикла или switch — break;
355 Возвращает Result
```

<a id="sym-720498"></a>

## FPropertyAccessEditorSystem::GetAccessType

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 358 · function

```
EPropertyAccessCopyType FPropertyAccessEditorSystem::GetAccessType(const FPropertyAccessSegment & InSegment)
```

AST · строки 358–399

```
360 Объявляет — FProperty* Property = InSegment.Property.Get();
361 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
364   Если (InSegment.ArrayIndex != INDEX_NONE)
366     Записывает в Property значение ArrayProperty->Inner
370 Если (CastField<FNameProperty>(Property))
372   Возвращает EPropertyAccessCopyType::Name
374 Иначе
374   Если (CastField<FBoolProperty>(Property))
376     Возвращает EPropertyAccessCopyType::Bool
378   Иначе
378     Если (CastField<FStructProperty>(Property))
380       Возвращает EPropertyAccessCopyType::Struct
382     Иначе
382       Если (CastField<FObjectPropertyBase>(Property))
384         Возвращает EPropertyAccessCopyType::Object
386       Иначе
386         Если (CastField<FArrayProperty>(Property) && Property->HasAnyPropertyFlags(CPF_EditFixedSize))
389           Возвращает EPropertyAccessCopyType::Array
391         Иначе
391           Если (Property->PropertyFlags & CPF_IsPlainOldData)
393             Возвращает EPropertyAccessCopyType::Plain
395           Иначе
397             Возвращает EPropertyAccessCopyType::Complex
```

<a id="sym-720499"></a>

## FPropertyAccessEditorSystem::GetCopyType

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 401 · function

```
EPropertyAccessCopyType FPropertyAccessEditorSystem::GetCopyType(const FPropertyAccessSegment & InSrcSegment,const FPropertyAccessSegment & InDestSegment,FText & OutErrorMessage)
```

AST · строки 401–550

```
403 Объявляет — FProperty* SrcProperty = InSrcSegment.Property.Get();
404 Вызывает check(SrcProperty)
406 Если (FArrayProperty* SrcArrayProperty = CastField<FArrayProperty>(SrcProperty))
409   Если (InSrcSegment.ArrayIndex != INDEX_NONE)
411     Записывает в SrcProperty значение SrcArrayProperty->Inner
415 Объявляет — FProperty* DestProperty = InDestSegment.Property.Get();
416 Вызывает check(DestProperty)
418 Если (FArrayProperty* DestArrayProperty = CastField<FArrayProperty>(DestProperty))
421   Если (InDestSegment.ArrayIndex != INDEX_NONE)
423     Записывает в DestProperty значение DestArrayProperty->Inner
427 Объявляет — EPropertyAccessCompatibility Compatibility = PropertyAccess::GetPropertyCompatibility(SrcProperty, DestProperty);
428 Если (Compatibility == EPropertyAccessCompatibility::Compatible)
430   Возвращает GetAccessType(InDestSegment)
432 Иначе
432   Если (Compatibility == EPropertyAccessCompatibility::Promotable)
434     Если (SrcProperty->IsA<FBoolProperty>())
436       Если (DestProperty->IsA<FByteProperty>())
438         Возвращает EPropertyAccessCopyType::PromoteBoolToByte
440       Иначе
440         Если (DestProperty->IsA<FIntProperty>())
442           Возвращает EPropertyAccessCopyType::PromoteBoolToInt32
444         Иначе
444           Если (DestProperty->IsA<FInt64Property>())
446             Возвращает EPropertyAccessCopyType::PromoteBoolToInt64
448           Иначе
448             Если (DestProperty->IsA<FFloatProperty>())
450               Возвращает EPropertyAccessCopyType::PromoteBoolToFloat
452             Иначе
452               Если (DestProperty->IsA<FDoubleProperty>())
454                 Возвращает EPropertyAccessCopyType::PromoteBoolToDouble
457     Иначе
457       Если (SrcProperty->IsA<FByteProperty>())
459         Если (DestProperty->IsA<FIntProperty>())
461           Возвращает EPropertyAccessCopyType::PromoteByteToInt32
463         Иначе
463           Если (DestProperty->IsA<FInt64Property>())
465             Возвращает EPropertyAccessCopyType::PromoteByteToInt64
467           Иначе
467             Если (DestProperty->IsA<FFloatProperty>())
469               Возвращает EPropertyAccessCopyType::PromoteByteToFloat
471             Иначе
471               Если (DestProperty->IsA<FDoubleProperty>())
473                 Возвращает EPropertyAccessCopyType::PromoteByteToDouble
476       Иначе
476         Если (SrcProperty->IsA<FIntProperty>())
478           Если (DestProperty->IsA<FInt64Property>())
480             Возвращает EPropertyAccessCopyType::PromoteInt32ToInt64
482           Иначе
482             Если (DestProperty->IsA<FFloatProperty>())
484               Возвращает EPropertyAccessCopyType::PromoteInt32ToFloat
486             Иначе
486               Если (DestProperty->IsA<FDoubleProperty>())
488                 Возвращает EPropertyAccessCopyType::PromoteInt32ToDouble
491         Иначе
491           Если (SrcProperty->IsA<FFloatProperty>())
493             Если (DestProperty->IsA<FDoubleProperty>())
495               Возвращает EPropertyAccessCopyType::PromoteFloatToDouble
498           Иначе
498             Если (SrcProperty->IsA<FDoubleProperty>())
500               Если (DestProperty->IsA<FFloatProperty>())
502                 Возвращает EPropertyAccessCopyType::DemoteDoubleToFloat
505             Иначе
505               Если (SrcProperty->IsA<FArrayProperty>() && DestProperty->IsA<FArrayProperty>())
507                 Объявляет — const FArrayProperty* SrcArrayProperty = CastField<const FArrayProperty>(SrcProperty);
508                 Объявляет — const FArrayProperty* DestArrayProperty = CastField<const FArrayProperty>(DestProperty);
510                 Если (SrcArrayProperty->Inner->IsA<FFloatProperty>())
512                   Если (DestArrayProperty->Inner->IsA<FDoubleProperty>())
514                     Возвращает EPropertyAccessCopyType::PromoteArrayFloatToDouble
517                 Иначе
517                   Если (SrcArrayProperty->Inner->IsA<FDoubleProperty>())
519                     Если (DestArrayProperty->Inner->IsA<FFloatProperty>())
521                       Возвращает EPropertyAccessCopyType::DemoteArrayDoubleToFloat
525               Иначе
525                 Если (SrcProperty->IsA<FMapProperty>() && DestProperty->IsA<FMapProperty>())
527                   Объявляет — const FMapProperty* SrcMapProperty = CastField<const FMapProperty>(SrcProperty);
528                   Объявляет — const FMapProperty* DestMapProperty = CastField<const FMapProperty>(DestProperty);
530                   Если (SrcMapProperty->ValueProp->IsA<FFloatProperty>())
532                     Если (DestMapProperty->ValueProp->IsA<FDoubleProperty>())
534                       Возвращает EPropertyAccessCopyType::PromoteMapValueFloatToDouble
537                   Иначе
537                     Если (SrcMapProperty->ValueProp->IsA<FDoubleProperty>())
539                       Если (DestMapProperty->ValueProp->IsA<FFloatProperty>())
541                         Возвращает EPropertyAccessCopyType::DemoteMapValueDoubleToFloat
547 Записывает в OutErrorMessage значение FText::Format(LOCTEXT("CopyTypeInvalidFormat", "@@ Cannot copy property ({0} -> {1})"), FText::FromString(SrcProperty->GetCPPType()), FText::FromString(DestProperty->GetCPPType()))
549 Возвращает EPropertyAccessCopyType::None
```

<a id="sym-720500"></a>

## FPropertyAccessEditorSystem::CompileCopy

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 552 · function

```
bool FPropertyAccessEditorSystem::CompileCopy(const UStruct * InStruct,const FOnPropertyAccessDetermineBatchId & InOnDetermineBatchId,FPropertyAccessLibrary & InLibrary,FPropertyAccessLibraryCompiler::FQueuedCopy & OutCopy)
```

AST · строки 552–613

```
554 Объявляет — FPropertyAccessPath SrcAccessPath;
555 Объявляет — FPropertyAccessPath DestAccessPath;
557 Объявляет — FResolveSegmentsContext SrcContext(InStruct, OutCopy.SourcePath, SrcAccessPath);
558 Записывает в SrcContext.bPerformValidation значение GetDefault<UAnimBlueprintSettings>()->bPerformValidation
560 Объявляет — FResolveSegmentsContext DestContext(InStruct, OutCopy.DestPath, DestAccessPath);
561 Записывает в DestContext.bPerformValidation значение false
563 Записывает в OutCopy.SourceResult значение ResolveSegments(SrcContext)
564 Записывает в OutCopy.SourceErrorText значение SrcContext.ErrorMessage
565 Записывает в OutCopy.DestResult значение ResolveSegments(DestContext)
566 Записывает в OutCopy.DestErrorText значение DestContext.ErrorMessage
568 Если (OutCopy.SourceResult != EPropertyAccessResolveResult::Failed && OutCopy.DestResult != EPropertyAccessResolveResult::Failed)
570   Объявляет — FText CopyTypeError;
571   Объявляет — EPropertyAccessCopyType CopyType = GetCopyType(SrcContext.Segments.Last(), DestContext.Segments.Last(), CopyTypeError);
572   Если (CopyType != EPropertyAccessCopyType::None)
574     Объявляет — FPropertyAccessCopyContext CopyContext;
575     Записывает в CopyContext.Object значение OutCopy.AssociatedObject
576     Записывает в CopyContext.ContextId значение OutCopy.ContextId
577     Записывает в CopyContext.SourcePathAsText значение PropertyAccess::MakeTextPath(OutCopy.SourcePath, InStruct)
578     Записывает в CopyContext.DestPathAsText значение PropertyAccess::MakeTextPath(OutCopy.DestPath, InStruct)
579     Записывает в CopyContext.bSourceThreadSafe значение DestContext.bWasThreadSafe
580     Записывает в CopyContext.bDestThreadSafe значение SrcContext.bWasThreadSafe
582     Записывает в OutCopy.BatchId значение InOnDetermineBatchId.IsBound() ? InOnDetermineBatchId.Execute(CopyContext) : 0
583     Вызывает check(OutCopy.BatchId >= 0)
584     Вызывает InLibrary.CopyBatchArray.SetNum(FMath::Max(OutCopy.BatchId + 1, InLibrary.CopyBatchArray.Num()))
586     Записывает в OutCopy.BatchIndex значение InLibrary.CopyBatchArray[OutCopy.BatchId].Copies.Num()
587     Объявляет — FPropertyAccessCopy& Copy = InLibrary.CopyBatchArray[OutCopy.BatchId].Copies.AddDefaulted_GetRef();
588     Записывает в Copy.AccessIndex значение InLibrary.SrcPaths.Num()
589     Записывает в Copy.DestAccessStartIndex значение InLibrary.DestPaths.Num()
590     Записывает в Copy.DestAccessEndIndex значение InLibrary.DestPaths.Num() + 1
591     Записывает в Copy.Type значение CopyType
593     Записывает в SrcAccessPath.PathSegmentStartIndex значение InLibrary.PathSegments.Num()
594     Записывает в SrcAccessPath.PathSegmentCount значение SrcContext.Segments.Num()
595     Вызывает InLibrary.SrcPaths.Add(SrcAccessPath)
596     Вызывает InLibrary.PathSegments.Append(SrcContext.Segments)
598     Записывает в DestAccessPath.PathSegmentStartIndex значение InLibrary.PathSegments.Num()
599     Записывает в DestAccessPath.PathSegmentCount значение DestContext.Segments.Num()
600     Вызывает InLibrary.DestPaths.Add(DestAccessPath)
601     Вызывает InLibrary.PathSegments.Append(DestContext.Segments)
603     Возвращает true
605   Иначе
607     Записывает в OutCopy.SourceResult значение EPropertyAccessResolveResult::Failed
608     Записывает в OutCopy.SourceErrorText значение CopyTypeError
612 Возвращает false
```

<a id="sym-720501"></a>

## FPropertyAccessEditorSystem::CompileAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 615 · function

```
bool FPropertyAccessEditorSystem::CompileAccess(const UStruct * InStruct,FPropertyAccessLibrary & InLibrary,FPropertyAccessLibraryCompiler::FQueuedAccess & OutAccess)
```

AST · строки 615–639

```
617 Объявляет — FPropertyAccessPath AccessPath;
619 Объявляет — FResolveSegmentsContext Context(InStruct, OutAccess.Path, AccessPath);
620 Записывает в Context.bPerformValidation значение false
622 Записывает в OutAccess.Result значение ResolveSegments(Context)
623 Записывает в OutAccess.ErrorText значение Context.ErrorMessage
625 Если (OutAccess.Result != EPropertyAccessResolveResult::Failed)
627   Записывает в OutAccess.AccessIndex значение InLibrary.DestPaths.Num()
628   Записывает в OutAccess.AccessType значение GetAccessType(Context.Segments.Last())
630   Записывает в AccessPath.PathSegmentStartIndex значение InLibrary.PathSegments.Num()
631   Записывает в AccessPath.PathSegmentCount значение Context.Segments.Num()
632   Вызывает InLibrary.DestPaths.Add(AccessPath)
633   Вызывает InLibrary.PathSegments.Append(Context.Segments)
635   Возвращает true
638 Возвращает false
```

<a id="sym-720502"></a>

## PropertyAccess::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 644 · function

```
FPropertyAccessResolveResult PropertyAccess::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,FProperty * & OutProperty,int32 & OutArrayIndex)
```

AST · строки 644–647

```
646 Возвращает ::FPropertyAccessEditorSystem::ResolvePropertyAccess(InStruct, InPath, OutProperty, OutArrayIndex)
```

<a id="sym-720503"></a>

## PropertyAccess::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 649 · function

```
FPropertyAccessResolveResult PropertyAccess::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,const IPropertyAccessEditor::FResolvePropertyAccessArgs & InArgs)
```

AST · строки 649–652

```
651 Возвращает ::FPropertyAccessEditorSystem::ResolvePropertyAccess(InStruct, InPath, InArgs)
```

<a id="sym-720504"></a>

## PropertyAccess::GetPropertyCompatibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 654 · function

```
EPropertyAccessCompatibility PropertyAccess::GetPropertyCompatibility(const FProperty * InPropertyA,const FProperty * InPropertyB)
```

AST · строки 654–794

```
656 Если (InPropertyA == InPropertyB)
658   Возвращает EPropertyAccessCompatibility::Compatible
661 Если (InPropertyA == nullptr || InPropertyB == nullptr)
663   Возвращает EPropertyAccessCompatibility::Incompatible
667 Если (InPropertyA->IsA<FObjectPropertyBase>() && InPropertyB->IsA<FObjectPropertyBase>())
669   Объявляет — const FObjectPropertyBase* ObjectPropertyA = CastField<FObjectPropertyBase>(InPropertyA);
670   Объявляет — const FObjectPropertyBase* ObjectPropertyB = CastField<FObjectPropertyBase>(InPropertyB);
671   Если (ObjectPropertyA->PropertyClass->IsChildOf(ObjectPropertyB->PropertyClass))
673     Возвращает EPropertyAccessCompatibility::Compatible
678 Если (const FEnumProperty* EnumPropertyA = CastField<const FEnumProperty>(InPropertyA))
680   Записывает в InPropertyA значение EnumPropertyA->GetUnderlyingProperty()
683 Если (const FEnumProperty* EnumPropertyB = CastField<const FEnumProperty>(InPropertyB))
685   Записывает в InPropertyB значение EnumPropertyB->GetUnderlyingProperty()
688 Если (InPropertyA->SameType(InPropertyB))
690   Возвращает EPropertyAccessCompatibility::Compatible
692 Иначе
695   Если (InPropertyA->IsA<FBoolProperty>())
697     Если (InPropertyB->IsA<FByteProperty>() || InPropertyB->IsA<FIntProperty>() || InPropertyB->IsA<FInt64Property>() || InPropertyB->IsA<FFloatProperty>() || InPropertyB->IsA<FDoubleProperty>())
699       Возвращает EPropertyAccessCompatibility::Promotable
702   Иначе
702     Если (InPropertyA->IsA<FByteProperty>())
704       Если (InPropertyB->IsA<FIntProperty>() || InPropertyB->IsA<FInt64Property>() || InPropertyB->IsA<FFloatProperty>() || InPropertyB->IsA<FDoubleProperty>())
706         Возвращает EPropertyAccessCompatibility::Promotable
709     Иначе
709       Если (InPropertyA->IsA<FIntProperty>())
711         Если (InPropertyB->IsA<FInt64Property>() || InPropertyB->IsA<FFloatProperty>() || InPropertyB->IsA<FDoubleProperty>())
713           Возвращает EPropertyAccessCompatibility::Promotable
716       Иначе
716         Если (InPropertyA->IsA<FFloatProperty>())
718           Если (InPropertyB->IsA<FDoubleProperty>())
720             Возвращает EPropertyAccessCompatibility::Promotable
723         Иначе
723           Если (InPropertyA->IsA<FDoubleProperty>())
725             Если (InPropertyB->IsA<FFloatProperty>())
727               Возвращает EPropertyAccessCompatibility::Promotable
730           Иначе
730             Если (InPropertyA->IsA<FArrayProperty>() && InPropertyB->IsA<FArrayProperty>())
732               Объявляет — const FArrayProperty* ArrayPropertyA = CastField<const FArrayProperty>(InPropertyA);
733               Объявляет — const FArrayProperty* ArrayPropertyB = CastField<const FArrayProperty>(InPropertyB);
735               Если (ArrayPropertyA->Inner->IsA<FFloatProperty>())
737                 Если (ArrayPropertyB->Inner->IsA<FDoubleProperty>())
739                   Возвращает EPropertyAccessCompatibility::Promotable
742               Иначе
742                 Если (ArrayPropertyA->Inner->IsA<FDoubleProperty>())
744                   Если (ArrayPropertyB->Inner->IsA<FFloatProperty>())
746                     Возвращает EPropertyAccessCompatibility::Promotable
750             Иначе
750               Если (InPropertyA->IsA<FSetProperty>() && InPropertyB->IsA<FSetProperty>())
752                 Объявляет — const FSetProperty* SetPropertyA = CastField<const FSetProperty>(InPropertyA);
753                 Объявляет — const FSetProperty* SetPropertyB = CastField<const FSetProperty>(InPropertyB);
755                 Если (SetPropertyA->ElementProp->IsA<FFloatProperty>())
757                   Если (SetPropertyB->ElementProp->IsA<FDoubleProperty>())
759                     Возвращает EPropertyAccessCompatibility::Promotable
762                 Иначе
762                   Если (SetPropertyA->ElementProp->IsA<FDoubleProperty>())
764                     Если (SetPropertyB->ElementProp->IsA<FFloatProperty>())
766                       Возвращает EPropertyAccessCompatibility::Promotable
770               Иначе
770                 Если (InPropertyA->IsA<FMapProperty>() && InPropertyB->IsA<FMapProperty>())
773                   Объявляет — const FMapProperty* MapPropertyA = CastField<const FMapProperty>(InPropertyA);
774                   Объявляет — const FMapProperty* MapPropertyB = CastField<const FMapProperty>(InPropertyB);
776                   Если (MapPropertyA->ValueProp->IsA<FFloatProperty>())
778                     Если (MapPropertyB->ValueProp->IsA<FDoubleProperty>())
780                       Возвращает EPropertyAccessCompatibility::Promotable
783                   Иначе
783                     Если (MapPropertyA->ValueProp->IsA<FDoubleProperty>())
785                       Если (MapPropertyB->ValueProp->IsA<FFloatProperty>())
787                         Возвращает EPropertyAccessCompatibility::Promotable
793 Возвращает EPropertyAccessCompatibility::Incompatible
```

<a id="sym-720505"></a>

## PropertyAccess::GetPinTypeCompatibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 796 · function

```
EPropertyAccessCompatibility PropertyAccess::GetPinTypeCompatibility(const FEdGraphPinType & InPinTypeA,const FEdGraphPinType & InPinTypeB)
```

AST · строки 796–830

```
798 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
799 Если (Schema->ArePinTypesCompatible(InPinTypeA, InPinTypeB))
801   Возвращает EPropertyAccessCompatibility::Compatible
803 Иначе
806   Если (InPinTypeA.PinCategory == UEdGraphSchema_K2::PC_Boolean)
808     Если (InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Byte || InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Int || InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Int64 || InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Real)
810       Возвращает EPropertyAccessCompatibility::Promotable
813   Иначе
813     Если (InPinTypeA.PinCategory == UEdGraphSchema_K2::PC_Byte)
815       Если (InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Int || InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Int64 || InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Real)
817         Возвращает EPropertyAccessCompatibility::Promotable
820     Иначе
820       Если (InPinTypeA.PinCategory == UEdGraphSchema_K2::PC_Int)
822         Если (InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Int64 || InPinTypeB.PinCategory == UEdGraphSchema_K2::PC_Real)
824           Возвращает EPropertyAccessCompatibility::Promotable
829 Возвращает EPropertyAccessCompatibility::Incompatible
```

<a id="sym-720506"></a>

## PropertyAccess::MakeStringPath

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 832 · function

```
void PropertyAccess::MakeStringPath(const TArray<FBindingChainElement> & InBindingChain,TArray<FString> & OutStringPath)
```

AST · строки 832–857

```
834 Вызывает Algo::Transform(InBindingChain, OutStringPath, [](const FBindingChainElement& InElement) { if(FProperty* Property = InElement.Field.Get<FProperty>()) { if(InElement.ArrayIndex == INDEX_NONE) { return Property->GetName(); } else { return FString::Printf(TEXT("%s[%d]"), *Property->GetName(), InElement.ArrayIndex); } } else if(UFunction* Function = InElement.Field.Get<UFunction>()) { return Function->GetName(); } else { check(false); return FString(); } })
```

<a id="sym-720507"></a>

## PropertyAccess::MakeStringPath::__anonf65411b50102

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 835 · function

```
PropertyAccess::MakeStringPath::__anonf65411b50102(const FBindingChainElement& InElement)
```

Лямбда AST · строки 835–856

```
834 Захват лямбды — []
836 Если (FProperty* Property = InElement.Field.Get<FProperty>())
838   Если (InElement.ArrayIndex == INDEX_NONE)
840     Возвращает Property->GetName()
842   Иначе
844     Возвращает FString::Printf(TEXT("%s[%d]"), *Property->GetName(), InElement.ArrayIndex)
847 Иначе
847   Если (UFunction* Function = InElement.Field.Get<UFunction>())
849     Возвращает Function->GetName()
851   Иначе
853     Вызывает check(false)
854     Возвращает FString()
```

<a id="sym-720508"></a>

## PropertyAccess::MakeTextPath

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 859 · function

```
FText PropertyAccess::MakeTextPath(const TArray<FString> & InPath,const UStruct * InStruct=nullptr)
```

AST · строки 859–945

```
861 Объявляет — TStringBuilder<128> StringBuilder;
863 Если (InPath.Num() > 0)
865   Объявляет — const int32 LastIndex = InPath.Num() - 1;
866   Объявляет — bool bResolved = InStruct != nullptr;
868   Если (InStruct)
870     Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
871     Объявляет — auto PropertyFunction = [&StringBuilder](FProperty* InProperty, int32 InArrayIndex, bool bLast) { if(InProperty->IsNative()) { if(const FString* ScriptNamePtr = InProperty->FindMetaData("ScriptName")) { StringBuilder.Append(*ScriptNamePtr); } else { StringBuilder.Append(InProperty->GetName()); } } else { StringBuilder.Append(InProperty->GetDisplayNameText().ToString()); } if(InArrayIndex != INDEX_NONE) { StringBuilder.Appendf(TEXT("[%d]"), InArrayIndex); } if(!bLast) { StringBuilder.Append(TEXT(".")); } };
900     Записывает в ResolveArgs.PropertyFunction значение [&PropertyFunction, LastIndex](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { PropertyFunction(InProperty, InStaticArrayIndex, InSegmentIndex == LastIndex); }
904     Записывает в ResolveArgs.ArrayFunction значение [&PropertyFunction, LastIndex](int32 InSegmentIndex, FArrayProperty* InProperty, int32 InArrayIndex) { PropertyFunction(InProperty, InArrayIndex, InSegmentIndex == LastIndex); }
908     Записывает в ResolveArgs.FunctionFunction значение [&StringBuilder, LastIndex](int32 InSegmentIndex, UFunction* InFunction, FProperty* /*ReturnProperty*/) { if(const FString* ScriptNamePtr = InFunction->FindMetaData("ScriptName")) { StringBuilder.Append(*ScriptNamePtr); } else { StringBuilder.Append(InFunction->GetName()); } if(InSegmentIndex != LastIndex) { StringBuilder.Append(TEXT(".")); } }
925     Если (FPropertyAccessEditorSystem::ResolvePropertyAccess(InStruct, InPath, ResolveArgs).Result == EPropertyAccessResolveResult::Failed)
927       Записывает в bResolved значение false
932   Если (!bResolved)
934     Вызывает StringBuilder.Append(InPath[0])
936     Цикл — for(int32 SegmentIndex = 1; SegmentIndex < InPath.Num(); ++SegmentIndex)
938       Вызывает StringBuilder.Append(TEXT("."))
939       Вызывает StringBuilder.Append(InPath[SegmentIndex])
944 Возвращает FText::FromString(StringBuilder.ToString())
```

<a id="sym-720509"></a>

## PropertyAccess::MakeTextPath::__anonf65411b50202

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 872 · function

```
PropertyAccess::MakeTextPath::__anonf65411b50202(FProperty* InProperty, int32 InArrayIndex, bool bLast)
```

Лямбда AST · строки 872–898

```
871 Захват лямбды — [&StringBuilder]
873 Если (InProperty->IsNative())
875   Если (const FString* ScriptNamePtr = InProperty->FindMetaData("ScriptName"))
877     Вызывает StringBuilder.Append(*ScriptNamePtr)
879   Иначе
881     Вызывает StringBuilder.Append(InProperty->GetName())
884 Иначе
886   Вызывает StringBuilder.Append(InProperty->GetDisplayNameText().ToString())
889 Если (InArrayIndex != INDEX_NONE)
891   Вызывает StringBuilder.Appendf(TEXT("[%d]"), InArrayIndex)
894 Если (!bLast)
896   Вызывает StringBuilder.Append(TEXT("."))
```

<a id="sym-720510"></a>

## PropertyAccess::MakeTextPath::__anonf65411b50302

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 901 · function

```
PropertyAccess::MakeTextPath::__anonf65411b50302(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 901–903

```
900 Захват лямбды — [&PropertyFunction, LastIndex]
902 Вызывает PropertyFunction(InProperty, InStaticArrayIndex, InSegmentIndex == LastIndex)
```

<a id="sym-720511"></a>

## PropertyAccess::MakeTextPath::__anonf65411b50402

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 905 · function

```
PropertyAccess::MakeTextPath::__anonf65411b50402(int32 InSegmentIndex, FArrayProperty* InProperty, int32 InArrayIndex)
```

Лямбда AST · строки 905–907

```
904 Захват лямбды — [&PropertyFunction, LastIndex]
906 Вызывает PropertyFunction(InProperty, InArrayIndex, InSegmentIndex == LastIndex)
```

<a id="sym-720512"></a>

## PropertyAccess::MakeTextPath::__anonf65411b50502

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 909 · function

```
PropertyAccess::MakeTextPath::__anonf65411b50502(int32 InSegmentIndex, UFunction* InFunction, FProperty* )
```

Лямбда AST · строки 909–923

```
908 Захват лямбды — [&StringBuilder, LastIndex]
910 Если (const FString* ScriptNamePtr = InFunction->FindMetaData("ScriptName"))
912   Вызывает StringBuilder.Append(*ScriptNamePtr)
914 Иначе
916   Вызывает StringBuilder.Append(InFunction->GetName())
919 Если (InSegmentIndex != LastIndex)
921   Вызывает StringBuilder.Append(TEXT("."))
```

<a id="sym-720513"></a>

## FPropertyAccessLibraryCompiler::FPropertyAccessLibraryCompiler

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 948 · function

```
FPropertyAccessLibraryCompiler::FPropertyAccessLibraryCompiler(FPropertyAccessLibrary * InLibrary,const UClass * InClass,const FOnPropertyAccessDetermineBatchId & InOnDetermineBatchId)
```

AST · строки 948–953

```
949 Инициализирует — : Library(InLibrary) , Class(InClass) , OnDetermineBatchId(InOnDetermineBatchId)
952 Пустое тело функции.
```

<a id="sym-720514"></a>

## FPropertyAccessLibraryCompiler::BeginCompilation

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 955 · function

```
void FPropertyAccessLibraryCompiler::BeginCompilation()
```

AST · строки 955–961

```
957 Если (Class && Library)
959   Записывает в *Library значение FPropertyAccessLibrary()
```

<a id="sym-720515"></a>

## FPropertyAccessLibraryCompiler::AddCopy

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 963 · function

```
FPropertyAccessHandle FPropertyAccessLibraryCompiler::AddCopy(TArrayView<FString> InSourcePath,TArrayView<FString> InDestPath,const FName & InContextId,UObject * InAssociatedObject)
```

AST · строки 963–974

```
965 Объявляет — FQueuedCopy QueuedCopy;
966 Записывает в QueuedCopy.SourcePath значение InSourcePath
967 Записывает в QueuedCopy.DestPath значение InDestPath
968 Записывает в QueuedCopy.ContextId значение InContextId
969 Записывает в QueuedCopy.AssociatedObject значение InAssociatedObject
971 Вызывает QueuedCopies.Add(MoveTemp(QueuedCopy))
973 Возвращает FPropertyAccessHandle(QueuedCopies.Num() - 1, EPropertyAccessHandleType::Copy)
```

<a id="sym-720516"></a>

## FPropertyAccessLibraryCompiler::AddAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 976 · function

```
FPropertyAccessHandle FPropertyAccessLibraryCompiler::AddAccess(TArrayView<FString> InPath,UObject * InAssociatedObject)
```

AST · строки 976–985

```
978 Объявляет — FQueuedAccess QueuedAccess;
979 Записывает в QueuedAccess.Path значение InPath
980 Записывает в QueuedAccess.AssociatedObject значение InAssociatedObject
982 Вызывает QueuedAccesses.Add(MoveTemp(QueuedAccess))
984 Возвращает FPropertyAccessHandle(QueuedAccesses.Num() - 1, EPropertyAccessHandleType::Access)
```

<a id="sym-720517"></a>

## FPropertyAccessLibraryCompiler::FinishCompilation

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 987 · function

```
bool FPropertyAccessLibraryCompiler::FinishCompilation()
```

AST · строки 987–1014

```
989 Если (Class && Library)
991   Объявляет — bool bResult = true;
992   Цикл — for(int32 CopyIndex = 0; CopyIndex < QueuedCopies.Num(); ++CopyIndex)
994     Объявляет — FQueuedCopy& Copy = QueuedCopies[CopyIndex];
995     Обновляет bResult операцией &= с ::FPropertyAccessEditorSystem::CompileCopy(Class, OnDetermineBatchId, *Library, Copy)
996     Вызывает CopyMap.Add(FPropertyAccessHandle(CopyIndex, EPropertyAccessHandleType::Copy), FCompiledPropertyAccessHandle(Copy.BatchIndex, Copy.BatchId, EPropertyAccessHandleType::Copy))
999   Цикл — for (int32 AccessIndex = 0; AccessIndex < QueuedAccesses.Num(); ++AccessIndex)
1001     Объявляет — FQueuedAccess& Access = QueuedAccesses[AccessIndex];
1002     Обновляет bResult операцией &= с ::FPropertyAccessEditorSystem::CompileAccess(Class, *Library, Access)
1003     Вызывает AccessMap.Add(FPropertyAccessHandle(AccessIndex, EPropertyAccessHandleType::Access), FCompiledPropertyAccessHandle(Access.AccessIndex, INDEX_NONE, EPropertyAccessHandleType::Access))
1008   Вызывает PropertyAccess::PatchPropertyOffsets(*Library)
1010   Возвращает bResult
1013 Возвращает false
```

<a id="sym-720518"></a>

## FPropertyAccessLibraryCompiler::IterateErrors

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 1016 · function

```
void FPropertyAccessLibraryCompiler::IterateErrors(TFunctionRef<void (const FText &,UObject *)> InFunction) const
```

AST · строки 1016–1033

```
1018 Если (Class && Library)
1020   Перебор — for(const FQueuedCopy& Copy : QueuedCopies)
1022     Если (Copy.SourceResult == EPropertyAccessResolveResult::Failed)
1024       Вызывает InFunction(Copy.SourceErrorText, Copy.AssociatedObject)
1027     Если (Copy.DestResult == EPropertyAccessResolveResult::Failed)
1029       Вызывает InFunction(Copy.DestErrorText, Copy.AssociatedObject)
```

<a id="sym-720519"></a>

## FPropertyAccessLibraryCompiler::GetCompiledHandle

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 1035 · function

```
FCompiledPropertyAccessHandle FPropertyAccessLibraryCompiler::GetCompiledHandle(FPropertyAccessHandle InHandle) const
```

AST · строки 1035–1053

```
1037 Если (InHandle.GetType() == EPropertyAccessHandleType::Copy)
1039   Если (const FCompiledPropertyAccessHandle* FoundHandle = CopyMap.Find(InHandle))
1041     Возвращает *FoundHandle
1044 Иначе
1044   Если (InHandle.GetType() == EPropertyAccessHandleType::Access)
1046     Если (const FCompiledPropertyAccessHandle* FoundHandle = AccessMap.Find(InHandle))
1048       Возвращает *FoundHandle
1052 Возвращает FCompiledPropertyAccessHandle()
```

<a id="sym-720520"></a>

## FPropertyAccessLibraryCompiler::GetCompiledHandleAccessType

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.cpp, строка 1055 · function

```
EPropertyAccessCopyType FPropertyAccessLibraryCompiler::GetCompiledHandleAccessType(FPropertyAccessHandle InHandle) const
```

AST · строки 1055–1066

```
1057 Если (InHandle.GetType() == EPropertyAccessHandleType::Access)
1059   Если (const FCompiledPropertyAccessHandle* FoundHandle = AccessMap.Find(InHandle))
1061     Возвращает QueuedAccesses[InHandle.GetId()].AccessType
1065 Возвращает EPropertyAccessCopyType::None
```

<a id="sym-720521"></a>

## PropertyAccess::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 14 · prototype

```
FPropertyAccessResolveResult PropertyAccess::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,FProperty * & OutProperty,int32 & OutArrayIndex)
```

[Разбор связанной реализации](symbols-0721.md#sym-720502)

Комментарий исходника

```
Resolve a property path to a structure, returning the leaf property and array index if any. @return true if resolution succeeded
```

<a id="sym-720522"></a>

## PropertyAccess::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 20 · prototype

```
FPropertyAccessResolveResult PropertyAccess::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,const IPropertyAccessEditor::FResolvePropertyAccessArgs & InArgs)
```

[Разбор связанной реализации](symbols-0721.md#sym-720503)

Комментарий исходника

```
Resolve a property path to a structure, calling back for each segment in path segment order if resolution succeed
@return true if resolution succeeded
```

<a id="sym-720523"></a>

## PropertyAccess::GetPropertyCompatibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 23 · prototype

```
EPropertyAccessCompatibility PropertyAccess::GetPropertyCompatibility(const FProperty * InPropertyA,const FProperty * InPropertyB)
```

[Разбор связанной реализации](symbols-0721.md#sym-720504)

Комментарий исходника

```
Get the compatibility of the two supplied properties. Ordering matters for promotion (A->B).
```

<a id="sym-720524"></a>

## PropertyAccess::GetPinTypeCompatibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 26 · prototype

```
EPropertyAccessCompatibility PropertyAccess::GetPinTypeCompatibility(const FEdGraphPinType & InPinTypeA,const FEdGraphPinType & InPinTypeB)
```

[Разбор связанной реализации](symbols-0721.md#sym-720505)

Комментарий исходника

```
Get the compatibility of the two supplied pins. Ordering matters for promotion (A->B).
```

<a id="sym-720525"></a>

## PropertyAccess::MakeStringPath

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 29 · prototype

```
void PropertyAccess::MakeStringPath(const TArray<FBindingChainElement> & InBindingChain,TArray<FString> & OutStringPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720506)

Комментарий исходника

```
Makes a string path from a binding chain
```

<a id="sym-720526"></a>

## PropertyAccess::MakeTextPath

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 32 · prototype

```
FText PropertyAccess::MakeTextPath(const TArray<FString> & InPath,const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0721.md#sym-720508)

Комментарий исходника

```
Makes a text path from an array of path segments
```

<a id="sym-720527"></a>

## FPropertyAccessLibraryCompiler::FPropertyAccessLibraryCompiler

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 39 · prototype

```
FPropertyAccessLibraryCompiler::FPropertyAccessLibraryCompiler(FPropertyAccessLibrary * InLibrary,const UClass * InClass,const FOnPropertyAccessDetermineBatchId & InOnDetermineBatchId)
```

[Разбор связанной реализации](symbols-0721.md#sym-720513)

<a id="sym-720528"></a>

## FPropertyAccessLibraryCompiler::BeginCompilation

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 42 · prototype

```
void FPropertyAccessLibraryCompiler::BeginCompilation()
```

[Разбор связанной реализации](symbols-0721.md#sym-720514)

Комментарий исходника

```
IPropertyAccessLibraryCompiler interface
```

<a id="sym-720529"></a>

## FPropertyAccessLibraryCompiler::AddCopy

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 43 · prototype

```
FPropertyAccessHandle FPropertyAccessLibraryCompiler::AddCopy(TArrayView<FString> InSourcePath,TArrayView<FString> InDestPath,const FName & InContextId,UObject * InAssociatedObject=nullptr)
```

[Разбор связанной реализации](symbols-0721.md#sym-720515)

<a id="sym-720530"></a>

## FPropertyAccessLibraryCompiler::AddAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 44 · prototype

```
FPropertyAccessHandle FPropertyAccessLibraryCompiler::AddAccess(TArrayView<FString> InPath,UObject * InAssociatedObject=nullptr)
```

[Разбор связанной реализации](symbols-0721.md#sym-720516)

<a id="sym-720531"></a>

## FPropertyAccessLibraryCompiler::FinishCompilation

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 45 · prototype

```
bool FPropertyAccessLibraryCompiler::FinishCompilation()
```

[Разбор связанной реализации](symbols-0721.md#sym-720517)

<a id="sym-720532"></a>

## FPropertyAccessLibraryCompiler::IterateErrors

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 46 · prototype

```
void FPropertyAccessLibraryCompiler::IterateErrors(TFunctionRef<void (const FText &,UObject *)> InFunction) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720518)

<a id="sym-720533"></a>

## FPropertyAccessLibraryCompiler::GetCompiledHandle

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 47 · prototype

```
FCompiledPropertyAccessHandle FPropertyAccessLibraryCompiler::GetCompiledHandle(FPropertyAccessHandle InHandle) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720519)

<a id="sym-720534"></a>

## FPropertyAccessLibraryCompiler::GetCompiledHandleAccessType

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditor.h, строка 48 · prototype

```
EPropertyAccessCopyType FPropertyAccessLibraryCompiler::GetCompiledHandleAccessType(FPropertyAccessHandle InHandle) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720520)

<a id="sym-720535"></a>

## FPropertyAccessEditorModule::StartupModule

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 12 · function

```
void FPropertyAccessEditorModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает IModularFeatures::Get().RegisterModularFeature("PropertyAccessEditor", this)
```

<a id="sym-720536"></a>

## FPropertyAccessEditorModule::ShutdownModule

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 17 · function

```
void FPropertyAccessEditorModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает IModularFeatures::Get().UnregisterModularFeature("PropertyAccessEditor", this)
```

<a id="sym-720537"></a>

## FPropertyAccessEditorModule::MakePropertyBindingWidget

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 23 · function

```
TSharedRef<SWidget> FPropertyAccessEditorModule::MakePropertyBindingWidget(UBlueprint * InBlueprint,const FPropertyBindingWidgetArgs & InArgs) const
```

AST · строки 23–28

```
25 Объявляет — TArray<FBindingContextStruct> BindingContextStructs;
26 Возвращает SNew(SPropertyBinding, InBlueprint, BindingContextStructs) .Args(InArgs)
```

<a id="sym-720538"></a>

## FPropertyAccessEditorModule::FillPropertyMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 31 · function

```
void FPropertyAccessEditorModule::FillPropertyMenu(FMenuBuilder & MenuBuilder,const FPropertyBindingWidgetArgs & InArgs,FName InPropertyName,UStruct * InOwnerStruct,TArray<TSharedPtr<FBindingChainElement>> InBindingChain) const
```

Передаёт управление SPropertyBinding::FillPropertyMenu с аргументами MenuBuilder, InArgs, nullptr, InPropertyName, InOwnerStruct, InBindingChain. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает SPropertyBinding::FillPropertyMenu(MenuBuilder, InArgs, nullptr, InPropertyName, InOwnerStruct, InBindingChain)
```

<a id="sym-720539"></a>

## FPropertyAccessEditorModule::MakePropertyBindingWidget

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 36 · function

```
TSharedRef<SWidget> FPropertyAccessEditorModule::MakePropertyBindingWidget(const TArray<FBindingContextStruct> & InBindingContextStructs,const FPropertyBindingWidgetArgs & InArgs) const
```

AST · строки 36–40

```
38 Возвращает SNew(SPropertyBinding, nullptr, InBindingContextStructs) .Args(InArgs)
```

<a id="sym-720540"></a>

## FPropertyAccessEditorModule::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 42 · function

```
FPropertyAccessResolveResult FPropertyAccessEditorModule::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,FProperty * & OutProperty,int32 & OutArrayIndex) const
```

Возвращает результат PropertyAccess::ResolvePropertyAccess с аргументами InStruct, InPath, OutProperty, OutArrayIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает PropertyAccess::ResolvePropertyAccess(InStruct, InPath, OutProperty, OutArrayIndex)
```

<a id="sym-720541"></a>

## FPropertyAccessEditorModule::ResolvePropertyAccess

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 47 · function

```
FPropertyAccessResolveResult FPropertyAccessEditorModule::ResolvePropertyAccess(const UStruct * InStruct,TArrayView<const FString> InPath,const FResolvePropertyAccessArgs & InArgs) const
```

Возвращает результат PropertyAccess::ResolvePropertyAccess с аргументами InStruct, InPath, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает PropertyAccess::ResolvePropertyAccess(InStruct, InPath, InArgs)
```

<a id="sym-720542"></a>

## FPropertyAccessEditorModule::GetPropertyCompatibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 52 · function

```
EPropertyAccessCompatibility FPropertyAccessEditorModule::GetPropertyCompatibility(const FProperty * InPropertyA,const FProperty * InPropertyB) const
```

Возвращает результат PropertyAccess::GetPropertyCompatibility с аргументами InPropertyA, InPropertyB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает PropertyAccess::GetPropertyCompatibility(InPropertyA, InPropertyB)
```

<a id="sym-720543"></a>

## FPropertyAccessEditorModule::GetPinTypeCompatibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 57 · function

```
EPropertyAccessCompatibility FPropertyAccessEditorModule::GetPinTypeCompatibility(const FEdGraphPinType & InPinTypeA,const FEdGraphPinType & InPinTypeB) const
```

Возвращает результат PropertyAccess::GetPinTypeCompatibility с аргументами InPinTypeA, InPinTypeB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает PropertyAccess::GetPinTypeCompatibility(InPinTypeA, InPinTypeB)
```

<a id="sym-720544"></a>

## FPropertyAccessEditorModule::MakeStringPath

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 62 · function

```
void FPropertyAccessEditorModule::MakeStringPath(const TArray<FBindingChainElement> & InBindingChain,TArray<FString> & OutStringPath) const
```

Передаёт управление PropertyAccess::MakeStringPath с аргументами InBindingChain, OutStringPath. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает PropertyAccess::MakeStringPath(InBindingChain, OutStringPath)
```

<a id="sym-720545"></a>

## FPropertyAccessEditorModule::MakePropertyAccessCompiler

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 67 · function

```
TUniquePtr<IPropertyAccessLibraryCompiler> FPropertyAccessEditorModule::MakePropertyAccessCompiler(const FPropertyAccessLibraryCompilerArgs & InArgs) const
```

AST · строки 67–70

```
69 Возвращает MakeUnique<FPropertyAccessLibraryCompiler>(&InArgs.Library, InArgs.ClassContext, InArgs.OnDetermineBatchId)
```

<a id="sym-720546"></a>

## FPropertyAccessEditorModule::MakeTextPath

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/PropertyAccessEditorModule.cpp, строка 72 · function

```
FText FPropertyAccessEditorModule::MakeTextPath(const TArray<FString> & InPath,const UStruct * InStruct=nullptr) const
```

Возвращает результат PropertyAccess::MakeTextPath с аргументами InPath, InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает PropertyAccess::MakeTextPath(InPath, InStruct)
```

<a id="sym-720547"></a>

## SPropertyBinding::Construct

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 30 · function

```
void SPropertyBinding::Construct(const FArguments & InArgs,UBlueprint * InBlueprint,const TArray<FBindingContextStruct> & InBindingContextStructs)
```

AST · строки 30–142

```
32 Записывает в Blueprint значение InBlueprint
33 Записывает в BindingContextStructs значение InBindingContextStructs
35 Записывает в Args значение InArgs._Args
36 Записывает в PropertyName значение Args.Property != nullptr ? Args.Property->GetFName() : NAME_None
38 Цикл — for(int32 Index = 0; Index < BindingContextStructs.Num(); ++Index)
40   Объявляет — FBindingContextStruct& ContextStruct = BindingContextStructs[Index];
44   Объявляет — FBindingContextStructCategory* Section = BindingContextStructSections.FindByPredicate([&](const FBindingContextStructCategory& Section) { return Section.Name.IdenticalTo(ContextStruct.Section); });
45   Если (!Section)
47     Записывает в Section значение &BindingContextStructSections.AddDefaulted_GetRef()
48     Записывает в Section->Name значение ContextStruct.Section
52   Если (ContextStruct.Category.IsEmpty())
54     Вызывает Section->BindingContextStructIndices.Add(Index)
56   Иначе
59     Объявляет — TArray<FString> Categories;
60     Вызывает ContextStruct.Category.ParseIntoArray(Categories, TEXT("|"))
61     Вызывает BuildContextStructCategoryRecursive(Categories, Section->SubCategories, Index)
65 Объявляет — const bool bDisplayLinkIcon = Args.bUseLinkIconStyle && Args.bCanDisplayLinkIcon;
66 Объявляет — TSharedRef<SWidget> LinkIcon = bDisplayLinkIcon ? SNew(SBox) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &SPropertyBinding::GetLinkIcon) ] : SNullWidget::NullWidget;
77 Объявляет — const float TextLeftPadding = !bDisplayLinkIcon || Args.bLinkIconStyleCompactMode ? 0.0f : 4.0f;
79 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SComboButton) .ButtonStyle(Args.BindButtonStyle) .ToolTipText(this, &SPropertyBinding::GetCurrentBindingToolTipText) .OnGetMenuContent(this, &SPropertyBinding::OnGenerateDelegateMenu) .ContentPadding(1) .HasDownArrow(!Args.bUseLinkIconStyle) .ButtonContent() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LinkIcon ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &SPropertyBinding::GetCurrentBindingImage) .ColorAndOpacity(this, &SPropertyBinding::GetCurrentBindingColor) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(TextLeftPadding, 0, 0, 0) [ SNew(STextBlock) .Text(this, &SPropertyBinding::GetCurrentBindingText) .ColorAndOpacity(this, &SPropertyBinding::GetCurrentBindingTextColor) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Visibility(this, &SPropertyBinding::GetGotoBindingVisibility) .OnClicked(this, &SPropertyBinding::HandleGotoBindingClicked) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("GotoFunction", "Goto Function")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] ]
```

<a id="sym-720548"></a>

## SPropertyBinding::Construct::__anon839247ea0102

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 44 · function

```
SPropertyBinding::Construct::__anon839247ea0102(const FBindingContextStructCategory& Section)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [&]
44 Возвращает Section.Name.IdenticalTo(ContextStruct.Section)
```

<a id="sym-720549"></a>

## SPropertyBinding::IsClassDenied

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 144 · function

```
bool SPropertyBinding::IsClassDenied(const FPropertyBindingWidgetArgs & Args,UClass * InClass)
```

AST · строки 144–152

```
146 Если (Args.OnCanBindToClass.IsBound() && Args.OnCanBindToClass.Execute(InClass))
148   Возвращает false
151 Возвращает true
```

<a id="sym-720550"></a>

## SPropertyBinding::IsFieldFromDeniedClass

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 154 · function

```
bool SPropertyBinding::IsFieldFromDeniedClass(const FPropertyBindingWidgetArgs & Args,FFieldVariant Field)
```

AST · строки 154–157

```
156 Возвращает IsClassDenied(Args, Field.GetOwnerClass())
```

<a id="sym-720551"></a>

## SPropertyBinding::ForEachBindableFunction

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 160 · function

```
void SPropertyBinding::ForEachBindableFunction(const FPropertyBindingWidgetArgs & Args,UClass * FromClass,Predicate Pred)
```

AST · строки 160–249

```
162 Если (Args.OnCanBindFunction.IsBound())
164   Объявляет — auto CheckBindableClass = [&Args, &Pred](UClass* InBindableClass) { // Early exit if this class is excluded by permissions if ( !FBlueprintActionDatabase::IsClassAllowed(InBindableClass, FBlueprintActionDatabase::EPermissionsContext::Property) ) { return; } // Walk up class hierarchy for native functions and properties for ( TFieldIterator<UFunction> FuncIt(InBindableClass, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FuncIt; ++FuncIt ) { UFunction* Function = *FuncIt; // Stop processing functions after reaching a base class that it doesn't make sense to go beyond.
				if ( IsFieldFromDeniedClass(Args, Function) )
				{
					break;
				}

				// Only allow binding pure functions if we're limited to pure function bindings. if ( Args.bGeneratePureBindings && !Function->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure) ) { continue; } // Only bind to functions that are callable from blueprints if ( !UEdGraphSchema_K2::CanUserKismetCallFunction(Function) ) { continue; } // Only bind to functions that are allowed by permissions if ( !FBlueprintActionDatabase::IsFunctionAllowed(Function, FBlueprintActionDatabase::EPermissionsContext::Property) ) { continue; } bool bValidObjectFunction = false; if(Args.bAllowUObjectFunctions) { FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(Function->GetReturnProperty()); if(ObjectPropertyBase != nullptr && Function->NumParms == 1) { bValidObjectFunction = true; } } bool bValidStructFunction = false; if(Args.bAllowStructFunctions) { FStructProperty* StructProperty = CastField<FStructProperty>(Function->GetReturnProperty()); if(StructProperty != nullptr && Function->NumParms == 1) { bValidStructFunction = true; } } bool bValidThreadSafety = true; if (Args.bAllowOnlyThreadSafeFunctions) { bValidThreadSafety = FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(Function); } if(bValidThreadSafety && (bValidObjectFunction || bValidStructFunction || Args.OnCanBindFunction.Execute(Function))) { Pred(FFunctionInfo(Function)); } } };
234   Вызывает CheckBindableClass(FromClass)
236   Если (Args.bAllowFunctionLibraryBindings)
239     Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
241       Объявляет — UClass* TestClass = *ClassIt;
242       Если (TestClass->IsChildOf(UBlueprintFunctionLibrary::StaticClass()) && (!TestClass->HasAnyClassFlags(CLASS_Abstract)))
244         Вызывает CheckBindableClass(TestClass)
```

<a id="sym-720552"></a>

## SPropertyBinding::ForEachBindableFunction::__anon839247ea0202

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 165 · function

```
SPropertyBinding::ForEachBindableFunction::__anon839247ea0202(UClass* InBindableClass)
```

Лямбда AST · строки 165–232

```
164 Захват лямбды — [&Args, &Pred]
167 Если ( !FBlueprintActionDatabase::IsClassAllowed(InBindableClass, FBlueprintActionDatabase::EPermissionsContext::Property) )
169   Завершает вызов без значения
173 Цикл — for ( TFieldIterator<UFunction> FuncIt(InBindableClass, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FuncIt; ++FuncIt )
175   Объявляет — UFunction* Function = *FuncIt;
178   Если ( IsFieldFromDeniedClass(Args, Function) )
180     Выходит из ближайшего цикла или switch — break;
184   Если ( Args.bGeneratePureBindings && !Function->HasAnyFunctionFlags(FUNC_Const | FUNC_BlueprintPure) )
186     Переходит к следующей итерации — continue;
190   Если ( !UEdGraphSchema_K2::CanUserKismetCallFunction(Function) )
192     Переходит к следующей итерации — continue;
196   Если ( !FBlueprintActionDatabase::IsFunctionAllowed(Function, FBlueprintActionDatabase::EPermissionsContext::Property) )
198     Переходит к следующей итерации — continue;
201   Объявляет — bool bValidObjectFunction = false;
202   Если (Args.bAllowUObjectFunctions)
204     Объявляет — FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(Function->GetReturnProperty());
205     Если (ObjectPropertyBase != nullptr && Function->NumParms == 1)
207       Записывает в bValidObjectFunction значение true
211   Объявляет — bool bValidStructFunction = false;
212   Если (Args.bAllowStructFunctions)
214     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Function->GetReturnProperty());
215     Если (StructProperty != nullptr && Function->NumParms == 1)
217       Записывает в bValidStructFunction значение true
221   Объявляет — bool bValidThreadSafety = true;
222   Если (Args.bAllowOnlyThreadSafeFunctions)
224     Записывает в bValidThreadSafety значение FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(Function)
227   Если (bValidThreadSafety && (bValidObjectFunction || bValidStructFunction || Args.OnCanBindFunction.Execute(Function)))
229     Вызывает Pred(FFunctionInfo(Function))
```

<a id="sym-720553"></a>

## SPropertyBinding::AddCategoryToMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 251 · function

```
void SPropertyBinding::AddCategoryToMenu(FMenuBuilder & MenuBuilder,const FBindingContextStructCategory & Category)
```

AST · строки 251–272

```
253 Если (HasCategorySomethingToDisplayRecursive(Category))
255   Объявляет — TSharedRef<SWidget> SubMenu = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(Category.Name) ];
270   Вызывает MenuBuilder.AddSubMenu(SubMenu, FNewMenuDelegate::CreateSP(this, &SPropertyBinding::FillCategoryMenu, &Category))
```

<a id="sym-720554"></a>

## SPropertyBinding::BuildContextStructCategoryRecursive

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 274 · function

```
void SPropertyBinding::BuildContextStructCategoryRecursive(TConstArrayView<FString> CategoryNames,TArray<FBindingContextStructCategory> & ParentSubCategories,int32 ContextStructIndex)
```

AST · строки 274–297

```
276 Если (CategoryNames.IsEmpty())
278   Завершает вызов без значения
281 Объявляет — FString CategoryName = CategoryNames[0];
282 Объявляет — FBindingContextStructCategory* CategoryPtr = ParentSubCategories.FindByPredicate([&](const FBindingContextStructCategory& Category) { return Category.Name.ToString() == CategoryName; });
283 Если (!CategoryPtr)
285   Записывает в CategoryPtr значение &ParentSubCategories.AddDefaulted_GetRef()
286   Записывает в CategoryPtr->Name значение FText::FromString(CategoryName)
289 Если (CategoryNames.Num() == 1)
291   Вызывает CategoryPtr->BindingContextStructIndices.Add(ContextStructIndex)
293 Иначе
295   Вызывает BuildContextStructCategoryRecursive(CategoryNames.RightChop(1), CategoryPtr->SubCategories, ContextStructIndex)
```

<a id="sym-720555"></a>

## SPropertyBinding::BuildContextStructCategoryRecursive::__anon839247ea0302

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 282 · function

```
SPropertyBinding::BuildContextStructCategoryRecursive::__anon839247ea0302(const FBindingContextStructCategory& Category)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [&]
282 Возвращает Category.Name.ToString() == CategoryName
```

<a id="sym-720556"></a>

## SPropertyBinding::HasCategorySomethingToDisplayRecursive

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 299 · function

```
bool SPropertyBinding::HasCategorySomethingToDisplayRecursive(const FBindingContextStructCategory & Category) const
```

AST с фрагментами · строки 299–332

```
301 Перебор — for(const FBindingContextStructCategory& SubCategory : Category.SubCategories)
303   Если (HasCategorySomethingToDisplayRecursive(SubCategory))
305     Возвращает true
309 Перебор — for(const int32 ContextStructIndex : Category.BindingContextStructIndices)
311   Объявляет — const FBindingContextStruct& ContextStruct = BindingContextStructs[ContextStructIndex];
312   Объявляет — UStruct* Struct = const_cast<UStruct*>(ContextStruct.Struct);
314   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bDeprecatedCanBindToContextStruct = Args.OnCanBindToContextStruct.IsBound() && Args.OnCanBindToContextStruct.Execute(Struct);
316   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (bDeprecatedCanBindToContextStruct || (Args.OnCanBindToContextStructWithIndex.IsBound() && Args.OnCanBindToContextStructWithIndex.Execute(Struct, ContextStructIndex)))
320   Возвращает true
323   Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingChain;
324   Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, ContextStructIndex))
325   Если (HasBindableProperties(Args, Blueprint, Struct, BindingChain))
327     Возвращает true
331 Возвращает false
```

<a id="sym-720557"></a>

## SPropertyBinding::MakeContextStructWidget

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 334 · function

```
TSharedRef<SWidget> SPropertyBinding::MakeContextStructWidget(const FBindingContextStruct & ContextStruct) const
```

AST · строки 334–387

```
336 Объявляет — const FText DisplayText = ContextStruct.DisplayText.IsEmpty() ? ContextStruct.Struct->GetDisplayNameText() : ContextStruct.DisplayText;
337 Объявляет — const FText ToolTipText = ContextStruct.TooltipText.IsEmpty() ? DisplayText : ContextStruct.TooltipText;
339 Объявляет — const FSlateBrush* Icon = ContextStruct.Icon;
340 Объявляет — FLinearColor IconColor = FLinearColor::White;
341 Если (Icon == nullptr)
343   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
345   Объявляет — FEdGraphPinType PinType;
347   Если (UClass* Class = Cast<UClass>(ContextStruct.Struct))
349     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
350     Записывает в PinType.PinSubCategory значение NAME_None
351     Записывает в PinType.PinSubCategoryObject значение Class
353   Иначе
353     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(ContextStruct.Struct))
355       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
356       Записывает в PinType.PinSubCategory значение NAME_None
357       Записывает в PinType.PinSubCategoryObject значение ScriptStruct
359   Записывает в Icon значение FBlueprintEditorUtils::GetIconFromPin(PinType, true)
360   Записывает в IconColor значение Schema->GetPinTypeColor(PinType)
363 Если (ContextStruct.Color.IsSet())
365   Записывает в IconColor значение ContextStruct.Color.GetValue()
368 Возвращает SNew(SHorizontalBox) .ToolTipText(ToolTipText) + SHorizontalBox::Slot() .AutoWidth() [SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f))] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [SNew(SImage) .Image(Icon) .ColorAndOpacity(IconColor)] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [SNew(STextBlock) .Text(DisplayText)]
```

<a id="sym-720558"></a>

## SPropertyBinding::ForEachBindableProperty

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 390 · function

```
void SPropertyBinding::ForEachBindableProperty(const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,UStruct * InStruct,const TArray<TSharedPtr<FBindingChainElement>> & BindingChain,Predicate Pred)
```

AST с фрагментами · строки 390–437

```
392 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bIsOnCanBindPropertyBound = Args.OnCanBindProperty.IsBound() || Args.OnCanBindPropertyWithBindingChain.IsBound();
394 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-720559"></a>

## SPropertyBinding::HasBindableProperties

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 439 · function

```
bool SPropertyBinding::HasBindableProperties(const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,UStruct * InStruct,TArray<TSharedPtr<FBindingChainElement>> & BindingChain)
```

AST · строки 439–443

```
441 Объявляет — TSet<UStruct*> VisitedStructs;
442 Возвращает HasBindablePropertiesRecursive(Args, Blueprint, InStruct, VisitedStructs, BindingChain)
```

<a id="sym-720560"></a>

## SPropertyBinding::HasBindablePropertiesRecursive

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 445 · function

```
bool SPropertyBinding::HasBindablePropertiesRecursive(const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,UStruct * InStruct,TSet<UStruct * > & VisitedStructs,TArray<TSharedPtr<FBindingChainElement>> & BindingChain)
```

AST с фрагментами · строки 445–581

```
447 Если (VisitedStructs.Contains(InStruct))
451   Возвращает false
453 Вызывает VisitedStructs.Add(InStruct)
456 Если (BindingChain.Num() > Args.MaxDepth)
458   Возвращает false
461 Объявляет — int32 BindableCount = 0;
462 Вызывает ForEachBindableProperty(Args, Blueprint, InStruct, BindingChain, [&Args, Blueprint, &BindableCount, &VisitedStructs, &BindingChain] (FProperty* Property) { BindingChain.Emplace(MakeShared<FBindingChainElement>(Property)); ON_SCOPE_EXIT{ BindingChain.Pop(); }; FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property); if(CanBindProperty(Args, Property, BindingChain)) { BindableCount++; return; } if(Args.bAllowArrayElementBindings && ArrayProperty != nullptr) { BindingChain.Emplace(MakeShared<FBindingChainElement>(Property)); BindingChain.Last()->ArrayIndex = 0; ON_SCOPE_EXIT{ BindingChain.Pop(); }; if(CanBindProperty(Args, ArrayProperty->Inner, BindingChain)) { BindableCount++; return; } } FProperty* InnerProperty = Property; if(Args.bAllowArrayElementBindings && ArrayProperty != nullptr) { InnerProperty = ArrayProperty->Inner; } FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InnerProperty); FStructProperty* StructProperty = CastField<FStructProperty>(InnerProperty); UStruct* Struct = nullptr; UClass* Class = nullptr; if ( ObjectProperty ) { Struct = Class = ObjectProperty->PropertyClass; } else if ( StructProperty ) { Struct = StructProperty->Struct; } if (Struct) { if (UStruct* ResolvedStruct = ResolveIndirection(Args, BindingChain)) { Struct = ResolvedStruct; } // Recurse into a struct, except if it is the same type as the one we're binding. if (HasBindablePropertiesRecursive(Args, Blueprint, Struct, VisitedStructs, BindingChain)) { if (Class) { // Ignore any subobject properties that are not bindable. // Also ignore any class that is explicitly on the deny list. if (IsClassDenied(Args, Class) || (Args.OnCanBindToSubObjectClass.IsBound() && Args.OnCanBindToSubObjectClass.Execute(Class))) { return; } } if (Args.bAllowArrayElementBindings && ArrayProperty != nullptr) { BindableCount++; } else if (Args.bAllowStructMemberBindings) { BindableCount++; } } } })
541 Если (UClass* Class = Cast<UClass>(InStruct))
543   Вызывает ForEachBindableFunction(Args, Class, [&Args, &Blueprint, &BindableCount, &VisitedStructs, &BindingChain](const FFunctionInfo& Info) { BindingChain.Emplace(MakeShared<FBindingChainElement>(Info.Function)); ON_SCOPE_EXIT{ BindingChain.Pop(); }; FProperty* ReturnProperty = Info.Function->GetReturnProperty(); // We can get here if we accept non-leaf UObject functions, so if so we need to check the return value for compatibility if(!Args.bAllowUObjectFunctions || CanBindProperty(Args, ReturnProperty, BindingChain)) { BindableCount++; } // Only show bindable subobjects, structs and variables if we're generating pure bindings. if(Args.bGeneratePureBindings) { if(FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(ReturnProperty)) { if (HasBindablePropertiesRecursive(Args, Blueprint,ObjectPropertyBase->PropertyClass, VisitedStructs, BindingChain)) { if (Args.bAllowUObjectFunctions) { BindableCount++; } } } else if(FStructProperty* StructProperty = CastField<FStructProperty>(ReturnProperty)) { if (HasBindablePropertiesRecursive(Args, Blueprint, StructProperty->Struct, VisitedStructs, BindingChain)) { BindableCount++; } } } })
580 Возвращает BindableCount > 0
```

<a id="sym-720561"></a>

## SPropertyBinding::HasBindablePropertiesRecursive::__anon839247ea0402

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 463 · function

```
SPropertyBinding::HasBindablePropertiesRecursive::__anon839247ea0402(FProperty* Property)
```

Лямбда AST с фрагментами · строки 463–539

```
462 Захват лямбды — [&Args, Blueprint, &BindableCount, &VisitedStructs, &BindingChain]
464 Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(Property))
465 Операция — ON_SCOPE_EXIT{ BindingChain.Pop(); }
467 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
469 Если (CanBindProperty(Args, Property, BindingChain))
471   Операция — BindableCount++
472   Завершает вызов без значения
475 Если (Args.bAllowArrayElementBindings && ArrayProperty != nullptr)
477   Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(Property))
478   Записывает в BindingChain.Last()->ArrayIndex значение 0
479   Операция — ON_SCOPE_EXIT{ BindingChain.Pop(); }
481   Если (CanBindProperty(Args, ArrayProperty->Inner, BindingChain))
483     Операция — BindableCount++
484     Завершает вызов без значения
488 Объявляет — FProperty* InnerProperty = Property;
489 Если (Args.bAllowArrayElementBindings && ArrayProperty != nullptr)
491   Записывает в InnerProperty значение ArrayProperty->Inner
494 Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InnerProperty);
495 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(InnerProperty);
497 Объявляет — UStruct* Struct = nullptr;
498 Объявляет — UClass* Class = nullptr;
500 Если ( ObjectProperty )
502   Записывает в Struct значение Class = ObjectProperty->PropertyClass
504 Иначе
504   Если ( StructProperty )
506     Записывает в Struct значение StructProperty->Struct
509 Если (Struct)
511   Если (UStruct* ResolvedStruct = ResolveIndirection(Args, BindingChain))
513     Записывает в Struct значение ResolvedStruct
517   Если (HasBindablePropertiesRecursive(Args, Blueprint, Struct, VisitedStructs, BindingChain))
519     Если (Class)
523       Если (IsClassDenied(Args, Class) || (Args.OnCanBindToSubObjectClass.IsBound() && Args.OnCanBindToSubObjectClass.Execute(Class)))
525         Завершает вызов без значения
529     Если (Args.bAllowArrayElementBindings && ArrayProperty != nullptr)
531       Операция — BindableCount++
533     Иначе
533       Если (Args.bAllowStructMemberBindings)
535         Операция — BindableCount++
```

<a id="sym-720562"></a>

## SPropertyBinding::HasBindablePropertiesRecursive::__anon839247ea0502

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 544 · function

```
SPropertyBinding::HasBindablePropertiesRecursive::__anon839247ea0502(const FFunctionInfo& Info)
```

Лямбда AST с фрагментами · строки 544–577

```
543 Захват лямбды — [&Args, &Blueprint, &BindableCount, &VisitedStructs, &BindingChain]
545 Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(Info.Function))
546 Операция — ON_SCOPE_EXIT{ BindingChain.Pop(); }
548 Объявляет — FProperty* ReturnProperty = Info.Function->GetReturnProperty();
551 Если (!Args.bAllowUObjectFunctions || CanBindProperty(Args, ReturnProperty, BindingChain))
553   Операция — BindableCount++
557 Если (Args.bGeneratePureBindings)
559   Если (FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(ReturnProperty))
561     Если (HasBindablePropertiesRecursive(Args, Blueprint,ObjectPropertyBase->PropertyClass, VisitedStructs, BindingChain))
563       Если (Args.bAllowUObjectFunctions)
565         Операция — BindableCount++
569   Иначе
569     Если (FStructProperty* StructProperty = CastField<FStructProperty>(ReturnProperty))
571       Если (HasBindablePropertiesRecursive(Args, Blueprint, StructProperty->Struct, VisitedStructs, BindingChain))
573         Операция — BindableCount++
```

<a id="sym-720563"></a>

## SPropertyBinding::OnGenerateDelegateMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 583 · function

```
TSharedRef<SWidget> SPropertyBinding::OnGenerateDelegateMenu()
```

AST с фрагментами · строки 583–688

```
585 Объявляет — const bool bShouldExecuteCustomGenerateMenu = Args.OnGenerateMenu.IsBound() && (!Args.OnCanUseCustomGenerateMenu.IsBound() || Args.OnCanUseCustomGenerateMenu.Execute());
586 Если (bShouldExecuteCustomGenerateMenu)
588   Возвращает Args.OnGenerateMenu.Execute()
592 Объявляет — const bool bSearchableMenu = true;
597 Объявляет — const bool bRecursivelySearchableMenu = false;
599 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
600 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr, Args.MenuExtender, /*bCloseSelfOnly*/false, &FCoreStyle::Get(), bSearchableMenu, NAME_None, bRecursivelySearchableMenu);
602 Вызывает MenuBuilder.BeginSection("BindingActions", LOCTEXT("Bindings", "Bindings"))
604 Если ( CanRemoveBinding() )
606   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveBinding", "Remove Binding"), LOCTEXT("RemoveBindingToolTip", "Removes the current binding"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cross"), FUIAction(FExecuteAction::CreateSP(this, &SPropertyBinding::HandleRemoveBinding)) )
614 Если (Args.bAllowNewBindings && Args.BindableSignature != nullptr)
616   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateBinding", "Create Binding"), LOCTEXT("CreateBindingToolTip", "Creates a new function on the widget blueprint that will return the binding data for this property."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Plus"), FUIAction(FExecuteAction::CreateSP(this, &SPropertyBinding::HandleCreateAndAddBinding)) )
624 Вызывает MenuBuilder.EndSection()
629 Объявляет — UBlueprintGeneratedClass* SkeletonClass = Blueprint ? Cast<UBlueprintGeneratedClass>(Blueprint->SkeletonGeneratedClass) : nullptr;
631 Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingChain;
632 Вызывает FillPropertyMenu(MenuBuilder, SkeletonClass, BindingChain)
635 Если (BindingContextStructs.Num() > 0)
638   Перебор — for(const FBindingContextStructCategory& Section : BindingContextStructSections)
640     Вызывает MenuBuilder.BeginSection(FName(), Section.Name)
641     Перебор — for(const FBindingContextStructCategory& SubCategory : Section.SubCategories)
643       Вызывает AddCategoryToMenu(MenuBuilder, SubCategory)
646     Перебор — for (int32 Index : Section.BindingContextStructIndices)
648       Объявляет — FBindingContextStruct& ContextStruct = BindingContextStructs[Index];
651       Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingChain;
652       Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, Index))
654       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bDeprecatedCanBindToContextStruct = Args.OnCanBindToContextStruct.IsBound() && Args.OnCanBindToContextStruct.Execute(ContextStruct.Struct);
656       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (bDeprecatedCanBindToContextStruct || (Args.OnCanBindToContextStructWithIndex.IsBound() && Args.OnCanBindToContextStructWithIndex.Execute(ContextStruct.Struct, Index)))
661       Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &SPropertyBinding::HandleAddBinding, BindingChain)), MakeContextStructWidget(ContextStruct))
665       Если (HasBindableProperties(Args, Blueprint, ContextStruct.Struct, BindingChain))
668         Вызывает MenuBuilder.AddSubMenu( MakeContextStructWidget(ContextStruct), FNewMenuDelegate::CreateSP(this, &SPropertyBinding::FillPropertyMenu, ContextStruct.Struct, BindingChain))
673     Вызывает MenuBuilder.EndSection()
677 Объявляет — FDisplayMetrics DisplayMetrics;
678 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
680 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplayMetrics.PrimaryDisplayHeight * 0.5) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-720564"></a>

## SPropertyBinding::FillPropertyMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 690 · function

```
void SPropertyBinding::FillPropertyMenu(FMenuBuilder & MenuBuilder,UStruct * InOwnerStruct,TArray<TSharedPtr<FBindingChainElement>> InBindingChain)
```

Передаёт управление FillPropertyMenu с аргументами MenuBuilder, Args, Blueprint, PropertyName, InOwnerStruct, InBindingChain. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, InOwnerStruct, InBindingChain)
```

<a id="sym-720565"></a>

## SPropertyBinding::FillPropertyMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 695 · function

```
void SPropertyBinding::FillPropertyMenu(FMenuBuilder & MenuBuilder,const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,FName PropertyName,UStruct * InOwnerStruct,TArray<TSharedPtr<FBindingChainElement>> InBindingChain)
```

AST · строки 695–1073

```
697 Объявляет — auto MakeArrayElementPropertyWidget = [&Args, PropertyName](FProperty* InProperty, const TArray<TSharedPtr<FBindingChainElement>>& InNewBindingChain) { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); FEdGraphPinType PinType; Schema->ConvertPropertyToPinType(InProperty, PinType); TSharedPtr<FBindingChainElement> LeafElement = InNewBindingChain.Last(); return SNew(SHorizontalBox) .ToolTipText(InProperty->GetToolTipText()) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType, true)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(InProperty->GetFName())) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .Padding(2.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(24.0f) [ SNew(SNumericEntryBox<int32>) .ToolTipText(LOCTEXT("ArrayIndex", "Array Index")) .Value_Lambda([LeafElement](){ return LeafElement->ArrayIndex == INDEX_NONE ? TOptional<int32>() : TOptional<int32>(LeafElement->ArrayIndex); }) .OnValueCommitted_Lambda([Args, PropertyName, InProperty, InNewBindingChain](int32 ArrayIndex, ETextCommit::Type TextCommitType) { HandleSetBindingArrayIndex(Args, PropertyName, ArrayIndex, TextCommitType, InProperty, InNewBindingChain); }) ] ]; };
750 Объявляет — auto MakeArrayElementEntry = [&Args, PropertyName, &MenuBuilder, &MakeArrayElementPropertyWidget](FProperty* InProperty, const TArray<TSharedPtr<FBindingChainElement>>& InNewBindingChain) { MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([Args, PropertyName, InNewBindingChain]() { HandleAddBinding(Args, PropertyName, InNewBindingChain); })), SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ MakeArrayElementPropertyWidget(InProperty, InNewBindingChain) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(15.0f, 0.0f)) ]); };
771 Объявляет — auto MakePropertyWidget = [](FProperty* InProperty) { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); FEdGraphPinType PinType; Schema->ConvertPropertyToPinType(InProperty, PinType); FText PropertyDisplayName; if(InProperty->IsNative()) { if(const FString* ScriptNamePtr = InProperty->FindMetaData("ScriptName")) { PropertyDisplayName = FText::FromString(*ScriptNamePtr); } else { PropertyDisplayName = FText::FromString(InProperty->GetName()); } } else { PropertyDisplayName = FText::FromString(InProperty->GetDisplayNameText().ToString()); } return SNew(SHorizontalBox) .ToolTipText(InProperty->GetToolTipText()) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType, true)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(PropertyDisplayName) ]; };
822 Объявляет — auto MakePropertyEntry = [&Args, PropertyName, &MenuBuilder, &MakePropertyWidget](FProperty* InProperty, const TArray<TSharedPtr<FBindingChainElement>>& InNewBindingChain) { MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda( [Args, PropertyName, InNewBindingChain]() { HandleAddBinding(Args, PropertyName, InNewBindingChain); })), MakePropertyWidget(InProperty)); };
833 Объявляет — auto MakeFunctionWidget = [](const FFunctionInfo& Info) { static FName FunctionIcon(TEXT("GraphEditor.Function_16x")); const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); FEdGraphPinType PinType; if(FProperty* ReturnProperty = Info.Function->GetReturnProperty()) { Schema->ConvertPropertyToPinType(ReturnProperty, PinType); } return SNew(SHorizontalBox) .ToolTipText(FText::FromString(Info.Tooltip)) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(FunctionIcon)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(Info.DisplayName) ]; };
875 Если (Args.bAllowFunctionBindings)
877   Если ( UClass* OwnerClass = Cast<UClass>(InOwnerStruct) )
879     Объявляет — static FName FunctionIcon(TEXT("GraphEditor.Function_16x"));
881     Вызывает MenuBuilder.BeginSection("Functions", LOCTEXT("Functions", "Functions"))
883     Вызывает ForEachBindableFunction(Args, OwnerClass, [&Args, Blueprint, PropertyName, &InBindingChain, &MenuBuilder, &MakeFunctionWidget] (const FFunctionInfo& Info) { TArray<TSharedPtr<FBindingChainElement>> NewBindingChain(InBindingChain); NewBindingChain.Emplace(MakeShared<FBindingChainElement>(Info.Function)); FProperty* ReturnProperty = Info.Function->GetReturnProperty(); // We can get here if we accept non-leaf UObject functions, so if so we need to check the return value for compatibility if(!Args.bAllowUObjectFunctions || CanBindProperty(Args, ReturnProperty, InBindingChain)) { MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda( [Args, PropertyName, NewBindingChain]() { HandleAddBinding(Args, PropertyName, NewBindingChain); })), MakeFunctionWidget(Info)); } // Only show bindable subobjects, structs and variables if we're generating pure bindings. if(Args.bGeneratePureBindings) { if(FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(ReturnProperty)) { if (HasBindableProperties(Args, Blueprint, ObjectPropertyBase->PropertyClass, NewBindingChain)) { MenuBuilder.AddSubMenu( MakeFunctionWidget(Info), FNewMenuDelegate::CreateLambda( [Args, Blueprint, PropertyName, ObjectPropertyBase, NewBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, static_cast<UStruct*>(ObjectPropertyBase->PropertyClass), NewBindingChain); })); } } else if(FStructProperty* StructProperty = CastField<FStructProperty>(ReturnProperty)) { if (HasBindableProperties(Args, Blueprint, StructProperty->Struct, NewBindingChain)) { MenuBuilder.AddSubMenu( MakeFunctionWidget(Info), FNewMenuDelegate::CreateLambda([Args, Blueprint, PropertyName, StructProperty, NewBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, static_cast<UStruct*>(StructProperty->Struct), NewBindingChain); })); } } } })
932     Вызывает MenuBuilder.EndSection()
940 Если (Args.bGeneratePureBindings && Args.bAllowPropertyBindings)
942   Объявляет — FProperty* BindingProperty = nullptr;
943   Если (Args.BindableSignature != nullptr)
945     Записывает в BindingProperty значение Args.BindableSignature->GetReturnProperty()
947   Иначе
949     Записывает в BindingProperty значение Args.Property
954   Если (CanBindProperty(Args, BindingProperty, InBindingChain))
956     Объявляет — UStruct* BindingStruct = nullptr;
957     Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(BindingProperty);
958     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(BindingProperty);
959     Если (ObjectProperty)
961       Записывает в BindingStruct значение ObjectProperty->PropertyClass
963     Иначе
963       Если (StructProperty)
965         Записывает в BindingStruct значение StructProperty->Struct
968     Вызывает MenuBuilder.BeginSection("Properties", LOCTEXT("Properties", "Properties"))
970     Вызывает ForEachBindableProperty(Args, Blueprint, InOwnerStruct, InBindingChain, [&Args, Blueprint, PropertyName, &InBindingChain, BindingStruct, &MenuBuilder, &MakeArrayElementPropertyWidget, &MakePropertyWidget, &MakePropertyEntry, &MakeArrayElementEntry](FProperty* Property) { TArray<TSharedPtr<FBindingChainElement>> NewBindingChain(InBindingChain); TArray<TSharedPtr<FBindingChainElement>> NewArrayElementBindingChain; NewBindingChain.Emplace(MakeShared<FBindingChainElement>(Property)); if (CanBindProperty(Args, Property, NewBindingChain)) { MakePropertyEntry(Property, NewBindingChain); } FProperty* InnerProperty = Property; FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property); const bool bUseArrayProperty = Args.bAllowArrayElementBindings && ArrayProperty != nullptr; if (bUseArrayProperty) { NewArrayElementBindingChain = InBindingChain; NewArrayElementBindingChain.Emplace(MakeShared<FBindingChainElement>(Property)); NewArrayElementBindingChain.Last()->ArrayIndex = 0; if (CanBindProperty(Args, ArrayProperty->Inner, NewArrayElementBindingChain)) { MakeArrayElementEntry(ArrayProperty->Inner, NewArrayElementBindingChain); } InnerProperty = ArrayProperty->Inner; } FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InnerProperty); FStructProperty* StructProperty = CastField<FStructProperty>(InnerProperty); UStruct* Struct = nullptr; UClass* Class = nullptr; if (ObjectProperty) { Struct = Class = ObjectProperty->PropertyClass; } else if (StructProperty) { Struct = StructProperty->Struct; } // Recurse into a struct if it has some properties we can bind to. if (Struct) { if (UStruct* ResolvedStruct = ResolveIndirection(Args, NewBindingChain)) { Struct = ResolvedStruct; } if (Class) { // Ignore any subobject properties that are not bindable. // Also ignore any class that is explicitly on the deny list. if (IsClassDenied(Args, Class) || (Args.OnCanBindToSubObjectClass.IsBound() && Args.OnCanBindToSubObjectClass.Execute(Class))) { return; } } TArray<TSharedPtr<FBindingChainElement>>& BindablePropertyBindingChain = bUseArrayProperty ? NewArrayElementBindingChain : NewBindingChain; if (HasBindableProperties(Args, Blueprint, Struct, BindablePropertyBindingChain)) { if (bUseArrayProperty) { MenuBuilder.AddSubMenu( MakeArrayElementPropertyWidget(ArrayProperty->Inner, NewArrayElementBindingChain), FNewMenuDelegate::CreateLambda( [Args, Blueprint, PropertyName, Struct, NewArrayElementBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, Struct, NewArrayElementBindingChain); }) ); } else if (Args.bAllowStructMemberBindings) { MenuBuilder.AddSubMenu( MakePropertyWidget(Property), FNewMenuDelegate::CreateLambda( [Args, Blueprint, PropertyName, Struct, NewBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, Struct, NewBindingChain); }) ); } } } })
1062     Вызывает MenuBuilder.EndSection()
1067 Если ( InOwnerStruct && MenuBuilder.GetMultiBox()->GetBlocks().Num() == 1 )
1069   Вызывает MenuBuilder.BeginSection("None", InOwnerStruct->GetDisplayNameText())
1070   Вызывает MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("None", "None")), FText::GetEmpty())
1071   Вызывает MenuBuilder.EndSection()
```

<a id="sym-720566"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0602

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 698 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0602(FProperty* InProperty, const TArray<TSharedPtr<FBindingChainElement>>& InNewBindingChain)
```

Лямбда AST · строки 698–748

```
697 Захват лямбды — [&Args, PropertyName]
699 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
701 Объявляет — FEdGraphPinType PinType;
702 Вызывает Schema->ConvertPropertyToPinType(InProperty, PinType)
704 Объявляет — TSharedPtr<FBindingChainElement> LeafElement = InNewBindingChain.Last();
706 Возвращает SNew(SHorizontalBox) .ToolTipText(InProperty->GetToolTipText()) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType, true)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(InProperty->GetFName())) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .Padding(2.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(24.0f) [ SNew(SNumericEntryBox<int32>) .ToolTipText(LOCTEXT("ArrayIndex", "Array Index")) .Value_Lambda([LeafElement](){ return LeafElement->ArrayIndex == INDEX_NONE ? TOptional<int32>() : TOptional<int32>(LeafElement->ArrayIndex); }) .OnValueCommitted_Lambda([Args, PropertyName, InProperty, InNewBindingChain](int32 ArrayIndex, ETextCommit::Type TextCommitType) { HandleSetBindingArrayIndex(Args, PropertyName, ArrayIndex, TextCommitType, InProperty, InNewBindingChain); }) ] ]
```

<a id="sym-720567"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0602::__anon839247ea0702

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 741 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0602::__anon839247ea0702()
```

Лямбда AST · строки 741–741

```
741 Захват лямбды — [LeafElement]
741 Возвращает LeafElement->ArrayIndex == INDEX_NONE ? TOptional<int32>() : TOptional<int32>(LeafElement->ArrayIndex)
```

<a id="sym-720568"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0602::__anon839247ea0802

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 743 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0602::__anon839247ea0802(int32 ArrayIndex, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [Args, PropertyName, InProperty, InNewBindingChain]
744 Вызывает HandleSetBindingArrayIndex(Args, PropertyName, ArrayIndex, TextCommitType, InProperty, InNewBindingChain)
```

<a id="sym-720569"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0902

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 751 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0902(FProperty* InProperty, const TArray<TSharedPtr<FBindingChainElement>>& InNewBindingChain)
```

Лямбда AST · строки 751–769

```
750 Захват лямбды — [&Args, PropertyName, &MenuBuilder, &MakeArrayElementPropertyWidget]
752 Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([Args, PropertyName, InNewBindingChain]() { HandleAddBinding(Args, PropertyName, InNewBindingChain); })), SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ MakeArrayElementPropertyWidget(InProperty, InNewBindingChain) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(15.0f, 0.0f)) ])
```

<a id="sym-720570"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0902::__anon839247ea0a02

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 754 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0902::__anon839247ea0a02()
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [Args, PropertyName, InNewBindingChain]
755 Вызывает HandleAddBinding(Args, PropertyName, InNewBindingChain)
```

<a id="sym-720571"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0b02

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 772 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0b02(FProperty* InProperty)
```

Лямбда AST · строки 772–820

```
771 Захват лямбды — []
773 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
775 Объявляет — FEdGraphPinType PinType;
776 Вызывает Schema->ConvertPropertyToPinType(InProperty, PinType)
778 Объявляет — FText PropertyDisplayName;
779 Если (InProperty->IsNative())
781   Если (const FString* ScriptNamePtr = InProperty->FindMetaData("ScriptName"))
783     Записывает в PropertyDisplayName значение FText::FromString(*ScriptNamePtr)
785   Иначе
787     Записывает в PropertyDisplayName значение FText::FromString(InProperty->GetName())
790 Иначе
792   Записывает в PropertyDisplayName значение FText::FromString(InProperty->GetDisplayNameText().ToString())
795 Возвращает SNew(SHorizontalBox) .ToolTipText(InProperty->GetToolTipText()) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType, true)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(PropertyDisplayName) ]
```

<a id="sym-720572"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0c02

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 823 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0c02(FProperty* InProperty, const TArray<TSharedPtr<FBindingChainElement>>& InNewBindingChain)
```

Лямбда AST · строки 823–831

```
822 Захват лямбды — [&Args, PropertyName, &MenuBuilder, &MakePropertyWidget]
824 Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda( [Args, PropertyName, InNewBindingChain]() { HandleAddBinding(Args, PropertyName, InNewBindingChain); })), MakePropertyWidget(InProperty))
```

<a id="sym-720573"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0c02::__anon839247ea0d02

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 827 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0c02::__anon839247ea0d02()
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — [Args, PropertyName, InNewBindingChain]
828 Вызывает HandleAddBinding(Args, PropertyName, InNewBindingChain)
```

<a id="sym-720574"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0e02

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 834 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0e02(const FFunctionInfo& Info)
```

Лямбда AST · строки 834–870

```
833 Захват лямбды — []
835 Объявляет — static FName FunctionIcon(TEXT("GraphEditor.Function_16x"));
837 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
839 Объявляет — FEdGraphPinType PinType;
840 Если (FProperty* ReturnProperty = Info.Function->GetReturnProperty())
842   Вызывает Schema->ConvertPropertyToPinType(ReturnProperty, PinType)
845 Возвращает SNew(SHorizontalBox) .ToolTipText(FText::FromString(Info.Tooltip)) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(FunctionIcon)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(Info.DisplayName) ]
```

<a id="sym-720575"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0f02

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 884 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0f02(const FFunctionInfo& Info)
```

Лямбда AST · строки 884–930

```
883 Захват лямбды — [&Args, Blueprint, PropertyName, &InBindingChain, &MenuBuilder, &MakeFunctionWidget]
885 Объявляет — TArray<TSharedPtr<FBindingChainElement>> NewBindingChain(InBindingChain);
886 Вызывает NewBindingChain.Emplace(MakeShared<FBindingChainElement>(Info.Function))
888 Объявляет — FProperty* ReturnProperty = Info.Function->GetReturnProperty();
890 Если (!Args.bAllowUObjectFunctions || CanBindProperty(Args, ReturnProperty, InBindingChain))
892   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda( [Args, PropertyName, NewBindingChain]() { HandleAddBinding(Args, PropertyName, NewBindingChain); })), MakeFunctionWidget(Info))
902 Если (Args.bGeneratePureBindings)
904   Если (FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(ReturnProperty))
906     Если (HasBindableProperties(Args, Blueprint, ObjectPropertyBase->PropertyClass, NewBindingChain))
908       Вызывает MenuBuilder.AddSubMenu( MakeFunctionWidget(Info), FNewMenuDelegate::CreateLambda( [Args, Blueprint, PropertyName, ObjectPropertyBase, NewBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, static_cast<UStruct*>(ObjectPropertyBase->PropertyClass), NewBindingChain); }))
917   Иначе
917     Если (FStructProperty* StructProperty = CastField<FStructProperty>(ReturnProperty))
919       Если (HasBindableProperties(Args, Blueprint, StructProperty->Struct, NewBindingChain))
921         Вызывает MenuBuilder.AddSubMenu( MakeFunctionWidget(Info), FNewMenuDelegate::CreateLambda([Args, Blueprint, PropertyName, StructProperty, NewBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, static_cast<UStruct*>(StructProperty->Struct), NewBindingChain); }))
```

<a id="sym-720576"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0f02::__anon839247ea1002

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 895 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0f02::__anon839247ea1002()
```

Лямбда AST · строки 895–897

```
894 Захват лямбды — [Args, PropertyName, NewBindingChain]
896 Вызывает HandleAddBinding(Args, PropertyName, NewBindingChain)
```

<a id="sym-720577"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0f02::__anon839247ea1102

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 912 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0f02::__anon839247ea1102(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 912–914

```
911 Захват лямбды — [Args, Blueprint, PropertyName, ObjectPropertyBase, NewBindingChain]
913 Вызывает FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, static_cast<UStruct*>(ObjectPropertyBase->PropertyClass), NewBindingChain)
```

<a id="sym-720578"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea0f02::__anon839247ea1202

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 924 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea0f02::__anon839247ea1202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 924–926

```
923 Захват лямбды — [Args, Blueprint, PropertyName, StructProperty, NewBindingChain]
925 Вызывает FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, static_cast<UStruct*>(StructProperty->Struct), NewBindingChain)
```

<a id="sym-720579"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea1302

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 971 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea1302(FProperty* Property)
```

Лямбда AST · строки 971–1060

```
970 Захват лямбды — [&Args, Blueprint, PropertyName, &InBindingChain, BindingStruct, &MenuBuilder, &MakeArrayElementPropertyWidget, &MakePropertyWidget, &MakePropertyEntry, &MakeArrayElementEntry]
972 Объявляет — TArray<TSharedPtr<FBindingChainElement>> NewBindingChain(InBindingChain);
973 Объявляет — TArray<TSharedPtr<FBindingChainElement>> NewArrayElementBindingChain;
974 Вызывает NewBindingChain.Emplace(MakeShared<FBindingChainElement>(Property))
976 Если (CanBindProperty(Args, Property, NewBindingChain))
978   Вызывает MakePropertyEntry(Property, NewBindingChain)
981 Объявляет — FProperty* InnerProperty = Property;
982 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
984 Объявляет — const bool bUseArrayProperty = Args.bAllowArrayElementBindings && ArrayProperty != nullptr;
985 Если (bUseArrayProperty)
987   Записывает в NewArrayElementBindingChain значение InBindingChain
988   Вызывает NewArrayElementBindingChain.Emplace(MakeShared<FBindingChainElement>(Property))
989   Записывает в NewArrayElementBindingChain.Last()->ArrayIndex значение 0
990   Если (CanBindProperty(Args, ArrayProperty->Inner, NewArrayElementBindingChain))
992     Вызывает MakeArrayElementEntry(ArrayProperty->Inner, NewArrayElementBindingChain)
995   Записывает в InnerProperty значение ArrayProperty->Inner
998 Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InnerProperty);
999 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(InnerProperty);
1001 Объявляет — UStruct* Struct = nullptr;
1002 Объявляет — UClass* Class = nullptr;
1004 Если (ObjectProperty)
1006   Записывает в Struct значение Class = ObjectProperty->PropertyClass
1008 Иначе
1008   Если (StructProperty)
1010     Записывает в Struct значение StructProperty->Struct
1014 Если (Struct)
1016   Если (UStruct* ResolvedStruct = ResolveIndirection(Args, NewBindingChain))
1018     Записывает в Struct значение ResolvedStruct
1021   Если (Class)
1025     Если (IsClassDenied(Args, Class) || (Args.OnCanBindToSubObjectClass.IsBound() && Args.OnCanBindToSubObjectClass.Execute(Class)))
1027       Завершает вызов без значения
1031   Объявляет — TArray<TSharedPtr<FBindingChainElement>>& BindablePropertyBindingChain = bUseArrayProperty ? NewArrayElementBindingChain : NewBindingChain;
1034   Если (HasBindableProperties(Args, Blueprint, Struct, BindablePropertyBindingChain))
1036     Если (bUseArrayProperty)
1038       Вызывает MenuBuilder.AddSubMenu( MakeArrayElementPropertyWidget(ArrayProperty->Inner, NewArrayElementBindingChain), FNewMenuDelegate::CreateLambda( [Args, Blueprint, PropertyName, Struct, NewArrayElementBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, Struct, NewArrayElementBindingChain); }) )
1047     Иначе
1047       Если (Args.bAllowStructMemberBindings)
1049         Вызывает MenuBuilder.AddSubMenu( MakePropertyWidget(Property), FNewMenuDelegate::CreateLambda( [Args, Blueprint, PropertyName, Struct, NewBindingChain](FMenuBuilder& MenuBuilder) { FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, Struct, NewBindingChain); }) )
```

<a id="sym-720580"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea1302::__anon839247ea1402

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1042 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea1302::__anon839247ea1402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1042–1044

```
1041 Захват лямбды — [Args, Blueprint, PropertyName, Struct, NewArrayElementBindingChain]
1043 Вызывает FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, Struct, NewArrayElementBindingChain)
```

<a id="sym-720581"></a>

## SPropertyBinding::FillPropertyMenu::__anon839247ea1302::__anon839247ea1502

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1053 · function

```
SPropertyBinding::FillPropertyMenu::__anon839247ea1302::__anon839247ea1502(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1053–1055

```
1052 Захват лямбды — [Args, Blueprint, PropertyName, Struct, NewBindingChain]
1054 Вызывает FillPropertyMenu(MenuBuilder, Args, Blueprint, PropertyName, Struct, NewBindingChain)
```

<a id="sym-720582"></a>

## SPropertyBinding::FillCategoryMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1075 · function

```
void SPropertyBinding::FillCategoryMenu(FMenuBuilder & MenuBuilder,const FBindingContextStructCategory * Category)
```

AST с фрагментами · строки 1075–1111

```
1077 Вызывает MenuBuilder.BeginSection(NAME_None, Category->Name)
1078 Перебор — for (const FBindingContextStructCategory& SubCategory : Category->SubCategories)
1080   Вызывает AddCategoryToMenu(MenuBuilder, SubCategory)
1083 Перебор — for(int32 Index : Category->BindingContextStructIndices)
1085   Объявляет — FBindingContextStruct& ContextStruct = BindingContextStructs[Index];
1088   Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingChain;
1089   Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, Index))
1091   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bDeprecatedCanBindToContextStruct = Args.OnCanBindToContextStruct.IsBound() && Args.OnCanBindToContextStruct.Execute(ContextStruct.Struct);
1093   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (bDeprecatedCanBindToContextStruct || (Args.OnCanBindToContextStructWithIndex.IsBound() && Args.OnCanBindToContextStructWithIndex.Execute(ContextStruct.Struct, Index)))
1098   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &SPropertyBinding::HandleAddBinding, BindingChain)), MakeContextStructWidget(ContextStruct))
1102   Если (HasBindableProperties(Args, Blueprint, ContextStruct.Struct, BindingChain))
1105     Вызывает MenuBuilder.AddSubMenu( MakeContextStructWidget(ContextStruct), FNewMenuDelegate::CreateSP(this, &SPropertyBinding::FillPropertyMenu, ContextStruct.Struct, BindingChain))
1110 Вызывает MenuBuilder.EndSection()
```

<a id="sym-720583"></a>

## SPropertyBinding::GetLinkIcon

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1113 · function

```
const FSlateBrush * SPropertyBinding::GetLinkIcon() const
```

AST · строки 1113–1117

```
1115 Объявляет — bool CheckState = HasAnyBindings();
1116 Возвращает (CheckState) ? FAppStyle::GetBrush("Icons.Link") : FAppStyle::GetBrush("Icons.Unlink")
```

<a id="sym-720584"></a>

## SPropertyBinding::GetCurrentBindingImage

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1119 · function

```
const FSlateBrush * SPropertyBinding::GetCurrentBindingImage() const
```

AST · строки 1119–1132

```
1121 Если (Args.bLinkIconStyleCompactMode)
1123   Возвращает nullptr
1126 Если (Args.CurrentBindingImage.IsSet())
1128   Возвращает Args.CurrentBindingImage.Get()
1131 Возвращает nullptr
```

<a id="sym-720585"></a>

## SPropertyBinding::GetCurrentBindingText

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1134 · function

```
FText SPropertyBinding::GetCurrentBindingText() const
```

AST · строки 1134–1147

```
1136 Если (Args.bLinkIconStyleCompactMode)
1138   Возвращает FText::GetEmpty()
1141 Если (Args.CurrentBindingText.IsSet())
1143   Возвращает Args.CurrentBindingText.Get()
1146 Возвращает LOCTEXT("Bind", "Bind")
```

<a id="sym-720586"></a>

## SPropertyBinding::GetCurrentBindingTextColor

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1149 · function

```
FSlateColor SPropertyBinding::GetCurrentBindingTextColor() const
```

AST · строки 1149–1157

```
1151 Если (Args.CurrentBindingTextColor.IsSet())
1153   Возвращает Args.CurrentBindingTextColor.Get()
1156 Возвращает FSlateColor::UseForeground()
```

<a id="sym-720587"></a>

## SPropertyBinding::GetCurrentBindingToolTipText

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1159 · function

```
FText SPropertyBinding::GetCurrentBindingToolTipText() const
```

AST · строки 1159–1167

```
1161 Если (Args.CurrentBindingToolTipText.IsSet())
1163   Возвращает Args.CurrentBindingToolTipText.Get()
1166 Возвращает GetCurrentBindingText()
```

<a id="sym-720588"></a>

## SPropertyBinding::GetCurrentBindingColor

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1169 · function

```
FSlateColor SPropertyBinding::GetCurrentBindingColor() const
```

AST · строки 1169–1177

```
1171 Если (Args.CurrentBindingColor.IsSet())
1173   Возвращает Args.CurrentBindingColor.Get()
1176 Возвращает FLinearColor(0.25f, 0.25f, 0.25f)
```

<a id="sym-720589"></a>

## SPropertyBinding::CanRemoveBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1179 · function

```
bool SPropertyBinding::CanRemoveBinding()
```

AST · строки 1179–1187

```
1181 Если (Args.OnCanRemoveBinding.IsBound())
1183   Возвращает Args.OnCanRemoveBinding.Execute(PropertyName)
1186 Возвращает false
```

<a id="sym-720590"></a>

## SPropertyBinding::HandleRemoveBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1189 · function

```
void SPropertyBinding::HandleRemoveBinding()
```

AST · строки 1189–1197

```
1191 Если (Args.OnRemoveBinding.IsBound())
1193   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnbindDelegate", "Remove Binding"));
1195   Вызывает Args.OnRemoveBinding.Execute(PropertyName)
```

<a id="sym-720591"></a>

## SPropertyBinding::HandleAddBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1199 · function

```
void SPropertyBinding::HandleAddBinding(const TArray<TSharedPtr<FBindingChainElement>> InBindingChain) const
```

Передаёт управление HandleAddBinding с аргументами Args, PropertyName, InBindingChain. Сам вызов записан как отдельная инструкция.

AST · строки 1199–1202

```
1201 Вызывает HandleAddBinding(Args, PropertyName, InBindingChain)
```

<a id="sym-720592"></a>

## SPropertyBinding::HandleAddBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1204 · function

```
void SPropertyBinding::HandleAddBinding(const FPropertyBindingWidgetArgs & Args,FName PropertyName,const TArray<TSharedPtr<FBindingChainElement>> & InBindingChain)
```

AST · строки 1204–1218

```
1206 Если (Args.OnAddBinding.IsBound())
1208   Объявляет — const FScopedTransaction Transaction(LOCTEXT("BindDelegate", "Set Binding"));
1210   Объявляет — TArray<FBindingChainElement> BindingChain;
1211   Вызывает BindingChain.Reserve(InBindingChain.Num())
1212   Вызывает Algo::Transform(InBindingChain, BindingChain, [](TSharedPtr<FBindingChainElement> InElement) { return *InElement.Get(); })
1216   Вызывает Args.OnAddBinding.Execute(PropertyName, BindingChain)
```

<a id="sym-720593"></a>

## SPropertyBinding::HandleAddBinding::__anon839247ea1602

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1213 · function

```
SPropertyBinding::HandleAddBinding::__anon839247ea1602(TSharedPtr<FBindingChainElement> InElement)
```

Лямбда AST · строки 1213–1215

```
1212 Захват лямбды — []
1214 Возвращает *InElement.Get()
```

<a id="sym-720594"></a>

## SPropertyBinding::HandleSetBindingArrayIndex

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1220 · function

```
void SPropertyBinding::HandleSetBindingArrayIndex(const FPropertyBindingWidgetArgs & Args,FName PropertyName,int32 InArrayIndex,ETextCommit::Type InCommitType,FProperty * InProperty,TArray<TSharedPtr<FBindingChainElement>> InBindingChain)
```

AST · строки 1220–1229

```
1222 Записывает в InBindingChain.Last()->ArrayIndex значение InArrayIndex
1225 Если (CanBindProperty(Args, InProperty, InBindingChain) && InCommitType == ETextCommit::OnEnter)
1227   Вызывает HandleAddBinding(Args, PropertyName, InBindingChain)
```

<a id="sym-720595"></a>

## SPropertyBinding::HandleCreateAndAddBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1231 · function

```
void SPropertyBinding::HandleCreateAndAddBinding()
```

AST · строки 1231–1284

```
1233 Если (!Blueprint)
1235   Завершает вызов без значения
1238 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateDelegate", "Create Binding"));
1240 Вызывает Blueprint->Modify()
1242 Объявляет — FString Pre = Args.bGeneratePureBindings ? FString(TEXT("Get")) : FString(TEXT("On"));
1244 Объявляет — FString WidgetName;
1245 Если (Args.OnGenerateBindingName.IsBound())
1247   Записывает в WidgetName значение Args.OnGenerateBindingName.Execute()
1250 Объявляет — FString Post = (PropertyName != NAME_None) ? PropertyName.ToString() : FString();
1251 Вызывает Post.RemoveFromStart(TEXT("On"))
1252 Вызывает Post.RemoveFromEnd(TEXT("Event"))
1255 Объявляет — FString FunctionName = Pre + WidgetName + Post;
1256 Объявляет — UEdGraph* FunctionGraph = FBlueprintEditorUtils::CreateNewGraph( Blueprint, FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, FunctionName), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
1262 Объявляет — const bool bUserCreated = true;
1263 Вызывает FBlueprintEditorUtils::AddFunctionGraph(Blueprint, FunctionGraph, bUserCreated, Args.BindableSignature)
1265 Объявляет — UFunction* Function = Blueprint->SkeletonGeneratedClass->FindFunctionByName(FunctionGraph->GetFName());
1266 Вызывает check(Function)
1268 Вызывает Args.OnNewFunctionBindingCreated.ExecuteIfBound(FunctionGraph, Function)
1271 Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingPath;
1272 Вызывает BindingPath.Emplace(MakeShared<FBindingChainElement>(Function))
1274 Вызывает HandleAddBinding(Args, PropertyName, BindingPath)
1277 Если ( Args.bGeneratePureBindings )
1279   Объявляет — const UEdGraphSchema_K2* Schema_K2 = Cast<UEdGraphSchema_K2>(FunctionGraph->GetSchema());
1280   Вызывает Schema_K2->AddExtraFunctionFlags(FunctionGraph, FUNC_BlueprintPure)
1283 Вызывает HandleGotoBindingClicked()
```

<a id="sym-720596"></a>

## SPropertyBinding::ResolveIndirection

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1286 · function

```
UStruct * SPropertyBinding::ResolveIndirection(const FPropertyBindingWidgetArgs & Args,const TArray<TSharedPtr<FBindingChainElement>> & InBindingChain)
```

AST · строки 1286–1303

```
1288 Объявляет — UStruct* ResolvedStruct = nullptr;
1290 Если (Args.OnResolveIndirection.IsBound())
1292   Объявляет — TArray<FBindingChainElement> BindingChain;
1293   Вызывает BindingChain.Reserve(InBindingChain.Num())
1294   Вызывает Algo::Transform(InBindingChain, BindingChain, [](TSharedPtr<FBindingChainElement> InElement) { return *InElement.Get(); })
1299   Записывает в ResolvedStruct значение Args.OnResolveIndirection.Execute(BindingChain)
1302 Возвращает ResolvedStruct
```

<a id="sym-720597"></a>

## SPropertyBinding::ResolveIndirection::__anon839247ea1702

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1295 · function

```
SPropertyBinding::ResolveIndirection::__anon839247ea1702(TSharedPtr<FBindingChainElement> InElement)
```

Лямбда AST · строки 1295–1297

```
1294 Захват лямбды — []
1296 Возвращает *InElement.Get()
```

<a id="sym-720598"></a>

## SPropertyBinding::GetGotoBindingVisibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1305 · function

```
EVisibility SPropertyBinding::GetGotoBindingVisibility() const
```

AST · строки 1305–1316

```
1307 Если (Args.OnCanGotoBinding.IsBound())
1309   Если (Args.OnCanGotoBinding.Execute(PropertyName))
1311     Возвращает EVisibility::Visible
1315 Возвращает EVisibility::Collapsed
```

<a id="sym-720599"></a>

## SPropertyBinding::HandleGotoBindingClicked

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1318 · function

```
FReply SPropertyBinding::HandleGotoBindingClicked()
```

AST · строки 1318–1329

```
1320 Если (Args.OnGotoBinding.IsBound())
1322   Если (Args.OnGotoBinding.Execute(PropertyName))
1324     Возвращает FReply::Handled()
1328 Возвращает FReply::Unhandled()
```

<a id="sym-720600"></a>

## SPropertyBinding::CanAcceptPropertyOrChildren

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1331 · function

```
bool SPropertyBinding::CanAcceptPropertyOrChildren(const FPropertyBindingWidgetArgs & Args,FProperty * InProperty,TConstArrayView<TSharedPtr<FBindingChainElement>> InBindingChain)
```

AST с фрагментами · строки 1331–1355

```
1333 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Args.OnCanAcceptPropertyOrChildren.IsBound() && Args.OnCanAcceptPropertyOrChildren.Execute(InProperty) == false)
1336 Возвращает false
1338 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Args.OnCanAcceptPropertyOrChildrenWithBindingChain.IsBound())
1342 Объявляет — TArray<FBindingChainElement, TInlineAllocator<32>> BindingChain;
1343 Вызывает Algo::Transform(InBindingChain, BindingChain, [](TSharedPtr<FBindingChainElement> InElement) { return *InElement.Get(); })
1348 Если (!Args.OnCanAcceptPropertyOrChildrenWithBindingChain.Execute(InProperty, BindingChain))
1350   Возвращает false
1354 Возвращает true
```

<a id="sym-720601"></a>

## SPropertyBinding::CanAcceptPropertyOrChildren::__anon839247ea1802

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1344 · function

```
SPropertyBinding::CanAcceptPropertyOrChildren::__anon839247ea1802(TSharedPtr<FBindingChainElement> InElement)
```

Лямбда AST · строки 1344–1346

```
1343 Захват лямбды — []
1345 Возвращает *InElement.Get()
```

<a id="sym-720602"></a>

## SPropertyBinding::CanBindProperty

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1357 · function

```
bool SPropertyBinding::CanBindProperty(const FPropertyBindingWidgetArgs & Args,FProperty * InProperty,TConstArrayView<TSharedPtr<FBindingChainElement>> InBindingChain)
```

AST с фрагментами · строки 1357–1381

```
1359 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Args.OnCanBindProperty.IsBound() && Args.OnCanBindProperty.Execute(InProperty) == false)
1362 Возвращает false
1364 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Args.OnCanBindPropertyWithBindingChain.IsBound())
1368 Объявляет — TArray<FBindingChainElement, TInlineAllocator<32>> BindingChain;
1369 Вызывает Algo::Transform(InBindingChain, BindingChain, [](TSharedPtr<FBindingChainElement> InElement) { return *InElement.Get(); })
1374 Если (!Args.OnCanBindPropertyWithBindingChain.Execute(InProperty, BindingChain))
1376   Возвращает false
1380 Возвращает true
```

<a id="sym-720603"></a>

## SPropertyBinding::CanBindProperty::__anon839247ea1902

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1370 · function

```
SPropertyBinding::CanBindProperty::__anon839247ea1902(TSharedPtr<FBindingChainElement> InElement)
```

Лямбда AST · строки 1370–1372

```
1369 Захват лямбды — []
1371 Возвращает *InElement.Get()
```

<a id="sym-720604"></a>

## SPropertyBinding::OnDrop

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1383 · function

```
FReply SPropertyBinding::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1383–1391

```
1385 Если (Args.OnDrop.IsBound())
1387   Возвращает Args.OnDrop.Execute(MyGeometry, DragDropEvent)
1390 Возвращает FReply::Unhandled()
```

<a id="sym-720605"></a>

## SPropertyBinding::HasAnyBindings

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.cpp, строка 1393 · function

```
bool SPropertyBinding::HasAnyBindings() const
```

AST · строки 1393–1401

```
1395 Если (Args.OnHasAnyBindings.IsBound())
1397   Возвращает Args.OnHasAnyBindings.Execute()
1400 Возвращает false
```

<a id="sym-720606"></a>

## SPropertyBinding::SLATE_BEGIN_ARGS

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 19 · function

```
SPropertyBinding::SLATE_BEGIN_ARGS(SPropertyBinding)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-720607"></a>

## SPropertyBinding::SLATE_ARGUMENT

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 21 · prototype

```
SPropertyBinding::SLATE_ARGUMENT(FPropertyBindingWidgetArgs,Args)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-720608"></a>

## SPropertyBinding::FillPropertyMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 27 · prototype

```
void SPropertyBinding::FillPropertyMenu(FMenuBuilder & MenuBuilder,const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,FName PropertyName,UStruct * InOwnerStruct,TArray<TSharedPtr<FBindingChainElement>> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720565)

<a id="sym-720609"></a>

## SPropertyBinding::FFunctionInfo::FFunctionInfo

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 31 · function

```
SPropertyBinding::FFunctionInfo::FFunctionInfo()
```

AST · строки 31–34

```
32 Инициализирует — : Function(nullptr)
33 Пустое тело функции.
```

<a id="sym-720610"></a>

## SPropertyBinding::FFunctionInfo::FFunctionInfo

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 36 · function

```
SPropertyBinding::FFunctionInfo::FFunctionInfo(UFunction * InFunction)
```

AST · строки 36–41

```
37 Инициализирует — : DisplayName(InFunction->HasMetaData("ScriptName") ? InFunction->GetMetaDataText("ScriptName") : FText::FromName(InFunction->GetFName())) , Tooltip(InFunction->GetMetaData("Tooltip")) , FuncName(InFunction->GetFName()) , Function(InFunction)
41 Пустое тело функции.
```

<a id="sym-720611"></a>

## SPropertyBinding::OnGenerateDelegateMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 58 · prototype

```
TSharedRef<SWidget> SPropertyBinding::OnGenerateDelegateMenu()
```

[Разбор связанной реализации](symbols-0721.md#sym-720563)

<a id="sym-720612"></a>

## SPropertyBinding::FillPropertyMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 59 · prototype

```
void SPropertyBinding::FillPropertyMenu(FMenuBuilder & MenuBuilder,UStruct * InOwnerStruct,TArray<TSharedPtr<FBindingChainElement>> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720564)

<a id="sym-720613"></a>

## SPropertyBinding::FillCategoryMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 60 · prototype

```
void SPropertyBinding::FillCategoryMenu(FMenuBuilder & MenuBuilder,const FBindingContextStructCategory * Category)
```

[Разбор связанной реализации](symbols-0721.md#sym-720582)

<a id="sym-720614"></a>

## SPropertyBinding::GetLinkIcon

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 62 · prototype

```
const FSlateBrush * SPropertyBinding::GetLinkIcon() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720583)

<a id="sym-720615"></a>

## SPropertyBinding::GetCurrentBindingImage

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 63 · prototype

```
const FSlateBrush * SPropertyBinding::GetCurrentBindingImage() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720584)

<a id="sym-720616"></a>

## SPropertyBinding::GetCurrentBindingText

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 64 · prototype

```
FText SPropertyBinding::GetCurrentBindingText() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720585)

<a id="sym-720617"></a>

## SPropertyBinding::GetCurrentBindingTextColor

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 65 · prototype

```
FSlateColor SPropertyBinding::GetCurrentBindingTextColor() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720586)

<a id="sym-720618"></a>

## SPropertyBinding::GetCurrentBindingToolTipText

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 66 · prototype

```
FText SPropertyBinding::GetCurrentBindingToolTipText() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720587)

<a id="sym-720619"></a>

## SPropertyBinding::GetCurrentBindingColor

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 67 · prototype

```
FSlateColor SPropertyBinding::GetCurrentBindingColor() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720588)

<a id="sym-720620"></a>

## SPropertyBinding::CanRemoveBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 69 · prototype

```
bool SPropertyBinding::CanRemoveBinding()
```

[Разбор связанной реализации](symbols-0721.md#sym-720589)

<a id="sym-720621"></a>

## SPropertyBinding::HandleRemoveBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 70 · prototype

```
void SPropertyBinding::HandleRemoveBinding()
```

[Разбор связанной реализации](symbols-0721.md#sym-720590)

<a id="sym-720622"></a>

## SPropertyBinding::HandleAddBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 72 · prototype

```
void SPropertyBinding::HandleAddBinding(const TArray<TSharedPtr<FBindingChainElement>> InBindingChain) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720591)

<a id="sym-720623"></a>

## SPropertyBinding::HandleAddBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 73 · prototype

```
void SPropertyBinding::HandleAddBinding(const FPropertyBindingWidgetArgs & Args,FName PropertyName,const TArray<TSharedPtr<FBindingChainElement>> & InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720592)

<a id="sym-720624"></a>

## SPropertyBinding::HandleSetBindingArrayIndex

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 74 · prototype

```
void SPropertyBinding::HandleSetBindingArrayIndex(const FPropertyBindingWidgetArgs & Args,FName PropertyName,int32 InArrayIndex,ETextCommit::Type InCommitType,FProperty * InProperty,TArray<TSharedPtr<FBindingChainElement>> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720594)

<a id="sym-720625"></a>

## SPropertyBinding::HandleCreateAndAddBinding

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 76 · prototype

```
void SPropertyBinding::HandleCreateAndAddBinding()
```

[Разбор связанной реализации](symbols-0721.md#sym-720595)

<a id="sym-720626"></a>

## SPropertyBinding::ResolveIndirection

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 78 · prototype

```
UStruct * SPropertyBinding::ResolveIndirection(const FPropertyBindingWidgetArgs & Args,const TArray<TSharedPtr<FBindingChainElement>> & BindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720596)

<a id="sym-720627"></a>

## SPropertyBinding::GetGotoBindingVisibility

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 80 · prototype

```
EVisibility SPropertyBinding::GetGotoBindingVisibility() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720598)

<a id="sym-720628"></a>

## SPropertyBinding::HandleGotoBindingClicked

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 82 · prototype

```
FReply SPropertyBinding::HandleGotoBindingClicked()
```

[Разбор связанной реализации](symbols-0721.md#sym-720599)

<a id="sym-720629"></a>

## SPropertyBinding::CanAcceptPropertyOrChildren

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 85 · prototype

```
bool SPropertyBinding::CanAcceptPropertyOrChildren(const FPropertyBindingWidgetArgs & Args,FProperty * InProperty,TConstArrayView<TSharedPtr<FBindingChainElement>> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720600)

Комментарий исходника

```
Helper function to call the OnCanAcceptProperty* delegates, handles conversion of binding chain to TConstArrayView<FBindingChainElement> as expected by the delegate.
```

<a id="sym-720630"></a>

## SPropertyBinding::CanBindProperty

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 88 · prototype

```
bool SPropertyBinding::CanBindProperty(const FPropertyBindingWidgetArgs & Args,FProperty * InProperty,TConstArrayView<TSharedPtr<FBindingChainElement>> InBindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720602)

Комментарий исходника

```
Helper function to call the OnCanBindProperty* delegates, handles conversion of binding chain to TConstArrayView<FBindingChainElement> as expected by the delegate.
```

<a id="sym-720631"></a>

## SPropertyBinding::OnDrop

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 90 · prototype

```
FReply SPropertyBinding::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0721.md#sym-720604)

<a id="sym-720632"></a>

## SPropertyBinding::HasAnyBindings

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 92 · prototype

```
bool SPropertyBinding::HasAnyBindings() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720605)

<a id="sym-720633"></a>

## SPropertyBinding::IsClassDenied

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 96 · prototype

```
bool SPropertyBinding::IsClassDenied(const FPropertyBindingWidgetArgs & Args,UClass * OwnerClass)
```

[Разбор связанной реализации](symbols-0721.md#sym-720549)

<a id="sym-720634"></a>

## SPropertyBinding::IsFieldFromDeniedClass

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 97 · prototype

```
bool SPropertyBinding::IsFieldFromDeniedClass(const FPropertyBindingWidgetArgs & Args,FFieldVariant Field)
```

[Разбор связанной реализации](symbols-0721.md#sym-720550)

<a id="sym-720635"></a>

## SPropertyBinding::HasBindableProperties

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 98 · prototype

```
bool SPropertyBinding::HasBindableProperties(const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,UStruct * InStruct,TArray<TSharedPtr<FBindingChainElement>> & BindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720559)

<a id="sym-720636"></a>

## SPropertyBinding::HasBindablePropertiesRecursive

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 99 · prototype

```
bool SPropertyBinding::HasBindablePropertiesRecursive(const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,UStruct * InStruct,TSet<UStruct * > & VisitedStructs,TArray<TSharedPtr<FBindingChainElement>> & BindingChain)
```

[Разбор связанной реализации](symbols-0721.md#sym-720560)

<a id="sym-720637"></a>

## SPropertyBinding::ForEachBindableProperty

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 106 · prototype

```
void SPropertyBinding::ForEachBindableProperty(const FPropertyBindingWidgetArgs & Args,const UBlueprint * Blueprint,UStruct * InStruct,const TArray<TSharedPtr<FBindingChainElement>> & BindingChain,Predicate Pred)
```

[Разбор связанной реализации](symbols-0721.md#sym-720558)

Комментарий исходника

```
Note that an ArrayView is not used to pass the BindingChain around since the predicate can modify the array
and this will invalidate the ArrayView if reallocation is performed.
```

<a id="sym-720638"></a>

## SPropertyBinding::ForEachBindableFunction

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 109 · prototype

```
void SPropertyBinding::ForEachBindableFunction(const FPropertyBindingWidgetArgs & Args,UClass * FromClass,Predicate Pred)
```

[Разбор связанной реализации](symbols-0721.md#sym-720551)

<a id="sym-720639"></a>

## SPropertyBinding::AddCategoryToMenu

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 111 · prototype

```
void SPropertyBinding::AddCategoryToMenu(FMenuBuilder & MenuBuilder,const FBindingContextStructCategory & Category)
```

[Разбор связанной реализации](symbols-0721.md#sym-720553)

<a id="sym-720640"></a>

## SPropertyBinding::BuildContextStructCategoryRecursive

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 112 · prototype

```
void SPropertyBinding::BuildContextStructCategoryRecursive(TConstArrayView<FString> CategoryNames,TArray<FBindingContextStructCategory> & ParentSubCategories,int32 ContextStructIndex)
```

[Разбор связанной реализации](symbols-0721.md#sym-720554)

<a id="sym-720641"></a>

## SPropertyBinding::HasCategorySomethingToDisplayRecursive

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 113 · prototype

```
bool SPropertyBinding::HasCategorySomethingToDisplayRecursive(const FBindingContextStructCategory & Category) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720556)

<a id="sym-720642"></a>

## SPropertyBinding::MakeContextStructWidget

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/Private/SPropertyBinding.h, строка 115 · prototype

```
TSharedRef<SWidget> SPropertyBinding::MakeContextStructWidget(const FBindingContextStruct & ContextStruct) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720557)

<a id="sym-720643"></a>

## FPropertyBindingBindableStructDescriptor::~FPropertyBindingBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindableStructDescriptor.cpp, строка 7 · function

```
FPropertyBindingBindableStructDescriptor::~FPropertyBindingBindableStructDescriptor()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-720644"></a>

## FPropertyBindingBindableStructDescriptor::ToString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindableStructDescriptor.cpp, строка 11 · function

```
FString FPropertyBindingBindableStructDescriptor::ToString() const
```

AST · строки 11–14

```
13 Возвращает FString(WriteToString<128>('\'', Name, '\''))
```

<a id="sym-720645"></a>

## UE::PropertyBinding::GetDescriptorAndPathAsString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBinding.cpp, строка 9 · function

```
FString UE::PropertyBinding::GetDescriptorAndPathAsString(const FPropertyBindingBindableStructDescriptor & InDescriptor,const FPropertyBindingPath & InPath)
```

Границы Ctags · строки 9–23

```
12 Объявляет — TStringBuilder<256> Result;
14 Операция — Result << InDescriptor.ToString()
16 Если (!InPath.IsPathEmpty())
18   Операция — Result << TEXT(" ")
19   Операция — Result << InPath.ToString()
22 Возвращает FString(Result)
```

<a id="sym-720646"></a>

## FPropertyBindingBinding::ToString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBinding.cpp, строка 25 · function

```
FString FPropertyBindingBinding::ToString() const
```

AST · строки 25–32

```
27 Объявляет — TStringBuilder<256> Result;
28 Операция — Result << SourcePropertyPath.ToString()
29 Операция — Result << TEXT(" --> ")
30 Операция — Result << TargetPropertyPath.ToString()
31 Возвращает FString(Result)
```

<a id="sym-720647"></a>

## FPropertyBindingBindingCollection::GetLogOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 35 · function

```
const UObject * FPropertyBindingBindingCollection::GetLogOwner() const
```

AST · строки 35–42

```
37 Ветка препроцессора — #if WITH_EDITOR
38   Возвращает Cast<UObject>(GetBindingsOwner())
39   Ветка препроцессора — #else
40     Возвращает nullptr
```

<a id="sym-720648"></a>

## FPropertyBindingBindingCollection::AddBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 45 · function

```
void FPropertyBindingBindingCollection::AddBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 45–53

```
47 Вызывает RemoveBindings(InTargetPath, ESearchMode::Exact)
49 Если (FPropertyBindingBinding* AddedBinding = AddBindingInternal(InSourcePath, InTargetPath))
51   Вызывает UpdateSegmentsForNewlyAddedBinding(*AddedBinding)
```

<a id="sym-720649"></a>

## FPropertyBindingBindingCollection::RemoveBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 55 · function

```
void FPropertyBindingBindingCollection::RemoveBindings(const FPropertyBindingPath & InTargetPath,ESearchMode InSearchMode)
```

AST · строки 55–83

```
57 Если (InSearchMode == ESearchMode::Exact)
59   Вызывает RemoveBindingsInternal([LogOwner = GetLogOwner(), &InTargetPath](FPropertyBindingBinding& Binding) { if (Binding.GetTargetPath() == InTargetPath) { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding using same target path: '%s' == '%s'") , *Binding.GetTargetPath().ToString(), *InTargetPath.ToString()); return true; } return false; })
70 Иначе
72   Вызывает RemoveBindingsInternal([LogOwner = GetLogOwner(), &InTargetPath](FPropertyBindingBinding& Binding) { if (Binding.GetTargetPath().Includes(InTargetPath)) { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding using target sub path: '%s' contains '%s'") , *Binding.GetTargetPath().ToString(), *InTargetPath.ToString()); return true; } return false; })
```

<a id="sym-720650"></a>

## FPropertyBindingBindingCollection::RemoveBindings::__anonb057974b0102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 60 · function

```
FPropertyBindingBindingCollection::RemoveBindings::__anonb057974b0102(FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 60–68

```
59 Захват лямбды — [LogOwner = GetLogOwner(), &InTargetPath]
61 Если (Binding.GetTargetPath() == InTargetPath)
63   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding using same target path: '%s' == '%s'") , *Binding.GetTargetPath().ToString(), *InTargetPath.ToString())
65   Возвращает true
67 Возвращает false
```

<a id="sym-720651"></a>

## FPropertyBindingBindingCollection::RemoveBindings::__anonb057974b0202

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 73 · function

```
FPropertyBindingBindingCollection::RemoveBindings::__anonb057974b0202(FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 73–81

```
72 Захват лямбды — [LogOwner = GetLogOwner(), &InTargetPath]
74 Если (Binding.GetTargetPath().Includes(InTargetPath))
76   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding using target sub path: '%s' contains '%s'") , *Binding.GetTargetPath().ToString(), *InTargetPath.ToString())
78   Возвращает true
80 Возвращает false
```

<a id="sym-720652"></a>

## FPropertyBindingBindingCollection::RemoveBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 85 · function

```
void FPropertyBindingBindingCollection::RemoveBindings(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

Передаёт управление RemoveBindingsInternal с аргументами InPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает RemoveBindingsInternal(InPredicate)
```

<a id="sym-720653"></a>

## FPropertyBindingBindingCollection::CopyBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 90 · function

```
void FPropertyBindingBindingCollection::CopyBindings(const FGuid InFromStructID,const FGuid InToStructID)
```

Передаёт управление CopyBindingsInternal с аргументами InFromStructID, InToStructID. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает CopyBindingsInternal(InFromStructID, InToStructID)
```

<a id="sym-720654"></a>

## FPropertyBindingBindingCollection::CopyBindingsInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 95 · function

```
void FPropertyBindingBindingCollection::CopyBindingsInternal(const FGuid InFromStructID,const FGuid InToStructID)
```

AST · строки 95–98

```
97 Вызывает CopyBindingsImplementation(InFromStructID, InToStructID, [](const FPropertyBindingBinding&){ return true; })
```

<a id="sym-720655"></a>

## FPropertyBindingBindingCollection::CopyBindingsInternal::__anonb057974b0302

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 97 · function

```
FPropertyBindingBindingCollection::CopyBindingsInternal::__anonb057974b0302(const FPropertyBindingBinding&)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Возвращает true
```

<a id="sym-720656"></a>

## FPropertyBindingBindingCollection::CopyBindingsImplementation

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 100 · function

```
void FPropertyBindingBindingCollection::CopyBindingsImplementation(const FGuid InFromStructID,const FGuid InToStructID,TFunctionRef<bool (const FPropertyBindingBinding & Binding)> CanCopy)
```

AST · строки 100–120

```
103 Объявляет — TArray<TTuple<FPropertyBindingPath, FPropertyBindingPath>, TInlineAllocator<8>> BindingsToCopy;
104 Вызывает ForEachBinding([&InFromStructID, &InToStructID, &BindingsToCopy, &CanCopy](const FPropertyBindingBinding& Binding) { if (Binding.GetTargetPath().GetStructID() == InFromStructID) { if (CanCopy(Binding)) { BindingsToCopy.Emplace(Binding.GetSourcePath(), FPropertyBindingPath(InToStructID, Binding.GetTargetPath().GetSegments())); } } })
116 Перебор — for (const TTuple<FPropertyBindingPath, FPropertyBindingPath>& BindingToCopy : BindingsToCopy)
118   Вызывает AddBindingInternal(BindingToCopy.Get<0>(), BindingToCopy.Get<1>())
```

<a id="sym-720657"></a>

## FPropertyBindingBindingCollection::CopyBindingsImplementation::__anonb057974b0402

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 105 · function

```
FPropertyBindingBindingCollection::CopyBindingsImplementation::__anonb057974b0402(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 105–113

```
104 Захват лямбды — [&InFromStructID, &InToStructID, &BindingsToCopy, &CanCopy]
106 Если (Binding.GetTargetPath().GetStructID() == InFromStructID)
108   Если (CanCopy(Binding))
110     Вызывает BindingsToCopy.Emplace(Binding.GetSourcePath(), FPropertyBindingPath(InToStructID, Binding.GetTargetPath().GetSegments()))
```

<a id="sym-720658"></a>

## FPropertyBindingBindingCollection::UpdateSegmentsForNewlyAddedBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 122 · function

```
void FPropertyBindingBindingCollection::UpdateSegmentsForNewlyAddedBinding(FPropertyBindingBinding & AddedBinding)
```

AST · строки 122–140

```
125 Объявляет — const IPropertyBindingBindingCollectionOwner* PropertyBindingsOwner = BindingsOwner.GetInterface();
126 Если (PropertyBindingsOwner != nullptr)
128   Объявляет — FPropertyBindingBinding& Binding = AddedBinding;
129   Объявляет — FPropertyBindingDataView SourceDataView;
130   Если (PropertyBindingsOwner->GetBindingDataViewByID(Binding.GetSourcePath().GetStructID(), SourceDataView))
132     Вызывает Binding.GetMutableSourcePath().UpdateSegmentsFromValue(SourceDataView)
134   Объявляет — FPropertyBindingDataView TargetDataView;
135   Если (PropertyBindingsOwner->GetBindingDataViewByID(Binding.GetTargetPath().GetStructID(), TargetDataView))
137     Вызывает Binding.GetMutableTargetPath().UpdateSegmentsFromValue(TargetDataView)
```

<a id="sym-720659"></a>

## FPropertyBindingBindingCollection::HasBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 142 · function

```
bool FPropertyBindingBindingCollection::HasBinding(const FPropertyBindingPath & InTargetPath,ESearchMode InSearchMode) const
```

AST · строки 142–158

```
144 Если (InSearchMode == ESearchMode::Exact)
146   Возвращает HasBindingInternal([&InTargetPath](const FPropertyBindingBinding& Binding) { return Binding.GetTargetPath() == InTargetPath; })
151 Иначе
153   Возвращает HasBindingInternal([&InTargetPath](const FPropertyBindingBinding& Binding) { return Binding.GetTargetPath().Includes(InTargetPath); })
```

<a id="sym-720660"></a>

## FPropertyBindingBindingCollection::HasBinding::__anonb057974b0502

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 147 · function

```
FPropertyBindingBindingCollection::HasBinding::__anonb057974b0502(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [&InTargetPath]
148 Возвращает Binding.GetTargetPath() == InTargetPath
```

<a id="sym-720661"></a>

## FPropertyBindingBindingCollection::HasBinding::__anonb057974b0602

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 154 · function

```
FPropertyBindingBindingCollection::HasBinding::__anonb057974b0602(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&InTargetPath]
155 Возвращает Binding.GetTargetPath().Includes(InTargetPath)
```

<a id="sym-720662"></a>

## FPropertyBindingBindingCollection::FindBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 160 · function

```
const FPropertyBindingBinding * FPropertyBindingBindingCollection::FindBinding(const FPropertyBindingPath & InTargetPath,ESearchMode InSearchMode) const
```

AST · строки 160–176

```
162 Если (InSearchMode == ESearchMode::Exact)
164   Возвращает FindBindingInternal([&InTargetPath](const FPropertyBindingBinding& Binding) { return Binding.GetTargetPath() == InTargetPath; })
169 Иначе
171   Возвращает FindBindingInternal([&InTargetPath](const FPropertyBindingBinding& Binding) { return Binding.GetTargetPath().Includes(InTargetPath); })
```

<a id="sym-720663"></a>

## FPropertyBindingBindingCollection::FindBinding::__anonb057974b0702

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 165 · function

```
FPropertyBindingBindingCollection::FindBinding::__anonb057974b0702(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [&InTargetPath]
166 Возвращает Binding.GetTargetPath() == InTargetPath
```

<a id="sym-720664"></a>

## FPropertyBindingBindingCollection::FindBinding::__anonb057974b0802

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 172 · function

```
FPropertyBindingBindingCollection::FindBinding::__anonb057974b0802(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&InTargetPath]
173 Возвращает Binding.GetTargetPath().Includes(InTargetPath)
```

<a id="sym-720665"></a>

## FPropertyBindingBindingCollection::GetBindingSource

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 178 · function

```
const FPropertyBindingPath * FPropertyBindingBindingCollection::GetBindingSource(const FPropertyBindingPath & InTargetPath) const
```

AST · строки 178–185

```
180 Объявляет — const FPropertyBindingBinding* Binding = FindBindingInternal([&InTargetPath](const FPropertyBindingBinding& Binding) { return Binding.GetTargetPath() == InTargetPath; });
184 Возвращает Binding ? &Binding->GetSourcePath() : nullptr
```

<a id="sym-720666"></a>

## FPropertyBindingBindingCollection::GetBindingSource::__anonb057974b0902

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 181 · function

```
FPropertyBindingBindingCollection::GetBindingSource::__anonb057974b0902(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [&InTargetPath]
182 Возвращает Binding.GetTargetPath() == InTargetPath
```

<a id="sym-720667"></a>

## FPropertyBindingBindingCollection::GetBindingsFor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 187 · function

```
void FPropertyBindingBindingCollection::GetBindingsFor(const FGuid InStructID,TArray<const FPropertyBindingBinding * > & OutBindings) const
```

AST · строки 187–196

```
189 Вызывает ForEachBinding([&OutBindings, &InStructID](const FPropertyBindingBinding& Binding) { if (Binding.GetSourcePath().GetStructID().IsValid() && Binding.GetTargetPath().GetStructID() == InStructID) { OutBindings.Add(&Binding); } })
```

<a id="sym-720668"></a>

## FPropertyBindingBindingCollection::GetBindingsFor::__anonb057974b0a02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 190 · function

```
FPropertyBindingBindingCollection::GetBindingsFor::__anonb057974b0a02(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [&OutBindings, &InStructID]
191 Если (Binding.GetSourcePath().GetStructID().IsValid() && Binding.GetTargetPath().GetStructID() == InStructID)
193   Вызывает OutBindings.Add(&Binding)
```

<a id="sym-720669"></a>

## FPropertyBindingBindingCollection::RemoveInvalidBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 198 · function

```
void FPropertyBindingBindingCollection::RemoveInvalidBindings(const TMap<FGuid,const FPropertyBindingDataView> & InValidStructs,EInvalidBindingCriteria InCriteria)
```

AST · строки 198–335

```
200 Объявляет — const UObject* LogOwner = GetLogOwner();
202 Вызывает RemoveBindingsInternal([LogOwner, InValidStructs, InCriteria](const FPropertyBindingBinding& Binding) { constexpr bool bHandleRedirects = true; { const FPropertyBindingDataView* SourceValue = InValidStructs.Find(Binding.GetSourcePath().GetStructID()); if (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveMissingSourceStruct) && (!SourceValue || !SourceValue->IsValid())) { return true; } if (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveFailedToResolveSourcePath) && SourceValue && SourceValue->IsValid()) { FString Error; TArray<FPropertyBindingPathIndirection> Indirections; if (!Binding.GetSourcePath().ResolveIndirectionsWithValue(*SourceValue, Indirections, &Error, bHandleRedirects)) { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because source path '%s' cannot be resolved: %s"), *GetPathNameSafe(LogOwner), *Binding.GetSourcePath().ToString(), *Error); // Remove return true; } } } { const FPropertyBindingDataView* TargetValue = InValidStructs.Find(Binding.GetTargetPath().GetStructID()); if (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveMissingTargetStruct) &&(!TargetValue || !TargetValue->IsValid())) { return true; } if (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveFailedToResolveTargetPath) && TargetValue && TargetValue->IsValid()) { // Target path should always have at least one segment (copy bind directly on a target struct/object is not allowed). if (Binding.GetTargetPath().IsPathEmpty()) { return true; } FString Error; TArray<FPropertyBindingPathIndirection> Indirections; if (!Binding.GetTargetPath().ResolveIndirectionsWithValue(*TargetValue, Indirections, &Error, bHandleRedirects)) { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because target path '%s' cannot be resolved: %s"), *GetPathNameSafe(LogOwner), *Binding.GetTargetPath().ToString(), *Error); // Remove return true; } } } return false; })
259 Объявляет — auto LogRemoveIdenticalOrIncludedBinding = [LogOwner](const FPropertyBindingPath& InTargetBindingPathToRemove, const FPropertyBindingPath& InTargetBindingPathToRetain) { if (InTargetBindingPathToRemove == InTargetBindingPathToRetain) { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because target path '%s' already has a binding"), *GetPathNameSafe(LogOwner),*InTargetBindingPathToRemove.ToString()); } else { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because target path '%s' is under another target path '%s'"), *GetPathNameSafe(LogOwner), *InTargetBindingPathToRemove.ToString(), *InTargetBindingPathToRetain.ToString()); } };
273 Объявляет — TMap<FGuid, const FPropertyBindingDataView>::TConstIterator MapIt = InValidStructs.CreateConstIterator();
274 Цикл с условием — while (MapIt)
276   Объявляет — TArray<const FPropertyBindingBinding*> StructBindings;
277   Вызывает GetBindingsFor(MapIt.Key(), StructBindings)
279   Объявляет — TArray<FPropertyBindingPath, TInlineAllocator<4>> BindingPathsToRemove;
281   Цикл — for (int32 Idx = 0; Idx < StructBindings.Num(); )
283     Объявляет — const FPropertyBindingPath& CurrentBindingTargetPath = StructBindings[Idx]->GetTargetPath();
284     Объявляет — bool bCurrentBindingRemoved = false;
286     Цикл — for (int32 OtherIdx = Idx + 1; OtherIdx < StructBindings.Num(); )
288       Объявляет — const FPropertyBindingPath& BindingToCompareTargetPath = StructBindings[OtherIdx]->GetTargetPath();
291       Если (BindingToCompareTargetPath.Includes(CurrentBindingTargetPath))
293         Вызывает LogRemoveIdenticalOrIncludedBinding(BindingToCompareTargetPath, CurrentBindingTargetPath)
295         Вызывает BindingPathsToRemove.Add(BindingToCompareTargetPath)
296         Вызывает StructBindings.RemoveAtSwap(OtherIdx)
298         Переходит к следующей итерации — continue;
301       Если (CurrentBindingTargetPath.Includes(BindingToCompareTargetPath))
303         Вызывает LogRemoveIdenticalOrIncludedBinding(CurrentBindingTargetPath, BindingToCompareTargetPath)
305         Вызывает BindingPathsToRemove.Add(CurrentBindingTargetPath)
306         Вызывает StructBindings.RemoveAtSwap(Idx)
308         Записывает в bCurrentBindingRemoved значение true
309         Выходит из ближайшего цикла или switch — break;
312       Операция — ++OtherIdx
315     Если (!bCurrentBindingRemoved)
317       Операция — ++Idx
321   Вызывает RemoveBindingsInternal([&BindingPathsToRemove](FPropertyBindingBinding& InBinding) { int32 FoundIndex = BindingPathsToRemove.Find(InBinding.GetTargetPath()); if (FoundIndex == INDEX_NONE) { return false; } BindingPathsToRemove.RemoveAtSwap(FoundIndex); return true; })
333   Операция — ++MapIt
```

<a id="sym-720670"></a>

## FPropertyBindingBindingCollection::RemoveInvalidBindings::__anonb057974b0b02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 203 · function

```
FPropertyBindingBindingCollection::RemoveInvalidBindings::__anonb057974b0b02(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 203–257

```
202 Захват лямбды — [LogOwner, InValidStructs, InCriteria]
204 Объявляет — constexpr bool bHandleRedirects = true;
207 Объявляет — const FPropertyBindingDataView* SourceValue = InValidStructs.Find(Binding.GetSourcePath().GetStructID());
208 Если (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveMissingSourceStruct) && (!SourceValue || !SourceValue->IsValid()))
210   Возвращает true
213 Если (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveFailedToResolveSourcePath) && SourceValue && SourceValue->IsValid())
215   Объявляет — FString Error;
216   Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
217   Если (!Binding.GetSourcePath().ResolveIndirectionsWithValue(*SourceValue, Indirections, &Error, bHandleRedirects))
219     Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because source path '%s' cannot be resolved: %s"), *GetPathNameSafe(LogOwner), *Binding.GetSourcePath().ToString(), *Error)
223     Возвращает true
229 Объявляет — const FPropertyBindingDataView* TargetValue = InValidStructs.Find(Binding.GetTargetPath().GetStructID());
230 Если (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveMissingTargetStruct) &&(!TargetValue || !TargetValue->IsValid()))
232   Возвращает true
235 Если (EnumHasAnyFlags(InCriteria, EInvalidBindingCriteria::RemoveFailedToResolveTargetPath) && TargetValue && TargetValue->IsValid())
238   Если (Binding.GetTargetPath().IsPathEmpty())
240     Возвращает true
243   Объявляет — FString Error;
244   Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
245   Если (!Binding.GetTargetPath().ResolveIndirectionsWithValue(*TargetValue, Indirections, &Error, bHandleRedirects))
247     Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because target path '%s' cannot be resolved: %s"), *GetPathNameSafe(LogOwner), *Binding.GetTargetPath().ToString(), *Error)
251     Возвращает true
256 Возвращает false
```

<a id="sym-720671"></a>

## FPropertyBindingBindingCollection::RemoveInvalidBindings::__anonb057974b0c02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 260 · function

```
FPropertyBindingBindingCollection::RemoveInvalidBindings::__anonb057974b0c02(const FPropertyBindingPath& InTargetBindingPathToRemove, const FPropertyBindingPath& InTargetBindingPathToRetain)
```

Лямбда AST · строки 260–271

```
259 Захват лямбды — [LogOwner]
261 Если (InTargetBindingPathToRemove == InTargetBindingPathToRetain)
263   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because target path '%s' already has a binding"), *GetPathNameSafe(LogOwner),*InTargetBindingPathToRemove.ToString())
266 Иначе
268   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("Removing binding from '%s' because target path '%s' is under another target path '%s'"), *GetPathNameSafe(LogOwner), *InTargetBindingPathToRemove.ToString(), *InTargetBindingPathToRetain.ToString())
```

<a id="sym-720672"></a>

## FPropertyBindingBindingCollection::RemoveInvalidBindings::__anonb057974b0d02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 322 · function

```
FPropertyBindingBindingCollection::RemoveInvalidBindings::__anonb057974b0d02(FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 322–331

```
321 Захват лямбды — [&BindingPathsToRemove]
323 Объявляет — int32 FoundIndex = BindingPathsToRemove.Find(InBinding.GetTargetPath());
324 Если (FoundIndex == INDEX_NONE)
326   Возвращает false
329 Вызывает BindingPathsToRemove.RemoveAtSwap(FoundIndex)
330 Возвращает true
```

<a id="sym-720673"></a>

## FPropertyBindingBindingCollection::Reset

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 338 · function

```
void FPropertyBindingBindingCollection::Reset()
```

AST · строки 338–347

```
340 Вызывает CopyBatches.Reset()
341 Вызывает PropertyCopies.Reset()
342 Вызывает PropertyIndirections.Reset()
344 Записывает в bBindingsResolved значение false
346 Вызывает OnReset()
```

<a id="sym-720674"></a>

## FPropertyBindingBindingCollection::ResolvePaths

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 349 · function

```
bool FPropertyBindingBindingCollection::ResolvePaths()
```

AST с фрагментами · строки 349–463

```
351 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPropertyBindingBindingCollection::ResolvePaths)
353 Вызывает PropertyIndirections.Reset()
354 Вызывает PropertyCopies.SetNum(GetNumBindings())
356 Записывает в bBindingsResolved значение true
358 Объявляет — bool bResult = true;
360 Перебор — for (const FPropertyBindingCopyInfoBatch& Batch : CopyBatches)
362   Вызывает ForEachBinding(Batch.BindingsBegin, Batch.BindingsEnd, [&bResult, &Batch, this, LogOwner = GetLogOwner()](const FPropertyBindingBinding& Binding, const int32 BindingIndex) { FPropertyBindingCopyInfo& Copy = PropertyCopies[BindingIndex]; Copy.SourceDataHandle = Binding.GetSourceDataHandleStruct(); if (!Copy.SourceDataHandle.IsValid()) { PROPERTY_BINDINGS_LOG(LogOwner, Error , TEXT("ResolvePaths failed: Invalid source struct for property binding '%s'."), *Binding.GetSourcePath().ToString()); Copy.Type = EPropertyCopyType::None; bBindingsResolved = false; bResult = false; return; } const FPropertyBindingBindableStructDescriptor* SourceDesc = GetBindableStructDescriptorFromHandle(Copy.SourceDataHandle); if (!SourceDesc) { PROPERTY_BINDINGS_LOG(LogOwner, Error , TEXT("ResolvePaths failed: Could not find bindable struct descriptor for path '%s'."), *Binding.GetSourcePath().ToString()); Copy.Type = EPropertyCopyType::None; bBindingsResolved = false; bResult = false; return; } const UStruct* SourceStruct = SourceDesc->Struct; const UStruct* TargetStruct = Batch.TargetStruct.Get().Struct; if (!SourceStruct || !TargetStruct) { PROPERTY_BINDINGS_CLOG(!SourceStruct, LogOwner, Error , TEXT("ResolvePaths failed: Could not find source struct for descriptor '%s'."), *SourceDesc->ToString()); PROPERTY_BINDINGS_CLOG(!TargetStruct, LogOwner,Error , TEXT("ResolvePaths failed: Could not find target struct for descriptor '%s'."), *Batch.TargetStruct.Get().ToString()); Copy.Type = EPropertyCopyType::None; bBindingsResolved = false; bResult = false; return; } Copy.SourceStructType = SourceStruct; // Resolve paths and validate the copy. Stops on first failure. bool bSuccess = true; FPropertyBindingDataView SourceDataView(SourceStruct, nullptr); FPropertyBindingDataView TargetDataView(TargetStruct, nullptr); if (IPropertyBindingBindingCollectionOwner* BindingsOwnerInterface = GetBindingsOwner()) { if (!BindingsOwnerInterface->GetBindingDataView(Binding, IPropertyBindingBindingCollectionOwner::EBindingSide::Source, SourceDataView)) { PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not retrieve source data view for '%s'."), *Binding.ToString()); bSuccess = false; } if (!BindingsOwnerInterface->GetBindingDataView(Binding, IPropertyBindingBindingCollectionOwner::EBindingSide::Target, TargetDataView)) { PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not retrieve target data view for '%s'."), *Binding.ToString()); bSuccess = false; } } FPropertyBindingPathIndirection SourceLeafIndirection; FPropertyBindingPathIndirection TargetLeafIndirection; if (!ResolvePath(SourceDataView, Binding.GetSourcePath(), Copy.SourceIndirection, SourceLeafIndirection)) { PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not resolve source path '%s'."), *Binding.GetSourcePath().ToString()); bSuccess = false; } if (!ResolvePath(TargetDataView, Binding.GetTargetPath(), Copy.TargetIndirection, TargetLeafIndirection)) { PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not resolve target path '%s'."), *Binding.GetTargetPath().ToString()); bSuccess = false; } if (!ResolveBindingCopyInfo(Binding, SourceLeafIndirection, TargetLeafIndirection, Copy)) { PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not resolve copy info.")); bSuccess = false; } if (!bSuccess) { // Resolving or validating failed, make the copy a nop. Copy.Type = EPropertyCopyType::None; bResult = false; } else { PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("ResolvePaths succeeded for '%s'."), *Binding.ToString()); } })
457 Если (!OnResolvingPaths())
459   Записывает в bResult значение false
462 Возвращает bResult
```

<a id="sym-720675"></a>

## FPropertyBindingBindingCollection::ResolvePaths::__anonb057974b0e02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 363 · function

```
FPropertyBindingBindingCollection::ResolvePaths::__anonb057974b0e02(const FPropertyBindingBinding& Binding, const int32 BindingIndex)
```

Лямбда AST · строки 363–454

```
362 Захват лямбды — [&bResult, &Batch, this, LogOwner = GetLogOwner()]
364 Объявляет — FPropertyBindingCopyInfo& Copy = PropertyCopies[BindingIndex];
365 Записывает в Copy.SourceDataHandle значение Binding.GetSourceDataHandleStruct()
367 Если (!Copy.SourceDataHandle.IsValid())
369   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error , TEXT("ResolvePaths failed: Invalid source struct for property binding '%s'."), *Binding.GetSourcePath().ToString())
371   Записывает в Copy.Type значение EPropertyCopyType::None
372   Записывает в bBindingsResolved значение false
373   Записывает в bResult значение false
374   Завершает вызов без значения
377 Объявляет — const FPropertyBindingBindableStructDescriptor* SourceDesc = GetBindableStructDescriptorFromHandle(Copy.SourceDataHandle);
378 Если (!SourceDesc)
380   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error , TEXT("ResolvePaths failed: Could not find bindable struct descriptor for path '%s'."), *Binding.GetSourcePath().ToString())
382   Записывает в Copy.Type значение EPropertyCopyType::None
383   Записывает в bBindingsResolved значение false
384   Записывает в bResult значение false
385   Завершает вызов без значения
388 Объявляет — const UStruct* SourceStruct = SourceDesc->Struct;
389 Объявляет — const UStruct* TargetStruct = Batch.TargetStruct.Get().Struct;
390 Если (!SourceStruct || !TargetStruct)
392   Вызывает PROPERTY_BINDINGS_CLOG(!SourceStruct, LogOwner, Error , TEXT("ResolvePaths failed: Could not find source struct for descriptor '%s'."), *SourceDesc->ToString())
394   Вызывает PROPERTY_BINDINGS_CLOG(!TargetStruct, LogOwner,Error , TEXT("ResolvePaths failed: Could not find target struct for descriptor '%s'."), *Batch.TargetStruct.Get().ToString())
396   Записывает в Copy.Type значение EPropertyCopyType::None
397   Записывает в bBindingsResolved значение false
398   Записывает в bResult значение false
399   Завершает вызов без значения
402 Записывает в Copy.SourceStructType значение SourceStruct
405 Объявляет — bool bSuccess = true;
406 Объявляет — FPropertyBindingDataView SourceDataView(SourceStruct, nullptr);
407 Объявляет — FPropertyBindingDataView TargetDataView(TargetStruct, nullptr);
409 Если (IPropertyBindingBindingCollectionOwner* BindingsOwnerInterface = GetBindingsOwner())
411   Если (!BindingsOwnerInterface->GetBindingDataView(Binding, IPropertyBindingBindingCollectionOwner::EBindingSide::Source, SourceDataView))
413     Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not retrieve source data view for '%s'."), *Binding.ToString())
414     Записывает в bSuccess значение false
416   Если (!BindingsOwnerInterface->GetBindingDataView(Binding, IPropertyBindingBindingCollectionOwner::EBindingSide::Target, TargetDataView))
418     Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not retrieve target data view for '%s'."), *Binding.ToString())
419     Записывает в bSuccess значение false
423 Объявляет — FPropertyBindingPathIndirection SourceLeafIndirection;
424 Объявляет — FPropertyBindingPathIndirection TargetLeafIndirection;
426 Если (!ResolvePath(SourceDataView, Binding.GetSourcePath(), Copy.SourceIndirection, SourceLeafIndirection))
428   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not resolve source path '%s'."), *Binding.GetSourcePath().ToString())
429   Записывает в bSuccess значение false
432 Если (!ResolvePath(TargetDataView, Binding.GetTargetPath(), Copy.TargetIndirection, TargetLeafIndirection))
434   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not resolve target path '%s'."), *Binding.GetTargetPath().ToString())
435   Записывает в bSuccess значение false
438 Если (!ResolveBindingCopyInfo(Binding, SourceLeafIndirection, TargetLeafIndirection, Copy))
440   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Error, TEXT("ResolvePaths failed: Could not resolve copy info."))
441   Записывает в bSuccess значение false
444 Если (!bSuccess)
447   Записывает в Copy.Type значение EPropertyCopyType::None
448   Записывает в bResult значение false
450 Иначе
452   Вызывает PROPERTY_BINDINGS_LOG(LogOwner, Log, TEXT("ResolvePaths succeeded for '%s'."), *Binding.ToString())
```

<a id="sym-720676"></a>

## FPropertyBindingBindingCollection::ResolvePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 465 · function

```
bool FPropertyBindingBindingCollection::ResolvePath(const UStruct * Struct,const FPropertyBindingPath & Path,FPropertyBindingPropertyIndirection & OutFirstIndirection,FPropertyBindingPathIndirection & OutLeafIndirection)
```

Возвращает результат ResolvePath с аргументами FPropertyBindingDataView{Struct, nullptr}, Path, OutFirstIndirection, OutLeafIndirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–469

```
468 Возвращает ResolvePath(FPropertyBindingDataView{Struct, nullptr}, Path, OutFirstIndirection, OutLeafIndirection)
```

<a id="sym-720677"></a>

## FPropertyBindingBindingCollection::ResolvePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 471 · function

```
bool FPropertyBindingBindingCollection::ResolvePath(const FPropertyBindingDataView DataView,const FPropertyBindingPath & Path,FPropertyBindingPropertyIndirection & OutFirstIndirection,FPropertyBindingPathIndirection & OutLeafIndirection)
```

AST · строки 471–621

```
474 Если (DataView.GetStruct() == nullptr)
476   Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Error, TEXT("%hs: '%s' Invalid source data view."), __FUNCTION__, *Path.ToString())
477   Возвращает false
480 Объявляет — FString Error;
481 Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> PathIndirections;
482 Если (!Path.ResolveIndirectionsWithValue(DataView, PathIndirections, &Error))
484   Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Error, TEXT("%hs: %s"), __FUNCTION__, *Error)
485   Возвращает false
488 Объявляет — TArray<FPropertyBindingPropertyIndirection, TInlineAllocator<16>> TempIndirections;
489 Перебор — for (FPropertyBindingPathIndirection& PathIndirection : PathIndirections)
491   Объявляет — FPropertyBindingPropertyIndirection& Indirection = TempIndirections.AddDefaulted_GetRef();
493   Вызывает check(PathIndirection.GetPropertyOffset() >= MIN_uint16 && PathIndirection.GetPropertyOffset() <= MAX_uint16)
495   Записывает в Indirection.Offset значение static_cast<uint16>(PathIndirection.GetPropertyOffset())
496   Записывает в Indirection.Type значение PathIndirection.GetAccessType()
498   Если (Indirection.Type == EPropertyBindingPropertyAccessType::IndexArray)
500     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PathIndirection.GetProperty()))
502       Записывает в Indirection.ArrayProperty значение ArrayProperty
503       Записывает в Indirection.ArrayIndex значение FPropertyBindingIndex16(PathIndirection.GetArrayIndex())
504       Если (!Indirection.ArrayIndex.IsValid())
506         Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Error, TEXT("%hs: Array index %d at '%s', is too large."), __FUNCTION__, PathIndirection.GetArrayIndex(), *Path.ToString(PathIndirection.GetPathSegmentIndex(), TEXT("<"), TEXT(">")))
508         Возвращает false
511     Иначе
513       Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Error, TEXT("%hs: Expect property '%s' to be array property."), __FUNCTION__, *Path.ToString(PathIndirection.GetPathSegmentIndex(), TEXT("<"), TEXT(">")))
515       Возвращает false
518   Иначе
518     Если (Indirection.Type == EPropertyBindingPropertyAccessType::StructInstance || Indirection.Type == EPropertyBindingPropertyAccessType::SharedStruct || Indirection.Type == EPropertyBindingPropertyAccessType::ObjectInstance || Indirection.Type == EPropertyBindingPropertyAccessType::StructInstanceContainer)
523       Если (PathIndirection.GetInstanceStruct())
525         Записывает в Indirection.InstanceStruct значение PathIndirection.GetInstanceStruct()
526         Записывает в Indirection.ArrayIndex значение FPropertyBindingIndex16(PathIndirection.GetArrayIndex())
528       Иначе
530         Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Error, TEXT("%hs: Expect instanced property access '%s' to have instance type specified."), __FUNCTION__, *Path.ToString(PathIndirection.GetPathSegmentIndex(), TEXT("<"), TEXT(">")))
532         Возвращает false
537 Если (TempIndirections.Num() > 0)
539   Цикл — for (int32 Index = 0; Index < TempIndirections.Num(); Index++)
541     Объявляет — FPropertyBindingPropertyIndirection& Indirection = TempIndirections[Index];
542     Если ((Index + 1) < TempIndirections.Num())
544       Объявляет — const FPropertyBindingPropertyIndirection& NextIndirection = TempIndirections[Index + 1];
545       Если (Indirection.Type == EPropertyBindingPropertyAccessType::Offset && NextIndirection.Type == EPropertyBindingPropertyAccessType::Offset)
549         Обновляет Indirection.Offset операцией += с NextIndirection.Offset
550         Вызывает TempIndirections.RemoveAt(Index + 1)
551         Операция — Index--
553       Иначе
553         Если (Indirection.Type == EPropertyBindingPropertyAccessType::IndexArray && NextIndirection.Type == EPropertyBindingPropertyAccessType::Offset && NextIndirection.Offset == 0)
558           Вызывает TempIndirections.RemoveAt(Index + 1)
559           Операция — Index--
561         Иначе
561           Если (Indirection.Type == EPropertyBindingPropertyAccessType::StructInstance && NextIndirection.Type == EPropertyBindingPropertyAccessType::Offset && NextIndirection.Offset == 0)
566             Вызывает TempIndirections.RemoveAt(Index + 1)
567             Операция — Index--
569           Иначе
569             Если (Indirection.Type == EPropertyBindingPropertyAccessType::SharedStruct && NextIndirection.Type == EPropertyBindingPropertyAccessType::Offset && NextIndirection.Offset == 0)
574               Вызывает TempIndirections.RemoveAt(Index + 1)
575               Операция — Index--
577             Иначе
577               Если (Indirection.Type == EPropertyBindingPropertyAccessType::StructInstanceContainer && NextIndirection.Type == EPropertyBindingPropertyAccessType::Offset && NextIndirection.Offset == 0)
582                 Вызывает TempIndirections.RemoveAt(Index + 1)
583                 Операция — Index--
585               Иначе
585                 Если ((Indirection.Type == EPropertyBindingPropertyAccessType::Object || Indirection.Type == EPropertyBindingPropertyAccessType::ObjectInstance) && NextIndirection.Type == EPropertyBindingPropertyAccessType::Offset && NextIndirection.Offset == 0)
591                   Вызывает TempIndirections.RemoveAt(Index + 1)
592                   Операция — Index--
597   Записывает в OutLeafIndirection значение PathIndirections.Last()
600   Записывает в OutFirstIndirection значение TempIndirections[0]
601   Объявляет — FPropertyBindingPropertyIndirection* PrevIndirection = &OutFirstIndirection;
602   Цикл — for (int32 Index = 1; Index < TempIndirections.Num(); Index++)
604     Объявляет — const int32 IndirectionIndex = PropertyIndirections.Num();
605     Записывает в PrevIndirection->NextIndex значение FPropertyBindingIndex16(IndirectionIndex)
606     Объявляет — FPropertyBindingPropertyIndirection& NewIndirection = PropertyIndirections.Add_GetRef(TempIndirections[Index]);
607     Записывает в PrevIndirection значение &NewIndirection
610 Иначе
614   Записывает в OutFirstIndirection.Offset значение 0
615   Записывает в OutFirstIndirection.Type значение EPropertyBindingPropertyAccessType::Offset
617   Записывает в OutLeafIndirection значение FPropertyBindingPathIndirection(DataView.GetStruct())
620 Возвращает true
```

<a id="sym-720678"></a>

## FPropertyBindingBindingCollection::ResolveCopyInfoBetweenIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 623 · function

```
bool FPropertyBindingBindingCollection::ResolveCopyInfoBetweenIndirections(const FPropertyBindingPathIndirection & InSourceIndirection,const FPropertyBindingPathIndirection & InTargetIndirection,FPropertyBindingCopyInfo & OutCopyInfo) const
```

AST · строки 623–915

```
627 Объявляет — const FProperty* SourceProperty = InSourceIndirection.GetProperty();
628 Объявляет — const UStruct* SourceStruct = InSourceIndirection.GetContainerStruct();
630 Объявляет — const FProperty* TargetProperty = InTargetIndirection.GetProperty();
631 Объявляет — const UStruct* TargetStruct = InTargetIndirection.GetContainerStruct();
633 Если (!SourceStruct || !TargetStruct)
635   Возвращает false
638 Записывает в OutCopyInfo.SourceLeafProperty значение InSourceIndirection.GetProperty()
639 Записывает в OutCopyInfo.TargetLeafProperty значение InTargetIndirection.GetProperty()
641 Записывает в OutCopyInfo.CopySize значение 0
642 Записывает в OutCopyInfo.Type значение EPropertyCopyType::None
645 Объявляет — const FProperty* CopySourceProperty = SourceProperty;
646 Объявляет — const UStruct* CopySourceStruct = InSourceIndirection.GetContainerStruct();
647 Объявляет — const FProperty* CopyTargetProperty = TargetProperty;
648 Объявляет — const UStruct* CopyTargetStruct = InTargetIndirection.GetContainerStruct();
649 Если (OutCopyInfo.bCopyFromTargetToSource)
651   Вызывает Swap(CopySourceProperty, CopyTargetProperty)
652   Вызывает Swap(CopySourceStruct, CopyTargetStruct)
655 Если (CopySourceProperty == nullptr)
658   Если (const FStructProperty* TargetStructProperty = CastField<FStructProperty>(CopyTargetProperty))
660     Если (TargetStructProperty->Struct == CopySourceStruct)
662       Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyStruct
663       Возвращает true
666   Иначе
666     Если (const FObjectPropertyBase* TargetObjectProperty = CastField<FObjectPropertyBase>(CopyTargetProperty))
668       Если (CopySourceStruct->IsChildOf(TargetObjectProperty->PropertyClass))
670         Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyObject
671         Возвращает true
675   Возвращает false
680 Если (PropertyReferenceStructType != nullptr && !OutCopyInfo.bCopyFromTargetToSource)
682   Если (const FStructProperty* TargetStructProperty = CastField<const FStructProperty>(CopyTargetProperty))
684     Если (TargetStructProperty->Struct == PropertyReferenceStructType)
686       Если (const FStructProperty* CopySourceStructProperty = CastField<const FStructProperty>(CopySourceProperty))
689         Если (CopySourceStructProperty->Struct != PropertyReferenceStructType)
691           Записывает в OutCopyInfo.Type значение EPropertyCopyType::StructReference
692           Возвращает true
699 Объявляет — UE::PropertyBinding::EPropertyCompatibility Compatibility = UE::PropertyBinding::GetPropertyCompatibility(CopySourceProperty, CopyTargetProperty);
701 Если (Compatibility == UE::PropertyBinding::EPropertyCompatibility::Promotable)
703   Объявляет — const FArrayProperty* CopyTargetArrayProperty = CastField<FArrayProperty>(CopyTargetProperty);
704   Объявляет — const FArrayProperty* CopySourceArrayProperty = CastField<FArrayProperty>(CopySourceProperty);
705   Если (CopyTargetArrayProperty && CopySourceArrayProperty)
707     Записывает в OutCopyInfo.bPromoteArrayCopy значение true
708     Записывает в CopyTargetProperty значение CopyTargetArrayProperty->Inner
709     Записывает в CopySourceProperty значение CopySourceArrayProperty->Inner
710     Записывает в Compatibility значение UE::PropertyBinding::GetPropertyCompatibility(CopySourceProperty, CopyTargetProperty)
715 Если (const FEnumProperty* EnumPropertyA = CastField<const FEnumProperty>(CopySourceProperty))
717   Записывает в CopySourceProperty значение EnumPropertyA->GetUnderlyingProperty()
720 Если (const FEnumProperty* EnumPropertyB = CastField<const FEnumProperty>(CopyTargetProperty))
722   Записывает в CopyTargetProperty значение EnumPropertyB->GetUnderlyingProperty()
725 Если (Compatibility == UE::PropertyBinding::EPropertyCompatibility::Compatible)
727   Если (CastField<FNameProperty>(CopyTargetProperty))
729     Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyName
730     Возвращает true
732   Иначе
732     Если (CastField<FBoolProperty>(CopyTargetProperty))
734       Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyBool
735       Возвращает true
737     Иначе
737       Если (CastField<FStructProperty>(CopyTargetProperty))
739         Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyStruct
740         Возвращает true
742       Иначе
742         Если (CastField<FObjectPropertyBase>(CopyTargetProperty))
744           Объявляет — const bool bBothAreSoftObjectProperty = CopySourceProperty->IsA<FSoftObjectProperty>() && CopyTargetProperty->IsA<FSoftObjectProperty>();
745           Объявляет — const bool bBothAreWeakObjectProperty = CopySourceProperty->IsA<FWeakObjectProperty>() && CopyTargetProperty->IsA<FWeakObjectProperty>();
746           Объявляет — const bool bBothAreLazyObjectProperty = CopySourceProperty->IsA<FLazyObjectProperty>() && CopyTargetProperty->IsA<FLazyObjectProperty>();
747           Если (bBothAreSoftObjectProperty || bBothAreWeakObjectProperty || bBothAreLazyObjectProperty)
751             Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyComplex
753           Иначе
755             Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyObject
757           Возвращает true
759         Иначе
759           Если (CastField<FArrayProperty>(CopyTargetProperty) && CopyTargetProperty->HasAnyPropertyFlags(CPF_EditFixedSize))
762             Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyFixedArray
763             Возвращает true
765           Иначе
765             Если (CopyTargetProperty->PropertyFlags & CPF_IsPlainOldData)
767               Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyPlain
768               Записывает в OutCopyInfo.CopySize значение CopySourceProperty->GetElementSize() * CopySourceProperty->ArrayDim
769               Возвращает true
771             Иначе
773               Записывает в OutCopyInfo.Type значение EPropertyCopyType::CopyComplex
774               Возвращает true
777 Иначе
777   Если (Compatibility == UE::PropertyBinding::EPropertyCompatibility::Promotable)
779     Если (CopySourceProperty->IsA<FBoolProperty>())
781       Если (CopyTargetProperty->IsA<FByteProperty>())
783         Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteBoolToByte
784         Возвращает true
786       Иначе
786         Если (CopyTargetProperty->IsA<FIntProperty>())
788           Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteBoolToInt32
789           Возвращает true
791         Иначе
791           Если (CopyTargetProperty->IsA<FUInt32Property>())
793             Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteBoolToUInt32
794             Возвращает true
796           Иначе
796             Если (CopyTargetProperty->IsA<FInt64Property>())
798               Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteBoolToInt64
799               Возвращает true
801             Иначе
801               Если (CopyTargetProperty->IsA<FFloatProperty>())
803                 Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteBoolToFloat
804                 Возвращает true
806               Иначе
806                 Если (CopyTargetProperty->IsA<FDoubleProperty>())
808                   Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteBoolToDouble
809                   Возвращает true
812     Иначе
812       Если (CopySourceProperty->IsA<FByteProperty>())
814         Если (CopyTargetProperty->IsA<FIntProperty>())
816           Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteByteToInt32
817           Возвращает true
819         Иначе
819           Если (CopyTargetProperty->IsA<FUInt32Property>())
821             Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteByteToUInt32
822             Возвращает true
824           Иначе
824             Если (CopyTargetProperty->IsA<FInt64Property>())
826               Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteByteToInt64
827               Возвращает true
829             Иначе
829               Если (CopyTargetProperty->IsA<FFloatProperty>())
831                 Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteByteToFloat
832                 Возвращает true
834               Иначе
834                 Если (CopyTargetProperty->IsA<FDoubleProperty>())
836                   Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteByteToDouble
837                   Возвращает true
840       Иначе
840         Если (CopySourceProperty->IsA<FIntProperty>())
842           Если (CopyTargetProperty->IsA<FInt64Property>())
844             Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteInt32ToInt64
845             Возвращает true
847           Иначе
847             Если (CopyTargetProperty->IsA<FFloatProperty>())
849               Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteInt32ToFloat
850               Возвращает true
852             Иначе
852               Если (CopyTargetProperty->IsA<FDoubleProperty>())
854                 Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteInt32ToDouble
855                 Возвращает true
858         Иначе
858           Если (CopySourceProperty->IsA<FUInt32Property>())
860             Если (CopyTargetProperty->IsA<FInt64Property>())
862               Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteUInt32ToInt64
863               Возвращает true
865             Иначе
865               Если (CopyTargetProperty->IsA<FFloatProperty>())
867                 Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteUInt32ToFloat
868                 Возвращает true
870               Иначе
870                 Если (CopyTargetProperty->IsA<FDoubleProperty>())
872                   Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteUInt32ToDouble
873                   Возвращает true
876           Иначе
876             Если (CopySourceProperty->IsA<FFloatProperty>())
878               Если (CopyTargetProperty->IsA<FIntProperty>())
880                 Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteFloatToInt32
881                 Возвращает true
883               Иначе
883                 Если (CopyTargetProperty->IsA<FInt64Property>())
885                   Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteFloatToInt64
886                   Возвращает true
888                 Иначе
888                   Если (CopyTargetProperty->IsA<FDoubleProperty>())
890                     Записывает в OutCopyInfo.Type значение EPropertyCopyType::PromoteFloatToDouble
891                     Возвращает true
894             Иначе
894               Если (CopySourceProperty->IsA<FDoubleProperty>())
896                 Если (CopyTargetProperty->IsA<FIntProperty>())
898                   Записывает в OutCopyInfo.Type значение EPropertyCopyType::DemoteDoubleToInt32
899                   Возвращает true
901                 Иначе
901                   Если (CopyTargetProperty->IsA<FInt64Property>())
903                     Записывает в OutCopyInfo.Type значение EPropertyCopyType::DemoteDoubleToInt64
904                     Возвращает true
906                   Иначе
906                     Если (CopyTargetProperty->IsA<FFloatProperty>())
908                       Записывает в OutCopyInfo.Type значение EPropertyCopyType::DemoteDoubleToFloat
909                       Возвращает true
914 Возвращает false
```

<a id="sym-720679"></a>

## FPropertyBindingBindingCollection::GetAddress

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 917 · function

```
uint8 * FPropertyBindingBindingCollection::GetAddress(FPropertyBindingDataView InStructView,const FPropertyBindingPropertyIndirection & FirstIndirection,const FProperty * LeafProperty) const
```

AST · строки 917–1050

```
919 Объявляет — uint8* Address = (uint8*)InStructView.GetMutableMemory();
920 Если (Address == nullptr)
923   Возвращает nullptr
926 Объявляет — const FPropertyBindingPropertyIndirection* Indirection = &FirstIndirection;
928 Цикл с условием — while (Indirection != nullptr && Address != nullptr)
930   Выбор ветви — switch (Indirection->Type)
932     Ветка EPropertyBindingPropertyAccessType::Offset
934       Записывает в Address значение Address + Indirection->Offset
935       Выходит из ближайшего цикла или switch — break;
937     Ветка EPropertyBindingPropertyAccessType::Object
939       Объявляет — UObject* Object = *reinterpret_cast<UObject**>(Address + Indirection->Offset);
940       Записывает в Address значение reinterpret_cast<uint8*>(Object)
941       Выходит из ближайшего цикла или switch — break;
943     Ветка EPropertyBindingPropertyAccessType::WeakObject
945       Объявляет — FWeakObjectPtr& WeakObjectPtr = *reinterpret_cast<FWeakObjectPtr*>(Address + Indirection->Offset);
946       Объявляет — UObject* Object = WeakObjectPtr.Get();
947       Записывает в Address значение reinterpret_cast<uint8*>(Object)
948       Выходит из ближайшего цикла или switch — break;
950     Ветка EPropertyBindingPropertyAccessType::SoftObject
952       Объявляет — FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<FSoftObjectPtr*>(Address + Indirection->Offset);
953       Объявляет — UObject* Object = SoftObjectPtr.Get();
954       Записывает в Address значение reinterpret_cast<uint8*>(Object)
955       Выходит из ближайшего цикла или switch — break;
957     Ветка EPropertyBindingPropertyAccessType::ObjectInstance
959       Вызывает check(Indirection->InstanceStruct)
960       Объявляет — UObject* Object = *reinterpret_cast<UObject**>(Address + Indirection->Offset);
961       Если (Object && Object->GetClass()->IsChildOf(Indirection->InstanceStruct))
964         Записывает в Address значение reinterpret_cast<uint8*>(Object)
966       Иначе
969         Возвращает nullptr
971       Выходит из ближайшего цикла или switch — break;
973     Ветка EPropertyBindingPropertyAccessType::StructInstance
975       Вызывает check(Indirection->InstanceStruct)
976       Объявляет — FInstancedStruct& InstancedStruct = *reinterpret_cast<FInstancedStruct*>(Address + Indirection->Offset);
977       Объявляет — const UScriptStruct* InstanceType = InstancedStruct.GetScriptStruct();
978       Если (InstanceType != nullptr && InstanceType->IsChildOf(Indirection->InstanceStruct))
981         Записывает в Address значение InstancedStruct.GetMutableMemory()
983       Иначе
986         Возвращает nullptr
988       Выходит из ближайшего цикла или switch — break;
990     Ветка EPropertyBindingPropertyAccessType::StructInstanceContainer
992       Вызывает check(Indirection->InstanceStruct)
993       Объявляет — FStructView StructView;
994       Объявляет — FInstancedStructContainer& InstancedStructContainer = *reinterpret_cast<FInstancedStructContainer*>(Address + Indirection->Offset);
995       Записывает в StructView значение InstancedStructContainer[Indirection->ArrayIndex.AsInt32()]
997       Если (StructView.IsValid() && StructView.GetScriptStruct()->IsChildOf(Indirection->InstanceStruct))
1000         Записывает в Address значение StructView.GetMemory()
1002       Иначе
1005         Возвращает nullptr
1007       Выходит из ближайшего цикла или switch — break;
1009     Ветка EPropertyBindingPropertyAccessType::SharedStruct
1011       Вызывает check(Indirection->InstanceStruct)
1012       Объявляет — FSharedStruct& SharedStruct = *reinterpret_cast<FSharedStruct*>(Address + Indirection->Offset);
1013       Объявляет — const UScriptStruct* InstanceType = SharedStruct.GetScriptStruct();
1014       Если (InstanceType != nullptr && InstanceType->IsChildOf(Indirection->InstanceStruct))
1017         Записывает в Address значение SharedStruct.GetMemory()
1019       Иначе
1022         Возвращает nullptr
1024       Выходит из ближайшего цикла или switch — break;
1026     Ветка EPropertyBindingPropertyAccessType::IndexArray
1028       Вызывает check(Indirection->ArrayProperty)
1029       Объявляет — FScriptArrayHelper Helper(Indirection->ArrayProperty, Address + Indirection->Offset);
1030       Если (Helper.IsValidIndex(Indirection->ArrayIndex.Get()))
1032         Записывает в Address значение Helper.GetRawPtr(Indirection->ArrayIndex.Get())
1034       Иначе
1037         Возвращает nullptr
1039       Выходит из ближайшего цикла или switch — break;
1041     Ветка default
1042       Вызывает ensureMsgf(false, TEXT("FStateTreePropertyBindings::GetAddress: Unhandled indirection type %s for '%s'"), *StaticEnum<EPropertyBindingPropertyAccessType>()->GetValueAsString(Indirection->Type), *LeafProperty->GetNameCPP())
1046   Записывает в Indirection значение Indirection->NextIndex.IsValid() ? &PropertyIndirections[Indirection->NextIndex.Get()] : nullptr
1049 Возвращает (uint8*)Address
```

<a id="sym-720680"></a>

## FPropertyBindingBindingCollection::PerformCopy

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1052 · function

```
bool FPropertyBindingBindingCollection::PerformCopy(const FPropertyBindingCopyInfo & Copy,uint8 * SourceAddress,uint8 * TargetAddress) const
```

AST · строки 1052–1250

```
1054 Объявляет — const FProperty* SourceLeafProperty = Copy.SourceLeafProperty;
1055 Объявляет — const FProperty* TargetLeafProperty = Copy.TargetLeafProperty;
1056 Если (Copy.bCopyFromTargetToSource)
1058   Вызывает Swap(SourceAddress, TargetAddress)
1059   Вызывает Swap(SourceLeafProperty, TargetLeafProperty)
1064 Если (SourceAddress == nullptr && Copy.Type != EPropertyCopyType::CopyObject)
1066   Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Verbose, TEXT("%hs skipped: invalid source address for copy type '%s'."), __FUNCTION__, *UEnum::GetValueAsString(Copy.Type))
1067   Возвращает false
1071 Если (TargetAddress == nullptr)
1073   Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Verbose, TEXT("%hs skipped: invalid target address for copy type '%s'."), __FUNCTION__, *UEnum::GetValueAsString(Copy.Type))
1074   Возвращает false
1077 Вызывает check(TargetLeafProperty)
1079 Объявляет — auto PerformCopyInternal = [Self = this, &Copy](const FProperty* SourceLeafProperty, uint8* SourceAddress, const FProperty* TargetLeafProperty, uint8* TargetAddress) { switch (Copy.Type) { case EPropertyCopyType::CopyPlain: FMemory::Memcpy(TargetAddress, SourceAddress, Copy.CopySize); break; case EPropertyCopyType::CopyComplex: TargetLeafProperty->CopyCompleteValue(TargetAddress, SourceAddress); break; case EPropertyCopyType::CopyBool: CastFieldChecked<const FBoolProperty>(TargetLeafProperty)->SetPropertyValue(TargetAddress, CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)); break; case EPropertyCopyType::CopyStruct: // If SourceProperty == nullptr (pointing to the struct source directly), the GetAddress() did the right thing and is pointing to the beginning of the struct. CastFieldChecked<const FStructProperty>(TargetLeafProperty)->Struct->CopyScriptStruct(TargetAddress, SourceAddress); break; case EPropertyCopyType::CopyObject: if (SourceLeafProperty == nullptr || SourceAddress == nullptr) { // Source is pointing at object directly. CastFieldChecked<const FObjectPropertyBase>(TargetLeafProperty)->SetObjectPropertyValue(TargetAddress, reinterpret_cast<UObject*>(SourceAddress)); } else { CastFieldChecked<const FObjectPropertyBase>(TargetLeafProperty)->SetObjectPropertyValue(TargetAddress, CastFieldChecked<const FObjectPropertyBase>(SourceLeafProperty)->GetObjectPropertyValue(SourceAddress)); } break; case EPropertyCopyType::CopyName: CastFieldChecked<const FNameProperty>(TargetLeafProperty)->SetPropertyValue(TargetAddress, CastFieldChecked<const FNameProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)); break; case EPropertyCopyType::CopyFixedArray: { // Copy into fixed sized array (EditFixedSize). Resizable arrays are copied as Complex, and regular fixed sizes arrays via the regular copies (dim specifies array size). const FArrayProperty* SourceArrayProperty = CastFieldChecked<const FArrayProperty>(SourceLeafProperty); const FArrayProperty* TargetArrayProperty = CastFieldChecked<const FArrayProperty>(TargetLeafProperty); FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, SourceAddress); FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, TargetAddress); const int32 MinSize = FMath::Min(SourceArrayHelper.Num(), TargetArrayHelper.Num()); for (int32 ElementIndex = 0; ElementIndex < MinSize; ++ElementIndex) { TargetArrayProperty->Inner->CopySingleValue(TargetArrayHelper.GetRawPtr(ElementIndex), SourceArrayHelper.GetRawPtr(ElementIndex)); } break; } case EPropertyCopyType::StructReference: { checkf(Self->PropertyReferenceCopyFunc, TEXT("Not expecting EPropertyCopyType::StructReference if copy functor was not provided")); const FStructProperty* SourceStructProperty = CastFieldChecked<const FStructProperty>(SourceLeafProperty); if (ensure(SourceStructProperty)) { Self->PropertyReferenceCopyFunc(*SourceStructProperty, SourceAddress, TargetAddress); } break; } // Bool promotions case EPropertyCopyType::PromoteBoolToByte: *reinterpret_cast<uint8*>(TargetAddress) = (uint8)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress); break; case EPropertyCopyType::PromoteBoolToInt32: *reinterpret_cast<int32*>(TargetAddress) = (int32)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress); break; case EPropertyCopyType::PromoteBoolToUInt32: *reinterpret_cast<uint32*>(TargetAddress) = (uint32)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress); break; case EPropertyCopyType::PromoteBoolToInt64: *reinterpret_cast<int64*>(TargetAddress) = (int64)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress); break; case EPropertyCopyType::PromoteBoolToFloat: *reinterpret_cast<float*>(TargetAddress) = (float)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress); break; case EPropertyCopyType::PromoteBoolToDouble: *reinterpret_cast<double*>(TargetAddress) = (double)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress); break; // Byte promotions case EPropertyCopyType::PromoteByteToInt32: *reinterpret_cast<int32*>(TargetAddress) = (int32)*reinterpret_cast<const uint8*>(SourceAddress); break; case EPropertyCopyType::PromoteByteToUInt32: *reinterpret_cast<uint32*>(TargetAddress) = (uint32)*reinterpret_cast<const uint8*>(SourceAddress); break; case EPropertyCopyType::PromoteByteToInt64: *reinterpret_cast<int64*>(TargetAddress) = (int64)*reinterpret_cast<const uint8*>(SourceAddress); break; case EPropertyCopyType::PromoteByteToFloat: *reinterpret_cast<float*>(TargetAddress) = (float)*reinterpret_cast<const uint8*>(SourceAddress); break; case EPropertyCopyType::PromoteByteToDouble: *reinterpret_cast<double*>(TargetAddress) = (double)*reinterpret_cast<const uint8*>(SourceAddress); break; // Int32 promotions case EPropertyCopyType::PromoteInt32ToInt64: *reinterpret_cast<int64*>(TargetAddress) = (int64)*reinterpret_cast<const int32*>(SourceAddress); break; case EPropertyCopyType::PromoteInt32ToFloat: *reinterpret_cast<float*>(TargetAddress) = (float)*reinterpret_cast<const int32*>(SourceAddress); break; case EPropertyCopyType::PromoteInt32ToDouble: *reinterpret_cast<double*>(TargetAddress) = (double)*reinterpret_cast<const int32*>(SourceAddress); break; // Uint32 promotions case EPropertyCopyType::PromoteUInt32ToInt64: *reinterpret_cast<int64*>(TargetAddress) = (int64)*reinterpret_cast<const uint32*>(SourceAddress); break; case EPropertyCopyType::PromoteUInt32ToFloat: *reinterpret_cast<float*>(TargetAddress) = (float)*reinterpret_cast<const uint32*>(SourceAddress); break; case EPropertyCopyType::PromoteUInt32ToDouble: *reinterpret_cast<double*>(TargetAddress) = (double)*reinterpret_cast<const uint32*>(SourceAddress); break; // Float promotions case EPropertyCopyType::PromoteFloatToInt32: *reinterpret_cast<int32*>(TargetAddress) = (int32)*reinterpret_cast<const float*>(SourceAddress); break; case EPropertyCopyType::PromoteFloatToInt64: *reinterpret_cast<int64*>(TargetAddress) = (int64)*reinterpret_cast<const float*>(SourceAddress); break; case EPropertyCopyType::PromoteFloatToDouble: *reinterpret_cast<double*>(TargetAddress) = (double)*reinterpret_cast<const float*>(SourceAddress); break; // Double promotions case EPropertyCopyType::DemoteDoubleToInt32: *reinterpret_cast<int32*>(TargetAddress) = (int32)*reinterpret_cast<const double*>(SourceAddress); break; case EPropertyCopyType::DemoteDoubleToInt64: *reinterpret_cast<int64*>(TargetAddress) = (int64)*reinterpret_cast<const double*>(SourceAddress); break; case EPropertyCopyType::DemoteDoubleToFloat: *reinterpret_cast<float*>(TargetAddress) = (float)*reinterpret_cast<const double*>(SourceAddress); break; default: ensureMsgf(false, TEXT("FStateTreePropertyBindings::PerformCopy: Unhandled copy type %s between '%s' and '%s'"), *StaticEnum<EPropertyCopyType>()->GetValueAsString(Copy.Type), *SourceLeafProperty->GetNameCPP(), *TargetLeafProperty->GetNameCPP()); break; } };
1223 Если (!Copy.bPromoteArrayCopy)
1225   Вызывает PerformCopyInternal(SourceLeafProperty, SourceAddress, TargetLeafProperty, TargetAddress)
1227 Иначе
1229   Объявляет — const FArrayProperty* SourceArrayProperty = CastFieldChecked<const FArrayProperty>(SourceLeafProperty);
1230   Объявляет — const FArrayProperty* TargetArrayProperty = CastFieldChecked<const FArrayProperty>(TargetLeafProperty);
1231   Объявляет — FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, SourceAddress);
1232   Объявляет — FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, TargetAddress);
1234   Объявляет — const int32 NumberOfElements = SourceArrayHelper.Num();
1235   Если (TargetArrayProperty->HasAnyPropertyFlags(CPF_EditFixedSize) && TargetArrayHelper.Num() != NumberOfElements)
1238     Вызывает PROPERTY_BINDINGS_LOG(GetLogOwner(), Verbose, TEXT("%hs skipped: the target array size do not match '%d'."), __FUNCTION__, NumberOfElements)
1239     Возвращает false
1242   Вызывает TargetArrayHelper.Resize(NumberOfElements)
1243   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex)
1245     Вызывает PerformCopyInternal(SourceArrayProperty->Inner, SourceArrayHelper.GetRawPtr(ElementIndex), TargetArrayProperty->Inner, TargetArrayHelper.GetRawPtr(ElementIndex))
1249 Возвращает true
```

<a id="sym-720681"></a>

## FPropertyBindingBindingCollection::PerformCopy::__anonb057974b0f02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1080 · function

```
FPropertyBindingBindingCollection::PerformCopy::__anonb057974b0f02(const FProperty* SourceLeafProperty, uint8* SourceAddress, const FProperty* TargetLeafProperty, uint8* TargetAddress)
```

Лямбда AST · строки 1080–1221

```
1079 Захват лямбды — [Self = this, &Copy]
1081 Выбор ветви — switch (Copy.Type)
1083   Ветка EPropertyCopyType::CopyPlain
1084     Вызывает FMemory::Memcpy(TargetAddress, SourceAddress, Copy.CopySize)
1085     Выходит из ближайшего цикла или switch — break;
1086   Ветка EPropertyCopyType::CopyComplex
1087     Вызывает TargetLeafProperty->CopyCompleteValue(TargetAddress, SourceAddress)
1088     Выходит из ближайшего цикла или switch — break;
1089   Ветка EPropertyCopyType::CopyBool
1090     Вызывает CastFieldChecked<const FBoolProperty>(TargetLeafProperty)->SetPropertyValue(TargetAddress, CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress))
1091     Выходит из ближайшего цикла или switch — break;
1092   Ветка EPropertyCopyType::CopyStruct
1094     Вызывает CastFieldChecked<const FStructProperty>(TargetLeafProperty)->Struct->CopyScriptStruct(TargetAddress, SourceAddress)
1095     Выходит из ближайшего цикла или switch — break;
1096   Ветка EPropertyCopyType::CopyObject
1097     Если (SourceLeafProperty == nullptr || SourceAddress == nullptr)
1100       Вызывает CastFieldChecked<const FObjectPropertyBase>(TargetLeafProperty)->SetObjectPropertyValue(TargetAddress, reinterpret_cast<UObject*>(SourceAddress))
1102     Иначе
1104       Вызывает CastFieldChecked<const FObjectPropertyBase>(TargetLeafProperty)->SetObjectPropertyValue(TargetAddress, CastFieldChecked<const FObjectPropertyBase>(SourceLeafProperty)->GetObjectPropertyValue(SourceAddress))
1106     Выходит из ближайшего цикла или switch — break;
1107   Ветка EPropertyCopyType::CopyName
1108     Вызывает CastFieldChecked<const FNameProperty>(TargetLeafProperty)->SetPropertyValue(TargetAddress, CastFieldChecked<const FNameProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress))
1109     Выходит из ближайшего цикла или switch — break;
1110   Ветка EPropertyCopyType::CopyFixedArray
1113     Объявляет — const FArrayProperty* SourceArrayProperty = CastFieldChecked<const FArrayProperty>(SourceLeafProperty);
1114     Объявляет — const FArrayProperty* TargetArrayProperty = CastFieldChecked<const FArrayProperty>(TargetLeafProperty);
1115     Объявляет — FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, SourceAddress);
1116     Объявляет — FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, TargetAddress);
1118     Объявляет — const int32 MinSize = FMath::Min(SourceArrayHelper.Num(), TargetArrayHelper.Num());
1119     Цикл — for (int32 ElementIndex = 0; ElementIndex < MinSize; ++ElementIndex)
1121       Вызывает TargetArrayProperty->Inner->CopySingleValue(TargetArrayHelper.GetRawPtr(ElementIndex), SourceArrayHelper.GetRawPtr(ElementIndex))
1123     Выходит из ближайшего цикла или switch — break;
1125   Ветка EPropertyCopyType::StructReference
1127     Вызывает checkf(Self->PropertyReferenceCopyFunc, TEXT("Not expecting EPropertyCopyType::StructReference if copy functor was not provided"))
1128     Объявляет — const FStructProperty* SourceStructProperty = CastFieldChecked<const FStructProperty>(SourceLeafProperty);
1129     Если (ensure(SourceStructProperty))
1131       Вызывает Self->PropertyReferenceCopyFunc(*SourceStructProperty, SourceAddress, TargetAddress)
1133     Выходит из ближайшего цикла или switch — break;
1136   Ветка EPropertyCopyType::PromoteBoolToByte
1137     Записывает в *reinterpret_cast<uint8*>(TargetAddress) значение (uint8)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)
1138     Выходит из ближайшего цикла или switch — break;
1139   Ветка EPropertyCopyType::PromoteBoolToInt32
1140     Записывает в *reinterpret_cast<int32*>(TargetAddress) значение (int32)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)
1141     Выходит из ближайшего цикла или switch — break;
1142   Ветка EPropertyCopyType::PromoteBoolToUInt32
1143     Записывает в *reinterpret_cast<uint32*>(TargetAddress) значение (uint32)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)
1144     Выходит из ближайшего цикла или switch — break;
1145   Ветка EPropertyCopyType::PromoteBoolToInt64
1146     Записывает в *reinterpret_cast<int64*>(TargetAddress) значение (int64)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)
1147     Выходит из ближайшего цикла или switch — break;
1148   Ветка EPropertyCopyType::PromoteBoolToFloat
1149     Записывает в *reinterpret_cast<float*>(TargetAddress) значение (float)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)
1150     Выходит из ближайшего цикла или switch — break;
1151   Ветка EPropertyCopyType::PromoteBoolToDouble
1152     Записывает в *reinterpret_cast<double*>(TargetAddress) значение (double)CastFieldChecked<const FBoolProperty>(SourceLeafProperty)->GetPropertyValue(SourceAddress)
1153     Выходит из ближайшего цикла или switch — break;
1156   Ветка EPropertyCopyType::PromoteByteToInt32
1157     Записывает в *reinterpret_cast<int32*>(TargetAddress) значение (int32)*reinterpret_cast<const uint8*>(SourceAddress)
1158     Выходит из ближайшего цикла или switch — break;
1159   Ветка EPropertyCopyType::PromoteByteToUInt32
1160     Записывает в *reinterpret_cast<uint32*>(TargetAddress) значение (uint32)*reinterpret_cast<const uint8*>(SourceAddress)
1161     Выходит из ближайшего цикла или switch — break;
1162   Ветка EPropertyCopyType::PromoteByteToInt64
1163     Записывает в *reinterpret_cast<int64*>(TargetAddress) значение (int64)*reinterpret_cast<const uint8*>(SourceAddress)
1164     Выходит из ближайшего цикла или switch — break;
1165   Ветка EPropertyCopyType::PromoteByteToFloat
1166     Записывает в *reinterpret_cast<float*>(TargetAddress) значение (float)*reinterpret_cast<const uint8*>(SourceAddress)
1167     Выходит из ближайшего цикла или switch — break;
1168   Ветка EPropertyCopyType::PromoteByteToDouble
1169     Записывает в *reinterpret_cast<double*>(TargetAddress) значение (double)*reinterpret_cast<const uint8*>(SourceAddress)
1170     Выходит из ближайшего цикла или switch — break;
1173   Ветка EPropertyCopyType::PromoteInt32ToInt64
1174     Записывает в *reinterpret_cast<int64*>(TargetAddress) значение (int64)*reinterpret_cast<const int32*>(SourceAddress)
1175     Выходит из ближайшего цикла или switch — break;
1176   Ветка EPropertyCopyType::PromoteInt32ToFloat
1177     Записывает в *reinterpret_cast<float*>(TargetAddress) значение (float)*reinterpret_cast<const int32*>(SourceAddress)
1178     Выходит из ближайшего цикла или switch — break;
1179   Ветка EPropertyCopyType::PromoteInt32ToDouble
1180     Записывает в *reinterpret_cast<double*>(TargetAddress) значение (double)*reinterpret_cast<const int32*>(SourceAddress)
1181     Выходит из ближайшего цикла или switch — break;
1184   Ветка EPropertyCopyType::PromoteUInt32ToInt64
1185     Записывает в *reinterpret_cast<int64*>(TargetAddress) значение (int64)*reinterpret_cast<const uint32*>(SourceAddress)
1186     Выходит из ближайшего цикла или switch — break;
1187   Ветка EPropertyCopyType::PromoteUInt32ToFloat
1188     Записывает в *reinterpret_cast<float*>(TargetAddress) значение (float)*reinterpret_cast<const uint32*>(SourceAddress)
1189     Выходит из ближайшего цикла или switch — break;
1190   Ветка EPropertyCopyType::PromoteUInt32ToDouble
1191     Записывает в *reinterpret_cast<double*>(TargetAddress) значение (double)*reinterpret_cast<const uint32*>(SourceAddress)
1192     Выходит из ближайшего цикла или switch — break;
1195   Ветка EPropertyCopyType::PromoteFloatToInt32
1196     Записывает в *reinterpret_cast<int32*>(TargetAddress) значение (int32)*reinterpret_cast<const float*>(SourceAddress)
1197     Выходит из ближайшего цикла или switch — break;
1198   Ветка EPropertyCopyType::PromoteFloatToInt64
1199     Записывает в *reinterpret_cast<int64*>(TargetAddress) значение (int64)*reinterpret_cast<const float*>(SourceAddress)
1200     Выходит из ближайшего цикла или switch — break;
1201   Ветка EPropertyCopyType::PromoteFloatToDouble
1202     Записывает в *reinterpret_cast<double*>(TargetAddress) значение (double)*reinterpret_cast<const float*>(SourceAddress)
1203     Выходит из ближайшего цикла или switch — break;
1206   Ветка EPropertyCopyType::DemoteDoubleToInt32
1207     Записывает в *reinterpret_cast<int32*>(TargetAddress) значение (int32)*reinterpret_cast<const double*>(SourceAddress)
1208     Выходит из ближайшего цикла или switch — break;
1209   Ветка EPropertyCopyType::DemoteDoubleToInt64
1210     Записывает в *reinterpret_cast<int64*>(TargetAddress) значение (int64)*reinterpret_cast<const double*>(SourceAddress)
1211     Выходит из ближайшего цикла или switch — break;
1212   Ветка EPropertyCopyType::DemoteDoubleToFloat
1213     Записывает в *reinterpret_cast<float*>(TargetAddress) значение (float)*reinterpret_cast<const double*>(SourceAddress)
1214     Выходит из ближайшего цикла или switch — break;
1216   Ветка default
1217     Вызывает ensureMsgf(false, TEXT("FStateTreePropertyBindings::PerformCopy: Unhandled copy type %s between '%s' and '%s'"), *StaticEnum<EPropertyCopyType>()->GetValueAsString(Copy.Type), *SourceLeafProperty->GetNameCPP(), *TargetLeafProperty->GetNameCPP())
1219     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-720682"></a>

## FPropertyBindingBindingCollection::CopyProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1252 · function

```
bool FPropertyBindingBindingCollection::CopyProperty(const FPropertyBindingCopyInfo & Copy,FPropertyBindingDataView SourceStructView,FPropertyBindingDataView TargetStructView) const
```

AST с фрагментами · строки 1252–1286

```
1254 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPropertyBindingBindingCollection::CopyProperty)
1257 Если (!ensureMsgf(bBindingsResolved, TEXT("Bindings must be resolved successfully before copying. See ResolvePaths()")))
1259   Возвращает false
1263 Если (Copy.Type == EPropertyCopyType::None)
1265   Возвращает true
1268 Объявляет — bool bResult = true;
1270 Если (SourceStructView.IsValid() && TargetStructView.IsValid())
1272   Вызывает check(SourceStructView.GetStruct() == Copy.SourceStructType || (SourceStructView.GetStruct() && SourceStructView.GetStruct()->IsChildOf(Copy.SourceStructType)))
1275   Объявляет — uint8* SourceAddress = GetAddress(SourceStructView, Copy.SourceIndirection, Copy.SourceLeafProperty);
1276   Объявляет — uint8* TargetAddress = GetAddress(TargetStructView, Copy.TargetIndirection, Copy.TargetLeafProperty);
1278   Возвращает PerformCopy(Copy, SourceAddress, TargetAddress)
1280 Иначе
1282   Записывает в bResult значение false
1285 Возвращает bResult
```

<a id="sym-720683"></a>

## FPropertyBindingBindingCollection::PerformResetObjects

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1288 · function

```
void FPropertyBindingBindingCollection::PerformResetObjects(const FPropertyBindingCopyInfo & Copy,uint8 * TargetAddress) const
```

AST · строки 1288–1342

```
1291 Вызывает check(Copy.TargetLeafProperty)
1292 Вызывает check(TargetAddress)
1294 Объявляет — auto PerformResetObjectsInternal = [Self = this, Type = Copy.Type](const FProperty* TargetLeafProperty, uint8* TargetAddress) { switch (Type) { case EPropertyCopyType::CopyComplex: TargetLeafProperty->ClearValue(TargetAddress); break; case EPropertyCopyType::CopyStruct: CastFieldChecked<const FStructProperty>(TargetLeafProperty)->Struct->ClearScriptStruct(TargetAddress); break; case EPropertyCopyType::CopyObject: CastFieldChecked<const FObjectPropertyBase>(TargetLeafProperty)->SetObjectPropertyValue(TargetAddress, nullptr); break; case EPropertyCopyType::StructReference: checkf(Self->PropertyReferenceResetFunc, TEXT("Not expecting EPropertyCopyType::StructReference if reset object functor was not provided")); Self->PropertyReferenceResetFunc(TargetAddress); break; case EPropertyCopyType::CopyFixedArray: { // Copy into fixed sized array (EditFixedSize). Resizable arrays are copied as Complex, and regular fixed sizes arrays via the regular copies (dim specifies array size). const FArrayProperty* TargetArrayProperty = CastFieldChecked<const FArrayProperty>(TargetLeafProperty); FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, TargetAddress); for (int32 ElementIndex = 0; ElementIndex < TargetArrayHelper.Num(); ++ElementIndex) { TargetArrayProperty->Inner->ClearValue(TargetArrayHelper.GetRawPtr(ElementIndex)); } break; } default: break; } };
1327 Если (!Copy.bPromoteArrayCopy)
1329   Вызывает PerformResetObjectsInternal(Copy.TargetLeafProperty, TargetAddress)
1331 Иначе
1333   Объявляет — const FArrayProperty* TargetArrayProperty = CastFieldChecked<const FArrayProperty>(Copy.TargetLeafProperty);
1334   Объявляет — FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, TargetAddress);
1335   Объявляет — const int32 NumberOfElements = TargetArrayHelper.Num();
1336   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumberOfElements; ++ElementIndex)
1338     Вызывает PerformResetObjectsInternal(TargetArrayProperty->Inner, TargetArrayHelper.GetRawPtr(ElementIndex))
```

<a id="sym-720684"></a>

## FPropertyBindingBindingCollection::PerformResetObjects::__anonb057974b1002

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1295 · function

```
FPropertyBindingBindingCollection::PerformResetObjects::__anonb057974b1002(const FProperty* TargetLeafProperty, uint8* TargetAddress)
```

Лямбда AST · строки 1295–1325

```
1294 Захват лямбды — [Self = this, Type = Copy.Type]
1296 Выбор ветви — switch (Type)
1298   Ветка EPropertyCopyType::CopyComplex
1299     Вызывает TargetLeafProperty->ClearValue(TargetAddress)
1300     Выходит из ближайшего цикла или switch — break;
1301   Ветка EPropertyCopyType::CopyStruct
1302     Вызывает CastFieldChecked<const FStructProperty>(TargetLeafProperty)->Struct->ClearScriptStruct(TargetAddress)
1303     Выходит из ближайшего цикла или switch — break;
1304   Ветка EPropertyCopyType::CopyObject
1305     Вызывает CastFieldChecked<const FObjectPropertyBase>(TargetLeafProperty)->SetObjectPropertyValue(TargetAddress, nullptr)
1306     Выходит из ближайшего цикла или switch — break;
1307   Ветка EPropertyCopyType::StructReference
1308     Вызывает checkf(Self->PropertyReferenceResetFunc, TEXT("Not expecting EPropertyCopyType::StructReference if reset object functor was not provided"))
1309     Вызывает Self->PropertyReferenceResetFunc(TargetAddress)
1310     Выходит из ближайшего цикла или switch — break;
1311   Ветка EPropertyCopyType::CopyFixedArray
1314     Объявляет — const FArrayProperty* TargetArrayProperty = CastFieldChecked<const FArrayProperty>(TargetLeafProperty);
1315     Объявляет — FScriptArrayHelper TargetArrayHelper(TargetArrayProperty, TargetAddress);
1316     Цикл — for (int32 ElementIndex = 0; ElementIndex < TargetArrayHelper.Num(); ++ElementIndex)
1318       Вызывает TargetArrayProperty->Inner->ClearValue(TargetArrayHelper.GetRawPtr(ElementIndex))
1320     Выходит из ближайшего цикла или switch — break;
1322   Ветка default
1323     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-720685"></a>

## FPropertyBindingBindingCollection::ResetObjects

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1344 · function

```
bool FPropertyBindingBindingCollection::ResetObjects(const FPropertyBindingIndex16 TargetBatchIndex,FPropertyBindingDataView TargetStructView) const
```

AST · строки 1344–1381

```
1347 Если (!ensureMsgf(bBindingsResolved, TEXT("Bindings must be resolved successfully before copying. See ResolvePaths()")))
1349   Возвращает false
1352 Если (!TargetBatchIndex.IsValid())
1354   Возвращает false
1357 Вызывает check(CopyBatches.IsValidIndex(TargetBatchIndex.Get()))
1358 Объявляет — const FPropertyBindingCopyInfoBatch& Batch = CopyBatches[TargetBatchIndex.Get()];
1360 Вызывает check(TargetStructView.IsValid())
1361 Вызывает check(TargetStructView.GetStruct() == Batch.TargetStruct.Get().Struct)
1363 Цикл — for (int32 i = Batch.BindingsBegin.Get(); i != Batch.BindingsEnd.Get(); i++)
1365   Объявляет — const FPropertyBindingCopyInfo& Copy = PropertyCopies[i];
1367   Если (Copy.Type == EPropertyCopyType::None)
1369     Переходит к следующей итерации — continue;
1374   Если (uint8* TargetAddress = GetAddress(TargetStructView, Copy.TargetIndirection, Copy.TargetLeafProperty))
1376     Вызывает PerformResetObjects(Copy, TargetAddress)
1380 Возвращает true
```

<a id="sym-720686"></a>

## FPropertyBindingBindingCollection::ContainsAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1383 · function

```
bool FPropertyBindingBindingCollection::ContainsAnyStruct(const TSet<const UStruct * > & InStructs) const
```

AST с фрагментами · строки 1383–1464

```
1386 Объявляет — bool bFoundInSourceStructs = false;
1387 Вызывает VisitSourceStructDescriptorInternal([&InStructs, &bFoundInSourceStructs](const FPropertyBindingBindableStructDescriptor& Descriptor) { if (InStructs.Contains(Descriptor.Struct)) { bFoundInSourceStructs = true; return EVisitResult::Break; } return EVisitResult::Continue; })
1397 Если (bFoundInSourceStructs)
1399   Возвращает true
1402 Перебор — for (const FPropertyBindingCopyInfoBatch& CopyBatch : CopyBatches)
1404   Если (InStructs.Contains(CopyBatch.TargetStruct.Get().Struct))
1406     Возвращает true
1412 Объявляет — bool bPathContainsStruct = false;
1414 Объявляет — TArray<const UStruct*> StructsArray;
1415 Вызывает StructsArray.Reserve(InStructs.Num())
1416 Вызывает Algo::Copy(InStructs, StructsArray, Algo::NoRef)
1418 Ветка препроцессора — #if WITH_EDITOR
1419   Если (const IPropertyBindingBindingCollectionOwner* BindingsOwnerPtr = GetBindingsOwner())
1421     Вызывает VisitBindings([&bPathContainsStruct, &BindingsOwnerPtr, &StructsArray](const FPropertyBindingBinding& Binding) { FPropertyBindingDataView SourceDataView; BindingsOwnerPtr->GetBindingDataViewByID(Binding.GetSourcePath().GetStructID(), SourceDataView); if (Binding.GetSourcePath().ContainsAnyStructWithValue(StructsArray, SourceDataView)) { bPathContainsStruct = true; return EVisitResult::Break; } FPropertyBindingDataView TargetDataView; BindingsOwnerPtr->GetBindingDataViewByID(Binding.GetTargetPath().GetStructID(), TargetDataView); if (Binding.GetTargetPath().ContainsAnyStructWithValue(StructsArray, TargetDataView)) { bPathContainsStruct = true; return EVisitResult::Break; } return EVisitResult::Continue; })
1442   Фрагмент с неоднозначным синтаксисом — else
1445 Вызывает VisitBindings([&bPathContainsStruct, &StructsArray](const FPropertyBindingBinding& Binding) { if (Binding.GetSourcePath().ContainsAnyStruct(StructsArray)) { bPathContainsStruct = true; return EVisitResult::Break; } if (Binding.GetTargetPath().ContainsAnyStruct(StructsArray)) { bPathContainsStruct = true; return EVisitResult::Break; } return EVisitResult::Continue; })
1463 Возвращает bPathContainsStruct
```

<a id="sym-720687"></a>

## FPropertyBindingBindingCollection::ContainsAnyStruct::__anonb057974b1102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1388 · function

```
FPropertyBindingBindingCollection::ContainsAnyStruct::__anonb057974b1102(const FPropertyBindingBindableStructDescriptor& Descriptor)
```

Лямбда AST · строки 1388–1395

```
1387 Захват лямбды — [&InStructs, &bFoundInSourceStructs]
1389 Если (InStructs.Contains(Descriptor.Struct))
1391   Записывает в bFoundInSourceStructs значение true
1392   Возвращает EVisitResult::Break
1394 Возвращает EVisitResult::Continue
```

<a id="sym-720688"></a>

## FPropertyBindingBindingCollection::ContainsAnyStruct::__anonb057974b1202

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1422 · function

```
FPropertyBindingBindingCollection::ContainsAnyStruct::__anonb057974b1202(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 1422–1440

```
1421 Захват лямбды — [&bPathContainsStruct, &BindingsOwnerPtr, &StructsArray]
1423 Объявляет — FPropertyBindingDataView SourceDataView;
1424 Вызывает BindingsOwnerPtr->GetBindingDataViewByID(Binding.GetSourcePath().GetStructID(), SourceDataView)
1425 Если (Binding.GetSourcePath().ContainsAnyStructWithValue(StructsArray, SourceDataView))
1427   Записывает в bPathContainsStruct значение true
1428   Возвращает EVisitResult::Break
1431 Объявляет — FPropertyBindingDataView TargetDataView;
1432 Вызывает BindingsOwnerPtr->GetBindingDataViewByID(Binding.GetTargetPath().GetStructID(), TargetDataView)
1433 Если (Binding.GetTargetPath().ContainsAnyStructWithValue(StructsArray, TargetDataView))
1435   Записывает в bPathContainsStruct значение true
1436   Возвращает EVisitResult::Break
1439 Возвращает EVisitResult::Continue
```

<a id="sym-720689"></a>

## FPropertyBindingBindingCollection::ContainsAnyStruct::__anonb057974b1302

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1446 · function

```
FPropertyBindingBindingCollection::ContainsAnyStruct::__anonb057974b1302(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 1446–1460

```
1445 Захват лямбды — [&bPathContainsStruct, &StructsArray]
1447 Если (Binding.GetSourcePath().ContainsAnyStruct(StructsArray))
1449   Записывает в bPathContainsStruct значение true
1450   Возвращает EVisitResult::Break
1453 Если (Binding.GetTargetPath().ContainsAnyStruct(StructsArray))
1455   Записывает в bPathContainsStruct значение true
1456   Возвращает EVisitResult::Break
1459 Возвращает EVisitResult::Continue
```

<a id="sym-720690"></a>

## FPropertyBindingBindingCollection::ResolveBindingCopyInfo

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1466 · function

```
bool FPropertyBindingBindingCollection::ResolveBindingCopyInfo(const FPropertyBindingBinding & InResolvedBinding,const FPropertyBindingPathIndirection & InBindingSourceLeafIndirection,const FPropertyBindingPathIndirection & InBindingTargetLeafIndirection,FPropertyBindingCopyInfo & OutCopyInfo)
```

Возвращает результат ResolveCopyInfoBetweenIndirections с аргументами InBindingSourceLeafIndirection, InBindingTargetLeafIndirection, OutCopyInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1466–1471

```
1470 Возвращает ResolveCopyInfoBetweenIndirections(InBindingSourceLeafIndirection, InBindingTargetLeafIndirection, OutCopyInfo)
```

<a id="sym-720691"></a>

## FPropertyBindingBindingCollection::DebugAsString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1474 · function

```
FString FPropertyBindingBindingCollection::DebugAsString() const
```

AST · строки 1474–1578

```
1476 Объявляет — TStringBuilder<0> DebugString;
1478 Вызывает DebugString.Appendf(TEXT("\nSourceStructs (%d)\n"), GetNumBindableStructDescriptors())
1479 Если (GetNumBindableStructDescriptors())
1481   Вызывает DebugString.Appendf(TEXT("  [ (Idx) | %-45s | % -80s ]\n"), TEXT("Type"), TEXT("DataSource"))
1482   Объявляет — int32 Index = 0;
1483   Вызывает VisitSourceStructDescriptorInternal([&Index, &DebugString](const FPropertyBindingBindableStructDescriptor& Descriptor) { DebugString.Appendf(TEXT("  | (%3d) | %-45s | % -80s |\n"), Index, *GetNameSafe(Descriptor.Struct), *Descriptor.ToString()); ++Index; return EVisitResult::Continue; })
1496 Вызывает DebugString.Appendf(TEXT("\nCopyBatches (%d)\n"), CopyBatches.Num())
1497 Если (CopyBatches.Num())
1499   Вызывает DebugString.Appendf(TEXT("  [ (Idx) | %-45s | %-80s | %-8s [%-5s:%-5s[ | %-8s [%-5s:%-5s[ ]\n"), TEXT("Target Type"), TEXT("Target Name"), TEXT("Bindings"), TEXT("Beg"), TEXT("End"), TEXT("ProFunc"), TEXT("Beg"), TEXT("End"))
1503   Цикл — for (int32 Index = 0; Index < CopyBatches.Num(); ++Index)
1505     Объявляет — const FPropertyBindingCopyInfoBatch& CopyBatch = CopyBatches[Index];
1506     Объявляет — const FPropertyBindingBindableStructDescriptor& Descriptor = CopyBatch.TargetStruct.Get();
1507     Вызывает DebugString.Appendf(TEXT("  | (%3d) | %-45s | %-80s | %8s [%5d:%-5d[ | %8s [%5d:%-5d[ |\n"), Index, Descriptor.Struct ? *Descriptor.Struct->GetName() : TEXT("null"), *Descriptor.ToString(), TEXT(""), CopyBatch.BindingsBegin.Get(), CopyBatch.BindingsEnd.Get(), TEXT(""), CopyBatch.PropertyFunctionsBegin.Get(), CopyBatch.PropertyFunctionsEnd.Get())
1517 Вызывает DebugString.Appendf(TEXT("\nPropertyPathBindings (%d)\n"), GetNumBindings())
1518 Если (GetNumBindings())
1520   Вызывает DebugString.Appendf(TEXT("  [ (Idx) | %-45s | %-45s | %-45s ]\n"), TEXT("Source"), TEXT("SrcPath"), TEXT("TargetPath"))
1522   Объявляет — int32 Index = 0;
1523   Вызывает ForEachBinding([&Index, &DebugString](const FPropertyBindingBinding& PropertyBinding) { DebugString.Appendf(TEXT("  | (%3d) | %-45s | %-45s |\n"), Index, *PropertyBinding.GetSourcePath().ToString(), *PropertyBinding.GetTargetPath().ToString()); ++Index; })
1534 Вызывает DebugString.Appendf(TEXT("\nPropertyCopies (%d)\n"), PropertyCopies.Num())
1535 Если (PropertyCopies.Num())
1537   Вызывает DebugString.Appendf(TEXT("  [ (Idx) | %-7s | %-4s | %-7s | %-10s | %-7s | %-4s | %-7s | %-10s | %-20s | %-4s ]\n"), TEXT("Src Idx"), TEXT("Off."), TEXT("Next"), TEXT("Type"), TEXT("Tgt Idx"), TEXT("Off."), TEXT("Next"), TEXT("Type"), TEXT("Copy Type"), TEXT("Size"))
1541   Цикл — for (int32 Index = 0; Index < PropertyCopies.Num(); ++Index)
1543     Объявляет — const FPropertyBindingCopyInfo& PropertyCopy = PropertyCopies[Index];
1544     Вызывает DebugString.Appendf(TEXT("  | (%3d) | %7d | %4d | %7d | %-10s | %7d | %4d | %7d | %-10s | %-20s | %4d |\n"), Index, PropertyCopy.SourceIndirection.ArrayIndex.Get(), PropertyCopy.SourceIndirection.Offset, PropertyCopy.SourceIndirection.NextIndex.Get(), *UEnum::GetDisplayValueAsText(PropertyCopy.SourceIndirection.Type).ToString(), PropertyCopy.TargetIndirection.ArrayIndex.Get(), PropertyCopy.TargetIndirection.Offset, PropertyCopy.TargetIndirection.NextIndex.Get(), *UEnum::GetDisplayValueAsText(PropertyCopy.TargetIndirection.Type).ToString(), *UEnum::GetDisplayValueAsText(PropertyCopy.Type).ToString(), PropertyCopy.CopySize)
1560 Вызывает DebugString.Appendf(TEXT("\nPropertyIndirections (%d)\n"), PropertyIndirections.Num())
1561 Если (PropertyIndirections.Num())
1563   Вызывает DebugString.Appendf(TEXT("[ (Idx) | %-4s | %-4s | %-4s | %-10s ] \n"), TEXT("Idx"), TEXT("Off."), TEXT("Next"), TEXT("Access Type"))
1565   Цикл — for (int32 Index = 0; Index < PropertyIndirections.Num(); ++Index)
1567     Объявляет — const FPropertyBindingPropertyIndirection& PropertyIndirection = PropertyIndirections[Index];
1568     Вызывает DebugString.Appendf(TEXT("  | (%3d) | %4d | %4d | %4d | %-10s |\n"), Index, PropertyIndirection.ArrayIndex.Get(), PropertyIndirection.Offset, PropertyIndirection.NextIndex.Get(), *UEnum::GetDisplayValueAsText(PropertyIndirection.Type).ToString())
1577 Возвращает FString(DebugString)
```

<a id="sym-720692"></a>

## FPropertyBindingBindingCollection::DebugAsString::__anonb057974b1402

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1484 · function

```
FPropertyBindingBindingCollection::DebugAsString::__anonb057974b1402(const FPropertyBindingBindableStructDescriptor& Descriptor)
```

Лямбда AST · строки 1484–1492

```
1483 Захват лямбды — [&Index, &DebugString]
1485 Вызывает DebugString.Appendf(TEXT("  | (%3d) | %-45s | % -80s |\n"), Index, *GetNameSafe(Descriptor.Struct), *Descriptor.ToString())
1490 Операция — ++Index
1491 Возвращает EVisitResult::Continue
```

<a id="sym-720693"></a>

## FPropertyBindingBindingCollection::DebugAsString::__anonb057974b1502

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollection.cpp, строка 1524 · function

```
FPropertyBindingBindingCollection::DebugAsString::__anonb057974b1502(const FPropertyBindingBinding& PropertyBinding)
```

Лямбда AST · строки 1524–1530

```
1523 Захват лямбды — [&Index, &DebugString]
1525 Вызывает DebugString.Appendf(TEXT("  | (%3d) | %-45s | %-45s |\n"), Index, *PropertyBinding.GetSourcePath().ToString(), *PropertyBinding.GetTargetPath().ToString())
1529 Операция — ++Index
```

<a id="sym-720694"></a>

## IPropertyBindingBindingCollectionOwner::OnPromotingToParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollectionOwner.cpp, строка 9 · function

```
void IPropertyBindingBindingCollectionOwner::OnPromotingToParameter(FPropertyBagPropertyDesc & PropertyDesc)
```

AST · строки 9–22

```
16 Записывает в PropertyDesc.MetaClass значение nullptr
17 Вызывает PropertyDesc.MetaData.RemoveAllSwap( [](const FPropertyBagPropertyDescMetaData& MetaData) { return !GetDefault<UPropertyBindingSettings>()->MetaDataToKeepWhenPromotingToParameter.Contains(MetaData.Key); })
```

<a id="sym-720695"></a>

## IPropertyBindingBindingCollectionOwner::OnPromotingToParameter::__anon365caf560102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingBindingCollectionOwner.cpp, строка 19 · function

```
IPropertyBindingBindingCollectionOwner::OnPromotingToParameter::__anon365caf560102(const FPropertyBagPropertyDescMetaData& MetaData)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Возвращает !GetDefault<UPropertyBindingSettings>()->MetaDataToKeepWhenPromotingToParameter.Contains(MetaData.Key)
```

<a id="sym-720696"></a>

## FPropertyBindingPath::FromString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 18 · function

```
bool FPropertyBindingPath::FromString(const FStringView InPath)
```

AST · строки 18–88

```
20 Вызывает Segments.Reset()
22 Если (InPath.IsEmpty())
24   Возвращает true
27 Объявляет — auto ParseSegment = [This = this](const FStringView Segment) { if (Segment.IsEmpty()) { return false; } int32 FirstBracket = INDEX_NONE; int32 LastBracket = INDEX_NONE; if (Segment.FindChar(TEXT('['), FirstBracket) && Segment.FindLastChar(TEXT(']'), LastBracket)) { const int32 NameStringLength = FirstBracket; const int32 IndexStringLength = LastBracket - FirstBracket - 1; if (NameStringLength < 1 || IndexStringLength <= 0) { return false; } const FStringView NameString = Segment.Left(FirstBracket); const FStringView IndexString = Segment.Mid(FirstBracket + 1, IndexStringLength); int32 ArrayIndex = INDEX_NONE; LexFromString(ArrayIndex, IndexString.GetData()); if (ArrayIndex < 0) { return false; } This->AddPathSegment(FName(NameString), ArrayIndex); } else { This->AddPathSegment(FName(Segment)); } return true; };
64 Объявляет — bool bResult = true;
65 Объявляет — FStringView Path = InPath;
66 Объявляет — int32 FoundChar = INDEX_NONE;
67 Цикл с условием — while (Path.FindChar(TEXT('.'), FoundChar))
69   Объявляет — const FStringView Segment = Path.SubStr(0, FoundChar);
70   Если (!ParseSegment(Segment))
72     Записывает в bResult значение false
73     Выходит из ближайшего цикла или switch — break;
75   Записывает в Path значение Path.Mid(FoundChar+1)
77 Если (bResult)
79   Записывает в bResult значение ParseSegment(Path)
82 Если (!bResult)
84   Вызывает Segments.Reset()
87 Возвращает bResult
```

<a id="sym-720697"></a>

## FPropertyBindingPath::FromString::__anonb36bd7710102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 28 · function

```
FPropertyBindingPath::FromString::__anonb36bd7710102(const FStringView Segment)
```

Лямбда AST · строки 28–62

```
27 Захват лямбды — [This = this]
29 Если (Segment.IsEmpty())
31   Возвращает false
34 Объявляет — int32 FirstBracket = INDEX_NONE;
35 Объявляет — int32 LastBracket = INDEX_NONE;
36 Если (Segment.FindChar(TEXT('['), FirstBracket) && Segment.FindLastChar(TEXT(']'), LastBracket))
38   Объявляет — const int32 NameStringLength = FirstBracket;
39   Объявляет — const int32 IndexStringLength = LastBracket - FirstBracket - 1;
40   Если (NameStringLength < 1 || IndexStringLength <= 0)
43     Возвращает false
46   Объявляет — const FStringView NameString = Segment.Left(FirstBracket);
47   Объявляет — const FStringView IndexString = Segment.Mid(FirstBracket + 1, IndexStringLength);
48   Объявляет — int32 ArrayIndex = INDEX_NONE;
49   Вызывает LexFromString(ArrayIndex, IndexString.GetData())
50   Если (ArrayIndex < 0)
52     Возвращает false
55   Вызывает This->AddPathSegment(FName(NameString), ArrayIndex)
57 Иначе
59   Вызывает This->AddPathSegment(FName(Segment))
61 Возвращает true
```

<a id="sym-720698"></a>

## FPropertyBindingPath::UpdateSegments

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 90 · function

```
bool FPropertyBindingPath::UpdateSegments(const UStruct * BaseStruct,FString * OutError)
```

AST · строки 90–93

```
92 Возвращает UpdateSegmentsFromValue(FPropertyBindingDataView(BaseStruct, nullptr), OutError)
```

<a id="sym-720699"></a>

## FPropertyBindingPath::UpdateSegmentsFromValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 95 · function

```
bool FPropertyBindingPath::UpdateSegmentsFromValue(const FPropertyBindingDataView BaseValueView,FString * OutError)
```

AST · строки 95–105

```
97 Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
98 Если (ResolveIndirectionsWithValue(BaseValueView, Indirections, OutError, /*bHandleRedirects*/true))
100   Вызывает UpdateSegmentsFromIndirections(Indirections)
101   Возвращает true
104 Возвращает false
```

<a id="sym-720700"></a>

## FPropertyBindingPath::UpdateSegmentsFromIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 107 · function

```
void FPropertyBindingPath::UpdateSegmentsFromIndirections(const TConstArrayView<FPropertyBindingPathIndirection> & Indirections)
```

AST · строки 107–138

```
109 Перебор — for (const FPropertyBindingPathIndirection& Indirection : Indirections)
111   Объявляет — FPropertyBindingPathSegment& Segment = Segments[Indirection.PathSegmentIndex];
113   Если (Indirection.InstanceStruct != nullptr)
115     Вызывает UE_CLOGF(Indirection.InstanceStruct != Segment.GetInstanceStruct(), LogPropertyBindingUtils, Verbose , "Updating instanced struct for segment '%ls' in path '%ls' from '%ls' to '%ls'" , *Segment.GetName().ToString(), *ToString(), *GetNameSafe(Segment.GetInstanceStruct()), *GetNameSafe(Indirection.InstanceStruct))
118     Вызывает Segment.SetInstanceStruct(Indirection.InstanceStruct, Indirection.GetAccessType())
120   Иначе
122     Вызывает UE_CLOGF(Segment.GetInstanceStruct(), LogPropertyBindingUtils, Verbose, "Clearing instanced struct for segment '%ls' in path '%ls'" , *Segment.GetName().ToString(), *ToString())
124     Вызывает Segment.SetInstanceStruct(nullptr, EPropertyBindingPropertyAccessType::Unset)
126   Ветка препроцессора — #if WITH_EDITORONLY_DATA
127     Если (!Indirection.GetRedirectedName().IsNone())
129       Вызывает Segment.SetName(Indirection.GetRedirectedName())
131     Вызывает Segment.SetPropertyGuid(Indirection.GetPropertyGuid())
132     Если (!Indirection.GetDisplayName().IsNone())
134       Вызывает Segment.SetDisplayName(Indirection.GetDisplayName())
```

<a id="sym-720701"></a>

## FPropertyBindingPath::ContainsAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 140 · function

```
bool FPropertyBindingPath::ContainsAnyStruct(TConstArrayView<const UStruct * > InStructs) const
```

AST · строки 140–151

```
142 Перебор — for (const FPropertyBindingPathSegment& Segment : Segments)
144   Если (InStructs.Contains(Segment.GetInstanceStruct()))
146     Возвращает true
150 Возвращает false
```

<a id="sym-720702"></a>

## FPropertyBindingPath::ContainsAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 153 · function

```
bool FPropertyBindingPath::ContainsAnyStruct(TConstArrayView<const UStruct * > InStructs,const UStruct * BaseStruct) const
```

AST · строки 153–156

```
155 Возвращает ContainsAnyStructWithValue(InStructs, FPropertyBindingDataView(BaseStruct, nullptr))
```

<a id="sym-720703"></a>

## FPropertyBindingPath::ContainsAnyStructWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 158 · function

```
bool FPropertyBindingPath::ContainsAnyStructWithValue(TConstArrayView<const UStruct * > InStructs,const FPropertyBindingDataView BaseValueView) const
```

AST · строки 158–169

```
160 Объявляет — constexpr bool bHandleRedirects = true;
161 Объявляет — constexpr FString* Error = nullptr;
163 Объявляет — constexpr bool bResetIndirectionsIfFailed = false;
165 Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
166 Вызывает ResolveIndirectionsWithValue(BaseValueView, Indirections, Error, bHandleRedirects, bResetIndirectionsIfFailed)
168 Возвращает IndirectionsContainAnyStruct(InStructs, Indirections)
```

<a id="sym-720704"></a>

## FPropertyBindingPath::IndirectionsContainAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 171 · function

```
bool FPropertyBindingPath::IndirectionsContainAnyStruct(TConstArrayView<const UStruct * > InStructs,const TConstArrayView<FPropertyBindingPathIndirection> Indirections)
```

AST · строки 171–182

```
173 Перебор — for (const FPropertyBindingPathIndirection& Indirection : Indirections)
175   Если (InStructs.Contains(Indirection.GetInstanceStruct()) || InStructs.Contains(Indirection.GetContainerStruct()))
177     Возвращает true
181 Возвращает false
```

<a id="sym-720705"></a>

## FPropertyBindingPath::ToString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 184 · function

```
FString FPropertyBindingPath::ToString(const int32 HighlightedSegment,const TCHAR * HighlightPrefix,const TCHAR * HighlightPostfix,const bool bOutputInstances,const int32 FirstSegment) const
```

AST с фрагментами · строки 184–229

```
186 Объявляет — TStringBuilder<256> Result;
187 Перебор — for (TEnumerateRef<const FPropertyBindingPathSegment> Segment : EnumerateRange(TConstArrayView<FPropertyBindingPathSegment>(Segments).Mid(FMath::Max(FirstSegment, 0))))
189   Если (Segment.GetIndex() > 0)
191     Операция — Result << TEXT('.')
193   Если (Segment.GetIndex() == HighlightedSegment && HighlightPrefix)
195     Операция — Result << HighlightPrefix
198   Если (bOutputInstances && Segment->GetInstanceStruct())
200     Операция — Result << TEXT('(')
201     Операция — Result << Segment->GetInstanceStruct()->GetFName()
202     Операция — Result << TEXT(')')
205   Ветка препроцессора — #if WITH_EDITORONLY_DATA
206     Если (!Segment->GetDisplayName().IsNone())
208       Операция — Result << Segment->GetDisplayName()
210     Фрагмент с неоднозначным синтаксисом — else
213   Операция — Result << Segment->GetName()
216   Если (Segment->GetArrayIndex() >= 0)
218     Операция — Result << TEXT('[')
219     Операция — Result << Segment->GetArrayIndex()
220     Операция — Result << TEXT(']')
223   Если (Segment.GetIndex() == HighlightedSegment && HighlightPostfix)
225     Операция — Result << HighlightPostfix
228 Возвращает FString(Result)
```

<a id="sym-720706"></a>

## FPropertyBindingPath::Includes

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 231 · function

```
bool FPropertyBindingPath::Includes(const FPropertyBindingPath & Other) const
```

AST · строки 231–270

```
233 Ветка препроцессора — #if WITH_EDITORONLY_DATA
234   Если (StructID != Other.StructID)
236     Возвращает false
240 Если (Segments.Num() < Other.Segments.Num())
242   Возвращает false
245 Перебор — for (TEnumerateRef<const FPropertyBindingPathSegment> OtherSegment : EnumerateRange(Other.Segments))
247   Объявляет — const FPropertyBindingPathSegment& Segment = Segments[OtherSegment.GetIndex()];
248   Если (*OtherSegment == Segment)
250     Переходит к следующей итерации — continue;
255   Если (OtherSegment.GetIndex() == (Other.Segments.Num() - 1))
260     Если (Segment.GetArrayIndex() != INDEX_NONE && Segment.GetName() == OtherSegment->GetName() && OtherSegment->GetArrayIndex() == INDEX_NONE)
262       Возвращает true
266   Возвращает false
269 Возвращает true
```

<a id="sym-720707"></a>

## FPropertyBindingPath::ResolveIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 272 · function

```
bool FPropertyBindingPath::ResolveIndirections(const UStruct * BaseStruct,TArray<FPropertyBindingPathIndirection> & OutIndirections,FString * OutError,bool bHandleRedirects,bool bResetIndirectionsIfFailed) const
```

AST · строки 272–275

```
274 Возвращает ResolveIndirectionsWithValue(FPropertyBindingDataView(BaseStruct, nullptr), OutIndirections, OutError, bHandleRedirects, bResetIndirectionsIfFailed)
```

<a id="sym-720708"></a>

## FPropertyBindingPath::ResolveIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 277 · function

```
bool FPropertyBindingPath::ResolveIndirections(const UStruct * BaseStruct,TArray<FPropertyBindingPathIndirection,TInlineAllocator<16>> & OutIndirections,FString * OutError,bool bHandleRedirects,bool bResetIndirectionsIfFailed) const
```

AST · строки 277–281

```
280 Возвращает ResolveIndirectionsWithValue(FPropertyBindingDataView(BaseStruct, nullptr), OutIndirections, OutError, bHandleRedirects, bResetIndirectionsIfFailed)
```

<a id="sym-720709"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 284 · function

```
bool FPropertyBindingPath::ResolveIndirectionsWithValue(const FPropertyBindingDataView BaseValueView,TArray<FPropertyBindingPathIndirection,Allocator> & OutIndirections,FString * OutError,bool bHandleRedirects,bool bResetIndirectionsIfFailed) const
```

AST · строки 284–715

```
286 Объявляет — auto GetAuthoritativeStruct = [](const UStruct* InStruct)->const UStruct* { if (const UClass* Class = Cast<UClass>(InStruct)) { return Class->GetAuthoritativeClass(); } return InStruct; };
296 Вызывает OutIndirections.Reset()
297 Если (OutError)
299   Вызывает OutError->Reset()
303 Если (IsPathEmpty())
305   Возвращает true
308 Объявляет — const uint8* CurrentAddress = static_cast<const uint8*>(BaseValueView.GetMemory());
309 Объявляет — const UStruct* CurrentStruct = BaseValueView.GetStruct();
311 Перебор — for (const TEnumerateRef<const FPropertyBindingPathSegment> Segment : EnumerateRange(Segments))
313   Если (CurrentStruct == nullptr)
315     Если (OutError)
317       Записывает в *OutError значение FString::Printf(TEXT("Malformed path '%s'."), *ToString(Segment.GetIndex(), TEXT("<"), TEXT(">")))
321     Если (bResetIndirectionsIfFailed)
323       Вызывает OutIndirections.Reset()
325     Иначе
328       Объявляет — FPropertyBindingPathIndirection& DummyIndirection = OutIndirections.Emplace_GetRef();
329       Записывает в DummyIndirection.PathSegmentIndex значение Segment.GetIndex()
332     Возвращает false
335   Объявляет — FName PropertyName = Segment->GetName();
336   Объявляет — const FProperty* Property = CurrentStruct->FindPropertyByName(PropertyName);
337   Объявляет — const bool bWithValue = CurrentAddress != nullptr;
339   Ветка препроцессора — #if WITH_EDITORONLY_DATA
340     Объявляет — FName DisplayName = Segment->GetDisplayName();
341     Объявляет — FName RedirectedName;
342     Объявляет — FGuid PropertyGuid = Segment->GetPropertyGuid();
345     Если (bHandleRedirects)
347       Если (!Property && PropertyGuid.IsValid())
350         Если (CurrentStruct->ArePropertyGuidsAvailable())
352           Объявляет — const FName NewName = CurrentStruct->FindPropertyNameFromGuid(PropertyGuid);
353           Если (!NewName.IsNone() && NewName != PropertyName)
355             Записывает в RedirectedName значение NewName
356             Записывает в PropertyName значение NewName
357             Записывает в Property значение CurrentStruct->FindPropertyByName(PropertyName)
363       Если (!Property)
366         Перебор — for (const UStruct* CheckStruct : CurrentStruct->GetSuperStructIterator())
368           Объявляет — const FName NewPropertyName = FProperty::FindRedirectedPropertyName(CheckStruct, PropertyName);
369           Если (!NewPropertyName.IsNone())
372             Записывает в RedirectedName значение NewPropertyName
373             Записывает в PropertyName значение RedirectedName
374             Записывает в Property значение CurrentStruct->FindPropertyByName(PropertyName)
375             Выходит из ближайшего цикла или switch — break;
383   Если (!Property)
385     Записывает в Property значение CurrentStruct->CustomFindProperty(PropertyName)
387     Ветка препроцессора — #if WITH_EDITORONLY_DATA
388       Если (!Property && !DisplayName.IsNone())
390         Записывает в Property значение CurrentStruct->CustomFindProperty(DisplayName)
394     Если (Property)
396       Записывает в PropertyName значение Property->GetFName()
400   Если (!Property)
402     Если (OutError)
404       Записывает в *OutError значение FString::Printf(TEXT("Malformed path '%s', could not find property '%s%s::%s'."), *ToString(Segment.GetIndex(), TEXT("<"), TEXT(">")), CurrentStruct->GetPrefixCPP(), *CurrentStruct->GetName(), *Segment->GetName().ToString())
409     Если (bResetIndirectionsIfFailed)
411       Вызывает OutIndirections.Reset()
413     Иначе
416       Объявляет — FPropertyBindingPathIndirection& DummyIndirection = OutIndirections.Emplace_GetRef();
417       Записывает в DummyIndirection.ContainerStruct значение CurrentStruct
418       Записывает в DummyIndirection.ContainerAddress значение CurrentAddress
419       Записывает в DummyIndirection.PathSegmentIndex значение Segment.GetIndex()
422     Возвращает false
425   Ветка препроцессора — #if WITH_EDITORONLY_DATA
427     Если (bHandleRedirects && CurrentStruct->ArePropertyGuidsAvailable())
429       Записывает в PropertyGuid значение CurrentStruct->FindPropertyGuidFromName(PropertyName)
431     Записывает в DisplayName значение FName(Property->GetDisplayNameText().ToString())
434   Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
435   Объявляет — int ArrayIndex = INDEX_NONE;
436   Объявляет — int32 Offset = INDEX_NONE;
438   Вызывает checkf(Segment->GetArrayIndex() >= INDEX_NONE, TEXT("Segment Array Index is malformed."))
440   Если (ArrayProperty && Segment->GetArrayIndex() != INDEX_NONE)
442     Объявляет — FPropertyBindingPathIndirection& Indirection = OutIndirections.AddDefaulted_GetRef();
443     Записывает в Indirection.Property значение Property
444     Записывает в Indirection.ContainerAddress значение CurrentAddress
445     Записывает в Indirection.ContainerStruct значение CurrentStruct
446     Записывает в Indirection.InstanceStruct значение nullptr
447     Записывает в Indirection.ArrayIndex значение Segment->GetArrayIndex()
448     Записывает в Indirection.PropertyOffset значение ArrayProperty->GetOffset_ForInternal()
449     Записывает в Indirection.PathSegmentIndex значение Segment.GetIndex()
450     Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::IndexArray
451     Ветка препроцессора — #if WITH_EDITORONLY_DATA
452       Записывает в Indirection.RedirectedName значение RedirectedName
453       Записывает в Indirection.PropertyGuid значение PropertyGuid
454       Записывает в Indirection.DisplayName значение DisplayName
457     Записывает в ArrayIndex значение INDEX_NONE
458     Записывает в Offset значение 0
459     Записывает в Property значение ArrayProperty->Inner
461     Если (bWithValue)
463       Объявляет — FScriptArrayHelper Helper(ArrayProperty, CurrentAddress + ArrayProperty->GetOffset_ForInternal());
464       Если (!Helper.IsValidIndex(Segment->GetArrayIndex()))
466         Если (OutError)
468           Записывает в *OutError значение FString::Printf(TEXT("Index %d out of range (num elements %d) trying to access dynamic array '%s'."), Segment->GetArrayIndex(), Helper.Num(), *ToString(Segment.GetIndex(), TEXT("<"), TEXT(">")))
472         Если (bResetIndirectionsIfFailed)
474           Вызывает OutIndirections.Reset()
477         Возвращает false
479       Записывает в CurrentAddress значение Helper.GetRawPtr(Segment->GetArrayIndex())
482   Иначе
484     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
485     Если (StructProperty && StructProperty->Struct == TBaseStructure<FInstancedStructContainer>::Get())
487       Записывает в Offset значение Property->GetOffset_ForInternal()
489     Иначе
491       Если (Segment->GetArrayIndex() >= Property->ArrayDim)
493         Если (OutError)
495           Записывает в *OutError значение FString::Printf(TEXT("Index %d out of range %d trying to access static array '%s'."), Segment->GetArrayIndex(), Property->ArrayDim, *ToString(Segment.GetIndex(), TEXT("<"), TEXT(">")))
499         Если (bResetIndirectionsIfFailed)
501           Вызывает OutIndirections.Reset()
504         Возвращает false
506       Записывает в Offset значение Property->GetOffset_ForInternal() + Property->GetElementSize() * FMath::Max(0, Segment->GetArrayIndex())
509     Записывает в ArrayIndex значение Segment->GetArrayIndex()
512   Объявляет — FPropertyBindingPathIndirection& Indirection = OutIndirections.AddDefaulted_GetRef();
513   Записывает в Indirection.Property значение Property
514   Записывает в Indirection.ContainerAddress значение CurrentAddress
515   Записывает в Indirection.ContainerStruct значение CurrentStruct
516   Записывает в Indirection.ArrayIndex значение ArrayIndex
517   Записывает в Indirection.PropertyOffset значение Offset
518   Записывает в Indirection.PathSegmentIndex значение Segment.GetIndex()
519   Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::Offset
520   Ветка препроцессора — #if WITH_EDITORONLY_DATA
521     Записывает в Indirection.RedirectedName значение RedirectedName
522     Записывает в Indirection.PropertyGuid значение PropertyGuid
523     Записывает в Indirection.DisplayName значение DisplayName
525   Объявляет — const bool bLastSegment = Segment.GetIndex() == (Segments.Num() - 1);
527   Если (!bLastSegment)
529     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
531       Если (bWithValue)
537         Объявляет — auto SetStructInstanceIndirection = [&GetAuthoritativeStruct, this, bResetIndirectionsIfFailed, &CurrentAddress, &CurrentStruct, &Indirection, &OutError, &OutIndirections] (const UScriptStruct* ScriptStruct, const uint8* StructMemory, const int32 SegmentIndex, const UStruct* SegmentScriptStruct) { if (ScriptStruct == nullptr || StructMemory == nullptr) { if (OutError) { *OutError = FString::Printf(TEXT("Expecting valid instanced struct value at path '%s'."), *ToString(SegmentIndex, TEXT("<"), TEXT(">"))); } if (bResetIndirectionsIfFailed) { OutIndirections.Reset(); } return false; } CurrentAddress = StructMemory; CurrentStruct = GetAuthoritativeStruct(ScriptStruct); Indirection.InstanceStruct = CurrentStruct; Indirection.ArrayIndex = INDEX_NONE; return true; };
563         Если (StructProperty->Struct == TBaseStructure<FInstancedStruct>::Get())
565           Объявляет — const FInstancedStruct& InstancedStruct = *reinterpret_cast<const FInstancedStruct*>((uint8*)CurrentAddress + Offset);
566           Если (!SetStructInstanceIndirection(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMemory(), Segment.GetIndex(), Segment->GetInstanceStruct()))
568             Возвращает false
570           Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::StructInstance
572         Иначе
572           Если (StructProperty->Struct == TBaseStructure<FSharedStruct>::Get())
574             Объявляет — const FSharedStruct& SharedStruct = *reinterpret_cast<const FSharedStruct*>((uint8*)CurrentAddress + Offset);
575             Если (!SetStructInstanceIndirection(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory(), Segment.GetIndex(), Segment->GetInstanceStruct()))
577               Возвращает false
579             Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::SharedStruct
581           Иначе
581             Если (StructProperty->Struct == TBaseStructure<FInstancedStructContainer>::Get())
583               Объявляет — const FInstancedStructContainer& InstancedStructContainer = *reinterpret_cast<const FInstancedStructContainer*>((uint8*)CurrentAddress + Offset);
584               Вызывает check(InstancedStructContainer.Num() > ArrayIndex)
586               Объявляет — const FConstStructView StructView = InstancedStructContainer[ArrayIndex];
587               Если (!SetStructInstanceIndirection(StructView.GetScriptStruct(), StructView.GetMemory(), Segment.GetIndex(), Segment->GetInstanceStruct()))
589                 Возвращает false
591               Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::StructInstanceContainer
592               Записывает в Indirection.ArrayIndex значение ArrayIndex
594             Иначе
596               Записывает в CurrentAddress значение (uint8*)CurrentAddress + Offset
597               Записывает в CurrentStruct значение StructProperty->Struct
598               Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::Offset
601       Иначе
603         Если (Segment->GetInstanceStruct())
605           Записывает в CurrentStruct значение GetAuthoritativeStruct(Segment->GetInstanceStruct())
606           Записывает в Indirection.InstanceStruct значение CurrentStruct
607           Записывает в Indirection.AccessType значение Segment->GetInstancedStructAccessType()
609         Иначе
611           Записывает в CurrentStruct значение GetAuthoritativeStruct(StructProperty->Struct)
612           Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::Offset
616     Иначе
616       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
618         Если (bWithValue)
620           Объявляет — const UObject* Object = *reinterpret_cast<UObject* const*>(CurrentAddress + Offset);
621           Записывает в CurrentAddress значение reinterpret_cast<const uint8*>(Object)
624           Если (Object)
626             Записывает в CurrentStruct значение GetAuthoritativeStruct(Object->GetClass())
627             Записывает в Indirection.InstanceStruct значение CurrentStruct
628             Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::ObjectInstance
630           Иначе
632             Записывает в CurrentStruct значение GetAuthoritativeStruct(ObjectProperty->PropertyClass)
633             Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::Object
636         Иначе
638           Если (Segment->GetInstanceStruct())
640             Записывает в CurrentStruct значение GetAuthoritativeStruct(Segment->GetInstanceStruct())
641             Записывает в Indirection.InstanceStruct значение CurrentStruct
642             Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::ObjectInstance
644           Иначе
646             Записывает в CurrentStruct значение GetAuthoritativeStruct(ObjectProperty->PropertyClass)
647             Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::Object
652       Иначе
652         Если (const FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
654           Если (bWithValue)
656             Объявляет — const FWeakObjectPtr& WeakObjectPtr = *reinterpret_cast<const FWeakObjectPtr*>(CurrentAddress + Offset);
657             Объявляет — const UObject* Object = WeakObjectPtr.Get();
658             Записывает в CurrentAddress значение reinterpret_cast<const uint8*>(Object)
660             Если (Object)
662               Записывает в CurrentStruct значение GetAuthoritativeStruct(Object->GetClass())
663               Записывает в Indirection.InstanceStruct значение CurrentStruct
666           Иначе
668             Записывает в CurrentStruct значение GetAuthoritativeStruct(WeakObjectProperty->PropertyClass)
671           Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::WeakObject
674         Иначе
674           Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
676             Если (bWithValue)
678               Объявляет — const FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<const FSoftObjectPtr*>(CurrentAddress + Offset);
679               Объявляет — const UObject* Object = SoftObjectPtr.Get();
680               Записывает в CurrentAddress значение reinterpret_cast<const uint8*>(Object)
682               Если (Object)
684                 Записывает в CurrentStruct значение GetAuthoritativeStruct(Object->GetClass())
685                 Записывает в Indirection.InstanceStruct значение CurrentStruct
688             Иначе
690               Записывает в CurrentStruct значение GetAuthoritativeStruct(SoftObjectProperty->PropertyClass)
693             Записывает в Indirection.AccessType значение EPropertyBindingPropertyAccessType::SoftObject
695           Иначе
698             Если (OutError)
700               Записывает в *OutError значение FString::Printf(TEXT("Unsupported property indirection type %s in path '%s'."), *Property->GetCPPType(), *ToString(Segment.GetIndex(), TEXT("<"), TEXT(">")))
704             Если (bResetIndirectionsIfFailed)
706               Вызывает OutIndirections.Reset()
709             Возвращает false
714 Возвращает true
```

<a id="sym-720710"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue::__anonb36bd7710202

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 287 · function

```
const UStruct * FPropertyBindingPath::ResolveIndirectionsWithValue::__anonb36bd7710202(const UStruct* InStruct)
```

Лямбда AST · строки 287–294

```
286 Захват лямбды — []
288 Если (const UClass* Class = Cast<UClass>(InStruct))
290   Возвращает Class->GetAuthoritativeClass()
293 Возвращает InStruct
```

<a id="sym-720711"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue::__anonb36bd7710302

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 539 · function

```
FPropertyBindingPath::ResolveIndirectionsWithValue::__anonb36bd7710302(const UScriptStruct* ScriptStruct, const uint8* StructMemory, const int32 SegmentIndex, const UStruct* SegmentScriptStruct)
```

Лямбда AST · строки 539–561

```
537 Захват лямбды — [&GetAuthoritativeStruct, this, bResetIndirectionsIfFailed, &CurrentAddress, &CurrentStruct, &Indirection, &OutError, &OutIndirections]
540 Если (ScriptStruct == nullptr || StructMemory == nullptr)
542   Если (OutError)
544     Записывает в *OutError значение FString::Printf(TEXT("Expecting valid instanced struct value at path '%s'."), *ToString(SegmentIndex, TEXT("<"), TEXT(">")))
548   Если (bResetIndirectionsIfFailed)
550     Вызывает OutIndirections.Reset()
553   Возвращает false
556 Записывает в CurrentAddress значение StructMemory
557 Записывает в CurrentStruct значение GetAuthoritativeStruct(ScriptStruct)
558 Записывает в Indirection.InstanceStruct значение CurrentStruct
559 Записывает в Indirection.ArrayIndex значение INDEX_NONE
560 Возвращает true
```

<a id="sym-720712"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 717 · function

```
bool FPropertyBindingPath::ResolveIndirectionsWithValue(const FPropertyBindingDataView BaseValueView,TArray<FPropertyBindingPathIndirection> & OutIndirections,FString * OutError,bool bHandleRedirects,bool bResetIndirectionsIfFailed) const
```

AST · строки 717–720

```
719 Возвращает ResolveIndirectionsWithValue<>(BaseValueView, OutIndirections, OutError, bHandleRedirects, bResetIndirectionsIfFailed)
```

<a id="sym-720713"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 722 · function

```
bool FPropertyBindingPath::ResolveIndirectionsWithValue(const FPropertyBindingDataView BaseValueView,TArray<FPropertyBindingPathIndirection,TInlineAllocator<16>> & OutIndirections,FString * OutError,bool bHandleRedirects,bool bResetIndirectionsIfFailed) const
```

AST · строки 722–725

```
724 Возвращает ResolveIndirectionsWithValue<>(BaseValueView, OutIndirections, OutError, bHandleRedirects, bResetIndirectionsIfFailed)
```

<a id="sym-720714"></a>

## FPropertyBindingPath::operator ==

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingPath.cpp, строка 727 · function

```
bool FPropertyBindingPath::operator ==(const FPropertyBindingPath & RHS) const
```

AST · строки 727–749

```
729 Ветка препроцессора — #if WITH_EDITORONLY_DATA
730   Если (StructID != RHS.StructID)
732     Возвращает false
735 Если (Segments.Num() != RHS.Segments.Num())
737   Возвращает false
740 Перебор — for (TEnumerateRef<const FPropertyBindingPathSegment> Segment : EnumerateRange(Segments))
742   Если (*Segment != RHS.Segments[Segment.GetIndex()])
744     Возвращает false
748 Возвращает true
```

<a id="sym-720715"></a>

## UPropertyBindingSettings::UPropertyBindingSettings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingSettings.cpp, строка 7 · function

```
UPropertyBindingSettings::UPropertyBindingSettings()
```

AST · строки 7–13

```
11 Вызывает MetaDataToKeepWhenPromotingToParameter.Add("Bitmask")
12 Вызывает MetaDataToKeepWhenPromotingToParameter.Add("BitmaskEnum")
```

<a id="sym-720716"></a>

## UPropertyBindingSettings::UPropertyBindingSettings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingSettings.h, строка 14 · prototype

```
UPropertyBindingSettings::UPropertyBindingSettings()
```

[Разбор связанной реализации](symbols-0721.md#sym-720715)

<a id="sym-720717"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogPropertyBindingUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-720718"></a>

## UE::PropertyBinding::GetPropertyCompatibility

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingTypes.cpp, строка 16 · function

```
UE::PropertyBinding::EPropertyCompatibility UE::PropertyBinding::GetPropertyCompatibility(const FProperty * FromProperty,const FProperty * ToProperty)
```

Границы Ctags · строки 16–144

```
18 Если (FromProperty == ToProperty)
20   Возвращает EPropertyCompatibility::Compatible
23 Если (FromProperty == nullptr || ToProperty == nullptr)
25   Возвращает EPropertyCompatibility::Incompatible
30 Если (FromProperty->IsA<FObjectPropertyBase>() && ToProperty->IsA<FObjectPropertyBase>())
32   Объявляет — const FObjectPropertyBase* SourceProperty = CastField<FObjectPropertyBase>(FromProperty);
33   Объявляет — const FObjectPropertyBase* TargetProperty = CastField<FObjectPropertyBase>(ToProperty);
34   Возвращает (SourceProperty->PropertyClass->IsChildOf(TargetProperty->PropertyClass)) ? EPropertyCompatibility::Compatible : EPropertyCompatibility::Incompatible
38 Объявляет — auto GetPropertyEnum = [](const FProperty* Property) -> const UEnum* { if (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property)) { return ByteProperty->GetIntPropertyEnum(); } if (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property)) { return EnumProperty->GetEnum(); } return nullptr; };
51 Если (const UEnum* ToPropertyEnum = GetPropertyEnum(ToProperty))
53   Объявляет — const UEnum* FromPropertyEnum = GetPropertyEnum(FromProperty);
54   Возвращает (ToPropertyEnum == FromPropertyEnum) ? EPropertyCompatibility::Compatible : EPropertyCompatibility::Incompatible
58 Если (const FEnumProperty* EnumPropertyA = CastField<const FEnumProperty>(FromProperty))
60   Записывает в FromProperty значение EnumPropertyA->GetUnderlyingProperty()
63 Если (FromProperty->SameType(ToProperty))
65   Возвращает EPropertyCompatibility::Compatible
67 Иначе
70   Если (FromProperty->IsA<FBoolProperty>())
72     Если (ToProperty->IsA<FByteProperty>() || ToProperty->IsA<FIntProperty>() || ToProperty->IsA<FUInt32Property>() || ToProperty->IsA<FInt64Property>() || ToProperty->IsA<FFloatProperty>() || ToProperty->IsA<FDoubleProperty>())
79       Возвращает EPropertyCompatibility::Promotable
82   Иначе
82     Если (FromProperty->IsA<FByteProperty>())
84       Если (ToProperty->IsA<FIntProperty>() || ToProperty->IsA<FUInt32Property>() || ToProperty->IsA<FInt64Property>() || ToProperty->IsA<FFloatProperty>() || ToProperty->IsA<FDoubleProperty>())
90         Возвращает EPropertyCompatibility::Promotable
93     Иначе
93       Если (FromProperty->IsA<FIntProperty>())
95         Если (ToProperty->IsA<FInt64Property>() || ToProperty->IsA<FFloatProperty>() || ToProperty->IsA<FDoubleProperty>())
99           Возвращает EPropertyCompatibility::Promotable
102       Иначе
102         Если (FromProperty->IsA<FUInt32Property>())
104           Если (ToProperty->IsA<FInt64Property>() || ToProperty->IsA<FFloatProperty>() || ToProperty->IsA<FDoubleProperty>())
108             Возвращает EPropertyCompatibility::Promotable
111         Иначе
111           Если (FromProperty->IsA<FFloatProperty>())
113             Если (ToProperty->IsA<FIntProperty>() || ToProperty->IsA<FInt64Property>() || ToProperty->IsA<FDoubleProperty>())
117               Возвращает EPropertyCompatibility::Promotable
120           Иначе
120             Если (FromProperty->IsA<FDoubleProperty>())
122               Если (ToProperty->IsA<FIntProperty>() || ToProperty->IsA<FInt64Property>() || ToProperty->IsA<FFloatProperty>())
126                 Возвращает EPropertyCompatibility::Promotable
129             Иначе
131               Объявляет — const FArrayProperty* FromArrayProperty = CastField<const FArrayProperty>(FromProperty);
132               Объявляет — const FArrayProperty* ToArrayProperty = CastField<const FArrayProperty>(ToProperty);
133               Если (FromArrayProperty && ToArrayProperty)
135                 Если (UE::PropertyBinding::GetPropertyCompatibility(FromArrayProperty->Inner, ToArrayProperty->Inner) != EPropertyCompatibility::Incompatible)
137                   Возвращает EPropertyCompatibility::Promotable
143 Возвращает EPropertyCompatibility::Incompatible
```

<a id="sym-720719"></a>

## UE::PropertyBinding::GetPropertyCompatibility::__anone2df65990102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingTypes.cpp, строка 39 · function

```
const UEnum * UE::PropertyBinding::GetPropertyCompatibility::__anone2df65990102(const FProperty* Property)
```

Лямбда AST · строки 39–49

```
38 Захват лямбды — []
40 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
42   Возвращает ByteProperty->GetIntPropertyEnum()
44 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
46   Возвращает EnumProperty->GetEnum()
48 Возвращает nullptr
```

<a id="sym-720720"></a>

## UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingTypes.cpp, строка 146 · function

```
void UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag(const TArrayView<FPropertyCreationDescriptor> InOutCreationDescs,FInstancedPropertyBag & OutPropertyBag)
```

Границы Ctags · строки 146–173

```
148 Объявляет — TArray<FPropertyBagPropertyDesc, TInlineAllocator<1>> PropertyDescs;
149 Вызывает PropertyDescs.Reserve(InOutCreationDescs.Num())
152 Перебор — for (FPropertyCreationDescriptor& CreationDesc : InOutCreationDescs)
154   Объявляет — int32 Index = CreationDesc.PropertyDesc.Name.GetNumber();
155   Цикл с условием — while (OutPropertyBag.FindPropertyDescByName(CreationDesc.PropertyDesc.Name))
157     Записывает в CreationDesc.PropertyDesc.Name значение FName(CreationDesc.PropertyDesc.Name, Index++)
159   Вызывает PropertyDescs.Add(CreationDesc.PropertyDesc)
162 Вызывает OutPropertyBag.AddProperties(PropertyDescs)
164 Перебор — for (const FPropertyCreationDescriptor& CreationDesc : InOutCreationDescs)
168   Если (CreationDesc.SourceProperty && CreationDesc.SourceContainerAddress)
170     Вызывает OutPropertyBag.SetValue(CreationDesc.PropertyDesc.Name, CreationDesc.SourceProperty, CreationDesc.SourceContainerAddress)
```

<a id="sym-720721"></a>

## FPropertyBindingIndex16::SerializeFromMismatchedTag

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingTypes.cpp, строка 175 · function

```
bool FPropertyBindingIndex16::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 175–203

```
177 Если (Tag.Type == NAME_UInt16Property)
181   Объявляет — uint16 OldValue = 0;
182   Операция — Slot << OldValue
184   Записывает в *this значение FPropertyBindingIndex16(OldValue)
185   Возвращает true
187 Ветка препроцессора — #if WITH_EDITORONLY_DATA
188   Если (Tag.Type == NAME_StructProperty)
190     Перебор — for (auto& Func : UE::PropertyBinding::PropertyBindingIndex16ConversionFuncList)
192       Если (Func(Tag, Slot, this))
194         Возвращает true
198     Возвращает true
202 Возвращает false
```

<a id="sym-720722"></a>

## FPropertyBindingUtilsModule::StartupModule

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingUtilsModule.cpp, строка 9 · prototype

```
void FPropertyBindingUtilsModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-720723"></a>

## FPropertyBindingUtilsModule::ShutdownModule

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingUtilsModule.cpp, строка 10 · prototype

```
void FPropertyBindingUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0721.md#sym-720725)

<a id="sym-720724"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingUtilsModule.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FPropertyBindingUtilsModule,PropertyBindingUtils)
```

Границы Ctags · строки 13–17

```
16 Пустое тело функции.
```

<a id="sym-720725"></a>

## FPropertyBindingUtilsModule::ShutdownModule

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Private/PropertyBindingUtilsModule.cpp, строка 19 · function

```
void FPropertyBindingUtilsModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-720726"></a>

## FPropertyBindingBindableStructDescriptor::FPropertyBindingBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 16 · prototype

```
FPropertyBindingBindableStructDescriptor::FPropertyBindingBindableStructDescriptor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720727"></a>

## FPropertyBindingBindableStructDescriptor::~FPropertyBindingBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 17 · prototype

```
FPropertyBindingBindableStructDescriptor::~FPropertyBindingBindableStructDescriptor()
```

[Разбор связанной реализации](symbols-0721.md#sym-720643)

<a id="sym-720728"></a>

## FPropertyBindingBindableStructDescriptor::FPropertyBindingBindableStructDescriptor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 20 · function

```
FPropertyBindingBindableStructDescriptor::FPropertyBindingBindableStructDescriptor(const FName InName,const UStruct * InStruct,const FGuid InGuid)
```

AST · строки 20–25

```
21 Инициализирует — : Struct(InStruct) , Name(InName) , ID(InGuid)
24 Пустое тело функции.
```

<a id="sym-720729"></a>

## FPropertyBindingBindableStructDescriptor::operator ==

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 27 · function

```
bool FPropertyBindingBindableStructDescriptor::operator ==(const FPropertyBindingBindableStructDescriptor & RHS) const
```

AST · строки 27–30

```
29 Возвращает ID == RHS.ID && Struct == RHS.Struct
```

<a id="sym-720730"></a>

## FPropertyBindingBindableStructDescriptor::GetSection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 33 · function

```
FString FPropertyBindingBindableStructDescriptor::GetSection() const
```

AST · строки 33–36

```
35 Возвращает {}
```

<a id="sym-720731"></a>

## FPropertyBindingBindableStructDescriptor::IsValid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 39 · function

```
bool FPropertyBindingBindableStructDescriptor::IsValid() const
```

Результат определяет оператор != для левого операнда Struct и правого операнда nullptr.

AST · строки 39–42

```
41 Возвращает Struct != nullptr
```

<a id="sym-720732"></a>

## FPropertyBindingBindableStructDescriptor::ToString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindableStructDescriptor.h, строка 44 · prototype

```
FString FPropertyBindingBindableStructDescriptor::ToString() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720644)

<a id="sym-720733"></a>

## FPropertyBindingBinding::FPropertyBindingBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 16 · prototype

```
FPropertyBindingBinding::FPropertyBindingBinding()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720734"></a>

## FPropertyBindingBinding::FPropertyBindingBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 18 · function

```
FPropertyBindingBinding::FPropertyBindingBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 18–22

```
19 Инициализирует — : SourcePropertyPath(InSourcePath) , TargetPropertyPath(InTargetPath)
21 Пустое тело функции.
```

<a id="sym-720735"></a>

## FPropertyBindingBinding::FPropertyBindingBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 24 · function

```
FPropertyBindingBinding::FPropertyBindingBinding(const FPropertyBindingBinding & Other)
```

AST · строки 24–31

```
25 Инициализирует — : SourcePropertyPath(Other.SourcePropertyPath) , TargetPropertyPath(Other.TargetPropertyPath) #if WITH_EDITOR , PropertyFunctionNode(Other.PropertyFunctionNode)
30 Пустое тело функции.
```

<a id="sym-720736"></a>

## FPropertyBindingBinding::operator =

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 33 · function

```
FPropertyBindingBinding & FPropertyBindingBinding::operator =(const FPropertyBindingBinding & Other)
```

Границы Ctags · строки 33–45

```
35 Если (this == &Other)
37   Возвращает *this
39 Записывает в SourcePropertyPath значение Other.SourcePropertyPath
40 Записывает в TargetPropertyPath значение Other.TargetPropertyPath
41 Ветка препроцессора — #if WITH_EDITOR
42   Записывает в PropertyFunctionNode значение Other.PropertyFunctionNode
44 Возвращает *this
```

<a id="sym-720737"></a>

## FPropertyBindingBinding::FPropertyBindingBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 47 · function

```
FPropertyBindingBinding::FPropertyBindingBinding(FPropertyBindingBinding && Other)
```

AST · строки 47–54

```
48 Инициализирует — : SourcePropertyPath(MoveTemp(Other.SourcePropertyPath)) , TargetPropertyPath(MoveTemp(Other.TargetPropertyPath)) #if WITH_EDITOR , PropertyFunctionNode(MoveTemp(Other.PropertyFunctionNode))
53 Пустое тело функции.
```

<a id="sym-720738"></a>

## FPropertyBindingBinding::operator =

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 56 · function

```
FPropertyBindingBinding & FPropertyBindingBinding::operator =(FPropertyBindingBinding && Other)
```

Границы Ctags · строки 56–68

```
58 Если (this == &Other)
60   Возвращает *this
62 Записывает в SourcePropertyPath значение MoveTemp(Other.SourcePropertyPath)
63 Записывает в TargetPropertyPath значение MoveTemp(Other.TargetPropertyPath)
64 Ветка препроцессора — #if WITH_EDITOR
65   Записывает в PropertyFunctionNode значение MoveTemp(Other.PropertyFunctionNode)
67 Возвращает *this
```

<a id="sym-720739"></a>

## FPropertyBindingBinding::FPropertyBindingBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 71 · function

```
FPropertyBindingBinding::FPropertyBindingBinding(FConstStructView InFunctionNodeStruct,const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 71–76

```
72 Инициализирует — : SourcePropertyPath(InSourcePath) , TargetPropertyPath(InTargetPath) , PropertyFunctionNode(InFunctionNodeStruct)
75 Пустое тело функции.
```

<a id="sym-720740"></a>

## FPropertyBindingBinding::~FPropertyBindingBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 79 · prototype

```
FPropertyBindingBinding::~FPropertyBindingBinding()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720741"></a>

## FPropertyBindingBinding::GetSourcePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 81 · function

```
const FPropertyBindingPath & FPropertyBindingBinding::GetSourcePath() const
```

Границы Ctags · строки 81–84

```
83 Возвращает SourcePropertyPath
```

<a id="sym-720742"></a>

## FPropertyBindingBinding::GetTargetPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 86 · function

```
const FPropertyBindingPath & FPropertyBindingBinding::GetTargetPath() const
```

Границы Ctags · строки 86–89

```
88 Возвращает TargetPropertyPath
```

<a id="sym-720743"></a>

## FPropertyBindingBinding::GetMutableSourcePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 91 · function

```
FPropertyBindingPath & FPropertyBindingBinding::GetMutableSourcePath()
```

Границы Ctags · строки 91–94

```
93 Возвращает SourcePropertyPath
```

<a id="sym-720744"></a>

## FPropertyBindingBinding::GetMutableTargetPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 96 · function

```
FPropertyBindingPath & FPropertyBindingBinding::GetMutableTargetPath()
```

Границы Ctags · строки 96–99

```
98 Возвращает TargetPropertyPath
```

<a id="sym-720745"></a>

## FPropertyBindingBinding::GetSourceDataHandleStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 101 · prototype

```
FConstStructView FPropertyBindingBinding::GetSourceDataHandleStruct() const
```

Явное объявление · строки 101–101

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720746"></a>

## FPropertyBindingBinding::GetPropertyFunctionNode

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 104 · function

```
FConstStructView FPropertyBindingBinding::GetPropertyFunctionNode() const
```

Возвращает результат FConstStructView с аргументами PropertyFunctionNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FConstStructView(PropertyFunctionNode)
```

<a id="sym-720747"></a>

## FPropertyBindingBinding::GetMutablePropertyFunctionNode

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 109 · function

```
FStructView FPropertyBindingBinding::GetMutablePropertyFunctionNode()
```

Возвращает результат FStructView с аргументами PropertyFunctionNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FStructView(PropertyFunctionNode)
```

<a id="sym-720748"></a>

## FPropertyBindingBinding::ToString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 115 · prototype

```
FString FPropertyBindingBinding::ToString() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720646)

<a id="sym-720749"></a>

## UE::PropertyBinding::GetDescriptorAndPathAsString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBinding.h, строка 145 · prototype

```
FString UE::PropertyBinding::GetDescriptorAndPathAsString(const FPropertyBindingBindableStructDescriptor & InDescriptor,const FPropertyBindingPath & InPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720645)

<a id="sym-720750"></a>

## FPropertyBindingBindingCollection::~FPropertyBindingBindingCollection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 27 · prototype

```
FPropertyBindingBindingCollection::~FPropertyBindingBindingCollection()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720751"></a>

## FPropertyBindingBindingCollection::GetBindingsOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 39 · function

```
IPropertyBindingBindingCollectionOwner * FPropertyBindingBindingCollection::GetBindingsOwner() const
```

Возвращает результат BindingsOwner.GetInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает BindingsOwner.GetInterface()
```

<a id="sym-720752"></a>

## FPropertyBindingBindingCollection::GetBindingsOwnerObject

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 45 · function

```
UObject * FPropertyBindingBindingCollection::GetBindingsOwnerObject() const
```

Возвращает результат BindingsOwner.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает BindingsOwner.GetObject()
```

<a id="sym-720753"></a>

## FPropertyBindingBindingCollection::SetBindingsOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 51 · function

```
void FPropertyBindingBindingCollection::SetBindingsOwner(TScriptInterface<IPropertyBindingBindingCollectionOwner> InBindingsOwner)
```

AST · строки 51–57

```
53 Записывает в BindingsOwner значение InBindingsOwner
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает OnBindingsOwnerSet(BindingsOwner)
```

<a id="sym-720754"></a>

## FPropertyBindingBindingCollection::OnBindingsOwnerSet

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 70 · function

```
void FPropertyBindingBindingCollection::OnBindingsOwnerSet(TScriptInterface<IPropertyBindingBindingCollectionOwner> InBindingsOwner)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-720755"></a>

## FPropertyBindingBindingCollection::AddBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 79 · prototype

```
void FPropertyBindingBindingCollection::AddBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720648)

Комментарий исходника

```
Adds binding between source and destination paths. Removes any bindings to InTargetPath before adding the new one.
@param InSourcePath Binding source property path.
@param InTargetPath Binding target property path.
```

<a id="sym-720756"></a>

## FPropertyBindingBindingCollection::RemoveBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 86 · prototype

```
void FPropertyBindingBindingCollection::RemoveBindings(const FPropertyBindingPath & InTargetPath,ESearchMode InSearchMode=ESearchMode::Exact)
```

[Разбор связанной реализации](symbols-0721.md#sym-720649)

Комментарий исходника

```
Removes all bindings to target path.
@param InTargetPath Target property path.
@param InSearchMode Requirement for InTargetPath to be considered a match for a binding
```

<a id="sym-720757"></a>

## FPropertyBindingBindingCollection::RemoveBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 92 · prototype

```
void FPropertyBindingBindingCollection::RemoveBindings(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

[Разбор связанной реализации](symbols-0721.md#sym-720652)

Комментарий исходника

```
Removes all bindings that match the predicate
@param InPredicate Predicate to validate the binding
```

<a id="sym-720758"></a>

## FPropertyBindingBindingCollection::RemoveInvalidBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 114 · prototype

```
void FPropertyBindingBindingCollection::RemoveInvalidBindings(const TMap<FGuid,const FPropertyBindingDataView> & InValidStructs,EInvalidBindingCriteria InCriteria=EInvalidBindingCriteria::Default)
```

[Разбор связанной реализации](symbols-0721.md#sym-720669)

Комментарий исходника

```
Removes bindings which do not point to valid structs IDs.
@param InValidStructs Set of struct IDs that are currently valid.
@param InCriteria Rules for what bindings are regarded as invalid
```

<a id="sym-720759"></a>

## FPropertyBindingBindingCollection::HasBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 120 · prototype

```
bool FPropertyBindingBindingCollection::HasBinding(const FPropertyBindingPath & InTargetPath,ESearchMode InSearchMode=ESearchMode::Exact) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720659)

Комментарий исходника

```
Has any binding to the target path.
@return True of the target path has any bindings.
```

<a id="sym-720760"></a>

## FPropertyBindingBindingCollection::FindBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 125 · prototype

```
const FPropertyBindingBinding * FPropertyBindingBindingCollection::FindBinding(const FPropertyBindingPath & InTargetPath,ESearchMode InSearchMode=ESearchMode::Exact) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720662)

Комментарий исходника

```
@return binding to the target path.
```

<a id="sym-720761"></a>

## FPropertyBindingBindingCollection::CopyBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 133 · prototype

```
void FPropertyBindingBindingCollection::CopyBindings(const FGuid InFromStructID,const FGuid InToStructID)
```

[Разбор связанной реализации](symbols-0721.md#sym-720653)

Комментарий исходника

```
Copies property bindings from an existing struct to another.
Overrides a binding to a specific property if it already exists in InToStructID.
@param InFromStructID ID of the struct to copy from.
@param InToStructID ID of the struct to copy to.
```

<a id="sym-720762"></a>

## FPropertyBindingBindingCollection::GetBindingSource

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 138 · prototype

```
const FPropertyBindingPath * FPropertyBindingBindingCollection::GetBindingSource(const FPropertyBindingPath & InTargetPath) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720665)

Комментарий исходника

```
@return Source path for given target path, or null if binding does not exist.
```

<a id="sym-720763"></a>

## FPropertyBindingBindingCollection::GetBindingsFor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 145 · prototype

```
void FPropertyBindingBindingCollection::GetBindingsFor(const FGuid InStructID,TArray<const FPropertyBindingBinding * > & OutBindings) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720667)

Комментарий исходника

```
Returns all pointers to bindings for a specified structs based in struct ID.
@param InStructID ID of the struct to find bindings for.
@param OutBindings Bindings for specified struct.
```

<a id="sym-720764"></a>

## FPropertyBindingBindingCollection::AddBindingInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 148 · prototype

```
FPropertyBindingBinding * FPropertyBindingBindingCollection::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

Явное объявление · строки 148–148

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720765"></a>

## FPropertyBindingBindingCollection::CopyBindingsInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 149 · prototype

```
void FPropertyBindingBindingCollection::CopyBindingsInternal(const FGuid InFromStructID,const FGuid InToStructID)
```

[Разбор связанной реализации](symbols-0721.md#sym-720654)

<a id="sym-720766"></a>

## FPropertyBindingBindingCollection::RemoveBindingsInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 150 · prototype

```
void FPropertyBindingBindingCollection::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

Явное объявление · строки 150–150

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720767"></a>

## FPropertyBindingBindingCollection::HasBindingInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 151 · prototype

```
bool FPropertyBindingBindingCollection::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Явное объявление · строки 151–151

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720768"></a>

## FPropertyBindingBindingCollection::FindBindingInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 152 · prototype

```
const FPropertyBindingBinding * FPropertyBindingBindingCollection::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Явное объявление · строки 152–152

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720769"></a>

## FPropertyBindingBindingCollection::CopyBindingsImplementation

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 155 · prototype

```
void FPropertyBindingBindingCollection::CopyBindingsImplementation(const FGuid InFromStructID,const FGuid InToStructID,TFunctionRef<bool (const FPropertyBindingBinding & Binding)> CanCopy)
```

[Разбор связанной реализации](symbols-0721.md#sym-720656)

Комментарий исходника

```
Copies property bindings from an existing struct to another.
```

<a id="sym-720770"></a>

## FPropertyBindingBindingCollection::UpdateSegmentsForNewlyAddedBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 158 · prototype

```
void FPropertyBindingBindingCollection::UpdateSegmentsForNewlyAddedBinding(FPropertyBindingBinding & AddedBinding)
```

[Разбор связанной реализации](symbols-0721.md#sym-720658)

Комментарий исходника

```
Update newly added binding's segments from struct value so that the segments are up to date.
```

<a id="sym-720771"></a>

## FPropertyBindingBindingCollection::GetLogOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 160 · prototype

```
const UObject * FPropertyBindingBindingCollection::GetLogOwner() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720647)

<a id="sym-720772"></a>

## FPropertyBindingBindingCollection::AddCopyBatch

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 163 · function

```
FPropertyBindingCopyInfoBatch & FPropertyBindingBindingCollection::AddCopyBatch()
```

Возвращает результат CopyBatches.AddDefaulted_GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–166

```
165 Возвращает CopyBatches.AddDefaulted_GetRef()
```

<a id="sym-720773"></a>

## FPropertyBindingBindingCollection::GetNumCopyBatches

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 168 · function

```
int32 FPropertyBindingBindingCollection::GetNumCopyBatches() const
```

Возвращает результат CopyBatches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает CopyBatches.Num()
```

<a id="sym-720774"></a>

## FPropertyBindingBindingCollection::GetCopyBatches

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 173 · function

```
const TArray<FPropertyBindingCopyInfoBatch> & FPropertyBindingBindingCollection::GetCopyBatches() const
```

Границы Ctags · строки 173–176

```
175 Возвращает CopyBatches
```

<a id="sym-720775"></a>

## FPropertyBindingBindingCollection::GetMutableCopyBatches

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 178 · function

```
TArray<FPropertyBindingCopyInfoBatch> & FPropertyBindingBindingCollection::GetMutableCopyBatches()
```

Границы Ctags · строки 178–181

```
180 Возвращает CopyBatches
```

<a id="sym-720776"></a>

## FPropertyBindingBindingCollection::GetNumBindableStructDescriptors

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 184 · prototype

```
int32 FPropertyBindingBindingCollection::GetNumBindableStructDescriptors() const
```

Явное объявление · строки 184–184

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720777"></a>

## FPropertyBindingBindingCollection::GetBindableStructDescriptorFromHandle

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 186 · prototype

```
const FPropertyBindingBindableStructDescriptor * FPropertyBindingBindingCollection::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

Явное объявление · строки 186–186

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720778"></a>

## FPropertyBindingBindingCollection::GetNumBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 189 · prototype

```
int32 FPropertyBindingBindingCollection::GetNumBindings() const
```

Явное объявление · строки 189–189

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720779"></a>

## FPropertyBindingBindingCollection::ForEachBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 198 · prototype

```
void FPropertyBindingBindingCollection::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

Явное объявление · строки 198–198

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720780"></a>

## FPropertyBindingBindingCollection::ForEachBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 209 · prototype

```
void FPropertyBindingBindingCollection::ForEachBinding(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

Явное объявление · строки 209–209

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720781"></a>

## FPropertyBindingBindingCollection::ForEachMutableBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 218 · prototype

```
void FPropertyBindingBindingCollection::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

Явное объявление · строки 218–218

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720782"></a>

## FPropertyBindingBindingCollection::VisitBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 228 · prototype

```
void FPropertyBindingBindingCollection::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

Явное объявление · строки 228–228

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720783"></a>

## FPropertyBindingBindingCollection::VisitBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 240 · prototype

```
void FPropertyBindingBindingCollection::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

Явное объявление · строки 240–240

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720784"></a>

## FPropertyBindingBindingCollection::VisitMutableBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 251 · prototype

```
void FPropertyBindingBindingCollection::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

Явное объявление · строки 251–251

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-720785"></a>

## FPropertyBindingBindingCollection::Reset

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 256 · prototype

```
void FPropertyBindingBindingCollection::Reset()
```

[Разбор связанной реализации](symbols-0721.md#sym-720673)

Комментарий исходника

```
Clears all bindings and related data.
```

<a id="sym-720786"></a>

## FPropertyBindingBindingCollection::OnReset

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 261 · function

```
void FPropertyBindingBindingCollection::OnReset()
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-720787"></a>

## FPropertyBindingBindingCollection::ResolvePaths

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 269 · prototype

```
bool FPropertyBindingBindingCollection::ResolvePaths()
```

[Разбор связанной реализации](symbols-0721.md#sym-720674)

Комментарий исходника

```
Resolves paths to indirections.
@return True if resolve succeeded.
```

<a id="sym-720788"></a>

## FPropertyBindingBindingCollection::OnResolvingPaths

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 275 · function

```
bool FPropertyBindingBindingCollection::OnResolvingPaths()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 275–278

```
277 Возвращает true
```

<a id="sym-720789"></a>

## FPropertyBindingBindingCollection::IsValid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 283 · function

```
bool FPropertyBindingBindingCollection::IsValid() const
```

AST · строки 283–286

```
285 Возвращает bBindingsResolved
```

<a id="sym-720790"></a>

## FPropertyBindingBindingCollection::CopyProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 295 · prototype

```
bool FPropertyBindingBindingCollection::CopyProperty(const FPropertyBindingCopyInfo & Copy,FPropertyBindingDataView SourceStructView,FPropertyBindingDataView TargetStructView) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720682)

Комментарий исходника

```
Copies a property from Source to Target based on the provided Copy.
@param Copy Describes which parameter and how is copied.
@param SourceStructView Pointer and type for the source containing the property to be copied.
@param TargetStructView Pointer and type for the target containing the property to be copied.
@return true if the property was copied successfully.
```

<a id="sym-720791"></a>

## FPropertyBindingBindingCollection::GetBatch

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 298 · function

```
const FPropertyBindingCopyInfoBatch & FPropertyBindingBindingCollection::GetBatch(const FPropertyBindingIndex16 TargetBatchIndex) const
```

Границы Ctags · строки 298–302

```
300 Вызывает check(TargetBatchIndex.IsValid())
301 Возвращает CopyBatches[TargetBatchIndex.Get()]
```

<a id="sym-720792"></a>

## FPropertyBindingBindingCollection::GetBatchCopies

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 305 · function

```
TConstArrayView<FPropertyBindingCopyInfo> FPropertyBindingBindingCollection::GetBatchCopies(const FPropertyBindingIndex16 TargetBatchIndex) const
```

AST · строки 305–308

```
307 Возвращает GetBatchCopies(GetBatch(TargetBatchIndex))
```

<a id="sym-720793"></a>

## FPropertyBindingBindingCollection::GetBatchCopies

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 311 · function

```
TConstArrayView<FPropertyBindingCopyInfo> FPropertyBindingBindingCollection::GetBatchCopies(const FPropertyBindingCopyInfoBatch & Batch) const
```

AST · строки 311–319

```
313 Объявляет — const int32 Count = Batch.BindingsEnd.Get() - Batch.BindingsBegin.Get();
314 Если (Count == 0)
316   Возвращает {}
318 Возвращает MakeArrayView(&PropertyCopies[Batch.BindingsBegin.Get()], Count)
```

<a id="sym-720794"></a>

## FPropertyBindingBindingCollection::ResetObjects

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 327 · prototype

```
bool FPropertyBindingBindingCollection::ResetObjects(const FPropertyBindingIndex16 TargetBatchIndex,FPropertyBindingDataView TargetStructView) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720685)

Комментарий исходника

```
Resets copied properties in TargetStructView. Can be used e.g. to erase UObject references.
@param TargetBatchIndex Batch index to copy (see FStateTreePropertyBindingCompiler).
@param TargetStructView View to struct where properties are copied to.
@return true if all resets succeeded (a reset can fail e.g. if source or destination struct view is invalid).
```

<a id="sym-720795"></a>

## FPropertyBindingBindingCollection::ContainsAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 332 · prototype

```
bool FPropertyBindingBindingCollection::ContainsAnyStruct(const TSet<const UStruct * > & InStructs) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720686)

Комментарий исходника

```
@return true if any of the elements in the property bindings contains any of the structs in the set.
```

<a id="sym-720796"></a>

## FPropertyBindingBindingCollection::ResolveBindingCopyInfo

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 343 · prototype

```
bool FPropertyBindingBindingCollection::ResolveBindingCopyInfo(const FPropertyBindingBinding & InResolvedBinding,const FPropertyBindingPathIndirection & InBindingSourceLeafIndirection,const FPropertyBindingPathIndirection & InBindingTargetLeafIndirection,FPropertyBindingCopyInfo & OutCopyInfo)
```

[Разбор связанной реализации](symbols-0721.md#sym-720690)

Комментарий исходника

```
Resolves copy info for a resolved binding.
Will resolve CopyType, CopySize and Leaf Properties. The other information has already been set in ResolvePaths.
@param InResolvedBinding Resolved Binding corresponding to the resulting copy type,
@param InBindingSourceLeafIndirection Property path indirections of the leaf property of binding source,
@param InBindingTargetLeafIndirection Property path indirections of the leaf property of binding target.
@param OutCopyInfo Resulting copy type.
@return true if copy was resolved, or false if no copy could be resolved.
```

<a id="sym-720797"></a>

## FPropertyBindingBindingCollection::ResolveCopyType

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 346 · function

```
bool FPropertyBindingBindingCollection::ResolveCopyType(const FPropertyBindingPathIndirection & SourceIndirection,const FPropertyBindingPathIndirection & TargetIndirection,FPropertyBindingCopyInfo & OutCopy,const UScriptStruct * StructReferenceType=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 346–349

```
348 Возвращает false
```

<a id="sym-720798"></a>

## FPropertyBindingBindingCollection::DebugAsString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 353 · prototype

```
FString FPropertyBindingBindingCollection::DebugAsString() const
```

[Разбор связанной реализации](symbols-0721.md#sym-720691)

<a id="sym-720799"></a>

## FPropertyBindingBindingCollection::ResolvePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 356 · prototype

```
bool FPropertyBindingBindingCollection::ResolvePath(const UStruct * Struct,const FPropertyBindingPath & Path,FPropertyBindingPropertyIndirection & OutFirstIndirection,FPropertyBindingPathIndirection & OutLeafIndirection)
```

[Разбор связанной реализации](symbols-0721.md#sym-720676)

<a id="sym-720800"></a>

## FPropertyBindingBindingCollection::ResolvePath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 357 · prototype

```
bool FPropertyBindingBindingCollection::ResolvePath(const FPropertyBindingDataView DataView,const FPropertyBindingPath & Path,FPropertyBindingPropertyIndirection & OutFirstIndirection,FPropertyBindingPathIndirection & OutLeafIndirection)
```

[Разбор связанной реализации](symbols-0721.md#sym-720677)

<a id="sym-720801"></a>

## FPropertyBindingBindingCollection::ResolveCopyInfoBetweenIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 366 · prototype

```
bool FPropertyBindingBindingCollection::ResolveCopyInfoBetweenIndirections(const FPropertyBindingPathIndirection & InSourceIndirection,const FPropertyBindingPathIndirection & InTargetIndirection,FPropertyBindingCopyInfo & OutCopyInfo) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720678)

Комментарий исходника

```
Resolves what kind of copy type to use between specified property indirections and what should be the correct copy size.
@param InSourceIndirection Leaf path indirection of the copy source,
@param InTargetIndirection Leaf path indirection of the copy target.
@param OutCopyInfo copy info to resolve
@return true if it was resolved, or false if it cannot be resolved between paths.
```

<a id="sym-720802"></a>

## FPropertyBindingBindingCollection::PerformCopy

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 368 · prototype

```
bool FPropertyBindingBindingCollection::PerformCopy(const FPropertyBindingCopyInfo & Copy,uint8 * SourceAddress,uint8 * TargetAddress) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720680)

<a id="sym-720803"></a>

## FPropertyBindingBindingCollection::PerformResetObjects

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 369 · prototype

```
void FPropertyBindingBindingCollection::PerformResetObjects(const FPropertyBindingCopyInfo & Copy,uint8 * TargetAddress) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720683)

<a id="sym-720804"></a>

## FPropertyBindingBindingCollection::GetAddress

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 370 · prototype

```
uint8 * FPropertyBindingBindingCollection::GetAddress(FPropertyBindingDataView InStructView,const FPropertyBindingPropertyIndirection & FirstIndirection,const FProperty * LeafProperty) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720679)

<a id="sym-720805"></a>

## FPropertyBindingBindingCollection::VisitSourceStructDescriptorInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollection.h, строка 372 · function

```
void FPropertyBindingBindingCollection::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor & Descriptor)> InFunction) const
```

AST · строки 372–374

```
373 Пустое тело функции.
```

<a id="sym-720806"></a>

## IPropertyBindingBindingCollectionOwner::GetBindingDataView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 52 · function

```
bool IPropertyBindingBindingCollectionOwner::GetBindingDataView(const FPropertyBindingBinding & InBinding,EBindingSide InSide,FPropertyBindingDataView & OutDataView)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-720807"></a>

## IPropertyBindingBindingCollectionOwner::GetBindableStructs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 64 · prototype

```
void IPropertyBindingBindingCollectionOwner::GetBindableStructs(const FGuid InTargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720808"></a>

## IPropertyBindingBindingCollectionOwner::GetBindableStructByID

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 72 · prototype

```
bool IPropertyBindingBindingCollectionOwner::GetBindableStructByID(const FGuid InStructID,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutStructDesc) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720809"></a>

## IPropertyBindingBindingCollectionOwner::GetBindingDataViewByID

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 80 · prototype

```
bool IPropertyBindingBindingCollectionOwner::GetBindingDataViewByID(const FGuid InStructID,FPropertyBindingDataView & OutDataView) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720810"></a>

## IPropertyBindingBindingCollectionOwner::GetEditorPropertyBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 83 · prototype

```
FPropertyBindingBindingCollection * IPropertyBindingBindingCollectionOwner::GetEditorPropertyBindings()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720811"></a>

## IPropertyBindingBindingCollectionOwner::GetEditorPropertyBindings

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 86 · prototype

```
const FPropertyBindingBindingCollection * IPropertyBindingBindingCollectionOwner::GetEditorPropertyBindings() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720812"></a>

## IPropertyBindingBindingCollectionOwner::CanCreateParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 93 · function

```
bool IPropertyBindingBindingCollectionOwner::CanCreateParameter(const FGuid InStructID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-720813"></a>

## IPropertyBindingBindingCollectionOwner::OnPromotingToParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 102 · prototype

```
UE_API void IPropertyBindingBindingCollectionOwner::OnPromotingToParameter(FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-0721.md#sym-720694)

Комментарий исходника

```
Called when a property is being promoted to a parameter.
@param PropertyDesc The newly created property descriptor
```

<a id="sym-720814"></a>

## IPropertyBindingBindingCollectionOwner::CreateParametersForStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 109 · prototype

```
void IPropertyBindingBindingCollectionOwner::CreateParametersForStruct(const FGuid InStructID,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-720815"></a>

## IPropertyBindingBindingCollectionOwner::GetFallbackStructID

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 112 · function

```
FGuid IPropertyBindingBindingCollectionOwner::GetFallbackStructID() const
```

AST · строки 112–116

```
115 Возвращает {}
```

<a id="sym-720816"></a>

## IPropertyBindingBindingCollectionOwner::AppendBindablePropertyFunctionStructs

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 119 · function

```
void IPropertyBindingBindingCollectionOwner::AppendBindablePropertyFunctionStructs(TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & InOutStructs) const
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-720817"></a>

## IPropertyBindingBindingCollectionOwner::OnPropertyBindingChanged

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingBindingCollectionOwner.h, строка 124 · function

```
void IPropertyBindingBindingCollectionOwner::OnPropertyBindingChanged(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-720818"></a>

## FPropertyBindingDataView::FPropertyBindingDataView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 18 · prototype

```
FPropertyBindingDataView::FPropertyBindingDataView()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720819"></a>

## FPropertyBindingDataView::FPropertyBindingDataView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 26 · function

```
FPropertyBindingDataView::FPropertyBindingDataView(const UStruct * InStruct,void * InMemory)
```

AST · строки 26–30

```
26 Инициализирует — : Struct(InStruct), Memory(InMemory)
29 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-720820"></a>

## FPropertyBindingDataView::FPropertyBindingDataView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 33 · function

```
FPropertyBindingDataView::FPropertyBindingDataView(UObject * Object)
```

AST · строки 33–37

```
33 Инициализирует — : Struct(Object ? Object->GetClass() : nullptr), Memory(Object)
36 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-720821"></a>

## FPropertyBindingDataView::FPropertyBindingDataView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 40 · function

```
FPropertyBindingDataView::FPropertyBindingDataView(const FStructView StructView)
```

AST · строки 40–44

```
40 Инициализирует — : Struct(StructView.GetScriptStruct()), Memory(StructView.GetMemory())
43 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-720822"></a>

## FPropertyBindingDataView::FPropertyBindingDataView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 47 · function

```
FPropertyBindingDataView::FPropertyBindingDataView(FInstancedStruct & InstancedStruct)
```

AST · строки 47–51

```
47 Инициализирует — : Struct(InstancedStruct.GetScriptStruct()), Memory(InstancedStruct.GetMutableMemory())
50 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-720823"></a>

## FPropertyBindingDataView::IsValid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 57 · function

```
bool FPropertyBindingDataView::IsValid() const
```

AST · строки 57–60

```
59 Возвращает Memory != nullptr && Struct != nullptr
```

<a id="sym-720824"></a>

## FPropertyBindingDataView::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 66 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,const T &>::Type FPropertyBindingDataView::Get() const
```

AST · строки 66–72

```
68 Вызывает check(Memory != nullptr)
69 Вызывает check(Struct != nullptr)
70 Вызывает check(Struct->IsChildOf(T::StaticClass()))
71 Возвращает *((T*)Memory)
```

<a id="sym-720825"></a>

## FPropertyBindingDataView::GetMutable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 75 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,T &>::Type FPropertyBindingDataView::GetMutable() const
```

AST · строки 75–81

```
77 Вызывает check(Memory != nullptr)
78 Вызывает check(Struct != nullptr)
79 Вызывает check(Struct->IsChildOf(T::StaticClass()))
80 Возвращает *((T*)Memory)
```

<a id="sym-720826"></a>

## FPropertyBindingDataView::GetPtr

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 84 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,const T * >::Type FPropertyBindingDataView::GetPtr() const
```

AST · строки 84–90

```
87 Вызывает check(!Memory || (Memory && Struct))
88 Вызывает check(!Struct || Struct->IsChildOf(T::StaticClass()))
89 Возвращает ((T*)Memory)
```

<a id="sym-720827"></a>

## FPropertyBindingDataView::GetMutablePtr

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 93 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,T * >::Type FPropertyBindingDataView::GetMutablePtr() const
```

AST · строки 93–99

```
96 Вызывает check(!Memory || (Memory && Struct))
97 Вызывает check(!Struct || Struct->IsChildOf(T::StaticClass()))
98 Возвращает ((T*)Memory)
```

<a id="sym-720828"></a>

## FPropertyBindingDataView::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 105 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived &&!TIsIInterface<T>::Value,const T &>::Type FPropertyBindingDataView::Get() const
```

AST · строки 105–111

```
107 Вызывает check(Memory != nullptr)
108 Вызывает check(Struct != nullptr)
109 Вызывает check(Struct->IsChildOf(T::StaticStruct()))
110 Возвращает *((T*)Memory)
```

<a id="sym-720829"></a>

## FPropertyBindingDataView::GetMutable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 114 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived &&!TIsIInterface<T>::Value,T &>::Type FPropertyBindingDataView::GetMutable() const
```

AST · строки 114–120

```
116 Вызывает check(Memory != nullptr)
117 Вызывает check(Struct != nullptr)
118 Вызывает check(Struct->IsChildOf(T::StaticStruct()))
119 Возвращает *((T*)Memory)
```

<a id="sym-720830"></a>

## FPropertyBindingDataView::GetPtr

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 123 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived &&!TIsIInterface<T>::Value,const T * >::Type FPropertyBindingDataView::GetPtr() const
```

AST · строки 123–129

```
126 Вызывает check(!Memory || (Memory && Struct))
127 Вызывает check(!Struct || Struct->IsChildOf(T::StaticStruct()))
128 Возвращает ((T*)Memory)
```

<a id="sym-720831"></a>

## FPropertyBindingDataView::GetMutablePtr

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 132 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived &&!TIsIInterface<T>::Value,T * >::Type FPropertyBindingDataView::GetMutablePtr() const
```

AST · строки 132–138

```
135 Вызывает check(!Memory || (Memory && Struct))
136 Вызывает check(!Struct || Struct->IsChildOf(T::StaticStruct()))
137 Возвращает ((T*)Memory)
```

<a id="sym-720832"></a>

## FPropertyBindingDataView::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 144 · function

```
TEnableIf<TIsIInterface<T>::Value,const T &>::Type FPropertyBindingDataView::Get() const
```

AST · строки 144–149

```
146 Вызывает check(!Memory || (Memory && Struct))
147 Вызывает check(Struct->IsChildOf(UObject::StaticClass()) && ((UClass*)Struct)->ImplementsInterface(T::UClassType::StaticClass()))
148 Возвращает *(T*)((UObject*)Memory)->GetInterfaceAddress(T::UClassType::StaticClass())
```

<a id="sym-720833"></a>

## FPropertyBindingDataView::GetMutable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 152 · function

```
TEnableIf<TIsIInterface<T>::Value,T &>::Type FPropertyBindingDataView::GetMutable() const
```

AST · строки 152–157

```
154 Вызывает check(!Memory || (Memory && Struct))
155 Вызывает check(Struct->IsChildOf(UObject::StaticClass()) && ((UClass*)Struct)->ImplementsInterface(T::UClassType::StaticClass()))
156 Возвращает *(T*)((UObject*)Memory)->GetInterfaceAddress(T::UClassType::StaticClass())
```

<a id="sym-720834"></a>

## FPropertyBindingDataView::GetPtr

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 160 · function

```
TEnableIf<TIsIInterface<T>::Value,const T * >::Type FPropertyBindingDataView::GetPtr() const
```

AST · строки 160–165

```
162 Вызывает check(!Memory || (Memory && Struct))
163 Вызывает check(Struct->IsChildOf(UObject::StaticClass()) && ((UClass*)Struct)->ImplementsInterface(T::UClassType::StaticClass()))
164 Возвращает (T*)((UObject*)Memory)->GetInterfaceAddress(T::UClassType::StaticClass())
```

<a id="sym-720835"></a>

## FPropertyBindingDataView::GetMutablePtr

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 168 · function

```
TEnableIf<TIsIInterface<T>::Value,T * >::Type FPropertyBindingDataView::GetMutablePtr() const
```

AST · строки 168–173

```
170 Вызывает check(!Memory || (Memory && Struct))
171 Вызывает check(Struct->IsChildOf(UObject::StaticClass()) && ((UClass*)Struct)->ImplementsInterface(T::UClassType::StaticClass()))
172 Возвращает (T*)((UObject*)Memory)->GetInterfaceAddress(T::UClassType::StaticClass())
```

<a id="sym-720836"></a>

## FPropertyBindingDataView::GetStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 176 · function

```
const UStruct * FPropertyBindingDataView::GetStruct() const
```

AST · строки 176–179

```
178 Возвращает Struct
```

<a id="sym-720837"></a>

## FPropertyBindingDataView::GetMemory

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 182 · function

```
const void * FPropertyBindingDataView::GetMemory() const
```

AST · строки 182–185

```
184 Возвращает Memory
```

<a id="sym-720838"></a>

## FPropertyBindingDataView::GetMutableMemory

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingDataView.h, строка 188 · function

```
void * FPropertyBindingDataView::GetMutableMemory() const
```

AST · строки 188–191

```
190 Возвращает Memory
```

<a id="sym-720839"></a>

## FPropertyBindingPathIndirection::FPropertyBindingPathIndirection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 28 · prototype

```
FPropertyBindingPathIndirection::FPropertyBindingPathIndirection()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720840"></a>

## FPropertyBindingPathIndirection::FPropertyBindingPathIndirection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 29 · function

```
FPropertyBindingPathIndirection::FPropertyBindingPathIndirection(const UStruct * InContainerStruct)
```

AST · строки 29–32

```
30 Инициализирует — : ContainerStruct(InContainerStruct)
31 Пустое тело функции.
```

<a id="sym-720841"></a>

## FPropertyBindingPathIndirection::GetProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 34 · function

```
const FProperty * FPropertyBindingPathIndirection::GetProperty() const
```

AST · строки 34–37

```
36 Возвращает Property
```

<a id="sym-720842"></a>

## FPropertyBindingPathIndirection::GetContainerAddress

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 39 · function

```
const void * FPropertyBindingPathIndirection::GetContainerAddress() const
```

AST · строки 39–42

```
41 Возвращает ContainerAddress
```

<a id="sym-720843"></a>

## FPropertyBindingPathIndirection::GetInstanceStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 44 · function

```
const UStruct * FPropertyBindingPathIndirection::GetInstanceStruct() const
```

AST · строки 44–47

```
46 Возвращает InstanceStruct
```

<a id="sym-720844"></a>

## FPropertyBindingPathIndirection::GetContainerStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 49 · function

```
const UStruct * FPropertyBindingPathIndirection::GetContainerStruct() const
```

AST · строки 49–52

```
51 Возвращает ContainerStruct
```

<a id="sym-720845"></a>

## FPropertyBindingPathIndirection::GetArrayIndex

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 54 · function

```
int32 FPropertyBindingPathIndirection::GetArrayIndex() const
```

AST · строки 54–57

```
56 Возвращает ArrayIndex
```

<a id="sym-720846"></a>

## FPropertyBindingPathIndirection::GetPropertyOffset

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 59 · function

```
int32 FPropertyBindingPathIndirection::GetPropertyOffset() const
```

AST · строки 59–62

```
61 Возвращает PropertyOffset
```

<a id="sym-720847"></a>

## FPropertyBindingPathIndirection::GetPathSegmentIndex

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 64 · function

```
int32 FPropertyBindingPathIndirection::GetPathSegmentIndex() const
```

AST · строки 64–67

```
66 Возвращает PathSegmentIndex
```

<a id="sym-720848"></a>

## FPropertyBindingPathIndirection::GetAccessType

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 69 · function

```
EPropertyBindingPropertyAccessType FPropertyBindingPathIndirection::GetAccessType() const
```

AST · строки 69–72

```
71 Возвращает AccessType
```

<a id="sym-720849"></a>

## FPropertyBindingPathIndirection::GetPropertyAddress

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 74 · function

```
const void * FPropertyBindingPathIndirection::GetPropertyAddress() const
```

AST · строки 74–77

```
76 Возвращает (uint8*)ContainerAddress + PropertyOffset
```

<a id="sym-720850"></a>

## FPropertyBindingPathIndirection::GetMutablePropertyAddress

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 79 · function

```
void * FPropertyBindingPathIndirection::GetMutablePropertyAddress() const
```

AST · строки 79–82

```
81 Возвращает (uint8*)ContainerAddress + PropertyOffset
```

<a id="sym-720851"></a>

## FPropertyBindingPathIndirection::GetDisplayName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 85 · function

```
FName FPropertyBindingPathIndirection::GetDisplayName() const
```

AST · строки 85–88

```
87 Возвращает DisplayName
```

<a id="sym-720852"></a>

## FPropertyBindingPathIndirection::GetRedirectedName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 90 · function

```
FName FPropertyBindingPathIndirection::GetRedirectedName() const
```

AST · строки 90–93

```
92 Возвращает RedirectedName
```

<a id="sym-720853"></a>

## FPropertyBindingPathIndirection::GetPropertyGuid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 95 · function

```
FGuid FPropertyBindingPathIndirection::GetPropertyGuid() const
```

AST · строки 95–98

```
97 Возвращает PropertyGuid
```

<a id="sym-720854"></a>

## FPropertyBindingPathSegment::FPropertyBindingPathSegment

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 145 · prototype

```
FPropertyBindingPathSegment::FPropertyBindingPathSegment()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720855"></a>

## FPropertyBindingPathSegment::FPropertyBindingPathSegment

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 147 · function

```
FPropertyBindingPathSegment::FPropertyBindingPathSegment(const FName InName,const int32 InArrayIndex=INDEX_NONE)
```

AST · строки 147–151

```
148 Инициализирует — : Name(InName) , ArrayIndex(InArrayIndex)
150 Пустое тело функции.
```

<a id="sym-720856"></a>

## FPropertyBindingPathSegment::FPropertyBindingPathSegment

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 153 · function

```
FPropertyBindingPathSegment::FPropertyBindingPathSegment(const FName InName,const int32 InArrayIndex,const UStruct * InInstanceStruct,const EPropertyBindingPropertyAccessType InAccessType)
```

AST · строки 153–159

```
154 Инициализирует — : Name(InName) , ArrayIndex(InArrayIndex) , InstanceStruct(InInstanceStruct) , InstancedStructAccessType(InAccessType)
158 Пустое тело функции.
```

<a id="sym-720857"></a>

## FPropertyBindingPathSegment::operator ==

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 161 · function

```
bool FPropertyBindingPathSegment::operator ==(const FPropertyBindingPathSegment & RHS) const
```

AST · строки 161–164

```
163 Возвращает Name == RHS.Name && InstanceStruct == RHS.InstanceStruct && ArrayIndex == RHS.ArrayIndex
```

<a id="sym-720858"></a>

## FPropertyBindingPathSegment::operator !=

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 166 · function

```
bool FPropertyBindingPathSegment::operator !=(const FPropertyBindingPathSegment & RHS) const
```

AST · строки 166–169

```
168 Возвращает !(*this == RHS)
```

<a id="sym-720859"></a>

## FPropertyBindingPathSegment::SetName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 171 · function

```
void FPropertyBindingPathSegment::SetName(const FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в Name значение InName
```

<a id="sym-720860"></a>

## FPropertyBindingPathSegment::GetName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 176 · function

```
FName FPropertyBindingPathSegment::GetName() const
```

AST · строки 176–179

```
178 Возвращает Name
```

<a id="sym-720861"></a>

## FPropertyBindingPathSegment::SetArrayIndex

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 181 · function

```
void FPropertyBindingPathSegment::SetArrayIndex(const int32 InArrayIndex)
```

Выполняет присваивание ArrayIndex из InArrayIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в ArrayIndex значение InArrayIndex
```

<a id="sym-720862"></a>

## FPropertyBindingPathSegment::GetArrayIndex

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 186 · function

```
int32 FPropertyBindingPathSegment::GetArrayIndex() const
```

AST · строки 186–189

```
188 Возвращает ArrayIndex
```

<a id="sym-720863"></a>

## FPropertyBindingPathSegment::SetInstanceStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 191 · function

```
void FPropertyBindingPathSegment::SetInstanceStruct(const UStruct * InInstanceStruct,const EPropertyBindingPropertyAccessType InAccessType=EPropertyBindingPropertyAccessType::StructInstance)
```

AST · строки 191–195

```
193 Записывает в InstanceStruct значение InInstanceStruct
194 Записывает в InstancedStructAccessType значение InAccessType
```

<a id="sym-720864"></a>

## FPropertyBindingPathSegment::GetInstanceStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 197 · function

```
const UStruct * FPropertyBindingPathSegment::GetInstanceStruct() const
```

AST · строки 197–200

```
199 Возвращает InstanceStruct
```

<a id="sym-720865"></a>

## FPropertyBindingPathSegment::GetInstancedStructAccessType

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 202 · function

```
EPropertyBindingPropertyAccessType FPropertyBindingPathSegment::GetInstancedStructAccessType() const
```

AST · строки 202–205

```
204 Возвращает InstancedStructAccessType
```

<a id="sym-720866"></a>

## FPropertyBindingPathSegment::GetDisplayName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 208 · function

```
FName FPropertyBindingPathSegment::GetDisplayName() const
```

AST · строки 208–211

```
210 Возвращает DisplayName
```

<a id="sym-720867"></a>

## FPropertyBindingPathSegment::SetDisplayName

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 213 · function

```
void FPropertyBindingPathSegment::SetDisplayName(const FName InName)
```

Выполняет присваивание DisplayName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в DisplayName значение InName
```

<a id="sym-720868"></a>

## FPropertyBindingPathSegment::GetPropertyGuid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 218 · function

```
FGuid FPropertyBindingPathSegment::GetPropertyGuid() const
```

AST · строки 218–221

```
220 Возвращает PropertyGuid
```

<a id="sym-720869"></a>

## FPropertyBindingPathSegment::SetPropertyGuid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 223 · function

```
void FPropertyBindingPathSegment::SetPropertyGuid(const FGuid NewGuid)
```

Выполняет присваивание PropertyGuid из NewGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в PropertyGuid значение NewGuid
```

<a id="sym-720870"></a>

## FPropertyBindingPath::FPropertyBindingPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 270 · prototype

```
FPropertyBindingPath::FPropertyBindingPath()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720871"></a>

## FPropertyBindingPath::FPropertyBindingPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 273 · function

```
FPropertyBindingPath::FPropertyBindingPath(const FGuid InStructID)
```

AST · строки 273–276

```
274 Инициализирует — : StructID(InStructID)
275 Пустое тело функции.
```

<a id="sym-720872"></a>

## FPropertyBindingPath::FPropertyBindingPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 278 · function

```
FPropertyBindingPath::FPropertyBindingPath(const FGuid InStructID,const FName PropertyName)
```

AST · строки 278–282

```
279 Инициализирует — : StructID(InStructID)
281 Вызывает Segments.Emplace(PropertyName)
```

<a id="sym-720873"></a>

## FPropertyBindingPath::FPropertyBindingPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 284 · function

```
FPropertyBindingPath::FPropertyBindingPath(const FGuid InStructID,TConstArrayView<FPropertyBindingPathSegment> InSegments)
```

AST · строки 284–288

```
285 Инициализирует — : StructID(InStructID) , Segments(InSegments)
287 Пустое тело функции.
```

<a id="sym-720874"></a>

## FPropertyBindingPath::FromString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 296 · prototype

```
UE_API bool FPropertyBindingPath::FromString(const FStringView InPath)
```

[Разбор связанной реализации](symbols-0721.md#sym-720696)

Комментарий исходника

```
Parses path from string. The path should be in format: Foo.Bar[1].Baz
@param InPath Path string to parse
@return true if path was parsed successfully.
```

<a id="sym-720875"></a>

## FPropertyBindingPath::ToString

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 306 · prototype

```
UE_API FString FPropertyBindingPath::ToString(const int32 HighlightedSegment=INDEX_NONE,const TCHAR * HighlightPrefix=nullptr,const TCHAR * HighlightPostfix=nullptr,const bool bOutputInstances=false,const int32 FirstSegment=0) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720705)

Комментарий исходника

```
Returns the property path as a one string. Highlight allows to decorate a specific segment.
@param HighlightedSegment Index of the highlighted path segment
@param HighlightPrefix String to append before highlighted segment
@param HighlightPostfix String to append after highlighted segment
@param bOutputInstances if true, the instance struct types will be output. 
@param FirstSegment Index of the first path segment to be stringified.
```

<a id="sym-720876"></a>

## FPropertyBindingPath::ResolveIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 317 · prototype

```
UE_API bool FPropertyBindingPath::ResolveIndirections(const UStruct * BaseStruct,TArray<FPropertyBindingPathIndirection> & OutIndirections,FString * OutError=nullptr,bool bHandleRedirects=false,bool bResetIndirectionsIfFailed=true) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720707)

Комментарий исходника

```
Resolves the property path against base struct type. The path is assumed to be relative to the BaseStruct.
@param BaseStruct Base struct/class type the path is relative to.
@param OutIndirections Indirections describing how the properties were accessed. 
@param OutError Optional, pointer to string where error will be logged if update fails.
@param bHandleRedirects If true, the method will try to resolve missing properties using core redirects, and properties on Blueprint and User Defined Structs by ID. Available only in editor builds!
@param bResetIndirectionsIfFailed If true, indirections resolved so far will be cleared if the path failed to resolve in the end. 
@return true of path could be resolved against the base value, and instance types were updated.
```

<a id="sym-720877"></a>

## FPropertyBindingPath::ResolveIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 318 · prototype

```
UE_API bool FPropertyBindingPath::ResolveIndirections(const UStruct * BaseStruct,TArray<FPropertyBindingPathIndirection,TInlineAllocator<16>> & OutIndirections,FString * OutError=nullptr,bool bHandleRedirects=false,bool bResetIndirectionsIfFailed=true) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720708)

<a id="sym-720878"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 329 · prototype

```
UE_API bool FPropertyBindingPath::ResolveIndirectionsWithValue(const FPropertyBindingDataView BaseValueView,TArray<FPropertyBindingPathIndirection> & OutIndirections,FString * OutError=nullptr,bool bHandleRedirects=false,bool bResetIndirectionsIfFailed=true) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720712)

Комментарий исходника

```
Resolves the property path against base value. The path is assumed to be relative to the BaseValueView.
@param BaseValueView Base value the path is relative to.
@param OutIndirections Indirections describing how the properties were accessed. 
@param OutError Optional, pointer to string where error will be logged if update fails.
@param bHandleRedirects If true, the method will try to resolve missing properties using core redirects, and properties on Blueprint and User Defined Structs by ID. Available only in editor builds!
@param bResetIndirectionsIfFailed If true, indirections resolved so far will be cleared if the path failed to resolve in the end.
@return true of path could be resolved against the base value, and instance types were updated.
```

<a id="sym-720879"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 330 · prototype

```
UE_API bool FPropertyBindingPath::ResolveIndirectionsWithValue(const FPropertyBindingDataView BaseValueView,TArray<FPropertyBindingPathIndirection,TInlineAllocator<16>> & OutIndirections,FString * OutError=nullptr,bool bHandleRedirects=false,bool bResetIndirectionsIfFailed=true) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720713)

<a id="sym-720880"></a>

## FPropertyBindingPath::UpdateSegments

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 339 · prototype

```
UE_API bool FPropertyBindingPath::UpdateSegments(const UStruct * BaseStruct,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0721.md#sym-720698)

Комментарий исходника

```
Updates property segments from base struct type. The path is expected to be relative to the BaseStruct.
The method handles renamed properties (core redirect, Blueprint, User Defined Structs and Property Bags by ID).
@param BaseStruct Base struct/class type the path is relative to
@param OutError Optional, pointer to string where error will be logged if update fails.
@return true of path could be resolved against the base value, and instance types were updated.
```

<a id="sym-720881"></a>

## FPropertyBindingPath::UpdateSegmentsFromValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 349 · prototype

```
UE_API bool FPropertyBindingPath::UpdateSegmentsFromValue(const FPropertyBindingDataView BaseValueView,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0721.md#sym-720699)

Комментарий исходника

```
Updates property segments from base value. The path is expected to be relative to the base value.
The method updates instance types, and handles renamed properties (core redirect, Blueprint, User Defined Structs and Property Bags by ID).
By storing the instance types on the path, we can resolve the path without the base value later.
@param BaseValueView Base value the path is relative to.
@param OutError Optional, pointer to string where error will be logged if update fails.
@return true of path could be resolved against the base value, and instance types were updated.
```

<a id="sym-720882"></a>

## FPropertyBindingPath::UpdateSegmentsFromIndirections

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 357 · prototype

```
UE_API void FPropertyBindingPath::UpdateSegmentsFromIndirections(const TConstArrayView<FPropertyBindingPathIndirection> & Indirections)
```

[Разбор связанной реализации](symbols-0721.md#sym-720700)

Комментарий исходника

```
Updates property segments from resolved indirections. The path is expected to be relative to the base value.
The method updates instance types, and handles renamed properties (core redirect, Blueprint, User Defined Structs and Property Bags by ID).
By storing the instance types on the path, we can resolve the path without the base value later.
@param Indirections completely resolved indirections
```

<a id="sym-720883"></a>

## FPropertyBindingPath::ContainsAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 364 · prototype

```
UE_API bool FPropertyBindingPath::ContainsAnyStruct(TConstArrayView<const UStruct * > InStructs) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720701)

Комментарий исходника

```
Check if the binding path contains any structs from cached instance struct type.
@param InStructs any structs the binding path may contain
@return true if path contains any struct
```

<a id="sym-720884"></a>

## FPropertyBindingPath::ContainsAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 372 · prototype

```
UE_API bool FPropertyBindingPath::ContainsAnyStruct(TConstArrayView<const UStruct * > InStructs,const UStruct * BaseStruct) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720702)

Комментарий исходника

```
Check if the binding path contains any structs from base struct type.
@param InStructs any structs the binding path may contain
@param BaseStruct Base struct/class type the path is relative to
@return true if path contains any struct
```

<a id="sym-720885"></a>

## FPropertyBindingPath::ContainsAnyStructWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 380 · prototype

```
UE_API bool FPropertyBindingPath::ContainsAnyStructWithValue(TConstArrayView<const UStruct * > InStructs,const FPropertyBindingDataView BaseValueView) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720703)

Комментарий исходника

```
Check if the binding path contains any structs from base value.
@param InStructs any structs the binding path may contain
@param BaseValueView Base value the path is relative to
@return true if path contains any struct
```

<a id="sym-720886"></a>

## FPropertyBindingPath::IndirectionsContainAnyStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 388 · prototype

```
UE_API bool FPropertyBindingPath::IndirectionsContainAnyStruct(TConstArrayView<const UStruct * > InStructs,const TConstArrayView<FPropertyBindingPathIndirection> Indirections)
```

[Разбор связанной реализации](symbols-0721.md#sym-720704)

Комментарий исходника

```
Check if indirections contain any structs. 
@param InStructs any structs the binding path may contain
@param Indirections Indirections resolved so far to check against
@return true if indirections contains any struct
```

<a id="sym-720887"></a>

## FPropertyBindingPath::IsPathEmpty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 391 · function

```
bool FPropertyBindingPath::IsPathEmpty() const
```

Возвращает результат Segments.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает Segments.IsEmpty()
```

<a id="sym-720888"></a>

## FPropertyBindingPath::HasAnyInstancedIndirection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 397 · function

```
bool FPropertyBindingPath::HasAnyInstancedIndirection() const
```

AST · строки 397–403

```
399 Возвращает Segments.ContainsByPredicate([](const FPropertyBindingPathSegment& Segment) { return Segment.GetInstanceStruct() != nullptr; })
```

<a id="sym-720889"></a>

## FPropertyBindingPath::HasAnyInstancedIndirection::__anona3e53c5a0102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 400 · function

```
FPropertyBindingPath::HasAnyInstancedIndirection::__anona3e53c5a0102(const FPropertyBindingPathSegment& Segment)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — []
401 Возвращает Segment.GetInstanceStruct() != nullptr
```

<a id="sym-720890"></a>

## FPropertyBindingPath::Reset

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 406 · function

```
void FPropertyBindingPath::Reset()
```

AST · строки 406–412

```
408 Ветка препроцессора — #if WITH_EDITORONLY_DATA
409   Записывает в StructID значение FGuid()
411 Вызывает Segments.Reset()
```

<a id="sym-720891"></a>

## FPropertyBindingPath::GetStructID

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 415 · function

```
const FGuid & FPropertyBindingPath::GetStructID() const
```

Границы Ctags · строки 415–418

```
417 Возвращает StructID
```

<a id="sym-720892"></a>

## FPropertyBindingPath::SetStructID

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 420 · function

```
void FPropertyBindingPath::SetStructID(const FGuid NewStructID)
```

Выполняет присваивание StructID из NewStructID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–423

```
422 Записывает в StructID значение NewStructID
```

<a id="sym-720893"></a>

## FPropertyBindingPath::GetSegments

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 426 · function

```
TConstArrayView<FPropertyBindingPathSegment> FPropertyBindingPath::GetSegments() const
```

AST · строки 426–429

```
428 Возвращает Segments
```

<a id="sym-720894"></a>

## FPropertyBindingPath::GetMutableSegments

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 431 · function

```
TArrayView<FPropertyBindingPathSegment> FPropertyBindingPath::GetMutableSegments()
```

AST · строки 431–434

```
433 Возвращает Segments
```

<a id="sym-720895"></a>

## FPropertyBindingPath::NumSegments

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 436 · function

```
int32 FPropertyBindingPath::NumSegments() const
```

Возвращает результат Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает Segments.Num()
```

<a id="sym-720896"></a>

## FPropertyBindingPath::GetSegment

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 441 · function

```
const FPropertyBindingPathSegment & FPropertyBindingPath::GetSegment(const int32 Index) const
```

Возвращает результат индексирования Segments значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Segments.

Границы Ctags · строки 441–444

```
443 Возвращает Segments[Index]
```

<a id="sym-720897"></a>

## FPropertyBindingPath::AddPathSegment

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 447 · function

```
void FPropertyBindingPath::AddPathSegment(const FName InName,const int32 InArrayIndex=INDEX_NONE,const UStruct * InInstanceType=nullptr,EPropertyBindingPropertyAccessType InInstanceAccessType=EPropertyBindingPropertyAccessType::StructInstance)
```

Передаёт управление Segments.Emplace с аргументами InName, InArrayIndex, InInstanceType, InInstanceAccessType. Сам вызов записан как отдельная инструкция.

AST · строки 447–453

```
452 Вызывает Segments.Emplace(InName, InArrayIndex, InInstanceType, InInstanceAccessType)
```

<a id="sym-720898"></a>

## FPropertyBindingPath::AddPathSegment

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 456 · function

```
void FPropertyBindingPath::AddPathSegment(const FPropertyBindingPathSegment & PathSegment)
```

Передаёт управление Segments.Add с аргументами PathSegment. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает Segments.Add(PathSegment)
```

<a id="sym-720899"></a>

## FPropertyBindingPath::operator ==

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 462 · prototype

```
UE_API bool FPropertyBindingPath::operator ==(const FPropertyBindingPath & RHS) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720714)

Комментарий исходника

```
Test if paths are equal.
```

<a id="sym-720900"></a>

## FPropertyBindingPath::Includes

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 468 · prototype

```
UE_API bool FPropertyBindingPath::Includes(const FPropertyBindingPath & Other) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720706)

Комментарий исходника

```
Test if this paths includes the provided path.
A path includes another one when they are == but this path can be longer.
```

<a id="sym-720901"></a>

## FPropertyBindingPath::ResolveIndirectionsWithValue

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 482 · prototype

```
bool FPropertyBindingPath::ResolveIndirectionsWithValue(const FPropertyBindingDataView BaseValueView,TArray<FPropertyBindingPathIndirection,Allocator> & OutIndirections,FString * OutError=nullptr,bool bHandleRedirects=false,bool bResetIndirectionsIfFailed=true) const
```

[Разбор связанной реализации](symbols-0721.md#sym-720709)

<a id="sym-720902"></a>

## GetTypeHash

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingPath.h, строка 574 · function

```
uint32 GetTypeHash(const FPropertyBindingPropertyIndirection & Indirection)
```

AST · строки 574–583

```
576 Объявляет — uint32 Hash = GetTypeHash(Indirection.ArrayIndex);
577 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Indirection.Offset))
578 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Indirection.NextIndex))
579 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Indirection.Type))
580 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Indirection.InstanceStruct))
582 Возвращает Hash
```

<a id="sym-720903"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPropertyBindingUtils,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-720904"></a>

## GetTypeHash

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 51 · function

```
uint32 GetTypeHash(const FPropertyBindingIndex16 Index)
```

Возвращает результат GetTypeHash с аргументами Index.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetTypeHash(Index.Value)
```

<a id="sym-720905"></a>

## FPropertyBindingIndex16::IsValidIndex

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 57 · function

```
bool FPropertyBindingIndex16::IsValidIndex(const int32 Index)
```

AST · строки 57–60

```
59 Возвращает Index >= 0 && Index < static_cast<int32>(MAX_uint16)
```

<a id="sym-720906"></a>

## FPropertyBindingIndex16::FPropertyBindingIndex16

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 62 · prototype

```
FPropertyBindingIndex16::FPropertyBindingIndex16()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-720907"></a>

## FPropertyBindingIndex16::FPropertyBindingIndex16

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 68 · function

```
FPropertyBindingIndex16::FPropertyBindingIndex16(const uint16 InIndex)
```

AST · строки 68–70

```
68 Инициализирует — : Value(InIndex)
69 Пустое тело функции.
```

<a id="sym-720908"></a>

## FPropertyBindingIndex16::FPropertyBindingIndex16

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 76 · function

```
FPropertyBindingIndex16::FPropertyBindingIndex16(const int32 InIndex)
```

AST · строки 76–80

```
78 Вызывает check(InIndex == INDEX_NONE || IsValidIndex(InIndex))
79 Записывает в Value значение InIndex == INDEX_NONE ? InvalidValue : static_cast<uint16>(InIndex)
```

<a id="sym-720909"></a>

## FPropertyBindingIndex16::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 83 · function

```
uint16 FPropertyBindingIndex16::Get() const
```

AST · строки 83–86

```
85 Возвращает Value
```

<a id="sym-720910"></a>

## FPropertyBindingIndex16::AsInt32

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 89 · function

```
int32 FPropertyBindingIndex16::AsInt32() const
```

AST · строки 89–92

```
91 Возвращает Value == InvalidValue ? INDEX_NONE : Value
```

<a id="sym-720911"></a>

## FPropertyBindingIndex16::IsValid

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 95 · function

```
bool FPropertyBindingIndex16::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidValue.

AST · строки 95–98

```
97 Возвращает Value != InvalidValue
```

<a id="sym-720912"></a>

## FPropertyBindingIndex16::operator ==

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 100 · function

```
bool FPropertyBindingIndex16::operator ==(const FPropertyBindingIndex16 & RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 100–103

```
102 Возвращает Value == RHS.Value
```

<a id="sym-720913"></a>

## FPropertyBindingIndex16::operator !=

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 105 · function

```
bool FPropertyBindingIndex16::operator !=(const FPropertyBindingIndex16 & RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 105–108

```
107 Возвращает Value != RHS.Value
```

<a id="sym-720914"></a>

## FPropertyBindingIndex16::SerializeFromMismatchedTag

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 110 · prototype

```
bool FPropertyBindingIndex16::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0721.md#sym-720721)

<a id="sym-720915"></a>

## UE::PropertyBinding::GetPropertyCompatibility

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 163 · prototype

```
EPropertyCompatibility UE::PropertyBinding::GetPropertyCompatibility(const FProperty * FromProperty,const FProperty * ToProperty)
```

[Разбор связанной реализации](symbols-0721.md#sym-720718)

Комментарий исходника

```
@return how properties are compatible for copying.
```

<a id="sym-720916"></a>

## UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingTypes.h, строка 171 · prototype

```
void UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag(TArrayView<FPropertyCreationDescriptor> InOutCreationDescs,FInstancedPropertyBag & OutPropertyBag)
```

[Разбор связанной реализации](symbols-0721.md#sym-720720)

Комментарий исходника

```
Helper function to
1. Generate unique names for the incoming property descriptors (to avoid changing the existing properties in the property bag)
2. Add uniquely named properties to the property bag
3. Attempt to copy values from the Source Property / Address og the property descriptors.
```

<a id="sym-720917"></a>

## IPropertyBindingUtilsModule::Get

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingUtilsModule.h, строка 21 · function

```
IPropertyBindingUtilsModule & IPropertyBindingUtilsModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IPropertyBindingUtilsModule>("PropertyBindingUtilsModule")
```

<a id="sym-720918"></a>

## IPropertyBindingUtilsModule::IsAvailable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/Public/PropertyBindingUtilsModule.h, строка 31 · function

```
bool IPropertyBindingUtilsModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("PropertyBindingUtilsModule")
```

<a id="sym-720919"></a>

## UE::PropertyBinding::FMenuSectionHelper::FMenuSectionHelper

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 39 · prototype

```
UE::PropertyBinding::FMenuSectionHelper::FMenuSectionHelper(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0721.md#sym-720928)

<a id="sym-720920"></a>

## UE::PropertyBinding::FMenuSectionHelper::~FMenuSectionHelper

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 40 · prototype

```
UE::PropertyBinding::FMenuSectionHelper::~FMenuSectionHelper()
```

[Разбор связанной реализации](symbols-0721.md#sym-720929)

<a id="sym-720921"></a>

## UE::PropertyBinding::FMenuSectionHelper::SetSection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 42 · prototype

```
void UE::PropertyBinding::FMenuSectionHelper::SetSection(const FText & InSection)
```

[Разбор связанной реализации](symbols-0721.md#sym-720930)

<a id="sym-720922"></a>

## UE::PropertyBinding::FindBindingsOwner

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 50 · function

```
IPropertyBindingBindingCollectionOwner * UE::PropertyBinding::FindBindingsOwner(UObject * InObject)
```

AST · строки 50–63

```
52 Объявляет — IPropertyBindingBindingCollectionOwner* Result = nullptr;
54 Цикл — for (UObject* Outer = InObject; Outer; Outer = Outer->GetOuter())
56   Если (IPropertyBindingBindingCollectionOwner* BindingOwner = Cast<IPropertyBindingBindingCollectionOwner>(Outer))
58     Записывает в Result значение BindingOwner
59     Выходит из ближайшего цикла или switch — break;
62 Возвращает Result
```

<a id="sym-720923"></a>

## UE::PropertyBinding::ResolveLeafValueStructType

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 65 · function

```
UStruct * UE::PropertyBinding::ResolveLeafValueStructType(FPropertyBindingDataView ValueView,TConstArrayView<FBindingChainElement> InBindingChain)
```

AST · строки 65–121

```
67 Если (ValueView.GetMemory() == nullptr)
69   Возвращает nullptr
72 Объявляет — FPropertyBindingPath Path;
74 Перебор — for (const FBindingChainElement& Element : InBindingChain)
76   Если (const FProperty* Property = Element.Field.Get<FProperty>())
78     Вызывает Path.AddPathSegment(Property->GetFName(), Element.ArrayIndex)
80   Иначе
80     Если (Element.Field.Get<UFunction>())
83       Возвращает nullptr
87 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
88 Если (!Path.ResolveIndirectionsWithValue(ValueView, Indirections) || Indirections.IsEmpty())
91   Возвращает nullptr
95 Объявляет — const FPropertyBindingPathIndirection& LastIndirection = Indirections.Last();
97 Объявляет — UStruct* Result = nullptr;
99 Если (LastIndirection.GetContainerAddress())
101   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(LastIndirection.GetProperty()))
104     Если (StructProperty->Struct == TBaseStructure<FInstancedStruct>::Get())
106       Объявляет — const FInstancedStruct& InstancedStruct = *static_cast<const FInstancedStruct*>(LastIndirection.GetPropertyAddress());
107       Записывает в Result значение const_cast<UScriptStruct*>(InstancedStruct.GetScriptStruct())
110   Иначе
110     Если (CastField<FObjectProperty>(LastIndirection.GetProperty()))
113       Если (const UObject* Object = *static_cast<UObject* const*>(LastIndirection.GetPropertyAddress()))
115         Записывает в Result значение Object->GetClass()
120 Возвращает Result
```

<a id="sym-720924"></a>

## UE::PropertyBinding::MakeStructPropertyPathFromBindingChain

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 123 · function

```
void UE::PropertyBinding::MakeStructPropertyPathFromBindingChain(const FGuid StructID,TConstArrayView<FBindingChainElement> InBindingChain,FPropertyBindingDataView DataView,FPropertyBindingPath & OutPath)
```

AST · строки 123–141

```
125 Вызывает OutPath.Reset()
126 Вызывает OutPath.SetStructID(StructID)
128 Перебор — for (const FBindingChainElement& Element : InBindingChain)
130   Если (const FProperty* Property = Element.Field.Get<FProperty>())
132     Вызывает OutPath.AddPathSegment(Property->GetFName(), Element.ArrayIndex)
134   Иначе
134     Если (const UFunction* Function = Element.Field.Get<UFunction>())
136       Вызывает OutPath.AddPathSegment(Function->GetFName())
140 Вызывает OutPath.UpdateSegmentsFromValue(DataView)
```

<a id="sym-720925"></a>

## UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 143 · function

```
TSharedPtr<const IPropertyHandle> UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle(const TSharedPtr<const IPropertyHandle> & InPropertyHandle,FPropertyBindingPath & OutPath,const FGuid InFallbackStructID)
```

AST · строки 143–273

```
148 Вызывает OutPath.Reset()
150 Объявляет — FGuid StructID;
151 Объявляет — TArray<FPropertyBindingPathSegment> PathSegments;
153 Объявляет — auto ExtractStructIdFromPropertyHandle = [&StructID](const TSharedPtr<const IPropertyHandle>& ParentHandle) { if (const FString* IDString = ParentHandle->GetInstanceMetaData(MetaDataStructIDName)) { LexFromString(StructID, **IDString); return true; } return false; };
164 Объявляет — TSharedPtr<const IPropertyHandle> BindablePropertyHandle;
165 Объявляет — TSharedPtr<const IPropertyHandle> CurrentPropertyHandle = InPropertyHandle;
166 Цикл с условием — while (CurrentPropertyHandle.IsValid())
168   Если (const FProperty* Property = CurrentPropertyHandle->GetProperty())
170     Объявляет — FPropertyBindingPathSegment& Segment = PathSegments.InsertDefaulted_GetRef(0);
173     Вызывает Segment.SetName(Property->GetFName())
174     Вызывает Segment.SetArrayIndex(CurrentPropertyHandle->GetIndexInArray())
177     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
179       Если (ObjectProperty->HasAnyPropertyFlags(CPF_PersistentInstance | CPF_InstancedReference))
181         Объявляет — const UObject* Object = nullptr;
182         Если (CurrentPropertyHandle->GetValue(Object) == FPropertyAccess::Success)
184           Если (Object)
186             Вызывает Segment.SetInstanceStruct(Object->GetClass(), EPropertyBindingPropertyAccessType::ObjectInstance)
191     Иначе
191       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
193         Объявляет — void* Address = nullptr;
194         Если (CurrentPropertyHandle->GetValueData(Address) == FPropertyAccess::Success)
196           Если (Address)
198             Если (StructProperty->Struct == TBaseStructure<FInstancedStruct>::Get())
200               Объявляет — FInstancedStruct& Struct = *static_cast<FInstancedStruct*>(Address);
201               Вызывает Segment.SetInstanceStruct(Struct.GetScriptStruct(), EPropertyBindingPropertyAccessType::StructInstance)
203             Иначе
203               Если (StructProperty->Struct == TBaseStructure<FSharedStruct>::Get())
205                 Объявляет — FSharedStruct& Struct = *static_cast<FSharedStruct*>(Address);
206                 Вызывает Segment.SetInstanceStruct(Struct.GetScriptStruct(), EPropertyBindingPropertyAccessType::SharedStruct)
208               Иначе
208                 Если (StructProperty->Struct == TBaseStructure<FInstancedStructContainer>::Get())
210                   Объявляет — FInstancedStructContainer& StructContainer = *static_cast<FInstancedStructContainer*>(Address);
211                   Вызывает check(StructContainer.IsValidIndex(Segment.GetArrayIndex()))
212                   Объявляет — const FConstStructView StructView = StructContainer[Segment.GetArrayIndex()];
213                   Вызывает Segment.SetInstanceStruct(StructView.GetScriptStruct(), EPropertyBindingPropertyAccessType::StructInstanceContainer)
221     Если (Segment.GetArrayIndex() != INDEX_NONE)
223       Объявляет — TSharedPtr<const IPropertyHandle> ParentPropertyHandle = CurrentPropertyHandle->GetParentHandle();
224       Если (ParentPropertyHandle.IsValid())
226         Объявляет — const FProperty* ParentProperty = ParentPropertyHandle->GetProperty();
227         Если (ParentProperty && ParentProperty->IsA<FArrayProperty>() && Property->GetFName() == ParentProperty->GetFName())
231           Записывает в CurrentPropertyHandle значение ParentPropertyHandle
237     Если (ExtractStructIdFromPropertyHandle(CurrentPropertyHandle))
239       Записывает в BindablePropertyHandle значение CurrentPropertyHandle
240       Выходит из ближайшего цикла или switch — break;
244   Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = CurrentPropertyHandle->GetParentHandle();
245   Если (ParentHandle)
248     Если (ParentHandle->HasMetaData(MetaDataBindingRoot))
250       Если (ExtractStructIdFromPropertyHandle(ParentHandle))
252         Записывает в BindablePropertyHandle значение CurrentPropertyHandle
255       Выходит из ближайшего цикла или switch — break;
259   Записывает в CurrentPropertyHandle значение MoveTemp(ParentHandle)
262 Если (!StructID.IsValid() && InFallbackStructID.IsValid())
264   Записывает в StructID значение InFallbackStructID
267 Если (StructID.IsValid())
269   Записывает в OutPath значение FPropertyBindingPath(StructID, PathSegments)
272 Возвращает BindablePropertyHandle
```

<a id="sym-720926"></a>

## UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle::__anon651460c80102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 154 · function

```
UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle::__anon651460c80102(const TSharedPtr<const IPropertyHandle>& ParentHandle)
```

Лямбда AST · строки 154–162

```
153 Захват лямбды — [&StructID]
155 Если (const FString* IDString = ParentHandle->GetInstanceMetaData(MetaDataStructIDName))
157   Вызывает LexFromString(StructID, **IDString)
158   Возвращает true
161 Возвращает false
```

<a id="sym-720927"></a>

## UE::PropertyBinding::HasMetaData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 275 · function

```
bool UE::PropertyBinding::HasMetaData(FName MetaData,const TSharedRef<const IPropertyHandle> & InPropertyHandle)
```

AST · строки 275–304

```
277 Объявляет — TSharedPtr<const IPropertyHandle> CurrentPropertyHandle = InPropertyHandle;
278 Цикл с условием — while (CurrentPropertyHandle.IsValid())
280   Если (const FProperty* MetaDataProperty = CurrentPropertyHandle->GetMetaDataProperty())
282     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(MetaDataProperty))
284       Если (StructProperty->Struct->HasMetaData(MetaData))
286         Возвращает true
289     Иначе
289       Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(MetaDataProperty))
291         Если (ObjectProperty->PropertyClass->HasMetaData(MetaData))
293           Возвращает true
297   Если (CurrentPropertyHandle->HasMetaData(MetaData))
299     Возвращает true
301   Записывает в CurrentPropertyHandle значение CurrentPropertyHandle->GetParentHandle()
303 Возвращает false
```

<a id="sym-720928"></a>

## UE::PropertyBinding::FMenuSectionHelper::FMenuSectionHelper

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 306 · function

```
UE::PropertyBinding::FMenuSectionHelper::FMenuSectionHelper(FMenuBuilder & MenuBuilder)
```

AST · строки 306–308

```
306 Инициализирует — : MenuBuilder(MenuBuilder)
307 Пустое тело функции.
```

<a id="sym-720929"></a>

## UE::PropertyBinding::FMenuSectionHelper::~FMenuSectionHelper

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 310 · function

```
UE::PropertyBinding::FMenuSectionHelper::~FMenuSectionHelper()
```

AST · строки 310–316

```
312 Если (bSectionOpened)
314   Вызывает MenuBuilder.EndSection()
```

<a id="sym-720930"></a>

## UE::PropertyBinding::FMenuSectionHelper::SetSection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 318 · function

```
void UE::PropertyBinding::FMenuSectionHelper::SetSection(const FText & InSection)
```

AST · строки 318–330

```
320 Если (!InSection.IdenticalTo(CurrentSection))
322   Если (bSectionOpened)
324     Вызывает MenuBuilder.EndSection()
326   Записывает в CurrentSection значение InSection
327   Вызывает MenuBuilder.BeginSection(NAME_None, CurrentSection)
328   Записывает в bSectionOpened значение true
```

<a id="sym-720931"></a>

## UE::PropertyBinding::GetPropertyTypeText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 333 · function

```
FText UE::PropertyBinding::GetPropertyTypeText(const FProperty * Property)
```

AST · строки 333–336

```
335 Возвращает GetPropertyTypeText(GetDefault<UEdGraphSchema_K2>(), Property)
```

<a id="sym-720932"></a>

## UE::PropertyBinding::GetPropertyTypeText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 338 · function

```
FText UE::PropertyBinding::GetPropertyTypeText(TNotNull<const UEdGraphSchema_K2 * > Schema,const FProperty * Property)
```

AST · строки 338–355

```
340 Объявляет — FEdGraphPinType PinType;
341 Вызывает Schema->ConvertPropertyToPinType(Property, PinType)
343 Объявляет — const FName PinSubCategory = PinType.PinSubCategory;
344 Объявляет — const UObject* PinSubCategoryObject = PinType.PinSubCategoryObject.Get();
345 Если (PinSubCategory != UEdGraphSchema_K2::PSC_Bitmask && PinSubCategoryObject)
347   Если (const UField* Field = Cast<const UField>(PinSubCategoryObject))
349     Возвращает Field->GetDisplayNameText()
351   Возвращает FText::FromString(PinSubCategoryObject->GetName())
354 Возвращает UEdGraphSchema_K2::GetCategoryText(PinType.PinCategory, NAME_None, true)
```

<a id="sym-720933"></a>

## UE::PropertyBinding::MakeBindingPropertyInfoWidget

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 357 · function

```
TSharedRef<SWidget> UE::PropertyBinding::MakeBindingPropertyInfoWidget(TNotNull<const UEdGraphSchema_K2 * > Schema,const FText & InDisplayText,const FEdGraphPinType & InPinType)
```

AST · строки 357–386

```
359 Объявляет — const FSlateBrush* Icon = FBlueprintEditorUtils::GetIconFromPin(InPinType, /*bIsLarge*/true);
360 Объявляет — const FLinearColor IconColor = Schema->GetPinTypeColor(InPinType);
362 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(IconColor) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(InDisplayText) ]
```

<a id="sym-720934"></a>

## UE::PropertyBinding::FCachedBindingData::FCachedBindingData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 388 · function

```
UE::PropertyBinding::FCachedBindingData::FCachedBindingData(IPropertyBindingBindingCollectionOwner * InPropertyBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<const IPropertyHandle> & InPropertyHandle,const TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs)
```

AST · строки 388–398

```
393 Инициализирует — : WeakBindingsOwner(InPropertyBindingsOwner) , TargetPath(InTargetPath) , PropertyHandle(InPropertyHandle) , AccessibleStructs(InAccessibleStructs)
397 Пустое тело функции.
```

<a id="sym-720935"></a>

## UE::PropertyBinding::FCachedBindingData::AddBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 400 · function

```
void UE::PropertyBinding::FCachedBindingData::AddBinding(TConstArrayView<FBindingChainElement> InBindingChain)
```

AST · строки 400–455

```
402 Если (InBindingChain.IsEmpty())
404   Завершает вызов без значения
407 Если (!TargetPath.GetStructID().IsValid())
409   Завершает вызов без значения
412 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
413 Если (BindingOwner == nullptr)
415   Завершает вызов без значения
418 Объявляет — FPropertyBindingBindingCollection* BindingsCollection = BindingOwner->GetEditorPropertyBindings();
419 Если (BindingsCollection == nullptr)
421   Завершает вызов без значения
424 Объявляет — FScopedTransaction Transaction(LOCTEXT("BindingData_AddBinding", "Add Binding"));
427 Объявляет — const int32 SourceStructIndex = InBindingChain[0].ArrayIndex;
428 Объявляет — TConstStructView<FPropertyBindingBindableStructDescriptor> BindableStruct = GetBindableStructDescriptor(SourceStructIndex);
429 Объявляет — const FGuid StructID = BindableStruct.Get().ID;
432 Объявляет — const TConstArrayView<FBindingChainElement> SourceBindingChain(InBindingChain.begin() + 1, InBindingChain.Num() - 1);
435 Объявляет — FPropertyBindingDataView DataView;
436 Вызывает BindingOwner->GetBindingDataViewByID(StructID, DataView)
439 Объявляет — FPropertyBindingPath SourcePath;
440 Вызывает MakeStructPropertyPathFromBindingChain(StructID, SourceBindingChain, DataView, SourcePath)
442 Объявляет — UObject* BindingOwnerObject = WeakBindingsOwner.GetObject();
443 Вызывает BindingOwnerObject->Modify()
446 Объявляет — const bool bBindingHandled = AddBindingInternal(BindableStruct, SourcePath, TargetPath);
447 Если (bBindingHandled == false)
449   Вызывает BindingsCollection->AddBinding(SourcePath, TargetPath)
452 Вызывает UpdateData()
454 Вызывает BindingOwner->OnPropertyBindingChanged(SourcePath, TargetPath)
```

<a id="sym-720936"></a>

## UE::PropertyBinding::FCachedBindingData::HasBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 457 · function

```
bool UE::PropertyBinding::FCachedBindingData::HasBinding(const FPropertyBindingBindingCollection::ESearchMode SearchMode) const
```

AST · строки 457–472

```
459 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
460 Если (BindingOwner == nullptr)
462   Возвращает false
465 Объявляет — const FPropertyBindingBindingCollection* EditorBindings = BindingOwner->GetEditorPropertyBindings();
466 Если (EditorBindings == nullptr)
468   Возвращает false
471 Возвращает EditorBindings->HasBinding(TargetPath, SearchMode)
```

<a id="sym-720937"></a>

## UE::PropertyBinding::FCachedBindingData::FindBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 474 · function

```
const FPropertyBindingBinding * UE::PropertyBinding::FCachedBindingData::FindBinding(FPropertyBindingBindingCollection::ESearchMode SearchMode) const
```

AST · строки 474–489

```
476 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
477 Если (BindingOwner == nullptr)
479   Возвращает nullptr
482 Объявляет — const FPropertyBindingBindingCollection* EditorBindings = BindingOwner->GetEditorPropertyBindings();
483 Если (EditorBindings == nullptr)
485   Возвращает nullptr
488 Возвращает EditorBindings->FindBinding(TargetPath, SearchMode)
```

<a id="sym-720938"></a>

## UE::PropertyBinding::FCachedBindingData::RemoveBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 491 · function

```
void UE::PropertyBinding::FCachedBindingData::RemoveBinding(const FPropertyBindingBindingCollection::ESearchMode RemoveMode)
```

AST · строки 491–514

```
493 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
494 Если (BindingOwner == nullptr)
496   Завершает вызов без значения
499 Объявляет — FPropertyBindingBindingCollection* EditorBindings = BindingOwner->GetEditorPropertyBindings();
500 Если (EditorBindings == nullptr)
502   Завершает вызов без значения
505 Объявляет — FScopedTransaction Transaction(LOCTEXT("BindingData_RemoveBinding", "Remove Binding"));
506 Объявляет — UObject* OwnerObject = WeakBindingsOwner.GetObject();
507 Вызывает OwnerObject->Modify()
508 Вызывает EditorBindings->RemoveBindings(TargetPath, RemoveMode)
510 Вызывает UpdateData()
512 Объявляет — const FPropertyBindingPath SourcePath;
513 Вызывает BindingOwner->OnPropertyBindingChanged(SourcePath, TargetPath)
```

<a id="sym-720939"></a>

## UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 517 · function

```
bool UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty(const FProperty & InProperty,FPropertyBindingDataView InTargetDataView,FEdGraphPinType & OutPinType,FName & OutIconName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 517–521

```
520 Возвращает false
```

<a id="sym-720940"></a>

## UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 524 · function

```
bool UE::PropertyBinding::FCachedBindingData::GetPinTypeAndIconForProperty(const FProperty & InProperty,FPropertyBindingDataView InTargetDataView,FEdGraphPinType & OutPinType,const FSlateBrush * & OutIconBrush) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 524–528

```
527 Возвращает false
```

<a id="sym-720941"></a>

## UE::PropertyBinding::FCachedBindingData::GetPinInfoForProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 530 · function

```
FCachedBindingData::FPinInfo UE::PropertyBinding::FCachedBindingData::GetPinInfoForProperty(const TNotNull<const FProperty * > InProperty,FPropertyBindingDataView InTargetDataView) const
```

AST · строки 530–538

```
532 Объявляет — FPinInfo Info;
533 Объявляет — const UEdGraphSchema_K2* Schema = GetEdGraphSchema();
534 Вызывает Schema->ConvertPropertyToPinType(InProperty, Info.Type)
535 Записывает в Info.IconBrush значение FAppStyle::GetBrush("Kismet.Tabs.Variables")
536 Записывает в Info.IconColor значение Schema->GetPinTypeColor(Info.Type)
537 Возвращает Info
```

<a id="sym-720942"></a>

## UE::PropertyBinding::FCachedBindingData::IsPropertyReference

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 540 · function

```
bool UE::PropertyBinding::FCachedBindingData::IsPropertyReference(const FProperty & InProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 540–543

```
542 Возвращает false
```

<a id="sym-720943"></a>

## UE::PropertyBinding::FCachedBindingData::UpdateSourcePropertyPath

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 545 · function

```
void UE::PropertyBinding::FCachedBindingData::UpdateSourcePropertyPath(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,const FPropertyBindingPath & InSourcePath,FString & OutString)
```

AST · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-720944"></a>

## UE::PropertyBinding::FCachedBindingData::UpdatePropertyReferenceTooltip

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 549 · function

```
void UE::PropertyBinding::FCachedBindingData::UpdatePropertyReferenceTooltip(const FProperty & InProperty,FTextBuilder & InOutTextBuilder) const
```

AST · строки 549–551

```
550 Пустое тело функции.
```

<a id="sym-720945"></a>

## UE::PropertyBinding::FCachedBindingData::UpdateData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 553 · function

```
void UE::PropertyBinding::FCachedBindingData::UpdateData()
```

AST · строки 553–754

```
555 Записывает в SourceStructName значение FText::GetEmpty()
556 Записывает в FormatableText значение FText::GetEmpty()
557 Записывает в FormatableTooltipText значение FText::GetEmpty()
558 Записывает в Color значение FLinearColor::White
559 Записывает в Image значение nullptr
560 Записывает в bIsCachedDataValid значение false
562 Если (!PropertyHandle.IsValid())
564   Завершает вызов без значения
567 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
568 Если (Property == nullptr)
570   Завершает вызов без значения
573 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
574 Если (BindingOwner == nullptr)
576   Завершает вызов без значения
579 Объявляет — FPropertyBindingBindingCollection* EditorBindings = BindingOwner->GetEditorPropertyBindings();
580 Если (EditorBindings == nullptr)
582   Завершает вызов без значения
585 Объявляет — const UEdGraphSchema_K2* Schema = GetEdGraphSchema();
586 Вызывает check(Schema)
588 Объявляет — FPropertyBindingDataView TargetDataView;
589 Вызывает BindingOwner->GetBindingDataViewByID(TargetPath.GetStructID(), TargetDataView)
591 Объявляет — const bool bIsPropertyReference = IsPropertyReference(*Property);
592 Объявляет — FPinInfo PinInfo = GetPinInfoForProperty(Property, TargetDataView);
594 Объявляет — FTextBuilder TooltipBuilder;
596 Если (const FPropertyBindingBinding* CurrentBinding = EditorBindings->FindBinding(TargetPath))
598   Объявляет — const FPropertyBindingPath& SourcePath = CurrentBinding->GetSourcePath();
599   Объявляет — FString SourcePropertyPathAsString = SourcePath.ToString();
602   Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> SourceDesc;
603   Если (BindingOwner->GetBindableStructByID(SourcePath.GetStructID(), SourceDesc))
606     Вызывает UpdateSourcePropertyPath(SourceDesc, SourcePath, SourcePropertyPathAsString)
609     Объявляет — bool bIsValidBinding = false;
610     Объявляет — FPropertyBindingDataView SourceDataView;
611     Объявляет — const FProperty* SourceLeafProperty = nullptr;
612     Объявляет — const UStruct* SourceStruct = nullptr;
613     Если (BindingOwner->GetBindingDataViewByID(SourcePath.GetStructID(), SourceDataView) && TargetDataView.IsValid())
616       Объявляет — TArray<FPropertyBindingPathIndirection> SourceIndirections;
617       Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
622       Если (SourcePath.ResolveIndirectionsWithValue(SourceDataView, SourceIndirections, /*error*/nullptr, /*bHandleRedirects*/true) && TargetPath.ResolveIndirectionsWithValue(TargetDataView, TargetIndirections, /*error*/nullptr, /*bHandleRedirects*/true) && !TargetIndirections.IsEmpty())
626         Объявляет — const FPropertyBindingPathIndirection TargetLeafIndirection = TargetIndirections.Last();
627         Если (SourceIndirections.Num() > 0)
630           Объявляет — const FPropertyBindingPathIndirection SourceLeafIndirection = SourceIndirections.Last();
631           Записывает в SourceLeafProperty значение SourceLeafIndirection.GetProperty()
632           Записывает в bIsValidBinding значение ArePropertiesCompatible(SourceLeafProperty, TargetLeafIndirection.GetProperty(), SourceLeafIndirection.GetPropertyAddress(), TargetLeafIndirection.GetPropertyAddress())
634         Иначе
637           Записывает в SourceStruct значение SourceDataView.GetStruct()
638           Записывает в bIsValidBinding значение ArePropertyAndContextStructCompatible(SourceStruct, TargetLeafIndirection.GetProperty())
643     Записывает в FormatableText значение FText::FormatNamed(LOCTEXT("ValidSourcePath", "{SourceStruct}{PropertyPath}") , TEXT("PropertyPath") , SourcePropertyPathAsString.IsEmpty() ? FText() : FText::FromString(TEXT(".") + SourcePropertyPathAsString))
646     Записывает в SourceStructName значение FText::FromString(SourceDesc.Get().Name.ToString())
648     Если (bIsValidBinding)
650       Если (SourcePropertyPathAsString.IsEmpty())
652         Если (CurrentBinding->GetPropertyFunctionNode().IsValid())
654           Вызывает TooltipBuilder.AppendLine(LOCTEXT("ExistingBindingToFunctionTooltip", "Property is bound to function {SourceStruct}."))
656         Иначе
658           Вызывает TooltipBuilder.AppendLine(LOCTEXT("ExistingBindingTooltip", "Property is bound to {SourceStruct}."))
661       Иначе
663         Если (CurrentBinding->GetPropertyFunctionNode().IsValid())
665           Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("ExistingBindingToFunctionWithPropertyTooltip", "Property is bound to function {SourceStruct} property {PropertyPath}."), { {TEXT("PropertyPath"), FText::FromString(SourcePropertyPathAsString)} })
667         Иначе
669           Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("ExistingBindingWithPropertyTooltip", "Property is bound to {SourceStruct} property {PropertyPath}."), { {TEXT("PropertyPath"), FText::FromString(SourcePropertyPathAsString)} })
675       Если (bIsPropertyReference && SourceLeafProperty)
677         Вызывает Schema->ConvertPropertyToPinType(SourceLeafProperty, PinInfo.Type)
678         Записывает в PinInfo.IconColor значение Schema->GetPinTypeColor(PinInfo.Type)
681       Записывает в Image значение PinInfo.IconBrush
682       Записывает в Color значение PinInfo.IconColor
684       Записывает в bIsCachedDataValid значение true
686     Иначе
688       Объявляет — FText SourceType;
689       Если (SourceLeafProperty)
691         Записывает в SourceType значение GetPropertyTypeText(Schema, SourceLeafProperty)
693       Иначе
693         Если (SourceStruct)
695           Записывает в SourceType значение SourceStruct->GetDisplayNameText()
697       Объявляет — FText TargetType = GetPropertyTypeText(Schema, Property);
699       Если (SourcePath.IsPathEmpty())
701         Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("MismatchingBindingTooltip", "Property is bound to {SourceStruct}, but binding source type '{SourceType}' does not match property type '{TargetType}'."), { {TEXT("SourceType"), SourceType}, {TEXT("TargetType"), TargetType} })
707       Иначе
709         Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("MismatchingBindingTooltipWithProperty", "Property is bound to {SourceStruct} property {PropertyPath}, but binding source type '{SourceType}' does not match property type '{TargetType}'."), { {TEXT("PropertyPath"), FText::FromString(SourcePropertyPathAsString)}, {TEXT("SourceType"), SourceType}, {TEXT("TargetType"), TargetType} })
717       Записывает в Image значение FCoreStyle::Get().GetBrush("Icons.ErrorWithColor")
718       Записывает в Color значение FLinearColor::White
721   Иначе
724     Записывает в FormatableText значение FText::Format(LOCTEXT("MissingSource", "???.{0}"), FText::FromString(SourcePropertyPathAsString))
725     Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("MissingBindingTooltip", "Missing binding source for property path '{0}'."), FText::FromString(SourcePropertyPathAsString))
726     Записывает в Image значение FCoreStyle::Get().GetBrush("Icons.ErrorWithColor")
727     Записывает в Color значение FLinearColor::White
730   Записывает в CachedSourcePath значение SourcePath
732 Иначе
735   Записывает в FormatableText значение FText::GetEmpty()
736   Вызывает TooltipBuilder.AppendLineFormat(LOCTEXT("BindTooltip", "Bind {0} to value from another property."), UE::PropertyBinding::GetPropertyTypeText(GetEdGraphSchema(), Property))
738   Записывает в Image значение PinInfo.IconBrush
739   Записывает в Color значение PinInfo.IconColor
741   Записывает в bIsCachedDataValid значение true
743   Вызывает CachedSourcePath.Reset()
746 Если (bIsPropertyReference)
748   Вызывает UpdatePropertyReferenceTooltip(*Property, TooltipBuilder)
751 Записывает в FormatableTooltipText значение TooltipBuilder.ToText()
753 Записывает в bIsDataCached значение true
```

<a id="sym-720946"></a>

## UE::PropertyBinding::FCachedBindingData::CanBindToContextStruct

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 756 · function

```
bool UE::PropertyBinding::FCachedBindingData::CanBindToContextStruct(const UStruct * InStruct,int32 InStructIndex)
```

AST · строки 756–761

```
758 Вызывает ConditionallyUpdateData()
760 Возвращает CanBindToContextStructInternal(InStruct, InStructIndex)
```

<a id="sym-720947"></a>

## UE::PropertyBinding::FCachedBindingData::GetSourceDataViewForNewBinding

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 763 · function

```
void UE::PropertyBinding::FCachedBindingData::GetSourceDataViewForNewBinding(TNotNull<IPropertyBindingBindingCollectionOwner * > InBindingsOwner,TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingDataView & OutSourceDataView)
```

AST · строки 763–767

```
766 Вызывает InBindingsOwner->GetBindingDataViewByID(InDescriptor.Get().ID, OutSourceDataView)
```

<a id="sym-720948"></a>

## UE::PropertyBinding::FCachedBindingData::CanBindToProperty

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 769 · function

```
bool UE::PropertyBinding::FCachedBindingData::CanBindToProperty(const FProperty * SourceProperty,TConstArrayView<FBindingChainElement> InBindingChain)
```

AST · строки 769–802

```
771 Вызывает ConditionallyUpdateData()
774 Если (PropertyHandle->GetProperty() == SourceProperty)
776   Возвращает true
779 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
780 Если (BindingOwner == nullptr)
782   Возвращает false
785 Объявляет — const int32 SourceStructIndex = InBindingChain[0].ArrayIndex;
786 Объявляет — const TConstStructView BindableStruct = GetBindableStructDescriptor(SourceStructIndex);
788 Объявляет — FPropertyBindingDataView SourceDataView;
789 Вызывает GetSourceDataViewForNewBinding(BindingOwner, BindableStruct, SourceDataView)
791 Объявляет — FPropertyBindingPath SourcePath;
792 Вызывает MakeStructPropertyPathFromBindingChain(BindableStruct.Get().ID, InBindingChain, SourceDataView, SourcePath)
794 Объявляет — TArray<FPropertyBindingPathIndirection> SourceIndirections;
795 Объявляет — void* TargetValueAddress = nullptr;
796 Если (PropertyHandle->GetValueData(TargetValueAddress) == FPropertyAccess::Success && SourcePath.ResolveIndirectionsWithValue(SourceDataView, SourceIndirections))
798   Возвращает ArePropertiesCompatible(SourceProperty, PropertyHandle->GetProperty(), SourceIndirections.Last().GetPropertyAddress(), TargetValueAddress)
801 Возвращает false
```

<a id="sym-720949"></a>

## UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildrenInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 804 · function

```
bool UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildrenInternal(const FProperty & InProperty,TConstArrayView<FBindingChainElement,int> InBindingChain)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 804–807

```
806 Возвращает true
```

<a id="sym-720950"></a>

## UE::PropertyBinding::FCachedBindingData::AddBindingInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 809 · function

```
bool UE::PropertyBinding::FCachedBindingData::AddBindingInternal(TConstStructView<FPropertyBindingBindableStructDescriptor> InDescriptor,FPropertyBindingPath & InOutSourcePath,const FPropertyBindingPath & InTargetPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 809–814

```
813 Возвращает false
```

<a id="sym-720951"></a>

## UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildren

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 816 · function

```
bool UE::PropertyBinding::FCachedBindingData::CanAcceptPropertyOrChildren(const FProperty * SourceProperty,const TConstArrayView<FBindingChainElement> InBindingChain)
```

AST · строки 816–836

```
818 Если (!SourceProperty)
820   Возвращает false
823 Вызывает ConditionallyUpdateData()
825 Если (!PropertyHandle.IsValid() || PropertyHandle->GetProperty() == nullptr)
827   Возвращает false
830 Если (CanAcceptPropertyOrChildrenInternal(*SourceProperty, InBindingChain))
832   Возвращает IsPropertyBindable(*SourceProperty)
835 Возвращает false
```

<a id="sym-720952"></a>

## UE::PropertyBinding::FCachedBindingData::PromoteToParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 838 · function

```
void UE::PropertyBinding::FCachedBindingData::PromoteToParameter(const FName InPropertyName,TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc,const TSharedPtr<const FPropertyInfoOverride> InPropertyInfoOverride)
```

AST · строки 838–920

```
840 Если (!TargetPath.GetStructID().IsValid())
842   Завершает вызов без значения
845 Объявляет — IPropertyBindingBindingCollectionOwner* BindingsOwner = WeakBindingsOwner.Get();
846 Если (!BindingsOwner)
848   Завершает вызов без значения
851 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
852 Если (!Property)
854   Завершает вызов без значения
857 Объявляет — const FProperty* TargetProperty = nullptr;
858 Объявляет — const void* TargetContainerAddress = nullptr;
860 Объявляет — FPropertyBindingDataView TargetDataView;
861 Если (BindingsOwner->GetBindingDataViewByID(TargetPath.GetStructID(), TargetDataView) && TargetDataView.IsValid())
863   Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
864   Объявляет — FString Error;
865   Объявляет — const bool bResolved = TargetPath.ResolveIndirectionsWithValue(TargetDataView, TargetIndirections, &Error);
867   Если (ensureMsgf(bResolved, TEXT("Failed to resolve indirections: %s"), *Error))
869     Объявляет — const FPropertyBindingPathIndirection& LastIndirection = TargetIndirections.Last();
870     Записывает в TargetProperty значение LastIndirection.GetProperty()
871     Записывает в TargetContainerAddress значение LastIndirection.GetContainerAddress()
875 Объявляет — FPropertyBindingBindingCollection* EditorBindings = BindingsOwner->GetEditorPropertyBindings();
876 Если (!EditorBindings)
878   Завершает вызов без значения
881 Объявляет — const FGuid StructID = InStructDesc.Get().ID;
883 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteToParameter", "Promote to Parameter"));
885 Объявляет — TArray<FPropertyCreationDescriptor, TFixedAllocator<1>> PropertyCreationDescs;
887 Объявляет — FPropertyCreationDescriptor& PropertyCreationDesc = PropertyCreationDescs.AddDefaulted_GetRef();
889 Если (InPropertyInfoOverride)
891   Записывает в PropertyCreationDesc.PropertyDesc.Name значение InPropertyName
892   Вызывает StructUtils::SetPropertyDescFromPin(PropertyCreationDesc.PropertyDesc, InPropertyInfoOverride->PinType)
894 Иначе
896   Записывает в PropertyCreationDesc.PropertyDesc значение FPropertyBagPropertyDesc(InPropertyName, Property)
899 Вызывает BindingsOwner->OnPromotingToParameter(PropertyCreationDesc.PropertyDesc)
902 Если (TargetProperty && TargetContainerAddress)
904   Записывает в PropertyCreationDesc.SourceProperty значение TargetProperty
905   Записывает в PropertyCreationDesc.SourceContainerAddress значение TargetContainerAddress
909 Вызывает Cast<UObject>(BindingsOwner)->Modify()
911 Вызывает BindingsOwner->CreateParametersForStruct(StructID, /*InOut*/PropertyCreationDescs)
914 Объявляет — const FPropertyBindingPath SourcePath(StructID, PropertyCreationDescs[0].PropertyDesc.Name);
915 Вызывает EditorBindings->AddBinding(SourcePath, TargetPath)
917 Вызывает UpdateData()
919 Вызывает BindingsOwner->OnPropertyBindingChanged(SourcePath, TargetPath)
```

<a id="sym-720953"></a>

## UE::PropertyBinding::FCachedBindingData::AddPropertyInfoOverride

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 922 · function

```
void UE::PropertyBinding::FCachedBindingData::AddPropertyInfoOverride(const FProperty & InProperty,TArray<TSharedPtr<const UE::PropertyBinding::FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

AST · строки 922–924

```
923 Пустое тело функции.
```

<a id="sym-720954"></a>

## UE::PropertyBinding::FCachedBindingData::CanCreateParameter

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 926 · function

```
bool UE::PropertyBinding::FCachedBindingData::CanCreateParameter(const FPropertyBindingBindableStructDescriptor & InStructDesc,TArray<TSharedPtr<const FPropertyInfoOverride>> & OutPropertyInfoOverrides) const
```

AST · строки 926–963

```
928 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
929 Если (Property == nullptr)
931   Возвращает false
935 Объявляет — const FPropertyBagPropertyDesc Desc = FPropertyBagPropertyDesc(Property->GetFName(), Property);
936 Если (Desc.ValueType == EPropertyBagPropertyType::None)
938   Возвращает false
941 Объявляет — IPropertyBindingBindingCollectionOwner* BindingsOwner = WeakBindingsOwner.Get();
942 Если (BindingsOwner == nullptr)
944   Возвращает false
947 Объявляет — const FPropertyBindingBindingCollection* EditorBindings = BindingsOwner->GetEditorPropertyBindings();
948 Если (EditorBindings == nullptr)
950   Возвращает false
954 Если (!BindingsOwner->CanCreateParameter(InStructDesc.ID))
956   Возвращает false
960 Вызывает AddPropertyInfoOverride(*Property, OutPropertyInfoOverrides)
962 Возвращает true
```

<a id="sym-720955"></a>

## UE::PropertyBinding::FCachedBindingData::ArePropertyAndContextStructCompatible

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 965 · function

```
bool UE::PropertyBinding::FCachedBindingData::ArePropertyAndContextStructCompatible(const UStruct * SourceStruct,const FProperty * TargetProperty) const
```

Возвращает результат DeterminePropertyAndContextStructCompatibleInternal с аргументами SourceStruct, TargetProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 965–968

```
967 Возвращает DeterminePropertyAndContextStructCompatibleInternal(SourceStruct, TargetProperty)
```

<a id="sym-720956"></a>

## UE::PropertyBinding::FCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 970 · function

```
bool UE::PropertyBinding::FCachedBindingData::DeterminePropertyAndContextStructCompatibleInternal(const UStruct * SourceStruct,const FProperty * TargetProperty) const
```

AST · строки 970–982

```
972 Если (const FStructProperty* TargetStructProperty = CastField<FStructProperty>(TargetProperty))
974   Возвращает TargetStructProperty->Struct == SourceStruct
976 Если (const FObjectProperty* TargetObjectProperty = CastField<FObjectProperty>(TargetProperty))
978   Возвращает SourceStruct != nullptr && SourceStruct->IsChildOf(TargetObjectProperty->PropertyClass)
981 Возвращает false
```

<a id="sym-720957"></a>

## UE::PropertyBinding::FCachedBindingData::ArePropertiesCompatible

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 984 · function

```
bool UE::PropertyBinding::FCachedBindingData::ArePropertiesCompatible(const FProperty * SourceProperty,const FProperty * TargetProperty,const void * SourcePropertyValue,const void * TargetPropertyValue) const
```

AST · строки 984–994

```
986 Объявляет — bool bAreCompatible = false;
987 Если (DeterminePropertiesCompatibilityInternal(SourceProperty, TargetProperty, SourcePropertyValue, TargetPropertyValue, bAreCompatible))
989   Возвращает bAreCompatible
993 Возвращает GetPropertyCompatibility(SourceProperty, TargetProperty) != EPropertyCompatibility::Incompatible
```

<a id="sym-720958"></a>

## UE::PropertyBinding::FCachedBindingData::ResolveIndirection

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 996 · function

```
UStruct * UE::PropertyBinding::FCachedBindingData::ResolveIndirection(TConstArrayView<FBindingChainElement> InBindingChain)
```

AST · строки 996–1016

```
998 Объявляет — const IPropertyBindingBindingCollectionOwner* PropertyBindingsOwner = WeakBindingsOwner.Get();
999 Если (!PropertyBindingsOwner)
1001   Возвращает nullptr
1004 Объявляет — const int32 SourceStructIndex = InBindingChain[0].ArrayIndex;
1006 Объявляет — TArray<FBindingChainElement> SourceBindingChain(InBindingChain);
1007 Вызывает SourceBindingChain.RemoveAt(0)
1009 Объявляет — FPropertyBindingDataView DataView;
1010 Если (PropertyBindingsOwner->GetBindingDataViewByID(GetBindableStructDescriptor(SourceStructIndex).Get().ID, DataView))
1012   Возвращает ResolveLeafValueStructType(DataView, InBindingChain)
1015 Возвращает nullptr
```

<a id="sym-720959"></a>

## UE::PropertyBinding::FCachedBindingData::CanBindToContextStructInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1018 · function

```
bool UE::PropertyBinding::FCachedBindingData::CanBindToContextStructInternal(const UStruct * InStruct,int32 InStructIndex)
```

AST · строки 1018–1021

```
1020 Возвращает ArePropertyAndContextStructCompatible(InStruct, PropertyHandle->GetProperty())
```

<a id="sym-720960"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1023 · function

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1023–1026

```
1025 Возвращает false
```

<a id="sym-720961"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionTooltipText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1028 · function

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionTooltipText(FConstStructView InPropertyFunctionStructView,FText & OutText) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1028–1031

```
1030 Возвращает false
```

<a id="sym-720962"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionIconColor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1033 · function

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionIconColor(FConstStructView InPropertyFunctionStructView,FLinearColor & OutColor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1033–1036

```
1035 Возвращает false
```

<a id="sym-720963"></a>

## UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionImage

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1038 · function

```
bool UE::PropertyBinding::FCachedBindingData::GetPropertyFunctionImage(FConstStructView InPropertyFunctionStructView,const FSlateBrush * & OutImage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1038–1041

```
1040 Возвращает false
```

<a id="sym-720964"></a>

## UE::PropertyBinding::FCachedBindingData::DeterminePropertiesCompatibilityInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1043 · function

```
bool UE::PropertyBinding::FCachedBindingData::DeterminePropertiesCompatibilityInternal(const FProperty * InSourceProperty,const FProperty * InTargetProperty,const void * InSourcePropertyValue,const void * InTargetPropertyValue,bool & bOutAreCompatible) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1043–1047

```
1046 Возвращает false
```

<a id="sym-720965"></a>

## UE::PropertyBinding::ExecuteOnFunctionStructView

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1049 · function

```
bool UE::PropertyBinding::ExecuteOnFunctionStructView(IPropertyBindingBindingCollectionOwner * InBindingOwner,const FPropertyBindingPath & InTargetPath,TFunctionRef<bool (FConstStructView StructView)> InFunction)
```

AST · строки 1049–1067

```
1051 Если (InBindingOwner)
1053   Если (const FPropertyBindingBindingCollection* EditorBindings = InBindingOwner->GetEditorPropertyBindings())
1055     Если (const FPropertyBindingBinding* CurrentBinding = EditorBindings->FindBinding(InTargetPath, FPropertyBindingBindingCollection::ESearchMode::Exact))
1057       Объявляет — const FConstStructView PropertyFunctionStructView = CurrentBinding->GetPropertyFunctionNode();
1058       Если (PropertyFunctionStructView.IsValid())
1060         Возвращает InFunction(PropertyFunctionStructView)
1066 Возвращает false
```

<a id="sym-720966"></a>

## UE::PropertyBinding::FCachedBindingData::GetText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1069 · function

```
FText UE::PropertyBinding::FCachedBindingData::GetText()
```

AST · строки 1069–1087

```
1071 Вызывает ConditionallyUpdateData()
1073 Если (bIsCachedDataValid)
1076   Объявляет — FText CustomText;
1077   Если (ExecuteOnFunctionStructView(WeakBindingsOwner.Get(), TargetPath, [&CustomText, this](FConstStructView StructView) { return GetPropertyFunctionText(StructView, CustomText); }))
1082     Возвращает CustomText
1086 Возвращает FText::FormatNamed(FormatableText, TEXT("SourceStruct"), SourceStructName)
```

<a id="sym-720967"></a>

## UE::PropertyBinding::FCachedBindingData::GetText::__anon651460c80202

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1078 · function

```
UE::PropertyBinding::FCachedBindingData::GetText::__anon651460c80202(FConstStructView StructView)
```

Лямбда AST · строки 1078–1080

```
1077 Захват лямбды — [&CustomText, this]
1079 Возвращает GetPropertyFunctionText(StructView, CustomText)
```

<a id="sym-720968"></a>

## UE::PropertyBinding::FCachedBindingData::GetTooltipText

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1089 · function

```
FText UE::PropertyBinding::FCachedBindingData::GetTooltipText()
```

AST · строки 1089–1107

```
1091 Вызывает ConditionallyUpdateData()
1093 Если (bIsCachedDataValid)
1096   Объявляет — FText CustomText;
1097   Если (ExecuteOnFunctionStructView(WeakBindingsOwner.Get(), TargetPath, [&CustomText, this](FConstStructView StructView) { return GetPropertyFunctionTooltipText(StructView, CustomText); }))
1102     Возвращает CustomText
1106 Возвращает FText::FormatNamed(FormatableTooltipText, TEXT("SourceStruct"), SourceStructName)
```

<a id="sym-720969"></a>

## UE::PropertyBinding::FCachedBindingData::GetTooltipText::__anon651460c80302

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1098 · function

```
UE::PropertyBinding::FCachedBindingData::GetTooltipText::__anon651460c80302(FConstStructView StructView)
```

Лямбда AST · строки 1098–1100

```
1097 Захват лямбды — [&CustomText, this]
1099 Возвращает GetPropertyFunctionTooltipText(StructView, CustomText)
```

<a id="sym-720970"></a>

## UE::PropertyBinding::FCachedBindingData::GetColor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1109 · function

```
FLinearColor UE::PropertyBinding::FCachedBindingData::GetColor()
```

AST · строки 1109–1130

```
1111 Вызывает ConditionallyUpdateData()
1113 Если (bIsCachedDataValid)
1116   Если (CachedSourcePath.NumSegments() == 1)
1118     Объявляет — FLinearColor CustomColor;
1119     Если (ExecuteOnFunctionStructView(WeakBindingsOwner.Get(), TargetPath, [&CustomColor, this](FConstStructView StructView) { return GetPropertyFunctionIconColor(StructView, CustomColor); }))
1124       Возвращает CustomColor
1129 Возвращает Color
```

<a id="sym-720971"></a>

## UE::PropertyBinding::FCachedBindingData::GetColor::__anon651460c80402

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1120 · function

```
UE::PropertyBinding::FCachedBindingData::GetColor::__anon651460c80402(FConstStructView StructView)
```

Лямбда AST · строки 1120–1122

```
1119 Захват лямбды — [&CustomColor, this]
1121 Возвращает GetPropertyFunctionIconColor(StructView, CustomColor)
```

<a id="sym-720972"></a>

## UE::PropertyBinding::FCachedBindingData::GetImage

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1132 · function

```
const FSlateBrush * UE::PropertyBinding::FCachedBindingData::GetImage()
```

AST · строки 1132–1150

```
1134 Вызывает ConditionallyUpdateData()
1136 Если (bIsCachedDataValid)
1139   Объявляет — const FSlateBrush* CustomImage;
1140   Если (ExecuteOnFunctionStructView(WeakBindingsOwner.Get(), TargetPath, [&CustomImage, this](FConstStructView StructView) { return GetPropertyFunctionImage(StructView, CustomImage); }))
1145     Возвращает CustomImage
1149 Возвращает Image
```

<a id="sym-720973"></a>

## UE::PropertyBinding::FCachedBindingData::GetImage::__anon651460c80502

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1141 · function

```
UE::PropertyBinding::FCachedBindingData::GetImage::__anon651460c80502(FConstStructView StructView)
```

Лямбда AST · строки 1141–1143

```
1140 Захват лямбды — [&CustomImage, this]
1142 Возвращает GetPropertyFunctionImage(StructView, CustomImage)
```

<a id="sym-720974"></a>

## UE::PropertyBinding::FCachedBindingData::GetEdGraphSchema

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1153 · function

```
TNotNull<const UEdGraphSchema_K2 * > UE::PropertyBinding::FCachedBindingData::GetEdGraphSchema() const
```

AST · строки 1153–1156

```
1155 Возвращает GetDefault<UEdGraphSchema_K2>()
```

<a id="sym-720975"></a>

## UE::PropertyBinding::FCachedBindingData::ConditionallyUpdateData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1158 · function

```
void UE::PropertyBinding::FCachedBindingData::ConditionallyUpdateData()
```

AST · строки 1158–1187

```
1160 Объявляет — IPropertyBindingBindingCollectionOwner* BindingOwner = WeakBindingsOwner.Get();
1161 Если (BindingOwner == nullptr)
1163   Завершает вызов без значения
1166 Объявляет — const FPropertyBindingBindingCollection* EditorBindings = BindingOwner->GetEditorPropertyBindings();
1167 Если (EditorBindings == nullptr)
1169   Завершает вызов без значения
1172 Объявляет — const FPropertyBindingPath* CurrentSourcePath = EditorBindings->GetBindingSource(TargetPath);
1173 Объявляет — bool bPathsIdentical = false;
1174 Если (CurrentSourcePath)
1176   Записывает в bPathsIdentical значение CachedSourcePath == *CurrentSourcePath
1178 Иначе
1180   Записывает в bPathsIdentical значение CachedSourcePath.IsPathEmpty()
1183 Если (!bIsDataCached || !bPathsIdentical)
1185   Вызывает UpdateData()
```

<a id="sym-720976"></a>

## UE::PropertyBinding::IsPropertyBindable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1189 · function

```
bool UE::PropertyBinding::IsPropertyBindable(const FProperty & Property)
```

AST · строки 1189–1209

```
1191 Объявляет — const bool bIsUserEditable = Property.HasAnyPropertyFlags(CPF_Edit);
1192 Если (!bIsUserEditable)
1194   Вызывает UE_LOGF(LogPropertyBindingUtils, Verbose, "Property %ls is not bindable because it's not user-settable in the editor", *Property.GetName())
1196   Возвращает false
1199 Объявляет — const bool bPrivateOrProtected = !Property.HasAnyPropertyFlags(CPF_NativeAccessSpecifierPrivate | CPF_NativeAccessSpecifierProtected);
1200 Объявляет — const bool bPrivateButBlueprintAccessible = Property.GetBoolMetaData(FBlueprintMetadata::MD_AllowPrivateAccess);
1201 Если (!bPrivateOrProtected && !bPrivateButBlueprintAccessible)
1203   Вызывает UE_LOGF(LogPropertyBindingUtils, Verbose, "Property %ls is not bindable because it's either private or protected and not private-accessible to blueprints", *Property.GetName())
1205   Возвращает false
1208 Возвращает true
```

<a id="sym-720977"></a>

## FPropertyBindingExtension::IsPropertyExtendable

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1213 · function

```
bool FPropertyBindingExtension::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 1213–1255

```
1215 Объявляет — const FProperty* Property = InPropertyHandle.GetProperty();
1216 Если (Property == nullptr || Property->HasAnyPropertyFlags(GetDisallowedPropertyFlags()))
1218   Возвращает false
1222 Если (UE::PropertyBinding::HasMetaData(UE::PropertyBinding::MetaDataNoBindingName, InPropertyHandle.AsShared()))
1224   Возвращает false
1227 Объявляет — TArray<UObject*> OuterObjects;
1228 Вызывает InPropertyHandle.GetOuterObjects(OuterObjects)
1229 Если (OuterObjects.Num() == 1)
1232   Если (const IPropertyBindingBindingCollectionOwner* BindingsOwner = UE::PropertyBinding::FindBindingsOwner(OuterObjects[0]))
1234     Объявляет — FPropertyBindingPath TargetPath;
1237     Объявляет — const FGuid FallbackStructID = BindingsOwner->GetFallbackStructID();
1238     Объявляет — const TSharedPtr<const IPropertyHandle> SharedHandle = UE::PropertyBinding::MakeStructPropertyPathFromPropertyHandle( InPropertyHandle.AsShared(), TargetPath, FallbackStructID);
1241     Если (!TargetPath.GetStructID().IsValid())
1243       Возвращает false
1245     Иначе
1245       Если (const IPropertyHandle* BindablePropertyHandle = SharedHandle.Get())
1247         Если (!CanBindToProperty(TargetPath, *BindablePropertyHandle))
1249           Возвращает false
1254 Возвращает true
```

<a id="sym-720978"></a>

## FPropertyBindingExtension::ExtendWidgetRow

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1257 · function

```
void FPropertyBindingExtension::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1257–1487

```
1259 Если (!IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
1261   Завершает вызов без значения
1264 Объявляет — using namespace UE::PropertyBinding;
1266 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
1267 Объявляет — IPropertyBindingBindingCollectionOwner* BindingsOwner = nullptr;
1270 Объявляет — TArray<FBindingContextStruct> BindingContextStructs;
1271 Объявляет — TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs;
1274 Объявляет — FPropertyBindingPath TargetPath;
1276 Объявляет — TArray<UObject*> OuterObjects;
1277 Вызывает InPropertyHandle->GetOuterObjects(OuterObjects)
1278 Если (OuterObjects.Num() == 1)
1281   Записывает в BindingsOwner значение FindBindingsOwner(OuterObjects[0])
1282   Если (BindingsOwner)
1284     Объявляет — const FGuid FallbackStructID = BindingsOwner->GetFallbackStructID();
1286     Вызывает MakeStructPropertyPathFromPropertyHandle(InPropertyHandle, TargetPath, FallbackStructID)
1288     Вызывает BindingsOwner->GetBindableStructs(TargetPath.GetStructID(), AccessibleStructs)
1289     Вызывает BindingsOwner->AppendBindablePropertyFunctionStructs(AccessibleStructs)
1291     Объявляет — TMap<FString, FText> SectionNames;
1292     Перебор — for (TInstancedStruct InstancedStruct : AccessibleStructs)
1294       Объявляет — const FPropertyBindingBindableStructDescriptor& StructDesc = InstancedStruct.Get();
1295       Объявляет — const UStruct* Struct = StructDesc.Struct;
1297       Объявляет — FBindingContextStruct& ContextStruct = BindingContextStructs.AddDefaulted_GetRef();
1298       Записывает в ContextStruct.DisplayText значение FText::FromString(StructDesc.Name.ToString())
1299       Записывает в ContextStruct.Struct значение const_cast<UStruct*>(Struct)
1300       Записывает в ContextStruct.Category значение StructDesc.Category
1302       Вызывает UpdateContextStruct(InstancedStruct, ContextStruct, SectionNames)
1307 Объявляет — TSharedPtr<FCachedBindingData> CachedBindingData = CreateCachedBindingData(BindingsOwner, TargetPath, InPropertyHandle, AccessibleStructs);
1309 Объявляет — FPropertyBindingWidgetArgs Args;
1310 Записывает в Args.Property значение InPropertyHandle->GetProperty()
1312 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda([CachedBindingData](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { return CachedBindingData->CanBindToProperty(InProperty, InBindingChain); })
1317 Записывает в Args.OnCanBindToContextStructWithIndex значение FOnCanBindToContextStructWithIndex::CreateLambda([CachedBindingData](const UStruct* InStruct, int32 InStructIndex) { return CachedBindingData->CanBindToContextStruct(InStruct, InStructIndex); })
1322 Записывает в Args.OnCanAcceptPropertyOrChildrenWithBindingChain значение FOnCanAcceptPropertyOrChildrenWithBindingChain::CreateLambda([CachedBindingData](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { return CachedBindingData->CanAcceptPropertyOrChildren(InProperty, InBindingChain); })
1327 Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass) { return true; })
1332 Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda([CachedBindingData, &InDetailBuilder](FName InPropertyName, TConstArrayView<FBindingChainElement> InBindingChain) { CachedBindingData->AddBinding(InBindingChain); InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh(); })
1338 Записывает в Args.OnRemoveBinding значение FOnRemoveBinding::CreateLambda([CachedBindingData, &InDetailBuilder](FName InPropertyName) { CachedBindingData->RemoveBinding(FPropertyBindingBindingCollection::ESearchMode::Exact); InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh(); })
1344 Записывает в Args.OnCanRemoveBinding значение FOnCanRemoveBinding::CreateLambda([CachedBindingData](FName InPropertyName) { return CachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Exact); })
1349 Записывает в Args.CurrentBindingText значение MakeAttributeLambda([CachedBindingData]() { return CachedBindingData->GetText(); })
1354 Записывает в Args.CurrentBindingToolTipText значение MakeAttributeLambda([CachedBindingData]() { return CachedBindingData->GetTooltipText(); })
1359 Записывает в Args.CurrentBindingImage значение MakeAttributeLambda([CachedBindingData]() -> const FSlateBrush* { return CachedBindingData->GetImage(); })
1364 Записывает в Args.CurrentBindingColor значение MakeAttributeLambda([CachedBindingData]() -> FLinearColor { return CachedBindingData->GetColor(); })
1369 Если (BindingsOwner)
1371   Записывает в Args.OnResolveIndirection значение FOnResolveIndirection::CreateLambda([CachedBindingData](TConstArrayView<FBindingChainElement> InBindingChain) { return CachedBindingData->ResolveIndirection(InBindingChain); })
1377 Записывает в Args.BindButtonStyle значение &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly")
1378 Записывает в Args.bAllowNewBindings значение false
1379 Записывает в Args.bAllowArrayElementBindings значение CanBindToArrayElements()
1380 Записывает в Args.bAllowUObjectFunctions значение false
1382 Если (CanPromoteToParameter(InPropertyHandle))
1384   Объявляет — auto PromoteToParameterAndRefresh = [CachedBindingData, &InDetailBuilder](FName InPropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc, TSharedPtr<const FPropertyInfoOverride> InPropertyInfoOverride) { CachedBindingData->PromoteToParameter(InPropertyName, InStructDesc, InPropertyInfoOverride); InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh(); };
1390   Записывает в Args.MenuExtender значение MakeShared<FExtender>()
1391   Вызывает Args.MenuExtender->AddMenuExtension( TEXT("BindingActions"), EExtensionHook::After, /*CommandList*/ nullptr, FMenuExtensionDelegate::CreateLambda([CachedBindingData, AccessibleStructs = MoveTemp(AccessibleStructs), InPropertyHandle, PromoteToParameterAndRefresh](FMenuBuilder& MenuBuilder) { const FProperty* Property = InPropertyHandle->GetProperty(); check(Property); const FName PropertyName = Property->GetFName(); const TSharedRef<FCachedBindingData> CachedBindingDataRef = CachedBindingData.ToSharedRef(); auto AddMenuEntry = [PropertyName, PromoteToParameterAndRefresh](FMenuBuilder& InMenuBuilder, const FPropertyBindingBindableStructDescriptor& ContextStruct, const TSharedRef<FCachedBindingData>& InCachedBindingData, FMenuSectionHelper& InSectionHelper) { TArray<TSharedPtr<const FPropertyInfoOverride>> PropertyInfoOverrides; if (InCachedBindingData->CanCreateParameter(ContextStruct, /*out*/PropertyInfoOverrides)) { const FString Section = ContextStruct.GetSection(); if (!Section.IsEmpty()) { InSectionHelper.SetSection(FText::FromString(Section)); } if (PropertyInfoOverrides.IsEmpty()) { InMenuBuilder.AddMenuEntry(FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, ContextStruct]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), nullptr); }), MakeContextStructWidget(InCachedBindingData->GetEdGraphSchema(), ContextStruct)); } else { InMenuBuilder.AddSubMenu(MakeContextStructWidget(InCachedBindingData->GetEdGraphSchema(), ContextStruct), FNewMenuDelegate::CreateLambda([InCachedBindingData, PropertyName, ContextStruct, PropertyInfoOverrides = MoveTemp(PropertyInfoOverrides), PromoteToParameterAndRefresh](FMenuBuilder& InSubMenuBuilder) { FMenuSectionHelper SectionHelper(InSubMenuBuilder); SectionHelper.SetSection(LOCTEXT("RefTypeParams", "Reference Types")); for (const TSharedPtr<const FPropertyInfoOverride>& PropertyInfoOverride : PropertyInfoOverrides) { InSubMenuBuilder.AddMenuEntry( FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, &ContextStruct, PropertyInfoOverride]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), PropertyInfoOverride); }), MakeBindingPropertyInfoWidget(InCachedBindingData->GetEdGraphSchema(), PropertyInfoOverride->TypeNameText, PropertyInfoOverride->PinType)); } })); } } }; if (AccessibleStructs.Num() > 1) { MenuBuilder.AddSubMenu( LOCTEXT("PromoteToParameter", "Promote to Parameter"), LOCTEXT("PromoteToParameterTooltip", "Create a new parameter of the same type as the property, copy value over, and bind the property to the new parameter."), FNewMenuDelegate::CreateLambda([CachedBindingDataRef, &AccessibleStructs, &InPropertyHandle, PropertyName, AddMenuEntry](FMenuBuilder& InMenuBuilder) { FMenuSectionHelper SectionHelper(InMenuBuilder); for (const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& InstancedContextStruct : AccessibleStructs) { AddMenuEntry(InMenuBuilder, InstancedContextStruct.Get(), CachedBindingDataRef, SectionHelper); } }) ); } else if (AccessibleStructs.Num() == 1) { TArray<TSharedPtr<const FPropertyInfoOverride>> PropertyInfoOverrides; if (CachedBindingDataRef->CanCreateParameter(AccessibleStructs[0].Get(), /*out*/PropertyInfoOverrides)) { MenuBuilder.AddMenuEntry( LOCTEXT("PromoteToParameter", "Promote to Parameter"), LOCTEXT("PromoteToParameterTooltip", "Create a new parameter of the same type as the property, copy value over, and bind the property to the new parameter."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, AccessibleStruct = AccessibleStructs[0]]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(AccessibleStruct), TSharedPtr<const FPropertyInfoOverride>()); }))); } } }) )
1479 Вызывает CustomizeDetailWidgetRow(InWidgetRow, InDetailBuilder, BindingsOwner, InPropertyHandle, TargetPath, CachedBindingData)
1481 Вызывает CustomizePropertyBindingWidgetArgs(Args, BindingsOwner, TargetPath, CachedBindingData)
1483 Операция — InWidgetRow.ExtensionContent() [ PropertyAccessEditor.MakePropertyBindingWidget(BindingContextStructs, Args) ]
```

<a id="sym-720979"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80602

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1313 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80602(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 1313–1315

```
1312 Захват лямбды — [CachedBindingData]
1314 Возвращает CachedBindingData->CanBindToProperty(InProperty, InBindingChain)
```

<a id="sym-720980"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80702

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1318 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80702(const UStruct* InStruct, int32 InStructIndex)
```

Лямбда AST · строки 1318–1320

```
1317 Захват лямбды — [CachedBindingData]
1319 Возвращает CachedBindingData->CanBindToContextStruct(InStruct, InStructIndex)
```

<a id="sym-720981"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80802

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1323 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80802(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 1323–1325

```
1322 Захват лямбды — [CachedBindingData]
1324 Возвращает CachedBindingData->CanAcceptPropertyOrChildren(InProperty, InBindingChain)
```

<a id="sym-720982"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80902

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1328 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80902(UClass* InClass)
```

Лямбда AST · строки 1328–1330

```
1327 Захват лямбды — []
1329 Возвращает true
```

<a id="sym-720983"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80a02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1333 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80a02(FName InPropertyName, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 1333–1336

```
1332 Захват лямбды — [CachedBindingData, &InDetailBuilder]
1334 Вызывает CachedBindingData->AddBinding(InBindingChain)
1335 Вызывает InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh()
```

<a id="sym-720984"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80b02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1339 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80b02(FName InPropertyName)
```

Лямбда AST · строки 1339–1342

```
1338 Захват лямбды — [CachedBindingData, &InDetailBuilder]
1340 Вызывает CachedBindingData->RemoveBinding(FPropertyBindingBindingCollection::ESearchMode::Exact)
1341 Вызывает InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh()
```

<a id="sym-720985"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80c02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1345 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80c02(FName InPropertyName)
```

Лямбда AST · строки 1345–1347

```
1344 Захват лямбды — [CachedBindingData]
1346 Возвращает CachedBindingData->HasBinding(FPropertyBindingBindingCollection::ESearchMode::Exact)
```

<a id="sym-720986"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80d02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1350 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80d02()
```

Лямбда AST · строки 1350–1352

```
1349 Захват лямбды — [CachedBindingData]
1351 Возвращает CachedBindingData->GetText()
```

<a id="sym-720987"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80e02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1355 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80e02()
```

Лямбда AST · строки 1355–1357

```
1354 Захват лямбды — [CachedBindingData]
1356 Возвращает CachedBindingData->GetTooltipText()
```

<a id="sym-720988"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80f02

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1360 · function

```
const FSlateBrush * FPropertyBindingExtension::ExtendWidgetRow::__anon651460c80f02()
```

Лямбда AST · строки 1360–1362

```
1359 Захват лямбды — [CachedBindingData]
1361 Возвращает CachedBindingData->GetImage()
```

<a id="sym-720989"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81002

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1365 · function

```
FLinearColor FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81002()
```

Лямбда AST · строки 1365–1367

```
1364 Захват лямбды — [CachedBindingData]
1366 Возвращает CachedBindingData->GetColor()
```

<a id="sym-720990"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81102

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1372 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81102(TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 1372–1374

```
1371 Захват лямбды — [CachedBindingData]
1373 Возвращает CachedBindingData->ResolveIndirection(InBindingChain)
```

<a id="sym-720991"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81202

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1385 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81202(FName InPropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor> InStructDesc, TSharedPtr<const FPropertyInfoOverride> InPropertyInfoOverride)
```

Лямбда AST · строки 1385–1388

```
1384 Захват лямбды — [CachedBindingData, &InDetailBuilder]
1386 Вызывает CachedBindingData->PromoteToParameter(InPropertyName, InStructDesc, InPropertyInfoOverride)
1387 Вызывает InDetailBuilder.GetPropertyUtilities()->RequestForceRefresh()
```

<a id="sym-720992"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1396 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1396–1475

```
1395 Захват лямбды — [CachedBindingData, AccessibleStructs = MoveTemp(AccessibleStructs), InPropertyHandle, PromoteToParameterAndRefresh]
1397 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
1398 Вызывает check(Property)
1399 Объявляет — const FName PropertyName = Property->GetFName();
1400 Объявляет — const TSharedRef<FCachedBindingData> CachedBindingDataRef = CachedBindingData.ToSharedRef();
1402 Объявляет — auto AddMenuEntry = [PropertyName, PromoteToParameterAndRefresh](FMenuBuilder& InMenuBuilder, const FPropertyBindingBindableStructDescriptor& ContextStruct, const TSharedRef<FCachedBindingData>& InCachedBindingData, FMenuSectionHelper& InSectionHelper) { TArray<TSharedPtr<const FPropertyInfoOverride>> PropertyInfoOverrides; if (InCachedBindingData->CanCreateParameter(ContextStruct, /*out*/PropertyInfoOverrides)) { const FString Section = ContextStruct.GetSection(); if (!Section.IsEmpty()) { InSectionHelper.SetSection(FText::FromString(Section)); } if (PropertyInfoOverrides.IsEmpty()) { InMenuBuilder.AddMenuEntry(FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, ContextStruct]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), nullptr); }), MakeContextStructWidget(InCachedBindingData->GetEdGraphSchema(), ContextStruct)); } else { InMenuBuilder.AddSubMenu(MakeContextStructWidget(InCachedBindingData->GetEdGraphSchema(), ContextStruct), FNewMenuDelegate::CreateLambda([InCachedBindingData, PropertyName, ContextStruct, PropertyInfoOverrides = MoveTemp(PropertyInfoOverrides), PromoteToParameterAndRefresh](FMenuBuilder& InSubMenuBuilder) { FMenuSectionHelper SectionHelper(InSubMenuBuilder); SectionHelper.SetSection(LOCTEXT("RefTypeParams", "Reference Types")); for (const TSharedPtr<const FPropertyInfoOverride>& PropertyInfoOverride : PropertyInfoOverrides) { InSubMenuBuilder.AddMenuEntry( FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, &ContextStruct, PropertyInfoOverride]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), PropertyInfoOverride); }), MakeBindingPropertyInfoWidget(InCachedBindingData->GetEdGraphSchema(), PropertyInfoOverride->TypeNameText, PropertyInfoOverride->PinType)); } })); } } };
1444 Если (AccessibleStructs.Num() > 1)
1446   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PromoteToParameter", "Promote to Parameter"), LOCTEXT("PromoteToParameterTooltip", "Create a new parameter of the same type as the property, copy value over, and bind the property to the new parameter."), FNewMenuDelegate::CreateLambda([CachedBindingDataRef, &AccessibleStructs, &InPropertyHandle, PropertyName, AddMenuEntry](FMenuBuilder& InMenuBuilder) { FMenuSectionHelper SectionHelper(InMenuBuilder); for (const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& InstancedContextStruct : AccessibleStructs) { AddMenuEntry(InMenuBuilder, InstancedContextStruct.Get(), CachedBindingDataRef, SectionHelper); } }) )
1459 Иначе
1459   Если (AccessibleStructs.Num() == 1)
1461     Объявляет — TArray<TSharedPtr<const FPropertyInfoOverride>> PropertyInfoOverrides;
1462     Если (CachedBindingDataRef->CanCreateParameter(AccessibleStructs[0].Get(), /*out*/PropertyInfoOverrides))
1464       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PromoteToParameter", "Promote to Parameter"), LOCTEXT("PromoteToParameterTooltip", "Create a new parameter of the same type as the property, copy value over, and bind the property to the new parameter."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, AccessibleStruct = AccessibleStructs[0]]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(AccessibleStruct), TSharedPtr<const FPropertyInfoOverride>()); })))
```

<a id="sym-720993"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1403 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402(FMenuBuilder& InMenuBuilder, const FPropertyBindingBindableStructDescriptor& ContextStruct, const TSharedRef<FCachedBindingData>& InCachedBindingData, FMenuSectionHelper& InSectionHelper)
```

Лямбда AST · строки 1403–1442

```
1402 Захват лямбды — [PropertyName, PromoteToParameterAndRefresh]
1404 Объявляет — TArray<TSharedPtr<const FPropertyInfoOverride>> PropertyInfoOverrides;
1405 Если (InCachedBindingData->CanCreateParameter(ContextStruct, /*out*/PropertyInfoOverrides))
1407   Объявляет — const FString Section = ContextStruct.GetSection();
1408   Если (!Section.IsEmpty())
1410     Вызывает InSectionHelper.SetSection(FText::FromString(Section))
1413   Если (PropertyInfoOverrides.IsEmpty())
1415     Вызывает InMenuBuilder.AddMenuEntry(FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, ContextStruct]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), nullptr); }), MakeContextStructWidget(InCachedBindingData->GetEdGraphSchema(), ContextStruct))
1422   Иначе
1424     Вызывает InMenuBuilder.AddSubMenu(MakeContextStructWidget(InCachedBindingData->GetEdGraphSchema(), ContextStruct), FNewMenuDelegate::CreateLambda([InCachedBindingData, PropertyName, ContextStruct, PropertyInfoOverrides = MoveTemp(PropertyInfoOverrides), PromoteToParameterAndRefresh](FMenuBuilder& InSubMenuBuilder) { FMenuSectionHelper SectionHelper(InSubMenuBuilder); SectionHelper.SetSection(LOCTEXT("RefTypeParams", "Reference Types")); for (const TSharedPtr<const FPropertyInfoOverride>& PropertyInfoOverride : PropertyInfoOverrides) { InSubMenuBuilder.AddMenuEntry( FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, &ContextStruct, PropertyInfoOverride]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), PropertyInfoOverride); }), MakeBindingPropertyInfoWidget(InCachedBindingData->GetEdGraphSchema(), PropertyInfoOverride->TypeNameText, PropertyInfoOverride->PinType)); } }))
```

<a id="sym-720994"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402::__anon651460c81502

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1417 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402::__anon651460c81502()
```

Лямбда AST · строки 1417–1419

```
1416 Захват лямбды — [PromoteToParameterAndRefresh, PropertyName, ContextStruct]
1418 Вызывает PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), nullptr)
```

<a id="sym-720995"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402::__anon651460c81602

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1426 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402::__anon651460c81602(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 1426–1439

```
1425 Захват лямбды — [InCachedBindingData, PropertyName, ContextStruct, PropertyInfoOverrides = MoveTemp(PropertyInfoOverrides), PromoteToParameterAndRefresh]
1427 Объявляет — FMenuSectionHelper SectionHelper(InSubMenuBuilder);
1428 Вызывает SectionHelper.SetSection(LOCTEXT("RefTypeParams", "Reference Types"))
1429 Перебор — for (const TSharedPtr<const FPropertyInfoOverride>& PropertyInfoOverride : PropertyInfoOverrides)
1431   Вызывает InSubMenuBuilder.AddMenuEntry( FExecuteAction::CreateLambda( [PromoteToParameterAndRefresh, PropertyName, &ContextStruct, PropertyInfoOverride]() { PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), PropertyInfoOverride); }), MakeBindingPropertyInfoWidget(InCachedBindingData->GetEdGraphSchema(), PropertyInfoOverride->TypeNameText, PropertyInfoOverride->PinType))
```

<a id="sym-720996"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402::__anon651460c81602::__anon651460c81702

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1434 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81402::__anon651460c81602::__anon651460c81702()
```

Лямбда AST · строки 1434–1436

```
1433 Захват лямбды — [PromoteToParameterAndRefresh, PropertyName, &ContextStruct, PropertyInfoOverride]
1435 Вызывает PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(ContextStruct), PropertyInfoOverride)
```

<a id="sym-720997"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81802

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1450 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81802(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 1450–1456

```
1449 Захват лямбды — [CachedBindingDataRef, &AccessibleStructs, &InPropertyHandle, PropertyName, AddMenuEntry]
1451 Объявляет — FMenuSectionHelper SectionHelper(InMenuBuilder);
1452 Перебор — for (const TInstancedStruct<FPropertyBindingBindableStructDescriptor>& InstancedContextStruct : AccessibleStructs)
1454   Вызывает AddMenuEntry(InMenuBuilder, InstancedContextStruct.Get(), CachedBindingDataRef, SectionHelper)
```

<a id="sym-720998"></a>

## FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81902

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1470 · function

```
FPropertyBindingExtension::ExtendWidgetRow::__anon651460c81302::__anon651460c81902()
```

Лямбда AST · строки 1470–1472

```
1469 Захват лямбды — [PromoteToParameterAndRefresh, PropertyName, AccessibleStruct = AccessibleStructs[0]]
1471 Вызывает PromoteToParameterAndRefresh(PropertyName, TConstStructView<FPropertyBindingBindableStructDescriptor>(AccessibleStruct), TSharedPtr<const FPropertyInfoOverride>())
```

<a id="sym-720999"></a>

## FPropertyBindingExtension::CreateCachedBindingData

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1489 · function

```
TSharedPtr<UE::PropertyBinding::FCachedBindingData> FPropertyBindingExtension::CreateCachedBindingData(IPropertyBindingBindingCollectionOwner * InBindingsOwner,const FPropertyBindingPath & InTargetPath,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const TConstArrayView<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> InAccessibleStructs) const
```

AST · строки 1489–1492

```
1491 Возвращает MakeShared<UE::PropertyBinding::FCachedBindingData>(InBindingsOwner, InTargetPath, InPropertyHandle, InAccessibleStructs)
```

<a id="sym-721000"></a>

## FPropertyBindingExtension::GetPromotionToParameterOverrideInternal

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/Private/PropertyBindingExtension.cpp, строка 1494 · function

```
bool FPropertyBindingExtension::GetPromotionToParameterOverrideInternal(const FProperty & InProperty,bool & bOutOverride) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1494–1497

```
1496 Возвращает false
```

