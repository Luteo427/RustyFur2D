# Записи 1170001–1171000

[По модулям](README.md) · [Предыдущий том](symbols-1170.md) · [Следующий том](symbols-1172.md)

<a id="sym-1170001"></a>

## FAndroidInputInterface::GetMappedInputDeviceId

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 265 · function

```
const FInputDeviceId FAndroidInputInterface::GetMappedInputDeviceId(int32 ControllerId)
```

AST · строки 265–278

```
267 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
268 Если (GetInputDeviceByControllerId(ControllerId, &DeviceInfo))
270   Объявляет — MappingState PotentState = AndroidEnableInputDeviceListener ? MappingState::ToValidate : MappingState::Valid;
271   Если (DeviceInfo->DeviceState >= PotentState)
273     Возвращает InternalDeviceIdMappings.FindDeviceId(DeviceInfo->Descriptor)
277 Возвращает INPUTDEVICEID_NONE
```

<a id="sym-1170002"></a>

## FAndroidInputInterface::GetGamepadControllerName

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 280 · function

```
const FName FAndroidInputInterface::GetGamepadControllerName(int32 ControllerId)
```

AST · строки 280–292

```
282 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
283 Если (GetInputDeviceByControllerId(ControllerId, &DeviceInfo))
285   Объявляет — MappingState PotentState = AndroidEnableInputDeviceListener ? MappingState::ToValidate : MappingState::Valid;
286   Если (DeviceInfo->DeviceState >= PotentState)
288     Возвращает DeviceInfo->Name
291 Возвращает InputClassName_DefaultGamepad
```

<a id="sym-1170003"></a>

## FAndroidInputInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 294 · function

```
void FAndroidInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 294–302

```
296 Записывает в MessageHandler значение InMessageHandler
298 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
300   Вызывает (*DeviceIt)->SetMessageHandler(InMessageHandler)
```

<a id="sym-1170004"></a>

## FAndroidInputInterface::AddExternalInputDevice

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 304 · function

```
void FAndroidInputInterface::AddExternalInputDevice(TSharedPtr<IInputDevice> InputDevice)
```

AST · строки 304–310

```
306 Если (InputDevice.IsValid())
308   Вызывает ExternalInputDevices.Add(InputDevice)
```

<a id="sym-1170005"></a>

## FAndroidInputInterface::MapControllerToPlayer

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 312 · function

```
void FAndroidInputInterface::MapControllerToPlayer(const FString & ControllerDescriptor,EInputDeviceConnectionState State)
```

AST · строки 312–355

```
314 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
316 Объявляет — FInputDeviceId DeviceId = InternalDeviceIdMappings.GetOrCreateDeviceId(ControllerDescriptor);
317 Вызывает check(DeviceId != INPUTDEVICEID_NONE)
319 Объявляет — FPlatformUserId PlatformUserId = PLATFORMUSERID_NONE;
320 Если (State == EInputDeviceConnectionState::Connected)
322   Записывает в PlatformUserId значение DeviceMapper.GetUserForInputDevice(DeviceId)
323   Если (PlatformUserId == PLATFORMUSERID_NONE)
325     Записывает в PlatformUserId значение DeviceMapper.GetPlatformUserForNewlyConnectedDevice()
329   Объявляет — FName DeviceName = InputClassName_DefaultGamepad;
330   Перебор — for (const TPair<int32, FAndroidInputDeviceInfo>& Pair : InputDeviceInfoMap)
332     Если (Pair.Value.Descriptor == ControllerDescriptor)
334       Если (!Pair.Value.Name.IsNone())
336         Записывает в DeviceName значение Pair.Value.Name
338       Выходит из ближайшего цикла или switch — break;
342   Объявляет — FInputDeviceDescriptor Desc;
343   Записывает в Desc.InputDeviceName значение DeviceName
344   Записывает в Desc.HardwareDeviceHandle значение DeviceId
345   Записывает в Desc.HardwareDeviceIdentifier значение FName(*ControllerDescriptor)
346   Вызывает FInputDeviceRegistry::RegisterDevice(Desc)
348 Иначе
348   Если (State == EInputDeviceConnectionState::Disconnected)
350     Записывает в PlatformUserId значение DeviceMapper.GetUserForInputDevice(DeviceId)
352 Вызывает check(PlatformUserId != PLATFORMUSERID_NONE)
354 Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, PlatformUserId, State)
```

<a id="sym-1170006"></a>

## AndroidThunkCpp_GetInputDeviceInfo

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 357 · prototype

```
bool AndroidThunkCpp_GetInputDeviceInfo(int32 deviceId,FAndroidInputDeviceInfo & results)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170007"></a>

## FAndroidInputInterface::Tick

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 359 · function

```
void FAndroidInputInterface::Tick(float DeltaTime)
```

AST · строки 359–365

```
361 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
363   Вызывает (*DeviceIt)->Tick(DeltaTime)
```

<a id="sym-1170008"></a>

## FAndroidInputInterface::SetLightColor

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 367 · function

```
void FAndroidInputInterface::SetLightColor(int32 ControllerId,FColor Color)
```

AST · строки 367–373

```
369 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
371   Вызывает (*DeviceIt)->SetLightColor(ControllerId, Color)
```

<a id="sym-1170009"></a>

## FAndroidInputInterface::ResetLightColor

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 375 · function

```
void FAndroidInputInterface::ResetLightColor(int32 ControllerId)
```

AST · строки 375–381

```
377 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
379   Вызывает (*DeviceIt)->ResetLightColor(ControllerId)
```

<a id="sym-1170010"></a>

## FAndroidInputInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 383 · function

```
void FAndroidInputInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 383–464

```
385 Объявляет — bool bDidFeedback = false;
386 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
388   Если ((*DeviceIt)->SupportsForceFeedback(ControllerId))
390     Записывает в bDidFeedback значение true
391     Вызывает (*DeviceIt)->SetChannelValue(ControllerId, ChannelType, Value)
396 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
397 Объявляет — FAndroidGamepadDeviceMapping* DeviceData = nullptr;
398 Объявляет — bool Succeeded = GetInputDeviceByControllerId(ControllerId, &DeviceInfo, &DeviceData);
399 Если (Succeeded && !bDidFeedback && IsControllerAssignedToGamepad(ControllerId) && GAndroidUseControllerFeedback != 0 && DeviceInfo->FeedbackMotorCount > 0)
404   Выбор ветви — switch (ChannelType)
406     Ветка FForceFeedbackChannelType::LEFT_LARGE
407       Записывает в DeviceData->ControllerVibeState.VibeValues.LeftLarge значение Value
408       Выходит из ближайшего цикла или switch — break;
410     Ветка FForceFeedbackChannelType::LEFT_SMALL
411       Записывает в DeviceData->ControllerVibeState.VibeValues.LeftSmall значение Value
412       Выходит из ближайшего цикла или switch — break;
414     Ветка FForceFeedbackChannelType::RIGHT_LARGE
415       Записывает в DeviceData->ControllerVibeState.VibeValues.RightLarge значение Value
416       Выходит из ближайшего цикла или switch — break;
418     Ветка FForceFeedbackChannelType::RIGHT_SMALL
419       Записывает в DeviceData->ControllerVibeState.VibeValues.RightSmall значение Value
420       Выходит из ближайшего цикла или switch — break;
422     Ветка default
424       Выходит из ближайшего цикла или switch — break;
426   Записывает в bDidFeedback значение true
429 Обновляет bDidFeedback операцией |= с IsGamepadAttached() && bControllersBlockDeviceFeedback
432 Если (bDidFeedback)
434   Записывает в VibeValues.LeftLarge значение VibeValues.RightLarge = VibeValues.LeftSmall = VibeValues.RightSmall = 0.0f
435   Завершает вызов без значения
442 Выбор ветви — switch (ChannelType)
444   Ветка FForceFeedbackChannelType::LEFT_LARGE
445     Записывает в VibeValues.LeftLarge значение Value
446     Выходит из ближайшего цикла или switch — break;
448   Ветка FForceFeedbackChannelType::LEFT_SMALL
449     Записывает в VibeValues.LeftSmall значение Value
450     Выходит из ближайшего цикла или switch — break;
452   Ветка FForceFeedbackChannelType::RIGHT_LARGE
453     Записывает в VibeValues.RightLarge значение Value
454     Выходит из ближайшего цикла или switch — break;
456   Ветка FForceFeedbackChannelType::RIGHT_SMALL
457     Записывает в VibeValues.RightSmall значение Value
458     Выходит из ближайшего цикла или switch — break;
460   Ветка default
462     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170011"></a>

## FAndroidInputInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 466 · function

```
void FAndroidInputInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 466–502

```
468 Объявляет — bool bDidFeedback = false;
469 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
471   Если ((*DeviceIt)->SupportsForceFeedback(ControllerId))
473     Записывает в bDidFeedback значение true
474     Вызывает (*DeviceIt)->SetChannelValues(ControllerId, Values)
479 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
480 Объявляет — FAndroidGamepadDeviceMapping* DeviceData = nullptr;
481 Объявляет — bool Succeeded = GetInputDeviceByControllerId(ControllerId, &DeviceInfo, &DeviceData);
482 Если (Succeeded && !bDidFeedback && IsControllerAssignedToGamepad(ControllerId) && GAndroidUseControllerFeedback != 0 && DeviceInfo->FeedbackMotorCount > 0)
487   Записывает в DeviceData->ControllerVibeState.VibeValues значение Values
488   Записывает в bDidFeedback значение true
491 Обновляет bDidFeedback операцией |= с IsGamepadAttached() && bControllersBlockDeviceFeedback
494 Если (bDidFeedback)
496   Записывает в VibeValues.LeftLarge значение VibeValues.RightLarge = VibeValues.LeftSmall = VibeValues.RightSmall = 0.0f
498 Иначе
500   Записывает в VibeValues значение Values
```

<a id="sym-1170012"></a>

## FAndroidInputInterface::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 504 · function

```
void FAndroidInputInterface::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

AST · строки 504–514

```
506 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
508   Объявляет — IHapticDevice* HapticDevice = (*DeviceIt)->GetHapticDevice();
509   Если (HapticDevice)
511     Вызывает HapticDevice->SetHapticFeedbackValues(ControllerId, Hand, Values)
```

<a id="sym-1170013"></a>

## AndroidThunkCpp_IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 516 · prototype

```
bool AndroidThunkCpp_IsGamepadAttached()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170014"></a>

## FAndroidInputInterface::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 518 · function

```
bool FAndroidInputInterface::IsGamepadAttached() const
```

AST · строки 518–542

```
521 Перебор — for (TPair<int32, FAndroidInputDeviceInfo> KVP : InputDeviceInfoMap)
523   Объявляет — const FAndroidInputDeviceInfo& CurrentDevice = KVP.Value;
525   Если ((CurrentDevice.DeviceType == InputDeviceType::GameController) && (CurrentDevice.DeviceState == MappingState::Valid))
528     Возвращает true
532 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateConstIterator(); DeviceIt; ++DeviceIt)
534   Если ((*DeviceIt)->IsGamepadAttached())
536     Возвращает true
541 Возвращает AndroidThunkCpp_IsGamepadAttached()
```

<a id="sym-1170015"></a>

## ConvertToByte

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 544 · function

```
int32 ConvertToByte(float Value)
```

AST · строки 544–548

```
546 Объявляет — int32 Setting = (int32)(Value * 255.0f);
547 Возвращает Setting < 0 ? 0 : (Setting < 255 ? Setting : 255)
```

<a id="sym-1170016"></a>

## AndroidThunkCpp_Vibrate

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 550 · prototype

```
void AndroidThunkCpp_Vibrate(int32 Intensity,int32 Duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170017"></a>

## AndroidThunkCpp_SetInputDeviceVibrators

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 551 · prototype

```
bool AndroidThunkCpp_SetInputDeviceVibrators(int32 deviceId,int32 leftIntensity,int32 leftDuration,int32 rightIntensity,int32 rightDuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170018"></a>

## FAndroidInputInterface::UpdateVibeMotors

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 553 · function

```
void FAndroidInputInterface::UpdateVibeMotors()
```

AST · строки 553–596

```
556 Объявляет — bool bActive = CurrentVibeIntensity > 0;
557 Если (!FAppEventManager::GetInstance()->IsGameInFocus())
559   Если (bActive)
561     Вызывает AndroidThunkCpp_Vibrate(0, MaxVibeTime)
562     Записывает в CurrentVibeIntensity значение 0
564   Завершает вызов без значения
568 Объявляет — const float MaxLeft = VibeValues.LeftLarge > VibeValues.LeftSmall ? VibeValues.LeftLarge : VibeValues.LeftSmall;
569 Объявляет — const float MaxRight = VibeValues.RightLarge > VibeValues.RightSmall ? VibeValues.RightLarge : VibeValues.RightSmall;
570 Объявляет — float Value = MaxLeft > MaxRight ? MaxLeft : MaxRight;
573 Если (GAndroidVibrationThreshold > 0.0f)
575   Записывает в Value значение Value < GAndroidVibrationThreshold ? 0.0f : 1.0f
578 Объявляет — int32 Intensity = ConvertToByte(Value);
581 Объявляет — double CurrentTime = FPlatformTime::Seconds();
582 Объявляет — bool bOvertime = 1000 * (CurrentTime - LastVibeUpdateTime) >= MaxVibeTime;
583 Если (bActive && bOvertime)
585   Записывает в CurrentVibeIntensity значение 0
589 Если (CurrentVibeIntensity != Intensity)
591   Вызывает AndroidThunkCpp_Vibrate(Intensity, MaxVibeTime)
592   Записывает в CurrentVibeIntensity значение Intensity
593   Записывает в LastVibeUpdateTime значение CurrentTime
```

<a id="sym-1170019"></a>

## FAndroidInputInterface::UpdateControllerVibeMotors

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 598 · function

```
void FAndroidInputInterface::UpdateControllerVibeMotors(int32 DeviceId,ControllerClassType ControllerClass,FAndroidControllerVibeState & State)
```

AST · строки 598–655

```
601 Объявляет — bool bActive = State.LeftIntensity > 0 || State.RightIntensity > 0;
602 Если (!FAppEventManager::GetInstance()->IsGameInFocus())
604   Если (bActive)
606     Вызывает AndroidThunkCpp_SetInputDeviceVibrators(DeviceId, 0, MaxVibeTime, 0, MaxVibeTime)
607     Записывает в State.LeftIntensity значение 0
608     Записывает в State.RightIntensity значение 0
610   Завершает вызов без значения
613 Объявляет — float MaxLeft;
614 Объявляет — float MaxRight;
617 Выбор ветви — switch (ControllerClass)
619   Ветка ControllerClassType::PlaystationWireless
625   Ветка ControllerClassType::Generic
626   Ветка ControllerClassType::XBoxWired
627   Ветка ControllerClassType::XBoxWireless
628   Ветка default
629     Записывает в MaxLeft значение (State.VibeValues.LeftLarge > State.VibeValues.LeftSmall ? State.VibeValues.LeftLarge : State.VibeValues.LeftSmall)
630     Записывает в MaxRight значение (State.VibeValues.RightLarge > State.VibeValues.RightSmall ? State.VibeValues.RightLarge : State.VibeValues.RightSmall)
631     Выходит из ближайшего цикла или switch — break;
634 Объявляет — int32 LeftIntensity = ConvertToByte(MaxLeft);
635 Объявляет — int32 RightIntensity = ConvertToByte(MaxRight);
638 Объявляет — double CurrentTime = FPlatformTime::Seconds();
639 Объявляет — bool bOvertime = 1000 * (CurrentTime - State.LastVibeUpdateTime) >= MaxVibeTime;
640 Если (bActive && bOvertime)
642   Записывает в State.LeftIntensity значение 0
643   Записывает в State.RightIntensity значение 0
647 Если (State.LeftIntensity != LeftIntensity || State.RightIntensity != RightIntensity)
649   Вызывает AndroidThunkCpp_SetInputDeviceVibrators(DeviceId, LeftIntensity, MaxVibeTime, RightIntensity, MaxVibeTime)
650   Записывает в State.LeftIntensity значение LeftIntensity
651   Записывает в State.RightIntensity значение RightIntensity
652   Записывает в State.LastVibeUpdateTime значение CurrentTime
```

<a id="sym-1170020"></a>

## AndroidThunkCpp_PushSensorEvents

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1111 · prototype

```
void AndroidThunkCpp_PushSensorEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170021"></a>

## FAndroidInputInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1113 · function

```
void FAndroidInputInterface::SendControllerEvents()
```

AST с фрагментами · строки 1113–1509

```
1116 Вызывает AndroidThunkCpp_PushSensorEvents()
1118 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1121 Вызывает UpdateVibeMotors()
1124 Если (bAllowControllers)
1126   Объявляет — MappingState StateToCheck = AndroidEnableInputDeviceListener ? MappingState::ToActivate : MappingState::ToValidate;
1127   Объявляет — MappingState StateSwitchTo = AndroidEnableInputDeviceListener ? MappingState::ToValidate : MappingState::Valid;
1129   Объявляет — TArray<int32> DeviceToRemove;
1130   Перебор — for (TPair<int32, FAndroidInputDeviceInfo>& KVPair : InputDeviceInfoMap)
1132     Объявляет — FAndroidInputDeviceInfo& CurrentDevice = KVPair.Value;
1133     Если (CurrentDevice.DeviceState == StateToCheck)
1136       Если (AndroidThunkCpp_GetInputDeviceInfo(CurrentDevice.DeviceId, CurrentDevice))
1139         Перебор — for (const TPair<int32, FAndroidInputDeviceInfo>& Pair : InputDeviceInfoMap)
1141           Если (Pair.Value.DeviceState < StateSwitchTo)
1142             Переходит к следующей итерации — continue;
1144           Если (Pair.Value.Descriptor.Equals(CurrentDevice.Descriptor))
1146             Вызывает DeviceToRemove.Push(Pair.Key)
1147             Вызывает UE_LOGF(LogAndroid, Error, "Found input device with same descriptor! DeviceId = %d, DeviceName=%ls, Descriptor=%ls", Pair.Key, *(Pair.Value.Name.ToString()), *(Pair.Value.Descriptor))
1152         Записывает в CurrentDevice.DeviceState значение StateSwitchTo
1154         Если (CurrentDevice.DeviceType == InputDeviceType::GameController)
1156           Объявляет — FInputDeviceId InputDeviceId = InternalDeviceIdMappings.FindDeviceId(CurrentDevice.Descriptor);
1157           Если (InputDeviceId == INPUTDEVICEID_NONE)
1159             Объявляет — FAndroidGamepadDeviceMapping DeviceData(CurrentDevice.VendorId, CurrentDevice.ProductId, CurrentDevice.Name);
1160             Записывает в InputDeviceId значение InternalDeviceIdMappings.GetOrCreateDeviceId(CurrentDevice.Descriptor)
1161             Вызывает GameControllerDataMap.Add(InputDeviceId, DeviceData)
1165         Вызывает UE_LOGF(LogAndroid, Log, "New input device recorded: ControllerId = %d, DeviceId=%d, ControllerType=%d, DeviceName=%ls, Descriptor=%ls, FeedbackMotorCount=%d", FindControllerId(CurrentDevice.DeviceId), CurrentDevice.DeviceId, CurrentDevice.DeviceType, *(CurrentDevice.Name.ToString()), *CurrentDevice.Descriptor, CurrentDevice.FeedbackMotorCount)
1170       Иначе
1173         Вызывает DeviceToRemove.Push(KVPair.Key)
1174         Вызывает UE_LOGF(LogAndroid, Error, "Failed to assign gamepad controller %d: DeviceId=%d", FindControllerId(KVPair.Key), CurrentDevice.DeviceId)
1179   Если (DeviceToRemove.Num() > 0)
1181     Перебор — for (int32 DeviceId : DeviceToRemove)
1183       Вызывает InputDeviceInfoMap.Remove(DeviceId)
1186     Вызывает DumpInputDevices()
1190 Цикл — for(int i = 0; i < FAndroidInputInterface::TouchInputStack.Num(); ++i)
1194   Объявляет — FInputDeviceId TouchInputDeviceId = IPlatformInputDeviceMapper::Get().GetDefaultInputDevice();
1196   Объявляет — FAndroidInputDeviceInfo* TouchDeviceInfo = nullptr;
1197   Объявляет — TouchInput Touch = FAndroidInputInterface::TouchInputStack[i];
1198   Объявляет — TSharedPtr<FGenericWindow> TouchWindow;
1199   Если (Touch.InputDeviceId.IsValid())
1201     Записывает в TouchInputDeviceId значение Touch.InputDeviceId
1202     Если (TWeakPtr<FGenericWindow>* WindowWeak = InputMappedSurfaces.Find(TouchInputDeviceId))
1204       Записывает в TouchWindow значение WindowWeak->Pin()
1206     Иначе
1206       Если (FAndroidApplication* AndroidApp = FAndroidApplication::Get())
1209         Записывает в TouchWindow значение AndroidApp->GetPrimaryWindow()
1212   Иначе
1212     Если (Touch.DeviceId > 0)
1214       Записывает в TouchDeviceInfo значение InputDeviceInfoMap.Find(Touch.DeviceId)
1215       Если (TouchDeviceInfo == nullptr)
1217         Переходит к следующей итерации — continue;
1220       Если (AndroidEnableInputDeviceListener && TouchDeviceInfo->DeviceState == MappingState::ToValidate)
1222         Записывает в TouchDeviceInfo->DeviceState значение MappingState::Valid
1224         Если (TouchDeviceInfo->IsExternal == false)
1227           Объявляет — FInputDeviceId InputDeviceId = InternalDeviceIdMappings.MapDefaultInputDevice(TouchDeviceInfo->Descriptor);
1228           Вызывает check(InputDeviceId != INPUTDEVICEID_NONE)
1230         Иначе
1232           Вызывает MapControllerToPlayer(TouchDeviceInfo->Descriptor, EInputDeviceConnectionState::Connected)
1235         Вызывает UE_LOGF(LogAndroid, Log, "Touch Screen state changed to Valid, DeviceId = %d", Touch.DeviceId)
1237         Вызывает DumpInputDevices()
1240       Записывает в TouchInputDeviceId значение InternalDeviceIdMappings.FindDeviceId(TouchDeviceInfo->Descriptor)
1242       Если (TouchInputDeviceId == INPUTDEVICEID_NONE)
1244         Переходит к следующей итерации — continue;
1251   Объявляет — FName DeviceName = TouchDeviceInfo ? TouchDeviceInfo->Name : InputClassName_DefaultMobileTouch;
1252   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(nullptr, DeviceName, TouchInputDeviceId.GetId(), HardwareDeviceIdentifier_DefaultMobileTouch);
1254   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS IPlatformInputDeviceMapper
1256   Записывает в & DeviceMapper значение IPlatformInputDeviceMapper::Get()
1257   Объявляет — FPlatformUserId PlatformUserId = DeviceMapper.GetUserForInputDevice(TouchInputDeviceId);
1260   Объявляет — FAndroidApplication* AndroidApp = FAndroidApplication::Get();
1261   Объявляет — TSharedPtr<FGenericWindow> PreviousTouchedWindow;
1262   Если (AndroidApp)
1264     Записывает в PreviousTouchedWindow значение AndroidApp->GetWindowUnderCursor()
1265     Вызывает AndroidApp->SetCurrentlyTouchedWindow(TouchWindow)
1268   Выбор ветви — switch ( Touch.Type )
1270     Ветка TouchBegan
1271       Вызывает MessageHandler->OnTouchStarted(TouchWindow, Touch.Position, 1.0f, Touch.Handle, PlatformUserId, TouchInputDeviceId)
1272       Выходит из ближайшего цикла или switch — break;
1273     Ветка TouchEnded
1274       Вызывает MessageHandler->OnTouchEnded(Touch.Position, Touch.Handle, PlatformUserId, TouchInputDeviceId)
1275       Выходит из ближайшего цикла или switch — break;
1276     Ветка TouchMoved
1277       Вызывает MessageHandler->OnTouchMoved(Touch.Position, 1.0f, Touch.Handle, PlatformUserId, TouchInputDeviceId)
1278       Выходит из ближайшего цикла или switch — break;
1281   Если (AndroidApp)
1283     Вызывает AndroidApp->SetCurrentlyTouchedWindow(MoveTemp(PreviousTouchedWindow))
1288 Если (bAllowControllers)
1290   Перебор — for (TPair<int32, FAndroidInputDeviceInfo>& KVPair : InputDeviceInfoMap)
1292     Объявляет — const FAndroidInputDeviceInfo& DeviceInfo = KVPair.Value;
1294     Если ((DeviceInfo.DeviceState != MappingState::Valid) || (DeviceInfo.DeviceType != InputDeviceType::GameController))
1296       Переходит к следующей итерации — continue;
1299     Объявляет — const FInputDeviceId InputDeviceId = InternalDeviceIdMappings.FindDeviceId(DeviceInfo.Descriptor);
1300     Вызывает check(InputDeviceId != INPUTDEVICEID_NONE)
1305     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(nullptr, DeviceInfo.Name, InputDeviceId.GetId(), HardwareDeviceIdentifier_DefaultGamepad);
1307     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FAndroidGamepadDeviceMapping* DeviceData = GameControllerDataMap.Find(InputDeviceId);
1310     Если (DeviceData == nullptr || !DeviceData->DeviceConfig.IsValid())
1316       Переходит к следующей итерации — continue;
1318     Объявляет — FAndroidControllerData& OldControllerState = DeviceData->OldControllerData;
1319     Объявляет — FAndroidControllerData& NewControllerState = DeviceData->NewControllerData;
1321     Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1322     Объявляет — FPlatformUserId UserId = DeviceMapper.GetUserForInputDevice(InputDeviceId);
1325     Объявляет — const float RepeatDeadzone = 0.24f;
1327     Если (NewControllerState.LXAnalog != OldControllerState.LXAnalog || FMath::Abs(NewControllerState.LXAnalog) >= RepeatDeadzone)
1329       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::LeftAnalogX, UserId, InputDeviceId, NewControllerState.LXAnalog)
1330       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 1] значение NewControllerState.LXAnalog >= RepeatDeadzone
1331       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 0] значение NewControllerState.LXAnalog <= -RepeatDeadzone
1333     Если (NewControllerState.LYAnalog != OldControllerState.LYAnalog || FMath::Abs(NewControllerState.LYAnalog) >= RepeatDeadzone)
1336       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::LeftAnalogY, UserId, InputDeviceId, NewControllerState.LYAnalog)
1337       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 2] значение NewControllerState.LYAnalog >= RepeatDeadzone
1338       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 3] значение NewControllerState.LYAnalog <= -RepeatDeadzone
1340     Если (NewControllerState.RXAnalog != OldControllerState.RXAnalog || FMath::Abs(NewControllerState.RXAnalog) >= RepeatDeadzone)
1343       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::RightAnalogX, UserId, InputDeviceId, NewControllerState.RXAnalog)
1344       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 5] значение NewControllerState.RXAnalog >= RepeatDeadzone
1345       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 4] значение NewControllerState.RXAnalog <= -RepeatDeadzone
1347     Если (NewControllerState.RYAnalog != OldControllerState.RYAnalog || FMath::Abs(NewControllerState.RYAnalog) >= RepeatDeadzone)
1350       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::RightAnalogY, UserId, InputDeviceId, NewControllerState.RYAnalog)
1351       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 6] значение NewControllerState.RYAnalog >= RepeatDeadzone
1352       Записывает в NewControllerState.ButtonStates[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 7] значение NewControllerState.RYAnalog <= -RepeatDeadzone
1355     Объявляет — DeviceConfig_SPtr DeviceConfigPtr = DeviceData->DeviceConfig.Pin();
1356     Вызывает check(DeviceConfigPtr.IsValid())
1357     Объявляет — const bool UseTriggerThresholdForClick = DeviceConfigPtr->TriggersUseThresholdForClick;
1358     Если (NewControllerState.LTAnalog != OldControllerState.LTAnalog)
1361       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::LeftTriggerAnalog, UserId, InputDeviceId, NewControllerState.LTAnalog)
1363       Если (UseTriggerThresholdForClick)
1367         Записывает в NewControllerState.ButtonStates[10] значение NewControllerState.LTAnalog >= ANDROID_GAMEPAD_TRIGGER_THRESHOLD
1370     Если (NewControllerState.RTAnalog != OldControllerState.RTAnalog)
1373       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::RightTriggerAnalog, UserId, InputDeviceId, NewControllerState.RTAnalog)
1375       Если (UseTriggerThresholdForClick)
1379         Записывает в NewControllerState.ButtonStates[11] значение NewControllerState.RTAnalog >= ANDROID_GAMEPAD_TRIGGER_THRESHOLD
1383     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1386     Цикл — for (int32 ButtonIndex = 0; ButtonIndex < MAX_NUM_CONTROLLER_BUTTONS; ButtonIndex++)
1388       Если (NewControllerState.ButtonStates[ButtonIndex] != OldControllerState.ButtonStates[ButtonIndex])
1390         Если (NewControllerState.ButtonStates[ButtonIndex])
1393           Вызывает MessageHandler->OnControllerButtonPressed(ButtonMapping[ButtonIndex], UserId, InputDeviceId, false)
1395         Иначе
1398           Вызывает MessageHandler->OnControllerButtonReleased(ButtonMapping[ButtonIndex], UserId, InputDeviceId, false)
1401         Если (NewControllerState.ButtonStates[ButtonIndex])
1404           Записывает в NewControllerState.NextRepeatTime[ButtonIndex] значение CurrentTime + InitialButtonRepeatDelay
1407       Иначе
1407         Если (NewControllerState.ButtonStates[ButtonIndex] && NewControllerState.NextRepeatTime[ButtonIndex] <= CurrentTime)
1410           Вызывает MessageHandler->OnControllerButtonPressed(ButtonMapping[ButtonIndex], UserId, InputDeviceId, true)
1413           Записывает в NewControllerState.NextRepeatTime[ButtonIndex] значение CurrentTime + ButtonRepeatDelay
1418     Если (GAndroidUseControllerFeedback != 0)
1420       Если (DeviceInfo.FeedbackMotorCount > 0)
1422         Вызывает UpdateControllerVibeMotors(DeviceInfo.DeviceId, DeviceConfigPtr->ControllerClass, DeviceData->ControllerVibeState)
1427     Записывает в OldControllerState значение NewControllerState
1431 Цикл — for (int i = 0; i < FAndroidInputInterface::MotionDataStack.Num(); ++i)
1433   Объявляет — MotionData motion_data = FAndroidInputInterface::MotionDataStack[i];
1435   Вызывает MessageHandler->OnMotionDetected( motion_data.Tilt, motion_data.RotationRate, motion_data.Gravity, motion_data.Acceleration, 0)
1441 Цикл — for (int i = 0; i < FAndroidInputInterface::MouseDataStack.Num(); ++i)
1443   Объявляет — MouseData mouse_data = FAndroidInputInterface::MouseDataStack[i];
1445   Выбор ветви — switch (mouse_data.EventType)
1447     Ветка MouseEventType::MouseMove
1448       Если (Cursor.IsValid())
1450         Вызывает Cursor->SetPosition(mouse_data.AbsoluteX, mouse_data.AbsoluteY)
1451         Вызывает MessageHandler->OnMouseMove()
1453       Вызывает MessageHandler->OnRawMouseMove(mouse_data.DeltaX, mouse_data.DeltaY)
1454       Выходит из ближайшего цикла или switch — break;
1456     Ветка MouseEventType::MouseWheel
1457       Вызывает MessageHandler->OnMouseWheel(mouse_data.WheelDelta)
1458       Выходит из ближайшего цикла или switch — break;
1460     Ветка MouseEventType::MouseButtonDown
1461       Вызывает MessageHandler->OnMouseDown(nullptr, mouse_data.Button)
1462       Выходит из ближайшего цикла или switch — break;
1464     Ветка MouseEventType::MouseButtonUp
1465       Вызывает MessageHandler->OnMouseUp(mouse_data.Button)
1466       Выходит из ближайшего цикла или switch — break;
1470 Цикл — for (int32 MessageIndex = 0; MessageIndex < FMath::Min(DeferredMessageQueueLastEntryIndex, MAX_DEFERRED_MESSAGE_QUEUE_SIZE); ++MessageIndex)
1472   Объявляет — const FDeferredAndroidMessage& DeferredMessage = DeferredMessages[MessageIndex];
1473   Объявляет — const TCHAR Char = DeferredMessage.KeyEventData.modifier & AMETA_SHIFT_ON ? CharMapShift[DeferredMessage.KeyEventData.keyId] : CharMap[DeferredMessage.KeyEventData.keyId];
1475   Выбор ветви — switch (DeferredMessage.messageType)
1478     Ветка MessageType_KeyDown
1480       Вызывает MessageHandler->OnKeyDown(DeferredMessage.KeyEventData.keyId, Char, DeferredMessage.KeyEventData.isRepeat)
1481       Вызывает MessageHandler->OnKeyChar(Char, DeferredMessage.KeyEventData.isRepeat)
1482       Выходит из ближайшего цикла или switch — break;
1484     Ветка MessageType_KeyUp
1486       Вызывает MessageHandler->OnKeyUp(DeferredMessage.KeyEventData.keyId, Char, false)
1487       Выходит из ближайшего цикла или switch — break;
1491 Если (DeferredMessageQueueDroppedCount)
1494   Записывает в DeferredMessageQueueDroppedCount значение 0
1497 Записывает в DeferredMessageQueueLastEntryIndex значение 0
1499 Вызывает FAndroidInputInterface::TouchInputStack.Empty(0)
1501 Вызывает FAndroidInputInterface::MotionDataStack.Empty()
1503 Вызывает FAndroidInputInterface::MouseDataStack.Empty()
1505 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
1507   Вызывает (*DeviceIt)->SendControllerEvents()
```

<a id="sym-1170022"></a>

## FAndroidInputInterface::QueueTouchInput

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1511 · function

```
void FAndroidInputInterface::QueueTouchInput(const TArray<TouchInput> & InTouchEvents)
```

AST · строки 1511–1516

```
1513 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1515 Вызывает FAndroidInputInterface::TouchInputStack.Append(InTouchEvents)
```

<a id="sym-1170023"></a>

## FAndroidInputInterface::RegisterSurfaceForTouch

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1518 · function

```
FInputDeviceId FAndroidInputInterface::RegisterSurfaceForTouch(const TSharedRef<FAndroidWindow> & Window)
```

AST · строки 1518–1541

```
1520 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1523 Объявляет — FInputDeviceId DeviceId;
1524 Если (FreeSurfaceInputDeviceIds.Num() > 0)
1526   Записывает в DeviceId значение FreeSurfaceInputDeviceIds.Pop(EAllowShrinking::No)
1528 Иначе
1530   Записывает в DeviceId значение IPlatformInputDeviceMapper::Get().AllocateNewInputDeviceId()
1532 Вызывает InputMappedSurfaces.Emplace(DeviceId, TWeakPtr<FGenericWindow>(Window))
1534 Объявляет — FInputDeviceDescriptor RegistryDescriptor;
1535 Записывает в RegistryDescriptor.HardwareDeviceHandle значение DeviceId
1536 Записывает в RegistryDescriptor.InputDeviceName значение InputClassName_DefaultMobileTouch
1537 Записывает в RegistryDescriptor.HardwareDeviceIdentifier значение FName(*HardwareDeviceIdentifier_DefaultMobileTouch)
1538 Вызывает FInputDeviceRegistry::RegisterDevice(RegistryDescriptor)
1540 Возвращает DeviceId
```

<a id="sym-1170024"></a>

## FAndroidInputInterface::UnregisterSurface

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1543 · function

```
void FAndroidInputInterface::UnregisterSurface(FInputDeviceId DeviceId)
```

AST · строки 1543–1550

```
1545 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1547 Вызывает InputMappedSurfaces.Remove(DeviceId)
1548 Вызывает FInputDeviceRegistry::RemoveDevice(DeviceId)
1549 Вызывает FreeSurfaceInputDeviceIds.Add(DeviceId)
```

<a id="sym-1170025"></a>

## FAndroidInputInterface::FindControllerId

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1552 · function

```
int32 FAndroidInputInterface::FindControllerId(int32 DeviceId)
```

AST · строки 1552–1564

```
1554 Если (!bAllowControllers)
1556   Возвращает INDEX_NONE
1560 Если (DeviceId < 1)
1561   Возвращает INDEX_NONE
1563 Возвращает GameControllerIdMapping.Find(DeviceId)
```

<a id="sym-1170026"></a>

## FAndroidInputInterface::GetControllerClass

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1566 · function

```
ControllerClassType FAndroidInputInterface::GetControllerClass(int32 ControllerId) const
```

AST · строки 1566–1580

```
1568 Объявляет — ControllerClassType Result = ControllerClassType::Generic;
1570 Объявляет — FAndroidGamepadDeviceMapping* OutDeviceData;
1571 Если (GetInputDeviceByControllerId(ControllerId, nullptr, &OutDeviceData))
1573   Если (OutDeviceData->DeviceConfig.IsValid())
1575     Возвращает OutDeviceData->DeviceConfig.Pin()->ControllerClass
1579 Возвращает Result
```

<a id="sym-1170027"></a>

## FAndroidInputInterface::GetInputDeviceByDeviceId

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1583 · function

```
bool FAndroidInputInterface::GetInputDeviceByDeviceId(int32 DeviceId,FAndroidInputDeviceInfo ** OutDeviceInfo,FAndroidGamepadDeviceMapping ** OutDeviceData)
```

AST · строки 1583–1611

```
1585 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = InputDeviceInfoMap.Find(DeviceId);
1586 Если (DeviceInfo == nullptr)
1588   Возвращает false
1591 Если (OutDeviceInfo != nullptr)
1593   Записывает в *OutDeviceInfo значение DeviceInfo
1596 Если ((OutDeviceData != nullptr) && (DeviceInfo->DeviceType == InputDeviceType::GameController))
1598   Объявляет — FInputDeviceId InputDeviceId = InternalDeviceIdMappings.FindDeviceId(DeviceInfo->Descriptor);
1599   Если (InputDeviceId == INPUTDEVICEID_NONE)
1601     Возвращает false
1603   Записывает в *OutDeviceData значение GameControllerDataMap.Find(InputDeviceId)
1604   Если (*OutDeviceData == nullptr)
1606     Возвращает false
1610 Возвращает true
```

<a id="sym-1170028"></a>

## FAndroidInputInterface::GetInputDeviceByControllerId

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1614 · function

```
bool FAndroidInputInterface::GetInputDeviceByControllerId(int32 ControllerId,FAndroidInputDeviceInfo ** OutDeviceInfo,FAndroidGamepadDeviceMapping ** OutDeviceData)
```

AST · строки 1614–1621

```
1616 Если (GameControllerIdMapping.IsValidIndex(ControllerId))
1618   Возвращает GetInputDeviceByDeviceId(GameControllerIdMapping[ControllerId], OutDeviceInfo, OutDeviceData)
1620 Возвращает false
```

<a id="sym-1170029"></a>

## FAndroidInputInterface::AddPendingInputDevice

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1623 · function

```
void FAndroidInputInterface::AddPendingInputDevice(int32 DeviceId,InputDeviceType DeviceType)
```

AST · строки 1623–1662

```
1625 Если (InputDeviceInfoMap.Contains(DeviceId))
1627   Завершает вызов без значения
1630 Объявляет — bool IsGameController = DeviceType == InputDeviceType::GameController;
1632 Объявляет — FAndroidInputDeviceInfo& AddedDeviceInfo = InputDeviceInfoMap.Add(DeviceId);
1633 Записывает в AddedDeviceInfo.DeviceState значение (AndroidEnableInputDeviceListener && IsGameController) ? MappingState::ToActivate : MappingState::ToValidate
1634 Записывает в AddedDeviceInfo.DeviceType значение DeviceType
1635 Записывает в AddedDeviceInfo.DeviceId значение DeviceId
1637 Если (IsGameController)
1639   Объявляет — int32 UnassignedId = -1;
1640   Цикл — for (int32 ControllerId = 0; ControllerId < GameControllerIdMapping.Num(); ++ControllerId)
1642     Объявляет — int32 MappedDeviceId = GameControllerIdMapping[ControllerId];
1643     Если (MappedDeviceId == DeviceId)
1645       Завершает вызов без значения
1647     Если ((UnassignedId == -1) && (!InputDeviceInfoMap.Contains(MappedDeviceId)))
1649       Записывает в UnassignedId значение ControllerId
1653   Если (UnassignedId == -1)
1655     Вызывает GameControllerIdMapping.Push(DeviceId)
1657   Иначе
1659     Записывает в GameControllerIdMapping[UnassignedId] значение DeviceId
```

<a id="sym-1170030"></a>

## FAndroidInputInterface::RemoveInputDevice

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1664 · function

```
void FAndroidInputInterface::RemoveInputDevice(int32 DeviceId)
```

AST · строки 1664–1697

```
1666 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = InputDeviceInfoMap.Find(DeviceId);
1667 Если (DeviceInfo == nullptr)
1669   Вызывает UE_LOGF(LogAndroid, Error, "Nonexistent input device removed, DeviceId = %d", DeviceId)
1670   Завершает вызов без значения
1673 Если (DeviceInfo->DeviceState == MappingState::Valid)
1675   Вызывает ExecuteOnGameThread(TEXT("Broadcast the EInputDeviceConnectionState::Disconnected status"), [Descriptor = DeviceInfo->Descriptor]() { MapControllerToPlayer(Descriptor, EInputDeviceConnectionState::Disconnected); })
1682 Если (DeviceInfo->DeviceType == InputDeviceType::GameController)
1684   Объявляет — FInputDeviceId InputDeviceId = InternalDeviceIdMappings.FindDeviceId(DeviceInfo->Descriptor);
1685   Если (InputDeviceId != INPUTDEVICEID_NONE)
1688     Объявляет — FAndroidGamepadDeviceMapping* GameControllerData = GameControllerDataMap.Find(InputDeviceId);
1689     Если (GameControllerData != nullptr)
1691       Вызывает GameControllerData->ResetRuntimeData()
1696 Вызывает InputDeviceInfoMap.Remove(DeviceId)
```

<a id="sym-1170031"></a>

## FAndroidInputInterface::RemoveInputDevice::__anon103645b10102

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1677 · function

```
FAndroidInputInterface::RemoveInputDevice::__anon103645b10102()
```

Лямбда AST · строки 1677–1679

```
1676 Захват лямбды — [Descriptor = DeviceInfo->Descriptor]
1678 Вызывает MapControllerToPlayer(Descriptor, EInputDeviceConnectionState::Disconnected)
```

<a id="sym-1170032"></a>

## FAndroidInputInterface::DumpInputDevices

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1699 · function

```
void FAndroidInputInterface::DumpInputDevices()
```

AST · строки 1699–1736

```
1701 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
1702   Вызывает UE_LOGF(LogAndroid, Log, "===== Dump Input Devices =====")
1704   Перебор — for (TPair<int32, FAndroidInputDeviceInfo> KVP : InputDeviceInfoMap)
1706     Объявляет — const FAndroidInputDeviceInfo& Info = KVP.Value;
1707     Объявляет — FInputDeviceId InputDeviceId = InternalDeviceIdMappings.FindDeviceId(Info.Descriptor);
1708     Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
1709     Объявляет — FPlatformUserId UserId = DeviceMapper.GetUserForInputDevice(InputDeviceId);
1710     Вызывает UE_LOGF(LogAndroid, Log, "DeviceInfo, DeviceId = %03d, Type = %d, State = %d, IsExternal = %d, InputDeviceId = %02d, UserId = %02d, Name = %ls", Info.DeviceId, Info.DeviceType, Info.DeviceState, Info.IsExternal, InputDeviceId.GetId(), UserId.GetInternalId(), *(Info.Name.ToString()))
1714   Вызывает UE_LOGF(LogAndroid, Log, "---")
1716   Перебор — for (TPair<FInputDeviceId, FAndroidGamepadDeviceMapping> KVP : GameControllerDataMap)
1718     Объявляет — FInputDeviceId InputDeviceId = KVP.Key;
1719     Объявляет — const FAndroidGamepadDeviceMapping& Data = KVP.Value;
1720     Если (Data.DeviceConfig.IsValid())
1722       Вызывает UE_LOGF(LogAndroid, Log, "DeviceData, InputDeviceId = %02d, ControllerClass = %d", InputDeviceId.GetId(), Data.DeviceConfig.Pin()->ControllerClass)
1727   Вызывает UE_LOGF(LogAndroid, Log, "---")
1729   Перебор — for (int32 DeviceId : GameControllerIdMapping)
1731     Вызывает UE_LOGF(LogAndroid, Log, "ControllerId, DeviceId = %03d", DeviceId)
1734   Вызывает UE_LOGF(LogAndroid, Log, "==============================")
```

<a id="sym-1170033"></a>

## FAndroidInputInterface::HandleInputDeviceStateEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1738 · function

```
void FAndroidInputInterface::HandleInputDeviceStateEvent(int32 DeviceId,InputDeviceStateEvent StateEvent,InputDeviceType DeviceType)
```

AST · строки 1738–1759

```
1740 Если (!AndroidEnableInputDeviceListener)
1742   Завершает вызов без значения
1745 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1747 Выбор ветви — switch (StateEvent)
1749   Ветка InputDeviceStateEvent::Added
1751   Ветка InputDeviceStateEvent::Changed
1752     Вызывает AddPendingInputDevice(DeviceId, DeviceType)
1753     Выходит из ближайшего цикла или switch — break;
1754   Ветка InputDeviceStateEvent::Removed
1755     Вызывает RemoveInputDevice(DeviceId)
1756     Вызывает DumpInputDevices()
1757     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170034"></a>

## FAndroidInputInterface::JoystickAxisEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1761 · function

```
void FAndroidInputInterface::JoystickAxisEvent(int32 DeviceId,int32 AxisId,float AxisValue)
```

AST · строки 1761–1907

```
1763 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1765 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
1766 Объявляет — FAndroidGamepadDeviceMapping* DeviceData = nullptr;
1767 Если (!GetInputDeviceByDeviceId(DeviceId, &DeviceInfo, &DeviceData))
1769   Вызывает AddPendingInputDevice(DeviceId, InputDeviceType::GameController)
1770   Завершает вызов без значения
1773 Если (AndroidEnableInputDeviceListener && DeviceInfo->DeviceState == MappingState::ToValidate)
1775   Вызывает MapControllerToPlayer(DeviceInfo->Descriptor, EInputDeviceConnectionState::Connected)
1776   Записывает в DeviceInfo->DeviceState значение MappingState::Valid
1777   Вызывает UE_LOGF(LogAndroid, Log, "Gamepad state changed to Valid, DeviceId = %d", DeviceId)
1780 Если (DeviceData == nullptr || !DeviceData->DeviceConfig.IsValid())
1782   Завершает вызов без значения
1785 Объявляет — auto RemapTriggerFunction = [](const float Minimum, const float Value) { if(Minimum != 0.0f) { const float AdjustMin = Minimum; const float AdjustMax = 1.0f - AdjustMin; return FMath::Clamp(Value - AdjustMin, 0.0f, AdjustMax) / AdjustMax; } return Value; };
1796 Объявляет — DeviceConfig_SPtr DeviceConfigPtr = DeviceData->DeviceConfig.Pin();
1797 Вызывает check(DeviceConfigPtr.IsValid())
1800 Выбор ветви — switch (AxisId)
1802   Ветка AMOTION_EVENT_AXIS_X
1802     Записывает в DeviceData->NewControllerData.LXAnalog значение AxisValue
1802     Завершает вызов без значения
1803   Ветка AMOTION_EVENT_AXIS_Y
1803     Записывает в DeviceData->NewControllerData.LYAnalog значение -AxisValue
1803     Завершает вызов без значения
1804   Ветка AMOTION_EVENT_AXIS_LTRIGGER
1806     Если (!(DeviceConfigPtr->MapZRZToTriggers || DeviceConfigPtr->MapRXRYToTriggers))
1808       Записывает в DeviceData->NewControllerData.LTAnalog значение RemapTriggerFunction(DeviceConfigPtr->LTAnalogRangeMinimum, AxisValue)
1809       Завершает вызов без значения
1812   Ветка AMOTION_EVENT_AXIS_RTRIGGER
1814     Если (!(DeviceConfigPtr->MapZRZToTriggers || DeviceConfigPtr->MapRXRYToTriggers))
1816       Записывает в DeviceData->NewControllerData.RTAnalog значение RemapTriggerFunction(DeviceConfigPtr->RTAnalogRangeMinimum, AxisValue)
1817       Завершает вызов без значения
1823 Если (DeviceConfigPtr->RightStickZRZ)
1825   Выбор ветви — switch (AxisId)
1827     Ветка AMOTION_EVENT_AXIS_Z
1827       Записывает в DeviceData->NewControllerData.RXAnalog значение AxisValue
1827       Завершает вызов без значения
1828     Ветка AMOTION_EVENT_AXIS_RZ
1828       Записывает в DeviceData->NewControllerData.RYAnalog значение -AxisValue
1828       Завершает вызов без значения
1833 Если (DeviceConfigPtr->RightStickRXRY)
1835   Выбор ветви — switch (AxisId)
1837     Ветка AMOTION_EVENT_AXIS_RX
1837       Записывает в DeviceData->NewControllerData.RXAnalog значение AxisValue
1837       Завершает вызов без значения
1838     Ветка AMOTION_EVENT_AXIS_RY
1838       Записывает в DeviceData->NewControllerData.RYAnalog значение -AxisValue
1838       Завершает вызов без значения
1843 Если (DeviceConfigPtr->MapZRZToTriggers)
1845   Выбор ветви — switch (AxisId)
1847     Ветка AMOTION_EVENT_AXIS_Z
1847       Записывает в DeviceData->NewControllerData.LTAnalog значение RemapTriggerFunction(DeviceConfigPtr->LTAnalogRangeMinimum, AxisValue)
1847       Завершает вызов без значения
1848     Ветка AMOTION_EVENT_AXIS_RZ
1848       Записывает в DeviceData->NewControllerData.RTAnalog значение RemapTriggerFunction(DeviceConfigPtr->RTAnalogRangeMinimum, AxisValue)
1848       Завершает вызов без значения
1852 Если (DeviceConfigPtr->MapRXRYToTriggers)
1854   Выбор ветви — switch (AxisId)
1856     Ветка AMOTION_EVENT_AXIS_RX
1856       Записывает в DeviceData->NewControllerData.LTAnalog значение RemapTriggerFunction(DeviceConfigPtr->LTAnalogRangeMinimum, AxisValue)
1856       Завершает вызов без значения
1857     Ветка AMOTION_EVENT_AXIS_RY
1857       Записывает в DeviceData->NewControllerData.RTAnalog значение RemapTriggerFunction(DeviceConfigPtr->RTAnalogRangeMinimum, AxisValue)
1857       Завершает вызов без значения
1862 Если (DeviceConfigPtr->SupportsHat)
1865   Объявляет — const float DeadZone = 0.2f;
1867   Выбор ветви — switch (AxisId)
1869     Ветка AMOTION_EVENT_AXIS_HAT_X
1871       Если (AxisValue > DeadZone)
1873         Записывает в DeviceData->NewControllerData.ButtonStates[14] значение false
1874         Записывает в DeviceData->NewControllerData.ButtonStates[15] значение true
1876       Иначе
1876         Если (AxisValue < -DeadZone)
1878           Записывает в DeviceData->NewControllerData.ButtonStates[14] значение true
1879           Записывает в DeviceData->NewControllerData.ButtonStates[15] значение false
1881         Иначе
1883           Записывает в DeviceData->NewControllerData.ButtonStates[14] значение false
1884           Записывает в DeviceData->NewControllerData.ButtonStates[15] значение false
1886       Завершает вызов без значения
1887     Ветка AMOTION_EVENT_AXIS_HAT_Y
1889       Если (AxisValue > DeadZone)
1891         Записывает в DeviceData->NewControllerData.ButtonStates[12] значение false
1892         Записывает в DeviceData->NewControllerData.ButtonStates[13] значение true
1894       Иначе
1894         Если (AxisValue < -DeadZone)
1896           Записывает в DeviceData->NewControllerData.ButtonStates[12] значение true
1897           Записывает в DeviceData->NewControllerData.ButtonStates[13] значение false
1899         Иначе
1901           Записывает в DeviceData->NewControllerData.ButtonStates[12] значение false
1902           Записывает в DeviceData->NewControllerData.ButtonStates[13] значение false
1904       Завершает вызов без значения
```

<a id="sym-1170035"></a>

## FAndroidInputInterface::JoystickAxisEvent::__anon103645b10202

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1786 · function

```
FAndroidInputInterface::JoystickAxisEvent::__anon103645b10202(const float Minimum, const float Value)
```

Лямбда AST · строки 1786–1794

```
1785 Захват лямбды — []
1787 Если (Minimum != 0.0f)
1789   Объявляет — const float AdjustMin = Minimum;
1790   Объявляет — const float AdjustMax = 1.0f - AdjustMin;
1791   Возвращает FMath::Clamp(Value - AdjustMin, 0.0f, AdjustMax) / AdjustMax
1793 Возвращает Value
```

<a id="sym-1170036"></a>

## FAndroidInputInterface::JoystickButtonEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1909 · function

```
void FAndroidInputInterface::JoystickButtonEvent(int32 deviceId,int32 buttonId,bool buttonDown)
```

AST · строки 1909–1957

```
1911 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1913 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
1914 Объявляет — FAndroidGamepadDeviceMapping* DeviceData = nullptr;
1915 Если (!GetInputDeviceByDeviceId(deviceId, &DeviceInfo, &DeviceData))
1917   Вызывает AddPendingInputDevice(deviceId, InputDeviceType::GameController)
1918   Завершает вызов без значения
1921 Если (AndroidEnableInputDeviceListener && DeviceInfo->DeviceState == MappingState::ToValidate)
1923   Вызывает MapControllerToPlayer(DeviceInfo->Descriptor, EInputDeviceConnectionState::Connected)
1924   Записывает в DeviceInfo->DeviceState значение MappingState::Valid
1925   Вызывает UE_LOGF(LogAndroid, Log, "Gamepad state changed to Valid, DeviceId = %d", deviceId)
1926   Вызывает DumpInputDevices()
1929 Если (DeviceData == nullptr || !DeviceData->DeviceConfig.IsValid())
1931   Завершает вызов без значения
1935 Объявляет — DeviceConfig_SPtr DeviceConfigPtr = DeviceData->DeviceConfig.Pin();
1936 Вызывает check(DeviceConfigPtr.IsValid())
1937 Объявляет — KeyCodeToKeyNameMap_SPtr ButtonMappingPtr = DeviceConfigPtr->ButtonMapping.Pin();
1938 Вызывает check(ButtonMappingPtr.IsValid())
1939 Объявляет — TArray<int32>* KeyNameIndices = ButtonMappingPtr->Find(buttonId);
1940 Если (KeyNameIndices != nullptr)
1942   Перебор — for (int32 KeyNameIndex : *KeyNameIndices)
1944     Если ((KeyNameIndex == 16 || KeyNameIndex == 17) && bBlockAndroidKeysOnControllers)
1946       Переходит к следующей итерации — continue;
1949     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("JoystickButtonEvent[%d]: %d"), (int)KeyNameIndex, buttonId)
1950     Записывает в DeviceData->NewControllerData.ButtonStates[KeyNameIndex] значение buttonDown
1953 Иначе
1955   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Found KeyCode without mapping: %d"), buttonId)
```

<a id="sym-1170037"></a>

## FAndroidInputInterface::GetAlternateKeyEventForMouse

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1960 · function

```
int32 FAndroidInputInterface::GetAlternateKeyEventForMouse(int32 deviceId,int32 buttonId)
```

AST · строки 1960–1984

```
1962 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1964 Если (buttonId == 0)
1966   Объявляет — FAndroidInputDeviceInfo* Info = nullptr;
1967   Объявляет — FAndroidGamepadDeviceMapping* data = nullptr;
1968   Если (GetInputDeviceByDeviceId(deviceId, &Info, &data))
1970     Вызывает ensure(Info)
1971     Если (Info->DeviceState == MappingState::Valid && data != nullptr && data->DeviceConfig.IsValid())
1974       Объявляет — DeviceConfig_SPtr DeviceConfigPtr = data->DeviceConfig.Pin();
1975       Вызывает check(DeviceConfigPtr.IsValid())
1976       Если (DeviceConfigPtr->ControllerClass == ControllerClassType::PlaystationWireless)
1978         Возвращает 3002
1983 Возвращает 0
```

<a id="sym-1170038"></a>

## FAndroidInputInterface::MouseMoveEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1986 · function

```
void FAndroidInputInterface::MouseMoveEvent(int32 deviceId,float absoluteX,float absoluteY,float deltaX,float deltaY)
```

AST · строки 1986–1993

```
1989 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
1991 Вызывает FAndroidInputInterface::MouseDataStack.Push( MouseData{ MouseEventType::MouseMove, EMouseButtons::Invalid, (int32)absoluteX, (int32)absoluteY, (int32)deltaX, (int32)deltaY, 0.0f })
```

<a id="sym-1170039"></a>

## FAndroidInputInterface::MouseWheelEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 1995 · function

```
void FAndroidInputInterface::MouseWheelEvent(int32 deviceId,float wheelDelta)
```

AST · строки 1995–2002

```
1998 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
2000 Вызывает FAndroidInputInterface::MouseDataStack.Push( MouseData{ MouseEventType::MouseWheel, EMouseButtons::Invalid, 0, 0, 0, 0, wheelDelta })
```

<a id="sym-1170040"></a>

## FAndroidInputInterface::MouseButtonEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 2004 · function

```
void FAndroidInputInterface::MouseButtonEvent(int32 deviceId,int32 buttonId,bool buttonDown)
```

AST · строки 2004–2013

```
2007 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
2009 Объявляет — MouseEventType EventType = buttonDown ? MouseEventType::MouseButtonDown : MouseEventType::MouseButtonUp;
2010 Объявляет — EMouseButtons::Type UnrealButton = (buttonId == 0) ? EMouseButtons::Left : (buttonId == 1) ? EMouseButtons::Right : EMouseButtons::Middle;
2011 Вызывает FAndroidInputInterface::MouseDataStack.Push( MouseData{ EventType, UnrealButton, 0, 0, 0, 0, 0.0f })
```

<a id="sym-1170041"></a>

## FAndroidInputInterface::DeferMessage

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 2015 · function

```
void FAndroidInputInterface::DeferMessage(const FDeferredAndroidMessage & DeferredMessage)
```

AST · строки 2015–2028

```
2017 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
2019 Объявляет — int32 Index = DeferredMessageQueueLastEntryIndex++;
2021 Если (Index >= MAX_DEFERRED_MESSAGE_QUEUE_SIZE)
2024   Операция — DeferredMessageQueueDroppedCount++
2025   Завершает вызов без значения
2027 Записывает в DeferredMessages[Index] значение DeferredMessage
```

<a id="sym-1170042"></a>

## FAndroidInputInterface::QueueMotionData

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 2030 · function

```
void FAndroidInputInterface::QueueMotionData(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration)
```

AST · строки 2030–2108

```
2032 Объявляет — FScopeLock Lock(&TouchInputCriticalSection);
2033 Объявляет — EDeviceScreenOrientation ScreenOrientation = FPlatformMisc::GetDeviceOrientation();
2034 Объявляет — FVector TempRotationRate = RotationRate;
2036 Если (AndroidUnifyMotionSpace != 0)
2038   Объявляет — FVector TempTilt = Tilt;
2039   Объявляет — FVector TempGravity = Gravity;
2040   Объявляет — FVector TempAcceleration = Acceleration;
2042   Объявляет — auto ReorientLandscapeLeft = [](FVector InValue) { return AndroidUnifyMotionSpace == 1 ? FVector(-InValue.Z, -InValue.Y, InValue.X) : FVector(-InValue.Y, -InValue.Z, InValue.X); };
2047   Объявляет — auto ReorientLandscapeRight = [](FVector InValue) { return AndroidUnifyMotionSpace == 1 ? FVector(-InValue.Z, InValue.Y, -InValue.X) : FVector(InValue.Y, -InValue.Z, -InValue.X); };
2052   Объявляет — auto ReorientPortrait = [](FVector InValue) { return AndroidUnifyMotionSpace == 1 ? FVector(-InValue.Z, InValue.X, InValue.Y) : FVector(InValue.X, -InValue.Z, InValue.Y); };
2057   Объявляет — const float ToG = 1.f / 9.8f;
2059   Выбор ветви — switch (ScreenOrientation)
2062     Ветка EDeviceScreenOrientation::LandscapeLeft
2063       Записывает в TempTilt значение -ReorientLandscapeLeft(TempTilt)
2064       Записывает в TempRotationRate значение -ReorientLandscapeLeft(TempRotationRate)
2065       Записывает в TempGravity значение ReorientLandscapeLeft(TempGravity) * ToG
2066       Записывает в TempAcceleration значение ReorientLandscapeLeft(TempAcceleration) * ToG
2067       Выходит из ближайшего цикла или switch — break;
2069     Ветка EDeviceScreenOrientation::LandscapeRight
2070       Записывает в TempTilt значение -ReorientLandscapeRight(TempTilt)
2071       Записывает в TempRotationRate значение -ReorientLandscapeRight(TempRotationRate)
2072       Записывает в TempGravity значение ReorientLandscapeRight(TempGravity) * ToG
2073       Записывает в TempAcceleration значение ReorientLandscapeRight(TempAcceleration) * ToG
2074       Выходит из ближайшего цикла или switch — break;
2075     Ветка EDeviceScreenOrientation::Portrait
2076       Записывает в TempTilt значение -ReorientPortrait(TempTilt)
2077       Записывает в TempRotationRate значение -ReorientPortrait(TempRotationRate)
2078       Записывает в TempGravity значение ReorientPortrait(TempGravity) * ToG
2079       Записывает в TempAcceleration значение ReorientPortrait(TempAcceleration) * ToG
2080       Выходит из ближайшего цикла или switch — break;
2083   Если (AndroidUnifyMotionSpace == 2)
2085     Записывает в TempRotationRate значение -TempRotationRate
2088   Вызывает FAndroidInputInterface::MotionDataStack.Push( MotionData{ TempTilt, TempRotationRate, TempGravity, TempAcceleration })
2091 Иначе
2093   Выбор ветви — switch (ScreenOrientation)
2096     Ветка EDeviceScreenOrientation::LandscapeLeft
2097       Обновляет TempRotationRate.X операцией *= с -1.0f
2098       Выходит из ближайшего цикла или switch — break;
2100     Ветка EDeviceScreenOrientation::LandscapeRight
2101       Обновляет TempRotationRate.Y операцией *= с -1.0f
2102       Выходит из ближайшего цикла или switch — break;
2105   Вызывает FAndroidInputInterface::MotionDataStack.Push( MotionData{ Tilt, TempRotationRate, Gravity, Acceleration })
```

<a id="sym-1170043"></a>

## FAndroidInputInterface::QueueMotionData::__anon103645b10302

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 2043 · function

```
FAndroidInputInterface::QueueMotionData::__anon103645b10302(FVector InValue)
```

Лямбда AST · строки 2043–2045

```
2042 Захват лямбды — []
2044 Возвращает AndroidUnifyMotionSpace == 1 ? FVector(-InValue.Z, -InValue.Y, InValue.X) : FVector(-InValue.Y, -InValue.Z, InValue.X)
```

<a id="sym-1170044"></a>

## FAndroidInputInterface::QueueMotionData::__anon103645b10402

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 2048 · function

```
FAndroidInputInterface::QueueMotionData::__anon103645b10402(FVector InValue)
```

Лямбда AST · строки 2048–2050

```
2047 Захват лямбды — []
2049 Возвращает AndroidUnifyMotionSpace == 1 ? FVector(-InValue.Z, InValue.Y, -InValue.X) : FVector(InValue.Y, -InValue.Z, -InValue.X)
```

<a id="sym-1170045"></a>

## FAndroidInputInterface::QueueMotionData::__anon103645b10502

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 2053 · function

```
FAndroidInputInterface::QueueMotionData::__anon103645b10502(FVector InValue)
```

Лямбда AST · строки 2053–2055

```
2052 Захват лямбды — []
2054 Возвращает AndroidUnifyMotionSpace == 1 ? FVector(-InValue.Z, InValue.X, InValue.Y) : FVector(InValue.X, -InValue.Z, InValue.Y)
```

<a id="sym-1170046"></a>

## FAndroidJavaMediaFrameData::FAndroidJavaMediaFrameData

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 27 · function

```
FAndroidJavaMediaFrameData::FAndroidJavaMediaFrameData()
```

AST · строки 27–41

```
28 Инициализирует — : FrameDataGlobalRef(nullptr)
30 Если (FrameData_HardwareBufferHandle == nullptr)
32   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
33   Объявляет — jclass FrameDataClass = FAndroidApplication::FindJavaClass("com/epicgames/unreal/BitmapRenderer$FrameData");
34   Записывает в FrameData_HardwareBufferHandle значение JEnv->GetFieldID(FrameDataClass, "hardwareBuffer", "Landroid/hardware/HardwareBuffer;")
35   Записывает в FrameData_UScale значение JEnv->GetFieldID(FrameDataClass, "UScale", "F")
36   Записывает в FrameData_UOffset значение JEnv->GetFieldID(FrameDataClass, "UOffset", "F")
37   Записывает в FrameData_VScale значение JEnv->GetFieldID(FrameDataClass, "VScale", "F")
38   Записывает в FrameData_VOffset значение JEnv->GetFieldID(FrameDataClass, "VOffset", "F")
39   Записывает в FrameData_ReleaseFN значение JEnv->GetMethodID(FrameDataClass, "release", "()V")
```

<a id="sym-1170047"></a>

## FAndroidJavaMediaFrameData::~FAndroidJavaMediaFrameData

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 43 · function

```
FAndroidJavaMediaFrameData::~FAndroidJavaMediaFrameData()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает CleanUp()
```

<a id="sym-1170048"></a>

## FAndroidJavaMediaFrameData::operator =

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 48 · function

```
FAndroidJavaMediaFrameData & FAndroidJavaMediaFrameData::operator =(FAndroidJavaMediaFrameData & Other)
```

Границы Ctags · строки 48–52

```
50 Вызывает Swap(FrameDataGlobalRef, Other.FrameDataGlobalRef)
51 Возвращает *this
```

<a id="sym-1170049"></a>

## FAndroidJavaMediaFrameData::Set

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 54 · function

```
bool FAndroidJavaMediaFrameData::Set(jobject InFrameData)
```

AST · строки 54–74

```
56 Вызывает CleanUp()
58 Если (InFrameData != nullptr)
60   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
62   Объявляет — jobjectRefType RefType = JEnv->GetObjectRefType(InFrameData);
63   Если (RefType == jobjectRefType::JNILocalRefType)
65     Записывает в FrameDataGlobalRef значение JEnv->NewGlobalRef(InFrameData)
67   Иначе
67     Если (RefType == jobjectRefType::JNIGlobalRefType)
69       Записывает в FrameDataGlobalRef значение InFrameData
73 Возвращает (FrameDataGlobalRef != nullptr)
```

<a id="sym-1170050"></a>

## FAndroidJavaMediaFrameData::Extract

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 76 · function

```
jobject FAndroidJavaMediaFrameData::Extract()
```

AST · строки 76–88

```
78 Если (FrameDataGlobalRef == nullptr)
80   Возвращает nullptr
83 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
84 Объявляет — jobject HardwareBufferObj = JEnv->GetObjectField(FrameDataGlobalRef, FrameData_HardwareBufferHandle);
85 Вызывает check(HardwareBufferObj != nullptr)
87 Возвращает HardwareBufferObj
```

<a id="sym-1170051"></a>

## FAndroidJavaMediaFrameData::CleanUp

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 90 · function

```
void FAndroidJavaMediaFrameData::CleanUp()
```

AST · строки 90–102

```
92 Записывает в Fence значение nullptr
93 Записывает в Texture значение nullptr
95 Если (FrameDataGlobalRef != nullptr)
97   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
98   Вызывает JEnv->CallVoidMethod(FrameDataGlobalRef, FrameData_ReleaseFN)
99   Вызывает JEnv->DeleteGlobalRef(FrameDataGlobalRef)
100   Записывает в FrameDataGlobalRef значение nullptr
```

<a id="sym-1170052"></a>

## FAndroidJavaMediaFrameData::ExtractToTextureVulkan

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 104 · function

```
bool FAndroidJavaMediaFrameData::ExtractToTextureVulkan(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,IMediaTextureSample * TextureSample)
```

AST · строки 104–204

```
106 Вызывает check(IsInRenderingThread())
108 Если (GDynamicRHI->RHIIsRenderingSuspended() || FrameDataGlobalRef == nullptr)
110   Возвращает false
113 Объявляет — bool Converted = false;
115 Объявляет — jobject HardwareBufferObj = Extract();
116 Объявляет — AHardwareBuffer* HardwareBuffer = AHardwareBuffer_fromHardwareBuffer(FAndroidApplication::GetJavaEnv(), HardwareBufferObj);
117 Если (HardwareBuffer != nullptr)
119   Вызывает AHardwareBuffer_acquire(HardwareBuffer)
121   Объявляет — IVulkanDynamicRHI* RHI = GetIVulkanDynamicRHI();
122   Записывает в Texture значение RHI->RHICreateTexture2DFromAndroidHardwareBuffer(HardwareBuffer)
123   Если (Texture.IsValid())
125     Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
126     Объявляет — FRHITexture* RenderTarget = InDstTexture;
128     Записывает в Fence значение RHICreateGPUFence(TEXT("MediaFrameDataToTextureVulkan"))
130     Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
132     Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::DontLoad_Store);
133     Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia_HardwareBuffer"))
135     Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
137     Объявляет — FIntPoint Dim = TextureSample->GetOutputDim();
138     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)Dim.X, (float)Dim.Y, 1.0f)
140     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
141     Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
142     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
143     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
146     Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
147     Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
149     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
150     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
152     Объявляет — FMatrix44f YUVMtx = TextureSample->GetSampleToRGBMatrix();
153     Объявляет — FMatrix44f ColorSpaceMtx;
157     Объявляет — const UE::Color::FColorSpace& Working = UE::Color::FColorSpace::GetWorking();
159     Если (TextureSample->GetMediaTextureSampleColorConverter())
161       Записывает в ColorSpaceMtx значение FMatrix44f::Identity
163     Иначе
165       Записывает в ColorSpaceMtx значение UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(TextureSample->GetSourceColorSpace(), Working))
168     Объявляет — float NF = TextureSample->GetHDRNitsNormalizationFactor();
169     Если (NF != 1.0f)
171       Записывает в ColorSpaceMtx значение ColorSpaceMtx.ApplyScale(NF)
176     Объявляет — TShaderMapRef<FVYUConvertPS> ConvertShader(ShaderMap);
177     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
178     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
179     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, Texture, Dim, YUVMtx, TextureSample->GetEncodingType(), ColorSpaceMtx, MediaShaders::EToneMapMethod::None, TextureSample->GetScaleRotation(), TextureSample->GetOffset())
183     Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
184     Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
186     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)Dim.X, (float)Dim.Y, 1.0f)
188     Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
190     Вызывает RHICmdList.EndRenderPass()
192     Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
194     Вызывает RHICmdList.WriteGPUFence(Fence)
196     Записывает в Converted значение true
199   Вызывает AHardwareBuffer_release(HardwareBuffer)
202 Вызывает FAndroidApplication::GetJavaEnv()->DeleteLocalRef(HardwareBufferObj)
203 Возвращает Converted
```

<a id="sym-1170053"></a>

## FAndroidJavaMediaFrameData::ExtractToTextureOES

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaFrameData.cpp, строка 206 · function

```
bool FAndroidJavaMediaFrameData::ExtractToTextureOES(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,IMediaTextureSample * TextureSample)
```

AST · строки 206–280

```
208 Если (!FrameDataGlobalRef)
210   Возвращает false
213 Вызывает check(IsInRenderingThread())
215 Объявляет — bool Converted = false;
217 Объявляет — jobject HardwareBufferObj = Extract();
218 Объявляет — AHardwareBuffer* HardwareBuffer = AHardwareBuffer_fromHardwareBuffer(FAndroidApplication::GetJavaEnv(), HardwareBufferObj);
219 Если (HardwareBuffer != nullptr)
221   Вызывает AHardwareBuffer_acquire(HardwareBuffer)
223   Объявляет — IOpenGLDynamicRHI* RHI = GetIOpenGLDynamicRHI();
224   Записывает в Texture значение RHI->RHICreateTexture2DFromAndroidHardwareBuffer(RHICmdList, HardwareBuffer)
225   Если (Texture.IsValid())
227     Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
228     Объявляет — FRHITexture* RenderTarget = InDstTexture.GetReference();
230     Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
232     Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::DontLoad_Store);
233     Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertMedia_HardwareBuffer"))
235     Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
237     Объявляет — FIntPoint Dim = TextureSample->GetOutputDim();
238     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)Dim.X, (float)Dim.Y, 1.0f)
240     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
241     Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
242     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
243     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
246     Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
247     Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
249     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
250     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
252     Объявляет — FSamplerStateInitializerRHI InSamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp);
253     Объявляет — FSamplerStateRHIRef InSamplerState = RHICreateSamplerState(InSamplerStateInitializer);
255     Объявляет — TShaderMapRef<FReadTextureExternalPS> CopyShader(ShaderMap);
256     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение CopyShader.GetPixelShader()
257     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
258     Вызывает SetShaderParametersLegacyPS(RHICmdList, CopyShader, Texture, InSamplerState, TextureSample->GetScaleRotation(), TextureSample->GetOffset())
261     Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
262     Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
264     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)Dim.X, (float)Dim.Y, 1.0f)
266     Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
268     Вызывает RHICmdList.EndRenderPass()
270     Вызывает RHICmdList.Transition(FRHITransitionInfo(InDstTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
272     Записывает в Converted значение true
275   Вызывает AHardwareBuffer_release(HardwareBuffer)
278 Вызывает FAndroidApplication::GetJavaEnv()->DeleteLocalRef(HardwareBufferObj)
279 Возвращает Converted
```

<a id="sym-1170054"></a>

## FindField

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 20 · function

```
jfieldID FindField(JNIEnv * JEnv,jclass Class,const ANSICHAR * FieldName,const ANSICHAR * FieldType,bool bIsOptional)
```

AST · строки 20–25

```
22 Объявляет — jfieldID Field = Class == NULL ? NULL : JEnv->GetFieldID(Class, FieldName, FieldType);
23 Вызывает CHECK_JNI_RESULT(Field)
24 Возвращает Field
```

<a id="sym-1170055"></a>

## FJavaAndroidMediaPlayer::GetMediaDataSourcePtr

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 33 · function

```
TSharedPtr<FJavaAndroidMediaDataSource,ESPMode::ThreadSafe> FJavaAndroidMediaPlayer::GetMediaDataSourcePtr(int64 Identifier)
```

AST · строки 33–41

```
35 Объявляет — FScopeLock ScopeLock(&MediaDataSourcesCS);
39 Объявляет — TWeakPtr<FJavaAndroidMediaDataSource, ESPMode::ThreadSafe> MediaDataSource = AllMediaDataSources.FindRef(Identifier);
40 Возвращает (MediaDataSource.IsValid()) ? MediaDataSource.Pin() : TSharedPtr<FJavaAndroidMediaDataSource, ESPMode::ThreadSafe>()
```

<a id="sym-1170056"></a>

## FJavaAndroidMediaPlayer::AddMediaDataSourcePtr

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 43 · function

```
void FJavaAndroidMediaPlayer::AddMediaDataSourcePtr(int64 Identifier,TSharedPtr<FJavaAndroidMediaDataSource,ESPMode::ThreadSafe> MediaDataSource)
```

AST · строки 43–50

```
45 Объявляет — FScopeLock ScopeLock(&MediaDataSourcesCS);
49 Вызывает AllMediaDataSources.Add(Identifier, MediaDataSource)
```

<a id="sym-1170057"></a>

## UE::Jni::FMediaPlayer14::nativeReadAt

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 52 · function

```
jint JNICALL UE::Jni::FMediaPlayer14::nativeReadAt(JNIEnv * jenv,jobject thiz,jlong Identifier,jlong Position,Nio::FByteBuffer * Buffer,jint Offset,jint Count)
```

Границы Ctags · строки 52–65

```
57 Объявляет — TSharedPtr<FJavaAndroidMediaDataSource, ESPMode::ThreadSafe> MediaDataSource = FJavaAndroidMediaPlayer::GetMediaDataSourcePtr(Identifier);
58 Если (MediaDataSource.IsValid())
60   Объявляет — uint8* OutBuffer = (uint8*)jenv->GetDirectBufferAddress(Buffer);
62   Возвращает MediaDataSource->ReadAt((int64)Position, OutBuffer + (int32)Offset, (int32)Count)
64 Возвращает -1
```

<a id="sym-1170058"></a>

## FJavaAndroidMediaDataSource::FJavaAndroidMediaDataSource

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 67 · function

```
FJavaAndroidMediaDataSource::FJavaAndroidMediaDataSource(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

AST · строки 67–69

```
68 Инициализирует — : Archive(InArchive)
69 Пустое тело функции.
```

<a id="sym-1170059"></a>

## FJavaAndroidMediaDataSource::~FJavaAndroidMediaDataSource

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 71 · function

```
FJavaAndroidMediaDataSource::~FJavaAndroidMediaDataSource()
```

AST · строки 71–72

```
72 Пустое тело функции.
```

<a id="sym-1170060"></a>

## FJavaAndroidMediaDataSource::GetSize

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 74 · function

```
int64 FJavaAndroidMediaDataSource::GetSize()
```

AST · строки 74–78

```
76 Объявляет — FScopeLock ScopeLock(&CriticalSection);
77 Возвращает Archive->TotalSize()
```

<a id="sym-1170061"></a>

## FJavaAndroidMediaDataSource::GetCurrentPosition

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 80 · function

```
int64 FJavaAndroidMediaDataSource::GetCurrentPosition()
```

AST · строки 80–84

```
82 Объявляет — FScopeLock ScopeLock(&CriticalSection);
83 Возвращает Archive->Tell()
```

<a id="sym-1170062"></a>

## FJavaAndroidMediaDataSource::ReadAt

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 86 · function

```
int32 FJavaAndroidMediaDataSource::ReadAt(int64 Position,uint8 * Buffer,int32 Count)
```

AST · строки 86–117

```
88 Объявляет — FScopeLock ScopeLock(&CriticalSection);
90 Объявляет — int64 Size = Archive->TotalSize();
91 Если (Position >= Size)
94   Возвращает -1
98 Объявляет — int64 CurrentPosition = Archive->Tell();
99 Если (CurrentPosition != Position)
101   Вызывает Archive->Seek(Position)
104 Объявляет — int32 BytesToRead = Count;
106 Если (Position + BytesToRead > Size)
108   Записывает в BytesToRead значение (int32)(Size - Position)
111 Если (BytesToRead > 0)
113   Вызывает Archive->Serialize(Buffer, BytesToRead)
116 Возвращает BytesToRead
```

<a id="sym-1170063"></a>

## FJavaAndroidMediaPlayer::FJavaAndroidMediaPlayer

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 129 · function

```
FJavaAndroidMediaPlayer::FJavaAndroidMediaPlayer(bool swizzlePixels,bool vulkanRenderer,bool needTrackInfo,bool forceBitmapRenderLegacy)
```

AST · строки 129–221

```
130 Инициализирует — : TClassObject{swizzlePixels, vulkanRenderer, needTrackInfo} , GetDurationMethod(GetClassMethod("getDuration", "()I")) , ResetMethod(GetClassMethod("reset", "()V")) , GetCurrentPositionMethod(GetClassMethod("getCurrentPosition", "()I")) , DidCompleteMethod(GetClassMethod("didComplete", "()Z")) , IsLoopingMethod(GetClassMethod("isLooping", "()Z")) , IsPlayingMethod(GetClassMethod("isPlaying", "()Z")) , IsPreparedMethod(GetClassMethod("isPrepared", "()Z")) , SetDataSourceURLMethod(GetClassMethod("setDataSourceURL", "(Ljava/lang/String;)Z")) , SetDataSourceArchiveMethod(GetClassMethod("setDataSourceArchive", "(JJ)Z")) , SetDataSourceFileMethod(GetClassMethod("setDataSource", "(Ljava/lang/String;JJ)Z")) , SetDataSourceAssetMethod(GetClassMethod("setDataSource", "(Landroid/content/res/AssetManager;Ljava/lang/String;JJ)Z")) , PrepareMethod(GetClassMethod("prepare", "()V")) , PrepareAsyncMethod(GetClassMethod("prepareAsync", "()V")) , SeekToMethod(GetClassMethod("seekTo", "(I)V")) , SetLoopingMethod(GetClassMethod("setLooping", "(Z)V")) , ReleaseMethod(GetClassMethod("release", "()V")) , GetVideoHeightMethod(GetClassMethod("getVideoHeight", "()I")) , GetVideoWidthMethod(GetClassMethod("getVideoWidth", "()I")) , SetVideoEnabledMethod(GetClassMethod("setVideoEnabled", "(Z)V")) , SetAudioEnabledMethod(GetClassMethod("setAudioEnabled", "(Z)V")) , SetAudioVolumeMethod(GetClassMethod("setAudioVolume", "(F)V")) , GetVideoLastFrameDataMethod(GetClassMethod("getVideoLastFrameData", "()Ljava/nio/Buffer;")) , StartMethod(GetClassMethod("start", "()V")) , PauseMethod(GetClassMethod("pause", "()V")) , StopMethod(GetClassMethod("stop", "()V")) , GetVideoLastFrameMethod(GetClassMethod("getVideoLastFrame", "(I)Z")) , GetAudioTracksMethod(GetClassMethod("GetAudioTracks", "()[Lcom/epicgames/unreal/MediaPlayer14$AudioTrackInfo;")) , GetCaptionTracksMethod(GetClassMethod("GetCaptionTracks", "()[Lcom/epicgames/unreal/MediaPlayer14$CaptionTrackInfo;")) , GetVideoTracksMethod(GetClassMethod("GetVideoTracks", "()[Lcom/epicgames/unreal/MediaPlayer14$VideoTrackInfo;")) , DidResolutionChangeMethod(GetClassMethod("didResolutionChange", "()Z")) , GetExternalTextureIdMethod(GetClassMethod("getExternalTextureId", "()I")) , UpdateVideoFrameMethod(GetClassMethod("updateVideoFrame", "(I)Lcom/epicgames/unreal/MediaPlayer14$FrameUpdateInfo;")) , SetUsingBitmapRendererImageReaderMethod(GetClassMethod("setUsingBitmapRendererImageReader", "(Z)V")) , GetVideoLastMediaFrameDataMethod(GetClassMethod("getVideoLastMediaFrameData", "()Lcom/epicgames/unreal/BitmapRenderer$FrameData;"))
166 Записывает в VideoTexture значение nullptr
167 Записывает в bVideoTextureValid значение false
168 Записывает в MediaDataSource значение nullptr
170 Записывает в UScale значение VScale = 1.0f
171 Записывает в UOffset значение VOffset = 0.0f
173 Записывает в bTrackInfoSupported значение FAndroidMisc::GetAndroidBuildVersion() >= 16
175 Если (bTrackInfoSupported)
177   Записывает в SelectTrackMethod значение GetClassMethod("selectTrack", "(I)V")
180 Записывает в BRSelection значение forceBitmapRenderLegacy ? BitmapRendererSelection::Legacy : BitmapRendererSelection::Unknown
181 Записывает в UsingVulkanRenderer значение vulkanRenderer && FAndroidMisc::ShouldUseVulkan()
183 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
186 Записывает в FrameUpdateInfoClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/MediaPlayer14$FrameUpdateInfo")
187 Записывает в FrameUpdateInfo_CurrentPosition значение FindField(JEnv, FrameUpdateInfoClass, "CurrentPosition", "I", false)
188 Записывает в FrameUpdateInfo_FrameReady значение FindField(JEnv, FrameUpdateInfoClass, "FrameReady", "Z", false)
189 Записывает в FrameUpdateInfo_RegionChanged значение FindField(JEnv, FrameUpdateInfoClass, "RegionChanged", "Z", false)
190 Записывает в FrameUpdateInfo_UScale значение FindField(JEnv, FrameUpdateInfoClass, "UScale", "F", false)
191 Записывает в FrameUpdateInfo_UOffset значение FindField(JEnv, FrameUpdateInfoClass, "UOffset", "F", false)
192 Записывает в FrameUpdateInfo_VScale значение FindField(JEnv, FrameUpdateInfoClass, "VScale", "F", false)
193 Записывает в FrameUpdateInfo_VOffset значение FindField(JEnv, FrameUpdateInfoClass, "VOffset", "F", false)
196 Записывает в AudioTrackInfoClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/MediaPlayer14$AudioTrackInfo")
197 Записывает в AudioTrackInfo_Index значение FindField(JEnv, AudioTrackInfoClass, "Index", "I", false)
198 Записывает в AudioTrackInfo_MimeType значение FindField(JEnv, AudioTrackInfoClass, "MimeType", "Ljava/lang/String;", false)
199 Записывает в AudioTrackInfo_DisplayName значение FindField(JEnv, AudioTrackInfoClass, "DisplayName", "Ljava/lang/String;", false)
200 Записывает в AudioTrackInfo_Language значение FindField(JEnv, AudioTrackInfoClass, "Language", "Ljava/lang/String;", false)
201 Записывает в AudioTrackInfo_Channels значение FindField(JEnv, AudioTrackInfoClass, "Channels", "I", false)
202 Записывает в AudioTrackInfo_SampleRate значение FindField(JEnv, AudioTrackInfoClass, "SampleRate", "I", false)
205 Записывает в CaptionTrackInfoClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/MediaPlayer14$CaptionTrackInfo")
206 Записывает в CaptionTrackInfo_Index значение FindField(JEnv, CaptionTrackInfoClass, "Index", "I", false)
207 Записывает в CaptionTrackInfo_MimeType значение FindField(JEnv, CaptionTrackInfoClass, "MimeType", "Ljava/lang/String;", false)
208 Записывает в CaptionTrackInfo_DisplayName значение FindField(JEnv, CaptionTrackInfoClass, "DisplayName", "Ljava/lang/String;", false)
209 Записывает в CaptionTrackInfo_Language значение FindField(JEnv, CaptionTrackInfoClass, "Language", "Ljava/lang/String;", false)
212 Записывает в VideoTrackInfoClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/MediaPlayer14$VideoTrackInfo")
213 Записывает в VideoTrackInfo_Index значение FindField(JEnv, VideoTrackInfoClass, "Index", "I", false)
214 Записывает в VideoTrackInfo_MimeType значение FindField(JEnv, VideoTrackInfoClass, "MimeType", "Ljava/lang/String;", false)
215 Записывает в VideoTrackInfo_DisplayName значение FindField(JEnv, VideoTrackInfoClass, "DisplayName", "Ljava/lang/String;", false)
216 Записывает в VideoTrackInfo_Language значение FindField(JEnv, VideoTrackInfoClass, "Language", "Ljava/lang/String;", false)
217 Записывает в VideoTrackInfo_BitRate значение FindField(JEnv, VideoTrackInfoClass, "BitRate", "I", false)
218 Записывает в VideoTrackInfo_Width значение FindField(JEnv, VideoTrackInfoClass, "Width", "I", false)
219 Записывает в VideoTrackInfo_Height значение FindField(JEnv, VideoTrackInfoClass, "Height", "I", false)
220 Записывает в VideoTrackInfo_FrameRate значение FindField(JEnv, VideoTrackInfoClass, "FrameRate", "F", false)
```

<a id="sym-1170064"></a>

## FJavaAndroidMediaPlayer::~FJavaAndroidMediaPlayer

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 223 · function

```
FJavaAndroidMediaPlayer::~FJavaAndroidMediaPlayer()
```

AST · строки 223–232

```
225 Если (auto Env = FAndroidApplication::GetJavaEnv())
227   Вызывает Env->DeleteGlobalRef(FrameUpdateInfoClass)
228   Вызывает Env->DeleteGlobalRef(AudioTrackInfoClass)
229   Вызывает Env->DeleteGlobalRef(CaptionTrackInfoClass)
230   Вызывает Env->DeleteGlobalRef(VideoTrackInfoClass)
```

<a id="sym-1170065"></a>

## FJavaAndroidMediaPlayer::GetDuration

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 234 · function

```
int32 FJavaAndroidMediaPlayer::GetDuration()
```

AST · строки 234–237

```
236 Возвращает CallMethod<int32>(GetDurationMethod)
```

<a id="sym-1170066"></a>

## FJavaAndroidMediaPlayer::Reset

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 239 · function

```
void FJavaAndroidMediaPlayer::Reset()
```

AST · строки 239–252

```
241 Записывает в UScale значение VScale = 1.0f
242 Записывает в UOffset значение VOffset = 0.0f
243 Вызывает CallMethod<void>(ResetMethod)
246 Если (MediaDataSource.IsValid())
248   Объявляет — FScopeLock ScopeLock(&MediaDataSourcesCS);
249   Вызывает AllMediaDataSources.Remove(reinterpret_cast<int64>(this))
250   Вызывает MediaDataSource.Reset()
```

<a id="sym-1170067"></a>

## FJavaAndroidMediaPlayer::Stop

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 254 · function

```
void FJavaAndroidMediaPlayer::Stop()
```

AST · строки 254–257

```
256 Вызывает CallMethod<void>(StopMethod)
```

<a id="sym-1170068"></a>

## FJavaAndroidMediaPlayer::GetCurrentPosition

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 259 · function

```
int32 FJavaAndroidMediaPlayer::GetCurrentPosition()
```

AST · строки 259–263

```
261 Объявляет — int32 position = CallMethod<int32>(GetCurrentPositionMethod);
262 Возвращает position
```

<a id="sym-1170069"></a>

## FJavaAndroidMediaPlayer::IsLooping

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 265 · function

```
bool FJavaAndroidMediaPlayer::IsLooping()
```

AST · строки 265–268

```
267 Возвращает CallMethod<bool>(IsLoopingMethod)
```

<a id="sym-1170070"></a>

## FJavaAndroidMediaPlayer::IsPlaying

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 270 · function

```
bool FJavaAndroidMediaPlayer::IsPlaying()
```

AST · строки 270–273

```
272 Возвращает CallMethod<bool>(IsPlayingMethod)
```

<a id="sym-1170071"></a>

## FJavaAndroidMediaPlayer::IsPrepared

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 275 · function

```
bool FJavaAndroidMediaPlayer::IsPrepared()
```

AST · строки 275–278

```
277 Возвращает CallMethod<bool>(IsPreparedMethod)
```

<a id="sym-1170072"></a>

## FJavaAndroidMediaPlayer::DidComplete

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 280 · function

```
bool FJavaAndroidMediaPlayer::DidComplete()
```

AST · строки 280–283

```
282 Возвращает CallMethod<bool>(DidCompleteMethod)
```

<a id="sym-1170073"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 285 · function

```
bool FJavaAndroidMediaPlayer::SetDataSource(const FString & Url)
```

AST · строки 285–290

```
287 Записывает в UScale значение VScale = 1.0f
288 Записывает в UOffset значение VOffset = 0.0f
289 Возвращает CallMethod<bool>(SetDataSourceURLMethod, *GetJString(Url))
```

<a id="sym-1170074"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 292 · function

```
bool FJavaAndroidMediaPlayer::SetDataSource(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive)
```

AST · строки 292–301

```
294 Объявляет — int64 FileSize = Archive->TotalSize();
296 Записывает в MediaDataSource значение MakeShared<FJavaAndroidMediaDataSource, ESPMode::ThreadSafe>(Archive)
297 Объявляет — int64 Identifier = reinterpret_cast<int64>(this);
298 Вызывает AddMediaDataSourcePtr(Identifier, MediaDataSource)
300 Возвращает CallMethod<bool>(SetDataSourceArchiveMethod, Identifier, FileSize)
```

<a id="sym-1170075"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 303 · function

```
bool FJavaAndroidMediaPlayer::SetDataSource(const FString & MoviePathOnDevice,int64 offset,int64 size)
```

AST · строки 303–308

```
305 Записывает в UScale значение VScale = 1.0f
306 Записывает в UOffset значение VOffset = 0.0f
307 Возвращает CallMethod<bool>(SetDataSourceFileMethod, *GetJString(MoviePathOnDevice), offset, size)
```

<a id="sym-1170076"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 310 · function

```
bool FJavaAndroidMediaPlayer::SetDataSource(jobject AssetMgr,const FString & AssetPath,int64 offset,int64 size)
```

AST · строки 310–315

```
312 Записывает в UScale значение VScale = 1.0f
313 Записывает в UOffset значение VOffset = 0.0f
314 Возвращает CallMethod<bool>(SetDataSourceAssetMethod, AssetMgr, *GetJString(AssetPath), offset, size)
```

<a id="sym-1170077"></a>

## FJavaAndroidMediaPlayer::Prepare

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 317 · function

```
bool FJavaAndroidMediaPlayer::Prepare()
```

AST · строки 317–329

```
320 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
321 Вызывает JEnv->CallVoidMethod(Object, PrepareMethod.Method)
322 Если (JEnv->ExceptionCheck())
324   Вызывает JEnv->ExceptionDescribe()
325   Вызывает JEnv->ExceptionClear()
326   Возвращает false
328 Возвращает true
```

<a id="sym-1170078"></a>

## FJavaAndroidMediaPlayer::PrepareAsync

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 331 · function

```
bool FJavaAndroidMediaPlayer::PrepareAsync()
```

AST · строки 331–343

```
334 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
335 Вызывает JEnv->CallVoidMethod(Object, PrepareAsyncMethod.Method)
336 Если (JEnv->ExceptionCheck())
338   Вызывает JEnv->ExceptionDescribe()
339   Вызывает JEnv->ExceptionClear()
340   Возвращает false
342 Возвращает true
```

<a id="sym-1170079"></a>

## FJavaAndroidMediaPlayer::SeekTo

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 345 · function

```
void FJavaAndroidMediaPlayer::SeekTo(int32 Milliseconds)
```

AST · строки 345–348

```
347 Вызывает CallMethod<void>(SeekToMethod, Milliseconds)
```

<a id="sym-1170080"></a>

## FJavaAndroidMediaPlayer::SetLooping

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 350 · function

```
void FJavaAndroidMediaPlayer::SetLooping(bool Looping)
```

AST · строки 350–353

```
352 Вызывает CallMethod<void>(SetLoopingMethod, Looping)
```

<a id="sym-1170081"></a>

## FJavaAndroidMediaPlayer::Release

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 355 · function

```
void FJavaAndroidMediaPlayer::Release()
```

AST · строки 355–358

```
357 Вызывает CallMethod<void>(ReleaseMethod)
```

<a id="sym-1170082"></a>

## FJavaAndroidMediaPlayer::GetVideoHeight

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 360 · function

```
int32 FJavaAndroidMediaPlayer::GetVideoHeight()
```

AST · строки 360–363

```
362 Возвращает CallMethod<int32>(GetVideoHeightMethod)
```

<a id="sym-1170083"></a>

## FJavaAndroidMediaPlayer::GetVideoWidth

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 365 · function

```
int32 FJavaAndroidMediaPlayer::GetVideoWidth()
```

AST · строки 365–368

```
367 Возвращает CallMethod<int32>(GetVideoWidthMethod)
```

<a id="sym-1170084"></a>

## FJavaAndroidMediaPlayer::SetVideoEnabled

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 370 · function

```
void FJavaAndroidMediaPlayer::SetVideoEnabled(bool enabled)
```

AST · строки 370–373

```
372 Вызывает CallMethod<void>(SetVideoEnabledMethod, enabled)
```

<a id="sym-1170085"></a>

## FJavaAndroidMediaPlayer::SetAudioEnabled

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 375 · function

```
void FJavaAndroidMediaPlayer::SetAudioEnabled(bool enabled)
```

AST · строки 375–378

```
377 Вызывает CallMethod<void>(SetAudioEnabledMethod, enabled)
```

<a id="sym-1170086"></a>

## FJavaAndroidMediaPlayer::SetAudioVolume

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 380 · function

```
void FJavaAndroidMediaPlayer::SetAudioVolume(float Volume)
```

AST · строки 380–383

```
382 Вызывает CallMethod<void>(SetAudioVolumeMethod, Volume)
```

<a id="sym-1170087"></a>

## FJavaAndroidMediaPlayer::SelectBitmapRenderer

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 386 · function

```
void FJavaAndroidMediaPlayer::SelectBitmapRenderer()
```

AST · строки 386–416

```
388 Если (BRSelection == BitmapRendererSelection::Unknown)
390   Если (UsingVulkanRenderer)
392     Если (AndroidEnableMediaPlayerBRIR && FAndroidMisc::IsExternalMemoryAndroidHardwareBufferExtensionLoaded())
394       Записывает в BRSelection значение BitmapRendererSelection::ImageReader
396     Иначе
398       Записывает в BRSelection значение BitmapRendererSelection::Legacy
401   Иначе
403     Если (AndroidEnableMediaPlayerBRIR)
405       Записывает в BRSelection значение BitmapRendererSelection::ImageReader
407     Иначе
409       Записывает в BRSelection значение BitmapRendererSelection::Legacy
413   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
414   Вызывает JEnv->CallVoidMethod(Object, SetUsingBitmapRendererImageReaderMethod.Method, (BRSelection == BitmapRendererSelection::ImageReader))
```

<a id="sym-1170088"></a>

## FJavaAndroidMediaPlayer::IsUsingBitmapRendererImageReader

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 418 · function

```
bool FJavaAndroidMediaPlayer::IsUsingBitmapRendererImageReader()
```

AST · строки 418–422

```
420 Вызывает SelectBitmapRenderer()
421 Возвращает (BRSelection == BitmapRendererSelection::ImageReader)
```

<a id="sym-1170089"></a>

## FJavaAndroidMediaPlayer::GetVideoLastMediaFrameData

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 424 · function

```
jobject FJavaAndroidMediaPlayer::GetVideoLastMediaFrameData()
```

AST · строки 424–450

```
426 Если (!IsUsingBitmapRendererImageReader())
428   Возвращает nullptr
431 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
432 Объявляет — jobject localFrameData = JEnv->CallObjectMethod(Object, GetVideoLastMediaFrameDataMethod.Method);
433 Если (JEnv->ExceptionCheck())
435   Вызывает JEnv->ExceptionDescribe()
436   Вызывает JEnv->ExceptionClear()
437   Возвращает nullptr
440 Если (localFrameData == nullptr)
442   Возвращает nullptr
445 Объявляет — jobject globalFrameData = FAndroidApplication::GetJavaEnv()->NewGlobalRef(localFrameData);
447 Вызывает JEnv->DeleteLocalRef(localFrameData)
449 Возвращает globalFrameData
```

<a id="sym-1170090"></a>

## FJavaAndroidMediaPlayer::GetVideoLastFrameData

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 452 · function

```
bool FJavaAndroidMediaPlayer::GetVideoLastFrameData(void * & outPixels,int64 & outCount)
```

AST · строки 452–480

```
454 Если (IsUsingBitmapRendererImageReader())
456   Возвращает false
460 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
461 Объявляет — auto buffer = NewScopedJavaObject(JEnv, JEnv->CallObjectMethod(Object, GetVideoLastFrameDataMethod.Method));
462 Если (JEnv->ExceptionCheck())
464   Вызывает JEnv->ExceptionDescribe()
465   Вызывает JEnv->ExceptionClear()
466   Возвращает false
469 Если (buffer)
471   Записывает в outPixels значение JEnv->GetDirectBufferAddress(*buffer)
472   Записывает в outCount значение JEnv->GetDirectBufferCapacity(*buffer)
475 Если (!buffer || nullptr == outPixels || 0 == outCount)
477   Возвращает false
479 Возвращает true
```

<a id="sym-1170091"></a>

## FJavaAndroidMediaPlayer::Start

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 482 · function

```
void FJavaAndroidMediaPlayer::Start()
```

AST · строки 482–485

```
484 Вызывает CallMethod<void>(StartMethod)
```

<a id="sym-1170092"></a>

## FJavaAndroidMediaPlayer::Pause

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 487 · function

```
void FJavaAndroidMediaPlayer::Pause()
```

AST · строки 487–490

```
489 Вызывает CallMethod<void>(PauseMethod)
```

<a id="sym-1170093"></a>

## FJavaAndroidMediaPlayer::DidResolutionChange

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 492 · function

```
bool FJavaAndroidMediaPlayer::DidResolutionChange()
```

AST · строки 492–495

```
494 Возвращает CallMethod<bool>(DidResolutionChangeMethod)
```

<a id="sym-1170094"></a>

## FJavaAndroidMediaPlayer::GetExternalTextureId

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 497 · function

```
int32 FJavaAndroidMediaPlayer::GetExternalTextureId()
```

AST · строки 497–500

```
499 Возвращает CallMethod<int32>(GetExternalTextureIdMethod)
```

<a id="sym-1170095"></a>

## FJavaAndroidMediaPlayer::UpdateVideoFrame

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 502 · function

```
bool FJavaAndroidMediaPlayer::UpdateVideoFrame(int32 ExternalTextureId,int32 * CurrentPosition,bool * bRegionChanged)
```

AST · строки 502–532

```
505 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
506 Объявляет — auto Result = NewScopedJavaObject(JEnv, JEnv->CallObjectMethod(Object, UpdateVideoFrameMethod.Method, ExternalTextureId));
507 Если (JEnv->ExceptionCheck())
509   Вызывает JEnv->ExceptionDescribe()
510   Вызывает JEnv->ExceptionClear()
511   Записывает в *CurrentPosition значение -1
512   Записывает в *bRegionChanged значение false
513   Возвращает false
516 Если (!Result)
518   Записывает в *CurrentPosition значение -1
519   Записывает в *bRegionChanged значение false
520   Возвращает false
523 Записывает в *CurrentPosition значение (int32)JEnv->GetIntField(*Result, FrameUpdateInfo_CurrentPosition)
524 Объявляет — bool bFrameReady = (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_FrameReady);
525 Записывает в *bRegionChanged значение (bool)JEnv->GetBooleanField(*Result, FrameUpdateInfo_RegionChanged)
526 Записывает в UScale значение (float)JEnv->GetFloatField(*Result, FrameUpdateInfo_UScale)
527 Записывает в UOffset значение (float)JEnv->GetFloatField(*Result, FrameUpdateInfo_UOffset)
528 Записывает в VScale значение (float)JEnv->GetFloatField(*Result, FrameUpdateInfo_VScale)
529 Записывает в VOffset значение (float)JEnv->GetFloatField(*Result, FrameUpdateInfo_VOffset)
531 Возвращает bFrameReady
```

<a id="sym-1170096"></a>

## FJavaAndroidMediaPlayer::GetVideoLastFrame

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 534 · function

```
bool FJavaAndroidMediaPlayer::GetVideoLastFrame(int32 destTexture)
```

AST · строки 534–551

```
536 Если (IsUsingBitmapRendererImageReader())
538   Возвращает false
542 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
543 Объявляет — bool Result = JEnv->CallBooleanMethod(Object, GetVideoLastFrameMethod.Method, destTexture);
544 Если (JEnv->ExceptionCheck())
546   Вызывает JEnv->ExceptionDescribe()
547   Вызывает JEnv->ExceptionClear()
548   Возвращает false
550 Возвращает Result
```

<a id="sym-1170097"></a>

## FJavaAndroidMediaPlayer::GetClassName

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 553 · function

```
FName FJavaAndroidMediaPlayer::GetClassName()
```

AST · строки 553–563

```
555 Если (FAndroidMisc::GetAndroidBuildVersion() >= 14)
557   Возвращает FName("com/epicgames/unreal/MediaPlayer14")
559 Иначе
561   Возвращает FName()
```

<a id="sym-1170098"></a>

## FJavaAndroidMediaPlayer::SelectTrack

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 565 · function

```
bool FJavaAndroidMediaPlayer::SelectTrack(int32 index)
```

AST · строки 565–583

```
567 Если (!bTrackInfoSupported)
570   Возвращает true
574 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
575 Вызывает JEnv->CallVoidMethod(Object, SelectTrackMethod.Method, index)
576 Если (JEnv->ExceptionCheck())
578   Вызывает JEnv->ExceptionDescribe()
579   Вызывает JEnv->ExceptionClear()
580   Возвращает false
582 Возвращает true
```

<a id="sym-1170099"></a>

## FJavaAndroidMediaPlayer::GetAudioTracks

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 585 · function

```
bool FJavaAndroidMediaPlayer::GetAudioTracks(TArray<FAudioTrack> & AudioTracks)
```

AST · строки 585–617

```
587 Вызывает AudioTracks.Empty()
589 Объявляет — jobjectArray TrackArray = CallMethod<jobjectArray>(GetAudioTracksMethod);
590 Если (nullptr != TrackArray)
592   Объявляет — bool bIsOptional = false;
593   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
594   Объявляет — jsize ElementCount = JEnv->GetArrayLength(TrackArray);
596   Цикл — for (int Index = 0; Index < ElementCount; ++Index)
598     Объявляет — auto Track = NewScopedJavaObject(JEnv, JEnv->GetObjectArrayElement(TrackArray, Index));
600     Объявляет — int32 AudioTrackIndex = AudioTracks.AddDefaulted();
601     Объявляет — FAudioTrack& AudioTrack = AudioTracks[AudioTrackIndex];
603     Записывает в AudioTrack.Index значение (int32)JEnv->GetIntField(*Track, AudioTrackInfo_Index)
605     Записывает в AudioTrack.MimeType значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, AudioTrackInfo_MimeType))
606     Записывает в AudioTrack.DisplayName значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, AudioTrackInfo_DisplayName))
607     Записывает в AudioTrack.Language значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, AudioTrackInfo_Language))
609     Записывает в AudioTrack.Channels значение (int32)JEnv->GetIntField(*Track, AudioTrackInfo_Channels)
610     Записывает в AudioTrack.SampleRate значение (int32)JEnv->GetIntField(*Track, AudioTrackInfo_SampleRate)
612   Вызывает JEnv->DeleteGlobalRef(TrackArray)
614   Возвращает true
616 Возвращает false
```

<a id="sym-1170100"></a>

## FJavaAndroidMediaPlayer::GetCaptionTracks

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 619 · function

```
bool FJavaAndroidMediaPlayer::GetCaptionTracks(TArray<FCaptionTrack> & CaptionTracks)
```

AST · строки 619–648

```
621 Вызывает CaptionTracks.Empty()
623 Объявляет — jobjectArray TrackArray = CallMethod<jobjectArray>(GetCaptionTracksMethod);
624 Если (nullptr != TrackArray)
626   Объявляет — bool bIsOptional = false;
627   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
628   Объявляет — jsize ElementCount = JEnv->GetArrayLength(TrackArray);
630   Цикл — for (int Index = 0; Index < ElementCount; ++Index)
632     Объявляет — auto Track = NewScopedJavaObject(JEnv, JEnv->GetObjectArrayElement(TrackArray, Index));
634     Объявляет — int32 CaptionTrackIndex = CaptionTracks.AddDefaulted();
635     Объявляет — FCaptionTrack& CaptionTrack = CaptionTracks[CaptionTrackIndex];
637     Записывает в CaptionTrack.Index значение (int32)JEnv->GetIntField(*Track, CaptionTrackInfo_Index)
639     Записывает в CaptionTrack.MimeType значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, CaptionTrackInfo_MimeType))
640     Записывает в CaptionTrack.DisplayName значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, CaptionTrackInfo_DisplayName))
641     Записывает в CaptionTrack.Language значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, CaptionTrackInfo_Language))
643   Вызывает JEnv->DeleteGlobalRef(TrackArray)
645   Возвращает true
647 Возвращает false
```

<a id="sym-1170101"></a>

## FJavaAndroidMediaPlayer::GetVideoTracks

Source/Runtime/ApplicationCore/Private/Android/AndroidJavaMediaPlayer.cpp, строка 650 · function

```
bool FJavaAndroidMediaPlayer::GetVideoTracks(TArray<FVideoTrack> & VideoTracks)
```

AST · строки 650–683

```
652 Вызывает VideoTracks.Empty()
654 Объявляет — jobjectArray TrackArray = CallMethod<jobjectArray>(GetVideoTracksMethod);
655 Если (nullptr != TrackArray)
657   Объявляет — bool bIsOptional = false;
658   Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
659   Объявляет — jsize ElementCount = JEnv->GetArrayLength(TrackArray);
661   Цикл — for (int Index = 0; Index < ElementCount; ++Index)
663     Объявляет — auto Track = NewScopedJavaObject(JEnv, JEnv->GetObjectArrayElement(TrackArray, Index));
665     Объявляет — int32 VideoTrackIndex = VideoTracks.AddDefaulted();
666     Объявляет — FVideoTrack& VideoTrack = VideoTracks[VideoTrackIndex];
668     Записывает в VideoTrack.Index значение (int32)JEnv->GetIntField(*Track, VideoTrackInfo_Index)
670     Записывает в VideoTrack.MimeType значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, VideoTrackInfo_MimeType))
671     Записывает в VideoTrack.DisplayName значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, VideoTrackInfo_DisplayName))
672     Записывает в VideoTrack.Language значение FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->GetObjectField(*Track, VideoTrackInfo_Language))
674     Записывает в VideoTrack.BitRate значение (int32)JEnv->GetIntField(*Track, VideoTrackInfo_BitRate)
675     Записывает в VideoTrack.Dimensions значение FIntPoint((int32)JEnv->GetIntField(*Track, VideoTrackInfo_Width), (int32)JEnv->GetIntField(*Track, VideoTrackInfo_Height))
676     Записывает в VideoTrack.FrameRate значение JEnv->GetFloatField(*Track, VideoTrackInfo_FrameRate)
678   Вызывает JEnv->DeleteGlobalRef(TrackArray)
680   Возвращает true
682 Возвращает false
```

<a id="sym-1170102"></a>

## FAndroidApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 14 · function

```
void FAndroidApplicationMisc::LoadPreInitModules()
```

AST · строки 14–21

```
16 Вызывает FModuleManager::Get().LoadModule(TEXT("OpenGLDrv"))
17 Ветка препроцессора — #if USE_ANDROID_AUDIO
18   Вызывает FModuleManager::Get().LoadModule(TEXT("AndroidAudio"))
19   Вызывает FModuleManager::Get().LoadModule(TEXT("AudioMixerAndroid"))
```

<a id="sym-1170103"></a>

## FAndroidApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 23 · function

```
class:FFeedbackContext * FAndroidApplicationMisc::GetFeedbackContext()
```

AST · строки 23–27

```
25 Объявляет — static FAndroidFeedbackContext Singleton;
26 Возвращает &Singleton
```

<a id="sym-1170104"></a>

## FAndroidApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 29 · function

```
class:FOutputDeviceError * FAndroidApplicationMisc::GetErrorOutputDevice()
```

AST · строки 29–33

```
31 Объявляет — static FAndroidErrorOutputDevice Singleton;
32 Возвращает &Singleton
```

<a id="sym-1170105"></a>

## FAndroidApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 36 · function

```
GenericApplication * FAndroidApplicationMisc::CreateApplication()
```

Возвращает результат FAndroidApplication::CreateAndroidApplication без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FAndroidApplication::CreateAndroidApplication()
```

<a id="sym-1170106"></a>

## FAndroidApplicationMisc::RequestMinimize

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 41 · function

```
void FAndroidApplicationMisc::RequestMinimize()
```

AST · строки 41–47

```
43 Ветка препроцессора — #if USE_ANDROID_JNI
44   Объявляет — extern void AndroidThunkCpp_Minimize();
45   Вызывает AndroidThunkCpp_Minimize()
```

<a id="sym-1170107"></a>

## FAndroidApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 49 · function

```
bool FAndroidApplicationMisc::IsScreensaverEnabled()
```

AST · строки 49–57

```
51 Ветка препроцессора — #if USE_ANDROID_JNI
52   Объявляет — extern bool AndroidThunkCpp_IsScreensaverEnabled();
53   Возвращает AndroidThunkCpp_IsScreensaverEnabled()
54   Ветка препроцессора — #else
55     Возвращает false
```

<a id="sym-1170108"></a>

## FAndroidApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 59 · function

```
bool FAndroidApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

AST · строки 59–79

```
61 Ветка препроцессора — #if USE_ANDROID_JNI
62   Объявляет — extern void AndroidThunkCpp_KeepScreenOn(bool Enable);
63   Выбор ветви — switch (Action)
65     Ветка EScreenSaverAction::Disable
67       Вызывает AndroidThunkCpp_KeepScreenOn(true)
68       Выходит из ближайшего цикла или switch — break;
70     Ветка EScreenSaverAction::Enable
72       Вызывает AndroidThunkCpp_KeepScreenOn(false)
73       Выходит из ближайшего цикла или switch — break;
75   Возвращает true
76   Ветка препроцессора — #else
77     Возвращает false
```

<a id="sym-1170109"></a>

## FAndroidApplicationMisc::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 81 · function

```
void FAndroidApplicationMisc::SetGamepadsAllowed(bool bAllowed)
```

AST · строки 81–87

```
83 Если (FAndroidInputInterface* InputInterface = (FAndroidInputInterface*)FAndroidApplication::Get()->GetInputInterface())
85   Вызывает InputInterface->SetGamepadsAllowed(bAllowed)
```

<a id="sym-1170110"></a>

## FAndroidApplicationMisc::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 90 · function

```
void FAndroidApplicationMisc::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

AST · строки 90–96

```
92 Если (FAndroidInputInterface* InputInterface = (FAndroidInputInterface*)FAndroidApplication::Get()->GetInputInterface())
94   Вызывает InputInterface->SetGamepadsBlockDeviceFeedback(bBlock)
```

<a id="sym-1170111"></a>

## FAndroidApplicationMisc::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 98 · function

```
void FAndroidApplicationMisc::ResetGamepadAssignments()
```

Передаёт управление FAndroidInputInterface::ResetGamepadAssignments без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает FAndroidInputInterface::ResetGamepadAssignments()
```

<a id="sym-1170112"></a>

## FAndroidApplicationMisc::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 103 · function

```
void FAndroidApplicationMisc::ResetGamepadAssignmentToController(int32 ControllerId)
```

Передаёт управление FAndroidInputInterface::ResetGamepadAssignmentToController с аргументами ControllerId. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает FAndroidInputInterface::ResetGamepadAssignmentToController(ControllerId)
```

<a id="sym-1170113"></a>

## FAndroidApplicationMisc::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 108 · function

```
bool FAndroidApplicationMisc::IsControllerAssignedToGamepad(int32 ControllerId)
```

Возвращает результат FAndroidInputInterface::IsControllerAssignedToGamepad с аргументами ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FAndroidInputInterface::IsControllerAssignedToGamepad(ControllerId)
```

<a id="sym-1170114"></a>

## FAndroidApplicationMisc::GetGamepadControllerName

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 113 · function

```
FString FAndroidApplicationMisc::GetGamepadControllerName(int32 ControllerId)
```

AST · строки 113–116

```
115 Возвращает (FAndroidInputInterface::GetGamepadControllerName(ControllerId).ToString())
```

<a id="sym-1170115"></a>

## AndroidThunkCpp_ClipboardCopy

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 118 · prototype

```
void AndroidThunkCpp_ClipboardCopy(const FString & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170116"></a>

## FAndroidApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 119 · function

```
void FAndroidApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

AST · строки 119–124

```
121 Ветка препроцессора — #if USE_ANDROID_JNI
122   Вызывает AndroidThunkCpp_ClipboardCopy(Str)
```

<a id="sym-1170117"></a>

## AndroidThunkCpp_ClipboardPaste

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 126 · prototype

```
FString AndroidThunkCpp_ClipboardPaste()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170118"></a>

## FAndroidApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 127 · function

```
void FAndroidApplicationMisc::ClipboardPaste(class FString & Result)
```

AST · строки 127–132

```
129 Ветка препроцессора — #if USE_ANDROID_JNI
130   Записывает в Result значение AndroidThunkCpp_ClipboardPaste()
```

<a id="sym-1170119"></a>

## FAndroidApplicationMisc::EnableMotionData

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 135 · function

```
void FAndroidApplicationMisc::EnableMotionData(bool bEnable)
```

AST · строки 135–141

```
137 Ветка препроцессора — #if USE_ANDROID_JNI
138   Объявляет — extern void AndroidThunkCpp_EnableMotion(bool bEnable);
139   Вызывает AndroidThunkCpp_EnableMotion(bEnable)
```

<a id="sym-1170120"></a>

## FScreenDensity::FScreenDensity

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 149 · function

```
FScreenDensity::FScreenDensity()
```

AST · строки 149–154

```
150 Инициализирует — : Model() , IsRegex(false) , Density(0)
153 Пустое тело функции.
```

<a id="sym-1170121"></a>

## FScreenDensity::InitFromString

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 156 · function

```
bool FScreenDensity::InitFromString(const FString & InSourceString)
```

AST · строки 156–169

```
158 Записывает в Model значение TEXT("")
159 Записывает в Density значение 0
160 Записывает в IsRegex значение false
163 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("Model="), Model) && FParse::Value(*InSourceString, TEXT("Density="), Density);
166 Вызывает FParse::Bool(*InSourceString, TEXT("IsRegex="), IsRegex)
168 Возвращает bSuccessful
```

<a id="sym-1170122"></a>

## FScreenDensity::IsMatch

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 171 · function

```
bool FScreenDensity::IsMatch(const FString & InDeviceModel) const
```

AST · строки 171–184

```
173 Если ( IsRegex )
175   Объявляет — const FRegexPattern RegexPattern(Model);
176   Объявляет — FRegexMatcher RegexMatcher(RegexPattern, InDeviceModel);
178   Возвращает RegexMatcher.FindNext()
180 Иначе
182   Возвращает Model == InDeviceModel
```

<a id="sym-1170123"></a>

## GetWindowUpscaleFactor

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 187 · function

```
float GetWindowUpscaleFactor()
```

AST · строки 187–200

```
192 Объявляет — int32_t SurfaceWidth, SurfaceHeight;
193 Вызывает FAndroidWindow::CalculateSurfaceSize(SurfaceWidth, SurfaceHeight)
195 Объявляет — FPlatformRect ScreenRect = FAndroidWindow::GetScreenRect();
197 Объявляет — const float CalculatedScaleFactor = (float)(FVector2D(ScreenRect.Right - ScreenRect.Left, ScreenRect.Bottom - ScreenRect.Top).Size() / FVector2D(SurfaceWidth, SurfaceHeight).Size());
199 Возвращает CalculatedScaleFactor
```

<a id="sym-1170124"></a>

## FAndroidApplicationMisc::ComputePhysicalScreenDensity

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 202 · function

```
EScreenPhysicalAccuracy FAndroidApplicationMisc::ComputePhysicalScreenDensity(int32 & OutScreenDensity)
```

AST · строки 202–235

```
204 Объявляет — FString MyDeviceModel = FPlatformMisc::GetDeviceModel();
206 Объявляет — TArray<FString> DeviceStrings;
207 Вызывает GConfig->GetArray(TEXT("DeviceScreenDensity"), TEXT("Devices"), DeviceStrings, GEngineIni)
209 Объявляет — TArray<FScreenDensity> Devices;
210 Перебор — for ( const FString& DeviceString : DeviceStrings )
212   Объявляет — FScreenDensity DensityEntry;
213   Если ( DensityEntry.InitFromString(DeviceString) )
215     Вызывает Devices.Add(DensityEntry)
219 Перебор — for ( const FScreenDensity& Device : Devices )
221   Если ( Device.IsMatch(MyDeviceModel) )
223     Записывает в OutScreenDensity значение (int32)((float)Device.Density * GetWindowUpscaleFactor())
224     Возвращает EScreenPhysicalAccuracy::Truth
228 Ветка препроцессора — #if USE_ANDROID_JNI
229   Объявляет — const EScreenPhysicalAccuracy Accuracy = GetNativePhysicalScreenDensity(OutScreenDensity);
230   Записывает в OutScreenDensity значение (int32)((float)OutScreenDensity * GetWindowUpscaleFactor())
231   Возвращает Accuracy
232   Ветка препроцессора — #else
233     Возвращает EScreenPhysicalAccuracy::Unknown
```

<a id="sym-1170125"></a>

## FAndroidApplicationMisc::ComputePhysicalScreenDimensions

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 237 · function

```
EScreenPhysicalAccuracy FAndroidApplicationMisc::ComputePhysicalScreenDimensions(FVector2f & OutScreenDimensions,float & OutScreenSize)
```

AST · строки 237–264

```
239 Объявляет — FIntVector2 NativeScreenResolution;
240 Вызывает GetNativePhysicalScreenResolution(NativeScreenResolution)
242 Объявляет — int32 ScreenDensity;
243 Объявляет — const EScreenPhysicalAccuracy Accuracy = GetNativePhysicalScreenDensity(ScreenDensity);
245 Если (ScreenDensity <= 0 || Accuracy == EScreenPhysicalAccuracy::Unknown)
247   Вызывает UE_LOGF(LogAndroid, Warning, "ComputePhysicalScreenDimensions : Incorrect ScreenDensity or Unknown ScreenPhysicalAccuracy. ScreenDensity: %d, Accuracy: %d", ScreenDensity, EnumToUnderlyingType(Accuracy))
251   Возвращает Accuracy
254 Записывает в OutScreenDimensions значение FVector2f(NativeScreenResolution) / (float)ScreenDensity
255 Записывает в OutScreenSize значение OutScreenDimensions.Size()
257 Вызывает UE_LOGF(LogAndroid, Display, "ComputePhysicalScreenDimensions : NativeScreenResolution: %ls, ScreenDensity: %d, OutScreenDimensions (inches): %ls, OutScreenSize (inches): %f", *NativeScreenResolution.ToString(), ScreenDensity, *OutScreenDimensions.ToString(), OutScreenSize)
263 Возвращает Accuracy
```

<a id="sym-1170126"></a>

## FAndroidApplicationMisc::GetNativePhysicalScreenDensity

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 266 · function

```
EScreenPhysicalAccuracy FAndroidApplicationMisc::GetNativePhysicalScreenDensity(int32 & OutScreenDensity)
```

AST · строки 266–289

```
268 Ветка препроцессора — #if USE_ANDROID_JNI
269   Объявляет — extern FString AndroidThunkCpp_GetMetaDataString(const FString& Key);
270   Объявляет — FString DPIStrings = AndroidThunkCpp_GetMetaDataString(TEXT("unreal.displaymetrics.dpi"));
271   Объявляет — TArray<FString> DPIValues;
272   Вызывает DPIStrings.ParseIntoArray(DPIValues, TEXT(","))
274   Объявляет — float xdpi, ydpi;
275   Вызывает LexFromString(xdpi, *DPIValues[0])
276   Вызывает LexFromString(ydpi, *DPIValues[1])
278   Записывает в OutScreenDensity значение (int32)(( xdpi + ydpi ) / 2.0f)
280   Если ( OutScreenDensity <= 0 || OutScreenDensity > 2000 )
282     Возвращает EScreenPhysicalAccuracy::Unknown
285   Возвращает EScreenPhysicalAccuracy::Approximation
286   Ветка препроцессора — #else
287     Возвращает EScreenPhysicalAccuracy::Unknown
```

<a id="sym-1170127"></a>

## FAndroidApplicationMisc::GetNativePhysicalScreenResolution

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformApplicationMisc.cpp, строка 291 · function

```
void FAndroidApplicationMisc::GetNativePhysicalScreenResolution(FIntVector2 & OutScreenResolution)
```

AST · строки 291–307

```
293 Ветка препроцессора — #if USE_ANDROID_JNI
294   Объявляет — extern FString AndroidThunkCpp_GetMetaDataString(const FString& Key);
295   Объявляет — FString DisplayString = AndroidThunkCpp_GetMetaDataString(FString("unreal.display"));
296   Объявляет — TArray<FString> DisplayValues;
297   Вызывает DisplayString.ParseIntoArray(DisplayValues, TEXT(";"))
299   Объявляет — FString WidthString = DisplayValues[DisplayValues.IndexOfByKey(TEXT("realWidth")) + 1];
300   Объявляет — FString HeightString = DisplayValues[DisplayValues.IndexOfByKey(TEXT("realHeight")) + 1];
302   Объявляет — int Width = FCString::Atoi(*WidthString);
303   Объявляет — int Height = FCString::Atoi(*HeightString);
305   Записывает в OutScreenResolution значение FIntVector2(Width, Height)
```

<a id="sym-1170128"></a>

## FAndroidPlatformRHIFramePacer::Init

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformFramePacer.cpp, строка 77 · function

```
void FAndroidPlatformRHIFramePacer::Init(IAndroidFramePacer * InFramePacer)
```

AST · строки 77–88

```
79 Объявляет — TArray<int32> RefreshRates = FAndroidMisc::GetSupportedNativeDisplayRefreshRates();
80 Объявляет — FString RefreshRatesString;
81 Перебор — for (int32 Rate : RefreshRates)
83   Обновляет RefreshRatesString операцией += с FString::Printf(TEXT("%d "), Rate)
85 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Device supports the following refresh rates %s\n"), *RefreshRatesString)
86 Записывает в FramePacer значение InFramePacer
87 Вызывает FramePacer->Init()
```

<a id="sym-1170129"></a>

## FAndroidPlatformRHIFramePacer::IsEnabled

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformFramePacer.cpp, строка 90 · function

```
bool FAndroidPlatformRHIFramePacer::IsEnabled()
```

Результат определяет оператор != для левого операнда FramePacer и правого операнда nullptr.

AST · строки 90–93

```
92 Возвращает FramePacer != nullptr
```

<a id="sym-1170130"></a>

## FAndroidPlatformRHIFramePacer::GetFramePace

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformFramePacer.cpp, строка 95 · function

```
int32 FAndroidPlatformRHIFramePacer::GetFramePace()
```

AST · строки 95–105

```
97 Если (InternalFramePace == 0)
100   Объявляет — int32 SyncIntervalFramePace = FGenericPlatformRHIFramePacer::GetFramePaceFromSyncInterval();
101   Записывает в InternalFramePace значение SyncIntervalFramePace
104 Возвращает InternalFramePace
```

<a id="sym-1170131"></a>

## FAndroidPlatformRHIFramePacer::SetFramePace

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformFramePacer.cpp, строка 107 · function

```
int32 FAndroidPlatformRHIFramePacer::SetFramePace(int32 InFramePace)
```

AST · строки 107–121

```
109 Объявляет — int32 NewFramePace = SupportsFramePace(InFramePace) ? InFramePace : 0;
112 Вызывает FGenericPlatformRHIFramePacer::SetFramePaceToSyncInterval(InFramePace)
115 Если (InternalFramePace != NewFramePace)
117   Записывает в InternalFramePace значение NewFramePace
120 Возвращает NewFramePace
```

<a id="sym-1170132"></a>

## FAndroidPlatformRHIFramePacer::GetLegacySyncInterval

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformFramePacer.cpp, строка 123 · function

```
int32 FAndroidPlatformRHIFramePacer::GetLegacySyncInterval()
```

Возвращает результат RHIGetSyncInterval без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает RHIGetSyncInterval()
```

<a id="sym-1170133"></a>

## FAndroidPlatformRHIFramePacer::Destroy

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformFramePacer.cpp, строка 128 · function

```
void FAndroidPlatformRHIFramePacer::Destroy()
```

AST · строки 128–135

```
130 Если (FramePacer != nullptr)
132   Операция — delete FramePacer
133   Записывает в FramePacer значение nullptr
```

<a id="sym-1170134"></a>

## FAndroidPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Private/Android/AndroidPlatformSurvey.cpp, строка 10 · function

```
bool FAndroidPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait)
```

AST · строки 10–36

```
12 Записывает в OutResults.OSBits значение 64
14 Вызывает FCString::Strcpy(OutResults.Platform, *(FAndroidMisc::GetDeviceMake() + TEXT("-") + FAndroidMisc::GetDeviceModel()))
15 Вызывает FCString::Strcpy(OutResults.OSVersion, *FAndroidMisc::GetAndroidVersion())
16 Вызывает FCString::Strcpy(OutResults.OSLanguage, *FPlatformMisc::GetDefaultLocale())
18 Вызывает FCString::Strcpy(OutResults.RenderingAPI, FAndroidMisc::ShouldUseVulkan() ? TEXT("Vulkan") : *FAndroidMisc::GetGLVersion())
19 Вызывает FCString::Strcpy(OutResults.RHIAdapter.AdapterName, *FAndroidMisc::GetGPUFamily())
22 Объявляет — int32 ScreenWidth, ScreenHeight;
23 Вызывает FAndroidWindow::CalculateSurfaceSize(ScreenWidth, ScreenHeight)
25 Записывает в OutResults.Displays[0].CurrentModeWidth значение ScreenWidth
26 Записывает в OutResults.Displays[0].CurrentModeHeight значение ScreenHeight
28 Записывает в OutResults.CPUCount значение FPlatformMisc::NumberOfCores()
32 Объявляет — FPlatformRect ViewSize = FAndroidWindow::GetScreenRect();
33 Записывает в OutResults.Displays[1].CurrentModeWidth значение ViewSize.Right - ViewSize.Left
34 Записывает в OutResults.Displays[1].CurrentModeHeight значение ViewSize.Bottom - ViewSize.Top
35 Возвращает true
```

<a id="sym-1170135"></a>

## FAndroidCachedWindowRectParams::operator ==

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 75 · function

```
bool FAndroidCachedWindowRectParams::operator ==(const FAndroidCachedWindowRectParams & Rhs) const
```

AST · строки 75–75

```
75 Возвращает FMemory::Memcmp(this, &Rhs, sizeof(Rhs)) == 0
```

<a id="sym-1170136"></a>

## FAndroidCachedWindowRectParams::operator !=

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 76 · function

```
bool FAndroidCachedWindowRectParams::operator !=(const FAndroidCachedWindowRectParams & Rhs) const
```

AST · строки 76–76

```
76 Возвращает FMemory::Memcmp(this, &Rhs, sizeof(Rhs)) != 0
```

<a id="sym-1170137"></a>

## GetCachedRect

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 84 · function

```
const FAndroidCachedWindowRectParams & GetCachedRect(bool bUseEventThreadWindow)
```

Выбирает возвращаемое выражение по условию bUseEventThreadWindow. При истинном условии вычисляется CachedWindowRect_EventThread, при ложном — CachedWindowRect.

Границы Ctags · строки 84–87

```
86 Возвращает bUseEventThreadWindow ? CachedWindowRect_EventThread : CachedWindowRect
```

<a id="sym-1170138"></a>

## ClearCachedWindowRects

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 89 · function

```
void ClearCachedWindowRects()
```

AST · строки 89–93

```
91 Записывает в CachedWindowRect значение FAndroidCachedWindowRectParams()
92 Записывает в CachedWindowRect_EventThread значение FAndroidCachedWindowRectParams()
```

<a id="sym-1170139"></a>

## FAndroidWindow::~FAndroidWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 103 · function

```
FAndroidWindow::~FAndroidWindow()
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-1170140"></a>

## FAndroidWindow::Make

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 108 · function

```
TSharedRef<FAndroidWindow> FAndroidWindow::Make()
```

AST · строки 108–125

```
110 Объявляет — TSharedRef<FAndroidWindow> Window = MakeShareable( new FAndroidWindow() );
111 Объявляет — int Num = FAndroidWindowManager::Get().AddWindow(Window);
113 Если ( Num == 1)
116   Объявляет — FNativeAccessor MyANativeAccessor = Window->GetANativeAccessor(true);
117   Объявляет — FAndroidWindowManager::FPendingWindowAccessor PendingAccessor = FAndroidWindowManager::GetPendingWindowAccessor();
119   Вызывает MyANativeAccessor.SetANativeWindow(PendingAccessor.GetPreviousANativeWindow())
120   Вызывает MyANativeAccessor.SetANativeWindow(PendingAccessor.GetANativeWindow())
121   Вызывает PendingAccessor.SetANativeWindow(nullptr)
124 Возвращает Window
```

<a id="sym-1170141"></a>

## FAndroidWindow::FAndroidWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 127 · function

```
FAndroidWindow::FAndroidWindow()
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-1170142"></a>

## FAndroidWindow::Destroy

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 131 · function

```
void FAndroidWindow::Destroy()
```

AST · строки 131–134

```
133 Вызывает FAndroidWindowManager::Get().RemoveWindow(SharedThis(this))
```

<a id="sym-1170143"></a>

## FAndroidWindow::Initialize

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 136 · function

```
void FAndroidWindow::Initialize(class FAndroidApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FAndroidWindow> & InParent,const bool bShowImmediately)
```

AST · строки 136–140

```
138 Записывает в OwningApplication значение Application
139 Записывает в Definition значение InDefinition
```

<a id="sym-1170144"></a>

## FAndroidWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 142 · function

```
bool FAndroidWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

AST · строки 142–152

```
144 Объявляет — FPlatformRect ScreenRect = GetScreenRect();
146 Записывает в X значение ScreenRect.Left
147 Записывает в Y значение ScreenRect.Top
148 Записывает в Width значение ScreenRect.Right - ScreenRect.Left
149 Записывает в Height значение ScreenRect.Bottom - ScreenRect.Top
151 Возвращает true
```

<a id="sym-1170145"></a>

## FAndroidWindow::SetOSWindowHandle

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 155 · function

```
void FAndroidWindow::SetOSWindowHandle(void * InWindow)
```

Передаёт управление check с аргументами InWindow == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 155–159

```
158 Вызывает check(InWindow == nullptr)
```

<a id="sym-1170146"></a>

## UE::Jni::FGameActivity::nativeSetWindowInfo

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 168 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetWindowInfo(JNIEnv * jenv,jobject thiz,jboolean bIsPortrait,jint DepthBufferPreference,jint PropagateAlpha)
```

Границы Ctags · строки 168–176

```
170 Вызывает ClearCachedWindowRects()
171 Записывает в GAndroidIsPortrait значение bIsPortrait == JNI_TRUE
172 Записывает в GAndroidDepthBufferPreference значение DepthBufferPreference
173 Записывает в GAndroidPropagateAlpha значение PropagateAlpha
174 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("App is running in %s\n"), GAndroidIsPortrait ? TEXT("Portrait") : TEXT("Landscape"))
175 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidPropagateAlpha =  %d\n"), GAndroidPropagateAlpha)
```

<a id="sym-1170147"></a>

## UE::Jni::FGameActivity::nativeSetSurfaceViewInfo

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 178 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetSurfaceViewInfo(JNIEnv * jenv,jobject thiz,jint width,jint height)
```

Границы Ctags · строки 178–189

```
180 Вызывает STANDALONE_DEBUG_LOG( TEXT("nativeSetSurfaceViewInfo prev[width=%d, height=%d] new[width=%d, height=%d]"), GSurfaceViewWidth, GSurfaceViewHeight, width, height)
182 Если (GAndroidWindowOverride != nullptr && (width != GSurfaceViewWidth || height != GSurfaceViewHeight))
184   Записывает в GSurfaceViewWidth значение width
185   Записывает в GSurfaceViewHeight значение height
186   Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_WINDOW_RESIZED, FAppEventData((ANativeWindow*)GAndroidWindowOverride))
187   Вызывает STANDALONE_DEBUG_LOG(TEXT("nativeSetSurfaceViewInfo width=%d and height=%d"), GSurfaceViewWidth, GSurfaceViewHeight)
```

<a id="sym-1170148"></a>

## UE::Jni::FGameActivity::nativeSetSafezoneInfo

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 191 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetSafezoneInfo(JNIEnv * jenv,jobject thiz,jboolean bIsPortrait,jfloat left,jfloat top,jfloat right,jfloat bottom)
```

Границы Ctags · строки 191–206

```
193 Объявляет — FVector4 NewSafezone(left, top, right, bottom);
194 Объявляет — FVector4& TargetSafezone = bIsPortrait ? GAndroidPortraitSafezone : GAndroidLandscapeSafezone;
195 Объявляет — bool SafezoneUpdated = TargetSafezone != NewSafezone || GAndroidLastSafezone != &TargetSafezone;
196 Записывает в GAndroidLastSafezone значение &TargetSafezone
197 Записывает в TargetSafezone значение NewSafezone
199 Ветка препроцессора — #if USE_ANDROID_EVENTS
200   Если ( SafezoneUpdated )
202     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_SAFE_ZONE_UPDATED)
205 Вызывает UE_LOGF(LogAndroid, Log, "nativeSetSafezoneInfo bIsPortrait=%d, left=%f, top=%f, right=%f, bottom=%f", bIsPortrait ? 1 : 0, left, top, right, bottom)
```

<a id="sym-1170149"></a>

## FAndroidWindow::IsPortraitOrientation

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 213 · function

```
bool FAndroidWindow::IsPortraitOrientation()
```

AST · строки 213–216

```
215 Возвращает GAndroidIsPortrait
```

<a id="sym-1170150"></a>

## FAndroidWindow::GetSafezone

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 218 · function

```
FVector4 FAndroidWindow::GetSafezone(bool bPortrait)
```

Выбирает возвращаемое выражение по условию bPortrait. При истинном условии вычисляется GAndroidPortraitSafezone, при ложном — GAndroidLandscapeSafezone.

AST · строки 218–221

```
220 Возвращает bPortrait ? GAndroidPortraitSafezone : GAndroidLandscapeSafezone
```

<a id="sym-1170151"></a>

## FAndroidWindow::GetDepthBufferPreference

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 223 · function

```
int32 FAndroidWindow::GetDepthBufferPreference()
```

AST · строки 223–226

```
225 Возвращает GAndroidDepthBufferPreference
```

<a id="sym-1170152"></a>

## FAndroidWindow::InvalidateCachedScreenRect

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 228 · function

```
void FAndroidWindow::InvalidateCachedScreenRect()
```

Передаёт управление ClearCachedWindowRects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает ClearCachedWindowRects()
```

<a id="sym-1170153"></a>

## FAndroidWindow::AcquireWindowRef

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 233 · function

```
void FAndroidWindow::AcquireWindowRef(ANativeWindow * InWindow)
```

AST · строки 233–271

```
235 Ветка препроцессора — #if USE_ANDROID_JNI
236   Ветка препроцессора — #if USE_ANDROID_STANDALONE
237     Вызывает STANDALONE_DEBUG_LOG(TEXT("AcquireWindowRef USE_ANDROID_JNI is enabled: InWindow=%p, GAcquiredWindow=%p, GAndroidWindowOverride=%p"), InWindow, GAcquiredWindow, GAndroidWindowOverride)
239     Если (InWindow == nullptr)
241       Вызывает UE_LOGF(LogAndroid, Log, "FAndroidWindow::AcquireWindowRef skipped because InWindow is null.")
242       Завершает вызов без значения
245     Если (GAcquiredWindow == InWindow)
247       Вызывает STANDALONE_DEBUG_LOG(TEXT("AcquireWindowRef USE_ANDROID_JNI is enabled: %p and GAcquiredWindow == InWindow"), InWindow)
248       Завершает вызов без значения
251     Если (GAcquiredWindow != nullptr)
253       Вызывает STANDALONE_DEBUG_LOG(TEXT("AcquireWindowRef USE_ANDROID_JNI is enabled: %p and GAcquiredWindow != nullptr"), InWindow)
255       Вызывает ReleaseWindowRef(GAcquiredWindow)
258     Вызывает check(GAcquiredWindow == NULL)
259     Вызывает STANDALONE_DEBUG_LOG(TEXT("AcquireWindowRef USE_ANDROID_JNI is enabled: %p and ANativeWindow_acquire"), InWindow)
264     Записывает в GAcquiredWindow значение InWindow
265     Вызывает STANDALONE_DEBUG_LOG(TEXT("FAndroidWindow::AcquireWindowRef GAcquiredWindow=%p, GAndroidWindowOverride=%p"), GAcquiredWindow, GAndroidWindowOverride)
268   Вызывает ANativeWindow_acquire(InWindow)
```

<a id="sym-1170154"></a>

## FAndroidWindow::ReleaseWindowRef

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 273 · function

```
void FAndroidWindow::ReleaseWindowRef(ANativeWindow * InWindow)
```

AST · строки 273–294

```
275 Ветка препроцессора — #if USE_ANDROID_JNI
276   Ветка препроцессора — #if USE_ANDROID_STANDALONE
277     Если (GAcquiredWindow == nullptr && InWindow == nullptr)
279       Вызывает STANDALONE_DEBUG_LOG(TEXT("ReleaseWindowRef skipped because GAcquiredWindow is null.  Window %p reference will not be released."), InWindow)
280       Завершает вызов без значения
283     Объявляет — ANativeWindow* ReleaseWindow = GAcquiredWindow;
284     Если (InWindow == nullptr || GAcquiredWindow == InWindow)
286       Записывает в InWindow значение GAcquiredWindow
287       Записывает в GAcquiredWindow значение nullptr
290     Вызывает STANDALONE_DEBUG_LOG(TEXT("ReleaseWindowRef using window: %p"), InWindow)
292   Вызывает ANativeWindow_release(InWindow)
```

<a id="sym-1170155"></a>

## FAndroidWindow::SetHardwareWindow_EventThread

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 296 · function

```
void FAndroidWindow::SetHardwareWindow_EventThread(void * InWindow)
```

AST · строки 296–313

```
298 Ветка препроцессора — #if USE_ANDROID_EVENTS
299   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("SetHardwareWindow_EventThread(USE_ANDROID_EVENTS) -> InWindow(%p), GAndroidWindowOverride(%p), IsInAndroidEventThread()=%d"), InWindow, GAndroidWindowOverride, IsInAndroidEventThread())
301   Вызывает check(IsInAndroidEventThread())
304 Ветка препроцессора — #if USE_ANDROID_STANDALONE
305   Если (GAndroidWindowOverride && InWindow != GAndroidWindowOverride)
307     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("SetHardwareWindow_EventThread(USE_ANDROID_STANDALONE) -> InWindow(%p) is not current GAndroidWindowOverride(%p)"), InWindow, GAndroidWindowOverride)
312 Записывает в NativeWindow значение InWindow
```

<a id="sym-1170156"></a>

## FAndroidWindow::GetHardwareWindow_EventThread

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 315 · function

```
void * FAndroidWindow::GetHardwareWindow_EventThread()
```

AST · строки 315–335

```
317 Ветка препроцессора — #if USE_ANDROID_STANDALONE
318   Объявляет — void* result = GAndroidWindowOverride != nullptr ? GAndroidWindowOverride : NativeWindow;
319   Если (result != nullptr)
321     Если (GAndroidWindowOverride != NativeWindow)
323       Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("GetHardwareWindow_EventThread GAndroidWindowOverride=%p, NativeWindow=%p"), GAndroidWindowOverride, NativeWindow)
325     Возвращает result
327   Иначе
330     Возвращает result
334 Возвращает NativeWindow
```

<a id="sym-1170157"></a>

## FAndroidWindow::WaitForWindowDimensions

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 337 · function

```
bool FAndroidWindow::WaitForWindowDimensions()
```

AST с фрагментами · строки 337–353

```
339 Цикл с условием — while (!bAreCachedNativeDimensionsValid)
341   Если (IsEngineExitRequested() #if USE_ANDROID_EVENTS || FAppEventManager::GetInstance()->WaitForEventInQueue(EAppEventState::APP_EVENT_STATE_ON_DESTROY, 0.0f) #endif )
348     Возвращает false
350   Вызывает FPlatformProcess::Sleep(0.001f)
352 Возвращает true
```

<a id="sym-1170158"></a>

## FAndroidWindow::SetWindowDimensions_EventThread

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 357 · function

```
void FAndroidWindow::SetWindowDimensions_EventThread(ANativeWindow * DimensionWindow)
```

AST · строки 357–375

```
359 Если (bAreCachedNativeDimensionsValid == false)
361   Ветка препроцессора — #if USE_ANDROID_JNI
362     Записывает в CachedNativeWindowWidth значение ANativeWindow_getWidth(DimensionWindow)
363     Записывает в CachedNativeWindowHeight значение ANativeWindow_getHeight(DimensionWindow)
364     Ветка препроцессора — #else
365       Объявляет — int32 ResWidth, ResHeight;
366       Если (FPlatformMisc::GetOverrideResolution(ResWidth, ResHeight))
368         Записывает в CachedNativeWindowWidth значение ResWidth
369         Записывает в CachedNativeWindowHeight значение ResHeight
372   Вызывает FPlatformMisc::MemoryBarrier()
373   Записывает в bAreCachedNativeDimensionsValid значение true
```

<a id="sym-1170159"></a>

## FAndroidWindow::EventManagerUpdateWindowDimensions

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 378 · function

```
void FAndroidWindow::EventManagerUpdateWindowDimensions(int32 Width,int32 Height)
```

AST · строки 378–403

```
380 Вызывает check(bAreCachedNativeDimensionsValid)
381 Вызывает check(Width >= 0 && Height >= 0)
383 Ветка препроцессора — #if USE_ANDROID_STANDALONE
384   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("FAndroidWindow::EventManagerUpdateWindowDimensions GAndroidWindowOverride=%p, Width=%d, Height=%d, GSurfaceViewWidth=%d, GSurfaceViewHeight=%d, CachedNativeWindowWidth=%d, CachedNativeWindowHeight=%d"), GAndroidWindowOverride, Width, Height, GSurfaceViewWidth, GSurfaceViewHeight, CachedNativeWindowWidth, CachedNativeWindowHeight)
387   Если (GAndroidWindowOverride && GSurfaceViewWidth > 0)
389     Записывает в Width значение GSurfaceViewWidth
390     Записывает в Height значение GSurfaceViewHeight
394 Объявляет — bool bChanged = CachedNativeWindowWidth != Width || CachedNativeWindowHeight != Height;
396 Записывает в CachedNativeWindowWidth значение Width
397 Записывает в CachedNativeWindowHeight значение Height
399 Если (bChanged)
401   Вызывает InvalidateCachedScreenRect()
```

<a id="sym-1170160"></a>

## FAndroidWindow::GetNativeWindowResolution

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 405 · function

```
bool FAndroidWindow::GetNativeWindowResolution(int32_t & OutWidth,int32_t & OutHeight) const
```

AST · строки 405–425

```
407 Ветка препроцессора — #if USE_ANDROID_JNI
409   Если (NativeWindow == nullptr)
409     Возвращает false
411   Объявляет — ANativeWindow* AndroidWindow = static_cast<ANativeWindow*>(NativeWindow);
413   Записывает в OutWidth значение ANativeWindow_getWidth(AndroidWindow)
414   Записывает в OutHeight значение ANativeWindow_getHeight(AndroidWindow)
416   Возвращает true
418   Ветка препроцессора — #else
422     Возвращает FPlatformMisc::GetOverrideResolution(OutWidth, OutHeight)
```

<a id="sym-1170161"></a>

## FAndroidWindow::WaitForHardwareWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 427 · function

```
void * FAndroidWindow::WaitForHardwareWindow()
```

AST · строки 427–455

```
441 Объявляет — void* WindowEventThread = GetHardwareWindow_EventThread();
442 Цикл с условием — while (WindowEventThread == nullptr)
444   Ветка препроцессора — #if USE_ANDROID_EVENTS
445     Если (IsEngineExitRequested() || FAppEventManager::GetInstance()->WaitForEventInQueue(EAppEventState::APP_EVENT_STATE_ON_DESTROY, 0.0f))
448       Возвращает nullptr
451   Вызывает FPlatformProcess::Sleep(0.001f)
452   Записывает в WindowEventThread значение GetHardwareWindow_EventThread()
454 Возвращает WindowEventThread
```

<a id="sym-1170162"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 458 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170163"></a>

## IsCachedRectValid

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 461 · function

```
bool IsCachedRectValid(bool bUseEventThreadWindow,const FAndroidCachedWindowRectParams & TestRect)
```

AST · строки 461–519

```
464 Вызывает check((TestRect.Window_EventThread != nullptr) == bUseEventThreadWindow)
466 Объявляет — const FAndroidCachedWindowRectParams& CachedRect = GetCachedRect(bUseEventThreadWindow);
468 Объявляет — bool bValidCache = true;
470 Если (CachedRect.ContentScaleFactor != TestRect.ContentScaleFactor)
472   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** RequestedContentScaleFactor different %f != %f, not using res cache (%d)"), TestRect.ContentScaleFactor, CachedWindowRect.ContentScaleFactor, (int32)bUseEventThreadWindow)
473   Записывает в bValidCache значение false
476 Если (CachedRect.MobileResX != TestRect.MobileResX)
478   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** RequestedMobileResX different %d != %d, not using res cache (%d)"), TestRect.MobileResX, CachedWindowRect.MobileResX, (int32)bUseEventThreadWindow)
479   Записывает в bValidCache значение false
482 Если (CachedRect.MobileResY != TestRect.MobileResY)
484   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** RequestedMobileResY different %d != %d, not using res cache (%d)"), TestRect.MobileResY, CachedWindowRect.MobileResY, (int32)bUseEventThreadWindow)
485   Записывает в bValidCache значение false
488 Если (CachedRect.Window_EventThread != TestRect.Window_EventThread)
490   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** Window different, not using res cache (%d)"), (int32)bUseEventThreadWindow)
491   Записывает в bValidCache значение false
494 Если (CachedRect.WindowDPI != TestRect.WindowDPI)
496   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** WindowDPI is %d, not using res cache (%d)"), TestRect.WindowDPI, (int32)bUseEventThreadWindow)
497   Записывает в bValidCache значение false
500 Если (CachedRect.SceneMaxDesiredPixelCount != TestRect.SceneMaxDesiredPixelCount)
502   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** SceneMaxDesiredPixelCount is %d, not using res cache (%d)"), TestRect.SceneMaxDesiredPixelCount, (int32)bUseEventThreadWindow)
503   Записывает в bValidCache значение false
506 Если (CachedRect.SceneMinDPI != TestRect.SceneMinDPI)
508   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** SceneMinDPI is %d, not using res cache (%d)"), TestRect.SceneMinDPI, (int32)bUseEventThreadWindow)
509   Записывает в bValidCache значение false
512 Если (CachedRect.WindowWidth <= 8)
514   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("***** WindowWidth is %d, not using res cache (%d)"), CachedRect.WindowWidth, (int32)bUseEventThreadWindow)
515   Записывает в bValidCache значение false
518 Возвращает bValidCache
```

<a id="sym-1170164"></a>

## CacheRect

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 521 · function

```
void CacheRect(bool bUseEventThreadWindow,const FAndroidCachedWindowRectParams & NewValues)
```

AST · строки 521–528

```
523 Вызывает check(NewValues.Window_EventThread != nullptr || !bUseEventThreadWindow)
525 Записывает в (bUseEventThreadWindow ? CachedWindowRect_EventThread : CachedWindowRect) значение NewValues
527 Вызывает UE_LOGF(LogAndroid, Log, "***** Cached WindowRect %d, %d (%d)", NewValues.WindowWidth, NewValues.WindowHeight, (int32)bUseEventThreadWindow)
```

<a id="sym-1170165"></a>

## GetAndroidDisplayInfoFromDPITargets

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 536 · prototype

```
FAndroidDisplayInfo GetAndroidDisplayInfoFromDPITargets(int32 TargetDPI,int32 SceneMaxDesiredPixelCount,int32 LowerLimit3DDPI)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170170)

<a id="sym-1170166"></a>

## FAndroidWindow::GetScreenRect

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 538 · function

```
FPlatformRect FAndroidWindow::GetScreenRect(bool bUseEventThreadWindow)
```

AST · строки 538–647

```
540 Объявляет — int32 OverrideResX, OverrideResY;
542 Если (FPlatformMisc::GetOverrideResolution(OverrideResX, OverrideResY))
544   Объявляет — FPlatformRect Rect;
545   Записывает в Rect.Left значение Rect.Top = 0
546   Записывает в Rect.Right значение OverrideResX
547   Записывает в Rect.Bottom значение OverrideResY
549   Возвращает Rect
553 Ветка препроцессора — #if !USE_ANDROID_JNI
555   Вызывает UE_LOGF(LogAndroid, Fatal, "FAndroidWindow::CalculateSurfaceSize currently expects non-JNI platforms to override resolution")
556   Возвращает FPlatformRect()
557   Ветка препроцессора — #else
559     Объявляет — static const bool bIsXRImmersiveHMDApp = AndroidThunkCpp_IsXRImmersiveHMDApplication();
562     Объявляет — static IConsoleVariable* CVarScale = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MobileContentScaleFactor"));
564     Объявляет — float RequestedContentScaleFactor = bIsXRImmersiveHMDApp ? 0.0f : CVarScale->GetFloat();
566     Объявляет — FString CmdLineCSF;
567     Если (FParse::Value(FCommandLine::Get(), TEXT("mcsf="), CmdLineCSF, false))
569       Записывает в RequestedContentScaleFactor значение FCString::Atof(*CmdLineCSF)
572     Объявляет — static IConsoleVariable* CVarResX = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResX"));
573     Объявляет — static IConsoleVariable* CVarResY = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResY"));
574     Объявляет — int32 RequestedResX = bIsXRImmersiveHMDApp ? 0 : CVarResX->GetInt();
575     Объявляет — int32 RequestedResY = bIsXRImmersiveHMDApp ? 0 : CVarResY->GetInt();
577     Объявляет — FString CmdLineMDRes;
578     Если (FParse::Value(FCommandLine::Get(), TEXT("mobileresx="), CmdLineMDRes, false))
580       Записывает в RequestedResX значение FCString::Atoi(*CmdLineMDRes)
582     Если (FParse::Value(FCommandLine::Get(), TEXT("mobileresy="), CmdLineMDRes, false))
584       Записывает в RequestedResY значение FCString::Atoi(*CmdLineMDRes)
588     Объявляет — ANativeWindow* Window = bUseEventThreadWindow ? (ANativeWindow*)FAndroidWindow::GetHardwareWindow_EventThread() : nullptr;
589     Объявляет — FAndroidCachedWindowRectParams CurrentParams;
590     Записывает в CurrentParams.ContentScaleFactor значение RequestedContentScaleFactor
591     Записывает в CurrentParams.MobileResX значение RequestedResX
592     Записывает в CurrentParams.MobileResY значение RequestedResY
593     Записывает в CurrentParams.Window_EventThread значение Window
594     Записывает в CurrentParams.WindowDPI значение GAndroidWindowDPI
595     Записывает в CurrentParams.SceneMinDPI значение FMath::Min(GAndroid3DSceneMinDPI, GAndroidWindowDPI)
596     Записывает в CurrentParams.SceneMaxDesiredPixelCount значение GAndroid3DSceneMaxDesiredPixelCount
598     Объявляет — bool bComputeRect = !IsCachedRectValid(bUseEventThreadWindow, CurrentParams);
599     Если (bComputeRect)
604       Объявляет — int32 ScreenWidth, ScreenHeight;
605       Вызывает CalculateSurfaceSize(ScreenWidth, ScreenHeight, bUseEventThreadWindow)
607       Объявляет — static auto* MobileHDRCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MobileHDR"));
608       Объявляет — const bool bMobileHDR = (MobileHDRCvar && MobileHDRCvar->GetValueOnAnyThread() == 1);
609       Вызывает UE_LOGF(LogAndroid, Log, "Mobile HDR: %ls", bMobileHDR ? TEXT("YES") : TEXT("no"))
611       Если (!bIsXRImmersiveHMDApp && (GAndroidWindowOverride == nullptr))
613         Если (CurrentParams.WindowDPI && RequestedResX == 0 && RequestedResY == 0)
615           Объявляет — FAndroidDisplayInfo Info = GetAndroidDisplayInfoFromDPITargets(CurrentParams.WindowDPI, CurrentParams.SceneMaxDesiredPixelCount, CurrentParams.SceneMinDPI);
616           Записывает в ScreenWidth значение Info.WindowDims.X
617           Записывает в ScreenHeight значение Info.WindowDims.Y
618           Если (IsInGameThread())
620             Объявляет — static IConsoleVariable* CVarSSP = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SecondaryScreenPercentage.GameViewport"));
621             Вызывает CVarSSP->Set((float)Info.SceneScaleFactor * 100.0f)
624         Иначе
626           Вызывает AndroidWindowUtils::ApplyContentScaleFactor(ScreenWidth, ScreenHeight)
631       Записывает в CurrentParams.WindowWidth значение ScreenWidth
632       Записывает в CurrentParams.WindowHeight значение ScreenHeight
633       Вызывает CacheRect(bUseEventThreadWindow, CurrentParams)
636     Объявляет — const FAndroidCachedWindowRectParams& CachedRect = GetCachedRect(bUseEventThreadWindow);
639     Объявляет — FPlatformRect ScreenRect;
640     Записывает в ScreenRect.Left значение 0
641     Записывает в ScreenRect.Top значение 0
642     Записывает в ScreenRect.Right значение CachedRect.WindowWidth
643     Записывает в ScreenRect.Bottom значение CachedRect.WindowHeight
645     Возвращает ScreenRect
```

<a id="sym-1170167"></a>

## FAndroidWindow::CalculateSurfaceSize

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 649 · function

```
void FAndroidWindow::CalculateSurfaceSize(int32_t & SurfaceWidth,int32_t & SurfaceHeight,bool bUseEventThreadWindow)
```

AST · строки 649–706

```
652 Если (FPlatformMisc::GetOverrideResolution(SurfaceWidth, SurfaceHeight))
654   Завершает вызов без значения
658 Ветка препроцессора — #if !USE_ANDROID_JNI
660   Вызывает UE_LOGF(LogAndroid, Fatal, "FAndroidWindow::CalculateSurfaceSize currently expects non-JNI platforms to override resolution")
662   Ветка препроцессора — #else
663     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("::CalculateSurfaceSize(USE_ANDROID_JNI) -> bUseEventThreadWindow=%d, GAndroidWindowOverride(%p), IsInAndroidEventThread()=%d"), bUseEventThreadWindow, GAndroidWindowOverride, IsInAndroidEventThread())
665     Если (bUseEventThreadWindow)
667       Вызывает check(IsInAndroidEventThread())
668       Объявляет — ANativeWindow* WindowEventThread = (ANativeWindow*)GetHardwareWindow_EventThread();
669       Вызывает check(WindowEventThread)
671       Записывает в SurfaceWidth значение (GSurfaceViewWidth > 0) ? GSurfaceViewWidth : ANativeWindow_getWidth(WindowEventThread)
672       Записывает в SurfaceHeight значение (GSurfaceViewHeight > 0) ? GSurfaceViewHeight : ANativeWindow_getHeight(WindowEventThread)
674     Иначе
676       Ветка препроцессора — #if !USE_ANDROID_STANDALONE
677         Вызывает FAndroidWindow::WaitForWindowDimensions()
679       Записывает в SurfaceWidth значение (GSurfaceViewWidth > 0) ? GSurfaceViewWidth : CachedNativeWindowWidth
680       Записывает в SurfaceHeight значение (GSurfaceViewHeight > 0) ? GSurfaceViewHeight : CachedNativeWindowHeight
683     Ветка препроцессора — #if !USE_ANDROID_STANDALONE
685       Если ((GAndroidIsPortrait && SurfaceWidth > SurfaceHeight) || (!GAndroidIsPortrait && SurfaceWidth < SurfaceHeight))
688         Вызывает Swap(SurfaceWidth, SurfaceHeight)
695     Ветка препроцессора — #if USE_ANDROID_STANDALONE
696       Объявляет — const int DividableBy = 1;
697       Ветка препроцессора — #else
699         Объявляет — static const bool bIsXRImmersiveHMDApp = AndroidThunkCpp_IsXRImmersiveHMDApplication();
700         Объявляет — const int DividableBy = bIsXRImmersiveHMDApp ? 1 : 8;
703     Записывает в SurfaceWidth значение (SurfaceWidth / DividableBy) * DividableBy
704     Записывает в SurfaceHeight значение (SurfaceHeight / DividableBy) * DividableBy
```

<a id="sym-1170168"></a>

## FAndroidWindow::OnWindowOrientationChanged

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 708 · function

```
bool FAndroidWindow::OnWindowOrientationChanged(EDeviceScreenOrientation DeviceScreenOrientation)
```

AST · строки 708–719

```
710 Если (GDeviceScreenOrientation != DeviceScreenOrientation)
712   Записывает в GDeviceScreenOrientation значение DeviceScreenOrientation
713   Объявляет — bool bIsPortrait = GDeviceScreenOrientation == EDeviceScreenOrientation::Portrait || GDeviceScreenOrientation == EDeviceScreenOrientation::PortraitUpsideDown;
714   Вызывает UE_LOGF(LogAndroid, Log, "Window orientation changed: %ls, GDeviceScreenOrientation=%d", bIsPortrait ? TEXT("Portrait") : TEXT("Landscape"), EnumToUnderlyingType(GDeviceScreenOrientation))
715   Записывает в GAndroidIsPortrait значение bIsPortrait
716   Возвращает true
718 Возвращает false
```

<a id="sym-1170169"></a>

## AndroidThunkCpp_GetMetaDataString

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 721 · prototype

```
FString AndroidThunkCpp_GetMetaDataString(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170170"></a>

## GetAndroidDisplayInfoFromDPITargets

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 724 · function

```
FAndroidDisplayInfo GetAndroidDisplayInfoFromDPITargets(int32 TargetDPI,int32 SceneMaxDesiredPixelCount,int32 LowerLimit3DDPI)
```

AST · строки 724–839

```
726 Объявляет — auto StringToMap = [](const FString& str) { TMap<FString, FString> mapret; TArray<FString> OutArray; str.ParseIntoArray(OutArray, TEXT(";")); if (OutArray.Num() % 2 == 0) { for (int i = 0; i < OutArray.Num(); i += 2) { mapret.Add(OutArray[i], OutArray[i + 1]); } } return mapret; };
741 Объявляет — FString JNIMetrics = AndroidThunkCpp_GetMetaDataString(FString("unreal.displaymetrics.metrics"));
742 Объявляет — FString JNIDisplay = AndroidThunkCpp_GetMetaDataString(FString("unreal.display"));
744 Объявляет — TMap<FString, FString> metricsParams = StringToMap(JNIMetrics);
745 Объявляет — TMap<FString, FString> displayParams = StringToMap(JNIDisplay);
746 Объявляет — static const FString DensityDpiKey("densityDpi");
747 Объявляет — static const FString xDpiKey("xdpi");
748 Объявляет — static const FString yDpiKey("ydpi");
749 Объявляет — static const FString WidthPixelsKey("realWidth");
750 Объявляет — static const FString HeightPixelsKey("realHeight");
752 Объявляет — int32 DensityDPI = metricsParams.Contains(TEXT("densityDpi")) ? FCString::Atoi(*metricsParams.FindChecked(DensityDpiKey)) : 0;
753 Объявляет — int32 xdpi = metricsParams.Contains(TEXT("xdpi")) ? FCString::Atoi(*metricsParams.FindChecked(xDpiKey)) : 0;
754 Объявляет — int32 ydpi = metricsParams.Contains(TEXT("ydpi")) ? FCString::Atoi(*metricsParams.FindChecked(yDpiKey)) : 0;
755 Объявляет — int32 avgdpi = (xdpi + ydpi) / 2;
757 Вызывает UE_LOGF(LogAndroid, Display, "AndroidDisplayInfoFromDPITargets : DPI info: DensityDPI %d, dpi %d, xdpi %d, ydpi %d", DensityDPI, avgdpi, xdpi, ydpi)
759 Объявляет — int32 NativeScreenDensityDPI;
760 Выбор ветви — switch (GAndroidWindowDPIQueryMethod)
762   Ветка 1
764     Записывает в NativeScreenDensityDPI значение DensityDPI
765     Выходит из ближайшего цикла или switch — break;
767   Ветка 0
768   Ветка default
770     Записывает в NativeScreenDensityDPI значение avgdpi
771     Выходит из ближайшего цикла или switch — break;
775 Объявляет — FIntVector2 NativeScreenPixelDims( displayParams.Contains(WidthPixelsKey) ? FCString::Atoi(*displayParams.FindChecked(WidthPixelsKey)) : 0 , displayParams.Contains(HeightPixelsKey) ? FCString::Atoi(*displayParams.FindChecked(HeightPixelsKey)) : 0 );
780 Объявляет — FAndroidDisplayInfo Info;
781 Записывает в Info.SceneScaleFactor значение 1.0f
784 Объявляет — const float ApproxSystemToDesiredDPIScale = FMath::Min((float)TargetDPI / (float)NativeScreenDensityDPI, 1.0f);
785 Записывает в Info.WindowDims значение FIntVector2((int32)FMath::RoundFromZero((float)NativeScreenPixelDims.X * ApproxSystemToDesiredDPIScale), (int32)FMath::RoundFromZero((float)NativeScreenPixelDims.Y * ApproxSystemToDesiredDPIScale))
786 Объявляет — FIntVector2 Sanitized = AndroidWindowUtils::SanitizeAndroidScreenSize(MoveTemp(NativeScreenPixelDims), FIntVector2(Info.WindowDims));
790 Записывает в Info.WindowDims значение Sanitized
793 Вызывает UE_LOGF(LogAndroid, Display, "AndroidDisplayInfoFromDPITargets : Native screen dpi %d, res %d x %d", NativeScreenDensityDPI, NativeScreenPixelDims.X, NativeScreenPixelDims.Y)
794 Вызывает UE_CLOG(TargetDPI <= NativeScreenDensityDPI, LogAndroid, Display, TEXT("AndroidDisplayInfoFromDPITargets : New DPI target %d, window dims %d, %d"), TargetDPI, Info.WindowDims.X, Info.WindowDims.Y)
795 Вызывает UE_CLOGF(TargetDPI > NativeScreenDensityDPI, LogAndroid, Display, "AndroidDisplayInfoFromDPITargets : TargetDPI too high, using native screen DPI %d, window dims %d, %d", NativeScreenDensityDPI, Info.WindowDims.X, Info.WindowDims.Y)
796 Записывает в TargetDPI значение FMath::Min(TargetDPI, NativeScreenDensityDPI)
798 Вызывает UE_CLOG(NativeScreenDensityDPI<LowerLimit3DDPI, LogAndroid, Display, TEXT("AndroidDisplayInfoFromDPITargets : 3d scene lower limit is too high (%d) for a native screen, clamping lower limit to DPI %d"), LowerLimit3DDPI, NativeScreenDensityDPI)
799 Записывает в LowerLimit3DDPI значение FMath::Min(LowerLimit3DDPI, NativeScreenDensityDPI)
801 Объявляет — int DesiredPixelCount = Info.WindowDims.X * Info.WindowDims.Y;
802 Если (SceneMaxDesiredPixelCount && DesiredPixelCount > SceneMaxDesiredPixelCount)
805   Записывает в Info.SceneScaleFactor значение FMath::Sqrt((float)SceneMaxDesiredPixelCount / (float)DesiredPixelCount)
806   Вызывает UE_LOGF(LogAndroid, Warning, "AndroidDisplayInfoFromDPITargets : DPI %d has a %d pixels, this exceeds the pixels limit of %d by %d%%. 3d scene target is reduced to %d x %d", TargetDPI, DesiredPixelCount, SceneMaxDesiredPixelCount, (uint32)(((float)DesiredPixelCount/(float)SceneMaxDesiredPixelCount)*100), (uint32)FMath::RoundFromZero((float)Info.WindowDims.X * Info.SceneScaleFactor), (uint32)FMath::RoundFromZero((float)Info.WindowDims.Y * Info.SceneScaleFactor) )
817 Если (LowerLimit3DDPI && (int32)((float)TargetDPI * Info.SceneScaleFactor) < LowerLimit3DDPI)
819   Объявляет — float DPILimitScale = (float)LowerLimit3DDPI / (float)TargetDPI;
821   Вызывает UE_LOGF(LogAndroid, Warning, "AndroidDisplayInfoFromDPITargets : 3d scene target of %d DPI is lower than specified limit of %d DPI, increasing scene target dims %dx%d -> %dx%d", (uint32)FMath::RoundFromZero((float)TargetDPI * Info.SceneScaleFactor), LowerLimit3DDPI, (uint32)FMath::RoundFromZero((float)Info.WindowDims.X * Info.SceneScaleFactor), (uint32)FMath::RoundFromZero((float)Info.WindowDims.Y * Info.SceneScaleFactor), (uint32)FMath::RoundFromZero((float)Info.WindowDims.X * DPILimitScale), (uint32)FMath::RoundFromZero((float)Info.WindowDims.Y * DPILimitScale) )
829   Записывает в Info.SceneScaleFactor значение (float)LowerLimit3DDPI / (float)TargetDPI
832 Если (SceneMaxDesiredPixelCount)
834   Объявляет — int FinalSceneTargetPixelCount = (int)((float)DesiredPixelCount * Info.SceneScaleFactor * Info.SceneScaleFactor);
835   Вызывает UE_LOGF(LogAndroid, Display, "AndroidDisplayInfoFromDPITargets : SceneTarget Pixel count %d%% of limit.", (uint32)(((float)FinalSceneTargetPixelCount / (float)SceneMaxDesiredPixelCount) * 100))
838 Возвращает Info
```

<a id="sym-1170171"></a>

## GetAndroidDisplayInfoFromDPITargets::__anonf225a4680102

Source/Runtime/ApplicationCore/Private/Android/AndroidWindow.cpp, строка 727 · function

```
GetAndroidDisplayInfoFromDPITargets::__anonf225a4680102(const FString& str)
```

Лямбда AST · строки 727–739

```
726 Захват лямбды — []
728 Объявляет — TMap<FString, FString> mapret;
729 Объявляет — TArray<FString> OutArray;
730 Вызывает str.ParseIntoArray(OutArray, TEXT(";"))
731 Если (OutArray.Num() % 2 == 0)
733   Цикл — for (int i = 0; i < OutArray.Num(); i += 2)
735     Вызывает mapret.Add(OutArray[i], OutArray[i + 1])
738 Возвращает mapret
```

<a id="sym-1170172"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogAppleController)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170173"></a>

## __anon5eef33670111::ResolveSideIntensitySharpness

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 33 · function

```
void __anon5eef33670111::ResolveSideIntensitySharpness(float Large,float Small,float & OutIntensity,float & OutSharpness)
```

AST · строки 33–39

```
35 Записывает в OutIntensity значение FMath::Clamp(FMath::Max(Large, Small), 0.0f, 1.0f)
37 Объявляет — const float Total = Large + Small;
38 Записывает в OutSharpness значение (Total > 0.0f) ? FMath::Clamp(Small / Total, 0.0f, 1.0f) : 0.0f
```

<a id="sym-1170174"></a>

## __anon5eef33670111::BuildContinuousHapticPattern

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 42 · function

```
__anon5eef33670111::BuildContinuousHapticPattern(float Intensity,float Sharpness)
```

AST с фрагментами · строки 42–67

```
44 Объявляет — CHHapticEventParameter* IntensityParam = [[[CHHapticEventParameter alloc] initWithParameterID:CHHapticEventParameterIDHapticIntensity value:Intensity] autorelease];
46 Объявляет — CHHapticEventParameter* SharpnessParam = [[[CHHapticEventParameter alloc] initWithParameterID:CHHapticEventParameterIDHapticSharpness value:Sharpness] autorelease];
49 Объявляет — CHHapticEvent* Event = [[[CHHapticEvent alloc] initWithEventType:CHHapticEventTypeHapticContinuous parameters:@[IntensityParam, SharpnessParam] relativeTime:0.0 duration:AppleControllerContinuousHapticDuration] autorelease];
55 Объявляет — NSError* PatternError = nil;
56 Объявляет — CHHapticPattern* Pattern = [[[CHHapticPattern alloc] initWithEvents:@[Event] parameters:@[] error:&PatternError] autorelease]; if (PatternError != nil) { UE_LOGF(LogAppleController, Warning, "Failed to build continuous haptic pattern: %ls", *FString([PatternError localizedDescription])); return nil; }
66 Возвращает Pattern
```

<a id="sym-1170175"></a>

## __anon5eef33670111::SendDynamicHapticParameters

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 70 · function

```
API_AVAILABLE (ios (14.0),macos (11.0),tvos (14.0))void __anon5eef33670111::SendDynamicHapticParameters(id<CHHapticPatternPlayer> Player,float Intensity,float Sharpness)
```

AST с фрагментами · строки 70–91

```
72 Если (Player == nil)
74   Завершает вызов без значения
76 Объявляет — CHHapticDynamicParameter* IntensityParam = [[[CHHapticDynamicParameter alloc] initWithParameterID:CHHapticDynamicParameterIDHapticIntensityControl value:Intensity relativeTime:0.0] autorelease];
80 Объявляет — CHHapticDynamicParameter* SharpnessParam = [[[CHHapticDynamicParameter alloc] initWithParameterID:CHHapticDynamicParameterIDHapticSharpnessControl value:Sharpness relativeTime:0.0] autorelease];
85 Объявляет — NSError* SendError = nil;
86 Фрагмент с неоднозначным синтаксисом — [Player sendParameters:@[IntensityParam, SharpnessParam]
86 Операция — atTime:CHHapticTimeImmediate error:&SendError];
87 Если (SendError != nil)
89   Вызывает UE_LOGF(LogAppleController, Verbose, "sendParameters failed: %ls", *FString([SendError localizedDescription]))
```

<a id="sym-1170176"></a>

## FAppleControllerInterface::Create

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 96 · function

```
TSharedRef<FAppleControllerInterface> FAppleControllerInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 96–99

```
98 Возвращает MakeShareable( new FAppleControllerInterface( InMessageHandler ) )
```

<a id="sym-1170177"></a>

## FAppleControllerInterface::FAppleControllerInterface

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 101 · function

```
FAppleControllerInterface::FAppleControllerInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST с фрагментами · строки 101–177

```
102 Инициализирует — : MessageHandler( InMessageHandler ) , bAllowControllers(true)
105 Если (!IS_PROGRAM)
108   Вызывает FMemory::Memzero(Controllers, sizeof(Controllers))
109   Цикл — for (int32 ControllerIndex = 0; ControllerIndex < UE_ARRAY_COUNT(Controllers); ControllerIndex++)
111     Объявляет — FUserController& UserController = Controllers[ControllerIndex];
112     Записывает в UserController.PlayerIndex значение PlayerIndex::PlayerUnset
118     Цикл — for (int32 ActiveIndex = 0; ActiveIndex < MAX_CONTROLLER_CAPTURE_STATES; ActiveIndex++)
120       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::FaceButtonLeft)
121       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::FaceButtonBottom)
122       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::FaceButtonRight)
123       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::FaceButtonTop)
124       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftShoulder)
125       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::RightShoulder)
126       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftTriggerThreshold)
127       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::RightTriggerThreshold)
128       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::DPadUp)
129       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::DPadDown)
130       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::DPadRight)
131       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::DPadLeft)
132       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftThumb)
133       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::RightThumb)
134       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::SpecialRight)
135       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::SpecialLeft)
136       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftStickUp)
137       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftStickDown)
138       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftStickRight)
139       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftStickLeft)
140       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::RightAnalogX)
141       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::RightAnalogY)
142       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftAnalogX)
143       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftAnalogY)
144       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::RightTriggerAnalog)
145       Вызывает ControllerButtons[ActiveIndex][ControllerIndex].Add(FGamepadKeyNames::LeftTriggerAnalog)
149   Фрагмент с неоднозначным синтаксисом — for (GCController* Cont in [GCController controllers])
151   Вызывает HandleConnection(Cont)
154   Объявляет — NSNotificationCenter* notificationCenter = [NSNotificationCenter defaultCenter];
160   Вложенное определение — [notificationCenter addObserverForName:GCControllerDidDisconnectNotification object:nil queue:nil usingBlock:^(NSNotification* Notification)
170   Вызывает dispatch_async(dispatch_get_main_queue(), ^ { [GCController startWirelessControllerDiscoveryWithCompletionHandler:^{ }]; })
176 Записывает в HardwareDeviceIdentifier_DefaultGamepad значение TEXT("Gamepad")
```

<a id="sym-1170178"></a>

## FAppleControllerInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 179 · function

```
void FAppleControllerInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-1170179"></a>

## FAppleControllerInterface::SignalEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 184 · function

```
void FAppleControllerInterface::SignalEvent(EAppleControllerEventType InEventType,GCController * InController)
```

AST · строки 184–188

```
186 Объявляет — FScopeLock Lock(&DeferredEventCS);
187 Вызывает DeferredEvents.Add(FDeferredAppleControllerEvent(InEventType, InController))
```

<a id="sym-1170180"></a>

## FAppleControllerInterface::Tick

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 190 · function

```
void FAppleControllerInterface::Tick(float DeltaTime)
```

AST · строки 190–224

```
192 Объявляет — FScopeLock Lock(&DeferredEventCS);
194 Цикл — for(uint32_t Index = 0;Index < DeferredEvents.Num();++Index)
196   Объявляет — FDeferredAppleControllerEvent& Event = DeferredEvents[Index];
197   Выбор ветви — switch(Event.EventType)
199     Ветка EAppleControllerEventType::Connect
201       Вызывает HandleConnection(Event.Controller)
202       Выходит из ближайшего цикла или switch — break;
204     Ветка EAppleControllerEventType::Disconnect
206       Вызывает HandleDisconnect(Event.Controller)
207       Выходит из ближайшего цикла или switch — break;
209     Ветка EAppleControllerEventType::BecomeCurrent
211       Вызывает SetCurrentController(Event.Controller)
212       Выходит из ближайшего цикла или switch — break;
214     Ветка EAppleControllerEventType::Invalid
215     Ветка default
218       Выходит из ближайшего цикла или switch — break;
223 Вызывает DeferredEvents.Empty()
```

<a id="sym-1170181"></a>

## FAppleControllerInterface::SetControllerType

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 226 · function

```
void FAppleControllerInterface::SetControllerType(uint32 ControllerIndex)
```

Текст тела в диапазоне Ctags · строки 226–273

```
228 Строка реализации — GCController *Controller = Controllers[ControllerIndex].Controller;
230 Условие в исходнике — if ([Controller.productCategory isEqualToString:@"DualShock 4"])
233 Условие в исходнике — if ([Controller.extendedGamepad isKindOfClass:[GCDualShockGamepad class]])
235 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::DualShockGamepad;
237 Альтернативная ветвь — else
239 Строка реализации — UE_LOGF(LogAppleController, Warning, "DualShock4 detected, but invalid class");
240 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::ExtendedGamepad;
243 Альтернативная ветвь — else if ([Controller.productCategory isEqualToString:@"Xbox One"])
245 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::XboxGamepad;
247 Альтернативная ветвь — else if ([Controller.productCategory isEqualToString:@"DualSense"])
250 Условие в исходнике — if ([Controller.extendedGamepad isKindOfClass:[GCDualSenseGamepad class]])
252 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::DualSenseGamepad;
254 Альтернативная ветвь — else
256 Строка реализации — UE_LOGF(LogAppleController, Warning, "DualSense detected, but invalid class");
257 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::ExtendedGamepad;
260 Альтернативная ветвь — else if (Controller.extendedGamepad != nil)
262 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::ExtendedGamepad;
264 Альтернативная ветвь — else if (Controller.microGamepad != nil)
266 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::SiriRemote;
268 Альтернативная ветвь — else
270 Строка реализации — Controllers[ControllerIndex].ControllerType = ControllerType::Unassigned;
271 Строка реализации — UE_LOGF(LogAppleController, Warning, "Controller type is not recognized");
```

<a id="sym-1170182"></a>

## FAppleControllerInterface::GetControllerTypeName

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 275 · function

```
FName FAppleControllerInterface::GetControllerTypeName(const ControllerType InControllerType)
```

AST · строки 275–301

```
277 Объявляет — FName ControllerTypeName = UnassignedControllerTypeName;
278 Выбор ветви — switch (InControllerType)
280   Ветка ControllerType::SiriRemote
281     Записывает в ControllerTypeName значение SiriRemoteControllerTypeName
282     Выходит из ближайшего цикла или switch — break;
283   Ветка ControllerType::ExtendedGamepad
284     Записывает в ControllerTypeName значение ExtendedGamepadControllerTypeName
285     Выходит из ближайшего цикла или switch — break;
286   Ветка ControllerType::XboxGamepad
287     Записывает в ControllerTypeName значение XboxControllerTypeName
288     Выходит из ближайшего цикла или switch — break;
289   Ветка ControllerType::DualShockGamepad
290     Записывает в ControllerTypeName значение DualShockControllerTypeName
291     Выходит из ближайшего цикла или switch — break;
292   Ветка ControllerType::DualSenseGamepad
293     Записывает в ControllerTypeName значение DualSenseControllerTypeName
294     Выходит из ближайшего цикла или switch — break;
295   Ветка default
296     Вызывает UE_LOGF(LogAppleController, Warning, "[GetControllerTypeName] Controller type is not recognized")
297     Выходит из ближайшего цикла или switch — break;
300 Возвращает ControllerTypeName
```

<a id="sym-1170183"></a>

## FAppleControllerInterface::SetCurrentController

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 303 · function

```
void FAppleControllerInterface::SetCurrentController(GCController * Controller)
```

AST · строки 303–336

```
305 Объявляет — int32 ControllerIndex = 0;
306 Объявляет — PlayerIndex PreviousIndex = PlayerIndex::PlayerUnset;
308 Если (Controller == nil)
310   Завершает вызов без значения
313 Цикл — for (ControllerIndex = 0; ControllerIndex < UE_ARRAY_COUNT(Controllers); ControllerIndex++)
315   Если (Controllers[ControllerIndex].Controller == Controller)
317     Если (Controllers[ControllerIndex].PlayerIndex == PlayerIndex::PlayerOne)
320       Завершает вызов без значения
322     Записывает в PreviousIndex значение Controllers[ControllerIndex].PlayerIndex
323     Записывает в Controllers[ControllerIndex].PlayerIndex значение PlayerIndex::PlayerOne
327 Цикл — for (ControllerIndex = 0; ControllerIndex < UE_ARRAY_COUNT(Controllers); ControllerIndex++)
329   Если (Controllers[ControllerIndex].PlayerIndex == PlayerIndex::PlayerOne && Controllers[ControllerIndex].Controller != Controller)
333     Записывает в Controllers[ControllerIndex].PlayerIndex значение PreviousIndex
```

<a id="sym-1170184"></a>

## FAppleControllerInterface::CaptureControllerState

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 338 · function

```
void FAppleControllerInterface::CaptureControllerState(const GCController * Controller,uint32 ControllerIndex)
```

AST · строки 338–423

```
340 Если (!bAllowControllers || Controller == nil)
342   Завершает вызов без значения
345 Объявляет — GCController* Cont = Controllers[ControllerIndex].Controller;
346 Объявляет — TMap<FName, FControllerButton>& State = ControllerButtons[CurrentButtonIndex][ControllerIndex];
348 Выбор ветви — switch (Controllers[ControllerIndex].ControllerType)
350   Ветка ControllerType::ExtendedGamepad
351   Ветка ControllerType::DualShockGamepad
352   Ветка ControllerType::XboxGamepad
353   Ветка ControllerType::DualSenseGamepad
356     Объявляет — const GCExtendedGamepad* ExtendedGamepad = Cont.extendedGamepad;
357     Записывает в State[FGamepadKeyNames::FaceButtonLeft].bPressed значение ExtendedGamepad.buttonX.pressed
358     Записывает в State[FGamepadKeyNames::FaceButtonBottom].bPressed значение ExtendedGamepad.buttonA.pressed
359     Записывает в State[FGamepadKeyNames::FaceButtonRight].bPressed значение ExtendedGamepad.buttonB.pressed
360     Записывает в State[FGamepadKeyNames::FaceButtonTop].bPressed значение ExtendedGamepad.buttonY.pressed
361     Записывает в State[FGamepadKeyNames::LeftShoulder].bPressed значение ExtendedGamepad.leftShoulder.pressed
362     Записывает в State[FGamepadKeyNames::RightShoulder].bPressed значение ExtendedGamepad.rightShoulder.pressed
363     Записывает в State[FGamepadKeyNames::LeftTriggerThreshold].bPressed значение ExtendedGamepad.leftTrigger.pressed
364     Записывает в State[FGamepadKeyNames::RightTriggerThreshold].bPressed значение ExtendedGamepad.rightTrigger.pressed
365     Записывает в State[FGamepadKeyNames::DPadUp].bPressed значение ExtendedGamepad.dpad.up.pressed
366     Записывает в State[FGamepadKeyNames::DPadDown].bPressed значение ExtendedGamepad.dpad.down.pressed
367     Записывает в State[FGamepadKeyNames::DPadRight].bPressed значение ExtendedGamepad.dpad.right.pressed
368     Записывает в State[FGamepadKeyNames::DPadLeft].bPressed значение ExtendedGamepad.dpad.left.pressed
369     Записывает в State[FGamepadKeyNames::LeftThumb].bPressed значение ExtendedGamepad.leftThumbstickButton.pressed
370     Записывает в State[FGamepadKeyNames::RightThumb].bPressed значение ExtendedGamepad.rightThumbstickButton.pressed
371     Записывает в State[FGamepadKeyNames::SpecialRight].bPressed значение ExtendedGamepad.buttonMenu.pressed
374     Если (Controllers[ControllerIndex].ControllerType == ControllerType::DualSenseGamepad)
377       Записывает в State[FGamepadKeyNames::SpecialLeft].bPressed значение static_cast<GCDualShockGamepad*>(ExtendedGamepad).touchpadButton.pressed
379     Иначе
379       Если (Controllers[ControllerIndex].ControllerType == ControllerType::DualShockGamepad)
381         Записывает в State[FGamepadKeyNames::SpecialLeft].bPressed значение static_cast<GCDualShockGamepad*>(ExtendedGamepad).touchpadButton.pressed
383       Иначе
385         Записывает в State[FGamepadKeyNames::SpecialLeft].bPressed значение ExtendedGamepad.buttonOptions.pressed
389     Записывает в State[FGamepadKeyNames::LeftAnalogX].AxisValue значение ExtendedGamepad.leftThumbstick.xAxis.value
390     Записывает в State[FGamepadKeyNames::LeftAnalogY].AxisValue значение ExtendedGamepad.leftThumbstick.yAxis.value
391     Записывает в State[FGamepadKeyNames::RightAnalogX].AxisValue значение ExtendedGamepad.rightThumbstick.xAxis.value
392     Записывает в State[FGamepadKeyNames::RightAnalogY].AxisValue значение ExtendedGamepad.rightThumbstick.yAxis.value
393     Записывает в State[FGamepadKeyNames::RightTriggerAnalog].AxisValue значение ExtendedGamepad.rightTrigger.value
394     Записывает в State[FGamepadKeyNames::LeftTriggerAnalog].AxisValue значение ExtendedGamepad.leftTrigger.value
395     Выходит из ближайшего цикла или switch — break;
398   Ветка ControllerType::SiriRemote
400     Объявляет — const GCMicroGamepad* MicroGamepad = Cont.microGamepad;
401     Записывает в State[FGamepadKeyNames::FaceButtonLeft].bPressed значение MicroGamepad.buttonX.pressed
402     Записывает в State[FGamepadKeyNames::FaceButtonBottom].bPressed значение MicroGamepad.buttonA.pressed
403     Записывает в State[FGamepadKeyNames::DPadUp].bPressed значение MicroGamepad.dpad.up.pressed
404     Записывает в State[FGamepadKeyNames::DPadDown].bPressed значение MicroGamepad.dpad.down.pressed
405     Записывает в State[FGamepadKeyNames::DPadRight].bPressed значение MicroGamepad.dpad.right.pressed
406     Записывает в State[FGamepadKeyNames::DPadLeft].bPressed значение MicroGamepad.dpad.left.pressed
407     Записывает в State[FGamepadKeyNames::LeftStickUp].bPressed значение MicroGamepad.dpad.up.pressed
408     Записывает в State[FGamepadKeyNames::LeftStickDown].bPressed значение MicroGamepad.dpad.down.pressed
409     Записывает в State[FGamepadKeyNames::LeftStickRight].bPressed значение MicroGamepad.dpad.right.pressed
410     Записывает в State[FGamepadKeyNames::LeftStickLeft].bPressed значение MicroGamepad.dpad.left.pressed
411     Записывает в State[FGamepadKeyNames::SpecialRight].bPressed значение MicroGamepad.buttonMenu.pressed
414     Записывает в State[FGamepadKeyNames::LeftAnalogX].AxisValue значение MicroGamepad.dpad.xAxis.value
415     Записывает в State[FGamepadKeyNames::LeftAnalogY].AxisValue значение MicroGamepad.dpad.yAxis.value
416     Выходит из ближайшего цикла или switch — break;
419   Ветка default
420     Вызывает UE_LOG(LogAppleController, Warning, TEXT("UNSUPPORTED CONTROLLER"))
421     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170185"></a>

## FAppleControllerInterface::HandleConnection

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 425 · function

```
void FAppleControllerInterface::HandleConnection(GCController * Controller)
```

AST с фрагментами · строки 425–490

```
427 Если (!bAllowControllers || Controller == nil)
429   Завершает вызов без значения
432 Операция — static_assert(GCControllerPlayerIndex1 == 0 && GCControllerPlayerIndex4 == 3, "Apple changed the player index enums");
435 Объявляет — bool bFoundSlot = false;
436 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < UE_ARRAY_COUNT(Controllers); ControllerIndex++)
438   Если (Controllers[ControllerIndex].ControllerType != ControllerType::Unassigned)
440     Переходит к следующей итерации — continue;
443   Записывает в Controllers[ControllerIndex].PlayerIndex значение (PlayerIndex)ControllerIndex
444   Обновляет Controllers[ControllerIndex].Controller операцией = [Controller retain]; с Controllers[ControllerIndex].DefaultLightColor = FColor::Black
446   Если (@available(iOS 14.0, macOS 11.0, tvOS 14.0, *))
448     Если (Controller.light != nil)
450       Объявляет — const GCColor* CurrentLight = Controller.light.color;
451       Записывает в Controllers[ControllerIndex].DefaultLightColor значение FColor( (uint8)FMath::Clamp(CurrentLight.red * 255.0f, 0.0f, 255.0f), (uint8)FMath::Clamp(CurrentLight.green * 255.0f, 0.0f, 255.0f), (uint8)FMath::Clamp(CurrentLight.blue * 255.0f, 0.0f, 255.0f))
457   Вызывает SetControllerType(ControllerIndex)
460   Цикл — for (int32 ActiveIndex = 0; ActiveIndex < MAX_CONTROLLER_CAPTURE_STATES; ActiveIndex++)
462     Объявляет — TMap<FName, FControllerButton>& ButtonStates = ControllerButtons[ActiveIndex][ControllerIndex];
463     Перебор — for (TTuple<FName, FAppleControllerInterface::FControllerButton>& Pair : ButtonStates)
465       Вызывает Pair.Value.Reset()
469   Записывает в bFoundSlot значение true
471   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
472   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(Controllers[ControllerIndex].PlayerIndex);
473   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
474   Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(Controllers[ControllerIndex].PlayerIndex, OUT UserId, OUT DeviceId)
476   Объявляет — FInputDeviceDescriptor Desc;
477   Записывает в Desc.HardwareDeviceHandle значение DeviceId
478   Записывает в Desc.InputDeviceName значение GetControllerTypeName(Controllers[ControllerIndex].ControllerType)
479   Записывает в Desc.HardwareDeviceIdentifier значение FName(*HardwareDeviceIdentifier_DefaultGamepad)
480   Вызывает FInputDeviceRegistry::RegisterDevice(Desc)
482   Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, UserId, EInputDeviceConnectionState::Connected)
484   Вызывает UE_LOGF(LogAppleController, Log, "New %ls controller inserted, assigned to playerIndex %d", Controllers[ControllerIndex].ControllerType == ControllerType::SiriRemote ? TEXT("SiriRemote") : *FString(Controller.productCategory), Controllers[ControllerIndex].PlayerIndex)
487   Выходит из ближайшего цикла или switch — break;
489 Вызывает checkf(bFoundSlot, TEXT("Used a fifth controller somehow!"))
```

<a id="sym-1170186"></a>

## FAppleControllerInterface::HandleDisconnect

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 492 · function

```
void FAppleControllerInterface::HandleDisconnect(GCController * Controller)
```

AST с фрагментами · строки 492–556

```
495 Если (!bAllowControllers || Controller == nil)
497   Завершает вызов без значения
500 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < UE_ARRAY_COUNT(Controllers); ControllerIndex++)
502   Объявляет — FUserController& UserController = Controllers[ControllerIndex];
503   Если (UserController.Controller == Controller)
507     Вызывает UE_LOGF(LogAppleController, Log, "Controller for playerIndex %d, controller Index %d removed", UserController.PlayerIndex, ControllerIndex)
512     Объявляет — TMap<FName, FControllerButton>& CurrentButtons = ControllerButtons[CurrentButtonIndex][ControllerIndex];
513     Объявляет — TMap<FName, FControllerButton>& PrevButtons = ControllerButtons[PrevButtonIndex][ControllerIndex];
514     Перебор — for (auto& Pair : CurrentButtons)
516       Вызывает Pair.Value.Reset()
518       Объявляет — const FControllerButton* PrevButtonState = PrevButtons.Find(Pair.Key);
519       Если (Pair.Value.bPressed != PrevButtonState->bPressed)
521         Вызывает HandleButtonGamepad(Pair.Key, ControllerIndex)
523       Если (Pair.Value.AxisValue != PrevButtonState->AxisValue)
525         Вызывает HandleAnalogGamepad(Pair.Key, ControllerIndex)
528     Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::LeftStickLeft, FGamepadKeyNames::LeftStickRight, ControllerIndex)
529     Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::LeftStickDown, FGamepadKeyNames::LeftStickUp, ControllerIndex)
530     Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::RightStickLeft, FGamepadKeyNames::RightStickRight, ControllerIndex)
531     Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::RightStickDown, FGamepadKeyNames::RightStickUp, ControllerIndex)
534     Перебор — for (auto& Pair : PrevButtons)
536       Вызывает Pair.Value.Reset()
539     Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
540     Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(UserController.PlayerIndex);
541     Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
542     Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(UserController.PlayerIndex, OUT UserId, OUT DeviceId)
543     Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, UserId, EInputDeviceConnectionState::Disconnected)
546     Вызывает TearDownHapticsForController(UserController)
548     Фрагмент с неоднозначным синтаксисом — [UserController.Controller release]
548     Операция — ;
550     Вызывает FMemory::Memzero(&UserController, sizeof(Controllers[ControllerIndex]))
551     Записывает в UserController.PlayerIndex значение PlayerIndex::PlayerUnset
553     Завершает вызов без значения
```

<a id="sym-1170187"></a>

## FAppleControllerInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 558 · function

```
void FAppleControllerInterface::SendControllerEvents()
```

AST с фрагментами · строки 558–620

```
560 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { for(int32 i = 0
562 Операция — ;
562 Операция — i < UE_ARRAY_COUNT(Controllers)
562 Фрагмент с неоднозначным синтаксисом — ++i)
564 Объявляет — FUserController& Controller = Controllers[i];
567 Объявляет — GCController* ControllerImpl = Controller.Controller;
568 Если (Controller.PlayerIndex == PlayerIndex::PlayerUnset || ControllerImpl == nil)
570   Переходит к следующей итерации — continue;
573 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
574 Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(Controller.PlayerIndex);
575 Объявляет — FInputDeviceId DeviceId = DeviceMapper.GetPrimaryInputDeviceForUser(UserId);
580 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(nullptr, GetControllerTypeName(Controller.ControllerType), DeviceId.GetId(), HardwareDeviceIdentifier_DefaultGamepad);
582 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 ButtonIndex = PrevButtonIndex;
585 Записывает в PrevButtonIndex значение CurrentButtonIndex
586 Записывает в CurrentButtonIndex значение ButtonIndex
588 Вызывает CaptureControllerState(ControllerImpl, i)
590 Вызывает HandleButtonGamepad(FGamepadKeyNames::FaceButtonBottom, i)
591 Вызывает HandleButtonGamepad(FGamepadKeyNames::FaceButtonLeft, i)
592 Вызывает HandleButtonGamepad(FGamepadKeyNames::FaceButtonRight, i)
593 Вызывает HandleButtonGamepad(FGamepadKeyNames::FaceButtonTop, i)
594 Вызывает HandleButtonGamepad(FGamepadKeyNames::LeftShoulder, i)
595 Вызывает HandleButtonGamepad(FGamepadKeyNames::RightShoulder, i)
596 Вызывает HandleButtonGamepad(FGamepadKeyNames::LeftTriggerThreshold, i)
597 Вызывает HandleButtonGamepad(FGamepadKeyNames::RightTriggerThreshold, i)
598 Вызывает HandleButtonGamepad(FGamepadKeyNames::DPadUp, i)
599 Вызывает HandleButtonGamepad(FGamepadKeyNames::DPadDown, i)
600 Вызывает HandleButtonGamepad(FGamepadKeyNames::DPadRight, i)
601 Вызывает HandleButtonGamepad(FGamepadKeyNames::DPadLeft, i)
602 Вызывает HandleButtonGamepad(FGamepadKeyNames::SpecialRight, i)
603 Вызывает HandleButtonGamepad(FGamepadKeyNames::SpecialLeft, i)
605 Вызывает HandleAnalogGamepad(FGamepadKeyNames::LeftAnalogX, i)
606 Вызывает HandleAnalogGamepad(FGamepadKeyNames::LeftAnalogY, i)
607 Вызывает HandleAnalogGamepad(FGamepadKeyNames::RightAnalogX, i)
608 Вызывает HandleAnalogGamepad(FGamepadKeyNames::RightAnalogY, i)
609 Вызывает HandleAnalogGamepad(FGamepadKeyNames::RightTriggerAnalog, i)
610 Вызывает HandleAnalogGamepad(FGamepadKeyNames::LeftTriggerAnalog, i)
612 Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::LeftStickLeft, FGamepadKeyNames::LeftStickRight, i)
613 Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::LeftStickDown, FGamepadKeyNames::LeftStickUp, i)
614 Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::RightStickLeft, FGamepadKeyNames::RightStickRight, i)
615 Вызывает HandleVirtualButtonGamepad(FGamepadKeyNames::RightStickDown, FGamepadKeyNames::RightStickUp, i)
616 Вызывает HandleButtonGamepad(FGamepadKeyNames::LeftThumb, i)
617 Вызывает HandleButtonGamepad(FGamepadKeyNames::RightThumb, i)
```

<a id="sym-1170188"></a>

## FAppleControllerInterface::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 622 · function

```
bool FAppleControllerInterface::IsControllerAssignedToGamepad(int32 ControllerId) const
```

AST · строки 622–626

```
624 Возвращает ControllerId < UE_ARRAY_COUNT(Controllers) && (Controllers[ControllerId].ControllerType != ControllerType::Unassigned)
```

<a id="sym-1170189"></a>

## FAppleControllerInterface::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 628 · function

```
bool FAppleControllerInterface::IsGamepadAttached() const
```

AST · строки 628–636

```
630 Объявляет — bool bIsAttached = false;
631 Цикл — for(int32 i = 0; i < UE_ARRAY_COUNT(Controllers); ++i)
633   Обновляет bIsAttached операцией |= с IsControllerAssignedToGamepad(i)
635 Возвращает bIsAttached && bAllowControllers
```

<a id="sym-1170190"></a>

## FAppleControllerInterface::GetGCControllerButton

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 638 · function

```
GCControllerButtonInput * FAppleControllerInterface::GetGCControllerButton(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

AST · строки 638–659

```
640 Объявляет — GCController* Cont = Controllers[ControllerIndex].Controller;
642 Объявляет — GCExtendedGamepad* ExtendedGamepad = Cont.extendedGamepad;
643 Объявляет — GCControllerButtonInput *ButtonToReturn = nullptr;
645 Если (ButtonKey == FGamepadKeyNames::FaceButtonBottom)
645   Записывает в ButtonToReturn значение ExtendedGamepad.buttonA
646 Иначе
646   Если (ButtonKey == FGamepadKeyNames::FaceButtonRight)
646     Записывает в ButtonToReturn значение ExtendedGamepad.buttonB
647   Иначе
647     Если (ButtonKey == FGamepadKeyNames::FaceButtonLeft)
647       Записывает в ButtonToReturn значение ExtendedGamepad.buttonX
648     Иначе
648       Если (ButtonKey == FGamepadKeyNames::FaceButtonTop)
648         Записывает в ButtonToReturn значение ExtendedGamepad.buttonY
649       Иначе
649         Если (ButtonKey == FGamepadKeyNames::LeftShoulder)
649           Записывает в ButtonToReturn значение ExtendedGamepad.leftShoulder
650         Иначе
650           Если (ButtonKey == FGamepadKeyNames::RightShoulder)
650             Записывает в ButtonToReturn значение ExtendedGamepad.rightShoulder
651           Иначе
651             Если (ButtonKey == FGamepadKeyNames::LeftTriggerThreshold)
651               Записывает в ButtonToReturn значение ExtendedGamepad.leftTrigger
652             Иначе
652               Если (ButtonKey == FGamepadKeyNames::RightTriggerThreshold)
652                 Записывает в ButtonToReturn значение ExtendedGamepad.rightTrigger
653               Иначе
653                 Если (ButtonKey == FGamepadKeyNames::LeftTriggerAnalog)
653                   Записывает в ButtonToReturn значение ExtendedGamepad.leftTrigger
654                 Иначе
654                   Если (ButtonKey == FGamepadKeyNames::RightTriggerAnalog)
654                     Записывает в ButtonToReturn значение ExtendedGamepad.rightTrigger
655                   Иначе
655                     Если (ButtonKey == FGamepadKeyNames::LeftThumb)
655                       Записывает в ButtonToReturn значение ExtendedGamepad.leftThumbstickButton
656                     Иначе
656                       Если (ButtonKey == FGamepadKeyNames::RightThumb)
656                         Записывает в ButtonToReturn значение ExtendedGamepad.rightThumbstickButton
658 Возвращает ButtonToReturn
```

<a id="sym-1170191"></a>

## FAppleControllerInterface::GetControllerType

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 661 · function

```
const ControllerType FAppleControllerInterface::GetControllerType(uint32 ControllerIndex)
```

AST · строки 661–668

```
663 Если (Controllers[ControllerIndex].Controller != nullptr)
665   Возвращает Controllers[ControllerIndex].ControllerType
667 Возвращает ControllerType::Unassigned
```

<a id="sym-1170192"></a>

## FAppleControllerInterface::HandleInputInternal

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 670 · function

```
void FAppleControllerInterface::HandleInputInternal(const FGamepadKeyNames::Type & UEButton,uint32 ControllerIndex,bool bIsPressed,bool bWasPressed)
```

AST с фрагментами · строки 670–702

```
672 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
673 Объявляет — const float InitialRepeatDelay = 0.2f;
674 Объявляет — const float RepeatDelay = 0.1f;
675 Объявляет — GCController* Cont = Controllers[ControllerIndex].Controller;
677 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
678 Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(Controllers[ControllerIndex].PlayerIndex);
679 Объявляет — FInputDeviceId DeviceId = DeviceMapper.GetPrimaryInputDeviceForUser(UserId);
681 Если (bWasPressed != bIsPressed)
683   Ветка препроцессора — #if APPLE_CONTROLLER_DEBUG
684     Вызывает NSLog(@"%@ button %s on controller %d", bIsPressed ? @"Pressed" : @"Released", TCHAR_TO_ANSI(*UEButton.ToString()), Controllers[ControllerIndex].PlayerIndex)
686   Операция — bIsPressed ? MessageHandler->OnControllerButtonPressed(UEButton, UserId, DeviceId, false) : MessageHandler->OnControllerButtonReleased(UEButton,UserId, DeviceId, false)
687   Записывает в NextKeyRepeatTime.FindOrAdd(UEButton) значение CurrentTime + InitialRepeatDelay
689 Иначе
689   Если (bIsPressed)
691     Объявляет — double* NextRepeatTime = NextKeyRepeatTime.Find(UEButton);
692     Если (NextRepeatTime && *NextRepeatTime <= CurrentTime)
694       Вызывает MessageHandler->OnControllerButtonPressed(UEButton, UserId, DeviceId, true)
695       Записывает в *NextRepeatTime значение CurrentTime + RepeatDelay
698   Иначе
700     Вызывает NextKeyRepeatTime.Remove(UEButton)
```

<a id="sym-1170193"></a>

## FAppleControllerInterface::HandleVirtualButtonGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 704 · function

```
void FAppleControllerInterface::HandleVirtualButtonGamepad(const FGamepadKeyNames::Type & UEButtonNegative,const FGamepadKeyNames::Type & UEButtonPositive,uint32 ControllerIndex)
```

AST · строки 704–763

```
706 Объявляет — GCController* Cont = Controllers[ControllerIndex].Controller;
709 Объявляет — const float RepeatDeadzone = 0.24f;
711 Объявляет — bool bWasNegativePressed = false;
712 Объявляет — bool bNegativePressed = false;
713 Объявляет — bool bWasPositivePressed = false;
714 Объявляет — bool bPositivePressed = false;
716 Объявляет — const TMap<FName, FControllerButton>& PrevState = ControllerButtons[PrevButtonIndex][ControllerIndex];
717 Объявляет — const TMap<FName, FControllerButton>& CurrentState = ControllerButtons[CurrentButtonIndex][ControllerIndex];
719 Если (UEButtonNegative == FGamepadKeyNames::LeftStickLeft && UEButtonPositive == FGamepadKeyNames::LeftStickRight)
722   Записывает в bWasNegativePressed значение PrevState.Find(FGamepadKeyNames::LeftAnalogX)->AxisValue <= -RepeatDeadzone
723   Записывает в bNegativePressed значение CurrentState.Find(FGamepadKeyNames::LeftAnalogX)->AxisValue <= -RepeatDeadzone
724   Записывает в bWasPositivePressed значение PrevState.Find(FGamepadKeyNames::LeftAnalogX)->AxisValue >= RepeatDeadzone
725   Записывает в bPositivePressed значение CurrentState.Find(FGamepadKeyNames::LeftAnalogX)->AxisValue >= RepeatDeadzone
727   Вызывает HandleInputInternal(FGamepadKeyNames::LeftStickLeft, ControllerIndex, bNegativePressed, bWasNegativePressed)
728   Вызывает HandleInputInternal(FGamepadKeyNames::LeftStickRight, ControllerIndex, bPositivePressed, bWasPositivePressed)
730 Иначе
730   Если (UEButtonNegative == FGamepadKeyNames::LeftStickDown && UEButtonPositive == FGamepadKeyNames::LeftStickUp)
733     Записывает в bWasNegativePressed значение PrevState.Find(FGamepadKeyNames::LeftAnalogY)->AxisValue <= -RepeatDeadzone
734     Записывает в bNegativePressed значение CurrentState.Find(FGamepadKeyNames::LeftAnalogY)->AxisValue <= -RepeatDeadzone
735     Записывает в bWasPositivePressed значение PrevState.Find(FGamepadKeyNames::LeftAnalogY)->AxisValue >= RepeatDeadzone
736     Записывает в bPositivePressed значение CurrentState.Find(FGamepadKeyNames::LeftAnalogY)->AxisValue >= RepeatDeadzone
738     Вызывает HandleInputInternal(FGamepadKeyNames::LeftStickDown, ControllerIndex, bNegativePressed, bWasNegativePressed)
739     Вызывает HandleInputInternal(FGamepadKeyNames::LeftStickUp, ControllerIndex, bPositivePressed, bWasPositivePressed)
741   Иначе
741     Если (UEButtonNegative == FGamepadKeyNames::RightStickLeft && UEButtonPositive == FGamepadKeyNames::RightStickRight)
744       Записывает в bWasNegativePressed значение PrevState.Find(FGamepadKeyNames::RightAnalogX)->AxisValue <= -RepeatDeadzone
745       Записывает в bNegativePressed значение CurrentState.Find(FGamepadKeyNames::RightAnalogX)->AxisValue <= -RepeatDeadzone
746       Записывает в bWasPositivePressed значение PrevState.Find(FGamepadKeyNames::RightAnalogX)->AxisValue >= RepeatDeadzone
747       Записывает в bPositivePressed значение CurrentState.Find(FGamepadKeyNames::RightAnalogX)->AxisValue >= RepeatDeadzone
749       Вызывает HandleInputInternal(FGamepadKeyNames::RightStickLeft, ControllerIndex, bNegativePressed, bWasNegativePressed)
750       Вызывает HandleInputInternal(FGamepadKeyNames::RightStickRight, ControllerIndex, bPositivePressed, bWasPositivePressed)
752     Иначе
752       Если (UEButtonNegative == FGamepadKeyNames::RightStickDown && UEButtonPositive == FGamepadKeyNames::RightStickUp)
755         Записывает в bWasNegativePressed значение PrevState.Find(FGamepadKeyNames::RightAnalogY)->AxisValue <= -RepeatDeadzone
756         Записывает в bNegativePressed значение CurrentState.Find(FGamepadKeyNames::RightAnalogY)->AxisValue <= -RepeatDeadzone
757         Записывает в bWasPositivePressed значение PrevState.Find(FGamepadKeyNames::RightAnalogY)->AxisValue >= RepeatDeadzone
758         Записывает в bPositivePressed значение CurrentState.Find(FGamepadKeyNames::RightAnalogY)->AxisValue >= RepeatDeadzone
760         Вызывает HandleInputInternal(FGamepadKeyNames::RightStickDown, ControllerIndex, bNegativePressed, bWasNegativePressed)
761         Вызывает HandleInputInternal(FGamepadKeyNames::RightStickUp, ControllerIndex, bPositivePressed, bWasPositivePressed)
```

<a id="sym-1170194"></a>

## FAppleControllerInterface::HandleButtonGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 765 · function

```
void FAppleControllerInterface::HandleButtonGamepad(const FGamepadKeyNames::Type & UEButton,uint32 ControllerIndex)
```

AST · строки 765–776

```
767 Объявляет — bool bWasPressed = false;
768 Объявляет — bool bIsPressed = false;
769 Объявляет — const TMap<FName, FControllerButton>& PrevState = ControllerButtons[PrevButtonIndex][ControllerIndex];
770 Объявляет — const TMap<FName, FControllerButton>& CurrentState = ControllerButtons[CurrentButtonIndex][ControllerIndex];
772 Записывает в bIsPressed значение CurrentState.Find(UEButton)->bPressed
773 Записывает в bWasPressed значение PrevState.Find(UEButton)->bPressed
775 Вызывает HandleInputInternal(UEButton, ControllerIndex, bIsPressed, bWasPressed)
```

<a id="sym-1170195"></a>

## FAppleControllerInterface::HandleAnalogGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 778 · function

```
void FAppleControllerInterface::HandleAnalogGamepad(const FGamepadKeyNames::Type & UEAxis,uint32 ControllerIndex)
```

AST с фрагментами · строки 778–841

```
780 Объявляет — GCController* Cont = Controllers[ControllerIndex].Controller;
781 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
782 Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(Controllers[ControllerIndex].PlayerIndex);
783 Объявляет — FInputDeviceId DeviceId = DeviceMapper.GetPrimaryInputDeviceForUser(UserId);
787 Объявляет — const float RepeatDeadzone = 0.24f;
788 Объявляет — float AxisValue = 0;
789 Объявляет — bool bSendAnalogChangedMessage = false;
791 Объявляет — const TMap<FName, FControllerButton>& PrevState = ControllerButtons[PrevButtonIndex][ControllerIndex];
792 Объявляет — const TMap<FName, FControllerButton>& CurrentState = ControllerButtons[CurrentButtonIndex][ControllerIndex];
794 Выбор ветви — switch (Controllers[ControllerIndex].ControllerType)
796   Ветка ControllerType::ExtendedGamepad
797   Ветка ControllerType::DualShockGamepad
798   Ветка ControllerType::XboxGamepad
799   Ветка ControllerType::DualSenseGamepad
801     Если ((UEAxis == FGamepadKeyNames::LeftAnalogX) || (UEAxis == FGamepadKeyNames::RightAnalogX) || (UEAxis == FGamepadKeyNames::LeftTriggerAnalog) || (UEAxis == FGamepadKeyNames::LeftAnalogY) || (UEAxis == FGamepadKeyNames::RightAnalogY) || (UEAxis == FGamepadKeyNames::RightTriggerAnalog))
804       Объявляет — float CurrentValue = CurrentState.Find(UEAxis)->AxisValue;
805       Объявляет — float PrevValue = PrevState.Find(UEAxis)->AxisValue;
806       Если ((CurrentValue != PrevValue) || (CurrentValue < -RepeatDeadzone || CurrentValue > RepeatDeadzone))
808         Записывает в AxisValue значение CurrentValue
809         Записывает в bSendAnalogChangedMessage значение true
812     Выходит из ближайшего цикла или switch — break;
815   Ветка ControllerType::SiriRemote
817     Если ((UEAxis == FGamepadKeyNames::LeftAnalogX) || (UEAxis == FGamepadKeyNames::LeftAnalogY))
819       Объявляет — float CurrentValue = CurrentState.Find(UEAxis)->AxisValue;
820       Объявляет — float PrevValue = CurrentState.Find(UEAxis)->AxisValue;
821       Если ((CurrentValue != PrevValue) || (CurrentValue < -RepeatDeadzone || CurrentValue > RepeatDeadzone))
823         Записывает в AxisValue значение CurrentValue
824         Записывает в bSendAnalogChangedMessage значение true
827     Выходит из ближайшего цикла или switch — break;
830   Ветка default
831     Вызывает UE_LOGF(LogAppleController, Warning, "Controller type is recognized you analogue")
832     Выходит из ближайшего цикла или switch — break;
834 Ветка препроцессора — #if APPLE_CONTROLLER_DEBUG
835   Вызывает NSLog(@"Axis %s is %f", TCHAR_TO_ANSI(*UEAxis.ToString()), AxisValue)
837 Если (bSendAnalogChangedMessage)
839   Вызывает MessageHandler->OnControllerAnalog(UEAxis, UserId, DeviceId, AxisValue)
```

<a id="sym-1170196"></a>

## FAppleControllerInterface::ControllerHasHaptics

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 843 · function

```
bool FAppleControllerInterface::ControllerHasHaptics(int32 ControllerId) const
```

AST с фрагментами · строки 843–859

```
845 Если (ControllerId < 0 || ControllerId >= UE_ARRAY_COUNT(Controllers))
847   Возвращает false
849 Объявляет — GCController* Cont = Controllers[ControllerId].Controller;
850 Если (Cont == nil)
852   Возвращает false
854 Если (@available(iOS 14.0, macOS 11.0, tvOS 14.0, *))
856   Возвращает Cont.haptics != nil
858 Возвращает false
```

<a id="sym-1170197"></a>

## FAppleControllerInterface::InitializeHapticsForController

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 861 · function

```
void FAppleControllerInterface::InitializeHapticsForController(FUserController & UserController)
```

AST с фрагментами · строки 861–1010

```
863 Если (UserController.bHapticsInitialized || UserController.bHapticsInitFailed)
865   Завершает вызов без значения
867 Если (UserController.Controller == nil)
869   Завершает вызов без значения
872 Если (@available(iOS 14.0, macOS 11.0, tvOS 14.0, *))
874   Объявляет — GCDeviceHaptics* Haptics = UserController.Controller.haptics;
875   Если (Haptics == nil)
877     Записывает в UserController.bHapticsInitFailed значение true
878     Завершает вызов без значения
881   Объявляет — NSSet<GCHapticsLocality>* Supported = Haptics.supportedLocalities;
882   Объявляет — const bool bHasLeft = [Supported containsObject:GCHapticsLocalityLeftHandle];
883   Объявляет — const bool bHasRight = [Supported containsObject:GCHapticsLocalityRightHandle];
884   Объявляет — const bool bHasHandles = [Supported containsObject:GCHapticsLocalityHandles];
885   Объявляет — const bool bHasDefault = [Supported containsObject:GCHapticsLocalityDefault]; UserController.bSplitHandleLocalities = bHasLeft && bHasRight;
889   Объявляет — GCHapticsLocality LeftLocality = nil;
890   Объявляет — GCHapticsLocality RightLocality = nil;
891   Если (UserController.bSplitHandleLocalities)
893     Записывает в LeftLocality значение GCHapticsLocalityLeftHandle
894     Записывает в RightLocality значение GCHapticsLocalityRightHandle
896   Иначе
896     Если (bHasHandles)
898       Записывает в LeftLocality значение GCHapticsLocalityHandles
900     Иначе
900       Если (bHasDefault)
902         Записывает в LeftLocality значение GCHapticsLocalityDefault
904       Иначе
906         Вызывает UE_LOGF(LogAppleController, Log, "Controller exposes haptics but no usable locality; disabling.")
907         Записывает в UserController.bHapticsInitFailed значение true
908         Завершает вызов без значения
911   Объявляет — auto BuildEngineAndPlayer = [this, &UserController](GCDeviceHaptics* H, GCHapticsLocality Locality, CHHapticEngine*& OutEngine, id<CHHapticPatternPlayer>& OutPlayer) -> bool { CHHapticEngine* Engine = [H createEngineWithLocality:Locality]; if (Engine == nil) { return false; } [Engine retain]; Engine.playsHapticsOnly = YES; Engine.autoShutdownEnabled = NO; // Reset/stop callbacks fire on Apple's internal queue. Plain bool stores are racy in theory, // but the only consumer is the next SetForceFeedback* call on the game thread which performs // a single read; a stale-by-one-frame read at worst delays re-init by one tick. FUserController* UCPtr = &UserController; Engine.resetHandler = ^{ UCPtr->bHapticsInitialized = false; UCPtr->bHapticsPlayersStarted = false; };
932   Операция — Engine.stoppedHandler = ^(CHHapticEngineStoppedReason) { UCPtr->bHapticsInitialized = false
934   Записывает в UCPtr->bHapticsPlayersStarted значение false
935 Операция — ;
937 Объявляет — NSError* StartError = nil;
938 Если (![Engine startAndReturnError:&StartError]) { UE_LOGF(LogAppleController, Warning, "Failed to start CHHapticEngine: %ls", *FString([StartError localizedDescription])); [Engine release]; return false; } // Build the pattern with full static intensity. CHHapticDynamicParameterIDHapticIntensityControl // MULTIPLIES the static value, so a static of 0 would mean every dynamic update produces silence. // Static sharpness is left at 0 because the dynamic sharpness parameter is ADDITIVE (0 + N = N).
948   Операция — CHHapticPattern* Pattern = BuildContinuousHapticPattern(1.0f, 0.0f)
949 Если (Pattern == nil)
951   Фрагмент с неоднозначным синтаксисом — [Engine stopWithCompletionHandler:nil]; [Engine release]
952   Операция — ;
953   Возвращает false
956 Объявляет — NSError* PlayerError = nil;
957 Объявляет — id<CHHapticPatternPlayer> Player = [Engine createPlayerWithPattern:Pattern error:&PlayerError];
958 Если (Player == nil)
960   Вызывает UE_LOGF(LogAppleController, Warning, "Failed to create haptic player: %ls", *FString([PlayerError localizedDescription]))
961   Фрагмент с неоднозначным синтаксисом — [Engine stopWithCompletionHandler:nil]; [Engine release]
962   Операция — ;
963   Возвращает false
965 Фрагмент с неоднозначным синтаксисом — [Player retain]
965 Операция — ;
967 Записывает в OutEngine значение Engine
968 Записывает в OutPlayer значение Player
969 Возвращает true
```

<a id="sym-1170198"></a>

## FAppleControllerInterface::InitializeHapticsForController::__anon5eef33670202

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 913 · function

```
bool FAppleControllerInterface::InitializeHapticsForController::__anon5eef33670202(GCDeviceHaptics* H, GCHapticsLocality Locality, CHHapticEngine*& OutEngine, id<CHHapticPatternPlayer>& OutPlayer)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1170198)

<a id="sym-1170199"></a>

## FAppleControllerInterface::TearDownHapticsForController

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1012 · function

```
void FAppleControllerInterface::TearDownHapticsForController(FUserController & UserController)
```

AST с фрагментами · строки 1012–1049

```
1014 Если (@available(iOS 14.0, macOS 11.0, tvOS 14.0, *))
1017   Если (UserController.PlayerHandlesLeft != nil)
1019     Объявляет — NSError* StopErr = nil;
1020     Фрагмент с неоднозначным синтаксисом — [UserController.PlayerHandlesLeft stopAtTime:CHHapticTimeImmediate error:&StopErr]; [UserController.PlayerHandlesLeft release]
1021     Операция — ;
1022     Записывает в UserController.PlayerHandlesLeft значение nil
1024   Если (UserController.PlayerHandlesRight != nil)
1026     Объявляет — NSError* StopErr = nil;
1027     Фрагмент с неоднозначным синтаксисом — [UserController.PlayerHandlesRight stopAtTime:CHHapticTimeImmediate error:&StopErr]; [UserController.PlayerHandlesRight release]
1028     Операция — ;
1029     Записывает в UserController.PlayerHandlesRight значение nil
1031   Если (UserController.EngineHandlesLeft != nil)
1033     Фрагмент с неоднозначным синтаксисом — [UserController.EngineHandlesLeft stopWithCompletionHandler:nil]; [UserController.EngineHandlesLeft release]
1034     Операция — ;
1035     Записывает в UserController.EngineHandlesLeft значение nil
1037   Если (UserController.EngineHandlesRight != nil)
1039     Фрагмент с неоднозначным синтаксисом — [UserController.EngineHandlesRight stopWithCompletionHandler:nil]; [UserController.EngineHandlesRight release]
1040     Операция — ;
1041     Записывает в UserController.EngineHandlesRight значение nil
1044 Записывает в UserController.bHapticsInitialized значение false
1045 Записывает в UserController.bHapticsInitFailed значение false
1046 Записывает в UserController.bSplitHandleLocalities значение false
1047 Записывает в UserController.bHapticsPlayersStarted значение false
1048 Записывает в UserController.LastForceFeedbackValues значение FForceFeedbackValues()
```

<a id="sym-1170200"></a>

## FAppleControllerInterface::ApplyForceFeedbackValues

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1051 · function

```
void FAppleControllerInterface::ApplyForceFeedbackValues(FUserController & UserController,const FForceFeedbackValues & Values)
```

AST с фрагментами · строки 1051–1123

```
1053 Если (@available(iOS 14.0, macOS 11.0, tvOS 14.0, *))
1055   Если (!UserController.bHapticsInitialized)
1057     Вызывает InitializeHapticsForController(UserController)
1059   Если (!UserController.bHapticsInitialized)
1061     Завершает вызов без значения
1064   Объявляет — float LeftIntensity = 0.0f;
1065   Объявляет — float LeftSharpness = 0.0f;
1066   Объявляет — float RightIntensity = 0.0f;
1067   Объявляет — float RightSharpness = 0.0f;
1068   Вызывает ResolveSideIntensitySharpness(Values.LeftLarge, Values.LeftSmall, LeftIntensity, LeftSharpness)
1069   Вызывает ResolveSideIntensitySharpness(Values.RightLarge, Values.RightSmall, RightIntensity, RightSharpness)
1071   Объявляет — const bool bAnythingActive = (LeftIntensity > 0.0f) || (RightIntensity > 0.0f);
1075   Если (bAnythingActive && !UserController.bHapticsPlayersStarted)
1077     Объявляет — NSError* StartError = nil;
1078     Если (UserController.PlayerHandlesLeft != nil && ![UserController.PlayerHandlesLeft startAtTime:CHHapticTimeImmediate error:&StartError]) { UE_LOGF(LogAppleController, Warning, "Failed to start left haptic player: %ls", *FString([StartError localizedDescription])); } if (UserController.bSplitHandleLocalities && UserController.PlayerHandlesRight != nil && ![UserController.PlayerHandlesRight startAtTime:CHHapticTimeImmediate error:&StartError]) { UE_LOGF(LogAppleController, Warning, "Failed to start right haptic player: %ls", *FString([StartError localizedDescription])); } UserController.bHapticsPlayersStarted = true; } if (UserController.bSplitHandleLocalities) { SendDynamicHapticParameters(UserController.PlayerHandlesLeft, LeftIntensity, LeftSharpness); SendDynamicHapticParameters(UserController.PlayerHandlesRight, RightIntensity, RightSharpness)
1094       Операция — ;
1096   Иначе
1099     Объявляет — const float CombinedIntensity = FMath::Max(LeftIntensity, RightIntensity);
1100     Объявляет — const float CombinedTotal = LeftIntensity + RightIntensity;
1101     Объявляет — const float CombinedSharpness = (CombinedTotal > 0.0f) ? FMath::Clamp((LeftSharpness * LeftIntensity + RightSharpness * RightIntensity) / CombinedTotal, 0.0f, 1.0f) : 0.0f;
1104     Вызывает SendDynamicHapticParameters(UserController.PlayerHandlesLeft, CombinedIntensity, CombinedSharpness)
1107   Если (!bAnythingActive && UserController.bHapticsPlayersStarted)
1109     Объявляет — NSError* StopError = nil;
1110     Если (UserController.PlayerHandlesLeft != nil)
1112       Фрагмент с неоднозначным синтаксисом — [UserController.PlayerHandlesLeft stopAtTime:CHHapticTimeImmediate error:&StopError]
1112       Операция — ;
1114     Если (UserController.bSplitHandleLocalities && UserController.PlayerHandlesRight != nil)
1116       Фрагмент с неоднозначным синтаксисом — [UserController.PlayerHandlesRight stopAtTime:CHHapticTimeImmediate error:&StopError]
1116       Операция — ;
1118     Записывает в UserController.bHapticsPlayersStarted значение false
1121   Записывает в UserController.LastForceFeedbackValues значение Values
```

<a id="sym-1170201"></a>

## FAppleControllerInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1125 · function

```
void FAppleControllerInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 1125–1146

```
1127 Если (ControllerId < 0 || ControllerId >= UE_ARRAY_COUNT(Controllers))
1129   Завершает вызов без значения
1131 Объявляет — FUserController& UserController = Controllers[ControllerId];
1132 Если (UserController.Controller == nil)
1134   Завершает вызов без значения
1137 Объявляет — FForceFeedbackValues Values = UserController.LastForceFeedbackValues;
1138 Выбор ветви — switch (ChannelType)
1140   Ветка FForceFeedbackChannelType::LEFT_LARGE
1140     Записывает в Values.LeftLarge значение Value
1140     Выходит из ближайшего цикла или switch — break;
1141   Ветка FForceFeedbackChannelType::LEFT_SMALL
1141     Записывает в Values.LeftSmall значение Value
1141     Выходит из ближайшего цикла или switch — break;
1142   Ветка FForceFeedbackChannelType::RIGHT_LARGE
1142     Записывает в Values.RightLarge значение Value
1142     Выходит из ближайшего цикла или switch — break;
1143   Ветка FForceFeedbackChannelType::RIGHT_SMALL
1143     Записывает в Values.RightSmall значение Value
1143     Выходит из ближайшего цикла или switch — break;
1145 Вызывает ApplyForceFeedbackValues(UserController, Values)
```

<a id="sym-1170202"></a>

## FAppleControllerInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1148 · function

```
void FAppleControllerInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 1148–1160

```
1150 Если (ControllerId < 0 || ControllerId >= UE_ARRAY_COUNT(Controllers))
1152   Завершает вызов без значения
1154 Объявляет — FUserController& UserController = Controllers[ControllerId];
1155 Если (UserController.Controller == nil)
1157   Завершает вызов без значения
1159 Вызывает ApplyForceFeedbackValues(UserController, Values)
```

<a id="sym-1170203"></a>

## FAppleControllerInterface::SetLightColor

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1162 · function

```
void FAppleControllerInterface::SetLightColor(int32 ControllerId,FColor Color)
```

AST с фрагментами · строки 1162–1183

```
1164 Если (ControllerId < 0 || ControllerId >= UE_ARRAY_COUNT(Controllers))
1166   Завершает вызов без значения
1168 Объявляет — GCController* Cont = Controllers[ControllerId].Controller;
1169 Если (Cont == nil)
1171   Завершает вызов без значения
1173 Если (@available(iOS 14.0, macOS 11.0, tvOS 14.0, *))
1175   Если (Cont.light != nil)
1177     Обновляет Cont.light.color операцией = [[[GCColor alloc] initWithRed:(float) с Color.R / 255.0f
1179     Операция — green:(float)Color.G / 255.0f
1180     Операция — blue:(float)Color.B / 255.0f] autorelease];
```

<a id="sym-1170204"></a>

## FAppleControllerInterface::ResetLightColor

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1185 · function

```
void FAppleControllerInterface::ResetLightColor(int32 ControllerId)
```

AST · строки 1185–1193

```
1187 Если (ControllerId < 0 || ControllerId >= UE_ARRAY_COUNT(Controllers))
1189   Завершает вызов без значения
1191 Объявляет — const FColor& Default = Controllers[ControllerId].DefaultLightColor;
1192 Вызывает SetLightColor(ControllerId, Default)
```

<a id="sym-1170205"></a>

## FAppleControllerInterface::SetDeviceProperty

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1195 · function

```
void FAppleControllerInterface::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

AST с фрагментами · строки 1195–1287

```
1197 Если (Property == nullptr)
1199   Завершает вызов без значения
1201 Если (ControllerId < 0 || ControllerId >= UE_ARRAY_COUNT(Controllers))
1203   Завершает вызов без значения
1205 Объявляет — GCController* Cont = Controllers[ControllerId].Controller;
1206 Если (Cont == nil)
1208   Завершает вызов без значения
1211 Объявляет — const FName PropertyName = Property->Name;
1213 Если (PropertyName == FInputDeviceLightColorProperty::PropertyName())
1215   Объявляет — const FInputDeviceLightColorProperty* Light = static_cast<const FInputDeviceLightColorProperty*>(Property);
1216   Если (Light->bEnable)
1218     Вызывает SetLightColor(ControllerId, Light->Color)
1220   Иначе
1222     Вызывает ResetLightColor(ControllerId)
1224   Завершает вызов без значения
1228 Если (@available(iOS 14.5, macOS 11.3, tvOS 14.5, *))
1230   Если (![Cont.extendedGamepad isKindOfClass:[GCDualSenseGamepad class]]) { return; }
1234     Операция — GCDualSenseGamepad* DS = (GCDualSenseGamepad*)Cont.extendedGamepad
1236   Объявляет — auto ApplyToTriggers = [DS](EInputDeviceTriggerMask Mask, void (^Fn)(GCDualSenseAdaptiveTrigger*)) { if (EnumHasAnyFlags(Mask, EInputDeviceTriggerMask::Left)) { Fn(DS.leftTrigger); } if (EnumHasAnyFlags(Mask, EInputDeviceTriggerMask::Right)) { Fn(DS.rightTrigger); } };
1248   Если (PropertyName == FInputDeviceTriggerResetProperty::PropertyName())
1250     Объявляет — const FInputDeviceTriggerResetProperty* Reset = static_cast<const FInputDeviceTriggerResetProperty*>(Property);
1251     Вызывает ApplyToTriggers(Reset->AffectedTriggers, ^(GCDualSenseAdaptiveTrigger* T){ [T setModeOff]
1251   Фрагмент с неоднозначным синтаксисом — )
1251   Операция — ;
1253 Иначе
1253   Если (PropertyName == FInputDeviceTriggerFeedbackProperty::PropertyName())
1255     Объявляет — const FInputDeviceTriggerFeedbackProperty* Feedback = static_cast<const FInputDeviceTriggerFeedbackProperty*>(Property);
1256     Объявляет — const float StartPos = FMath::Clamp((float)Feedback->Position / 255.0f, 0.0f, 1.0f);
1257     Объявляет — const float Strength = FMath::Clamp((float)Feedback->Strengh / 255.0f, 0.0f, 1.0f);
1258     Вызывает ApplyToTriggers(Feedback->AffectedTriggers, ^(GCDualSenseAdaptiveTrigger* T) { [T setModeFeedbackWithStartPosition:StartPos resistiveStrength:Strength]
1261 Фрагмент с неоднозначным синтаксисом — )
1261 Операция — ;
```

<a id="sym-1170206"></a>

## FAppleControllerInterface::SetDeviceProperty::__anon5eef33670302

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.cpp, строка 1237 · function

```
FAppleControllerInterface::SetDeviceProperty::__anon5eef33670302(EInputDeviceTriggerMask Mask, void (^Fn)(GCDualSenseAdaptiveTrigger*))
```

Тело лямбды · строки 1237–1246

```
1238 Если (EnumHasAnyFlags(Mask, EInputDeviceTriggerMask::Left))
1240   Вызывает Fn(DS.leftTrigger)
1242 Если (EnumHasAnyFlags(Mask, EInputDeviceTriggerMask::Right))
1244   Вызывает Fn(DS.rightTrigger)
```

<a id="sym-1170207"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAppleController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1170208"></a>

## FDeferredAppleControllerEvent::FDeferredAppleControllerEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 52 · function

```
FDeferredAppleControllerEvent::FDeferredAppleControllerEvent(EAppleControllerEventType InEventType,GCController * InController)
```

AST · строки 52–55

```
53 Инициализирует — : EventType(InEventType) , Controller([InController retain])
55 Пустое тело функции.
```

<a id="sym-1170209"></a>

## FDeferredAppleControllerEvent::FDeferredAppleControllerEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 56 · function

```
FDeferredAppleControllerEvent::FDeferredAppleControllerEvent(const FDeferredAppleControllerEvent & Other)
```

AST с фрагментами · строки 56–60

```
58 Записывает в EventType значение Other.EventType
59 Операция — Controller
```

<a id="sym-1170210"></a>

## FDeferredAppleControllerEvent::~FDeferredAppleControllerEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 61 · function

```
FDeferredAppleControllerEvent::~FDeferredAppleControllerEvent()
```

AST с фрагментами · строки 61–64

```
63 Фрагмент с неоднозначным синтаксисом — [Controller release]
63 Операция — ;
```

<a id="sym-1170211"></a>

## FAppleControllerInterface::Create

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 76 · prototype

```
TSharedRef<FAppleControllerInterface> FAppleControllerInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170176)

<a id="sym-1170212"></a>

## FAppleControllerInterface::Get

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 77 · prototype

```
TSharedPtr<FAppleControllerInterface> FAppleControllerInterface::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170213"></a>

## FAppleControllerInterface::~FAppleControllerInterface

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 81 · function

```
FAppleControllerInterface::~FAppleControllerInterface()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1170214"></a>

## FAppleControllerInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 83 · prototype

```
void FAppleControllerInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170178)

<a id="sym-1170215"></a>

## FAppleControllerInterface::Tick

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 86 · prototype

```
void FAppleControllerInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170180)

Комментарий исходника

```
Tick the interface (i.e check for new controllers)
```

<a id="sym-1170216"></a>

## FAppleControllerInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 91 · prototype

```
void FAppleControllerInterface::SendControllerEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170187)

Комментарий исходника

```
Poll for controller state and send events if needed
```

<a id="sym-1170217"></a>

## FAppleControllerInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 96 · prototype

```
void FAppleControllerInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170201)

Комментарий исходника

```
Force Feedback / haptics / lightbar / adaptive trigger implementation routed through GameController and CoreHaptics.
```

<a id="sym-1170218"></a>

## FAppleControllerInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 97 · prototype

```
void FAppleControllerInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170202)

<a id="sym-1170219"></a>

## FAppleControllerInterface::SetLightColor

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 98 · prototype

```
void FAppleControllerInterface::SetLightColor(int32 ControllerId,FColor Color)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170203)

<a id="sym-1170220"></a>

## FAppleControllerInterface::ResetLightColor

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 99 · prototype

```
void FAppleControllerInterface::ResetLightColor(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170204)

<a id="sym-1170221"></a>

## FAppleControllerInterface::SetDeviceProperty

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 100 · prototype

```
void FAppleControllerInterface::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170205)

<a id="sym-1170222"></a>

## FAppleControllerInterface::ControllerHasHaptics

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 103 · prototype

```
bool FAppleControllerInterface::ControllerHasHaptics(int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170196)

Комментарий исходника

```
Returns true when the controller bound to ControllerId exposes a non-nil GCDeviceHaptics.
```

<a id="sym-1170223"></a>

## FAppleControllerInterface::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 105 · prototype

```
bool FAppleControllerInterface::IsControllerAssignedToGamepad(int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170188)

<a id="sym-1170224"></a>

## FAppleControllerInterface::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 106 · prototype

```
bool FAppleControllerInterface::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170189)

<a id="sym-1170225"></a>

## FAppleControllerInterface::GetControllerType

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 108 · prototype

```
const ControllerType FAppleControllerInterface::GetControllerType(uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170191)

<a id="sym-1170226"></a>

## FAppleControllerInterface::SetControllerType

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 109 · prototype

```
void FAppleControllerInterface::SetControllerType(uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170181)

<a id="sym-1170227"></a>

## FAppleControllerInterface::GetControllerTypeName

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 110 · prototype

```
FName FAppleControllerInterface::GetControllerTypeName(const ControllerType InControllerType)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170182)

<a id="sym-1170228"></a>

## FAppleControllerInterface::GetGCControllerButton

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 112 · prototype

```
GCControllerButtonInput * FAppleControllerInterface::GetGCControllerButton(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170190)

<a id="sym-1170229"></a>

## FAppleControllerInterface::HandleInputInternal

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 114 · prototype

```
void FAppleControllerInterface::HandleInputInternal(const FGamepadKeyNames::Type & UEButton,uint32 ControllerIndex,bool bIsPressed,bool bWasPressed)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170192)

<a id="sym-1170230"></a>

## FAppleControllerInterface::HandleButtonGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 115 · prototype

```
void FAppleControllerInterface::HandleButtonGamepad(const FGamepadKeyNames::Type & UEButton,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170194)

<a id="sym-1170231"></a>

## FAppleControllerInterface::HandleAnalogGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 116 · prototype

```
void FAppleControllerInterface::HandleAnalogGamepad(const FGamepadKeyNames::Type & UEAxis,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170195)

<a id="sym-1170232"></a>

## FAppleControllerInterface::HandleVirtualButtonGamepad

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 117 · prototype

```
void FAppleControllerInterface::HandleVirtualButtonGamepad(const FGamepadKeyNames::Type & UEButtonNegative,const FGamepadKeyNames::Type & UEButtonPositive,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170193)

<a id="sym-1170233"></a>

## FAppleControllerInterface::FAppleControllerInterface

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 121 · prototype

```
FAppleControllerInterface::FAppleControllerInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170177)

<a id="sym-1170234"></a>

## FAppleControllerInterface::SignalEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 123 · prototype

```
void FAppleControllerInterface::SignalEvent(EAppleControllerEventType InEventType,GCController * InController)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170179)

<a id="sym-1170235"></a>

## FAppleControllerInterface::HandleConnection

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 129 · prototype

```
void FAppleControllerInterface::HandleConnection(GCController * Controller)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170185)

<a id="sym-1170236"></a>

## FAppleControllerInterface::HandleDisconnect

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 130 · prototype

```
void FAppleControllerInterface::HandleDisconnect(GCController * Controller)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170186)

<a id="sym-1170237"></a>

## FAppleControllerInterface::SetCurrentController

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 132 · prototype

```
void FAppleControllerInterface::SetCurrentController(GCController * Controller)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170183)

<a id="sym-1170238"></a>

## FAppleControllerInterface::CaptureControllerState

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 134 · prototype

```
void FAppleControllerInterface::CaptureControllerState(const GCController * Controller,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170184)

<a id="sym-1170239"></a>

## FAppleControllerInterface::InitializeHapticsForController

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 136 · prototype

```
void FAppleControllerInterface::InitializeHapticsForController(FUserController & UserController)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170197)

<a id="sym-1170240"></a>

## FAppleControllerInterface::TearDownHapticsForController

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 137 · prototype

```
void FAppleControllerInterface::TearDownHapticsForController(FUserController & UserController)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170199)

<a id="sym-1170241"></a>

## FAppleControllerInterface::ApplyForceFeedbackValues

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 138 · prototype

```
void FAppleControllerInterface::ApplyForceFeedbackValues(FUserController & UserController,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170200)

<a id="sym-1170242"></a>

## FAppleControllerInterface::FControllerButton::Reset

Source/Runtime/ApplicationCore/Private/Apple/AppleControllerInterface.h, строка 178 · function

```
void FAppleControllerInterface::FControllerButton::Reset()
```

AST · строки 178–183

```
180 Записывает в bPressed значение false
181 Записывает в PressedValue значение 0
182 Записывает в AxisValue значение 0
```

<a id="sym-1170243"></a>

## FAppleKeyboardController::RegisterGCKeyboardModifierKeyMappings

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 28 · function

```
void FAppleKeyboardController::RegisterGCKeyboardModifierKeyMappings()
```

AST · строки 28–42

```
30 Объявляет — constexpr int32 GCKeysToMapNum = 9;
31 Вызывает IncreaseModifierKeyMapAllocation(GCKeysToMapNum)
33 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeCapsLock, EModifierKeyFlags::CapsLocked)
34 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeLeftAlt, EModifierKeyFlags::LeftAltDown)
35 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeLeftGUI, EModifierKeyFlags::LeftCommandDown)
36 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeLeftControl, EModifierKeyFlags::LeftControlDown)
37 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeLeftShift, EModifierKeyFlags::LeftShiftDown)
38 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeRightAlt, EModifierKeyFlags::RightAltDown)
39 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeRightGUI, EModifierKeyFlags::RightCommandDown)
40 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeRightControl, EModifierKeyFlags::RightControlDown)
41 Вызывает ModifierKeysKeymap.Emplace(GCKeyCodeRightShift, EModifierKeyFlags::RightShiftDown)
```

<a id="sym-1170244"></a>

## FAppleKeyboardController::FAppleKeyboardController

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 44 · function

```
FAppleKeyboardController::FAppleKeyboardController(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,EInitFlags InitFlags)
```

AST с фрагментами · строки 44–79

```
44 Инициализирует — : InitializationFlags(InitFlags), MessageHandler(InMessageHandler)
48 Если (@available(macOS 11.0, iOS 14.0, tvOS 14.0, *))
51   Если (!EnumHasAnyFlags(InitFlags, EInitFlags::GCKeyboardKeyHandlerDisabled))
53     Вызывает RegisterGCKeyboardModifierKeyMappings()
56   Операция — ConnectedEventObserverID = [[NSNotificationCenter defaultCenter] addObserverForName:GCKeyboardDidConnectNotification object:nil queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification)
59   Вызывает HandleKeyboardConnected()
59   Фрагмент с неоднозначным синтаксисом — ]
59   Операция — ;
61   Операция — DisconnectedEventObserverID = [[NSNotificationCenter defaultCenter] addObserverForName:GCKeyboardDidDisconnectNotification object:nil queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification)
64   Вызывает HandleKeyboardDisconnected()
64   Фрагмент с неоднозначным синтаксисом — ]
64   Операция — ;
66   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FAppleKeyboardController::ForceUpdatePressedKeysState)
68   Если (!bHandledKeyboardConnection && GCKeyboard.coalescedKeyboard)
70     Вызывает HandleKeyboardConnected()
73   Записывает в bIsInitialized значение true
75 Иначе
77   Вызывает UE_LOGF(LogAppleController, Warning, "GCKeyboard API is not available in the current OS version. Physical keyboad dupport via FAppleKeyboardController will not be available.")
```

<a id="sym-1170245"></a>

## FAppleKeyboardController::~FAppleKeyboardController

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 81 · function

```
FAppleKeyboardController::~FAppleKeyboardController()
```

AST с фрагментами · строки 81–103

```
83 Если (@available(macOS 11.0, iOS 14.0, tvOS 14.0, *))
85   Если (ConnectedEventObserverID)
87     Фрагмент с неоднозначным синтаксисом — [[NSNotificationCenter defaultCenter] removeObserver:ConnectedEventObserverID]
87     Операция — ;
90   Если (DisconnectedEventObserverID)
92     Фрагмент с неоднозначным синтаксисом — [[NSNotificationCenter defaultCenter] removeObserver:DisconnectedEventObserverID]
92     Операция — ;
95   Объявляет — GCKeyboardInput* KeyboardInput = GCKeyboard.coalescedKeyboard ? GCKeyboard.coalescedKeyboard.keyboardInput : nullptr;
96   Если (KeyboardInput)
98     Записывает в KeyboardInput.keyChangedHandler значение nil
101   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
```

<a id="sym-1170246"></a>

## FAppleKeyboardController::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 105 · function

```
void FAppleKeyboardController::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-1170247"></a>

## FAppleKeyboardController::IsPrintableChar

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 110 · function

```
bool FAppleKeyboardController::IsPrintableChar(TCHAR InChar) const
```

AST · строки 110–117

```
112 Объявляет — const bool bIsPrintableASCII = InChar >= 32 && InChar <= 126;
113 Объявляет — const bool bIsPrintableUnicode = InChar > 160;
114 Объявляет — const bool bIsBackspace = InChar == '\b';
115 Объявляет — const bool bIsEnter = InChar == '\n';
116 Возвращает bIsPrintableASCII || bIsPrintableUnicode || bIsBackspace || bIsEnter
```

<a id="sym-1170248"></a>

## FAppleKeyboardController::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 119 · function

```
void FAppleKeyboardController::SendControllerEvents()
```

AST · строки 119–135

```
121 Если (!bIsInitialized)
123   Завершает вызов без значения
126 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
127 Объявляет — FDeferredEvent CurrentEvent;
128 Цикл с условием — while (DeferredKeyEvents.Dequeue(CurrentEvent))
130   Вызывает UpdateEventTracking(CurrentEvent, CurrentTime)
131   Вызывает DispatchEvent(CurrentEvent)
134 Вызывает UpdateAndDispatchRepeatEvents()
```

<a id="sym-1170249"></a>

## FAppleKeyboardController::HandleKeyChangeEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 137 · function

```
void FAppleKeyboardController::HandleKeyChangeEvent(GCKeyCode keyCode,BOOL pressed)
```

AST · строки 137–153

```
139 Если (bIsKeyboardInhibited)
141   Завершает вызов без значения
144 Объявляет — FDeferredEvent NewKeyEvent;
145 Записывает в NewKeyEvent.KeyEventType значение pressed ? EKeyEvent::KeyDown : EKeyEvent::KeyUp
146 Записывает в NewKeyEvent.GCKeyCode значение keyCode
147 Записывает в NewKeyEvent.TranslatedKeyCode значение KeyCodeToPlatformCodeTranslator.IsBound() ? KeyCodeToPlatformCodeTranslator.Execute(*NewKeyEvent.GCKeyCode) : *NewKeyEvent.GCKeyCode
148 Записывает в NewKeyEvent.CharCode значение KeyCodeToCharTranslator.IsBound() ? KeyCodeToCharTranslator.Execute(*NewKeyEvent.GCKeyCode) : 0
150 Вызывает UE_LOGF(LogAppleController, Verbose, "[GC AppleKeyboardController %s] Key State Changed | GC KeyCode [%u] | State [%ls]", __func__, *NewKeyEvent.GCKeyCode, pressed ? TEXT("True") : TEXT("False"))
152 Вызывает DeferredKeyEvents.Enqueue(NewKeyEvent)
```

<a id="sym-1170250"></a>

## FAppleKeyboardController::QueueExternalKeyChangeEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 155 · function

```
void FAppleKeyboardController::QueueExternalKeyChangeEvent(const FDeferredEvent & InExternalKeyEvent)
```

AST · строки 155–165

```
157 Если (bIsKeyboardInhibited)
159   Завершает вызов без значения
162 Вызывает UE_LOGF(LogAppleController, Verbose, "[GC AppleKeyboardController %s] Key State Changed | KeyCode [%u] | State [%ls]", __func__, InExternalKeyEvent.TranslatedKeyCode, InExternalKeyEvent.KeyEventType == EKeyEvent::KeyDown ? TEXT("True") : TEXT("False"))
164 Вызывает DeferredKeyEvents.Enqueue(InExternalKeyEvent)
```

<a id="sym-1170251"></a>

## FAppleKeyboardController::QueueOneOffExternalKeyEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 167 · function

```
void FAppleKeyboardController::QueueOneOffExternalKeyEvent(const FDeferredEvent & InExternalKeyEvent)
```

AST · строки 167–183

```
169 Если (bIsKeyboardInhibited)
171   Завершает вызов без значения
174 Объявляет — FDeferredEvent EventCopy = InExternalKeyEvent;
176 Записывает в EventCopy.KeyEventType значение EKeyEvent::KeyDown
177 Вызывает QueueExternalKeyChangeEvent(EventCopy)
179 Записывает в EventCopy.KeyEventType значение EKeyEvent::KeyUp
180 Вызывает QueueExternalKeyChangeEvent(EventCopy)
182 Вызывает UE_LOGF(LogAppleController, Verbose, "[GC AppleKeyboardController %s] Key State Changed | KeyCode [%u] | State [%ls]", __func__, InExternalKeyEvent.TranslatedKeyCode, InExternalKeyEvent.KeyEventType == EKeyEvent::KeyDown ? TEXT("True") : TEXT("False"))
```

<a id="sym-1170252"></a>

## FAppleKeyboardController::GetModifierKeys

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 185 · function

```
FModifierKeysState FAppleKeyboardController::GetModifierKeys() const
```

Возвращает результат CurrentModifierKeys.ToUEModifierKeyStates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает CurrentModifierKeys.ToUEModifierKeyStates()
```

<a id="sym-1170253"></a>

## FAppleKeyboardController::SetGCKeyCodeToPlatformCodeTranslator

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 190 · function

```
void FAppleKeyboardController::SetGCKeyCodeToPlatformCodeTranslator(const FKeyCodeTranslator & InExternalTranslatorDelegate)
```

Выполняет присваивание KeyCodeToPlatformCodeTranslator из InExternalTranslatorDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в KeyCodeToPlatformCodeTranslator значение InExternalTranslatorDelegate
```

<a id="sym-1170254"></a>

## FAppleKeyboardController::SetGCKeyCodeToCharTranslator

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 195 · function

```
void FAppleKeyboardController::SetGCKeyCodeToCharTranslator(const FKeyCodeTranslator & InExternalTranslatorDelegate)
```

Выполняет присваивание KeyCodeToCharTranslator из InExternalTranslatorDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в KeyCodeToCharTranslator значение InExternalTranslatorDelegate
```

<a id="sym-1170255"></a>

## FAppleKeyboardController::ProcessModifierKeyEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 200 · function

```
void FAppleKeyboardController::ProcessModifierKeyEvent(const FDeferredEvent & InDeferredEvent)
```

AST · строки 200–215

```
203 Если (EModifierKeyFlags* MappedModifierFlag = ModifierKeysKeymap.Find(InDeferredEvent.TranslatedKeyCode))
205   Объявляет — EModifierKeyFlags ModifiedFlagRef = *MappedModifierFlag;
206   Если (InDeferredEvent.KeyEventType == EKeyEvent::KeyDown)
208     Вызывает EnumAddFlags(CurrentModifierKeys.ModifierFlags, ModifiedFlagRef)
210   Иначе
212     Вызывает EnumRemoveFlags(CurrentModifierKeys.ModifierFlags, ModifiedFlagRef)
```

<a id="sym-1170256"></a>

## FAppleKeyboardController::GetUpdatedKeyStateForKey

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 217 · function

```
FAppleKeyboardController::EKeyEvent FAppleKeyboardController::GetUpdatedKeyStateForKey(const FDeferredEvent & InDeferredEvent)
```

AST с фрагментами · строки 217–236

```
219 Объявляет — GCKeyboardInput* KeyboardInput = GCKeyboard.coalescedKeyboard ? GCKeyboard.coalescedKeyboard.keyboardInput : nullptr;
228 Если (!InDeferredEvent.GCKeyCode.IsSet() || !KeyboardInput || bIsKeyboardInhibited)
230   Возвращает EKeyEvent::KeyUp
233 Объявляет — GCControllerButtonInput* KeyInput = [KeyboardInput buttonForKeyCode: *InDeferredEvent.GCKeyCode];
235 Возвращает KeyInput && KeyInput.pressed ? EKeyEvent::KeyDown : EKeyEvent::KeyUp
```

<a id="sym-1170257"></a>

## FAppleKeyboardController::DispatchEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 238 · function

```
void FAppleKeyboardController::DispatchEvent(const FDeferredEvent & InDeferredEvent)
```

AST · строки 238–276

```
240 Вызывает UE_LOGF(LogAppleController, Verbose, "[GC AppleKeyboardController %s] KeyCode [%u] | Type [%ls] | Is Repeat [%ls]", __func__, InDeferredEvent.TranslatedKeyCode, InDeferredEvent.KeyEventType == EKeyEvent::KeyUp ? TEXT("UP") : TEXT("DOWN"), InDeferredEvent.bIsRepeat ? TEXT("True") : TEXT("False"))
248 Вызывает ProcessModifierKeyEvent(InDeferredEvent)
250 Выбор ветви — switch (InDeferredEvent.KeyEventType)
252   Ветка EKeyEvent::KeyUp
254     Вызывает MessageHandler->OnKeyUp(InDeferredEvent.TranslatedKeyCode, InDeferredEvent.CharCode, false)
255     Выходит из ближайшего цикла или switch — break;
257   Ветка EKeyEvent::KeyDown
259     Вызывает MessageHandler->OnKeyDown(InDeferredEvent.TranslatedKeyCode, InDeferredEvent.CharCode, InDeferredEvent.bIsRepeat)
262     Объявляет — const bool IsCMDPressed = EnumHasAnyFlags(CurrentModifierKeys.ModifierFlags, EModifierKeyFlags::LeftCommandDown) || EnumHasAnyFlags(CurrentModifierKeys.ModifierFlags, EModifierKeyFlags::RightCommandDown);
265     Если (!IsCMDPressed && IsPrintableChar((TCHAR)InDeferredEvent.CharCode))
267       Вызывает MessageHandler->OnKeyChar((TCHAR) InDeferredEvent.CharCode, InDeferredEvent.bIsRepeat)
269     Выходит из ближайшего цикла или switch — break;
271   Ветка EKeyEvent::Invalid
272   Ветка default
273     Вызывает ensure(false)
274     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170258"></a>

## FAppleKeyboardController::UpdateEventTracking

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 278 · function

```
void FAppleKeyboardController::UpdateEventTracking(const FDeferredEvent & InDeferredEvent,double CurrentTime)
```

AST · строки 278–299

```
280 Выбор ветви — switch (InDeferredEvent.KeyEventType)
282   Ветка EKeyEvent::KeyUp
284     Вызывает CurrentlyPressedKeyStates.Remove(InDeferredEvent.TranslatedKeyCode)
285     Выходит из ближайшего цикла или switch — break;
287   Ветка EKeyEvent::KeyDown
289     Объявляет — FDeferredEvent PressedKeyEventCopy = InDeferredEvent;
290     Записывает в PressedKeyEventCopy.LastRepeatTime значение CurrentTime
291     Вызывает CurrentlyPressedKeyStates.Add(InDeferredEvent.TranslatedKeyCode, PressedKeyEventCopy)
292     Выходит из ближайшего цикла или switch — break;
294   Ветка EKeyEvent::Invalid
295   Ветка default
296     Вызывает ensure(false)
297     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170259"></a>

## FAppleKeyboardController::UpdateAndDispatchRepeatEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 301 · function

```
void FAppleKeyboardController::UpdateAndDispatchRepeatEvents()
```

AST · строки 301–350

```
303 Если (bIsKeyboardInhibited)
305   Завершает вызов без значения
308 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
310 Объявляет — bool bForceStateUpdate = bNeedUpdatePressedKeyState.exchange(false);
314 Объявляет — TArray<FDeferredEvent, TInlineAllocator<32>> KeysUnpressedOutsideNormalLoop;
316 Перебор — for (TPair<uint32, FDeferredEvent>& PressedKeyEventWithId : CurrentlyPressedKeyStates)
318   Объявляет — double ElapsedTime = CurrentTime - PressedKeyEventWithId.Value.LastRepeatTime;
321   Объявляет — constexpr double InitialRepeatDelay = 0.7;
322   Объявляет — constexpr double RepeatInterval = 0.4;
324   Объявляет — const double DesiredRepeatInterval = FMath::IsNearlyZero(PressedKeyEventWithId.Value.LastRepeatTime) ? InitialRepeatDelay : RepeatInterval;
325   Если (ElapsedTime > DesiredRepeatInterval)
327     Записывает в PressedKeyEventWithId.Value.bIsRepeat значение true
328     Записывает в PressedKeyEventWithId.Value.LastRepeatTime значение CurrentTime
329     Вызывает DispatchEvent(PressedKeyEventWithId.Value)
332   Если (bForceStateUpdate)
334     Объявляет — EKeyEvent CurrentKeyState = GetUpdatedKeyStateForKey(PressedKeyEventWithId.Value);
336     Если (CurrentKeyState == EKeyEvent::KeyUp)
338       Объявляет — FDeferredEvent KeyEventCopy = PressedKeyEventWithId.Value;
339       Записывает в KeyEventCopy.KeyEventType значение CurrentKeyState
340       Вызывает KeysUnpressedOutsideNormalLoop.Emplace(KeyEventCopy)
345 Перебор — for (const FDeferredEvent& UnpressedKeyEvent : KeysUnpressedOutsideNormalLoop)
347   Вызывает DispatchEvent(UnpressedKeyEvent)
348   Вызывает CurrentlyPressedKeyStates.Remove(UnpressedKeyEvent.TranslatedKeyCode)
```

<a id="sym-1170260"></a>

## FAppleKeyboardController::HandleKeyboardConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 352 · function

```
void FAppleKeyboardController::HandleKeyboardConnected()
```

AST с фрагментами · строки 352–372

```
354 Вызывает UE_LOGF(LogAppleController, Verbose, "[GC AppleKeyboardController %s] Handling Keyboard Connection ", __func__)
356 Объявляет — GCKeyboardInput* KeyboardInput = GCKeyboard.coalescedKeyboard ? GCKeyboard.coalescedKeyboard.keyboardInput : nullptr;
358 Если (ensure(KeyboardInput))
360   Если (!EnumHasAnyFlags(InitializationFlags, EInitFlags::GCKeyboardKeyHandlerDisabled))
362     Операция — KeyboardInput.keyChangedHandler = ^(GCKeyboardInput* keyboard, GCDeviceButtonInput* key, GCKeyCode keyCode, BOOL pressed)
364     Вызывает this->HandleKeyChangeEvent(keyCode, pressed)
365     Операция — ;
368   Вызывает OnAvailabilityChanged().Broadcast()
370   Записывает в bHandledKeyboardConnection значение true
```

<a id="sym-1170261"></a>

## FAppleKeyboardController::HandleKeyboardDisconnected

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 374 · function

```
void FAppleKeyboardController::HandleKeyboardDisconnected()
```

AST · строки 374–386

```
376 Вызывает UE_LOGF(LogAppleController, Verbose, "[GC AppleKeyboardController %s] Handling Keyboard Disconnection ", __func__)
378 Вызывает OnAvailabilityChanged().Broadcast()
380 Если (!GCKeyboard.coalescedKeyboard)
382   Вызывает ForceUpdatePressedKeysState()
385 Записывает в bHandledKeyboardConnection значение false
```

<a id="sym-1170262"></a>

## FAppleKeyboardController::ForceUpdatePressedKeysState

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 388 · function

```
void FAppleKeyboardController::ForceUpdatePressedKeysState()
```

Выполняет присваивание bNeedUpdatePressedKeyState из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–392

```
391 Записывает в bNeedUpdatePressedKeyState значение true
```

<a id="sym-1170263"></a>

## FAppleKeyboardController::SetInhibited

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 394 · function

```
void FAppleKeyboardController::SetInhibited(bool bNewIsInhibited)
```

AST · строки 394–402

```
396 Если (bIsKeyboardInhibited != bNewIsInhibited)
398   Записывает в bIsKeyboardInhibited значение bNewIsInhibited
400   Вызывает ForceUpdatePressedKeysState()
```

<a id="sym-1170264"></a>

## FAppleKeyboardController::IsAnyKeyboardConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 404 · function

```
bool FAppleKeyboardController::IsAnyKeyboardConnected() const
```

AST с фрагментами · строки 404–414

```
406 Если (@available(macOS 11.0, iOS 14.0, tvOS 14.0, *))
408   Возвращает Apple::Cvars::bEnableGCKeyboardSupport && GCKeyboard.coalescedKeyboard != nullptr
410 Иначе
412   Возвращает false
```

<a id="sym-1170265"></a>

## FAppleKeyboardController::IncreaseModifierKeyMapAllocation

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 416 · function

```
void FAppleKeyboardController::IncreaseModifierKeyMapAllocation(int32 ElementCount)
```

AST · строки 416–424

```
418 Если (ElementCount < 0)
420   Завершает вызов без значения
423 Вызывает ModifierKeysKeymap.Reserve(ModifierKeysKeymap.Num() + ElementCount)
```

<a id="sym-1170266"></a>

## FAppleKeyboardController::AddModifierKeyMapping

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.cpp, строка 426 · function

```
void FAppleKeyboardController::AddModifierKeyMapping(uint32 KeyCode,EModifierKeyFlags ModifierFlag)
```

Передаёт управление ModifierKeysKeymap.Emplace с аргументами KeyCode, ModifierFlag. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает ModifierKeysKeymap.Emplace(KeyCode, ModifierFlag)
```

<a id="sym-1170267"></a>

## FAppleKeyboardController::FAppleKeyboardController

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 39 · prototype

```
EInitFlags FAppleKeyboardController::FAppleKeyboardController(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,EInitFlags InitFlags=EInitFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170268"></a>

## FAppleKeyboardController::~FAppleKeyboardController

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 40 · prototype

```
FAppleKeyboardController::~FAppleKeyboardController()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170245)

<a id="sym-1170269"></a>

## FAppleKeyboardController::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 46 · prototype

```
void FAppleKeyboardController::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170246)

Комментарий исходника

```
Sets the message handler to which any input even will be forwarded to
@param InMessageHandler New Message handler instance
```

<a id="sym-1170270"></a>

## FAppleKeyboardController::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 49 · prototype

```
void FAppleKeyboardController::SendControllerEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170248)

Комментарий исходника

```
Process and dispatches all queued key events to UE's input system
```

<a id="sym-1170271"></a>

## FAppleKeyboardController::GetModifierKeys

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 52 · prototype

```
FModifierKeysState FAppleKeyboardController::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170252)

Комментарий исходника

```
Returns the current state of all modifier keys
```

<a id="sym-1170272"></a>

## FAppleKeyboardController::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 54 · prototype

```
FAppleKeyboardController::DECLARE_DELEGATE_RetVal_OneParam(uint32,FKeyCodeTranslator,uint32)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (uint32,FKeyCodeTranslator,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1170273"></a>

## FAppleKeyboardController::SetGCKeyCodeToCharTranslator

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 60 · prototype

```
void FAppleKeyboardController::SetGCKeyCodeToCharTranslator(const FKeyCodeTranslator & InExternalTranslatorDelegate)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170254)

Комментарий исходника

```
Sets an external callback that will perform any key code translation from GC Keycodes to an ASCII character if needed.
@param InExternalTranslatorDelegate Callback that performs the transaltion
```

<a id="sym-1170274"></a>

## FAppleKeyboardController::SetGCKeyCodeToPlatformCodeTranslator

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 66 · prototype

```
void FAppleKeyboardController::SetGCKeyCodeToPlatformCodeTranslator(const FKeyCodeTranslator & InExternalTranslatorDelegate)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170253)

Комментарий исходника

```
Sets an external callback that will perform any key code translation from GC Keycodes to other keycode format if needed
@param InExternalTranslatorDelegate Callback that performs the transaltion
```

<a id="sym-1170275"></a>

## FAppleKeyboardController::ForceUpdatePressedKeysState

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 71 · prototype

```
void FAppleKeyboardController::ForceUpdatePressedKeysState()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170262)

Комментарий исходника

```
Sets a flag to make sure in the next update look any currently key tracked as being pressed, re-queries the pressed state from the GCKeyboard API
```

<a id="sym-1170276"></a>

## FAppleKeyboardController::SetInhibited

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 77 · prototype

```
void FAppleKeyboardController::SetInhibited(bool bNewIsInhibited)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170263)

Комментарий исходника

```
If set to true, keyboard input will be ignored 
@param bNewIsInhibited new inhibited state
```

<a id="sym-1170277"></a>

## FAppleKeyboardController::IsInhibited

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 80 · function

```
bool FAppleKeyboardController::IsInhibited() const
```

AST · строки 80–83

```
82 Возвращает bIsKeyboardInhibited
```

<a id="sym-1170278"></a>

## FAppleKeyboardController::IsAnyKeyboardConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 86 · prototype

```
bool FAppleKeyboardController::IsAnyKeyboardConnected() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170264)

Комментарий исходника

```
Returns true if any physical keyboard is connected
```

<a id="sym-1170279"></a>

## FAppleKeyboardController::DECLARE_MULTICAST_DELEGATE

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 88 · function

```
FAppleKeyboardController::DECLARE_MULTICAST_DELEGATE(FKeyboardAvailabilityChanged)
```

Границы Ctags · строки 88–96

```
95 Возвращает AvailabilityChangedDelegate
```

<a id="sym-1170280"></a>

## FAppleKeyboardController::QueueExternalKeyChangeEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 123 · prototype

```
void FAppleKeyboardController::QueueExternalKeyChangeEvent(const FDeferredEvent & InExternalKeyEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170250)

Комментарий исходника

```
Queues a key event built externally  to be dispatched in the game thread
@param Event to queue
```

<a id="sym-1170281"></a>

## FAppleKeyboardController::QueueOneOffExternalKeyEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 129 · prototype

```
void FAppleKeyboardController::QueueOneOffExternalKeyEvent(const FDeferredEvent & InExternalKeyEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170251)

Комментарий исходника

```
Queues a key event built externally to be dispatched in the game thread. The event will be transformed in its respective key up and key down events, to act as a one off key event
@param Event to queue
```

<a id="sym-1170282"></a>

## FAppleKeyboardController::IsPrintableChar

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 135 · prototype

```
bool FAppleKeyboardController::IsPrintableChar(TCHAR InChar) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170247)

Комментарий исходника

```
Evaluates a character to see if it is a printable character (ASCII or Unicode)
@return true if the character is printable
```

<a id="sym-1170283"></a>

## FAppleKeyboardController::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 150 · prototype

```
FAppleKeyboardController::FRIEND_ENUM_CLASS_FLAGS(EModifierKeyFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1170284"></a>

## FAppleKeyboardController::IncreaseModifierKeyMapAllocation

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 157 · prototype

```
void FAppleKeyboardController::IncreaseModifierKeyMapAllocation(int32 ElementCount)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170265)

Комментарий исходника

```
Increases the memory allocation of the modifier keys map container
by the specified number of elements. Use this if you expect to a known elements of mappings in a row
@param ElementCount Number of elements you need room for
```

<a id="sym-1170285"></a>

## FAppleKeyboardController::AddModifierKeyMapping

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 164 · prototype

```
void FAppleKeyboardController::AddModifierKeyMapping(uint32 KeyCode,EModifierKeyFlags ModifierFlag)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170266)

Комментарий исходника

```
Maps a specific key code to a key modifier flag
@param KeyCode Key code to map
@param ModifierFlag Modifier flag to map
```

<a id="sym-1170286"></a>

## FAppleKeyboardController::FInternalModifierKeyState::ToUEModifierKeyStates

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 181 · function

```
FModifierKeysState FAppleKeyboardController::FInternalModifierKeyState::ToUEModifierKeyStates() const
```

AST · строки 181–188

```
183 Возвращает FModifierKeysState(EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::LeftShiftDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::RightShiftDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::LeftControlDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::RightControlDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::LeftAltDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::RightAltDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::LeftCommandDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::RightCommandDown), EnumHasAnyFlags(ModifierFlags, EModifierKeyFlags::CapsLocked))
```

<a id="sym-1170287"></a>

## FAppleKeyboardController::RegisterGCKeyboardModifierKeyMappings

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 191 · prototype

```
void FAppleKeyboardController::RegisterGCKeyboardModifierKeyMappings()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170243)

<a id="sym-1170288"></a>

## FAppleKeyboardController::HandleKeyboardConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 193 · prototype

```
void FAppleKeyboardController::HandleKeyboardConnected()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170260)

<a id="sym-1170289"></a>

## FAppleKeyboardController::HandleKeyboardDisconnected

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 194 · prototype

```
void FAppleKeyboardController::HandleKeyboardDisconnected()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170261)

<a id="sym-1170290"></a>

## FAppleKeyboardController::HandleKeyChangeEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 195 · prototype

```
void FAppleKeyboardController::HandleKeyChangeEvent(GCKeyCode keyCode,BOOL pressed)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170249)

<a id="sym-1170291"></a>

## FAppleKeyboardController::GetUpdatedKeyStateForKey

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 197 · prototype

```
EKeyEvent FAppleKeyboardController::GetUpdatedKeyStateForKey(const FDeferredEvent & InDeferredEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170256)

<a id="sym-1170292"></a>

## FAppleKeyboardController::ProcessModifierKeyEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 199 · prototype

```
void FAppleKeyboardController::ProcessModifierKeyEvent(const FDeferredEvent & InDeferredEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170255)

<a id="sym-1170293"></a>

## FAppleKeyboardController::DispatchEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 200 · prototype

```
void FAppleKeyboardController::DispatchEvent(const FDeferredEvent & InDeferredEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170257)

<a id="sym-1170294"></a>

## FAppleKeyboardController::UpdateAndDispatchRepeatEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 201 · prototype

```
void FAppleKeyboardController::UpdateAndDispatchRepeatEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170259)

<a id="sym-1170295"></a>

## FAppleKeyboardController::UpdateEventTracking

Source/Runtime/ApplicationCore/Private/Apple/AppleKeyboardController.h, строка 202 · prototype

```
void FAppleKeyboardController::UpdateEventTracking(const FDeferredEvent & InDeferredEvent,double CurrentTime)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170258)

<a id="sym-1170296"></a>

## FAppleMouseController::FAppleMouseController

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 12 · function

```
FAppleMouseController::FAppleMouseController(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,EMouseControllerCapabilities InCapabilities)
```

AST с фрагментами · строки 12–37

```
12 Инициализирует — : MessageHandler(InMessageHandler), EnabledCapabilities(InCapabilities)
14 Если (@available(macOS 11.0, iOS 14.0, *))
16   Операция — ConnectedEventObserverID = [[NSNotificationCenter defaultCenter] addObserverForName:GCMouseDidConnectNotification object:nil queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification)
19   Вызывает HandleMouseConnected((GCMouse *) Notification.object)
19   Фрагмент с неоднозначным синтаксисом — ]
19   Операция — ;
21   Операция — DisconnectedEventObserverID = [[NSNotificationCenter defaultCenter] addObserverForName:GCMouseDidDisconnectNotification object:nil queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification)
24   Вызывает HandleMouseDisconnected()
24   Фрагмент с неоднозначным синтаксисом — ]
24   Операция — ;
26   Фрагмент с неоднозначным синтаксисом — for (GCMouse* ConnectedMouse in GCMouse.mice)
28   Вызывает HandleMouseConnected(ConnectedMouse)
31   Записывает в bIsInitialized значение true
33 Иначе
35   Вызывает UE_LOGF(LogAppleController, Warning, "GCMouse API is not available in the current OS version. Physical mouse support via FAppleMouseController will not be available.")
```

<a id="sym-1170297"></a>

## FAppleMouseController::~FAppleMouseController

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 39 · function

```
FAppleMouseController::~FAppleMouseController()
```

AST с фрагментами · строки 39–76

```
41 Если (@available(macOS 11.0, iOS 14.0, *))
43   Если (ConnectedEventObserverID)
45     Фрагмент с неоднозначным синтаксисом — [[NSNotificationCenter defaultCenter] removeObserver:ConnectedEventObserverID]
45     Операция — ;
48   Если (DisconnectedEventObserverID)
50     Фрагмент с неоднозначным синтаксисом — [[NSNotificationCenter defaultCenter] removeObserver:DisconnectedEventObserverID]
50     Операция — ;
54   Фрагмент с неоднозначным синтаксисом — for (GCMouse* ConnectedMouse in GCMouse.mice) { GCMouseInput* MouseInput = ConnectedMouse ? ConnectedMouse.mouseInput : nullptr; if (MouseInput) { MouseInput.mouseMovedHandler = nil; MouseInput.scroll.valueChangedHandler = nil; MouseInput.leftButton.pressedChangedHandler = nil; MouseInput.rightButton.pressedChangedHandler = nil; MouseInput.middleButton.pressedChangedHandler = nil; constexpr uint64 MaxAuxButtonIndex = EMouseButtons::Type::Invalid - EMouseButtons::Type::Thumb01; const uint64 CurrentMaxAuxButtonIndex = MaxAuxButtonIndex > MouseInput.auxiliaryButtons.count ? MouseInput.auxiliaryButtons.count : MaxAuxButtonIndex; for (uint64 AuxButtonIndex = 0; AuxButtonIndex < CurrentMaxAuxButtonIndex; AuxButtonIndex++) { MouseInput.auxiliaryButtons[AuxButtonIndex].pressedChangedHandler = nil; } } } }
```

<a id="sym-1170298"></a>

## FAppleMouseController::HandleMouseConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 78 · function

```
void FAppleMouseController::HandleMouseConnected(GCMouse * Mouse)
```

AST с фрагментами · строки 78–142

```
80 Вызывает UE_LOGF(LogAppleController, Log, "[%s] Handling physical mouse connection...", __func__)
82 Объявляет — GCMouseInput* MouseInput = Mouse ? Mouse.mouseInput : nullptr;
84 Если (ensure(MouseInput))
86   Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Movement))
88     Операция — MouseInput.mouseMovedHandler = ^(GCMouseInput * mouse, float deltaX, float deltaY)
90     Если (!bEnabled)
92       Завершает вызов без значения
94     Обновляет CurrentMovementState.MouseDeltaX операцией += с deltaX
95     Обновляет CurrentMovementState.MouseDeltaY операцией -= с deltaY
96     Операция — ;
99   Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Scroll))
101     Операция — MouseInput.scroll.valueChangedHandler = ^(GCControllerDirectionPad* dpad, float xValue, float yValue)
103     Если (!bEnabled)
105       Завершает вызов без значения
107     Обновляет CurrentMovementState.ScrollDelta операцией += с yValue
108     Операция — ;
111   Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Buttons))
113     Операция — MouseInput.leftButton.pressedChangedHandler = ^(GCControllerButtonInput* eventButton, float value, BOOL pressed)
115     Вызывает HandleKeyEvent(pressed, EMouseButtons::Type::Left)
116     Операция — ;
118     Операция — MouseInput.rightButton.pressedChangedHandler = ^(GCControllerButtonInput* eventButton, float value, BOOL pressed)
119     Вызывает HandleKeyEvent(pressed, EMouseButtons::Type::Right)
120     Операция — ;
122     Операция — MouseInput.middleButton.pressedChangedHandler = ^(GCControllerButtonInput* eventButton, float value, BOOL pressed)
124     Вызывает HandleKeyEvent(pressed, EMouseButtons::Type::Middle)
125     Операция — ;
127     Объявляет — constexpr uint64 MaxAuxButtonIndex = EMouseButtons::Type::Invalid - EMouseButtons::Type::Thumb01;
128     Объявляет — const uint64 CurrentMaxAuxButtonIndex = MaxAuxButtonIndex > MouseInput.auxiliaryButtons.count ? MouseInput.auxiliaryButtons.count : MaxAuxButtonIndex;
130     Цикл — for (uint64 AuxButtonIndex = 0; AuxButtonIndex < CurrentMaxAuxButtonIndex; AuxButtonIndex++)
132       Операция — MouseInput.auxiliaryButtons[AuxButtonIndex].pressedChangedHandler = ^(GCControllerButtonInput* eventButton, float value, BOOL pressed)
134       Объявляет — const EMouseButtons::Type TargetButton = static_cast<EMouseButtons::Type>(EMouseButtons::Type::Thumb01 + AuxButtonIndex);
135       Вызывает HandleKeyEvent(pressed, TargetButton)
136       Операция — ;
141 Вызывает AvailabilityChangedDelegate.Broadcast()
```

<a id="sym-1170299"></a>

## FAppleMouseController::HandleKeyEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 144 · function

```
void FAppleMouseController::HandleKeyEvent(bool bIsPressed,EMouseButtons::Type Button)
```

AST · строки 144–154

```
146 Если (!bEnabled)
148   Завершает вызов без значения
150 Объявляет — FDeferredKeyEvent KeyEvent;
151 Записывает в KeyEvent.ButtonID значение Button
152 Записывает в KeyEvent.Type значение bIsPressed ? EKeyEventType::Down : EKeyEventType::Up
153 Вызывает DeferredKeyEvents.Enqueue(KeyEvent)
```

<a id="sym-1170300"></a>

## FAppleMouseController::DispatchMovementUpdates

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 156 · function

```
void FAppleMouseController::DispatchMovementUpdates()
```

AST · строки 156–182

```
158 Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Movement))
160   Объявляет — FVector2D RawMovementDelta(CurrentMovementState.MouseDeltaX.exchange(0.0f), CurrentMovementState.MouseDeltaY.exchange(0.0f));
164   Обновляет RawMovementDelta операцией += с CurrentMovementState.PendingDeltaXY
165   Записывает в CurrentMovementState.PendingDeltaXY.X значение FMath::Fractional(RawMovementDelta.X)
166   Записывает в CurrentMovementState.PendingDeltaXY.Y значение FMath::Fractional(RawMovementDelta.Y)
168   Объявляет — FIntVector2 MovementDelta(FMath::TruncToInt(RawMovementDelta.X), FMath::TruncToInt(RawMovementDelta.Y));
170   Вызывает MessageHandler->OnRawMouseMove(MovementDelta.X, MovementDelta.Y)
171   Вызывает MessageHandler->OnMouseMove()
172   Вызывает MessageHandler->OnCursorSet()
174   Вызывает MovementDispatchedDelegate.Broadcast(MovementDelta)
177 Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Scroll))
179   Объявляет — const float ScrollDelta = CurrentMovementState.ScrollDelta.exchange(0.0f);
180   Вызывает MessageHandler->OnMouseWheel(ScrollDelta)
```

<a id="sym-1170301"></a>

## FAppleMouseController::DispatchKeyUpdates

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 184 · function

```
void FAppleMouseController::DispatchKeyUpdates()
```

AST · строки 184–191

```
186 Объявляет — FDeferredKeyEvent DeferredEvent;
187 Цикл с условием — while(DeferredKeyEvents.Dequeue(DeferredEvent))
189   Вызывает DispatchKeyUpdate(DeferredEvent)
```

<a id="sym-1170302"></a>

## FAppleMouseController::DispatchKeyUpdate

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 193 · function

```
void FAppleMouseController::DispatchKeyUpdate(const FDeferredKeyEvent & Event)
```

AST · строки 193–212

```
195 Выбор ветви — switch (Event.Type)
197   Ветка EKeyEventType::Up
199     Вызывает MessageHandler->OnMouseUp(Event.ButtonID)
200     Выходит из ближайшего цикла или switch — break;
202   Ветка EKeyEventType::Down
204     Вызывает MessageHandler->OnMouseDown(nullptr, Event.ButtonID)
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EKeyEventType::Invalid
208   Ветка default
209     Вызывает ensure(false)
210     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170303"></a>

## FAppleMouseController::HandleMouseDisconnected

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 214 · function

```
void FAppleMouseController::HandleMouseDisconnected()
```

AST · строки 214–219

```
216 Вызывает AvailabilityChangedDelegate.Broadcast()
218 Вызывает UE_LOGF(LogAppleController, Log, "[%s] Handling physical mouse disconnection...", __func__)
```

<a id="sym-1170304"></a>

## FAppleMouseController::SetEnabled

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 221 · function

```
void FAppleMouseController::SetEnabled(bool bInEnabled)
```

AST · строки 221–236

```
223 Если (bEnabled == bInEnabled)
225   Завершает вызов без значения
228 Вызывает UE_LOGF(LogAppleController, Verbose, "[%s] %ls", __func__, bInEnabled ? TEXT("Enabling") : TEXT("Disabling"))
230 Записывает в bEnabled значение bInEnabled
232 Если (!bInEnabled)
234   Записывает в bNeedFlushPendingState значение true
```

<a id="sym-1170305"></a>

## FAppleMouseController::IsEnabled

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 238 · function

```
bool FAppleMouseController::IsEnabled() const
```

AST · строки 238–241

```
240 Возвращает bEnabled
```

<a id="sym-1170306"></a>

## FAppleMouseController::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 243 · function

```
void FAppleMouseController::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-1170307"></a>

## FAppleMouseController::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 248 · function

```
void FAppleMouseController::SendControllerEvents()
```

AST · строки 248–269

```
250 Если (!bIsInitialized)
252   Завершает вызов без значения
255 Если (!bEnabled && !bNeedFlushPendingState.exchange(false))
257   Завершает вызов без значения
260 Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Movement | EMouseControllerCapabilities::Scroll))
262   Вызывает DispatchMovementUpdates()
265 Если (EnumHasAnyFlags(EnabledCapabilities, EMouseControllerCapabilities::Buttons))
267   Вызывает DispatchKeyUpdates()
```

<a id="sym-1170308"></a>

## FAppleMouseController::RebindMouseHandlers

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 271 · function

```
void FAppleMouseController::RebindMouseHandlers()
```

AST с фрагментами · строки 271–280

```
273 Если (@available(macOS 11.0, iOS 14.0, *))
275   Фрагмент с неоднозначным синтаксисом — for (GCMouse* ConnectedMouse in GCMouse.mice)
277   Вызывает HandleMouseConnected(ConnectedMouse)
```

<a id="sym-1170309"></a>

## FAppleMouseController::SuspendMovementHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 282 · function

```
void FAppleMouseController::SuspendMovementHandler()
```

AST с фрагментами · строки 282–295

```
284 Если (@available(macOS 11.0, iOS 14.0, *))
286   Фрагмент с неоднозначным синтаксисом — for (GCMouse* ConnectedMouse in GCMouse.mice) { GCMouseInput* MouseInput = ConnectedMouse ? ConnectedMouse.mouseInput : nullptr; if (MouseInput) { MouseInput.mouseMovedHandler = nil; } }
```

<a id="sym-1170310"></a>

## FAppleMouseController::IsAnyMouseConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.cpp, строка 297 · function

```
bool FAppleMouseController::IsAnyMouseConnected() const
```

AST с фрагментами · строки 297–305

```
299 Если (@available(macOS 11.0, iOS 14.0, *))
301   Возвращает GCMouse.mice.count > 0
304 Возвращает false
```

<a id="sym-1170311"></a>

## FAppleMouseController::FAppleMouseController

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 35 · prototype

```
FAppleMouseController::FAppleMouseController(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,EMouseControllerCapabilities InCapabilities=EMouseControllerCapabilities::All)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170296)

<a id="sym-1170312"></a>

## FAppleMouseController::~FAppleMouseController

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 37 · prototype

```
FAppleMouseController::~FAppleMouseController()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170297)

<a id="sym-1170313"></a>

## FAppleMouseController::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 43 · prototype

```
void FAppleMouseController::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170306)

Комментарий исходника

```
Sets the message handler to which any input even will be forwarded to
@param InMessageHandler New Message handler instance
```

<a id="sym-1170314"></a>

## FAppleMouseController::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 46 · prototype

```
void FAppleMouseController::SendControllerEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170307)

Комментарий исходника

```
Process and dispatches all queued key events to UE's input system
```

<a id="sym-1170315"></a>

## FAppleMouseController::SetEnabled

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 53 · prototype

```
void FAppleMouseController::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170304)

Комментарий исходника

```
Enables or disables mouse event accumulation and dispatch. Used it to in practice disable this controller,
but keeping it initialized
@param bInEnabled new enabled state
```

<a id="sym-1170316"></a>

## FAppleMouseController::IsEnabled

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 56 · prototype

```
bool FAppleMouseController::IsEnabled() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170305)

Комментарий исходника

```
Returns true if event accumulation and dispatch are active
```

<a id="sym-1170317"></a>

## FAppleMouseController::IsAnyMouseConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 58 · prototype

```
bool FAppleMouseController::IsAnyMouseConnected() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170310)

<a id="sym-1170318"></a>

## FAppleMouseController::RebindMouseHandlers

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 62 · prototype

```
void FAppleMouseController::RebindMouseHandlers()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170308)

Комментарий исходника

```
Re-enumerate connected mice and re-bind GCMouse handlers. Call after macOS state
 transitions (sleep, minimize) that may silently invalidate existing handlers.
```

<a id="sym-1170319"></a>

## FAppleMouseController::SuspendMovementHandler

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 66 · prototype

```
void FAppleMouseController::SuspendMovementHandler()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170309)

Комментарий исходника

```
Nil out the GCMouse movement handler on all connected mice so macOS routes
 mouse deltas back through NSEvent. Call from ReassociateMouseInput.
```

<a id="sym-1170320"></a>

## FAppleMouseController::DECLARE_MULTICAST_DELEGATE

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 68 · function

```
FAppleMouseController::DECLARE_MULTICAST_DELEGATE(FAvailabilityChanged)
```

Границы Ctags · строки 68–76

```
75 Возвращает AvailabilityChangedDelegate
```

<a id="sym-1170321"></a>

## FAppleMouseController::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 78 · function

```
FAppleMouseController::DECLARE_MULTICAST_DELEGATE_OneParam(FMouseMovementDispatched,FIntVector2)
```

Границы Ctags · строки 78–86

```
85 Возвращает MovementDispatchedDelegate
```

<a id="sym-1170322"></a>

## FAppleMouseController::DispatchMovementUpdates

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 106 · prototype

```
void FAppleMouseController::DispatchMovementUpdates()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170300)

<a id="sym-1170323"></a>

## FAppleMouseController::DispatchKeyUpdates

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 107 · prototype

```
void FAppleMouseController::DispatchKeyUpdates()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170301)

<a id="sym-1170324"></a>

## FAppleMouseController::DispatchKeyUpdate

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 108 · prototype

```
void FAppleMouseController::DispatchKeyUpdate(const FDeferredKeyEvent & Event)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170302)

<a id="sym-1170325"></a>

## FAppleMouseController::HandleMouseConnected

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 110 · prototype

```
void FAppleMouseController::HandleMouseConnected(GCMouse * Mouse)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170298)

<a id="sym-1170326"></a>

## FAppleMouseController::HandleMouseDisconnected

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 111 · prototype

```
void FAppleMouseController::HandleMouseDisconnected()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170303)

<a id="sym-1170327"></a>

## FAppleMouseController::HandleKeyEvent

Source/Runtime/ApplicationCore/Private/Apple/AppleMouseController.h, строка 112 · prototype

```
void FAppleMouseController::HandleKeyEvent(bool bIsPressed,EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170299)

<a id="sym-1170328"></a>

## IMPLEMENT_MODULE

Source/Runtime/ApplicationCore/Private/ApplicationCore.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ApplicationCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1170329"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAccessibility)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170330"></a>

## FGenericAccessibleMessageHandler::FGenericAccessibleMessageHandler

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 18 · function

```
FGenericAccessibleMessageHandler::FGenericAccessibleMessageHandler()
```

AST · строки 18–22

```
19 Инициализирует — : bApplicationIsAccessible(false) , bIsActive(false) , AccessibleUserRegistry(MakeShared<FGenericAccessibleUserRegistry>())
22 Пустое тело функции.
```

<a id="sym-1170331"></a>

## FGenericAccessibleMessageHandler::ApplicationIsAccessible

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 24 · function

```
bool FGenericAccessibleMessageHandler::ApplicationIsAccessible() const
```

AST · строки 24–27

```
26 Возвращает bApplicationIsAccessible && GAllowAccessibility
```

<a id="sym-1170332"></a>

## FGenericAccessibleMessageHandler::SetActive

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 29 · function

```
void FGenericAccessibleMessageHandler::SetActive(bool bActive)
```

AST · строки 29–47

```
31 Обновляет bActive операцией &= с GAllowAccessibility
32 Если (bActive != bIsActive)
34   Записывает в bIsActive значение bActive
36   Если (bIsActive)
38     Вызывает UE_LOGF(LogAccessibility, Verbose, "Enabling Accessibility")
39     Вызывает OnActivate()
41   Иначе
43     Вызывает OnDeactivate()
44     Вызывает UE_LOGF(LogAccessibility, Verbose, "Accessibility Disabled")
```

<a id="sym-1170333"></a>

## FGenericAccessibleUserRegistry::RegisterUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 49 · function

```
bool FGenericAccessibleUserRegistry::RegisterUser(const TSharedRef<FGenericAccessibleUser> & User)
```

AST · строки 49–60

```
51 Объявляет — const FAccessibleUserIndex UserIndex = User->GetIndex();
52 Если (!IsUserRegistered(UserIndex))
54   Вызывает UsersMap.Add(UserIndex, User)
55   Вызывает User->OnRegistered()
56   Возвращает true
58 Вызывает UE_LOGF(LogAccessibility, Verbose, "Registering accessible user %d failed. Another accessible user with accessible index %d already registered.", UserIndex, UserIndex)
59 Возвращает false
```

<a id="sym-1170334"></a>

## FGenericAccessibleUserRegistry::UnregisterUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 62 · function

```
bool FGenericAccessibleUserRegistry::UnregisterUser(const FAccessibleUserIndex UserIndex)
```

AST · строки 62–73

```
64 Объявляет — TSharedRef<FGenericAccessibleUser>* User = UsersMap.Find(UserIndex);
65 Если (User)
67   Вызывает (*User)->OnUnregistered()
68   Вызывает UsersMap.Remove(UserIndex)
69   Возвращает true
71 Вызывает UE_LOGF(LogAccessibility, Verbose, "Failed to unregister accessible user with accessible index %d. No accessible user with accessible index %d currently registered.", UserIndex, UserIndex)
72 Возвращает false
```

<a id="sym-1170335"></a>

## FGenericAccessibleUserRegistry::UnregisterAllUsers

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 75 · function

```
void FGenericAccessibleUserRegistry::UnregisterAllUsers()
```

AST · строки 75–82

```
77 Перебор — for (TPair<FAccessibleUserIndex, TSharedRef<FGenericAccessibleUser>>& UserPair : UsersMap)
79   Вызывает UserPair.Value->OnUnregistered()
81 Вызывает UsersMap.Empty()
```

<a id="sym-1170336"></a>

## FGenericAccessibleUserRegistry::IsUserRegistered

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 84 · function

```
bool FGenericAccessibleUserRegistry::IsUserRegistered(const FAccessibleUserIndex UserIndex) const
```

Возвращает результат UsersMap.Contains с аргументами UserIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает UsersMap.Contains(UserIndex)
```

<a id="sym-1170337"></a>

## FGenericAccessibleUserRegistry::GetUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 89 · function

```
TSharedPtr<FGenericAccessibleUser> FGenericAccessibleUserRegistry::GetUser(const FAccessibleUserIndex UserIndex) const
```

AST · строки 89–96

```
91 Если (IsUserRegistered(UserIndex))
93   Возвращает UsersMap[UserIndex]
95 Возвращает nullptr
```

<a id="sym-1170338"></a>

## FGenericAccessibleUserRegistry::GetNumberofUsers

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 98 · function

```
int32 FGenericAccessibleUserRegistry::GetNumberofUsers() const
```

Возвращает результат UsersMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает UsersMap.Num()
```

<a id="sym-1170339"></a>

## FGenericAccessibleUserRegistry::GetAllUsers

Source/Runtime/ApplicationCore/Private/GenericPlatform/Accessibility/GenericAccessibleInterfaces.cpp, строка 103 · function

```
TArray<TSharedRef<FGenericAccessibleUser>> FGenericAccessibleUserRegistry::GetAllUsers() const
```

AST · строки 103–112

```
105 Объявляет — TArray<TSharedRef<FGenericAccessibleUser>> AllUsers;
106 Вызывает AllUsers.Reserve(UsersMap.Num())
107 Перебор — for (const TPair<FAccessibleUserIndex, TSharedRef<FGenericAccessibleUser>>& UserPair : UsersMap)
109   Вызывает AllUsers.Add(UserPair.Value)
111 Возвращает AllUsers
```

<a id="sym-1170340"></a>

## UE::Cursor::CalculateDeltaWithAcceleration

Source/Runtime/ApplicationCore/Private/GenericPlatform/CursorUtils.cpp, строка 9 · function

```
float UE::Cursor::CalculateDeltaWithAcceleration(int32 Delta,float Sensitivity)
```

AST · строки 9–16

```
11 Объявляет — constexpr float NominalMovement = 20.0f;
12 Объявляет — const float Sign = (Delta > 0) ? 1.0f : -1.0f;
13 Объявляет — const float FDelta = (float)Delta;
15 Возвращает Sign * FMath::Max(FMath::Abs(FDelta), FMath::Abs(Sensitivity * FDelta * FDelta / NominalMovement))
```

<a id="sym-1170341"></a>

## FDynamicReleaseDeadZone::RefreshSettings

Source/Runtime/ApplicationCore/Private/GenericPlatform/GamepadUtils.cpp, строка 30 · function

```
void FDynamicReleaseDeadZone::RefreshSettings()
```

AST · строки 30–41

```
33 Если (!DynamicTriggerReleaseCVars::bAllowOverride)
35   Записывает в bHasOverride значение false
37 Если (!bHasOverride)
39   Записывает в DeadZone значение FMath::Clamp(DynamicTriggerReleaseCVars::DefaultDeadZone, 0.f, 1.f)
```

<a id="sym-1170342"></a>

## FDynamicReleaseDeadZone::OverrideDeadZone

Source/Runtime/ApplicationCore/Private/GenericPlatform/GamepadUtils.cpp, строка 43 · function

```
void FDynamicReleaseDeadZone::OverrideDeadZone(const float InDeadZone)
```

AST · строки 43–55

```
45 Если (DynamicTriggerReleaseCVars::bAllowOverride)
47   Записывает в bHasOverride значение true
48   Записывает в DeadZone значение FMath::Clamp(InDeadZone, 0.f, 1.f)
50 Иначе
50   Если (bHasOverride)
52     Записывает в bHasOverride значение false
53     Записывает в DeadZone значение FMath::Clamp(DynamicTriggerReleaseCVars::DefaultDeadZone, 0.f, 1.f)
```

<a id="sym-1170343"></a>

## FDynamicReleaseDeadZone::IsDynamicReleaseEnabled

Source/Runtime/ApplicationCore/Private/GenericPlatform/GamepadUtils.cpp, строка 57 · function

```
bool FDynamicReleaseDeadZone::IsDynamicReleaseEnabled() const
```

AST · строки 57–60

```
59 Возвращает DeadZone < 1.f
```

<a id="sym-1170344"></a>

## FDynamicReleaseDeadZone::IsPressed

Source/Runtime/ApplicationCore/Private/GenericPlatform/GamepadUtils.cpp, строка 62 · function

```
bool FDynamicReleaseDeadZone::IsPressed(const uint8 TriggerAnalog,const uint8 PreviousTriggerAnalog)
```

Возвращает результат IsPressed с аргументами TriggerAnalog, PreviousTriggerAnalog, TriggerAnalog > 0, PreviousTriggerAnalog > 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает IsPressed(TriggerAnalog, PreviousTriggerAnalog, TriggerAnalog > 0, PreviousTriggerAnalog > 0)
```

<a id="sym-1170345"></a>

## FDynamicReleaseDeadZone::IsPressed

Source/Runtime/ApplicationCore/Private/GenericPlatform/GamepadUtils.cpp, строка 67 · function

```
bool FDynamicReleaseDeadZone::IsPressed(const uint8 TriggerAnalog,const uint8 PreviousTriggerAnalog,const bool bIsSimplePressed,const bool bPreviousSimplePressed)
```

AST · строки 67–73

```
69 Записывает в bWasSimplePressed значение bPreviousSimplePressed
70 Записывает в bWasDynamicPressed значение PreviousTriggerAnalog > TriggerThreshold
72 Возвращает IsPressed(TriggerAnalog, bIsSimplePressed)
```

<a id="sym-1170346"></a>

## FDynamicReleaseDeadZone::IsPressed

Source/Runtime/ApplicationCore/Private/GenericPlatform/GamepadUtils.cpp, строка 75 · function

```
bool FDynamicReleaseDeadZone::IsPressed(const uint8 TriggerAnalog,const bool bIsSimplePressed)
```

AST · строки 75–125

```
77 Объявляет — bool bIsPressedResult = bIsSimplePressed;
80 Если (DeadZone < 1.f)
83   Объявляет — const bool bSimpleChanged = bIsSimplePressed != bWasSimplePressed;
84   Объявляет — const bool bDynamicPressed = TriggerAnalog > TriggerThreshold;
85   Объявляет — const bool bDynamicChanged = bDynamicPressed != bWasDynamicPressed;
87   Если (!bSimpleChanged)
89     Записывает в bIsPressedResult значение bDynamicPressed
92   Если (bSimpleChanged || bDynamicChanged)
95     Записывает в TriggerThreshold значение bIsPressedResult ? 0 : 255
98   Объявляет — const float RePressFactor = DynamicTriggerReleaseCVars::RePressFactor;
99   Объявляет — const float MinimumRePress = DynamicTriggerReleaseCVars::MinimumRePress;
102   Если (bIsPressedResult)
104     Объявляет — const float ReleaseThresholdOffset = FMath::Max(DeadZone, MinimumRePress);
105     Объявляет — const uint8 NewThreshold = (uint8)FMath::Max((int32)TriggerAnalog - (int32)(255 * ReleaseThresholdOffset) - 1, 0);
106     Записывает в TriggerThreshold значение FMath::Max(TriggerThreshold, NewThreshold)
108   Иначе
110     Объявляет — const float PressThresholdOffset = FMath::Max(DeadZone * RePressFactor, MinimumRePress);
111     Объявляет — const uint8 NewThreshold = (uint8)FMath::Min((int32)TriggerAnalog + (int32)(255 * PressThresholdOffset), 254);
112     Записывает в TriggerThreshold значение FMath::Min(TriggerThreshold, NewThreshold)
115   Записывает в bWasDynamicPressed значение bDynamicPressed
117 Иначе
119   Записывает в bWasDynamicPressed значение false
122 Записывает в bWasSimplePressed значение bIsSimplePressed
124 Возвращает bIsPressedResult
```

<a id="sym-1170347"></a>

## FGamepadKeyNames::Invalid

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 9 · prototype

```
const FGamepadKeyNames::Type FGamepadKeyNames::Invalid(NAME_None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170348"></a>

## UE::InputDeviceScope::Private::GetScopeStack

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 66 · function

```
TArrayInputDeviceScope & UE::InputDeviceScope::Private::GetScopeStack()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static thread_local TArrayInputDeviceScope ScopeStack;
69 Возвращает ScopeStack
```

<a id="sym-1170349"></a>

## FInputDeviceScope::FInputDeviceScope

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 73 · function

```
FInputDeviceScope::FInputDeviceScope(IInputDevice * InInputDevice,FName InInputDeviceName,int32 InHardwareDeviceHandle,FString InHardwareDeviceIdentifier)
```

AST · строки 73–83

```
74 Инициализирует — : InputDevice(InInputDevice) , InputDeviceName(InInputDeviceName) , HardwareDeviceHandle(InHardwareDeviceHandle) , HardwareDeviceIdentifier(InHardwareDeviceIdentifier)
79 Ветка препроцессора — #if UE_USE_LEGACY_INPUT_DEVICE_SCOPE
81   Вызывает UE::InputDeviceScope::Private::GetScopeStack().Add(this)
```

<a id="sym-1170350"></a>

## FInputDeviceScope::~FInputDeviceScope

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 85 · function

```
FInputDeviceScope::~FInputDeviceScope()
```

AST · строки 85–94

```
87 Ветка препроцессора — #if UE_USE_LEGACY_INPUT_DEVICE_SCOPE
88   Объявляет — UE::InputDeviceScope::Private::TArrayInputDeviceScope& ScopeStack = UE::InputDeviceScope::Private::GetScopeStack();
91   Вызывает ensureMsgf((ScopeStack.Num() > 0 && ScopeStack.Last() == this), TEXT("FInputDeviceScope was not destroyed in correct order!"))
92   Вызывает ScopeStack.Remove(this)
```

<a id="sym-1170351"></a>

## FInputDeviceScope::GetCurrent

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 96 · function

```
const FInputDeviceScope * FInputDeviceScope::GetCurrent()
```

AST · строки 96–104

```
98 Объявляет — UE::InputDeviceScope::Private::TArrayInputDeviceScope& ScopeStack = UE::InputDeviceScope::Private::GetScopeStack();
99 Если (ScopeStack.Num() > 0)
101   Возвращает ScopeStack.Last()
103 Возвращает nullptr
```

<a id="sym-1170352"></a>

## FSafeZoneConsoleVariables::FSafeZoneConsoleVariables

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 122 · function

```
FSafeZoneConsoleVariables::FSafeZoneConsoleVariables()
```

AST · строки 122–136

```
123 Инициализирует — : DebugSafeZoneRatioCVar( TEXT("r.DebugSafeZone.TitleRatio"), GDebugSafeZoneRatio, TEXT("The safe zone ratio that will be returned by FDisplayMetrics::GetDisplayMetrics on platforms that don't have a defined safe zone (0..1)\n") TEXT(" default: 1.0")) , DebugActionZoneRatioCVar( TEXT("r.DebugActionZone.ActionRatio"), GDebugActionZoneRatio, TEXT("The action zone ratio that will be returned by FDisplayMetrics::GetDisplayMetrics on platforms that don't have a defined safe zone (0..1)\n") TEXT(" default: 1.0"))
134 Вызывает DebugSafeZoneRatioCVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FSafeZoneConsoleVariables::OnDebugSafeZoneChanged))
135 Вызывает DebugActionZoneRatioCVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FSafeZoneConsoleVariables::OnDebugSafeZoneChanged))
```

<a id="sym-1170353"></a>

## FSafeZoneConsoleVariables::OnDebugSafeZoneChanged

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 138 · function

```
void FSafeZoneConsoleVariables::OnDebugSafeZoneChanged(IConsoleVariable * Var)
```

Передаёт управление FCoreDelegates::OnSafeFrameChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Broadcast()
```

<a id="sym-1170354"></a>

## FDisplayMetrics::GetMonitorWorkAreaFromPoint

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 146 · function

```
FPlatformRect FDisplayMetrics::GetMonitorWorkAreaFromPoint(const FVector2D & Point) const
```

AST · строки 146–158

```
148 Перебор — for (const FMonitorInfo& Info : MonitorInfo)
151   Если (Point.X >= Info.DisplayRect.Left && Point.X < Info.DisplayRect.Right && Point.Y >= Info.DisplayRect.Top && Point.Y < Info.DisplayRect.Bottom)
153     Возвращает Info.WorkArea
157 Возвращает FPlatformRect(0, 0, 0, 0)
```

<a id="sym-1170355"></a>

## FDisplayMetrics::GetClosestMonitorFromIDAndIndex

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 160 · function

```
int32 FDisplayMetrics::GetClosestMonitorFromIDAndIndex(const FString & MonitorID,int32 MonitorIndex) const
```

AST · строки 160–203

```
162 Если (!MonitorID.IsEmpty())
165   Цикл — for (int32 Index = 0, Num = MonitorInfo.Num(); Index < Num; ++Index)
167     Объявляет — const FMonitorInfo& Monitor = MonitorInfo[Index];
168     Если (Monitor.ID == MonitorID && Index == MonitorIndex)
170       Возвращает Index
175   Цикл — for (int32 Index = 0, Num = MonitorInfo.Num(); Index < Num; ++Index)
177     Объявляет — const FMonitorInfo& Monitor = MonitorInfo[Index];
178     Если (Monitor.ID == MonitorID)
180       Возвращает Index
186 Если (MonitorInfo.IsValidIndex(MonitorIndex))
188   Возвращает MonitorIndex
192 Цикл — for (int32 Index = 0, Num = MonitorInfo.Num(); Index < Num; ++Index)
194   Объявляет — const FMonitorInfo& Monitor = MonitorInfo[Index];
195   Если (Monitor.bIsPrimary)
197     Возвращает Index
202 Возвращает MonitorInfo.IsEmpty() ? -1 : 0
```

<a id="sym-1170356"></a>

## FDisplayMetrics::GetDebugTitleSafeZoneRatio

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 205 · function

```
float FDisplayMetrics::GetDebugTitleSafeZoneRatio()
```

AST · строки 205–208

```
207 Возвращает GDebugSafeZoneRatio
```

<a id="sym-1170357"></a>

## FDisplayMetrics::TryGetTitleSafeZoneOverwrite

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 210 · function

```
bool FDisplayMetrics::TryGetTitleSafeZoneOverwrite(FVector4 & InOutTitleSafePaddingSize)
```

AST с фрагментами · строки 210–227

```
212 Ветка препроцессора — #if PLATFORM_MAC
213   Если (CVarEnableSafeZoneOverrides.GetValueOnAnyThread())
215     Если (CVarEnableSafeZoneOverrides.GetValueOnGameThread())
215       Операция — 
218 Записывает в InOutTitleSafePaddingSize.X значение (float)PrimaryDisplayWidth * (1.0f - CVarSafeZoneRatioLeft.GetValueOnGameThread()) * 0.5f
219 Записывает в InOutTitleSafePaddingSize.Y значение (float)PrimaryDisplayHeight * (1.0f - CVarSafeZoneRatioTop.GetValueOnGameThread()) * 0.5f
220 Записывает в InOutTitleSafePaddingSize.Z значение (float)PrimaryDisplayWidth * (1.0f - CVarSafeZoneRatioRight.GetValueOnGameThread()) * 0.5f
221 Записывает в InOutTitleSafePaddingSize.W значение (float)PrimaryDisplayHeight * (1.0f - CVarSafeZoneRatioBottom.GetValueOnGameThread()) * 0.5f
223 Возвращает true
226 Возвращает false
```

<a id="sym-1170358"></a>

## FDisplayMetrics::GetDebugActionSafeZoneRatio

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 229 · function

```
float FDisplayMetrics::GetDebugActionSafeZoneRatio()
```

AST · строки 229–232

```
231 Возвращает GDebugActionZoneRatio
```

<a id="sym-1170359"></a>

## FDisplayMetrics::ApplyDefaultSafeZones

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 234 · function

```
void FDisplayMetrics::ApplyDefaultSafeZones()
```

AST · строки 234–254

```
237 Записывает в TitleSafePaddingSize значение FVector4(0.0f, 0.0f, 0.0f, 0.0f)
238 Если (!TryGetTitleSafeZoneOverwrite(TitleSafePaddingSize))
240   Объявляет — const float SafeZoneRatio = GetDebugTitleSafeZoneRatio();
241   Если (SafeZoneRatio < 1.0f)
243     Объявляет — const float HalfUnsafeRatio = (1.0f - SafeZoneRatio) * 0.5f;
244     Записывает в TitleSafePaddingSize значение FVector4((float)PrimaryDisplayWidth * HalfUnsafeRatio, (float)PrimaryDisplayHeight * HalfUnsafeRatio, (float)PrimaryDisplayWidth * HalfUnsafeRatio, (float)PrimaryDisplayHeight * HalfUnsafeRatio)
248 Объявляет — const float ActionSafeZoneRatio = GetDebugActionSafeZoneRatio();
249 Если (ActionSafeZoneRatio < 1.0f)
251   Объявляет — const float HalfUnsafeRatio = (1.0f - ActionSafeZoneRatio) * 0.5f;
252   Записывает в ActionSafePaddingSize значение FVector4((float)PrimaryDisplayWidth * HalfUnsafeRatio, (float)PrimaryDisplayHeight * HalfUnsafeRatio, (float)PrimaryDisplayWidth * HalfUnsafeRatio, (float)PrimaryDisplayHeight * HalfUnsafeRatio)
```

<a id="sym-1170360"></a>

## FDisplayMetrics::PrintToLog

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 256 · function

```
void FDisplayMetrics::PrintToLog() const
```

AST · строки 256–287

```
258 Вызывает UE_LOGF(LogInit, Log, "Display metrics:")
259 Вызывает UE_LOGF(LogInit, Log, "  PrimaryDisplayWidth: %d", PrimaryDisplayWidth)
260 Вызывает UE_LOGF(LogInit, Log, "  PrimaryDisplayHeight: %d", PrimaryDisplayHeight)
261 Вызывает UE_LOGF(LogInit, Log, "  PrimaryDisplayWorkAreaRect:")
262 Вызывает UE_LOGF(LogInit, Log, "    Left=%d, Top=%d, Right=%d, Bottom=%d", PrimaryDisplayWorkAreaRect.Left, PrimaryDisplayWorkAreaRect.Top, PrimaryDisplayWorkAreaRect.Right, PrimaryDisplayWorkAreaRect.Bottom)
266 Вызывает UE_LOGF(LogInit, Log, "  VirtualDisplayRect:")
267 Вызывает UE_LOGF(LogInit, Log, "    Left=%d, Top=%d, Right=%d, Bottom=%d", VirtualDisplayRect.Left, VirtualDisplayRect.Top, VirtualDisplayRect.Right, VirtualDisplayRect.Bottom)
271 Вызывает UE_LOGF(LogInit, Log, "  TitleSafePaddingSize: %ls", *TitleSafePaddingSize.ToString())
272 Вызывает UE_LOGF(LogInit, Log, "  ActionSafePaddingSize: %ls", *ActionSafePaddingSize.ToString())
274 Объявляет — const int NumMonitors = MonitorInfo.Num();
275 Вызывает UE_LOGF(LogInit, Log, "  Number of monitors: %d", NumMonitors)
277 Цикл — for (int MonitorIdx = 0; MonitorIdx < NumMonitors; ++MonitorIdx)
279   Объявляет — const FMonitorInfo & Info = MonitorInfo[MonitorIdx];
280   Вызывает UE_LOGF(LogInit, Log, "    Monitor %d", MonitorIdx)
281   Вызывает UE_LOGF(LogInit, Log, "      Name: %ls", *Info.Name)
282   Вызывает UE_LOGF(LogInit, Log, "      ID: %ls", *Info.ID)
283   Вызывает UE_LOGF(LogInit, Log, "      NativeWidth: %d", Info.NativeWidth)
284   Вызывает UE_LOGF(LogInit, Log, "      NativeHeight: %d", Info.NativeHeight)
285   Вызывает UE_LOGF(LogInit, Log, "      bIsPrimary: %ls", Info.bIsPrimary ? TEXT("true") : TEXT("false"))
```

<a id="sym-1170361"></a>

## GenericApplication::GenericApplication

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 289 · function

```
GenericApplication::GenericApplication(const TSharedPtr<ICursor> & InCursor)
```

AST · строки 289–297

```
290 Инициализирует — : Cursor(InCursor) , MessageHandler(MakeShareable(new FGenericApplicationMessageHandler())) #if WITH_ACCESSIBILITY , AccessibleMessageHandler(MakeShareable(new FGenericAccessibleMessageHandler()))
295 Пустое тело функции.
```

<a id="sym-1170362"></a>

## GenericApplication::~GenericApplication

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 298 · prototype

```
GenericApplication::~GenericApplication()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1170363"></a>

## GenericApplication::SetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 301 · function

```
void GenericApplication::SetAccessibleMessageHandler(const TSharedRef<FGenericAccessibleMessageHandler> & InAccessibleMessageHandler)
```

Выполняет присваивание AccessibleMessageHandler из InAccessibleMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в AccessibleMessageHandler значение InAccessibleMessageHandler
```

<a id="sym-1170364"></a>

## GenericApplication::GetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericApplication.cpp, строка 306 · function

```
TSharedRef<FGenericAccessibleMessageHandler> GenericApplication::GetAccessibleMessageHandler() const
```

AST · строки 306–309

```
308 Возвращает AccessibleMessageHandler
```

<a id="sym-1170365"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogConfigRules)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170366"></a>

## ConfigRulesUtil::RemoveSurrounds

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 15 · prototype

```
FStringView ConfigRulesUtil::RemoveSurrounds(FStringView Input,FStringView Entry,FStringView Exit)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170375)

<a id="sym-1170367"></a>

## ConfigRulesUtil::SubStr

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 16 · prototype

```
FStringView ConfigRulesUtil::SubStr(FStringView Input,int32 StartIdx,int32 EndIdx)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170376)

<a id="sym-1170368"></a>

## ConfigRulesUtil::IndexOf

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 17 · prototype

```
int32 ConfigRulesUtil::IndexOf(const FString & Input,FStringView Str,int32 FromIndex=0)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170377)

<a id="sym-1170369"></a>

## ConfigRulesUtil::ParseSegments

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 18 · prototype

```
TArray<FStringView> ConfigRulesUtil::ParseSegments(FStringView Input,FStringView Split,FStringView Entry,FStringView Exit)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170378)

<a id="sym-1170370"></a>

## ConfigRulesUtil::ExpandVariables

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 19 · prototype

```
FString ConfigRulesUtil::ExpandVariables(TMap<FString,FString> & Variables,FStringView Input)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170379)

<a id="sym-1170371"></a>

## ConfigRulesUtil::EvaluateConditions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 20 · prototype

```
bool ConfigRulesUtil::EvaluateConditions(TMap<FString,FString> & Variables,TArray<FStringView> & Conditions,FString & PreviousRegexMatch)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170381)

<a id="sym-1170372"></a>

## ConfigRulesUtil::EvaluateConditions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 21 · prototype

```
bool ConfigRulesUtil::EvaluateConditions(TMap<FString,FString> & Variables,TArray<FStringView> & Conditions)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170380)

<a id="sym-1170373"></a>

## FGenericConfigRules::ParseConfigRules

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 24 · function

```
TMap<FString,FString> FGenericConfigRules::ParseConfigRules(TConstArrayView<uint8> ConfigRulesData,TMap<FString,FString> && PredefinedVariables)
```

AST · строки 24–320

```
27 Операция — enum class EConfRuleState : uint8 { Run = 0, ExecTrue, FindElse, ExecFalse, FindEnd }
38 Объявляет — auto ConvertedString = StringCast<TCHAR>((const char*)ConfigRulesData.GetData(), ConfigRulesData.Num());
39 Объявляет — FStringView ConfigRules = FStringView(ConvertedString.Get(), ConvertedString.Length());
41 Объявляет — TMap<FString, FString> ConfigRuleVars;
42 Вызывает ConfigRuleVars.Append(MoveTemp(PredefinedVariables))
43 Объявляет — TArray<EConfRuleState> StateStack;
45 Объявляет — EConfRuleState CurrentState = EConfRuleState::Run;
46 Объявляет — int32 NestDepth = 0;
47 Объявляет — bool bAbort = false;
48 Вызывает UE::String::ParseLines(ConfigRules, [&ConfigRuleVars, &CurrentState, &StateStack, &NestDepth, &bAbort](FStringView Line) { FStringView line = Line.TrimStartAndEnd(); if (line.Len() < 1 || bAbort) { return; } if (line.StartsWith(TEXT("//"), ESearchCase::Type::CaseSensitive) || line.StartsWith(TEXT(";"), ESearchCase::Type::CaseSensitive)) { if (line.StartsWith(TEXT("// version:"))) { int32 configRulesVersion = 0; LexFromString(configRulesVersion, *FString(line.RightChop(11))); ConfigRuleVars.Add(TEXT("configRulesVersion"), FString::FromInt(configRulesVersion)); UE_LOGF(LogConfigRules, Log, "ConfigRules version: %d", configRulesVersion); } return; } // look for Command int32 index = INDEX_NONE; if (!line.FindChar(':', index)) { return; } FStringView Command = line.Left(index).TrimStartAndEnd(); line = line.RightChop(index + 1).TrimStartAndEnd(); // handle states switch (CurrentState) { case EConfRuleState::Run: { if (Command.Equals(TEXT("else")) || Command.Equals(TEXT("elseif")) || Command.Equals(TEXT("endif"))) { UE_LOGF(LogConfigRules, Error, "ConfigRules: unexpected %ls encountered!", *FString(Command)); } break; } case EConfRuleState::ExecTrue: { if (Command.Equals(TEXT("else"))) { CurrentState = EConfRuleState::FindEnd; } else if (Command.Equals(TEXT("endif"))) { CurrentState = StateStack.Pop(); } return; } case EConfRuleState::FindElse: { if (Command.Equals(TEXT("if"))) { NestDepth++; return; } if (NestDepth > 0) { if (Command.Equals(TEXT("endif"))) { NestDepth--; } return; } if (Command.Equals(TEXT("endif"))) { CurrentState = StateStack.Pop(); return; } if (Command.Equals(TEXT("else"))) { CurrentState = EConfRuleState::ExecFalse; return; } if (Command.Equals(TEXT("elseif"))) { CurrentState = EConfRuleState::FindEnd; TArray<FStringView> Conditions; UE::String::ParseTokensMultiple(line, TConstArrayView<TCHAR>({ ',','(',')' }), Conditions); if (Conditions.Num() > 0) { bool bConditionTrue = ConfigRulesUtil::EvaluateConditions(ConfigRuleVars, Conditions); CurrentState = bConditionTrue ? EConfRuleState::ExecTrue : EConfRuleState::FindElse; } } return; } case EConfRuleState::ExecFalse: { if (Command.Equals(TEXT("endif"))) { CurrentState = StateStack.Pop(); } if (Command.Equals(TEXT("else")) || Command.Equals(TEXT("elseif"))) { UE_LOGF(LogConfigRules, Error, "ConfigRules: unexpected %ls while handling false condition!", *FString(Command)); } return; } case EConfRuleState::FindEnd: { if (Command.Equals(TEXT("if"))) { NestDepth++; } else if (Command.Equals(TEXT("endif"))) { if (NestDepth > 0) { NestDepth--; } else { CurrentState = StateStack.Pop(); } } return; } default: UE_LOGF(LogConfigRules, Error, "ConfigRules: unknown state!"); return; } // handle commands if (Command.Equals(TEXT("set"))) { // set:(a=b[,c=d,...]) TArray<FStringView> Sets = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(line, TEXT("("), TEXT(")")), TEXT(","), TEXT("(\")"), TEXT(")\")")); for (FStringView Assignment : Sets) { TArray<FStringView> KeyValue = ConfigRulesUtil::ParseSegments(Assignment, TEXT("="), TEXT("\""), TEXT("\"")); if (KeyValue.Num() == 2) { FStringView Key = ConfigRulesUtil::RemoveSurrounds(KeyValue[0], TEXT("\""), TEXT("\"")); FString Value = ConfigRulesUtil::ExpandVariables(ConfigRuleVars, ConfigRulesUtil::RemoveSurrounds(KeyValue[1], TEXT("\""), TEXT("\""))); check(!Key.IsEmpty()); if (Key.StartsWith(TEXT("APPEND_"))) { Key = Key.RightChop(7); if (FString* Found = ConfigRuleVars.Find(FString(Key))) { Value = (*Found) + Value; } ConfigRuleVars.Add(FString(Key), Value); } else { ConfigRuleVars.Add(FString(Key), Value); } } } } else if (Command.Equals(TEXT("clear"))) { // clear:(a[,b,...]) TArray<FStringView> Sets = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(Line, TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\"")); for (FStringView Key : Sets) { ConfigRuleVars.Remove(FString(ConfigRulesUtil::RemoveSurrounds(Key, TEXT("\""), TEXT("\"")))); } } else if (Command.Equals(TEXT("chipset"))) { // not supported here. } else if (Command.Equals(TEXT("if"))) { // if:(SourceType=SRC_DeviceMake,CompareType=CMP_Equal,MatchString="samsung") // ... commands for true for all conditions // elseif:(SourceType=SRC_DeviceMake,CompareType=CMP_Equal,MatchString="Google") // ... commands for true for all conditions // else: // ... commands for false for any condition // end: StateStack.Push(CurrentState); CurrentState = EConfRuleState::FindEnd; TArray<FStringView> Conditions = ConfigRulesUtil::ParseSegments(Line, TEXT(","), TEXT("(\""), TEXT(")\"")); if (!Conditions.IsEmpty()) { const bool bConditionTrue = ConfigRulesUtil::EvaluateConditions(ConfigRuleVars, Conditions); CurrentState = bConditionTrue ? EConfRuleState::ExecTrue : EConfRuleState::FindElse; } } else if (Command.Equals(TEXT("condition"))) { // condition:((SourceType=SRC_DeviceMake,CompareType=CMP_Equal,MatchString="samsung")),(SourceType=,CompareType=,MatchString=),...]),(a=b[,c=d,...]),(a[,b,...]) // if all the conditions are true, execute the optional sets and/or clears TArray<FStringView> ConditionAndSets = ConfigRulesUtil::ParseSegments(line, TEXT(","), TEXT("(\""), TEXT(")\"")); int32 SetSize = ConditionAndSets.Num(); if (SetSize == 2 || SetSize == 3) { TArray<FStringView> Conditions = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(ConditionAndSets[0], TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\"")); TArray<FStringView> Sets = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(ConditionAndSets[1], TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\"")); TArray<FStringView> Clears = (SetSize == 3) ? ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(ConditionAndSets[2], TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\"")) : TArray<FStringView>(); bool bConditionTrue = ConfigRulesUtil::EvaluateConditions(ConfigRuleVars, Conditions); if (bConditionTrue) { // run the sets for (FStringView Assignment : Sets) { TArray<FStringView> KeyValue = ConfigRulesUtil::ParseSegments(Assignment, TEXT("="), TEXT("\""), TEXT("\"")); if (KeyValue.Num() == 2) { FStringView Key = ConfigRulesUtil::RemoveSurrounds(KeyValue[0], TEXT("\""), TEXT("\"")); FString Value = ConfigRulesUtil::ExpandVariables(ConfigRuleVars, ConfigRulesUtil::RemoveSurrounds(KeyValue[1], TEXT("\""), TEXT("\""))); check(!Key.IsEmpty()); if (Key.StartsWith(TEXT("APPEND_"))) { Key = Key.RightChop(7); if (FString* Found = ConfigRuleVars.Find(FString(Key))) { Value = (*Found) + Value; } ConfigRuleVars.Add(FString(Key), Value); } else { ConfigRuleVars.Add(FString(Key), Value); } } } // run the clears for (FStringView Key : Clears) { ConfigRuleVars.Remove(FString(ConfigRulesUtil::RemoveSurrounds(Key, TEXT("\""), TEXT("\"")))); } } } } // see if log message requested static const FString LogStr("log"); if (FString* Found = ConfigRuleVars.Find(LogStr)) { UE_LOGF(LogConfigRules, Log, "ConfigRules log output:\n %ls", **Found); ConfigRuleVars.Remove(LogStr); } // check if requested to dump variables to the log static const FString DumpVarsStr("dumpvars"); if (FString* Found = ConfigRuleVars.Find(DumpVarsStr)) { ConfigRuleVars.Remove(DumpVarsStr); UE_LOGF(LogConfigRules, Log, "ConfigRules vars:"); for (TPair<FString, FString> VarEntry : ConfigRuleVars) { UE_LOGF(LogConfigRules, Log, "%ls = %ls", *VarEntry.Key, *VarEntry.Value); } } // if there was a raised error or break, stop const bool HasError = ConfigRuleVars.Contains(TEXT("error")); const bool HasBreak = ConfigRuleVars.Contains(TEXT("break")); // stop if user wants to break if (HasBreak || HasError) { UE_LOGF(LogConfigRules, Warning, "Config rules aborting parse due to %ls.", HasBreak ? TEXT("break command") : TEXT("error")); bAbort = true; } })
319 Возвращает ConfigRuleVars
```

<a id="sym-1170374"></a>

## FGenericConfigRules::ParseConfigRules::__anon2a93d1ae0102

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 50 · function

```
FGenericConfigRules::ParseConfigRules::__anon2a93d1ae0102(FStringView Line)
```

Лямбда AST · строки 50–317

```
49 Захват лямбды — [&ConfigRuleVars, &CurrentState, &StateStack, &NestDepth, &bAbort]
51 Объявляет — FStringView line = Line.TrimStartAndEnd();
52 Если (line.Len() < 1 || bAbort)
54   Завершает вызов без значения
56 Если (line.StartsWith(TEXT("//"), ESearchCase::Type::CaseSensitive) || line.StartsWith(TEXT(";"), ESearchCase::Type::CaseSensitive))
58   Если (line.StartsWith(TEXT("// version:")))
60     Объявляет — int32 configRulesVersion = 0;
61     Вызывает LexFromString(configRulesVersion, *FString(line.RightChop(11)))
62     Вызывает ConfigRuleVars.Add(TEXT("configRulesVersion"), FString::FromInt(configRulesVersion))
63     Вызывает UE_LOGF(LogConfigRules, Log, "ConfigRules version: %d", configRulesVersion)
65   Завершает вызов без значения
69 Объявляет — int32 index = INDEX_NONE;
70 Если (!line.FindChar(':', index))
72   Завершает вызов без значения
74 Объявляет — FStringView Command = line.Left(index).TrimStartAndEnd();
75 Записывает в line значение line.RightChop(index + 1).TrimStartAndEnd()
78 Выбор ветви — switch (CurrentState)
80   Ветка EConfRuleState::Run
82     Если (Command.Equals(TEXT("else")) || Command.Equals(TEXT("elseif")) || Command.Equals(TEXT("endif")))
84       Вызывает UE_LOGF(LogConfigRules, Error, "ConfigRules: unexpected %ls encountered!", *FString(Command))
86     Выходит из ближайшего цикла или switch — break;
89   Ветка EConfRuleState::ExecTrue
91     Если (Command.Equals(TEXT("else")))
93       Записывает в CurrentState значение EConfRuleState::FindEnd
95     Иначе
95       Если (Command.Equals(TEXT("endif")))
97         Записывает в CurrentState значение StateStack.Pop()
99     Завершает вызов без значения
102   Ветка EConfRuleState::FindElse
104     Если (Command.Equals(TEXT("if")))
106       Операция — NestDepth++
107       Завершает вызов без значения
109     Если (NestDepth > 0)
111       Если (Command.Equals(TEXT("endif")))
113         Операция — NestDepth--
115       Завершает вызов без значения
117     Если (Command.Equals(TEXT("endif")))
119       Записывает в CurrentState значение StateStack.Pop()
120       Завершает вызов без значения
122     Если (Command.Equals(TEXT("else")))
124       Записывает в CurrentState значение EConfRuleState::ExecFalse
125       Завершает вызов без значения
127     Если (Command.Equals(TEXT("elseif")))
129       Записывает в CurrentState значение EConfRuleState::FindEnd
131       Объявляет — TArray<FStringView> Conditions;
132       Вызывает UE::String::ParseTokensMultiple(line, TConstArrayView<TCHAR>({ ',','(',')' }), Conditions)
133       Если (Conditions.Num() > 0)
135         Объявляет — bool bConditionTrue = ConfigRulesUtil::EvaluateConditions(ConfigRuleVars, Conditions);
136         Записывает в CurrentState значение bConditionTrue ? EConfRuleState::ExecTrue : EConfRuleState::FindElse
139     Завершает вызов без значения
141   Ветка EConfRuleState::ExecFalse
143     Если (Command.Equals(TEXT("endif")))
145       Записывает в CurrentState значение StateStack.Pop()
147     Если (Command.Equals(TEXT("else")) || Command.Equals(TEXT("elseif")))
149       Вызывает UE_LOGF(LogConfigRules, Error, "ConfigRules: unexpected %ls while handling false condition!", *FString(Command))
151     Завершает вызов без значения
153   Ветка EConfRuleState::FindEnd
155     Если (Command.Equals(TEXT("if")))
157       Операция — NestDepth++
159     Иначе
159       Если (Command.Equals(TEXT("endif")))
161         Если (NestDepth > 0)
163           Операция — NestDepth--
165         Иначе
167           Записывает в CurrentState значение StateStack.Pop()
170     Завершает вызов без значения
172   Ветка default
173     Вызывает UE_LOGF(LogConfigRules, Error, "ConfigRules: unknown state!")
174     Завершает вызов без значения
178 Если (Command.Equals(TEXT("set")))
181   Объявляет — TArray<FStringView> Sets = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(line, TEXT("("), TEXT(")")), TEXT(","), TEXT("(\")"), TEXT(")\")"));
182   Перебор — for (FStringView Assignment : Sets)
184     Объявляет — TArray<FStringView> KeyValue = ConfigRulesUtil::ParseSegments(Assignment, TEXT("="), TEXT("\""), TEXT("\""));
185     Если (KeyValue.Num() == 2)
187       Объявляет — FStringView Key = ConfigRulesUtil::RemoveSurrounds(KeyValue[0], TEXT("\""), TEXT("\""));
188       Объявляет — FString Value = ConfigRulesUtil::ExpandVariables(ConfigRuleVars, ConfigRulesUtil::RemoveSurrounds(KeyValue[1], TEXT("\""), TEXT("\"")));
189       Вызывает check(!Key.IsEmpty())
190       Если (Key.StartsWith(TEXT("APPEND_")))
192         Записывает в Key значение Key.RightChop(7)
193         Если (FString* Found = ConfigRuleVars.Find(FString(Key)))
195           Записывает в Value значение (*Found) + Value
197         Вызывает ConfigRuleVars.Add(FString(Key), Value)
199       Иначе
201         Вызывает ConfigRuleVars.Add(FString(Key), Value)
206 Иначе
206   Если (Command.Equals(TEXT("clear")))
209     Объявляет — TArray<FStringView> Sets = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(Line, TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\""));
210     Перебор — for (FStringView Key : Sets)
212       Вызывает ConfigRuleVars.Remove(FString(ConfigRulesUtil::RemoveSurrounds(Key, TEXT("\""), TEXT("\""))))
215   Иначе
215     Если (Command.Equals(TEXT("chipset")))
219     Иначе
219       Если (Command.Equals(TEXT("if")))
228         Вызывает StateStack.Push(CurrentState)
229         Записывает в CurrentState значение EConfRuleState::FindEnd
231         Объявляет — TArray<FStringView> Conditions = ConfigRulesUtil::ParseSegments(Line, TEXT(","), TEXT("(\""), TEXT(")\""));
232         Если (!Conditions.IsEmpty())
234           Объявляет — const bool bConditionTrue = ConfigRulesUtil::EvaluateConditions(ConfigRuleVars, Conditions);
235           Записывает в CurrentState значение bConditionTrue ? EConfRuleState::ExecTrue : EConfRuleState::FindElse
238       Иначе
238         Если (Command.Equals(TEXT("condition")))
242           Объявляет — TArray<FStringView> ConditionAndSets = ConfigRulesUtil::ParseSegments(line, TEXT(","), TEXT("(\""), TEXT(")\""));
243           Объявляет — int32 SetSize = ConditionAndSets.Num();
244           Если (SetSize == 2 || SetSize == 3)
246             Объявляет — TArray<FStringView> Conditions = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(ConditionAndSets[0], TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\""));
247             Объявляет — TArray<FStringView> Sets = ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(ConditionAndSets[1], TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\""));
248             Объявляет — TArray<FStringView> Clears = (SetSize == 3) ? ConfigRulesUtil::ParseSegments(ConfigRulesUtil::RemoveSurrounds(ConditionAndSets[2], TEXT("("), TEXT(")")), TEXT(","), TEXT("(\""), TEXT(")\"")) : TArray<FStringView>();
250             Объявляет — bool bConditionTrue = ConfigRulesUtil::EvaluateConditions(ConfigRuleVars, Conditions);
252             Если (bConditionTrue)
255               Перебор — for (FStringView Assignment : Sets)
257                 Объявляет — TArray<FStringView> KeyValue = ConfigRulesUtil::ParseSegments(Assignment, TEXT("="), TEXT("\""), TEXT("\""));
258                 Если (KeyValue.Num() == 2)
260                   Объявляет — FStringView Key = ConfigRulesUtil::RemoveSurrounds(KeyValue[0], TEXT("\""), TEXT("\""));
261                   Объявляет — FString Value = ConfigRulesUtil::ExpandVariables(ConfigRuleVars, ConfigRulesUtil::RemoveSurrounds(KeyValue[1], TEXT("\""), TEXT("\"")));
262                   Вызывает check(!Key.IsEmpty())
263                   Если (Key.StartsWith(TEXT("APPEND_")))
265                     Записывает в Key значение Key.RightChop(7)
266                     Если (FString* Found = ConfigRuleVars.Find(FString(Key)))
268                       Записывает в Value значение (*Found) + Value
270                     Вызывает ConfigRuleVars.Add(FString(Key), Value)
272                   Иначе
274                     Вызывает ConfigRuleVars.Add(FString(Key), Value)
280               Перебор — for (FStringView Key : Clears)
282                 Вызывает ConfigRuleVars.Remove(FString(ConfigRulesUtil::RemoveSurrounds(Key, TEXT("\""), TEXT("\""))))
288 Объявляет — static const FString LogStr("log");
289 Если (FString* Found = ConfigRuleVars.Find(LogStr))
291   Вызывает UE_LOGF(LogConfigRules, Log, "ConfigRules log output:\n %ls", **Found)
292   Вызывает ConfigRuleVars.Remove(LogStr)
296 Объявляет — static const FString DumpVarsStr("dumpvars");
297 Если (FString* Found = ConfigRuleVars.Find(DumpVarsStr))
299   Вызывает ConfigRuleVars.Remove(DumpVarsStr)
300   Вызывает UE_LOGF(LogConfigRules, Log, "ConfigRules vars:")
301   Перебор — for (TPair<FString, FString> VarEntry : ConfigRuleVars)
303     Вызывает UE_LOGF(LogConfigRules, Log, "%ls = %ls", *VarEntry.Key, *VarEntry.Value)
308 Объявляет — const bool HasError = ConfigRuleVars.Contains(TEXT("error"));
309 Объявляет — const bool HasBreak = ConfigRuleVars.Contains(TEXT("break"));
312 Если (HasBreak || HasError)
314   Вызывает UE_LOGF(LogConfigRules, Warning, "Config rules aborting parse due to %ls.", HasBreak ? TEXT("break command") : TEXT("error"))
315   Записывает в bAbort значение true
```

<a id="sym-1170375"></a>

## ConfigRulesUtil::RemoveSurrounds

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 322 · function

```
FStringView ConfigRulesUtil::RemoveSurrounds(FStringView Input,FStringView Entry,FStringView Exit)
```

AST · строки 322–333

```
324 Если (Input.Len() >= 2 && Entry.Len() > 0 && Entry.Len() == Exit.Len())
326   Объявляет — FStringView Ret = UE::String::RemoveFromEnd(UE::String::RemoveFromStart(Input, Entry), Exit);
327   Если (Ret.Len() == (Input.Len() - (Entry.Len() * 2)))
329     Возвращает Ret
332 Возвращает Input
```

<a id="sym-1170376"></a>

## ConfigRulesUtil::SubStr

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 335 · function

```
FStringView ConfigRulesUtil::SubStr(FStringView Input,int32 StartIdx,int32 EndIdx)
```

AST · строки 335–338

```
337 Возвращает Input.Left(EndIdx).RightChop(StartIdx)
```

<a id="sym-1170377"></a>

## ConfigRulesUtil::IndexOf

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 340 · function

```
int32 ConfigRulesUtil::IndexOf(const FString & Input,FStringView Str,int32 FromIndex)
```

Возвращает результат Input.Find с аргументами Str, ESearchCase::CaseSensitive, ESearchDir::FromStart, FromIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает Input.Find(Str, ESearchCase::CaseSensitive, ESearchDir::FromStart, FromIndex)
```

<a id="sym-1170378"></a>

## ConfigRulesUtil::ParseSegments

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 346 · function

```
TArray<FStringView> ConfigRulesUtil::ParseSegments(FStringView Input,FStringView Split,FStringView Entry,FStringView Exit)
```

AST · строки 346–397

```
348 Объявляет — TArray<FStringView> Output;
349 Объявляет — TArray<int32> EntryStack;
351 Объявляет — int32 StartIndex = 0;
352 Объявляет — int32 ScanIndex = 0;
353 Объявляет — int32 ExitIndex = INDEX_NONE;
354 Объявляет — int32 InputLength = Input.Len();
356 Цикл с условием — while (ScanIndex < InputLength)
358   Объявляет — FStringView Scan = SubStr(Input, ScanIndex, ScanIndex + 1);
360   Если (Scan.Equals(Split) && EntryStack.Num() == 0)
362     Вызывает Output.Add(SubStr(Input, StartIndex, ScanIndex).TrimStartAndEnd())
363     Операция — ScanIndex++
364     Записывает в StartIndex значение ScanIndex
365     Переходит к следующей итерации — continue;
367   Операция — ScanIndex++
369   Если (Scan.Equals(TEXT("\\")))
371     Операция — ScanIndex++
372     Переходит к следующей итерации — continue;
375   Если (EntryStack.Num() > 0 && Exit.Find(Scan) == ExitIndex)
377     Объявляет — int32 StackLength = EntryStack.Num() - 1;
378     Вызывает EntryStack.RemoveAt(StackLength)
379     Записывает в ExitIndex значение StackLength > 0 ? EntryStack[StackLength - 1] : INDEX_NONE
380     Переходит к следующей итерации — continue;
383   Объявляет — int32 EntryIndex = Entry.Find(Scan);
384   Если (EntryIndex >= 0)
386     Вызывает EntryStack.Add(EntryIndex)
387     Записывает в ExitIndex значение EntryIndex
388     Переходит к следующей итерации — continue;
391 Если (StartIndex < InputLength)
393   Вызывает Output.Add(Input.RightChop(StartIndex).TrimStartAndEnd())
396 Возвращает Output
```

<a id="sym-1170379"></a>

## ConfigRulesUtil::ExpandVariables

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 399 · function

```
FString ConfigRulesUtil::ExpandVariables(TMap<FString,FString> & Variables,FStringView Input)
```

AST · строки 399–430

```
401 Объявляет — FString Result(Input);
402 Объявляет — int32 Idx;
403 Цикл — for (Idx = IndexOf(Result, TEXT("$(")); Idx != INDEX_NONE; Idx = IndexOf(Result, TEXT("$("), Idx))
406   Объявляет — int32 EndIdx = IndexOf(Result, TEXT(")"), Idx + 2);
407   Если (EndIdx == INDEX_NONE)
409     Выходит из ближайшего цикла или switch — break;
413   Объявляет — FStringView VarKey = SubStr(Result, Idx + 2, EndIdx);
416   Если (FString* VarValue = Variables.Find(FString(VarKey)))
419     Записывает в Result значение SubStr(Result, 0, Idx) + (*VarValue) + Result.RightChop(EndIdx + 1)
421   Иначе
424     Записывает в Idx значение EndIdx + 1
425     Переходит к следующей итерации — continue;
429 Возвращает Result
```

<a id="sym-1170380"></a>

## ConfigRulesUtil::EvaluateConditions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 432 · function

```
bool ConfigRulesUtil::EvaluateConditions(TMap<FString,FString> & Variables,TArray<FStringView> & Conditions)
```

AST · строки 432–436

```
434 Объявляет — FString PrevRegEx;
435 Возвращает EvaluateConditions(Variables, Conditions, PrevRegEx)
```

<a id="sym-1170381"></a>

## ConfigRulesUtil::EvaluateConditions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericConfigRules.cpp, строка 438 · function

```
bool ConfigRulesUtil::EvaluateConditions(TMap<FString,FString> & Variables,TArray<FStringView> & Conditions,FString & PreviousRegexMatch)
```

AST · строки 438–621

```
440 Объявляет — bool bConditionTrue = true;
441 Перебор — for (FStringView Condition : Conditions)
443   Объявляет — FString SourceType;
444   Объявляет — FString CompareType;
445   Объявляет — FString MatchString;
448   Объявляет — TArray<FStringView> Groups = ParseSegments(RemoveSurrounds(Condition, TEXT("("), TEXT(")")), TEXT(","), TEXT("\""), TEXT("\""));
449   Перебор — for (FStringView Group : Groups)
451     Объявляет — TArray<FStringView> KeyValue = ParseSegments(Group, TEXT("="), TEXT("\""), TEXT("\""));
452     Если (KeyValue.Num() == 2)
454       Объявляет — FStringView Key = RemoveSurrounds(KeyValue[0], TEXT("\""), TEXT("\""));
455       Объявляет — FStringView Value = RemoveSurrounds(KeyValue[1], TEXT("\""), TEXT("\""));
457       Если (Key.Equals(TEXT("SourceType")))
459         Записывает в SourceType значение Value
461       Иначе
461         Если (Key.Equals(TEXT("CompareType")))
463           Записывает в CompareType значение Value
465         Иначе
465           Если (Key.Equals(TEXT("MatchString")))
467             Записывает в MatchString значение Value
472   Объявляет — FString Source;
473   Если (SourceType.Equals(TEXT("SRC_PreviousRegexMatch")))
475     Записывает в Source значение PreviousRegexMatch
477   Иначе
477     Если (SourceType.Equals(TEXT("SRC_CommandLine")))
479       Вызывает checkNoEntry()
481     Иначе
481       Если (FString* Found = Variables.Find(SourceType))
483         Записывает в Source значение *Found
485       Иначе
485         Если (SourceType.Equals(TEXT("[EXIST]")))
487           Записывает в Source значение MatchString
489         Иначе
491           Записывает в bConditionTrue значение false
492           Выходит из ближайшего цикла или switch — break;
496   Если (CompareType.Equals(TEXT("CMP_Exist")))
498     Если (!Variables.Contains(Source))
500       Записывает в bConditionTrue значение false
501       Выходит из ближайшего цикла или switch — break;
504   Иначе
504     Если (CompareType.Equals(TEXT("CMP_NotExist")))
506       Если (Variables.Contains(Source))
508         Записывает в bConditionTrue значение false
509         Выходит из ближайшего цикла или switch — break;
512     Иначе
512       Если (CompareType.Equals(TEXT("CMP_Equal")))
514         Если (!Source.Equals(MatchString))
516           Записывает в bConditionTrue значение false
517           Выходит из ближайшего цикла или switch — break;
520       Иначе
520         Если (CompareType.Equals(TEXT("CMP_NotEqual")))
522           Если (Source.Equals(MatchString))
524             Записывает в bConditionTrue значение false
525             Выходит из ближайшего цикла или switch — break;
528         Иначе
528           Если (CompareType.Equals(TEXT("CMP_EqualIgnore")))
530             Если (!Source.ToLower().Equals(MatchString.ToLower()))
532               Записывает в bConditionTrue значение false
533               Выходит из ближайшего цикла или switch — break;
536           Иначе
536             Если (CompareType.Equals(TEXT("CMP_NotEqualIgnore")))
538               Если (Source.ToLower().Equals(MatchString.ToLower()))
540                 Записывает в bConditionTrue значение false
541                 Выходит из ближайшего цикла или switch — break;
544             Иначе
544               Если (CompareType.Equals(TEXT("CMP_Regex")))
546                 Объявляет — const FRegexPattern RegexPattern(MatchString);
547                 Объявляет — FRegexMatcher RegexMatcher(RegexPattern, Source);
549                 Если (RegexMatcher.FindNext())
551                   Объявляет — FString Captured = RegexMatcher.GetCaptureGroup(1);
552                   Записывает в PreviousRegexMatch значение Captured.IsEmpty() ? RegexMatcher.GetCaptureGroup(0) : Captured
554                 Иначе
556                   Записывает в bConditionTrue значение false
557                   Выходит из ближайшего цикла или switch — break;
560               Иначе
562                 Объявляет — bool bNumericOperands = true;
563                 Объявляет — float SourceFloat = 0.0f;
564                 Объявляет — float MatchFloat = 0.0f;
567                 Записывает в bNumericOperands значение LexTryParseString(SourceFloat, *Source)
568                 Записывает в bNumericOperands значение LexTryParseString(MatchFloat, *MatchString) && bNumericOperands
571                 Если (CompareType.EndsWith(TEXT("Ignore")))
573                   Записывает в bNumericOperands значение false
574                   Записывает в CompareType значение SubStr(CompareType, 0, CompareType.Len() - 6)
576                   Записывает в Source значение Source.ToLower()
577                   Записывает в MatchString значение MatchString.ToLower()
580                 Если (CompareType.Equals(TEXT("CMP_Less")))
582                   Если ((bNumericOperands && (SourceFloat >= MatchFloat)) || (!bNumericOperands && (Source.Compare(MatchString) >= 0)))
584                     Записывает в bConditionTrue значение false
585                     Выходит из ближайшего цикла или switch — break;
588                 Иначе
588                   Если (CompareType.Equals(TEXT("CMP_LessEqual")))
590                     Если ((bNumericOperands && (SourceFloat > MatchFloat)) || (!bNumericOperands && (Source.Compare(MatchString) > 0)))
592                       Записывает в bConditionTrue значение false
593                       Выходит из ближайшего цикла или switch — break;
596                   Иначе
596                     Если (CompareType.Equals(TEXT("CMP_Greater")))
598                       Если ((bNumericOperands && (SourceFloat <= MatchFloat)) || (!bNumericOperands && (Source.Compare(MatchString) <= 0)))
600                         Записывает в bConditionTrue значение false
601                         Выходит из ближайшего цикла или switch — break;
604                     Иначе
604                       Если (CompareType.Equals(TEXT("CMP_GreaterEqual")))
606                         Если ((bNumericOperands && (SourceFloat < MatchFloat)) || (!bNumericOperands && (Source.Compare(MatchString) < 0)))
608                           Записывает в bConditionTrue значение false
609                           Выходит из ближайшего цикла или switch — break;
612                       Иначе
614                         Записывает в bConditionTrue значение false
615                         Выходит из ближайшего цикла или switch — break;
620 Возвращает bConditionTrue
```

<a id="sym-1170382"></a>

## FGenericPlatformApplicationMisc::AreNativeGesturesEnabled

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 50 · function

```
bool FGenericPlatformApplicationMisc::AreNativeGesturesEnabled()
```

Возвращает результат CVarEnableNativeGestureRecognition.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает CVarEnableNativeGestureRecognition.GetValueOnAnyThread()
```

<a id="sym-1170383"></a>

## FGenericPlatformApplicationMisc::PreInit

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 55 · function

```
void FGenericPlatformApplicationMisc::PreInit()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1170384"></a>

## FGenericPlatformApplicationMisc::Init

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 59 · function

```
void FGenericPlatformApplicationMisc::Init()
```

AST · строки 59–63

```
61 Записывает в ClipboardCopyShim значение &FPlatformApplicationMisc::ClipboardCopy
62 Записывает в ClipboardPasteShim значение &FPlatformApplicationMisc::ClipboardPaste
```

<a id="sym-1170385"></a>

## FGenericPlatformApplicationMisc::PostInit

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 65 · function

```
void FGenericPlatformApplicationMisc::PostInit()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1170386"></a>

## FGenericPlatformApplicationMisc::TearDown

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 69 · function

```
void FGenericPlatformApplicationMisc::TearDown()
```

AST · строки 69–73

```
71 Записывает в ClipboardCopyShim значение nullptr
72 Записывает в ClipboardPasteShim значение nullptr
```

<a id="sym-1170387"></a>

## FGenericPlatformApplicationMisc::CreateConsoleOutputDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 75 · function

```
class:FOutputDeviceConsole * FGenericPlatformApplicationMisc::CreateConsoleOutputDevice()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–78

```
77 Возвращает nullptr
```

<a id="sym-1170388"></a>

## FGenericPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 80 · function

```
class:FOutputDeviceError * FGenericPlatformApplicationMisc::GetErrorOutputDevice()
```

Возвращает результат FPlatformOutputDevices::GetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FPlatformOutputDevices::GetError()
```

<a id="sym-1170389"></a>

## FGenericPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 85 · function

```
class:FFeedbackContext * FGenericPlatformApplicationMisc::GetFeedbackContext()
```

Возвращает результат FPlatformOutputDevices::GetFeedbackContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FPlatformOutputDevices::GetFeedbackContext()
```

<a id="sym-1170390"></a>

## FGenericPlatformApplicationMisc::CreatePlatformInputDeviceManager

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 90 · function

```
IPlatformInputDeviceMapper * FGenericPlatformApplicationMisc::CreatePlatformInputDeviceManager()
```

AST · строки 90–93

```
92 Возвращает new FGenericPlatformInputDeviceMapper(/* bUsingControllerIdAsUserId = */ true, /* bShouldBroadcastLegacyDelegates = */ true)
```

<a id="sym-1170391"></a>

## FGenericPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 95 · function

```
GenericApplication * FGenericPlatformApplicationMisc::CreateApplication()
```

AST · строки 95–98

```
97 Возвращает new GenericApplication( nullptr )
```

<a id="sym-1170392"></a>

## FGenericPlatformApplicationMisc::RequestMinimize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 100 · function

```
void FGenericPlatformApplicationMisc::RequestMinimize()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1170393"></a>

## FGenericPlatformApplicationMisc::IsThisApplicationForeground

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 104 · function

```
bool FGenericPlatformApplicationMisc::IsThisApplicationForeground()
```

AST · строки 104–108

```
106 Вызывает UE_LOGF(LogHAL, Fatal, "FGenericPlatformProcess::IsThisApplicationForeground not implemented on this platform")
107 Возвращает false
```

<a id="sym-1170394"></a>

## FGenericPlatformApplicationMisc::RequiresVirtualKeyboard

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 110 · function

```
bool FGenericPlatformApplicationMisc::RequiresVirtualKeyboard()
```

AST · строки 110–113

```
112 Возвращает PLATFORM_HAS_TOUCH_MAIN_SCREEN || bAllowVirtualKeyboard
```

<a id="sym-1170395"></a>

## FGenericPlatformApplicationMisc::GetScreenPixelColor

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 115 · function

```
FLinearColor FGenericPlatformApplicationMisc::GetScreenPixelColor(const FVector2D & InScreenPos,float InGamma)
```

AST · строки 115–118

```
117 Возвращает FLinearColor::Black
```

<a id="sym-1170396"></a>

## FGenericPlatformApplicationMisc::IsHighDPIAwarenessEnabled

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 120 · function

```
bool FGenericPlatformApplicationMisc::IsHighDPIAwarenessEnabled()
```

Результат определяет оператор != для левого операнда bEnableHighDPIAwareness и правого операнда 0.

AST · строки 120–123

```
122 Возвращает bEnableHighDPIAwareness != 0
```

<a id="sym-1170397"></a>

## FGenericPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 125 · function

```
void FGenericPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

AST · строки 125–128

```
126 Пустое тело функции.
```

<a id="sym-1170398"></a>

## FGenericPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 129 · function

```
void FGenericPlatformApplicationMisc::ClipboardPaste(class FString & Dest)
```

AST · строки 129–132

```
131 Записывает в Dest значение FString()
```

<a id="sym-1170399"></a>

## FGenericPlatformApplicationMisc::ComputePhysicalScreenData

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 134 · function

```
void FGenericPlatformApplicationMisc::ComputePhysicalScreenData()
```

AST · строки 134–147

```
136 Записывает в CachedPhysicalScreenAccuracy значение FPlatformApplicationMisc::ComputePhysicalScreenDensity(CachedPhysicalScreenDensity)
137 Если (CachedPhysicalScreenAccuracy == EScreenPhysicalAccuracy::Unknown)
141   Записывает в CachedPhysicalScreenDensity значение 96
144 Записывает в CachedPhysicalScreenDimensionsAccuracy значение FPlatformApplicationMisc::ComputePhysicalScreenDimensions(CachedPhysicalScreenDimensions, CachedPhysicalScreenSize)
146 Записывает в CachedPhysicalScreenData значение true
```

<a id="sym-1170400"></a>

## FGenericPlatformApplicationMisc::ComputePhysicalScreenDensity

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 149 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::ComputePhysicalScreenDensity(int32 & ScreenDensity)
```

AST · строки 149–153

```
151 Записывает в ScreenDensity значение 0
152 Возвращает EScreenPhysicalAccuracy::Unknown
```

<a id="sym-1170401"></a>

## FGenericPlatformApplicationMisc::ComputePhysicalScreenDimensions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 155 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::ComputePhysicalScreenDimensions(FVector2f & OutScreenDimensions,float & OutScreenSize)
```

AST · строки 155–160

```
157 Записывает в OutScreenDimensions значение FVector2f::ZeroVector
158 Записывает в OutScreenSize значение 0.f
159 Возвращает EScreenPhysicalAccuracy::Unknown
```

<a id="sym-1170402"></a>

## FGenericPlatformApplicationMisc::GetPhysicalScreenDensity

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 162 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::GetPhysicalScreenDensity(int32 & ScreenDensity)
```

AST · строки 162–171

```
164 Если (!CachedPhysicalScreenData)
166   Вызывает ComputePhysicalScreenData()
169 Записывает в ScreenDensity значение CachedPhysicalScreenDensity
170 Возвращает CachedPhysicalScreenAccuracy
```

<a id="sym-1170403"></a>

## FGenericPlatformApplicationMisc::GetPhysicalScreenDimensions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 173 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::GetPhysicalScreenDimensions(FVector2f & OutScreenDimensions)
```

AST · строки 173–182

```
175 Если (!CachedPhysicalScreenData)
177   Вызывает ComputePhysicalScreenData()
180 Записывает в OutScreenDimensions значение CachedPhysicalScreenDimensions
181 Возвращает CachedPhysicalScreenDimensionsAccuracy
```

<a id="sym-1170404"></a>

## FGenericPlatformApplicationMisc::GetPhysicalScreenSize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformApplicationMisc.cpp, строка 184 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::GetPhysicalScreenSize(float & OutScreenSize)
```

AST · строки 184–193

```
186 Если (!CachedPhysicalScreenData)
188   Вызывает ComputePhysicalScreenData()
191 Записывает в OutScreenSize значение CachedPhysicalScreenSize
192 Возвращает CachedPhysicalScreenDimensionsAccuracy
```

<a id="sym-1170405"></a>

## FGenericPlatformRHIFramePacer::GetFramePaceFromSyncInterval

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformFramePacer.cpp, строка 7 · function

```
int32 FGenericPlatformRHIFramePacer::GetFramePaceFromSyncInterval()
```

AST · строки 7–20

```
9 Объявляет — int32 SyncInterval = 0;
10 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("rhi.SyncInterval"));
11 Если (ensure(SyncIntervalCVar != nullptr))
13   Записывает в SyncInterval значение SyncIntervalCVar->GetInt()
16 Если (SyncInterval <= 0)
17   Возвращает 0
19 Возвращает FPlatformMisc::GetMaxRefreshRate() / FMath::Clamp(SyncInterval, 1, FPlatformMisc::GetMaxSyncInterval())
```

<a id="sym-1170406"></a>

## FGenericPlatformRHIFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformFramePacer.cpp, строка 22 · function

```
bool FGenericPlatformRHIFramePacer::SupportsFramePace(int32 QueryFramePace)
```

AST · строки 22–35

```
24 Если (QueryFramePace < 0)
25   Возвращает false
27 Если (QueryFramePace == 0)
28   Возвращает true
30 Если (FPlatformMisc::GetMaxRefreshRate() % QueryFramePace != 0)
31   Возвращает false
33 Объявляет — int32 TargetSyncInterval = FPlatformMisc::GetMaxRefreshRate() / QueryFramePace;
34 Возвращает TargetSyncInterval <= FPlatformMisc::GetMaxSyncInterval()
```

<a id="sym-1170407"></a>

## FGenericPlatformRHIFramePacer::SetFramePaceToSyncInterval

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformFramePacer.cpp, строка 37 · function

```
int32 FGenericPlatformRHIFramePacer::SetFramePaceToSyncInterval(int32 InFramePace)
```

AST · строки 37–50

```
39 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("rhi.SyncInterval"));
40 Если (SupportsFramePace(InFramePace) && ensure(SyncIntervalCVar != nullptr))
42   Объявляет — int32 NewSyncInterval = InFramePace > 0 ? FMath::Clamp(FPlatformMisc::GetMaxRefreshRate() / InFramePace, 1, FPlatformMisc::GetMaxSyncInterval()) : 0;
46   Вызывает SyncIntervalCVar->Set(NewSyncInterval, ECVF_SetByCode)
49 Возвращает GetFramePace()
```

<a id="sym-1170408"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogInputDeviceMapper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170409"></a>

## UE::Input::GetCachedMaxUserCount

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 25 · function

```
int32 UE::Input::GetCachedMaxUserCount()
```

AST с фрагментами · строки 25–48

```
28 Если (CachedMaxUserCount == -1)
30   Объявляет — int32 ConfigInt = -1;
31   Объявляет — const FString InputSettingsSection = FString::Printf(TEXT("InputPlatformSettings_%s InputPlatformSettings"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()));
32   Объявляет — static const TCHAR* DeviceMappingPolicyName = TEXT("MaxPlatformUserCount");
34   Если (GConfig->GetInt(*InputSettingsSection, DeviceMappingPolicyName, OUT ConfigInt, GInputIni))
36     Записывает в CachedMaxUserCount значение ConfigInt
38   Иначе
42     Вызывает ensureAlwaysMsgf(false, TEXT("Unable to find MaxPlatformUserCount from config, a max of 8 will be used."))
43     Записывает в CachedMaxUserCount значение 8
47 Возвращает CachedMaxUserCount
```

<a id="sym-1170410"></a>

## UE::Input::GetDeviceMappingPolicyFromConfig

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 57 · function

```
EInputDeviceMappingPolicy UE::Input::GetDeviceMappingPolicyFromConfig()
```

AST с фрагментами · строки 57–83

```
59 Если (CachedDevicePolicy == EInputDeviceMappingPolicy::Invalid)
61   Объявляет — int32 PolicyInt = -1;
62   Объявляет — const FString InputSettingsSection = FString::Printf(TEXT("InputPlatformSettings_%s InputPlatformSettings"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()));
63   Объявляет — static const TCHAR* DeviceMappingPolicyName = TEXT("input.DeviceMappingPolicy");
65   Если (GConfig->GetInt(*InputSettingsSection, DeviceMappingPolicyName, OUT PolicyInt, GInputIni))
67     Записывает в CachedDevicePolicy значение static_cast<EInputDeviceMappingPolicy>(PolicyInt)
69   Иначе
72     Ветка препроцессора — #if PLATFORM_DESKTOP
73       Вызывает ensureMsgf(false, TEXT("Unable to find an input device mapping policy, PrimaryUserSharesKeyboardAndFirstGamepad will be used."))
74       Записывает в CachedDevicePolicy значение EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad
75       Ветка препроцессора — #else
76         Вызывает ensureMsgf(false, TEXT("Unable to find an input device mapping policy, UseManagedPlatformLogin will be used."))
77         Записывает в CachedDevicePolicy значение EInputDeviceMappingPolicy::UseManagedPlatformLogin
82 Возвращает CachedDevicePolicy
```

<a id="sym-1170411"></a>

## LexToString

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 86 · function

```
FString LexToString(const EInputDeviceMappingPolicy Policy)
```

AST · строки 86–98

```
88 Выбор ветви — switch (Policy)
90   Ветка EInputDeviceMappingPolicy::Invalid
90     Возвращает TEXT("Invalid")
91   Ветка EInputDeviceMappingPolicy::UseManagedPlatformLogin
91     Возвращает TEXT("UseManagedPlatformLogin")
92   Ветка EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad
92     Возвращает TEXT("PrimaryUserSharesKeyboardAndFirstGamepad")
93   Ветка EInputDeviceMappingPolicy::CreateUniquePlatformUserForEachDevice
93     Возвращает TEXT("CreateUniquePlatformUserForEachDevice")
94   Ветка EInputDeviceMappingPolicy::MapAllDevicesToPrimaryUser
94     Возвращает TEXT("MapAllDevicesToPrimaryUser")
97 Возвращает TEXT("Unknown EInputDeviceMappingPolicy")
```

<a id="sym-1170412"></a>

## IPlatformInputDeviceMapper::Get

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 100 · function

```
IPlatformInputDeviceMapper & IPlatformInputDeviceMapper::Get()
```

Границы Ctags · строки 100–110

```
102 Объявляет — static IPlatformInputDeviceMapper* StaticManager = nullptr;
103 Если (!StaticManager)
105   Записывает в StaticManager значение FPlatformApplicationMisc::CreatePlatformInputDeviceManager()
106   Вызывает check(StaticManager)
109 Возвращает *StaticManager
```

<a id="sym-1170413"></a>

## IPlatformInputDeviceMapper::IPlatformInputDeviceMapper

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 112 · function

```
IPlatformInputDeviceMapper::IPlatformInputDeviceMapper()
```

Передаёт управление BindCoreDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает BindCoreDelegates()
```

<a id="sym-1170414"></a>

## IPlatformInputDeviceMapper::~IPlatformInputDeviceMapper

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 117 · function

```
IPlatformInputDeviceMapper::~IPlatformInputDeviceMapper()
```

Передаёт управление UnbindCoreDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает UnbindCoreDelegates()
```

<a id="sym-1170415"></a>

## IPlatformInputDeviceMapper::GetAllInputDevicesForUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 122 · function

```
int32 IPlatformInputDeviceMapper::GetAllInputDevicesForUser(const FPlatformUserId UserId,TArray<FInputDeviceId> & OutInputDevices) const
```

AST · строки 122–135

```
124 Вызывает OutInputDevices.Reset()
126 Перебор — for (TPair<FInputDeviceId, FPlatformInputDeviceState> MappedDevice : MappedInputDevices)
128   Если (MappedDevice.Value.OwningPlatformUser == UserId)
130     Вызывает OutInputDevices.AddUnique(MappedDevice.Key)
134 Возвращает OutInputDevices.Num()
```

<a id="sym-1170416"></a>

## IPlatformInputDeviceMapper::GetAllInputDevices

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 137 · function

```
int32 IPlatformInputDeviceMapper::GetAllInputDevices(TArray<FInputDeviceId> & OutInputDevices) const
```

Возвращает результат MappedInputDevices.GetKeys с аргументами OutInputDevices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает MappedInputDevices.GetKeys(OutInputDevices)
```

<a id="sym-1170417"></a>

## IPlatformInputDeviceMapper::GetAllConnectedInputDevices

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 142 · function

```
int32 IPlatformInputDeviceMapper::GetAllConnectedInputDevices(TArray<FInputDeviceId> & OutInputDevices) const
```

AST · строки 142–155

```
144 Вызывает OutInputDevices.Reset()
146 Перебор — for (TPair<FInputDeviceId, FPlatformInputDeviceState> MappedDevice : MappedInputDevices)
148   Если (MappedDevice.Value.ConnectionState == EInputDeviceConnectionState::Connected)
150     Вызывает OutInputDevices.AddUnique(MappedDevice.Key)
154 Возвращает OutInputDevices.Num()
```

<a id="sym-1170418"></a>

## IPlatformInputDeviceMapper::GetAllConnectedInputDevicesForUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 157 · function

```
int32 IPlatformInputDeviceMapper::GetAllConnectedInputDevicesForUser(const FPlatformUserId UserId,TArray<FInputDeviceId> & OutInputDevices) const
```

AST · строки 157–170

```
159 Вызывает OutInputDevices.Reset()
161 Перебор — for (TPair<FInputDeviceId, FPlatformInputDeviceState> MappedDevice : MappedInputDevices)
163   Если (MappedDevice.Value.OwningPlatformUser == UserId && MappedDevice.Value.ConnectionState == EInputDeviceConnectionState::Connected)
165     Вызывает OutInputDevices.AddUnique(MappedDevice.Key)
169 Возвращает OutInputDevices.Num()
```

<a id="sym-1170419"></a>

## IPlatformInputDeviceMapper::GetAllActiveUsers

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 172 · function

```
int32 IPlatformInputDeviceMapper::GetAllActiveUsers(TArray<FPlatformUserId> & OutUsers) const
```

AST · строки 172–186

```
174 Вызывает OutUsers.Reset()
177 Перебор — for (TPair<FInputDeviceId, FPlatformInputDeviceState> MappedDevice : MappedInputDevices)
179   Если (MappedDevice.Value.OwningPlatformUser.IsValid())
181     Вызывает OutUsers.AddUnique(MappedDevice.Value.OwningPlatformUser)
185 Возвращает OutUsers.Num()
```

<a id="sym-1170420"></a>

## IPlatformInputDeviceMapper::GetFirstPlatformUserWithNoInputDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 188 · function

```
FPlatformUserId IPlatformInputDeviceMapper::GetFirstPlatformUserWithNoInputDevice() const
```

AST · строки 188–210

```
190 Объявляет — const FPlatformUserId UnpairedUser = GetUserForUnpairedInputDevices();
192 Перебор — for (const FPlatformUserId ExistingUser : AllocatedPlatformUserIds)
195   Если (ExistingUser == UnpairedUser)
197     Переходит к следующей итерации — continue;
201   Объявляет — const FInputDeviceId ExistingDevice = GetPrimaryInputDeviceForUser(ExistingUser);
202   Если (!ExistingDevice.IsValid())
204     Возвращает ExistingUser
209 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1170421"></a>

## IPlatformInputDeviceMapper::IsUnpairedUserId

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 212 · function

```
bool IPlatformInputDeviceMapper::IsUnpairedUserId(const FPlatformUserId PlatformId) const
```

AST · строки 212–215

```
214 Возвращает PlatformId == GetUserForUnpairedInputDevices()
```

<a id="sym-1170422"></a>

## IPlatformInputDeviceMapper::IsInputDeviceMappedToUnpairedUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 217 · function

```
bool IPlatformInputDeviceMapper::IsInputDeviceMappedToUnpairedUser(const FInputDeviceId InputDevice) const
```

AST · строки 217–224

```
219 Если (const FPlatformInputDeviceState* DeviceState = MappedInputDevices.Find(InputDevice))
221   Возвращает IsUnpairedUserId(DeviceState->OwningPlatformUser)
223 Возвращает false
```

<a id="sym-1170423"></a>

## IPlatformInputDeviceMapper::GetPlatformUserForNewlyConnectedDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 226 · function

```
FPlatformUserId IPlatformInputDeviceMapper::GetPlatformUserForNewlyConnectedDevice(const int32 InUserId)
```

AST с фрагментами · строки 226–264

```
228 Объявляет — const EInputDeviceMappingPolicy Policy = UE::Input::GetDeviceMappingPolicyFromConfig();
229 Объявляет — const FPlatformUserId PrimaryUser = GetPrimaryPlatformUser();
232 Если (Policy == EInputDeviceMappingPolicy::MapAllDevicesToPrimaryUser)
234   Возвращает PrimaryUser
238 Иначе
238   Если (Policy == EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad)
240     Объявляет — TArray<FInputDeviceId> PrimaryUserDevices;
241     Фрагмент с неоднозначным синтаксисом — GetAllInputDevicesForUser(PrimaryUser, OUT PrimaryUserDevices)
241     Операция — ;
243     Если (PrimaryUserDevices.Num() <= 1)
245       Возвращает PrimaryUser
250   Иначе
250     Если (InUserId != -1 && IsUsingControllerIdAsUserId())
252       Возвращает GetPlatformUserForUserIndex(InUserId)
256 Объявляет — const FPlatformUserId ValidUserWithNoDevices = GetFirstPlatformUserWithNoInputDevice();
257 Если (ValidUserWithNoDevices.IsValid())
259   Возвращает ValidUserWithNoDevices
263 Возвращает AllocateNewUserId()
```

<a id="sym-1170424"></a>

## IPlatformInputDeviceMapper::GetUserForInputDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 266 · function

```
FPlatformUserId IPlatformInputDeviceMapper::GetUserForInputDevice(FInputDeviceId DeviceId) const
```

AST · строки 266–273

```
268 Если (const FPlatformInputDeviceState* FoundState = MappedInputDevices.Find(DeviceId))
270   Возвращает FoundState->OwningPlatformUser
272 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1170425"></a>

## IPlatformInputDeviceMapper::GetPrimaryInputDeviceForUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 275 · function

```
FInputDeviceId IPlatformInputDeviceMapper::GetPrimaryInputDeviceForUser(FPlatformUserId UserId) const
```

AST · строки 275–292

```
277 Объявляет — FInputDeviceId FoundDevice = INPUTDEVICEID_NONE;
280 Перебор — for (const TPair<FInputDeviceId, FPlatformInputDeviceState>& DeviceMapping : MappedInputDevices)
282   Если (DeviceMapping.Value.OwningPlatformUser == UserId)
284     Если (FoundDevice == INPUTDEVICEID_NONE || DeviceMapping.Key < FoundDevice)
286       Записывает в FoundDevice значение DeviceMapping.Key
291 Возвращает FoundDevice
```

<a id="sym-1170426"></a>

## IPlatformInputDeviceMapper::Internal_SetInputDeviceConnectionState

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 294 · function

```
bool IPlatformInputDeviceMapper::Internal_SetInputDeviceConnectionState(FInputDeviceId DeviceId,EInputDeviceConnectionState NewState)
```

AST · строки 294–321

```
296 Если (!DeviceId.IsValid())
298   Вызывает UE_LOGF(LogInputDeviceMapper, Error, "IPlatformInputDeviceMapper::Internal_SetInputDeviceConnectionState was called with an invalid DeviceId of '%d'", DeviceId.GetId())
299   Возвращает false
303 Если (GetInputDeviceConnectionState(DeviceId) == NewState)
305   Возвращает false
309 Объявляет — FPlatformUserId OwningUser = GetUserForInputDevice(DeviceId);
312 Если (!OwningUser.IsValid())
314   Записывает в OwningUser значение GetUserForUnpairedInputDevices()
320 Возвращает Internal_MapInputDeviceToUser(DeviceId, OwningUser, NewState)
```

<a id="sym-1170427"></a>

## IPlatformInputDeviceMapper::GetInputDeviceConnectionState

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 323 · function

```
EInputDeviceConnectionState IPlatformInputDeviceMapper::GetInputDeviceConnectionState(const FInputDeviceId DeviceId) const
```

AST · строки 323–337

```
325 Объявляет — EInputDeviceConnectionState State = EInputDeviceConnectionState::Unknown;
327 Если (!DeviceId.IsValid())
329   Записывает в State значение EInputDeviceConnectionState::Invalid
331 Иначе
331   Если (const FPlatformInputDeviceState* MappedDeviceState = MappedInputDevices.Find(DeviceId))
333     Записывает в State значение MappedDeviceState->ConnectionState
336 Возвращает State
```

<a id="sym-1170428"></a>

## IPlatformInputDeviceMapper::Internal_MapInputDeviceToUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 339 · function

```
bool IPlatformInputDeviceMapper::Internal_MapInputDeviceToUser(FInputDeviceId DeviceId,FPlatformUserId UserId,EInputDeviceConnectionState ConnectionState)
```

AST с фрагментами · строки 339–402

```
341 Если (!DeviceId.IsValid())
343   Вызывает UE_LOGF(LogInputDeviceMapper, Error, "IPlatformInputDeviceMapper::Internal_MapInputDeviceToUser was called with an invalid DeviceId of '%d'", DeviceId.GetId())
344   Возвращает false
349 Если (DeviceId > LastInputDeviceId)
351   Записывает в LastInputDeviceId значение DeviceId
354 Если (UserId > LastPlatformUserId)
356   Записывает в LastPlatformUserId значение UserId
361 Объявляет — FPlatformInputDeviceState& InputDeviceState = MappedInputDevices.FindOrAdd(DeviceId);
362 Записывает в InputDeviceState.OwningPlatformUser значение UserId
363 Записывает в InputDeviceState.ConnectionState значение ConnectionState
365 Ветка препроцессора — #if 0 // todo_bh: Not sure if we actually need this here since we have updated all platforms already
366   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
388   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
393 Если (FInputDeviceRegistry::FindDescriptor(DeviceId).IsSet())
395   Вызывает OnInputDeviceHardwareInfoAvailable.Broadcast(ConnectionState, UserId, DeviceId)
399 Вызывает OnInputDeviceConnectionChange.Broadcast(ConnectionState, UserId, DeviceId)
401 Возвращает true
```

<a id="sym-1170429"></a>

## IPlatformInputDeviceMapper::Internal_ChangeInputDeviceUserMapping

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 404 · function

```
bool IPlatformInputDeviceMapper::Internal_ChangeInputDeviceUserMapping(FInputDeviceId DeviceId,FPlatformUserId NewUserId,FPlatformUserId OldUserId)
```

AST · строки 404–437

```
406 Если (!DeviceId.IsValid())
408   Вызывает UE_LOGF(LogInputDeviceMapper, Error, "IPlatformInputDeviceMapper::Internal_ChangeInputDeviceUserMapping was called with an invalid DeviceId of '%d'", DeviceId.GetId())
409   Возвращает false
412 Если (NewUserId == OldUserId)
414   Вызывает UE_LOGF(LogInputDeviceMapper, Log, "[%s] DeviceId of '%d' is already mapped to platform user '%d'.", __func__, DeviceId.GetId(), OldUserId.GetInternalId())
415   Возвращает false
419 Если (FPlatformInputDeviceState* ExistingDeviceState = MappedInputDevices.Find(DeviceId))
422   Если (ExistingDeviceState->OwningPlatformUser == OldUserId)
424     Записывает в ExistingDeviceState->OwningPlatformUser значение NewUserId
427 Иначе
429   Вызывает UE_LOGF(LogInputDeviceMapper, Error, "IPlatformInputDeviceMapper::Internal_ChangeInputDeviceUserMapping: DeviceID '%d' is not mapped! Call Internal_MapInputDeviceToUser to map it to a user first!", DeviceId.GetId())
430   Возвращает false
434 Вызывает OnInputDevicePairingChange.Broadcast(DeviceId, NewUserId, OldUserId)
436 Возвращает true
```

<a id="sym-1170430"></a>

## IPlatformInputDeviceMapper::HandleInputDevicePolicyChanged

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 441 · function

```
void IPlatformInputDeviceMapper::HandleInputDevicePolicyChanged(const EInputDeviceMappingPolicy NewPolicy)
```

AST с фрагментами · строки 441–562

```
443 Если (NewPolicy == UE::Input::CachedDevicePolicy)
445   Вызывает UE_LOGF(LogInputDeviceMapper, Log, "[%s] Device Mapping Policy is already set to '%ls'...", __func__, *LexToString(UE::Input::CachedDevicePolicy))
449   Завершает вызов без значения
452 Вызывает UE_LOGF(LogInputDeviceMapper, Log, "[%s] Changing device mapping policy from '%ls' to '%ls'...", __func__, *LexToString(UE::Input::CachedDevicePolicy), *LexToString(NewPolicy))
457 Объявляет — const FPlatformUserId PrimaryUser = GetPrimaryPlatformUser();
458 Объявляет — const FPlatformUserId UnpairedUser = GetUserForUnpairedInputDevices();
460 Объявляет — TArray<FInputDeviceId> AllConnectedDevices;
461 Фрагмент с неоднозначным синтаксисом — GetAllConnectedInputDevices(OUT AllConnectedDevices)
461 Операция — ;
463 Выбор ветви — switch(NewPolicy)
465   Ветка EInputDeviceMappingPolicy::UseManagedPlatformLogin
467     Выходит из ближайшего цикла или switch — break;
468   Ветка EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad
472     Перебор — for (FInputDeviceId Device : AllConnectedDevices)
474       Если (Device == GetDefaultInputDevice())
476         Переходит к следующей итерации — continue;
479       Объявляет — const FPlatformUserId OldUserId = GetUserForInputDevice(Device);
480       Вызывает Internal_ChangeInputDeviceUserMapping(Device, UnpairedUser, OldUserId)
483     Объявляет — TArray<FInputDeviceId> PrimaryUserDevices;
487     Цикл с условием — while (!AllConnectedDevices.IsEmpty())
489       Объявляет — const FInputDeviceId Device = AllConnectedDevices.Pop();
491       Объявляет — const FPlatformUserId OldUserId = GetUserForInputDevice(Device);
493       Фрагмент с неоднозначным синтаксисом — GetAllInputDevicesForUser(PrimaryUser, OUT PrimaryUserDevices)
493       Операция — ;
497       Если (PrimaryUserDevices.Num() <= 1 || Device == GetDefaultInputDevice())
499         Вызывает Internal_ChangeInputDeviceUserMapping(Device, PrimaryUser, OldUserId)
500         Переходит к следующей итерации — continue;
504       Объявляет — FPlatformUserId NextUser = GetFirstPlatformUserWithNoInputDevice();
505       Если (!NextUser.IsValid())
507         Записывает в NextUser значение AllocateNewUserId()
510       Вызывает Internal_ChangeInputDeviceUserMapping(Device, NextUser, OldUserId)
513     Выходит из ближайшего цикла или switch — break;
514   Ветка EInputDeviceMappingPolicy::CreateUniquePlatformUserForEachDevice
518     Перебор — for (FInputDeviceId Device : AllConnectedDevices)
520       Если (Device == GetDefaultInputDevice())
522         Переходит к следующей итерации — continue;
525       Объявляет — const FPlatformUserId OldUserId = GetUserForInputDevice(Device);
526       Вызывает Internal_ChangeInputDeviceUserMapping(Device, UnpairedUser, OldUserId)
529     Цикл с условием — while (!AllConnectedDevices.IsEmpty())
531       Объявляет — const FInputDeviceId Device = AllConnectedDevices.Pop();
534       Объявляет — FPlatformUserId NextUser = GetFirstPlatformUserWithNoInputDevice();
535       Если (!NextUser.IsValid())
537         Записывает в NextUser значение AllocateNewUserId()
540       Вызывает Internal_ChangeInputDeviceUserMapping(Device, NextUser, PLATFORMUSERID_NONE)
543     Выходит из ближайшего цикла или switch — break;
544   Ветка EInputDeviceMappingPolicy::MapAllDevicesToPrimaryUser
547     Перебор — for (const FInputDeviceId Device : AllConnectedDevices)
549       Объявляет — const FPlatformUserId OldUserId = GetUserForInputDevice(Device);
550       Вызывает Internal_ChangeInputDeviceUserMapping(Device, PrimaryUser, OldUserId)
553     Выходит из ближайшего цикла или switch — break;
554   Ветка EInputDeviceMappingPolicy::Invalid
555   Ветка default
556     Вызывает checkNoEntry()
557     Выходит из ближайшего цикла или switch — break;
561 Записывает в UE::Input::CachedDevicePolicy значение NewPolicy
```

<a id="sym-1170431"></a>

## IPlatformInputDeviceMapper::GetMaxPlatformUserCount

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 565 · function

```
int32 IPlatformInputDeviceMapper::GetMaxPlatformUserCount() const
```

Возвращает результат UE::Input::GetCachedMaxUserCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–569

```
568 Возвращает UE::Input::GetCachedMaxUserCount()
```

<a id="sym-1170432"></a>

## IPlatformInputDeviceMapper::BindCoreDelegates

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 571 · function

```
void IPlatformInputDeviceMapper::BindCoreDelegates()
```

Передаёт управление FCoreDelegates::OnUserLoginChangedEvent.AddRaw с аргументами this, &IPlatformInputDeviceMapper::OnUserLoginChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает FCoreDelegates::OnUserLoginChangedEvent.AddRaw(this, &IPlatformInputDeviceMapper::OnUserLoginChangedEvent)
```

<a id="sym-1170433"></a>

## IPlatformInputDeviceMapper::UnbindCoreDelegates

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 576 · function

```
void IPlatformInputDeviceMapper::UnbindCoreDelegates()
```

Передаёт управление FCoreDelegates::OnUserLoginChangedEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает FCoreDelegates::OnUserLoginChangedEvent.RemoveAll(this)
```

<a id="sym-1170434"></a>

## IPlatformInputDeviceMapper::ShouldCreateUniqueUserForEachDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 581 · function

```
bool IPlatformInputDeviceMapper::ShouldCreateUniqueUserForEachDevice() const
```

AST · строки 581–588

```
583 Объявляет — const EInputDeviceMappingPolicy Policy = UE::Input::GetDeviceMappingPolicyFromConfig();
585 Возвращает Policy == EInputDeviceMappingPolicy::CreateUniquePlatformUserForEachDevice || Policy == EInputDeviceMappingPolicy::UseManagedPlatformLogin
```

<a id="sym-1170435"></a>

## IPlatformInputDeviceMapper::GetCurrentDeviceMappingPolicy

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 590 · function

```
const EInputDeviceMappingPolicy IPlatformInputDeviceMapper::GetCurrentDeviceMappingPolicy() const
```

Возвращает результат UE::Input::GetDeviceMappingPolicyFromConfig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает UE::Input::GetDeviceMappingPolicyFromConfig()
```

<a id="sym-1170436"></a>

## FGenericPlatformInputDeviceMapper::FGenericPlatformInputDeviceMapper

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 598 · function

```
FGenericPlatformInputDeviceMapper::FGenericPlatformInputDeviceMapper(const bool InbUsingControllerIdAsUserId,const bool InbShouldBroadcastLegacyDelegates)
```

AST · строки 598–615

```
599 Инициализирует — : IPlatformInputDeviceMapper() , bUsingControllerIdAsUserId(InbUsingControllerIdAsUserId) , bShouldBroadcastLegacyDelegates(InbShouldBroadcastLegacyDelegates)
606 Записывает в LastInputDeviceId значение GetDefaultInputDevice()
607 Записывает в LastPlatformUserId значение GetPrimaryPlatformUser()
611 Вызывает Internal_MapInputDeviceToUser(GetDefaultInputDevice(), GetPrimaryPlatformUser(), EInputDeviceConnectionState::Connected)
614 Вызывает AllocatedPlatformUserIds.AddUnique(GetPrimaryPlatformUser())
```

<a id="sym-1170437"></a>

## FGenericPlatformInputDeviceMapper::GetUserForUnpairedInputDevices

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 617 · function

```
FPlatformUserId FGenericPlatformInputDeviceMapper::GetUserForUnpairedInputDevices() const
```

AST · строки 617–623

```
622 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1170438"></a>

## FGenericPlatformInputDeviceMapper::GetPrimaryPlatformUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 625 · function

```
FPlatformUserId FGenericPlatformInputDeviceMapper::GetPrimaryPlatformUser() const
```

AST · строки 625–630

```
628 Объявляет — static const FPlatformUserId PrimaryPlatformUser = FPlatformUserId::CreateFromInternalId(0);
629 Возвращает PrimaryPlatformUser
```

<a id="sym-1170439"></a>

## FGenericPlatformInputDeviceMapper::GetDefaultInputDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 632 · function

```
FInputDeviceId FGenericPlatformInputDeviceMapper::GetDefaultInputDevice() const
```

AST · строки 632–636

```
634 Объявляет — static const FInputDeviceId DefaultInputDeviceId = FInputDeviceId::CreateFromInternalId(0);
635 Возвращает DefaultInputDeviceId
```

<a id="sym-1170440"></a>

## FGenericPlatformInputDeviceMapper::RemapControllerIdToPlatformUserAndDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 638 · function

```
bool FGenericPlatformInputDeviceMapper::RemapControllerIdToPlatformUserAndDevice(int32 ControllerId,FPlatformUserId & InOutUserId,FInputDeviceId & OutInputDeviceId)
```

AST · строки 638–698

```
640 Если (IsUsingControllerIdAsUserId())
642   Если (InOutUserId.GetInternalId() >= 0 && ControllerId >= 0 && InOutUserId.GetInternalId() != ControllerId)
645     Записывает в OutInputDeviceId значение FInputDeviceId::CreateFromInternalId(ControllerId)
646     Возвращает true
648   Иначе
648     Если (ControllerId >= 0)
653       Записывает в OutInputDeviceId значение FInputDeviceId::CreateFromInternalId(ControllerId)
658       Если (InOutUserId.IsValid())
660         Возвращает true
664       Объявляет — FPlatformUserId ExistingUser = GetUserForInputDevice(OutInputDeviceId);
665       Если (ExistingUser.IsValid())
667         Записывает в InOutUserId значение ExistingUser
668         Возвращает true
676       Если (ShouldCreateUniqueUserForEachDevice())
678         Записывает в InOutUserId значение AllocateNewUserId()
680       Иначе
683         Записывает в InOutUserId значение FPlatformUserId::CreateFromInternalId(ControllerId)
685         Вызывает AllocatedPlatformUserIds.AddUnique(InOutUserId)
687       Возвращает true
689     Иначе
689       Если (InOutUserId.GetInternalId() >= 0)
692         Записывает в OutInputDeviceId значение FInputDeviceId::CreateFromInternalId(InOutUserId.GetInternalId())
693         Возвращает true
697 Возвращает false
```

<a id="sym-1170441"></a>

## FGenericPlatformInputDeviceMapper::GetPlatformUserForUserIndex

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 700 · function

```
FPlatformUserId FGenericPlatformInputDeviceMapper::GetPlatformUserForUserIndex(int32 LocalUserIndex)
```

AST · строки 700–710

```
703 Если (IsUsingControllerIdAsUserId())
705   Возвращает FPlatformUserId::CreateFromInternalId(LocalUserIndex)
708 Вызывает checkNoEntry()
709 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1170442"></a>

## FGenericPlatformInputDeviceMapper::RemapUserAndDeviceToControllerId

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 712 · function

```
bool FGenericPlatformInputDeviceMapper::RemapUserAndDeviceToControllerId(FPlatformUserId UserId,int32 & OutControllerId,FInputDeviceId OptionalDeviceId)
```

AST · строки 712–721

```
715 Если (IsUsingControllerIdAsUserId())
717   Записывает в OutControllerId значение UserId
718   Возвращает true
720 Возвращает false
```

<a id="sym-1170443"></a>

## FGenericPlatformInputDeviceMapper::GetUserIndexForPlatformUser

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 723 · function

```
int32 FGenericPlatformInputDeviceMapper::GetUserIndexForPlatformUser(FPlatformUserId UserId)
```

AST · строки 723–732

```
726 Объявляет — int32 OutControllerId = INDEX_NONE;
727 Если (RemapUserAndDeviceToControllerId(UserId, OutControllerId))
729   Возвращает OutControllerId
731 Возвращает INDEX_NONE
```

<a id="sym-1170444"></a>

## FGenericPlatformInputDeviceMapper::IsUsingControllerIdAsUserId

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 734 · function

```
bool FGenericPlatformInputDeviceMapper::IsUsingControllerIdAsUserId() const
```

AST · строки 734–737

```
736 Возвращает bUsingControllerIdAsUserId
```

<a id="sym-1170445"></a>

## FGenericPlatformInputDeviceMapper::ShouldBroadcastLegacyDelegates

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 739 · function

```
bool FGenericPlatformInputDeviceMapper::ShouldBroadcastLegacyDelegates() const
```

AST · строки 739–742

```
741 Возвращает bShouldBroadcastLegacyDelegates
```

<a id="sym-1170446"></a>

## FGenericPlatformInputDeviceMapper::OnUserLoginChangedEvent

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 744 · function

```
void FGenericPlatformInputDeviceMapper::OnUserLoginChangedEvent(bool bLoggedIn,int32 RawPlatformUserId,int32 UserIndex)
```

AST · строки 744–770

```
747 Объявляет — FPlatformUserId LoggedOutPlatformUserId = GetPlatformUserForUserIndex(UserIndex);
750 Если (bLoggedIn)
755 Иначе
755   Если (bUnpairInputDevicesWhenLoggingOut)
758     Объявляет — FPlatformUserId UnkownUserId = GetUserForUnpairedInputDevices();
759     Если (LoggedOutPlatformUserId != UnkownUserId)
761       Объявляет — TArray<FInputDeviceId> InputDevices;
762       Вызывает GetAllInputDevicesForUser(LoggedOutPlatformUserId, InputDevices)
764       Перебор — for (FInputDeviceId DeviceId : InputDevices)
766         Вызывает Internal_ChangeInputDeviceUserMapping(DeviceId, UnkownUserId, LoggedOutPlatformUserId)
```

<a id="sym-1170447"></a>

## FGenericPlatformInputDeviceMapper::AllocateNewUserId

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 772 · function

```
FPlatformUserId FGenericPlatformInputDeviceMapper::AllocateNewUserId()
```

AST · строки 772–788

```
775 Записывает в LastPlatformUserId значение FPlatformUserId::CreateFromInternalId(LastPlatformUserId.GetInternalId() + 1)
777 Вызывает AllocatedPlatformUserIds.AddUnique(LastPlatformUserId)
779 Вызывает UE_LOGF(LogInputDeviceMapper, Log, "[%s] Allocating a new PlatformUserId %d", __func__, LastPlatformUserId.GetInternalId())
785 Вызывает ensureAlwaysMsgf(AllocatedPlatformUserIds.Num() <= GetMaxPlatformUserCount(), TEXT("Requested more then the max number of supported platform users! Undefined behavior may occur."))
787 Возвращает LastPlatformUserId
```

<a id="sym-1170448"></a>

## FGenericPlatformInputDeviceMapper::AllocateNewInputDeviceId

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformInputDeviceMapper.cpp, строка 790 · function

```
FInputDeviceId FGenericPlatformInputDeviceMapper::AllocateNewInputDeviceId()
```

AST · строки 790–796

```
793 Записывает в LastInputDeviceId значение FInputDeviceId::CreateFromInternalId(LastInputDeviceId.GetId() + 1)
795 Возвращает LastInputDeviceId
```

<a id="sym-1170449"></a>

## FGenericPlatformSoftwareCursor::FGenericPlatformSoftwareCursor

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 14 · function

```
FGenericPlatformSoftwareCursor::FGenericPlatformSoftwareCursor()
```

AST · строки 14–20

```
15 Инициализирует — : CurrentType(EMouseCursor::None) , CurrentPosition(FVector2D::ZeroVector) , CursorClipRect() , bShow(false)
19 Пустое тело функции.
```

<a id="sym-1170450"></a>

## FGenericPlatformSoftwareCursor::SetPosition

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 22 · function

```
void FGenericPlatformSoftwareCursor::SetPosition(const int32 X,const int32 Y)
```

AST · строки 22–28

```
24 Объявляет — FVector2D NewPosition(X, Y);
25 Вызывает UpdateCursorClipping(NewPosition)
27 Записывает в CurrentPosition значение NewPosition
```

<a id="sym-1170451"></a>

## FGenericPlatformSoftwareCursor::SetType

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 30 · function

```
void FGenericPlatformSoftwareCursor::SetType(const EMouseCursor::Type InNewCursor)
```

Выполняет присваивание CurrentType из InNewCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в CurrentType значение InNewCursor
```

<a id="sym-1170452"></a>

## FGenericPlatformSoftwareCursor::GetSize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 35 · function

```
void FGenericPlatformSoftwareCursor::GetSize(int32 & Width,int32 & Height) const
```

AST · строки 35–39

```
37 Записывает в Width значение 32
38 Записывает в Height значение 32
```

<a id="sym-1170453"></a>

## FGenericPlatformSoftwareCursor::Show

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 41 · function

```
void FGenericPlatformSoftwareCursor::Show(bool bInShow)
```

Выполняет присваивание bShow из bInShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в bShow значение bInShow
```

<a id="sym-1170454"></a>

## FGenericPlatformSoftwareCursor::Lock

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 46 · function

```
void FGenericPlatformSoftwareCursor::Lock(const RECT * const Bounds)
```

AST · строки 46–71

```
48 Если (Bounds == NULL)
50   Объявляет — FDisplayMetrics DisplayMetrics;
51   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
54   Записывает в CursorClipRect.Min значение FIntPoint::ZeroValue
55   Записывает в CursorClipRect.Max.X значение DisplayMetrics.PrimaryDisplayWidth - 1
56   Записывает в CursorClipRect.Max.Y значение DisplayMetrics.PrimaryDisplayHeight - 1
58 Иначе
60   Записывает в CursorClipRect.Min.X значение Bounds->left
61   Записывает в CursorClipRect.Min.Y значение Bounds->top
62   Записывает в CursorClipRect.Max.X значение Bounds->right - 1
63   Записывает в CursorClipRect.Max.Y значение Bounds->bottom - 1
66 Объявляет — FVector2D Position = GetPosition();
67 Если (UpdateCursorClipping(Position))
69   Вызывает SetPosition((int32)Position.X, (int32)Position.Y)
```

<a id="sym-1170455"></a>

## FGenericPlatformSoftwareCursor::UpdateCursorClipping

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSoftwareCursor.cpp, строка 73 · function

```
bool FGenericPlatformSoftwareCursor::UpdateCursorClipping(FVector2D & CursorPosition)
```

AST · строки 73–103

```
75 Объявляет — bool bAdjusted = false;
77 Если (CursorClipRect.Area() > 0)
79   Если (CursorPosition.X < CursorClipRect.Min.X)
81     Записывает в CursorPosition.X значение CursorClipRect.Min.X
82     Записывает в bAdjusted значение true
84   Иначе
84     Если (CursorPosition.X > CursorClipRect.Max.X)
86       Записывает в CursorPosition.X значение CursorClipRect.Max.X
87       Записывает в bAdjusted значение true
90   Если (CursorPosition.Y < CursorClipRect.Min.Y)
92     Записывает в CursorPosition.Y значение CursorClipRect.Min.Y
93     Записывает в bAdjusted значение true
95   Иначе
95     Если (CursorPosition.Y > CursorClipRect.Max.Y)
97       Записывает в CursorPosition.Y значение CursorClipRect.Max.Y
98       Записывает в bAdjusted значение true
102 Возвращает bAdjusted
```

<a id="sym-1170456"></a>

## GetSplashFilename

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSplash.cpp, строка 25 · function

```
FString GetSplashFilename(const FString & ContentDir,const FString & Filename)
```

AST · строки 25–41

```
27 Объявляет — int index = 0;
28 Объявляет — const FString ImageName = ContentDir / Filename;
29 Объявляет — FString Path;
31 Цикл с условием — while (SupportedSplashImageExt[index])
33   Записывает в Path значение ImageName + SupportedSplashImageExt[index++]
35   Если (FPaths::FileExists(Path))
36     Возвращает Path
40 Возвращает ImageName + TEXT(".bmp")
```

<a id="sym-1170457"></a>

## FGenericPlatformSplash::SetCustomSplashImage

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSplash.cpp, строка 43 · function

```
void FGenericPlatformSplash::SetCustomSplashImage(const TCHAR * SplashFilename)
```

Выполняет присваивание GCustomSplashScreenFileName из SplashFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в GCustomSplashScreenFileName значение SplashFilename
```

<a id="sym-1170458"></a>

## FGenericPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSplash.cpp, строка 48 · function

```
void FGenericPlatformSplash::SetSplashText(const SplashTextType::Type InType,const TCHAR * InText)
```

AST · строки 48–51

```
50 Вызывает FPlatformSplash::SetSplashText(InType, FText::AsCultureInvariant(InText))
```

<a id="sym-1170459"></a>

## FGenericPlatformSplash::GetSplashPath

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSplash.cpp, строка 63 · function

```
bool FGenericPlatformSplash::GetSplashPath(const TCHAR * SplashFilename,FString & OutPath,bool & OutIsCustom,const bool bAllowCustom)
```

AST · строки 63–115

```
66 Объявляет — FString Filename = FString("Splash/") + SplashFilename;
68 Если (GCustomSplashScreenFileName.IsEmpty() || !bAllowCustom)
71   Если (FPaths::FileExists(SplashFilename))
73     Записывает в OutPath значение SplashFilename
74     Записывает в OutIsCustom значение false
77     Возвращает true
81   Записывает в OutPath значение FPaths::ConvertRelativePathToFull(GetSplashFilename(FPaths::ProjectContentDir(), Filename))
82   Записывает в OutIsCustom значение true
85   Если (FPaths::FileExists(*OutPath))
87     Возвращает true
91   Записывает в OutPath значение FPaths::ConvertRelativePathToFull(GetSplashFilename(FPaths::EngineContentDir(), Filename))
92   Записывает в OutIsCustom значение false
95   Если (FPaths::FileExists(*OutPath))
97     Возвращает true
101 Иначе
103   Записывает в OutPath значение GCustomSplashScreenFileName
104   Записывает в OutIsCustom значение true
106   Если (FPaths::FileExists(*OutPath))
108     Возвращает true
114 Возвращает false
```

<a id="sym-1170460"></a>

## FGenericPlatformSplash::GetSplashPath

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSplash.cpp, строка 117 · function

```
bool FGenericPlatformSplash::GetSplashPath(const TCHAR * SplashFilename,const TCHAR * IconFilename,FString & OutPath,FString & OutIconPath,bool & OutIsCustom)
```

AST · строки 117–145

```
119 Объявляет — FString IconName = FString("Splash/") + IconFilename;
122 Объявляет — bool bGetSplashSucceeded = GetSplashPath(SplashFilename, OutPath, OutIsCustom);
125 Записывает в OutIconPath значение GetSplashFilename(FPaths::ProjectContentDir(), IconName)
128 Если (IFileManager::Get().FileSize(*OutIconPath) != -1)
130   Возвращает bGetSplashSucceeded
134 Записывает в OutIconPath значение GetSplashFilename(FPaths::EngineContentDir(), IconName)
135 Записывает в OutIsCustom значение false
138 Если (IFileManager::Get().FileSize(*OutIconPath) != -1)
140   Возвращает bGetSplashSucceeded
144 Возвращает false
```

<a id="sym-1170461"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSurvey.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSynthBenchmark)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170462"></a>

## FSynthBenchmarkResults::ComputeCPUPerfIndex

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSurvey.cpp, строка 9 · function

```
float FSynthBenchmarkResults::ComputeCPUPerfIndex(TArray<float> * OutIndividualResults) const
```

AST · строки 9–37

```
11 Объявляет — const uint32 NumStats = sizeof(CPUStats) / sizeof(CPUStats[0]);
12 Если (OutIndividualResults != nullptr)
14   Вызывает OutIndividualResults->Empty()
17 Объявляет — float Ret = 0.0f;
18 Объявляет — float TotalWeight = 0.0f;
19 Цикл — for (uint32 i = 0; i < NumStats; ++i)
21   Обновляет TotalWeight операцией += с CPUStats[i].GetWeight()
24 Цикл — for (uint32 i = 0; i < NumStats; ++i)
26   Объявляет — const float PerfIndex = CPUStats[i].ComputePerfIndex();
27   Если (OutIndividualResults != nullptr)
29     Вызывает OutIndividualResults->Add(PerfIndex)
32   Объявляет — const float NormalizedWeight = (TotalWeight > 0.f) ? (CPUStats[i].GetWeight() / TotalWeight) : 0.f;
33   Обновляет Ret операцией += с PerfIndex * NormalizedWeight
36 Возвращает Ret
```

<a id="sym-1170463"></a>

## FSynthBenchmarkResults::ComputeGPUPerfIndex

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericPlatformSurvey.cpp, строка 40 · function

```
float FSynthBenchmarkResults::ComputeGPUPerfIndex(TArray<float> * OutIndividualResults) const
```

AST · строки 40–68

```
42 Объявляет — const uint32 NumStats = sizeof(GPUStats) / sizeof(GPUStats[0]);
43 Если (OutIndividualResults != nullptr)
45   Вызывает OutIndividualResults->Empty(NumStats)
48 Объявляет — float Ret = 0.0f;
49 Объявляет — float TotalWeight = 0.0f;
50 Цикл — for (uint32 i = 0; i < NumStats; ++i)
52   Обновляет TotalWeight операцией += с GPUStats[i].GetWeight()
55 Цикл — for (uint32 i = 0; i < NumStats; ++i)
57   Объявляет — const float PerfIndex = GPUStats[i].ComputePerfIndex();
58   Если (OutIndividualResults != nullptr)
60     Вызывает OutIndividualResults->Add(PerfIndex)
63   Объявляет — const float NormalizedWeight = (TotalWeight > 0.f) ? (GPUStats[i].GetWeight() / TotalWeight) : 0.f;
64   Обновляет Ret операцией += с PerfIndex * NormalizedWeight
67 Возвращает Ret
```

<a id="sym-1170464"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGenericPlatformWindow,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1170465"></a>

## FGenericWindow::FGenericWindow

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 12 · function

```
FGenericWindow::FGenericWindow()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-1170466"></a>

## FGenericWindow::~FGenericWindow

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 17 · function

```
FGenericWindow::~FGenericWindow()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-1170467"></a>

## FGenericWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 22 · function

```
void FGenericWindow::ReshapeWindow(int32 X,int32 Y,int32 Width,int32 Height)
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-1170468"></a>

## FGenericWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 27 · function

```
bool FGenericWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

AST · строки 27–35

```
29 Если (!FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")))
32   Вызывает UE_LOGF(LogGenericPlatformWindow, Fatal, "GetFullScreenInfo is not expected to be called on this platform")
34 Возвращает false
```

<a id="sym-1170469"></a>

## FGenericWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 37 · function

```
void FGenericWindow::MoveWindowTo(int32 X,int32 Y)
```

AST · строки 37–40

```
38 Пустое тело функции.
```

<a id="sym-1170470"></a>

## FGenericWindow::BringToFront

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 42 · function

```
void FGenericWindow::BringToFront(bool bForce)
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-1170471"></a>

## FGenericWindow::HACK_ForceToFront

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 47 · function

```
void FGenericWindow::HACK_ForceToFront()
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-1170472"></a>

## FGenericWindow::Destroy

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 52 · function

```
void FGenericWindow::Destroy()
```

AST · строки 52–55

```
53 Пустое тело функции.
```

<a id="sym-1170473"></a>

## FGenericWindow::Minimize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 57 · function

```
void FGenericWindow::Minimize()
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-1170474"></a>

## FGenericWindow::Maximize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 62 · function

```
void FGenericWindow::Maximize()
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-1170475"></a>

## FGenericWindow::Restore

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 67 · function

```
void FGenericWindow::Restore()
```

AST · строки 67–70

```
68 Пустое тело функции.
```

<a id="sym-1170476"></a>

## FGenericWindow::Show

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 72 · function

```
void FGenericWindow::Show()
```

AST · строки 72–75

```
73 Пустое тело функции.
```

<a id="sym-1170477"></a>

## FGenericWindow::Hide

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 77 · function

```
void FGenericWindow::Hide()
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-1170478"></a>

## FGenericWindow::SetWindowMode

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 82 · function

```
void FGenericWindow::SetWindowMode(EWindowMode::Type InNewWindowMode)
```

AST · строки 82–85

```
83 Пустое тело функции.
```

<a id="sym-1170479"></a>

## FGenericWindow::GetWindowMode

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 87 · function

```
EWindowMode::Type FGenericWindow::GetWindowMode() const
```

AST · строки 87–91

```
90 Возвращает EWindowMode::Windowed
```

<a id="sym-1170480"></a>

## FGenericWindow::IsMaximized

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 93 · function

```
bool FGenericWindow::IsMaximized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–97

```
96 Возвращает true
```

<a id="sym-1170481"></a>

## FGenericWindow::IsMinimized

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 99 · function

```
bool FGenericWindow::IsMinimized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–102

```
101 Возвращает false
```

<a id="sym-1170482"></a>

## FGenericWindow::IsVisible

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 105 · function

```
bool FGenericWindow::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–109

```
108 Возвращает true
```

<a id="sym-1170483"></a>

## FGenericWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 111 · function

```
bool FGenericWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

AST · строки 111–119

```
113 Если (!FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")) && FApp::CanEverRender())
116   Вызывает UE_LOGF(LogGenericPlatformWindow, Fatal, "GetRestoredDimensions is not expected to be called on this platform")
118 Возвращает false
```

<a id="sym-1170484"></a>

## FGenericWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 121 · function

```
void FGenericWindow::SetWindowFocus()
```

AST · строки 121–124

```
122 Пустое тело функции.
```

<a id="sym-1170485"></a>

## FGenericWindow::SetOpacity

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 126 · function

```
void FGenericWindow::SetOpacity(const float InOpacity)
```

AST · строки 126–129

```
127 Пустое тело функции.
```

<a id="sym-1170486"></a>

## FGenericWindow::Enable

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 131 · function

```
void FGenericWindow::Enable(bool bEnable)
```

AST · строки 131–134

```
132 Пустое тело функции.
```

<a id="sym-1170487"></a>

## FGenericWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 136 · function

```
bool FGenericWindow::IsPointInWindow(int32 X,int32 Y) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–140

```
139 Возвращает true
```

<a id="sym-1170488"></a>

## FGenericWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 142 · function

```
int32 FGenericWindow::GetWindowBorderSize() const
```

AST · строки 142–146

```
145 Возвращает 0
```

<a id="sym-1170489"></a>

## FGenericWindow::GetWindowTitleBarSize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 148 · function

```
int32 FGenericWindow::GetWindowTitleBarSize() const
```

AST · строки 148–152

```
151 Возвращает 0
```

<a id="sym-1170490"></a>

## FGenericWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 154 · function

```
void * FGenericWindow::GetOSWindowHandle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–157

```
156 Возвращает nullptr
```

<a id="sym-1170491"></a>

## FGenericWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 159 · function

```
bool FGenericWindow::IsForegroundWindow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–163

```
162 Возвращает true
```

<a id="sym-1170492"></a>

## FGenericWindow::SupportsDynamicCursorLock

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 165 · function

```
bool FGenericWindow::SupportsDynamicCursorLock() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–168

```
167 Возвращает false
```

<a id="sym-1170493"></a>

## FGenericWindow::IsFullscreenSupported

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 170 · function

```
bool FGenericWindow::IsFullscreenSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 170–174

```
173 Возвращает true
```

<a id="sym-1170494"></a>

## FGenericWindow::SetText

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 176 · function

```
void FGenericWindow::SetText(const TCHAR * const Text)
```

AST · строки 176–179

```
177 Пустое тело функции.
```

<a id="sym-1170495"></a>

## FGenericWindow::GetDefinition

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 181 · function

```
const FGenericWindowDefinition & FGenericWindow::GetDefinition() const
```

Границы Ctags · строки 181–184

```
183 Возвращает *Definition.Get()
```

<a id="sym-1170496"></a>

## FGenericWindow::IsDefinitionValid

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 186 · function

```
bool FGenericWindow::IsDefinitionValid() const
```

Возвращает результат Definition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает Definition.IsValid()
```

<a id="sym-1170497"></a>

## FGenericWindow::AdjustCachedSize

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 191 · function

```
void FGenericWindow::AdjustCachedSize(FVector2D & Size) const
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-1170498"></a>

## FGenericWindow::GetDPIScaleFactor

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 195 · function

```
float FGenericWindow::GetDPIScaleFactor() const
```

AST · строки 195–198

```
197 Возвращает 1.0f
```

<a id="sym-1170499"></a>

## FGenericWindow::SetDPIScaleFactor

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 200 · function

```
void FGenericWindow::SetDPIScaleFactor(const float Factor)
```

AST · строки 200–203

```
201 Пустое тело функции.
```

<a id="sym-1170500"></a>

## FGenericWindow::IsManualManageDPIChanges

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 205 · function

```
bool FGenericWindow::IsManualManageDPIChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–209

```
208 Возвращает false
```

<a id="sym-1170501"></a>

## FGenericWindow::SetManualManageDPIChanges

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 211 · function

```
void FGenericWindow::SetManualManageDPIChanges(const bool bAutoHandle)
```

AST · строки 211–214

```
212 Пустое тело функции.
```

<a id="sym-1170502"></a>

## FGenericWindow::DrawAttention

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 216 · function

```
void FGenericWindow::DrawAttention(const FWindowDrawAttentionParameters & Parameters)
```

AST · строки 216–219

```
217 Пустое тело функции.
```

<a id="sym-1170503"></a>

## FGenericWindow::SetNativeWindowButtonsVisibility

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 221 · function

```
void FGenericWindow::SetNativeWindowButtonsVisibility(bool bVisible)
```

AST · строки 221–224

```
222 Пустое тело функции.
```

<a id="sym-1170504"></a>

## FGenericWindow::IsRenderingOffScreen

Source/Runtime/ApplicationCore/Private/GenericPlatform/GenericWindow.cpp, строка 226 · function

```
bool FGenericWindow::IsRenderingOffScreen() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 226–229

```
228 Возвращает false
```

<a id="sym-1170505"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInputDeviceRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1170506"></a>

## FInputDeviceRegistry::Get

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 9 · function

```
FInputDeviceRegistry & FInputDeviceRegistry::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FInputDeviceRegistry Instance;
12 Возвращает Instance
```

<a id="sym-1170507"></a>

## FInputDeviceRegistry::RegisterDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 15 · function

```
bool FInputDeviceRegistry::RegisterDevice(const FInputDeviceDescriptor & Descriptor)
```

AST · строки 15–49

```
17 Если (!Descriptor.HardwareDeviceHandle.IsValid())
19   Вызывает UE_LOGF(LogInputDeviceRegistry, Warning, "RegisterDevice failed: HardwareDeviceHandle is not valid. %ls", *Descriptor.ToString())
20   Возвращает false
23 Объявляет — FInputDeviceRegistry& Registry = Get();
24 Объявляет — bool bDescriptorChanged = false;
26 Объявляет — FWriteScopeLock ScopeLock(Registry.Lock);
30 Объявляет — const FInputDeviceDescriptor* PreviousDescriptor = Registry.Descriptors.Find(Descriptor.HardwareDeviceHandle);
31 Записывает в bDescriptorChanged значение (PreviousDescriptor == nullptr) || (*PreviousDescriptor != Descriptor)
33 Вызывает UE_LOGF(LogInputDeviceRegistry, Log, "RegisterDevice: %ls (changed=%ls)", *Descriptor.ToString(), bDescriptorChanged ? TEXT("true") : TEXT("false"))
37 Вызывает Registry.Descriptors.Add(Descriptor.HardwareDeviceHandle, Descriptor)
43 Если (bDescriptorChanged)
45   Вызывает Registry.DescriptorChangedDelegate.Broadcast(Descriptor)
48 Возвращает true
```

<a id="sym-1170508"></a>

## FInputDeviceRegistry::RemoveDevice

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 51 · function

```
void FInputDeviceRegistry::RemoveDevice(const FInputDeviceId DeviceId)
```

AST · строки 51–58

```
53 Вызывает UE_LOGF(LogInputDeviceRegistry, Log, "RemoveDevice: DeviceId=%d", DeviceId.GetId())
55 Объявляет — FInputDeviceRegistry& Registry = Get();
56 Объявляет — FWriteScopeLock ScopeLock(Registry.Lock);
57 Вызывает Registry.Descriptors.Remove(DeviceId)
```

<a id="sym-1170509"></a>

## FInputDeviceDescriptor::ToString

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 60 · function

```
FString FInputDeviceDescriptor::ToString() const
```

AST · строки 60–66

```
62 Возвращает FString::Printf(TEXT("DeviceId=%d InputDeviceName=%s HardwareDeviceIdentifier=%s"), HardwareDeviceHandle.GetId(), *InputDeviceName.ToString(), *HardwareDeviceIdentifier.ToString())
```

<a id="sym-1170510"></a>

## FInputDeviceRegistry::FindDescriptor

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 68 · function

```
TOptional<FInputDeviceDescriptor> FInputDeviceRegistry::FindDescriptor(const FInputDeviceId DeviceId)
```

AST · строки 68–87

```
70 Объявляет — FInputDeviceRegistry& Registry = Get();
71 Объявляет — FReadScopeLock ScopeLock(Registry.Lock);
73 Ветка препроцессора — #if !UE_BUILD_SHIPPING
76   Если (const FInputDeviceDescriptor* Simulated = Registry.SimulatedDescriptors.Find(DeviceId))
78     Возвращает *Simulated
82 Если (const FInputDeviceDescriptor* Found = Registry.Descriptors.Find(DeviceId))
84   Возвращает *Found
86 Возвращает TOptional<FInputDeviceDescriptor>()
```

<a id="sym-1170511"></a>

## FInputDeviceRegistry::SetSimulatedDescriptor

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 91 · function

```
void FInputDeviceRegistry::SetSimulatedDescriptor(const FInputDeviceId DeviceId,const FInputDeviceDescriptor & SimulatedDescriptor)
```

AST · строки 91–98

```
93 Вызывает UE_LOGF(LogInputDeviceRegistry, Log, "SetSimulatedDescriptor: DeviceId=%d %ls", DeviceId.GetId(), *SimulatedDescriptor.ToString())
95 Объявляет — FInputDeviceRegistry& Registry = Get();
96 Объявляет — FWriteScopeLock ScopeLock(Registry.Lock);
97 Вызывает Registry.SimulatedDescriptors.Add(DeviceId, SimulatedDescriptor)
```

<a id="sym-1170512"></a>

## FInputDeviceRegistry::ClearSimulatedDescriptor

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 100 · function

```
void FInputDeviceRegistry::ClearSimulatedDescriptor(const FInputDeviceId DeviceId)
```

AST · строки 100–107

```
102 Вызывает UE_LOGF(LogInputDeviceRegistry, Log, "ClearSimulatedDescriptor: DeviceId=%d", DeviceId.GetId())
104 Объявляет — FInputDeviceRegistry& Registry = Get();
105 Объявляет — FWriteScopeLock ScopeLock(Registry.Lock);
106 Вызывает Registry.SimulatedDescriptors.Remove(DeviceId)
```

<a id="sym-1170513"></a>

## FInputDeviceRegistry::ClearAllSimulatedDescriptors

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 109 · function

```
void FInputDeviceRegistry::ClearAllSimulatedDescriptors()
```

AST · строки 109–116

```
111 Вызывает UE_LOGF(LogInputDeviceRegistry, Log, "ClearAllSimulatedDescriptors")
113 Объявляет — FInputDeviceRegistry& Registry = Get();
114 Объявляет — FWriteScopeLock ScopeLock(Registry.Lock);
115 Вызывает Registry.SimulatedDescriptors.Reset()
```

<a id="sym-1170514"></a>

## FInputDeviceRegistry::OnInputDeviceDescriptorChanged

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 119 · function

```
FOnInputDeviceDescriptorChanged & FInputDeviceRegistry::OnInputDeviceDescriptorChanged()
```

Границы Ctags · строки 119–122

```
121 Возвращает Get().DescriptorChangedDelegate
```

<a id="sym-1170515"></a>

## FInputDeviceRegistry::LogRegistryContents

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 124 · function

```
void FInputDeviceRegistry::LogRegistryContents()
```

AST · строки 124–153

```
126 Объявляет — FInputDeviceRegistry& Registry = Get();
127 Объявляет — FReadScopeLock ScopeLock(Registry.Lock);
129 Вызывает UE_LOGF(LogInputDeviceRegistry, Display, "Input Device Registry contents:")
130 Вызывает UE_LOGF(LogInputDeviceRegistry, Display, "  Registered descriptors: %d", Registry.Descriptors.Num())
131 Перебор — for (const TPair<FInputDeviceId, FInputDeviceDescriptor>& Pair : Registry.Descriptors)
133   Ветка препроцессора — #if !UE_BUILD_SHIPPING
134     Объявляет — const bool bSimulated = Registry.SimulatedDescriptors.Contains(Pair.Key);
135     Ветка препроцессора — #else
136       Объявляет — const bool bSimulated = false;
138   Вызывает UE_LOGF(LogInputDeviceRegistry, Display, "    [%ls] %ls", bSimulated ? TEXT("OVERRIDDEN") : TEXT("ACTIVE    "), *Pair.Value.ToString())
143 Ветка препроцессора — #if !UE_BUILD_SHIPPING
144   Вызывает UE_LOGF(LogInputDeviceRegistry, Display, "  Simulated descriptors: %d", Registry.SimulatedDescriptors.Num())
145   Перебор — for (const TPair<FInputDeviceId, FInputDeviceDescriptor>& Pair : Registry.SimulatedDescriptors)
147     Объявляет — const bool bShadowsReal = Registry.Descriptors.Contains(Pair.Key);
148     Вызывает UE_LOGF(LogInputDeviceRegistry, Display, "    [%ls] %ls", bShadowsReal ? TEXT("SHADOWS  ") : TEXT("STANDALONE"), *Pair.Value.ToString())
```

<a id="sym-1170516"></a>

## __anonc1d5c4690102

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 169 · function

```
__anonc1d5c4690102(const TArray<FString>& Args)
```

Лямбда AST · строки 169–202

```
168 Захват лямбды — []
170 Если (Args.Num() < 2)
172   Вызывает UE_LOGF(LogInputDeviceRegistry, Warning, "Input.Devices.SetDeviceDesc: expected 2 arguments: <DeviceId> <InputDeviceName>::<HardwareDeviceIdentifier>")
174   Завершает вызов без значения
177 Объявляет — const int32 RawDeviceId = FCString::Atoi(*Args[0]);
178 Объявляет — const FInputDeviceId DeviceId = FInputDeviceId::CreateFromInternalId(RawDeviceId);
179 Если (!DeviceId.IsValid())
181   Вызывает UE_LOGF(LogInputDeviceRegistry, Warning, "Input.Devices.SetDeviceDesc: DeviceId '%ls' is not valid.", *Args[0])
183   Завершает вызов без значения
187 Объявляет — FString InputDeviceName;
188 Объявляет — FString HardwareDeviceIdentifier;
189 Если (!Args[1].Split(TEXT("::"), &InputDeviceName, &HardwareDeviceIdentifier))
191   Вызывает UE_LOGF(LogInputDeviceRegistry, Warning, "Input.Devices.SetDeviceDesc: argument '%ls' is not in the expected format <InputDeviceName>::<HardwareDeviceIdentifier>", *Args[1])
194   Завершает вызов без значения
197 Объявляет — FInputDeviceDescriptor Desc;
198 Записывает в Desc.HardwareDeviceHandle значение DeviceId
199 Записывает в Desc.InputDeviceName значение FName(*InputDeviceName)
200 Записывает в Desc.HardwareDeviceIdentifier значение FName(*HardwareDeviceIdentifier)
201 Вызывает FInputDeviceRegistry::SetSimulatedDescriptor(DeviceId, Desc)
```

<a id="sym-1170517"></a>

## __anonc1d5c4690202

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 211 · function

```
__anonc1d5c4690202(const TArray<FString>& Args)
```

Лямбда AST · строки 211–229

```
210 Захват лямбды — []
212 Если (Args.Num() < 1)
214   Вызывает UE_LOGF(LogInputDeviceRegistry, Warning, "Input.Devices.ClearSimulatedDescriptor: expected 1 argument: <DeviceId>")
216   Завершает вызов без значения
219 Объявляет — const int32 RawDeviceId = FCString::Atoi(*Args[0]);
220 Объявляет — const FInputDeviceId DeviceId = FInputDeviceId::CreateFromInternalId(RawDeviceId);
221 Если (!DeviceId.IsValid())
223   Вызывает UE_LOGF(LogInputDeviceRegistry, Warning, "Input.Devices.ClearSimulatedDescriptor: DeviceId '%ls' is not valid.", *Args[0])
225   Завершает вызов без значения
228 Вызывает FInputDeviceRegistry::ClearSimulatedDescriptor(DeviceId)
```

<a id="sym-1170518"></a>

## __anonc1d5c4690302

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 237 · function

```
__anonc1d5c4690302()
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — []
238 Вызывает FInputDeviceRegistry::ClearAllSimulatedDescriptors()
```

<a id="sym-1170519"></a>

## __anonc1d5c4690402

Source/Runtime/ApplicationCore/Private/GenericPlatform/InputDeviceRegistry.cpp, строка 249 · function

```
__anonc1d5c4690402()
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — []
250 Вызывает FInputDeviceRegistry::LogRegistryContents()
```

<a id="sym-1170520"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ApplicationCore/Private/HAL/PlatformFramePacer.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFramePacer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1170521"></a>

## __anon357c931e0102

Source/Runtime/ApplicationCore/Private/HAL/PlatformFramePacer.cpp, строка 13 · function

```
__anon357c931e0102(const TArray<FString>& Args)
```

Лямбда AST · строки 13–24

```
12 Захват лямбды — []
14 Если (Args.Num() > 0)
16   Объявляет — int32 RequestFramePace = (int32)FCString::Atod(*Args[0]);
17   Объявляет — int32 ResultFramePace = FPlatformRHIFramePacer::SetFramePace(RequestFramePace);
18   Вызывает UE_LOGF(LogFramePacer, Display, "r.FramePace : requesting %d, set as %d", RequestFramePace, ResultFramePace)
20 Иначе
22   Вызывает UE_LOGF(LogFramePacer, Display, "r.FramePace : current frame pace is %d", FPlatformRHIFramePacer::GetFramePace())
```

<a id="sym-1170522"></a>

## DumpAccessibilityStatsForwarder

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityCache.cpp, строка 19 · function

```
void DumpAccessibilityStatsForwarder()
```

AST с фрагментами · строки 19–22

```
21 Фрагмент с неоднозначным синтаксисом — [[FIOSAccessibilityCache AccessibilityElementCache] DumpAccessibilityStats]
21 Операция — ;
```

<a id="sym-1170523"></a>

## IConsoleManager::Get

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityCache.cpp, строка 30 · prototype

```
IConsoleManager::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 46](symbols-1172.md#sym-1171448) · [строка 1311](symbols-1172.md#sym-1171596) · [строка 1427](symbols-1172.md#sym-1171604) · [строка 1441](symbols-1172.md#sym-1171605)

<a id="sym-1170524"></a>

## __anon3cab30970102

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityCache.cpp, строка 101 · function

```
__anon3cab30970102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1170524)

<a id="sym-1170525"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityCache.cpp, строка 143 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([Ids](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170526"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 120 · prototype

```
check(Child)
```

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

Комментарий исходника

```
Retrieved child should never be Nil
```

<a id="sym-1170527"></a>

## __anon6802d30d0102

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 241 · function

```
__anon6802d30d0102()
```

Лямбда AST с фрагментами · строки 241–257

```
240 Захват лямбды — [IOSAppDelegate WaitAndRunOnGameThread:[TempId, X, Y, &FoundId, &TempLabel, &TempHint, &TempValue]
242 Объявляет — const TSharedPtr<IAccessibleWidget> Widget = [IOSAppDelegate GetDelegate].IOSApplication->GetAccessibleMessageHandler()->GetAccessibleWidgetFromId(TempId);
243 Если (Widget.IsValid())
245   Объявляет — const TSharedPtr<IAccessibleWidget> HitWidget = Widget->GetWindow()->AsWindow()->GetChildAtPosition(X, Y);
246   Если (HitWidget.IsValid())
248     Записывает в FoundId значение HitWidget->GetId()
249     Записывает в TempLabel значение HitWidget->GetWidgetName()
250     Записывает в TempHint значение HitWidget->GetHelpText()
251     Если (HitWidget->AsProperty())
253       Записывает в TempValue значение HitWidget->AsProperty()->GetValue()
```

<a id="sym-1170528"></a>

## __anon6802d30d0202

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 300 · function

```
__anon6802d30d0202()
```

Лямбда AST с фрагментами · строки 300–351

```
299 Захват лямбды — [InId]
301 Объявляет — TSharedPtr<IAccessibleWidget> Widget = [IOSAppDelegate GetDelegate].IOSApplication->GetAccessibleMessageHandler()->GetAccessibleWidgetFromId(InId);
302 Если (Widget.IsValid())
305   Объявляет — UIAccessibilityTraits InitialTraits = UIAccessibilityTraitNone;
306   Если (Widget->AsProperty() && !FMath::IsNearlyZero(Widget->AsProperty()->GetStepSize()))
308     Обновляет InitialTraits операцией |= с UIAccessibilityTraitAdjustable
310   Если (Widget->AsActivatable())
312     Обновляет InitialTraits операцией |= с UIAccessibilityTraitButton
314   Если (Widget->GetWidgetType() == EAccessibleWidgetType::Image)
316     Обновляет InitialTraits операцией |= с UIAccessibilityTraitImage
318   Если (Widget->GetWidgetType() == EAccessibleWidgetType::Hyperlink)
320     Обновляет InitialTraits операцией |= с UIAccessibilityTraitLink
322   Если (!Widget->IsEnabled())
324     Обновляет InitialTraits операцией |= с UIAccessibilityTraitNotEnabled
326   Объявляет — FString InitialLabel = Widget->GetWidgetName();
327   Объявляет — FString InitialHint = Widget->GetHelpText();
328   Объявляет — FString InitialValue;
329   Если (Widget->AsProperty())
331     Записывает в InitialValue значение Widget->AsProperty()->GetValue()
333   Объявляет — AccessibleWidgetId InitialParentId = IAccessibleWidget::InvalidAccessibleWidgetId;
334   Объявляет — TSharedPtr<IAccessibleWidget> InitialParent = Widget->GetParent();
335   Если (InitialParent.IsValid())
337     Записывает в InitialParentId значение InitialParent->GetId()
340   Вызывает dispatch_async(dispatch_get_main_queue(), ^ { FIOSAccessibilityLeaf* Self = [[FIOSAccessibilityCache AccessibilityElementCache] GetAccessibilityElement:InId]; Self.Traits = InitialTraits; Self.Label = InitialLabel; Self.Hint = InitialHint; Self.Value = InitialValue; Self.LastCachedStringTime = FPlatformTime::Seconds(); [Self SetParent:InitialParentId]; })
```

<a id="sym-1170529"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 351 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([InId](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170530"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 411 · prototype

```
check(Parent)
```

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

Комментарий исходника

```
Parent should always be valid at this point
```

<a id="sym-1170531"></a>

## Empty

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 437 · prototype

```
Label. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170532"></a>

## Empty

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 438 · prototype

```
Hint. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170533"></a>

## Empty

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 439 · prototype

```
Value. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170534"></a>

## __anon6802d30d0302

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 447 · function

```
__anon6802d30d0302()
```

Тело лямбды с фрагментами · строки 447–458

```
448 Объявляет — const TSharedPtr<IAccessibleWidget> Widget = [IOSAppDelegate GetDelegate].IOSApplication->GetAccessibleMessageHandler()->GetAccessibleWidgetFromId(SelfId);
449 Если (Widget.IsValid())
451   Записывает в TempLabel значение Widget->GetWidgetName()
452   Записывает в TempHint значение Widget->GetHelpText()
453   Если (Widget->AsProperty())
455     Записывает в TempValue значение Widget->AsProperty()->GetValue()
```

<a id="sym-1170535"></a>

## __anon6802d30d0402

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 522 · function

```
__anon6802d30d0402()
```

Лямбда AST с фрагментами · строки 522–533

```
521 Захват лямбды — [TempId]
523 Объявляет — TSharedPtr<IAccessibleWidget> Widget = [IOSAppDelegate GetDelegate].IOSApplication->GetAccessibleMessageHandler()->GetAccessibleWidgetFromId(TempId);
524 Если (Widget.IsValid())
526   Объявляет — IAccessibleProperty* Property = Widget->AsProperty();
527   Если (Property && !FMath::IsNearlyZero(Property->GetStepSize()))
529     Объявляет — const float CurrentValue = FCString::Atof(*Property->GetValue());
530     Вызывает Property->SetValue(FString::SanitizeFloat(CurrentValue + Property->GetStepSize()))
```

<a id="sym-1170536"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 533 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([TempId](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170537"></a>

## __anon6802d30d0502

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 541 · function

```
__anon6802d30d0502()
```

Лямбда AST с фрагментами · строки 541–552

```
540 Захват лямбды — [TempId]
542 Объявляет — TSharedPtr<IAccessibleWidget> Widget = [IOSAppDelegate GetDelegate].IOSApplication->GetAccessibleMessageHandler()->GetAccessibleWidgetFromId(TempId);
543 Если (Widget.IsValid())
545   Объявляет — IAccessibleProperty* Property = Widget->AsProperty();
546   Если (Property && !FMath::IsNearlyZero(Property->GetStepSize()))
548     Объявляет — const float CurrentValue = FCString::Atof(*Property->GetValue());
549     Вызывает Property->SetValue(FString::SanitizeFloat(CurrentValue - Property->GetStepSize()))
```

<a id="sym-1170538"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/Accessibility/IOSAccessibilityElement.cpp, строка 552 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([TempId](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170539"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 60 · prototype

```
DEFINE_LOG_CATEGORY(LogIOSAudioSession)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170540"></a>

## __anon91d5d9400102

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 113 · function

```
__anon91d5d9400102(const TArray<FString>& Args)
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — []
114 Если (Args.Num() > 0)
116   Объявляет — int32 RequestRotation = (int32)FCString::Atod(*Args[0]);
117   Вызывает FPlatformMisc::SetAllowedDeviceOrientation((EDeviceScreenOrientation)RequestRotation)
```

<a id="sym-1170541"></a>

## SignalHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 125 · function

```
void SignalHandler(int32 Signal,struct __siginfo * Info,void * Context)
```

AST · строки 125–142

```
127 Объявляет — static int32 bHasEntered = 0;
128 Если (FPlatformAtomics::InterlockedCompareExchange(&bHasEntered, 1, 0) == 0)
130   Объявляет — const SIZE_T StackTraceSize = 65535;
131   Объявляет — ANSICHAR* StackTrace = (ANSICHAR*)FMemory::Malloc(StackTraceSize);
132   Записывает в StackTrace[0] значение 0
135   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 0, (ucontext_t*)Context)
136   Вызывает UE_LOGF(LogIOS, Error, "%ls", ANSI_TO_TCHAR(StackTrace))
137   Вызывает FMemory::Free(StackTrace)
139   Вызывает GError->HandleError()
140   Вызывает FPlatformMisc::RequestExit(true)
```

<a id="sym-1170542"></a>

## InstallSignalHandlers

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 144 · function

```
void InstallSignalHandlers()
```

AST · строки 144–160

```
146 Объявляет — struct sigaction Action;
147 Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
149 Записывает в Action.sa_sigaction значение SignalHandler
150 Вызывает sigemptyset(&Action.sa_mask)
151 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
153 Вызывает sigaction(SIGQUIT, &Action, NULL)
154 Вызывает sigaction(SIGILL, &Action, NULL)
155 Вызывает sigaction(SIGEMT, &Action, NULL)
156 Вызывает sigaction(SIGFPE, &Action, NULL)
157 Вызывает sigaction(SIGBUS, &Action, NULL)
158 Вызывает sigaction(SIGSEGV, &Action, NULL)
159 Вызывает sigaction(SIGSYS, &Action, NULL)
```

<a id="sym-1170543"></a>

## LexFromString

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 162 · function

```
void LexFromString(EAudioFeature & OutFeature,const TCHAR * String)
```

AST · строки 162–201

```
164 Записывает в OutFeature значение EAudioFeature::NumFeatures
165 Если (FCString::Stricmp(String, TEXT("Playback")) == 0)
167   Записывает в OutFeature значение EAudioFeature::Playback
169 Иначе
169   Если (FCString::Stricmp(String, TEXT("Record")) == 0)
171     Записывает в OutFeature значение EAudioFeature::Record
173   Иначе
173     Если (FCString::Stricmp(String, TEXT("DoNotMixWithOthers")) == 0)
175       Записывает в OutFeature значение EAudioFeature::DoNotMixWithOthers
177     Иначе
177       Если (FCString::Stricmp(String, TEXT("VoiceChat")) == 0)
179         Записывает в OutFeature значение EAudioFeature::VoiceChat
181       Иначе
181         Если (FCString::Stricmp(String, TEXT("UseReceiver")) == 0)
183           Записывает в OutFeature значение EAudioFeature::UseReceiver
185         Иначе
185           Если (FCString::Stricmp(String, TEXT("DisableBluetoothSpeaker")) == 0)
187             Записывает в OutFeature значение EAudioFeature::DisableBluetoothSpeaker
189           Иначе
189             Если (FCString::Stricmp(String, TEXT("BluetoothMicrophone")) == 0)
191               Записывает в OutFeature значение EAudioFeature::BluetoothMicrophone
193             Иначе
193               Если (FCString::Stricmp(String, TEXT("BackgroundAudio")) == 0)
195                 Записывает в OutFeature значение EAudioFeature::BackgroundAudio
197               Иначе
197                 Если (FCString::Stricmp(String, TEXT("AllowHapticsAndSystemSoundsDuringRecording")) == 0)
199                   Записывает в OutFeature значение EAudioFeature::AllowHapticsAndSystemSoundsDuringRecording
```

<a id="sym-1170544"></a>

## LexToString

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 203 · function

```
FString LexToString(EAudioFeature Feature)
```

AST · строки 203–218

```
205 Выбор ветви — switch (Feature)
207   Ветка EAudioFeature::Playback
207     Возвращает TEXT("Playback")
208   Ветка EAudioFeature::Record
208     Возвращает TEXT("Record")
209   Ветка EAudioFeature::DoNotMixWithOthers
209     Возвращает TEXT("DoNotMixWithOthers")
210   Ветка EAudioFeature::VoiceChat
210     Возвращает TEXT("VoiceChat")
211   Ветка EAudioFeature::UseReceiver
211     Возвращает TEXT("UseReceiver")
212   Ветка EAudioFeature::DisableBluetoothSpeaker
212     Возвращает TEXT("DisableBluetoothSpeaker")
213   Ветка EAudioFeature::BluetoothMicrophone
213     Возвращает TEXT("BluetoothMicrophone")
214   Ветка EAudioFeature::BackgroundAudio
214     Возвращает TEXT("BackgroundAudio")
215   Ветка EAudioFeature::AllowHapticsAndSystemSoundsDuringRecording
215     Возвращает TEXT("AllowHapticsAndSystemSoundsDuringRecording")
216   Ветка default
216     Возвращает FString()
```

<a id="sym-1170545"></a>

## FIOSCoreDelegates::AddPushNotificationFilter

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 220 · function

```
FDelegateHandle FIOSCoreDelegates::AddPushNotificationFilter(const FPushNotificationFilter & FilterDel)
```

AST · строки 220–225

```
222 Объявляет — FDelegateHandle NewHandle(FDelegateHandle::EGenerateNewHandleType::GenerateNewHandle);
223 Вызывает PushNotificationFilters.Push({FilterDel, NewHandle})
224 Возвращает NewHandle
```

<a id="sym-1170546"></a>

## FIOSCoreDelegates::RemovePushNotificationFilter

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 227 · function

```
void FIOSCoreDelegates::RemovePushNotificationFilter(FDelegateHandle Handle)
```

AST · строки 227–232

```
229 Вызывает PushNotificationFilters.RemoveAll([Handle](const FFilterDelegateAndHandle& Entry) { return Entry.Handle == Handle; })
```

<a id="sym-1170547"></a>

## FIOSCoreDelegates::RemovePushNotificationFilter::__anon91d5d9400202

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 229 · function

```
FIOSCoreDelegates::RemovePushNotificationFilter::__anon91d5d9400202(const FFilterDelegateAndHandle& Entry)
```

Лямбда AST · строки 229–231

```
229 Захват лямбды — [Handle]
230 Возвращает Entry.Handle == Handle
```

<a id="sym-1170548"></a>

## FIOSCoreDelegates::PassesPushNotificationFilters

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 234 · function

```
bool FIOSCoreDelegates::PassesPushNotificationFilters(NSDictionary * Payload)
```

AST · строки 234–239

```
236 Возвращает Algo::AllOf(PushNotificationFilters, [Payload](const FFilterDelegateAndHandle& Entry) { return Entry.Filter.Execute(Payload); })
```

<a id="sym-1170549"></a>

## FIOSCoreDelegates::PassesPushNotificationFilters::__anon91d5d9400302

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 236 · function

```
FIOSCoreDelegates::PassesPushNotificationFilters::__anon91d5d9400302(const FFilterDelegateAndHandle& Entry)
```

Лямбда AST · строки 236–238

```
236 Захват лямбды — [Payload]
237 Возвращает Entry.Filter.Execute(Payload)
```

<a id="sym-1170550"></a>

## Scope

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 363 · prototype

```
FTaskTagScope Scope(ETaskTag::EGameThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170551"></a>

## FAppEntry::Init

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 370 · prototype

```
FAppEntry::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170552"></a>

## __anon91d5d9400402

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 400 · function

```
__anon91d5d9400402(IConsoleVariable* Variable)
```

Лямбда AST с фрагментами · строки 400–402

```
399 Захват лямбды — []
401 Фрагмент с неоднозначным синтаксисом — [IOSAppDelegate UpdateSupportedInterfaceOrientations]
401 Операция — ;
```

<a id="sym-1170553"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 404 · prototype

```
dispatch_async (,^{ ; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170554"></a>

## __anon91d5d9400502

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 413 · function

```
__anon91d5d9400502()
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — []
414 Записывает в GShowSplashScreen значение false
```

<a id="sym-1170555"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 424 · prototype

```
FIOSCoreDelegates::OnOpenURL. Broadcast(application,url,sourceApplication,annotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170556"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 432 · prototype

```
FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem (TEXT ("native")). Broadcast(Helper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170557"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 437 · prototype

```
dispatch_async (,^{ if (UIAccessibilityIsVoiceOverRunning()) { ; } }) dispatch_get_main_queue()
```

Комментарий исходника

```
Initialize accessibility code if VoiceOver is enabled. This must happen after Slate has been initialized.
```

<a id="sym-1170558"></a>

## FAppEntry::SuspendTick

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 449 · prototype

```
FAppEntry::SuspendTick()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170559"></a>

## __anon91d5d9400602

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 459 · function

```
__anon91d5d9400602()
```

Лямбда AST · строки 459–462

```
458 Захват лямбды — [bOtherAudioPlayingNow]
461 Вызывает FCoreDelegates::UserMusicInterruptDelegate.Broadcast(bOtherAudioPlayingNow)
```

<a id="sym-1170560"></a>

## __anon91d5d9400702

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 477 · function

```
__anon91d5d9400702()
```

Лямбда AST · строки 477–480

```
476 Захват лямбды — [bMuted, OutputVolume]
479 Вызывает FCoreDelegates::AudioMuteDelegate.Broadcast(bMuted, OutputVolume)
```

<a id="sym-1170561"></a>

## __anon91d5d9400802

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 490 · function

```
__anon91d5d9400802()
```

Лямбда AST · строки 490–493

```
489 Захват лямбды — [bMuted, OutputVolume]
492 Вызывает FCoreDelegates::AudioMuteDelegate.Broadcast(bMuted, OutputVolume)
```

<a id="sym-1170562"></a>

## FAppEntry::Tick

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 499 · prototype

```
FAppEntry::Tick()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170563"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 515 · prototype

```
dispatch_sync (,^{ [UIApplication sharedApplication].idleTimerDisabled = NO; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170564"></a>

## FAppEntry::Shutdown

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 521 · prototype

```
FAppEntry::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170565"></a>

## FLowLevelMemTracker::Get

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 550 · prototype

```
FLowLevelMemTracker::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170566"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 568 · prototype

```
dispatch_sync (,^{ Result = ([UIApplication sharedApplication].idleTimerDisabled == NO); }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170567"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 582 · prototype

```
dispatch_async (,^{ if (bEnabled) { if (self.IdleTimerEnableTimer == nil) { self.IdleTimerEnableTimer = [NSTimer scheduledTimerWithTimeInterval:IdleTimerEnablePeriod target:self selector:@selector(DeferredEnableIdleTimer) userInfo:nil repeats:NO]; } } else { if (self.IdleTimerEnableTimer != nil) { [self.IdleTimerEnableTimer invalidate]; self.IdleTimerEnableTimer = nil; } [UIApplication sharedApplication].idleTimerDisabled = NO; [UIApplication sharedApplication].idleTimerDisabled = YES; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170568"></a>

## __anon91d5d9400902

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 685 · function

```
__anon91d5d9400902()
```

Лямбда AST · строки 685–691

```
684 Захват лямбды — [self]
686 Записывает в self.bForceEmitOtherAudioPlaying значение true
687 Ветка препроцессора — #if USE_MUTE_SWITCH_DETECTION
688   Записывает в self.bForceEmitMutedState значение true
690 Записывает в self.bForceEmitVolume значение true
```

<a id="sym-1170569"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1021 · prototype

```
check(CVarScale)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

<a id="sym-1170570"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1033 · prototype

```
check(CVarResX)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

<a id="sym-1170571"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1034 · prototype

```
check(CVarResY)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

<a id="sym-1170572"></a>

## UIAccessibilityRegisterGestureConflictWithZoom

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1064 · prototype

```
UIAccessibilityRegisterGestureConflictWithZoom()
```

Комментарий исходника

```
warn about zoom conflicting
```

<a id="sym-1170573"></a>

## __anon91d5d9400a02

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1094 · function

```
__anon91d5d9400a02(float)
```

Лямбда AST с фрагментами · строки 1094–1105

```
1093 Захват лямбды — [self]
1095 Если (FCoreDelegates::OnActivatedByProtocol.IsBound())
1097   Вызывает FCoreDelegates::OnActivatedByProtocol.Broadcast(FString([[IOSAppDelegate GetDelegate] PendingActivationProtocol]), PLATFORMUSERID_NONE)
1099   Обновляет self.PendingActivationProtocol операцией = @ с ""
1100   Вызывает ProtocolActivationTickerHandle.Reset()
1101   Возвращает false
1104 Возвращает true
```

<a id="sym-1170574"></a>

## FTSTicker::RemoveTicker

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1111 · prototype

```
FTSTicker::RemoveTicker(ProtocolActivationTickerHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170575"></a>

## Reset

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1112 · prototype

```
ProtocolActivationTickerHandle. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170576"></a>

## FAppEntry::Suspend

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1130 · prototype

```
FAppEntry::Suspend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170577"></a>

## FIOSPlatformRHIFramePacer::Resume

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1134 · prototype

```
FIOSPlatformRHIFramePacer::Resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170578"></a>

## FAppEntry::Resume

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1135 · prototype

```
FAppEntry::Resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170579"></a>

## FIOSPlatformRHIFramePacer::Suspend

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1150 · prototype

```
FIOSPlatformRHIFramePacer::Suspend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170580"></a>

## FAppEntry::PreInit

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1224 · prototype

```
FAppEntry::PreInit(self,application)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170581"></a>

## __anon91d5d9400b02

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1264 · function

```
__anon91d5d9400b02(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity, FText >& OutMessages)
```

Лямбда AST с фрагментами · строки 1264–1286

```
1263 Захват лямбды — [&EnableThermalsReport = GEnableThermalsReport]
1265 Если (EnableThermalsReport)
1267   Фрагмент с неоднозначным синтаксисом — switch ([[NSProcessInfo processInfo] thermalState])
1269   Ветка NSProcessInfoThermalStateNominal
1269     Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(TEXT("Thermals are Nominal")))
1269     Выходит из ближайшего цикла или switch — break;
1270   Ветка NSProcessInfoThermalStateFair
1270     Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(TEXT("Thermals are Fair")))
1270     Выходит из ближайшего цикла или switch — break;
1271   Ветка NSProcessInfoThermalStateSerious
1271     Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(TEXT("Thermals are Serious")))
1271     Выходит из ближайшего цикла или switch — break;
1272   Ветка NSProcessInfoThermalStateCritical
1272     Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Error, FText::FromString(TEXT("Thermals are Critical")))
1272     Выходит из ближайшего цикла или switch — break;
1278 Ветка препроцессора — #if defined(VIEW_AVAUDIOSESSION_INFO)
1279   Объявляет — FString Message = FString::Printf( TEXT("Session Category: %s, Mode: %s, Options: %x"), UTF8_TO_TCHAR([[AVAudioSession sharedInstance].category UTF8String]), UTF8_TO_TCHAR([[AVAudioSession sharedInstance].mode UTF8String]), [AVAudioSession sharedInstance].categoryOptions);
1284   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(Message))
```

<a id="sym-1170582"></a>

## __anon91d5d9400c02

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1424 · function

```
__anon91d5d9400c02()
```

Лямбда AST с фрагментами · строки 1424–1438

```
1423 Захват лямбды — []
1425 Объявляет — FIOSApplication* Application = [IOSAppDelegate GetDelegate].IOSApplication;
1426 Вызывает Application->GetAccessibleMessageHandler()->SetActive(true)
1427 Объявляет — AccessibleWidgetId WindowId = Application->GetAccessibleMessageHandler()->GetAccessibleWindowId(Application->FindWindowByAppDelegateView());
1428 Вызывает dispatch_async(dispatch_get_main_queue(), ^{ IOSAppDelegate* Delegate = [IOSAppDelegate GetDelegate]; [Delegate.IOSView SetAccessibilityWindow:WindowId]; if (Delegate.AccessibilityCacheTimer == nil) { // Start caching accessibility data so that it can be returned instantly to IOS. If not cached, the data takes too long // to retrieve due to cross-thread waiting and IOS will timeout. Delegate.AccessibilityCacheTimer = [NSTimer scheduledTimerWithTimeInterval:0.25f target:[FIOSAccessibilityCache AccessibilityElementCache] selector:@selector(UpdateAllCachedProperties) userInfo:nil repeats:YES]; } })
```

<a id="sym-1170583"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1438 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170584"></a>

## __anon91d5d9400d02

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1447 · function

```
__anon91d5d9400d02()
```

Тело лямбды с фрагментами · строки 1447–1449

```
1448 Фрагмент с неоднозначным синтаксисом — [IOSAppDelegate GetDelegate].IOSApplication->
1448 Вызывает GetAccessibleMessageHandler()->SetActive(false)
```

<a id="sym-1170585"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1449 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170586"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1511 · prototype

```
dispatch_async (,^{ ; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170587"></a>

## __anon91d5d9400e02

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1668 · function

```
__anon91d5d9400e02()
```

Лямбда AST · строки 1668–1673

```
1667 Захват лямбды — [NewOrientation, Application, LocalCount]
1669 Ветка препроцессора — #if IOS_ROTATION_DEBUG_LOGGING
1670   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[rotation] didRotate: calling OrientationChanged(%d) from GT, count %d"), (int32)NewOrientation, LocalCount)
1672 Вызывает Application->OrientationChanged(NewOrientation)
```

<a id="sym-1170588"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1673 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([NewOrientation,Application,LocalCount](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170589"></a>

## CommandLineParameters

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1688 · prototype

```
FString CommandLineParameters(URLString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170590"></a>

## FIOSCommandLineHelper::InitCommandArgs

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1700 · prototype

```
FIOSCommandLineHelper::InitCommandArgs(CommandLineParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170591"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1712 · prototype

```
FIOSCoreDelegates::OnOpenURL. Broadcast(application,url,sourceApplication,annotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170592"></a>

## UE::GC::Private::SetSkipDestroy

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1751 · prototype

```
UE::GC::Private::SetSkipDestroy(true)
```

Комментарий исходника

```
Sent when the application is about to move from active to inactive
state. This can occur for certain types of temporary interruptions (such
as an incoming phone call or SMS message) or when the user quits the
application and it begins the transition to the background state.

Use this method to pause ongoing tasks, disable timers, and throttle
down OpenGL ES frame rates. Games should use this method to pause the
game.
```

<a id="sym-1170593"></a>

## __anon91d5d9400f02

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1756 · function

```
__anon91d5d9400f02()
```

Лямбда AST · строки 1756–1759

```
1755 Захват лямбды — []
1757 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.Broadcast()
1758 Вызывает FEmbeddedCommunication::AllowSleep(TEXT("Background"))
```

<a id="sym-1170594"></a>

## FViewport::SetGameRenderingEnabled

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1794 · prototype

```
FViewport::SetGameRenderingEnabled(false)
```

Комментарий исходника

```
Suspend all future rendering
```

<a id="sym-1170595"></a>

## FAppEntry::Suspend

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1798 · prototype

```
FAppEntry::Suspend(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170596"></a>

## __anon91d5d9401002

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1805 · function

```
__anon91d5d9401002()
```

Лямбда AST · строки 1805–1811

```
1804 Захват лямбды — []
1806 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1807 Если (!RHICmdList.Bypass())
1809   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1170597"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1823 · prototype

```
FIOSCoreDelegates::OnWillResignActive. Broadcast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170598"></a>

## FAppEntry::Suspend

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1853 · prototype

```
FAppEntry::Suspend(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170599"></a>

## FBackgroundURLSessionHandler::HandleDidEnterBackground

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1855 · prototype

```
FBackgroundURLSessionHandler::HandleDidEnterBackground()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170600"></a>

## FBackgroundURLSessionHandler::HandleWillEnterForeground

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1887 · prototype

```
FBackgroundURLSessionHandler::HandleWillEnterForeground()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170601"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1928 · prototype

```
FIOSCoreDelegates::OnDidBecomeActive. Broadcast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170602"></a>

## UE::GC::Private::SetSkipDestroy

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1930 · prototype

```
UE::GC::Private::SetSkipDestroy(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170603"></a>

## FViewport::SetGameRenderingEnabled

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1940 · prototype

```
FViewport::SetGameRenderingEnabled(true)
```

Комментарий исходника

```
Resume Rendering
```

<a id="sym-1170604"></a>

## FAppEntry::RestartAudio

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1945 · prototype

```
FAppEntry::RestartAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170605"></a>

## FAppEntry::Resume

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1946 · prototype

```
FAppEntry::Resume(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170606"></a>

## __anon91d5d9401102

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1954 · function

```
__anon91d5d9401102()
```

Лямбда AST · строки 1954–1959

```
1953 Захват лямбды — []
1956 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.Broadcast()
1958 Вызывает FEmbeddedCommunication::AllowSleep(TEXT("Background"))
```

<a id="sym-1170607"></a>

## FCoreDelegates::GetApplicationWillTerminateDelegate

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 1990 · prototype

```
FCoreDelegates::GetApplicationWillTerminateDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170608"></a>

## FPlatformMisc::HandleLowMemoryWarning

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2017 · prototype

```
FPlatformMisc::HandleLowMemoryWarning()
```

Комментарий исходника

```
Tells the delegate when the application receives a memory warning from the system
```

<a id="sym-1170609"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2024 · prototype

```
FCoreDelegates::ApplicationPerformFetchDelegate. Broadcast()
```

Комментарий исходника

```
NOTE: the completionHandler must be called within 30 seconds
```

<a id="sym-1170610"></a>

## completionHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2025 · prototype

```
completionHandler(UIBackgroundFetchResultNewData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170611"></a>

## Id

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2037 · prototype

```
FString Id(identifier)
```

Комментарий исходника

```
Invoke background session with this identifier if needed to handle these events
```

<a id="sym-1170612"></a>

## FBackgroundURLSessionHandler::HandleEventsForBackgroundURLSession

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2038 · prototype

```
FBackgroundURLSessionHandler::HandleEventsForBackgroundURLSession(Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170613"></a>

## Broadcast

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2040 · prototype

```
FCoreDelegates::ApplicationBackgroundSessionEventDelegate. Broadcast(Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170614"></a>

## completionHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2049 · prototype

```
completionHandler(UIBackgroundFetchResultNoData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170615"></a>

## __anon91d5d9401202

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2073 · function

```
__anon91d5d9401202()
```

Лямбда AST · строки 2073–2075

```
2072 Захват лямбды — [Token]
2074 Вызывает FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.Broadcast(Token)
```

<a id="sym-1170616"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2075 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([Token](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170617"></a>

## __anon91d5d9401302

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2084 · function

```
__anon91d5d9401302()
```

Лямбда AST · строки 2084–2086

```
2083 Захват лямбды — [errorDescription]
2085 Вызывает FCoreDelegates::ApplicationFailedToRegisterForRemoteNotificationsDelegate.Broadcast(errorDescription)
```

<a id="sym-1170618"></a>

## TStatId

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2086 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([errorDescription](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170619"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2149 · prototype

```
dispatch_async (,^{ if (@available(iOS 16.0, visionOS 1.0, *)) { ; } else { [UIViewController attemptRotationToDeviceOrientation]; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170620"></a>

## HandleReceivedNotification

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2166 · function

```
bool HandleReceivedNotification(UNNotification * notification)
```

AST с фрагментами · строки 2166–2232

```
2168 Объявляет — bool IsLocal = false;
2169 Объявляет — bool IsReadyToHandle = [IOSAppDelegate GetDelegate].bEngineInit;
2170 Если (IsReadyToHandle)
2172   Объявляет — NSString* NotificationType = (NSString*)[notification.request.content.userInfo objectForKey: @"NotificationType"]; if(NotificationType != nullptr) { FString LocalOrRemote(NotificationType); if(LocalOrRemote == FString("Local")) { IsLocal = true;
```

<a id="sym-1170621"></a>

## HandleReceivedNotification::__anon91d5d9401402

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2205 · function

```
HandleReceivedNotification::__anon91d5d9401402()
```

Лямбда AST · строки 2205–2207

```
2204 Захват лямбды — [activationEventFString, fireDate, AppState]
2206 Вызывает FCoreDelegates::ApplicationReceivedLocalNotificationDelegate.Broadcast(activationEventFString, fireDate, AppState)
```

<a id="sym-1170622"></a>

## HandleReceivedNotification::__anon91d5d9401502

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2226 · function

```
HandleReceivedNotification::__anon91d5d9401502()
```

Лямбда AST · строки 2226–2228

```
2225 Захват лямбды — [jsonFString, AppState]
2227 Вызывает FCoreDelegates::ApplicationReceivedRemoteNotificationDelegate.Broadcast(jsonFString, AppState)
```

<a id="sym-1170623"></a>

## HandleReceivedNotification

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2274 · function

```
bool HandleReceivedNotification(UNNotification * notification)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2274–2274

```
2274 Возвращает true
```

<a id="sym-1170624"></a>

## IOSShowLeaderboardUI

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2370 · function

```
bool IOSShowLeaderboardUI(const FString & CategoryName)
```

AST с фрагментами · строки 2370–2377

```
2373 Объявляет — NSString* CategoryToShow = [NSString stringWithFString : CategoryName];
2374 Операция — [[IOSAppDelegate GetDelegate] performSelectorOnMainThread:@selector(ShowLeaderboard : ) withObject:CategoryToShow waitUntilDone : NO];
2376 Возвращает true
```

<a id="sym-1170625"></a>

## IOSShowAchievementsUI

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2382 · function

```
bool IOSShowAchievementsUI()
```

AST с фрагментами · строки 2382–2389

```
2386 Операция — [[IOSAppDelegate GetDelegate] performSelectorOnMainThread:@selector(ShowAchievements) withObject:nil waitUntilDone : NO];
2388 Возвращает true
```

<a id="sym-1170626"></a>

## IOSShowDashboardUI

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2394 · function

```
bool IOSShowDashboardUI()
```

AST с фрагментами · строки 2394–2400

```
2397 Операция — [[IOSAppDelegate GetDelegate] performSelectorOnMainThread:@selector(ShowDashboard) withObject:nil waitUntilDone : NO];
2399 Возвращает true
```

<a id="sym-1170627"></a>

## completionHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSAppDelegate.cpp, строка 2510 · prototype

```
completionHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170628"></a>

## FIOSApplication::CreateIOSApplication

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 25 · function

```
FIOSApplication * FIOSApplication::CreateIOSApplication()
```

AST · строки 25–29

```
27 Вызывает SCOPED_BOOT_TIMING("FIOSApplication::CreateIOSApplication")
28 Возвращает new FIOSApplication()
```

<a id="sym-1170629"></a>

## FIOSApplication::FIOSApplication

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 31 · function

```
FIOSApplication::FIOSApplication()
```

AST с фрагментами · строки 31–61

```
32 Инициализирует — : GenericApplication(MakeShareable(new FIOSCursor())) , InputInterface( FIOSInputInterface::Create( MessageHandler ) ) , bHasLoadedInputPlugins(false) #if WITH_ACCESSIBILITY , AccessibilityAnnouncementDelayTimer(Nil)
39 Фрагмент с неоднозначным синтаксисом — [IOSAppDelegate GetDelegate].
39 Записывает в IOSApplication значение this
41 Если (TSharedPtr<FAppleKeyboardController> KeyboardController = InputInterface->GetKeyboardController().Pin())
43   Вызывает KeyboardController->OnAvailabilityChanged().AddRaw(this, &FIOSApplication::HandlePhysicalKeyboardConnectionChanged)
45   Если (KeyboardController->IsAnyKeyboardConnected())
47     Вызывает HandlePhysicalKeyboardConnectionChanged()
51 Если (TSharedPtr<FAppleMouseController> MouseController = InputInterface->GetMouseController().Pin())
53   Вызывает MouseController->OnAvailabilityChanged().AddRaw(this, &FIOSApplication::HandlePhysicalMouseConnectionChanged)
54   Вызывает MouseController->OnMovementDispatched().AddRaw(this, &FIOSApplication::HandleMouseMovement)
56   Если (MouseController->IsAnyMouseConnected())
58     Вызывает HandlePhysicalMouseConnectionChanged()
```

<a id="sym-1170630"></a>

## FIOSApplication::~FIOSApplication

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 63 · function

```
FIOSApplication::~FIOSApplication()
```

AST с фрагментами · строки 63–85

```
65 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
67 Ветка препроцессора — #if WITH_ACCESSIBILITY
68   Если (AccessibilityAnnouncementDelayTimer)
70     Фрагмент с неоднозначным синтаксисом — [AccessibilityAnnouncementDelayTimer invalidate ]; [AccessibilityAnnouncementDelayTimer release ]
71     Операция — ;
75 Если (TSharedPtr<FAppleKeyboardController> KeyboardController = InputInterface->GetKeyboardController().Pin())
77   Вызывает KeyboardController->OnAvailabilityChanged().RemoveAll(this)
80 Если (TSharedPtr<FAppleMouseController> MouseController = InputInterface->GetMouseController().Pin())
82   Вызывает MouseController->OnAvailabilityChanged().RemoveAll(this)
83   Вызывает MouseController->OnMovementDispatched().RemoveAll(this)
```

<a id="sym-1170631"></a>

## FIOSApplication::HandlePhysicalKeyboardConnectionChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 87 · function

```
void FIOSApplication::HandlePhysicalKeyboardConnectionChanged()
```

AST с фрагментами · строки 87–109

```
89 Объявляет — IOSViewController* ViewController = [[IOSAppDelegate GetDelegate] IOSController];
91 Если (!ensure(ViewController))
93   Завершает вызов без значения
96 Если (InputInterface->IsAnyPhysicalKeyboardConnected())
98   Записывает в ViewController.controllerUserInteractionEnabled значение false
99   Фрагмент с неоднозначным синтаксисом — [ViewController becomeFirstResponder]
99   Операция — ;
100   Вызывает UE_LOGF(LogIOS, Log, "[%s] External keyboard connected.", __func__)
102 Иначе
104   Записывает в ViewController.controllerUserInteractionEnabled значение true
105   Фрагмент с неоднозначным синтаксисом — [ViewController resignFirstResponder]
105   Операция — ;
107   Вызывает UE_LOGF(LogIOS, Log, "[%s] All external keyboards disconnected", __func__)
```

<a id="sym-1170632"></a>

## FIOSApplication::HandlePhysicalMouseConnectionChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 111 · function

```
void FIOSApplication::HandlePhysicalMouseConnectionChanged()
```

AST · строки 111–131

```
113 Объявляет — bool bWasAttached = bIsMouseAttached;
114 Объявляет — TSharedPtr<FAppleMouseController> MouseController = InputInterface->GetMouseController().Pin();
115 Если (MouseController && MouseController->IsAnyMouseConnected())
117   Записывает в bIsMouseAttached значение true
118   Вызывает UE_LOGF(LogIOS, Log, "[%s] External Mouse connected.", __func__)
120 Иначе
122   Записывает в bIsMouseAttached значение false
123   Вызывает UE_LOGF(LogIOS, Log, "[%s] All external mice disconnected", __func__)
126 Если (bWasAttached != bIsMouseAttached)
128   Вызывает Cursor->Show(bIsMouseAttached)
129   Вызывает MessageHandler->OnCursorSet()
```

<a id="sym-1170633"></a>

## FIOSApplication::HandleMouseMovement

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 133 · function

```
void FIOSApplication::HandleMouseMovement(FIntVector2 MovementDelta)
```

AST · строки 133–137

```
135 Объявляет — const FVector2D TargetPos = Cursor->GetPosition() + FVector2D(MovementDelta);
136 Вызывает Cursor->SetPosition(FMath::TruncToInt(TargetPos.X), FMath::TruncToInt(TargetPos.Y))
```

<a id="sym-1170634"></a>

## FIOSApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 139 · function

```
FModifierKeysState FIOSApplication::GetModifierKeys() const
```

AST · строки 139–147

```
141 Если (TSharedPtr<FAppleKeyboardController> KeyboardController = InputInterface->GetKeyboardController().Pin())
143   Возвращает KeyboardController->GetModifierKeys()
146 Возвращает FModifierKeysState()
```

<a id="sym-1170635"></a>

## FIOSApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 149 · function

```
bool FIOSApplication::IsMouseAttached() const
```

AST · строки 149–152

```
151 Возвращает bIsMouseAttached
```

<a id="sym-1170636"></a>

## FIOSApplication::InitializeWindow

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 154 · function

```
void FIOSApplication::InitializeWindow(const TSharedRef<FGenericWindow> & InWindow,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

AST с фрагментами · строки 154–164

```
156 Объявляет — const TSharedRef< FIOSWindow > Window = StaticCastSharedRef< FIOSWindow >( InWindow );
157 Объявляет — const TSharedPtr< FIOSWindow > ParentWindow = StaticCastSharedPtr< FIOSWindow >( InParent );
159 Вызывает Windows.Add( Window )
161 Вызывает dispatch_sync(dispatch_get_main_queue(), ^{ Window->Initialize( this, InDefinition, ParentWindow, bShowImmediately ); })
```

<a id="sym-1170637"></a>

## FIOSApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 166 · function

```
void FIOSApplication::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 166–176

```
168 Вызывает GenericApplication::SetMessageHandler(InMessageHandler)
169 Вызывает InputInterface->SetMessageHandler(InMessageHandler)
171 Объявляет — TArray<IInputDeviceModule*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<IInputDeviceModule>(IInputDeviceModule::GetModularFeatureName());
172 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
174   Вызывает (*DeviceIt)->SetMessageHandler(InMessageHandler)
```

<a id="sym-1170638"></a>

## FIOSApplication::SetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 179 · function

```
void FIOSApplication::SetAccessibleMessageHandler(const TSharedRef<FGenericAccessibleMessageHandler> & InAccessibleMessageHandler)
```

AST · строки 179–188

```
181 Вызывает GenericApplication::SetAccessibleMessageHandler(InAccessibleMessageHandler)
183 Объявляет — FGenericAccessibleUserRegistry& UserRegistry = InAccessibleMessageHandler->GetAccessibleUserRegistry();
185 Вызывает ensure(UserRegistry.RegisterUser(MakeShared<FGenericAccessibleUser>(FGenericAccessibleUserRegistry::GetPrimaryUserIndex())))
186 Вызывает InAccessibleMessageHandler->SetAccessibleEventDelegate(FGenericAccessibleMessageHandler::FAccessibleEvent::CreateRaw(this, &FIOSApplication::OnAccessibleEventRaised))
187 Вызывает InAccessibleMessageHandler->SetActive(UIAccessibilityIsVoiceOverRunning())
```

<a id="sym-1170639"></a>

## FIOSApplication::AddExternalInputDevice

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 191 · function

```
void FIOSApplication::AddExternalInputDevice(TSharedPtr<IInputDevice> InputDevice)
```

AST · строки 191–197

```
193 Если (InputDevice.IsValid())
195   Вызывает ExternalInputDevices.Add(MoveTemp(InputDevice))
```

<a id="sym-1170640"></a>

## FIOSApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 199 · function

```
void FIOSApplication::PollGameDeviceState(const float TimeDelta)
```

AST с фрагментами · строки 199–239

```
201 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { // Create all externally-implemented input devices from loaded modules. if (!bHasLoadedInputPlugins) { TArray<IInputDeviceModule*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<IInputDeviceModule>(IInputDeviceModule::GetModularFeatureName())
206 Операция — ;
207 Цикл — for (auto InputPluginIt = PluginImplementations.CreateIterator(); InputPluginIt; ++InputPluginIt)
209   Объявляет — TSharedPtr<IInputDevice> Device = (*InputPluginIt)->CreateInputDevice(MessageHandler);
210   Вызывает AddExternalInputDevice(MoveTemp(Device))
214 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FIOSApplication::OnInputDeviceModuleRegistered)
216 Записывает в bHasLoadedInputPlugins значение true
```

<a id="sym-1170641"></a>

## FIOSApplication::GetWorkArea

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 241 · function

```
FPlatformRect FIOSApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

AST с фрагментами · строки 241–248

```
243 Объявляет — __block FPlatformRect Rect;
244 Вызывает dispatch_sync(dispatch_get_main_queue(), ^{ Rect = FIOSWindow::GetScreenRect(); })
247 Возвращает Rect
```

<a id="sym-1170642"></a>

## FDisplayMetrics::RebuildDisplayMetrics

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 260 · function

```
void FDisplayMetrics::RebuildDisplayMetrics(FDisplayMetrics & OutDisplayMetrics)
```

AST с фрагментами · строки 260–318

```
262 Объявляет — FPlatformRect Rect;
263 Объявляет — CGFloat ContentScaleFactor;
264 Записывает в Rect значение FIOSWindow::GetScreenRect()
265 Объявляет — const FIOSView *View = [[IOSAppDelegate GetDelegate] IOSView]; [View CalculateContentScaleFactor:Rect.Right ScreenHeight:Rect.Bottom]; ContentScaleFactor = View.contentScaleFactor;
270 Записывает в OutDisplayMetrics.PrimaryDisplayWorkAreaRect значение Rect
271 Записывает в OutDisplayMetrics.VirtualDisplayRect значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect
274 Записывает в OutDisplayMetrics.PrimaryDisplayWidth значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Right - OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Left
275 Записывает в OutDisplayMetrics.PrimaryDisplayHeight значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Top
277 Ветка препроцессора — #if !PLATFORM_TVOS
279   Объявляет — TAutoConsoleVariable<float>* CVar_Left = nullptr;
280   Объявляет — TAutoConsoleVariable<float>* CVar_Top = nullptr;
281   Объявляет — TAutoConsoleVariable<float>* CVar_Right = nullptr;
282   Объявляет — TAutoConsoleVariable<float>* CVar_Bottom = nullptr;
285   Если (FIOSApplication::CachedOrientation == UIInterfaceOrientationLandscapeLeft)
287     Записывает в CVar_Left значение &CVarSafeZone_Landscape_Left
288     Записывает в CVar_Right значение &CVarSafeZone_Landscape_Right
289     Записывает в CVar_Top значение &CVarSafeZone_Landscape_Top
290     Записывает в CVar_Bottom значение &CVarSafeZone_Landscape_Bottom
292   Иначе
292     Если (FIOSApplication::CachedOrientation == UIInterfaceOrientationLandscapeRight)
294       Записывает в CVar_Left значение &CVarSafeZone_Landscape_Right
295       Записывает в CVar_Right значение &CVarSafeZone_Landscape_Left
296       Записывает в CVar_Top значение &CVarSafeZone_Landscape_Top
297       Записывает в CVar_Bottom значение &CVarSafeZone_Landscape_Bottom
301   Объявляет — const double Inset_Left = (!CVar_Left || CVar_Left->AsVariable()->GetFloat() < 0.0f) ? CachedInsets.left : CVar_Left->AsVariable()->GetFloat();
302   Объявляет — const double Inset_Top = (!CVar_Top || CVar_Top->AsVariable()->GetFloat() < 0.0f) ? CachedInsets.top : CVar_Top->AsVariable()->GetFloat();
303   Объявляет — const double Inset_Right = (!CVar_Right || CVar_Right->AsVariable()->GetFloat() < 0.0f) ? CachedInsets.right : CVar_Right->AsVariable()->GetFloat();
304   Объявляет — const double Inset_Bottom = (!CVar_Bottom || CVar_Bottom->AsVariable()->GetFloat() < 0.0f) ? CachedInsets.bottom : CVar_Bottom->AsVariable()->GetFloat();
307   Записывает в OutDisplayMetrics.TitleSafePaddingSize.X значение Inset_Left
308   Записывает в OutDisplayMetrics.TitleSafePaddingSize.Y значение Inset_Top
309   Записывает в OutDisplayMetrics.TitleSafePaddingSize.Z значение Inset_Right
310   Записывает в OutDisplayMetrics.TitleSafePaddingSize.W значение Inset_Bottom
313   Обновляет OutDisplayMetrics.TitleSafePaddingSize операцией *= с ContentScaleFactor
315   Записывает в OutDisplayMetrics.ActionSafePaddingSize значение OutDisplayMetrics.TitleSafePaddingSize
```

<a id="sym-1170643"></a>

## FIOSApplication::CacheDisplayMetrics

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 321 · function

```
void FIOSApplication::CacheDisplayMetrics(UIInterfaceOrientation Orientation)
```

AST с фрагментами · строки 321–379

```
323 Записывает в CachedOrientation значение Orientation
326 Объявляет — UIWindow* Window = [[[UIApplication sharedApplication] delegate] window];
327 Объявляет — UIEdgeInsets OrientatedInsets = [Window safeAreaInsets];
329 Если (GIOSDelayRotationUntilPresent)
333   Объявляет — UIEdgeInsets PortraitInsets;
336   Фрагмент с неоднозначным синтаксисом — switch ([Window.windowScene interfaceOrientation]) { case UIInterfaceOrientationPortraitUpsideDown: PortraitInsets = UIEdgeInsetsMake(OrientatedInsets.bottom, OrientatedInsets.right, OrientatedInsets.top, OrientatedInsets.left); break; case UIInterfaceOrientationLandscapeLeft: PortraitInsets = UIEdgeInsetsMake(OrientatedInsets.right, OrientatedInsets.top, OrientatedInsets.left, OrientatedInsets.bottom); break; case UIInterfaceOrientationLandscapeRight: PortraitInsets = UIEdgeInsetsMake(OrientatedInsets.left, OrientatedInsets.bottom, OrientatedInsets.right, OrientatedInsets.top); break; case UIInterfaceOrientationPortrait: default: PortraitInsets = OrientatedInsets; break; } // Convert portrait to new orientation and cache switch (Orientation) { case UIInterfaceOrientationPortraitUpsideDown: CachedInsets = UIEdgeInsetsMake(PortraitInsets.bottom, PortraitInsets.right, PortraitInsets.top, PortraitInsets.left); break; case UIInterfaceOrientationLandscapeLeft: CachedInsets = UIEdgeInsetsMake(PortraitInsets.left, PortraitInsets.bottom, PortraitInsets.right, PortraitInsets.top); break; case UIInterfaceOrientationLandscapeRight: CachedInsets = UIEdgeInsetsMake(PortraitInsets.right, PortraitInsets.top, PortraitInsets.left, PortraitInsets.bottom); break; case UIInterfaceOrientationPortrait: default: CachedInsets = PortraitInsets; break; } } else { CachedInsets = OrientatedInsets; } #if IOS_ROTATION_DEBUG_LOGGING FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[rotation] CachedInsets top:%f left:%f bottom:%f right:%f\n"), CachedInsets.top, CachedInsets.left, CachedInsets.bottom, CachedInsets.right)
377   Операция — ;
378   Операция — #endif
```

<a id="sym-1170644"></a>

## FIOSApplication::MakeWindow

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 382 · function

```
TSharedRef<FGenericWindow> FIOSApplication::MakeWindow()
```

Возвращает результат FIOSWindow::Make без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает FIOSWindow::Make()
```

<a id="sym-1170645"></a>

## FIOSApplication::OrientationChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 389 · function

```
void FIOSApplication::OrientationChanged(UIInterfaceOrientation NewOrientation)
```

AST с фрагментами · строки 389–422

```
391 Ветка препроцессора — #if IOS_ROTATION_DEBUG_LOGGING
392   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[rotation] FIOSApplication::OrientationChanged: %d\n"), NewOrientation)
396 Фрагмент с неоднозначным синтаксисом — [FAppleAsyncTask CreateTaskWithBlock : ^
396 Вложенное определение — bool(void)
421 Фрагмент с неоднозначным синтаксисом — ]
421 Операция — ;
```

<a id="sym-1170646"></a>

## FIOSApplication::UpdateSafeZoneAfterRotation

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 424 · function

```
void FIOSApplication::UpdateSafeZoneAfterRotation()
```

AST с фрагментами · строки 424–445

```
427 Объявляет — UIWindow* Window = [[[UIApplication sharedApplication] delegate] window]; CachedInsets = [Window safeAreaInsets]; // notify the game thread of the safe zone change [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; FIOSApplication* App = AppDelegate.IOSApplication; FDisplayMetrics DisplayMetrics; FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics); App->BroadcastDisplayMetricsChanged(DisplayMetrics); FCoreDelegates::OnSafeFrameChangedEvent.Broadcast(); #if IOS_ROTATION_DEBUG_LOGGING FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[rotation] UpdateSafeZoneAfterRotation top:%f left:%f bottom:%f right:%f\n"), CachedInsets.top, CachedInsets.left, CachedInsets.bottom, CachedInsets.right); #endif return true; }];
```

<a id="sym-1170647"></a>

## FIOSApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 450 · function

```
bool FIOSApplication::IsGamepadAttached() const
```

AST · строки 450–458

```
452 Если (InputInterface.IsValid())
454   Возвращает InputInterface->IsGamepadAttached()
457 Возвращает false
```

<a id="sym-1170648"></a>

## FIOSApplication::FindWindowByAppDelegateView

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 460 · function

```
TSharedRef<FIOSWindow> FIOSApplication::FindWindowByAppDelegateView()
```

AST с фрагментами · строки 460–471

```
462 Перебор — for (const TSharedRef<FIOSWindow>& Window : Windows)
464   Если ([IOSAppDelegate GetDelegate].Window == static_cast<UIWindow*>(Window->GetOSWindowHandle()))
466     Возвращает Window
469 Вызывает check(false)
470 Возвращает Windows[0]
```

<a id="sym-1170649"></a>

## FIOSApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 473 · function

```
void FIOSApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 473–482

```
475 Если (Type == IInputDeviceModule::GetModularFeatureName())
477   Объявляет — IInputDeviceModule* Module = static_cast<IInputDeviceModule*>(ModularFeature);
479   Объявляет — TSharedPtr<IInputDevice> Device = Module->CreateInputDevice(MessageHandler);
480   Вызывает AddExternalInputDevice(MoveTemp(Device))
```

<a id="sym-1170650"></a>

## FIOSApplication::OnAccessibleEventRaised

Source/Runtime/ApplicationCore/Private/IOS/IOSApplication.cpp, строка 494 · function

```
void FIOSApplication::OnAccessibleEventRaised(const FAccessibleEventArgs & Args)
```

AST с фрагментами · строки 494–539

```
497 Вызывает check(IsInGameThread())
499 Объявляет — const AccessibleWidgetId Id = Args.Widget->GetId();
500 Выбор ветви — switch (Args.Event)
502   Ветка EAccessibleEvent::ParentChanged
504     Объявляет — const AccessibleWidgetId NewParentId = Args.NewValue.GetValue<AccessibleWidgetId>();
505     Вызывает dispatch_async(dispatch_get_main_queue(), ^{ [[[FIOSAccessibilityCache AccessibilityElementCache] GetAccessibilityElement:Id] SetParent:NewParentId]; })
511     Вызывает UIAccessibilityPostNotification(UIAccessibilityLayoutChangedNotification, nil)
512     Выходит из ближайшего цикла или switch — break;
514   Ветка EAccessibleEvent::WidgetRemoved
515     Вызывает dispatch_async(dispatch_get_main_queue(), ^{ // There is an ensure() in FSlateAccessibleMessageHandler::OnWidgetRemoved that makes sure the Slate Accessibility Tree // is up to date and the removed widget doesn't have an invalid parent.
			// Also, since we update the children of each FIOSAccessibilityLeaf in [FIOSAccessibilityCache  UpdateAllProperties], we don't need to // handle reparenting/orphaned accessibility children here FIOSAccessibilityLeaf* Element = [[FIOSAccessibilityCache AccessibilityElementCache] GetAccessibilityElement:Id]; [Element SetParent: IAccessibleWidget::InvalidAccessibleWidgetId]; [[FIOSAccessibilityCache AccessibilityElementCache] RemoveAccessibilityElement:Id]; })
524     Выходит из ближайшего цикла или switch — break;
525   Ветка EAccessibleEvent::Notification
527     Операция — NSString* Announcement = [NSString stringWithFString: Args.NewValue.GetValue<FString>()
528     Вызывает dispatch_async(dispatch_get_main_queue(), ^{ // If we don't sleep for a small period of time, system accessibility
				// announcements can stomp on this announcement and so it's never made AccessibilityAnnouncementDelayTimer = [NSTimer scheduledTimerWithTimeInterval:GIOSAccessibleAnnouncementDelay repeats:NO block:^(NSTimer* _Nonnull timer){ UIAccessibilityPostNotification(UIAccessibilityAnnouncementNotification, Announcement); AccessibilityAnnouncementDelayTimer = Nil; }]; })
537     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170651"></a>

## FConfigRules::FConfigRules

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 76 · function

```
FConfigRules::FConfigRules()
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-1170652"></a>

## FConfigRules::OpenAndGetVersionNumber

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 81 · function

```
int FConfigRules::OpenAndGetVersionNumber(const FString & PathIN,const FString & KeyIn,const FString & IVIn)
```

AST · строки 81–104

```
83 Вызывает check(Path.IsEmpty())
84 Записывает в Path значение PathIN
85 Записывает в Key значение KeyIn
86 Записывает в IV значение IVIn
88 Вызывает FFileHelper::LoadFileToArray(FileBytes, *Path)
90 Если (FileBytes.Num() > sizeof(FConfHeader))
92   Объявляет — FConfHeader ConfHeader = *((FConfHeader*)FileBytes.GetData());
93   Если (ByteSwap(ConfHeader.Sig) == ExpectedConfRuleSig)
95     Записывает в Version значение ByteSwap(ConfHeader.Version)
96     Записывает в UncompressedSize значение ByteSwap(ConfHeader.UncompressedSize)
99 Иначе
101   Вызывает CONF_LOG(LogConfigRules, Log, TEXT("ConfigRules: %s was not found."), *Path)
103 Возвращает Version
```

<a id="sym-1170653"></a>

## FConfigRules::GetData

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 106 · function

```
TConstArrayView<uint8> FConfigRules::GetData() const
```

AST · строки 106–109

```
108 Возвращает TConstArrayView<uint8>(FileBytes.GetData() + sizeof(FConfHeader), FileBytes.Num() - sizeof(FConfHeader))
```

<a id="sym-1170654"></a>

## Decrypt

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 113 · function

```
bool Decrypt(const TConstArrayView<uint8> & DataIn,TArray<uint8> & DataOut,FString & key,FString & iv)
```

AST · строки 113–172

```
115 Вызывает check(!DataOut.IsEmpty())
117 Объявляет — FTCHARToUTF8 UTF8Key(*key);
119 Объявляет — uint8 GeneratedKey[16] = {0};
121 Объявляет — static const uint8 salt[] = { 0x23, 0x71, 0xd3, 0xa3, 0x30, 0x71, 0x63, 0xe3};
122 Объявляет — uint rounds = 1000;
123 Объявляет — uint keySize = kCCKeySizeAES128;
126 Вызывает CCKeyDerivationPBKDF(CCPBKDFAlgorithm(kCCPBKDF2), UTF8Key.Get(), UTF8Key.Length(), salt, sizeof(salt), kCCPRFHmacAlgSHA1, rounds, GeneratedKey, sizeof(GeneratedKey))
137 Объявляет — size_t WrittenBytes = 0;
139 Объявляет — char ivPtr[kCCBlockSizeAES128 + 1];
140 Вызывает FMemory::Memzero(ivPtr)
141 Если (!iv.IsEmpty())
143   Объявляет — FTCHARToUTF8 UTF8iv(*iv);
144   Если (UTF8iv.Length() + 1 != sizeof(ivPtr))
146     Возвращает false
148   Вызывает FMemory::Memcpy(ivPtr, UTF8iv.Get(), sizeof(ivPtr))
151 Объявляет — CCCryptorStatus ccStatus = kCCSuccess;
152 Объявляет — size_t cryptBytes = 0;
154 Записывает в ccStatus значение CCCrypt(kCCDecrypt, kCCAlgorithmAES128, kCCOptionECBMode | kCCOptionPKCS7Padding, GeneratedKey, kCCKeySizeAES128, ivPtr, DataIn.GetData(), DataIn.Num(), DataOut.GetData(), DataOut.Num(), &cryptBytes)
166 Если (ccStatus == kCCSuccess)
168   Вызывает DataOut.SetNum(cryptBytes)
171 Возвращает ccStatus == kCCSuccess
```

<a id="sym-1170655"></a>

## ConfigRules::ProcessConfigRules

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 176 · prototype

```
TMap<FString,FString> ConfigRules::ProcessConfigRules(FConfigRules & Rules,TMap<FString,FString> && PredefinedVariables)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170658)

<a id="sym-1170656"></a>

## FIOSConfigRules::Init

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 179 · function

```
bool FIOSConfigRules::Init(TMap<FString,FString> && PredefinedVariables)
```

AST · строки 179–238

```
181 Вызывает InitRules()
184 Объявляет — int FoundVersion = -1;
185 Объявляет — FConfigRules SelectedRules;
186 Цикл — for (int i = 0; i < ConfigRulesParams.Num(); i++)
188   Объявляет — FString Filename = ConfigRulesParams[i].Path;
189   Объявляет — FConfigRules TestRules;
190   Объявляет — int TestVersion = TestRules.OpenAndGetVersionNumber(Filename, ConfigRulesParams[i].Key, ConfigRulesParams[i].IV);
191   Если (TestVersion > FoundVersion)
193     Записывает в SelectedRules значение MoveTemp(TestRules)
194     Записывает в FoundVersion значение TestVersion
198 Если (FoundVersion > -1)
200   Записывает в ConfigRuleVariablesMap значение ConfigRules::ProcessConfigRules(SelectedRules, MoveTemp(PredefinedVariables))
202 Иначе
204   Записывает в ConfigRuleVariablesMap значение PredefinedVariables
207 Ветка препроцессора — #if !UE_BUILD_SHIPPING
209   Объявляет — FString CrVarsValue;
210   Если (FParse::Value(FCommandLine::Get(), TEXT("crvars="), CrVarsValue, false))
212     Объявляет — TArray<FString> Pairs;
213     Вызывает CrVarsValue.ParseIntoArray(Pairs, TEXT(","))
214     Перебор — for (const FString& Pair : Pairs)
216       Объявляет — FString Key, Value;
217       Если (Pair.Split(TEXT("="), &Key, &Value))
219         Вызывает Value.TrimQuotesInline()
220         Вызывает CONF_LOG(LogConfigRules, Log, TEXT("crvars override: set %s = %s"), *Key, *Value)
221         Вызывает ConfigRuleVariablesMap.Add(Key, Value)
223       Иначе
223         Если (Pair.StartsWith(TEXT("-")))
225           Записывает в Key значение Pair.RightChop(1)
226           Вызывает CONF_LOG(LogConfigRules, Log, TEXT("crvars override: remove %s"), *Key)
227           Вызывает ConfigRuleVariablesMap.Remove(Key)
229         Иначе
231           Вызывает CONF_LOG(LogConfigRules, Log, TEXT("crvars ignoring malformed parameter: %s"), *Pair)
237 Возвращает FoundVersion > -1
```

<a id="sym-1170657"></a>

## FIOSConfigRules::InitRules

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 240 · function

```
void FIOSConfigRules::InitRules()
```

AST с фрагментами · строки 240–273

```
242 Вызывает check(ConfigRulesParams.IsEmpty())
244 Фрагмент с неоднозначным синтаксисом — for (NSObject<iOSConfigRuleProvider>* Provider in [iOSConfigRuleProviders getRuleProviders]) { for (NSArray* Params in [Provider getRuleData]) { if([Params count] == 3) { const char * PathStr = [[Params objectAtIndex:0] UTF8String]; const char * KeyStr = [[Params objectAtIndex:1] UTF8String]; const char * PathIV = [[Params objectAtIndex:2] UTF8String]; FConfigRuleParams ConfigRuleParams; ConfigRuleParams.Path = PathStr; ConfigRuleParams.Key = KeyStr; ConfigRuleParams.IV = PathIV; ConfigRuleParams.Path.ReplaceInline(TEXT("[[cache]]"), *FString([NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES) objectAtIndex:0])); ConfigRulesParams.Add(ConfigRuleParams); } } } [iOSConfigRuleProviders empty]; if(ConfigRulesParams.IsEmpty()) { FConfigRuleParams ConfigRuleParams; ConfigRuleParams.Path = TEXT("~/configrules"); ConfigRulesParams.Add(ConfigRuleParams); }
```

<a id="sym-1170658"></a>

## ConfigRules::ProcessConfigRules

Source/Runtime/ApplicationCore/Private/IOS/IOSConfigRules.cpp, строка 277 · function

```
TMap<FString,FString> ConfigRules::ProcessConfigRules(FConfigRules & Rules,TMap<FString,FString> && PredefinedVariables)
```

AST · строки 277–304

```
279 Объявляет — TArray<uint8> DecryptBytes;
280 Объявляет — bool bSuccess = true;
281 Если (!Rules.Key.IsEmpty())
283   Вызывает DecryptBytes.SetNum(Rules.FileBytes.Num())
284   Записывает в bSuccess значение Decrypt(Rules.GetData(), DecryptBytes, Rules.Key, Rules.IV)
287 Объявляет — TArray<uint8> UncompressedBytes;
288 Если (bSuccess)
290   Объявляет — const TConstArrayView<uint8>& SourceBytes = Rules.Key.IsEmpty() ? Rules.GetData() : DecryptBytes;
291   Вызывает UncompressedBytes.SetNum(Rules.UncompressedSize)
292   Записывает в bSuccess значение FCompression::UncompressMemory(NAME_Zlib, UncompressedBytes.GetData(), UncompressedBytes.Num(), SourceBytes.GetData(), SourceBytes.Num())
295 Если (bSuccess)
297   Возвращает FGenericConfigRules::ParseConfigRules(UncompressedBytes, MoveTemp(PredefinedVariables))
299 Иначе
301   Вызывает CONF_LOG(LogConfigRules, Error, TEXT("ConfigRules: file read failed for %s!"), *Rules.Path)
303 Возвращает PredefinedVariables
```

<a id="sym-1170659"></a>

## FIOSCursor::FIOSCursor

Source/Runtime/ApplicationCore/Private/IOS/IOSCursor.cpp, строка 6 · function

```
FIOSCursor::FIOSCursor()
```

AST · строки 6–8

```
6 Инициализирует — : FGenericPlatformSoftwareCursor()
7 Пустое тело функции.
```

<a id="sym-1170660"></a>

## FIOSCursor::~FIOSCursor

Source/Runtime/ApplicationCore/Private/IOS/IOSCursor.cpp, строка 10 · function

```
FIOSCursor::~FIOSCursor()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1170661"></a>

## FIOSDebugOutputDevice::FIOSDebugOutputDevice

Source/Runtime/ApplicationCore/Private/IOS/IOSDebugOutputDevice.cpp, строка 8 · function

```
FIOSDebugOutputDevice::FIOSDebugOutputDevice()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1170662"></a>

## FIOSDebugOutputDevice::Serialize

Source/Runtime/ApplicationCore/Private/IOS/IOSDebugOutputDevice.cpp, строка 12 · function

```
void FIOSDebugOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 12–15

```
14 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s%s"),*FOutputDeviceHelper::FormatLogLine(Verbosity, Category, Msg, GPrintLogTimes),LINE_TERMINATOR)
```

<a id="sym-1170663"></a>

## operator +

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 28 · function

```
EIOSEventType operator +(EIOSEventType type,int Index)
```

AST · строки 28–28

```
28 Возвращает (EIOSEventType)((int)type + Index)
```

<a id="sym-1170664"></a>

## FIOSInputInterface::Create

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 38 · function

```
TSharedRef<FIOSInputInterface> FIOSInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 38–41

```
40 Возвращает MakeShareable( new FIOSInputInterface( InMessageHandler ) )
```

<a id="sym-1170665"></a>

## FIOSInputInterface::MapKeyboardModifierKeys

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 43 · function

```
void FIOSInputInterface::MapKeyboardModifierKeys()
```

AST · строки 43–58

```
45 Объявляет — constexpr int32 GCKeysToMapNum = 9;
46 Вызывает KeyboardController->IncreaseModifierKeyMapAllocation(GCKeysToMapNum)
48 Объявляет — using namespace IOS;
49 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::CapsLock), FAppleKeyboardController::EModifierKeyFlags::CapsLocked)
50 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::LeftAlt), FAppleKeyboardController::EModifierKeyFlags::LeftAltDown)
51 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::LeftCommand), FAppleKeyboardController::EModifierKeyFlags::LeftCommandDown)
52 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::LeftControl), FAppleKeyboardController::EModifierKeyFlags::LeftControlDown)
53 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::LeftShift), FAppleKeyboardController::EModifierKeyFlags::LeftShiftDown)
54 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::RightAlt), FAppleKeyboardController::EModifierKeyFlags::RightAltDown)
55 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::RightCommand), FAppleKeyboardController::EModifierKeyFlags::RightCommandDown)
56 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::RightControl), FAppleKeyboardController::EModifierKeyFlags::RightControlDown)
57 Вызывает KeyboardController->AddModifierKeyMapping(static_cast<uint32>(EUnrealKeyCode::RightShift), FAppleKeyboardController::EModifierKeyFlags::RightShiftDown)
```

<a id="sym-1170666"></a>

## FIOSInputInterface::FIOSInputInterface

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 60 · function

```
FIOSInputInterface::FIOSInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST с фрагментами · строки 60–130

```
61 Инициализирует — : FAppleControllerInterface( InMessageHandler ) , bAllowRemoteRotation(false) , bGameSupportsMultipleActiveControllers(false) , LastHapticValue(0.0f) , KeyboardController(MakeShared<FAppleKeyboardController>(InMessageHandler, FAppleKeyboardController::EInitFlags::GCKeyboardKeyHandlerDisabled)) , MouseController(MakeShared<FAppleMouseController>(InMessageHandler))
68 Вызывает SCOPED_BOOT_TIMING("FIOSInputInterface::FIOSInputInterface")
70 Вызывает MapKeyboardModifierKeys()
72 Ветка препроцессора — #if !PLATFORM_TVOS
73   Записывает в MotionManager значение nil
74   Записывает в ReferenceAttitude значение nil
76 Записывает в bPauseMotion значение false
77 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bDisableMotionData"), bPauseMotion, GEngineIni)
79 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bGameSupportsMultipleActiveControllers"), bGameSupportsMultipleActiveControllers, GEngineIni)
80 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bAllowRemoteRotation"), bAllowRemoteRotation, GEngineIni)
81 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bAllowControllers"), bAllowControllers, GEngineIni)
82 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bControllersBlockDeviceFeedback"), bControllersBlockDeviceFeedback, GEngineIni)
85 Объявляет — NSNotificationCenter* notificationCenter = [NSNotificationCenter defaultCenter]; NSOperationQueue* currentQueue = [NSOperationQueue currentQueue];
88 Если (!bGameSupportsMultipleActiveControllers)
90   Фрагмент с неоднозначным синтаксисом — [notificationCenter addObserverForName:GCControllerDidBecomeCurrentNotification object:nil queue:currentQueue usingBlock:^(NSNotification* Notification) { SignalEvent(EAppleControllerEventType::BecomeCurrent, Notification.object); }]
93   Операция — ;
96 Вызывает FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(TEXT("iosinput")).AddLambda([this](const FEmbeddedCallParamsHelper& Message) { FString Error; #if !PLATFORM_TVOS // execute any console commands if (Message.Command == TEXT("stopmotion")) { [MotionManager release]; MotionManager = nil; bPauseMotion = true; } else if (Message.Command == TEXT("startmotion")) { bPauseMotion = false; } else #endif { Error = TEXT("Unknown iosinput command ") + Message.Command; } Message.OnCompleteDelegate({}, Error); })
122 Ветка препроцессора — #if !PLATFORM_TVOS
123   Обновляет HapticFeedbackSupportLevel операцией = [[[UIDevice currentDevice] valueForKey:@"_feedbackSupportLevel"] intValue]; #else с HapticFeedbackSupportLevel = 0
128 Записывает в InputClassName_DefaultMobileTouch значение TEXT("DefaultMobileTouch")
129 Записывает в HardwareDeviceIdentifier_DefaultMobileTouch значение TEXT("MobileTouch")
```

<a id="sym-1170667"></a>

## FIOSInputInterface::FIOSInputInterface::__anon45ebf8050102

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 97 · function

```
FIOSInputInterface::FIOSInputInterface::__anon45ebf8050102(const FEmbeddedCallParamsHelper& Message)
```

Лямбда AST с фрагментами · строки 97–119

```
96 Захват лямбды — [this]
98 Объявляет — FString Error;
99 Ветка препроцессора — #if !PLATFORM_TVOS
101   Если (Message.Command == TEXT("stopmotion"))
103     Фрагмент с неоднозначным синтаксисом — [MotionManager release]
103     Операция — ;
104     Записывает в MotionManager значение nil
106     Записывает в bPauseMotion значение true
108   Иначе
108     Если (Message.Command == TEXT("startmotion"))
110       Записывает в bPauseMotion значение false
112   Фрагмент с неоднозначным синтаксисом — else
115 Записывает в Error значение TEXT("Unknown iosinput command ") + Message.Command
118 Вызывает Message.OnCompleteDelegate({}, Error)
```

<a id="sym-1170668"></a>

## ModifyVectorByOrientation

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 134 · function

```
void ModifyVectorByOrientation(FVector & Vec,bool bIsRotation)
```

AST · строки 134–192

```
136 Выбор ветви — switch (FIOSApplication::CachedOrientation)
138   Ветка UIInterfaceOrientationPortrait
140     Выходит из ближайшего цикла или switch — break;
142   Ветка UIInterfaceOrientationPortraitUpsideDown
143     Если (bIsRotation)
146       Записывает в Vec.X значение -Vec.X
147       Записывает в Vec.Z значение -Vec.Z
149     Иначе
152       Записывает в Vec.X значение -Vec.X
153       Записывает в Vec.Y значение -Vec.Y
155     Выходит из ближайшего цикла или switch — break;
157   Ветка UIInterfaceOrientationLandscapeRight
158     Если (bIsRotation)
161       Объявляет — double Temp = Vec.X;
162       Записывает в Vec.X значение -Vec.Z
163       Записывает в Vec.Z значение Temp
164       Обновляет Vec.Y операцией *= с -1.0f
166     Иначе
169       Объявляет — double Temp = Vec.X;
170       Записывает в Vec.X значение -Vec.Y
171       Записывает в Vec.Y значение Temp
173     Выходит из ближайшего цикла или switch — break;
175   Ветка UIInterfaceOrientationLandscapeLeft
176     Если (bIsRotation)
179       Объявляет — double Temp = Vec.X;
180       Записывает в Vec.X значение -Vec.Z
181       Записывает в Vec.Z значение -Temp
183     Иначе
186       Объявляет — double Temp = Vec.X;
187       Записывает в Vec.X значение Vec.Y
188       Записывает в Vec.Y значение -Temp
190     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170669"></a>

## FIOSInputInterface::ProcessTouchesAndKeys

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 195 · function

```
void FIOSInputInterface::ProcessTouchesAndKeys(uint32 ControllerId,const TArray<TouchInput> & InTouchInputStack)
```

AST с фрагментами · строки 195–230

```
197 Цикл — for(int i = 0; i < InTouchInputStack.Num(); ++i)
199   Объявляет — const TouchInput& Touch = InTouchInputStack[i];
204   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(nullptr, InputClassName_DefaultMobileTouch, 0, HardwareDeviceIdentifier_DefaultMobileTouch);
206   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // send input to handler if (Touch.Type == TouchBegan)
211   Вызывает MessageHandler->OnTouchStarted( NULL, Touch.Position, Touch.Force, Touch.Handle, ControllerId)
213   Объявляет — else if (Touch.Type == TouchEnded)
215   Вызывает MessageHandler->OnTouchEnded(Touch.Position, Touch.Handle, ControllerId)
217   Объявляет — else if (Touch.Type == TouchMoved)
219   Вызывает MessageHandler->OnTouchMoved(Touch.Position, Touch.Force, Touch.Handle, ControllerId)
221   Объявляет — else if (Touch.Type == ForceChanged)
223   Вызывает MessageHandler->OnTouchForceChanged(Touch.Position, Touch.Force, Touch.Handle, ControllerId)
225   Объявляет — else if (Touch.Type == FirstMove)
227   Вызывает MessageHandler->OnTouchFirstMove(Touch.Position, Touch.Force, Touch.Handle, ControllerId)
```

<a id="sym-1170670"></a>

## FIOSInputInterface::ProcessGestures

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 232 · function

```
void FIOSInputInterface::ProcessGestures(uint32 ControllerId,const TArray<GestureInput> & InGestureInputStack)
```

AST с фрагментами · строки 232–306

```
235 Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
236 Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
237 Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
241 Перебор — for (const GestureInput& Release : PendingDiscreteGestureReleases)
243   Вызывает MessageHandler->OnNativeGestureEnd(Release.Type, Release.Delta, 0.0f, false, UserId, DeviceId)
245 Вызывает PendingDiscreteGestureReleases.Reset()
247 Перебор — for (const GestureInput& Gesture : InGestureInputStack)
250   Объявляет — FVector2D ConvertedDelta = Gesture.Delta;
252   Выбор ветви — switch (Gesture.Type)
254     Ветка EGestureEvent::Magnify
255       Если (Gesture.bIsStart)
257         Записывает в CumulativePinchScale значение static_cast<float>(Gesture.Delta.X)
259       Иначе
261         Обновляет CumulativePinchScale операцией *= с static_cast<float>(Gesture.Delta.X)
263       Записывает в ConvertedDelta значение FVector2D(CumulativePinchScale, 0.0)
264       Если (Gesture.bIsEnd)
266         Записывает в CumulativePinchScale значение 1.0f
268       Выходит из ближайшего цикла или switch — break;
270     Ветка default
271       Выходит из ближайшего цикла или switch — break;
274   Если (Gesture.bIsStart)
276     Если (Gesture.bIsEnd)
278       Вызывает NSLog(@"Warning: Gesture event (type %d) has both bIsStart and bIsEnd set; treating as Begin.", (int)Gesture.Type)
280     Вызывает MessageHandler->OnNativeGestureBegin(Gesture.Type, ConvertedDelta, 0.0f, false, UserId, DeviceId)
282   Иначе
282     Если (Gesture.bIsEnd)
284       Вызывает MessageHandler->OnNativeGestureEnd(Gesture.Type, ConvertedDelta, 0.0f, false, UserId, DeviceId)
286     Иначе
289       Вызывает MessageHandler->OnNativeGestureUpdate(Gesture.Type, ConvertedDelta, 0.0f, false, UserId, DeviceId)
295   Объявляет — const bool bIsDiscreteGesture = (Gesture.Type == EGestureEvent::Tap || Gesture.Type == EGestureEvent::Flick);
296   Если (bIsDiscreteGesture && Gesture.bIsStart)
298     Объявляет — GestureInput DeferredRelease;
299     Записывает в DeferredRelease.Type значение Gesture.Type
300     Записывает в DeferredRelease.Delta значение FVector2D::ZeroVector
301     Записывает в DeferredRelease.bIsStart значение false
302     Записывает в DeferredRelease.bIsEnd значение true
303     Вызывает PendingDiscreteGestureReleases.Add(DeferredRelease)
```

<a id="sym-1170671"></a>

## FIOSInputInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 308 · function

```
void FIOSInputInterface::SendControllerEvents()
```

AST · строки 308–425

```
310 Вызывает KeyboardController->SendControllerEvents()
311 Вызывает MouseController->SendControllerEvents()
313 Объявляет — TArray<TouchInput> LocalTouchInputStack;
315 Объявляет — FScopeLock Lock(&CriticalSection);
316 Вызывает Exchange(LocalTouchInputStack, TouchInputStack)
319 Ветка препроцессора — #if !PLATFORM_TVOS
321   Вызывает ProcessTouchesAndKeys(0, LocalTouchInputStack)
326 Объявляет — TArray<GestureInput> LocalGestureInputStack;
328 Объявляет — FScopeLock Lock(&CriticalSection);
329 Вызывает Exchange(LocalGestureInputStack, GestureInputStack)
332 Вызывает ProcessGestures(0, LocalGestureInputStack)
334 Ветка препроцессора — #if !PLATFORM_TVOS // @todo tvos: This needs to come from the Microcontroller rotation
335   Если (!bPauseMotion)
338     Объявляет — FVector Attitude;
339     Объявляет — FVector RotationRate;
340     Объявляет — FVector Gravity;
341     Объявляет — FVector Acceleration;
343     Вызывает GetMovementData(Attitude, RotationRate, Gravity, Acceleration)
345     Объявляет — const int32 UnifyMotionSpace = CVarUnifyMotionSpace.GetValueOnGameThread();
346     Если (UnifyMotionSpace == 0)
349       Записывает в Attitude.Y значение -Attitude.Y
350       Записывает в RotationRate.Y значение -RotationRate.Y
353       Вызывает ModifyVectorByOrientation(Attitude, true)
354       Вызывает ModifyVectorByOrientation(RotationRate, true)
355       Вызывает ModifyVectorByOrientation(Gravity, false)
356       Вызывает ModifyVectorByOrientation(Acceleration, false)
358     Иначе
361       Объявляет — auto ReorientPortrait = [](FVector InValue) { return FVector(-InValue.Z, InValue.X, InValue.Y); };
365       Объявляет — auto ReorientPortraitUpsideDown = [](FVector InValue) { return FVector(-InValue.Z, -InValue.X, -InValue.Y); };
369       Объявляет — auto ReorientLandscapeRight = [](FVector InValue) { return FVector(-InValue.Z, InValue.Y, -InValue.X); };
373       Объявляет — auto ReorientLandscapeLeft = [](FVector InValue) { return FVector(-InValue.Z, -InValue.Y, InValue.X); };
378       Выбор ветви — switch (FIOSApplication::CachedOrientation)
380         Ветка UIInterfaceOrientationPortrait
381           Записывает в Attitude значение ReorientPortrait(Attitude)
382           Записывает в RotationRate значение ReorientPortrait(RotationRate)
383           Записывает в Gravity значение ReorientPortrait(Gravity)
384           Записывает в Acceleration значение ReorientPortrait(Acceleration)
385           Выходит из ближайшего цикла или switch — break;
387         Ветка UIInterfaceOrientationPortraitUpsideDown
388           Записывает в Attitude значение ReorientPortraitUpsideDown(Attitude)
389           Записывает в RotationRate значение ReorientPortraitUpsideDown(RotationRate)
390           Записывает в Gravity значение ReorientPortraitUpsideDown(Gravity)
391           Записывает в Acceleration значение ReorientPortraitUpsideDown(Acceleration)
392           Выходит из ближайшего цикла или switch — break;
394         Ветка UIInterfaceOrientationLandscapeRight
395           Записывает в Attitude значение ReorientLandscapeRight(Attitude)
396           Записывает в RotationRate значение ReorientLandscapeRight(RotationRate)
397           Записывает в Gravity значение ReorientLandscapeRight(Gravity)
398           Записывает в Acceleration значение ReorientLandscapeRight(Acceleration)
399           Выходит из ближайшего цикла или switch — break;
401         Ветка UIInterfaceOrientationLandscapeLeft
402           Записывает в Attitude значение ReorientLandscapeLeft(Attitude)
403           Записывает в RotationRate значение ReorientLandscapeLeft(RotationRate)
404           Записывает в Gravity значение ReorientLandscapeLeft(Gravity)
405           Записывает в Acceleration значение ReorientLandscapeLeft(Acceleration)
406           Выходит из ближайшего цикла или switch — break;
409       Если (UnifyMotionSpace == 2)
412         Записывает в Attitude значение FVector(Attitude.Y, Attitude.X, Attitude.Z)
413         Записывает в RotationRate значение FVector(RotationRate.Y, RotationRate.X, RotationRate.Z)
414         Записывает в Gravity значение FVector(Gravity.Y, Gravity.X, Gravity.Z)
415         Записывает в Acceleration значение FVector(Acceleration.Y, Acceleration.X, Acceleration.Z)
419     Вызывает MessageHandler->OnMotionDetected(Attitude, RotationRate, Gravity, Acceleration, 0)
424 Вызывает FAppleControllerInterface::SendControllerEvents()
```

<a id="sym-1170672"></a>

## FIOSInputInterface::SendControllerEvents::__anon45ebf8050202

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 362 · function

```
FIOSInputInterface::SendControllerEvents::__anon45ebf8050202(FVector InValue)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — []
363 Возвращает FVector(-InValue.Z, InValue.X, InValue.Y)
```

<a id="sym-1170673"></a>

## FIOSInputInterface::SendControllerEvents::__anon45ebf8050302

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 366 · function

```
FIOSInputInterface::SendControllerEvents::__anon45ebf8050302(FVector InValue)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — []
367 Возвращает FVector(-InValue.Z, -InValue.X, -InValue.Y)
```

<a id="sym-1170674"></a>

## FIOSInputInterface::SendControllerEvents::__anon45ebf8050402

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 370 · function

```
FIOSInputInterface::SendControllerEvents::__anon45ebf8050402(FVector InValue)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — []
371 Возвращает FVector(-InValue.Z, InValue.Y, -InValue.X)
```

<a id="sym-1170675"></a>

## FIOSInputInterface::SendControllerEvents::__anon45ebf8050502

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 374 · function

```
FIOSInputInterface::SendControllerEvents::__anon45ebf8050502(FVector InValue)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — []
375 Возвращает FVector(-InValue.Z, -InValue.Y, InValue.X)
```

<a id="sym-1170676"></a>

## FIOSInputInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 427 · function

```
void FIOSInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 427–432

```
429 Вызывает FAppleControllerInterface::SetMessageHandler(InMessageHandler)
430 Вызывает KeyboardController->SetMessageHandler(InMessageHandler)
431 Вызывает MouseController->SetMessageHandler(InMessageHandler)
```

<a id="sym-1170677"></a>

## FIOSInputInterface::QueueTouchInput

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 434 · function

```
void FIOSInputInterface::QueueTouchInput(const TArray<TouchInput> & InTouchEvents)
```

AST · строки 434–439

```
436 Объявляет — FScopeLock Lock(&CriticalSection);
438 Вызывает TouchInputStack.Append(InTouchEvents)
```

<a id="sym-1170678"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 441 · function

```
void FIOSInputInterface::QueueGestureInput(const TArray<GestureInput> & InGestureInputs)
```

AST · строки 441–450

```
443 Если (!FGenericPlatformApplicationMisc::AreNativeGesturesEnabled())
445   Завершает вызов без значения
448 Объявляет — FScopeLock Lock(&CriticalSection);
449 Вызывает GestureInputStack.Append(InGestureInputs)
```

<a id="sym-1170679"></a>

## FIOSInputInterface::EnableMotionData

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 452 · function

```
void FIOSInputInterface::EnableMotionData(bool bEnable)
```

AST с фрагментами · строки 452–467

```
454 Записывает в bPauseMotion значение !bEnable
456 Ветка препроцессора — #if !PLATFORM_TVOS
457   Если (bPauseMotion && MotionManager != nil)
459     Фрагмент с неоднозначным синтаксисом — [ReferenceAttitude release]
459     Операция — ;
460     Записывает в ReferenceAttitude значение nil
462     Фрагмент с неоднозначным синтаксисом — [MotionManager release]
462     Операция — ;
463     Записывает в MotionManager значение nil
```

<a id="sym-1170680"></a>

## FIOSInputInterface::IsMotionDataEnabled

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 469 · function

```
bool FIOSInputInterface::IsMotionDataEnabled() const
```

Возвращает результат применения оператора ! к bPauseMotion.

AST · строки 469–472

```
471 Возвращает !bPauseMotion
```

<a id="sym-1170681"></a>

## FIOSInputInterface::GetKeyboardController

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 474 · function

```
TWeakPtr<FAppleKeyboardController> FIOSInputInterface::GetKeyboardController()
```

AST · строки 474–477

```
476 Возвращает KeyboardController
```

<a id="sym-1170682"></a>

## FIOSInputInterface::GetMouseController

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 479 · function

```
TWeakPtr<FAppleMouseController> FIOSInputInterface::GetMouseController()
```

AST · строки 479–482

```
481 Возвращает MouseController
```

<a id="sym-1170683"></a>

## FIOSInputInterface::SetKeyboardControllerInhibited

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 484 · function

```
void FIOSInputInterface::SetKeyboardControllerInhibited(bool bInhibited)
```

Возвращает результат KeyboardController->SetInhibited с аргументами bInhibited. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает KeyboardController->SetInhibited(bInhibited)
```

<a id="sym-1170684"></a>

## FIOSInputInterface::IsKeyboardControllerInhibited

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 489 · function

```
bool FIOSInputInterface::IsKeyboardControllerInhibited() const
```

Возвращает результат KeyboardController->IsInhibited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает KeyboardController->IsInhibited()
```

<a id="sym-1170685"></a>

## FIOSInputInterface::IsAnyPhysicalKeyboardConnected

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 494 · function

```
bool FIOSInputInterface::IsAnyPhysicalKeyboardConnected() const
```

Возвращает результат KeyboardController->IsAnyKeyboardConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает KeyboardController->IsAnyKeyboardConnected()
```

<a id="sym-1170686"></a>

## FIOSInputInterface::GetMovementData

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 499 · function

```
void FIOSInputInterface::GetMovementData(FVector & Attitude,FVector & RotationRate,FVector & Gravity,FVector & Acceleration)
```

AST с фрагментами · строки 499–591

```
501 Ветка препроцессора — #if !PLATFORM_TVOS
503   Если (MotionManager == nil)
506     Операция — MotionManager
506     Фрагмент с неоднозначным синтаксисом — = [[CMMotionManager alloc] init]
509     Если (MotionManager.deviceMotionAvailable)
511       Записывает в MotionManager.deviceMotionUpdateInterval значение 0.02
514       Фрагмент с неоднозначным синтаксисом — [MotionManager startDeviceMotionUpdates]
514       Операция — ;
516     Иначе
518       Фрагмент с неоднозначным синтаксисом — [MotionManager startAccelerometerUpdates]
518       Операция — ;
519       Записывает в CenterPitch значение CenterPitch = 0
520       Записывает в bIsCalibrationRequested значение false
525   Если (MotionManager.deviceMotionActive)
528     Объявляет — CMAttitude* CurrentAttitude = MotionManager.deviceMotion.attitude;
529     Объявляет — CMRotationRate CurrentRotationRate = MotionManager.deviceMotion.rotationRate;
530     Объявляет — CMAcceleration CurrentGravity = MotionManager.deviceMotion.gravity;
531     Объявляет — CMAcceleration CurrentUserAcceleration = MotionManager.deviceMotion.userAcceleration;
534     Если (ReferenceAttitude)
536       Фрагмент с неоднозначным синтаксисом — [CurrentAttitude multiplyByInverseOfAttitude : ReferenceAttitude]
536       Операция — ;
540     Записывает в Attitude значение FVector(float(CurrentAttitude.pitch), float(CurrentAttitude.yaw), float(CurrentAttitude.roll))
541     Записывает в RotationRate значение FVector(float(CurrentRotationRate.x), float(CurrentRotationRate.y), float(CurrentRotationRate.z))
542     Записывает в Gravity значение FVector(float(CurrentGravity.x), float(CurrentGravity.y), float(CurrentGravity.z))
543     Записывает в Acceleration значение FVector(float(CurrentUserAcceleration.x), float(CurrentUserAcceleration.y), float(CurrentUserAcceleration.z))
545   Иначе
548     Объявляет — CMAcceleration RawAcceleration = [MotionManager accelerometerData].acceleration;
549     Объявляет — FVector NewAcceleration(RawAcceleration.x, RawAcceleration.y, RawAcceleration.z);
552     Объявляет — static bool bFirstAccel = true;
555     Объявляет — const float VectorFilter = bFirstAccel ? 0.0f : 0.85f;
556     Записывает в bFirstAccel значение false
559     Записывает в FilteredAccelerometer значение FilteredAccelerometer * VectorFilter + (1.0f - VectorFilter) * NewAcceleration
562     Объявляет — FVector FinalAcceleration = -FilteredAccelerometer.GetSafeNormal();
565     Объявляет — float CurrentPitch = (float)FMath::Atan2(FinalAcceleration.Y, FinalAcceleration.Z);
566     Объявляет — float CurrentRoll = -(float)FMath::Atan2(FinalAcceleration.X, FinalAcceleration.Z);
569     Если (bIsCalibrationRequested)
571       Записывает в CenterPitch значение CurrentPitch
572       Записывает в CenterRoll значение CurrentRoll
573       Записывает в bIsCalibrationRequested значение false
576     Обновляет CurrentPitch операцией -= с CenterPitch
577     Обновляет CurrentRoll операцией -= с CenterRoll
579     Записывает в Attitude значение FVector(CurrentPitch, 0, CurrentRoll)
580     Записывает в RotationRate значение FVector(LastPitch - CurrentPitch, 0, LastRoll - CurrentRoll)
581     Записывает в Gravity значение FVector(0, 0, 0)
584     Записывает в Acceleration значение NewAcceleration
587     Записывает в LastPitch значение CurrentPitch
588     Записывает в LastRoll значение CurrentRoll
```

<a id="sym-1170687"></a>

## FIOSInputInterface::CalibrateMotion

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 593 · function

```
void FIOSInputInterface::CalibrateMotion(uint32 PlayerIndex)
```

AST с фрагментами · строки 593–612

```
595 Ветка препроцессора — #if !PLATFORM_TVOS
598   Если (MotionManager && MotionManager.deviceMotionActive)
600     Операция — ReferenceAttitude = [MotionManager.deviceMotion.attitude
602   Иначе
604     Записывает в bIsCalibrationRequested значение true
608 Если (PlayerIndex >= 0 && PlayerIndex < UE_ARRAY_COUNT(Controllers))
610   Записывает в Controllers[PlayerIndex].bNeedsReferenceAttitude значение true
```

<a id="sym-1170688"></a>

## FIOSInputInterface::Exec_Runtime

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 614 · function

```
bool FIOSInputInterface::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 614–627

```
617 Объявляет — bool bHandledCommand = false;
619 Если (FParse::Command(&Cmd, TEXT("CALIBRATEMOTION")))
621   Объявляет — uint32 PlayerIndex = FCString::Atoi(Cmd);
622   Вызывает CalibrateMotion(PlayerIndex)
623   Записывает в bHandledCommand значение true
626 Возвращает bHandledCommand
```

<a id="sym-1170689"></a>

## FIOSInputInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 629 · function

```
void FIOSInputInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 629–700

```
633 Если (ControllerHasHaptics(ControllerId))
635   Вызывает FAppleControllerInterface::SetForceFeedbackChannelValue(ControllerId, ChannelType, Value)
636   Завершает вызов без значения
639 Если (IsGamepadAttached() && bControllersBlockDeviceFeedback)
641   Записывает в Value значение 0.0f
644 Если (HapticFeedbackSupportLevel >= 2)
647   Если (LastHapticValue == 0.0f && Value > 0.0f)
649     Объявляет — const float HeavyKickVal = CVarHapticsKickHeavy.GetValueOnGameThread();
650     Объявляет — const float MediumKickVal = CVarHapticsKickMedium.GetValueOnGameThread();
651     Объявляет — const float LightKickVal = CVarHapticsKickLight.GetValueOnGameThread();
653     Если (Value > LightKickVal)
655       Если (Value > HeavyKickVal)
657         Вызывает FPlatformMisc::PrepareMobileHaptics(EMobileHapticsType::ImpactHeavy)
659       Иначе
659         Если (Value > MediumKickVal)
661           Вызывает FPlatformMisc::PrepareMobileHaptics(EMobileHapticsType::ImpactMedium)
663         Иначе
665           Вызывает FPlatformMisc::PrepareMobileHaptics(EMobileHapticsType::ImpactLight)
668       Вызывает FPlatformMisc::TriggerMobileHaptics()
671       Записывает в LastHapticValue значение Value
674   Иначе
676     Объявляет — const float RestVal = CVarHapticsRest.GetValueOnGameThread();
678     Если (Value >= RestVal)
681       Записывает в LastHapticValue значение Value
683     Иначе
686       Вызывает FPlatformMisc::ReleaseMobileHaptics()
689       Записывает в LastHapticValue значение 0.0f
693 Иначе
695   Если (Value >= 0.3f)
697     Вызывает AudioServicesPlaySystemSound(kSystemSoundID_Vibrate)
```

<a id="sym-1170690"></a>

## FIOSInputInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 702 · function

```
void FIOSInputInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 702–719

```
706 Если (ControllerHasHaptics(ControllerId))
708   Вызывает FAppleControllerInterface::SetForceFeedbackChannelValues(ControllerId, Values)
709   Завершает вызов без значения
713 Объявляет — float MaxLeft = Values.LeftLarge > Values.LeftSmall ? Values.LeftLarge : Values.LeftSmall;
714 Объявляет — float MaxRight = Values.RightLarge > Values.RightSmall ? Values.RightLarge : Values.RightSmall;
715 Объявляет — float Value = MaxLeft > MaxRight ? MaxLeft : MaxRight;
718 Вызывает SetForceFeedbackChannelValue(ControllerId, FForceFeedbackChannelType::LEFT_LARGE, Value)
```

<a id="sym-1170691"></a>

## FIOSInputInterface::GetGamepadGlyphRawData

Source/Runtime/ApplicationCore/Private/IOS/IOSInputInterface.cpp, строка 721 · function

```
NSData * FIOSInputInterface::GetGamepadGlyphRawData(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

AST с фрагментами · строки 721–738

```
723 Объявляет — GCController* Cont = Controllers[ControllerIndex].Controller;
724 Объявляет — GCExtendedGamepad* ExtendedGamepad = Cont.extendedGamepad;
725 Если (ExtendedGamepad == nil)
727   Вызывает NSLog(@"Siri Remote is not compatible with glyphs.")
728   Возвращает nullptr
731 Объявляет — GCControllerButtonInput *ButtonToReturnGlyphOf = GetGCControllerButton(ButtonKey, ControllerIndex);
733 Объявляет — UIImage* Image = nullptr;
734 Объявляет — NSString *ButtonStringName = ButtonToReturnGlyphOf.sfSymbolsName;
735 Операция — Image
737 Возвращает UIImagePNGRepresentation(Image)
```

<a id="sym-1170692"></a>

## IOS::TranslateUSBHIDToUnrealKeycode

Source/Runtime/ApplicationCore/Private/IOS/IOSInputUtils.cpp, строка 9 · function

```
EUnrealKeyCode IOS::TranslateUSBHIDToUnrealKeycode(UIKeyboardHIDUsage HIDKeycode)
```

AST · строки 9–140

```
11 Выбор ветви — switch (HIDKeycode)
13   Ветка UIKeyboardHIDUsageKeyboardReturnOrEnter
14     Возвращает EUnrealKeyCode::Enter
15   Ветка UIKeyboardHIDUsageKeyboardEscape
16     Возвращает EUnrealKeyCode::Escape
17   Ветка UIKeyboardHIDUsageKeyboardDeleteOrBackspace
18     Возвращает EUnrealKeyCode::Backspace
19   Ветка UIKeyboardHIDUsageKeyboardDeleteForward
20     Возвращает EUnrealKeyCode::Delete
21   Ветка UIKeyboardHIDUsageKeyboardTab
22     Возвращает EUnrealKeyCode::Tab
23   Ветка UIKeyboardHIDUsageKeyboardCapsLock
24     Возвращает EUnrealKeyCode::CapsLock
25   Ветка UIKeyboardHIDUsageKeyboardSpacebar
26     Возвращает EUnrealKeyCode::SpaceBar
27   Ветка UIKeyboardHIDUsageKeyboardF1
28     Возвращает EUnrealKeyCode::F1
29   Ветка UIKeyboardHIDUsageKeyboardF2
30     Возвращает EUnrealKeyCode::F2
31   Ветка UIKeyboardHIDUsageKeyboardF3
32     Возвращает EUnrealKeyCode::F3
33   Ветка UIKeyboardHIDUsageKeyboardF4
34     Возвращает EUnrealKeyCode::F4
35   Ветка UIKeyboardHIDUsageKeyboardF5
36     Возвращает EUnrealKeyCode::F5
37   Ветка UIKeyboardHIDUsageKeyboardF6
38     Возвращает EUnrealKeyCode::F6
39   Ветка UIKeyboardHIDUsageKeyboardF7
40     Возвращает EUnrealKeyCode::F7
41   Ветка UIKeyboardHIDUsageKeyboardF8
42     Возвращает EUnrealKeyCode::F8
43   Ветка UIKeyboardHIDUsageKeyboardF9
44     Возвращает EUnrealKeyCode::F9
45   Ветка UIKeyboardHIDUsageKeyboardF10
46     Возвращает EUnrealKeyCode::F10
47   Ветка UIKeyboardHIDUsageKeyboardF11
48     Возвращает EUnrealKeyCode::F11
49   Ветка UIKeyboardHIDUsageKeyboardF12
50     Возвращает EUnrealKeyCode::F12
51   Ветка UIKeyboardHIDUsageKeyboardRightArrow
52     Возвращает EUnrealKeyCode::Right
53   Ветка UIKeyboardHIDUsageKeyboardLeftArrow
54     Возвращает EUnrealKeyCode::Left
55   Ветка UIKeyboardHIDUsageKeyboardDownArrow
56     Возвращает EUnrealKeyCode::Down
57   Ветка UIKeyboardHIDUsageKeyboardUpArrow
58     Возвращает EUnrealKeyCode::Up
59   Ветка UIKeyboardHIDUsageKeypadEnter
60     Возвращает EUnrealKeyCode::Enter
61   Ветка UIKeyboardHIDUsageKeyboardF13
62     Возвращает EUnrealKeyCode::F13
63   Ветка UIKeyboardHIDUsageKeyboardF14
64     Возвращает EUnrealKeyCode::F14
65   Ветка UIKeyboardHIDUsageKeyboardF15
66     Возвращает EUnrealKeyCode::F15
67   Ветка UIKeyboardHIDUsageKeyboardF16
68     Возвращает EUnrealKeyCode::F16
69   Ветка UIKeyboardHIDUsageKeyboardF17
70     Возвращает EUnrealKeyCode::F17
71   Ветка UIKeyboardHIDUsageKeyboardF18
72     Возвращает EUnrealKeyCode::F18
73   Ветка UIKeyboardHIDUsageKeyboardF19
74     Возвращает EUnrealKeyCode::F19
75   Ветка UIKeyboardHIDUsageKeyboardF20
76     Возвращает EUnrealKeyCode::F20
77   Ветка UIKeyboardHIDUsageKeyboardLeftControl
78     Возвращает EUnrealKeyCode::LeftControl
79   Ветка UIKeyboardHIDUsageKeyboardLeftShift
80     Возвращает EUnrealKeyCode::LeftShift
81   Ветка UIKeyboardHIDUsageKeyboardLeftAlt
82     Возвращает EUnrealKeyCode::LeftAlt
83   Ветка UIKeyboardHIDUsageKeyboardLeftGUI
84     Возвращает EUnrealKeyCode::LeftCommand
85   Ветка UIKeyboardHIDUsageKeyboardRightControl
86     Возвращает EUnrealKeyCode::RightControl
87   Ветка UIKeyboardHIDUsageKeyboardRightShift
88     Возвращает EUnrealKeyCode::RightShift
89   Ветка UIKeyboardHIDUsageKeyboardRightAlt
90     Возвращает EUnrealKeyCode::RightAlt
91   Ветка UIKeyboardHIDUsageKeyboardRightGUI
92     Возвращает EUnrealKeyCode::RightCommand
93   Ветка UIKeyboardHIDUsageKeyboardPageUp
94     Возвращает EUnrealKeyCode::PageUp
95   Ветка UIKeyboardHIDUsageKeyboardPageDown
96     Возвращает EUnrealKeyCode::PageDown
97   Ветка UIKeyboardHIDUsageKeyboardHome
98     Возвращает EUnrealKeyCode::Home
99   Ветка UIKeyboardHIDUsageKeyboardEnd
100     Возвращает EUnrealKeyCode::End
101   Ветка UIKeyboardHIDUsageKeyboardPause
102     Возвращает EUnrealKeyCode::Pause
103   Ветка UIKeyboardHIDUsageKeyboardInsert
104     Возвращает EUnrealKeyCode::Insert
105   Ветка UIKeyboardHIDUsageKeyboardLockingNumLock
106     Возвращает EUnrealKeyCode::NumLock
107   Ветка UIKeyboardHIDUsageKeypad0
108     Возвращает EUnrealKeyCode::NumPad0
109   Ветка UIKeyboardHIDUsageKeypad1
110     Возвращает EUnrealKeyCode::NumPad1
111   Ветка UIKeyboardHIDUsageKeypad2
112     Возвращает EUnrealKeyCode::NumPad2
113   Ветка UIKeyboardHIDUsageKeypad3
114     Возвращает EUnrealKeyCode::NumPad3
115   Ветка UIKeyboardHIDUsageKeypad4
116     Возвращает EUnrealKeyCode::NumPad4
117   Ветка UIKeyboardHIDUsageKeypad5
118     Возвращает EUnrealKeyCode::NumPad5
119   Ветка UIKeyboardHIDUsageKeypad6
120     Возвращает EUnrealKeyCode::NumPad6
121   Ветка UIKeyboardHIDUsageKeypad7
122     Возвращает EUnrealKeyCode::NumPad7
123   Ветка UIKeyboardHIDUsageKeypad8
124     Возвращает EUnrealKeyCode::NumPad8
125   Ветка UIKeyboardHIDUsageKeypad9
126     Возвращает EUnrealKeyCode::NumPad9
127   Ветка UIKeyboardHIDUsageKeypadPlus
128     Возвращает EUnrealKeyCode::Add
129   Ветка UIKeyboardHIDUsageKeypadHyphen
130     Возвращает EUnrealKeyCode::Subtract
131   Ветка UIKeyboardHIDUsageKeypadSlash
132     Возвращает EUnrealKeyCode::Divide
133   Ветка UIKeyboardHIDUsageKeypadAsterisk
134     Возвращает EUnrealKeyCode::Multiply
135   Ветка UIKeyboardHIDUsageKeypadPeriod
136     Возвращает EUnrealKeyCode::Decimal
137   Ветка default
138     Возвращает EUnrealKeyCode::Unknown
```

<a id="sym-1170693"></a>

## MessageBoxExtImpl

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 26 · function

```
EAppReturnType::Type MessageBoxExtImpl(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST с фрагментами · строки 26–156

```
28 Ветка препроцессора — #if PLATFORM_TVOS || PLATFORM_VISIONOS
29   Возвращает FGenericPlatformMisc::MessageBoxExt(MsgType, Text, Caption)
30   Ветка препроцессора — #else
31     Объявляет — NSString* CocoaText = (NSString*)FPlatformString::TCHARToCFString(Text);
32     Объявляет — NSString* CocoaCaption = (NSString*)FPlatformString::TCHARToCFString(Caption);
34     Объявляет — NSMutableArray* StringArray = [NSMutableArray arrayWithCapacity:7]; [StringArray addObject:CocoaCaption]; [StringArray addObject:CocoaText]; // Figured that the order of all of these should be the same as their enum name. switch (MsgType) { case EAppMsgType::YesNo: [StringArray addObject:@"Yes"]; [StringArray addObject:@"No"]; break; case EAppMsgType::OkCancel: [StringArray addObject:@"Ok"]; [StringArray addObject:@"Cancel"]; break; case EAppMsgType::YesNoCancel: [StringArray addObject:@"Yes"]; [StringArray addObject:@"No"]; [StringArray addObject:@"Cancel"]; break; case EAppMsgType::CancelRetryContinue: [StringArray addObject:@"Cancel"]; [StringArray addObject:@"Retry"]; [StringArray addObject:@"Continue"]; break; case EAppMsgType::YesNoYesAllNoAll: [StringArray addObject:@"Yes"]; [StringArray addObject:@"No"]; [StringArray addObject:@"Yes To All"]; [StringArray addObject:@"No To All"]; break; case EAppMsgType::YesNoYesAllNoAllCancel: [StringArray addObject:@"Yes"]; [StringArray addObject:@"No"]; [StringArray addObject:@"Yes To All"]; [StringArray addObject:@"No To All"]; [StringArray addObject:@"Cancel"]; break; case EAppMsgType::YesNoYesAll: [StringArray addObject : @"Yes"]; [StringArray addObject : @"No"]; [StringArray addObject : @"Yes To All"]; break; default: [StringArray addObject:@"Ok"]; break; }
83     Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; // reset our response to unset AppDelegate.AlertResponse = -1;
88     Фрагмент с неоднозначным синтаксисом — [AppDelegate performSelectorOnMainThread:@selector(ShowAlert:) withObject:StringArray waitUntilDone:NO]
88     Операция — ;
90     Цикл с условием — while (AppDelegate.AlertResponse == -1)
92       Вызывает FPlatformProcess::Sleep(0.1f)
95     Объявляет — EAppReturnType::Type Result = (EAppReturnType::Type)AppDelegate.AlertResponse;
98     Выбор ветви — switch (MsgType)
100       Ветка EAppMsgType::YesNo
101         Записывает в Result значение (Result == EAppReturnType::No ? EAppReturnType::Yes : EAppReturnType::No)
102         Выходит из ближайшего цикла или switch — break;
103       Ветка EAppMsgType::OkCancel
105         Записывает в Result значение (Result == EAppReturnType::No ? EAppReturnType::Ok : EAppReturnType::Cancel)
106         Выходит из ближайшего цикла или switch — break;
107       Ветка EAppMsgType::YesNoCancel
109         Если (Result == EAppReturnType::No)
111           Записывает в Result значение EAppReturnType::Yes
113         Иначе
113           Если (Result == EAppReturnType::Yes)
115             Записывает в Result значение EAppReturnType::No
117           Иначе
119             Записывает в Result значение EAppReturnType::Cancel
121         Выходит из ближайшего цикла или switch — break;
122       Ветка EAppMsgType::CancelRetryContinue
124         Если (Result == EAppReturnType::No)
126           Записывает в Result значение EAppReturnType::Cancel
128         Иначе
128           Если (Result == EAppReturnType::Yes)
130             Записывает в Result значение EAppReturnType::Retry
132           Иначе
134             Записывает в Result значение EAppReturnType::Continue
136         Выходит из ближайшего цикла или switch — break;
137       Ветка EAppMsgType::YesNoYesAllNoAll
139         Выходит из ближайшего цикла или switch — break;
140       Ветка EAppMsgType::YesNoYesAllNoAllCancel
142         Выходит из ближайшего цикла или switch — break;
143       Ветка EAppMsgType::YesNoYesAll
145         Выходит из ближайшего цикла или switch — break;
146       Ветка default
147         Записывает в Result значение EAppReturnType::Ok
148         Выходит из ближайшего цикла или switch — break;
151     Вызывает CFRelease((CFStringRef)CocoaCaption)
152     Вызывает CFRelease((CFStringRef)CocoaText)
154     Возвращает Result
```

<a id="sym-1170694"></a>

## FIOSPlatformApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 158 · function

```
void FIOSPlatformApplicationMisc::LoadPreInitModules()
```

AST · строки 158–162

```
160 Вызывает FModuleManager::Get().LoadModule(TEXT("IOSAudio"))
161 Вызывает FModuleManager::Get().LoadModule(TEXT("AudioMixerAudioUnit"))
```

<a id="sym-1170695"></a>

## FIOSPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 164 · function

```
class:FFeedbackContext * FIOSPlatformApplicationMisc::GetFeedbackContext()
```

AST · строки 164–168

```
166 Объявляет — static FIOSFeedbackContext Singleton;
167 Возвращает &Singleton
```

<a id="sym-1170696"></a>

## FIOSPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 170 · function

```
class:FOutputDeviceError * FIOSPlatformApplicationMisc::GetErrorOutputDevice()
```

AST · строки 170–174

```
172 Объявляет — static FIOSErrorOutputDevice Singleton;
173 Возвращает &Singleton
```

<a id="sym-1170697"></a>

## FIOSPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 176 · function

```
GenericApplication * FIOSPlatformApplicationMisc::CreateApplication()
```

AST · строки 176–180

```
178 Записывает в CachedApplication значение FIOSApplication::CreateIOSApplication()
179 Возвращает CachedApplication
```

<a id="sym-1170698"></a>

## FIOSPlatformApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 182 · function

```
bool FIOSPlatformApplicationMisc::IsScreensaverEnabled()
```

AST с фрагментами · строки 182–186

```
184 Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
185 Возвращает [AppDelegate IsIdleTimerEnabled]
```

<a id="sym-1170699"></a>

## FIOSPlatformApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 188 · function

```
bool FIOSPlatformApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

AST с фрагментами · строки 188–193

```
190 Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; [AppDelegate EnableIdleTimer : (Action == FGenericPlatformApplicationMisc::Enable)];
192 Возвращает true
```

<a id="sym-1170700"></a>

## FIOSPlatformApplicationMisc::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 195 · function

```
void FIOSPlatformApplicationMisc::SetGamepadsAllowed(bool bAllowed)
```

AST · строки 195–201

```
197 Если (FIOSInputInterface* InputInterface = (FIOSInputInterface*)CachedApplication->GetInputInterface())
199   Вызывает InputInterface->SetGamepadsAllowed(bAllowed)
```

<a id="sym-1170701"></a>

## FIOSPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 203 · function

```
void FIOSPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

AST · строки 203–209

```
205 Если (FIOSInputInterface* InputInterface = (FIOSInputInterface*)CachedApplication->GetInputInterface())
207   Вызывает InputInterface->SetGamepadsBlockDeviceFeedback(bBlock)
```

<a id="sym-1170702"></a>

## FIOSPlatformApplicationMisc::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 211 · function

```
void FIOSPlatformApplicationMisc::ResetGamepadAssignments()
```

Текст тела в диапазоне Ctags · строки 211–214

```
213 Строка реализации — UE_LOGF(LogIOS, Warning, "Restting gamepad assignments is not allowed in IOS")
```

<a id="sym-1170703"></a>

## FIOSPlatformApplicationMisc::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 216 · function

```
void FIOSPlatformApplicationMisc::ResetGamepadAssignmentToController(int32 ControllerId)
```

AST · строки 216–219

```
217 Пустое тело функции.
```

<a id="sym-1170704"></a>

## FIOSPlatformApplicationMisc::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 221 · function

```
bool FIOSPlatformApplicationMisc::IsControllerAssignedToGamepad(int32 ControllerId)
```

AST · строки 221–225

```
223 Объявляет — FIOSInputInterface* InputInterface = (FIOSInputInterface*)CachedApplication->GetInputInterface();
224 Возвращает InputInterface->IsControllerAssignedToGamepad(ControllerId)
```

<a id="sym-1170705"></a>

## FIOSPlatformApplicationMisc::GetGamepadButtonGlyph

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 227 · function

```
class:UTexture2D * FIOSPlatformApplicationMisc::GetGamepadButtonGlyph(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

AST · строки 227–234

```
229 Если (GetGamePadGlyphDelegate.IsBound())
231   Возвращает GetGamePadGlyphDelegate.Execute(ButtonKey, ControllerIndex)
233 Возвращает nullptr
```

<a id="sym-1170706"></a>

## FIOSPlatformApplicationMisc::EnableMotionData

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 236 · function

```
void FIOSPlatformApplicationMisc::EnableMotionData(bool bEnable)
```

AST · строки 236–240

```
238 Объявляет — FIOSInputInterface* InputInterface = (FIOSInputInterface*)CachedApplication->GetInputInterface();
239 Возвращает InputInterface->EnableMotionData(bEnable)
```

<a id="sym-1170707"></a>

## FIOSPlatformApplicationMisc::IsMotionDataEnabled

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 242 · function

```
bool FIOSPlatformApplicationMisc::IsMotionDataEnabled()
```

AST · строки 242–246

```
244 Объявляет — const FIOSInputInterface* InputInterface = (const FIOSInputInterface*)CachedApplication->GetInputInterface();
245 Возвращает InputInterface->IsMotionDataEnabled()
```

<a id="sym-1170708"></a>

## FIOSPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 248 · function

```
void FIOSPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

AST с фрагментами · строки 248–255

```
250 Ветка препроцессора — #if !PLATFORM_TVOS
251   Объявляет — CFStringRef CocoaString = FPlatformString::TCHARToCFString(Str);
252   Объявляет — UIPasteboard* Pasteboard = [UIPasteboard generalPasteboard]; [Pasteboard setString:(NSString*)CocoaString];
```

<a id="sym-1170709"></a>

## FIOSPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 257 · function

```
void FIOSPlatformApplicationMisc::ClipboardPaste(class FString & Result)
```

AST с фрагментами · строки 257–274

```
259 Ветка препроцессора — #if !PLATFORM_TVOS
260   Объявляет — UIPasteboard* Pasteboard = [UIPasteboard generalPasteboard]; NSString* CocoaString = [Pasteboard string];
262   Если (CocoaString)
264     Объявляет — TArray<TCHAR> Ch;
265     Вызывает Ch.AddUninitialized([CocoaString length] + 1)
266     Вызывает FPlatformString::CFStringToTCHAR((CFStringRef)CocoaString, Ch.GetData())
267     Записывает в Result значение Ch.GetData()
269   Иначе
271     Записывает в Result значение TEXT("")
```

<a id="sym-1170710"></a>

## FIOSPlatformApplicationMisc::ComputePhysicalScreenDensity

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 276 · function

```
EScreenPhysicalAccuracy FIOSPlatformApplicationMisc::ComputePhysicalScreenDensity(int32 & ScreenDensity)
```

AST с фрагментами · строки 276–316

```
279 Объявляет — double ContentScaleFactor = 0;
280 Если (const UIView* View = [IOSAppDelegate GetDelegate].IOSView)
282   Записывает в ContentScaleFactor значение View.contentScaleFactor
286 Записывает в ScreenDensity значение CVarPhysicalScreenDensity.GetValueOnAnyThread()
287 Если (ScreenDensity == 0)
289   Возвращает EScreenPhysicalAccuracy::Unknown
291 Иначе
291   Если (ScreenDensity > 0)
293     Если (ContentScaleFactor != 0)
296       Записывает в ScreenDensity значение FMath::TruncToInt(ScreenDensity / ContentScaleFactor)
298     Возвращает EScreenPhysicalAccuracy::Truth
303 Ветка препроцессора — #if PLATFORM_VISIONOS
304   Объявляет — const double NativeScale = 1.0;
305   Ветка препроцессора — #else
306     Объявляет — const double NativeScale =[[UIScreen mainScreen] scale];
308 Записывает в ScreenDensity значение FMath::TruncToInt(163 * NativeScale)
310 Если (ContentScaleFactor != 0)
312   Записывает в ScreenDensity значение FMath::TruncToInt(ScreenDensity * (ContentScaleFactor / NativeScale))
315 Возвращает EScreenPhysicalAccuracy::Approximation
```

<a id="sym-1170711"></a>

## FIOSPlatformApplicationMisc::ComputePhysicalScreenDimensions

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 318 · function

```
EScreenPhysicalAccuracy FIOSPlatformApplicationMisc::ComputePhysicalScreenDimensions(FVector2f & OutScreenDimensions,float & OutScreenSize)
```

AST с фрагментами · строки 318–359

```
320 Ветка препроцессора — #if PLATFORM_VISIONOS
321   Записывает в OutScreenDimensions значение FVector2f::ZeroVector
322   Записывает в OutScreenSize значение 0.f
323   Возвращает EScreenPhysicalAccuracy::Unknown
324   Ветка препроцессора — #else
325     Объявляет — EScreenPhysicalAccuracy Accuracy = EScreenPhysicalAccuracy::Unknown;
326     Объявляет — int32 ScreenDensity = CVarPhysicalScreenDensity.GetValueOnAnyThread();
327     Если (ScreenDensity > 0)
329       Записывает в Accuracy значение EScreenPhysicalAccuracy::Truth
331     Иначе
333       Вызывает UE_LOGF(LogIOS, Warning, "ComputePhysicalScreenDimensions : Approximating ScreenDensity due to CVarPhysicalScreenDensity not set or unknown (%d).", ScreenDensity)
335       Объявляет — const double NativeScale = [[UIScreen mainScreen] scale]; ScreenDensity = FMath::TruncToInt(163 * NativeScale);
337       Если (ScreenDensity <= 0)
339         Вызывает UE_LOGF(LogIOS, Warning, "ComputePhysicalScreenDimensions : Incorrect ScreenDensity resulting in Unknown ScreenPhysicalAccuracy. ScreenDensity: %d", ScreenDensity)
340         Возвращает EScreenPhysicalAccuracy::Unknown
343       Записывает в Accuracy значение EScreenPhysicalAccuracy::Approximation
346     Объявляет — CGRect NativeBounds = [[UIScreen mainScreen] nativeBounds];
347     Объявляет — const FVector2f NativeResolution = FVector2f((float)NativeBounds.size.width, (float)NativeBounds.size.height);
348     Записывает в OutScreenDimensions значение NativeResolution / (float)ScreenDensity
349     Записывает в OutScreenSize значение OutScreenDimensions.Size()
351     Вызывает UE_LOGF(LogIOS, Display, "ComputePhysicalScreenDimensions - NativeResolution: %ls, ScreenDensity: %d, OutScreenDimensions (inches): %ls, OutScreenSize (inches): %f", *NativeResolution.ToString(), ScreenDensity, *OutScreenDimensions.ToString(), OutScreenSize)
357     Возвращает Accuracy
```

<a id="sym-1170712"></a>

## FIOSPlatformApplicationMisc::RequiresVirtualKeyboard

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformApplicationMisc.cpp, строка 361 · function

```
bool FIOSPlatformApplicationMisc::RequiresVirtualKeyboard()
```

AST с фрагментами · строки 361–374

```
364 Объявляет — FIOSApplication* IOSApplication = [IOSAppDelegate GetDelegate].IOSApplication;
365 Объявляет — FIOSInputInterface* InputInterface = IOSApplication ? IOSApplication->GetIOSInputInterface() : nullptr;
366 Если (ensure(InputInterface))
368   Возвращает !InputInterface->IsAnyPhysicalKeyboardConnected()
373 Возвращает true
```

<a id="sym-1170713"></a>

## FIOSPlatformRHIFramePacer::IsEnabled

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 146 · function

```
bool FIOSPlatformRHIFramePacer::IsEnabled()
```

AST · строки 146–190

```
148 Ветка препроцессора — #if PLATFORM_VISIONOS
149   Возвращает false
150   Ветка препроцессора — #else
151     Объявляет — static bool bIsRHIFramePacerEnabled = false;
152     Объявляет — static bool bInitialized = false;
154     Если (!bInitialized)
156       Объявляет — FString FrameRateLockAsEnum;
157       Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("FrameRateLock"), FrameRateLockAsEnum, GEngineIni)
159       Объявляет — uint32 MaxRefreshRate = GetMaxRefreshRate();
160       Объявляет — uint32 FrameRateLock = MaxRefreshRate;
161       Вызывает FParse::Value(*FrameRateLockAsEnum, TEXT("PUFRL_"), FrameRateLock)
163       Объявляет — const bool bOverridesFrameRate = FParse::Value( FCommandLine::Get(), TEXT( "FrameRateLock=" ), FrameRateLockAsEnum );
164       Если (bOverridesFrameRate)
166         Вызывает FParse::Value(*FrameRateLockAsEnum, TEXT("PUFRL_"), FrameRateLock)
169       Если (FrameRateLock == 0)
171         Записывает в FrameRateLock значение MaxRefreshRate
174       Если (!bIsRHIFramePacerEnabled)
176         Вызывает check((MaxRefreshRate % FrameRateLock) == 0)
177         Записывает в FrameInterval значение MaxRefreshRate / FrameRateLock
178         Записывает в MinFrameInterval значение FrameInterval
180         Записывает в bIsRHIFramePacerEnabled значение (FrameInterval > 0)
183         Записывает в Pace значение bIsRHIFramePacerEnabled ? FrameRateLock : 0
185       Записывает в bInitialized значение true
188     Возвращает bIsRHIFramePacerEnabled
```

<a id="sym-1170714"></a>

## FIOSPlatformRHIFramePacer::GetMaxRefreshRate

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 192 · function

```
uint32 FIOSPlatformRHIFramePacer::GetMaxRefreshRate()
```

AST с фрагментами · строки 192–208

```
194 Ветка препроцессора — #if PLATFORM_VISIONOS
195   Возвращает IOSDisplayConstants::MaxRefreshRate
196   Ветка препроцессора — #else
197     Объявляет — static bool bEnableDynamicMaxFPS = false;
198     Объявляет — static bool bInitialized = false;
200     Если (!bInitialized)
202       Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bEnableDynamicMaxFPS"), bEnableDynamicMaxFPS, GEngineIni)
203       Записывает в bInitialized значение true
206     Возвращает bEnableDynamicMaxFPS ? [UIScreen mainScreen].maximumFramesPerSecond : IOSDisplayConstants::MaxRefreshRate
```

<a id="sym-1170715"></a>

## FIOSPlatformRHIFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 210 · function

```
bool FIOSPlatformRHIFramePacer::SupportsFramePace(int32 QueryFramePace)
```

AST · строки 210–214

```
213 Возвращает QueryFramePace == 0 || (GetMaxRefreshRate() % QueryFramePace) == 0
```

<a id="sym-1170716"></a>

## FIOSPlatformRHIFramePacer::SetFramePace

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 216 · function

```
int32 FIOSPlatformRHIFramePacer::SetFramePace(int32 InFramePace)
```

AST · строки 216–233

```
218 Объявляет — int32 NewPace = 0;
220 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("rhi.SyncInterval"));
221 Если (ensure(SyncIntervalCVar != nullptr))
223   Объявляет — int32 MaxRefreshRate = GetMaxRefreshRate();
224   Объявляет — int32 NewSyncInterval = InFramePace > 0 ? MaxRefreshRate / InFramePace : 0;
225   Вызывает SyncIntervalCVar->Set(NewSyncInterval, ECVF_SetByCode)
227   Если (NewSyncInterval > 0)
229     Записывает в NewPace значение MaxRefreshRate / NewSyncInterval
232 Возвращает NewPace
```

<a id="sym-1170717"></a>

## FIOSPlatformRHIFramePacer::GetFramePace

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 235 · function

```
int32 FIOSPlatformRHIFramePacer::GetFramePace()
```

AST · строки 235–248

```
237 Объявляет — int32 CurrentPace = 0;
238 Объявляет — static IConsoleVariable* SyncIntervalCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("rhi.SyncInterval"));
239 Если (ensure(SyncIntervalCVar != nullptr))
241   Объявляет — int SyncInterval = SyncIntervalCVar->GetInt();
242   Если (SyncInterval > 0)
244     Записывает в CurrentPace значение GetMaxRefreshRate() / SyncInterval
247 Возвращает CurrentPace
```

<a id="sym-1170718"></a>

## FIOSPlatformRHIFramePacer::InitWithEvent

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 250 · function

```
void FIOSPlatformRHIFramePacer::InitWithEvent(FEvent * TriggeredEvent)
```

AST с фрагментами · строки 250–258

```
253 Обновляет FramePacer операцией = [[FIOSFramePacer alloc] init]; [NSThread detachNewThreadSelector:@selector(run:) toTarget:FramePacer withObject:nil]; // Only one supported for now, we may want more eventually. с ListeningEvents.Add( TriggeredEvent )
```

<a id="sym-1170719"></a>

## FIOSPlatformRHIFramePacer::AddHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 260 · function

```
void FIOSPlatformRHIFramePacer::AddHandler(FIOSFramePacerHandler Handler)
```

AST с фрагментами · строки 260–267

```
262 Вызывает check (FramePacer)
263 Объявляет — FScopeLock Lock(&HandlersMutex);
264 Объявляет — FIOSFramePacerHandler Copy = Block_copy(Handler);
265 Фрагмент с неоднозначным синтаксисом — [Handlers addObject:Copy]
265 Операция — ;
266 Вызывает Block_release(Copy)
```

<a id="sym-1170720"></a>

## FIOSPlatformRHIFramePacer::RemoveHandler

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 269 · function

```
void FIOSPlatformRHIFramePacer::RemoveHandler(FIOSFramePacerHandler Handler)
```

AST с фрагментами · строки 269–274

```
271 Вызывает check (FramePacer)
272 Объявляет — FScopeLock Lock(&HandlersMutex);
273 Фрагмент с неоднозначным синтаксисом — [Handlers removeObject:Handler]
273 Операция — ;
```

<a id="sym-1170721"></a>

## FIOSPlatformRHIFramePacer::Suspend

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 276 · function

```
void FIOSPlatformRHIFramePacer::Suspend()
```

AST с фрагментами · строки 276–283

```
279 Если (IsEnabled())
281   Фрагмент с неоднозначным синтаксисом — [FramePacer signal:0]
281   Операция — ;
```

<a id="sym-1170722"></a>

## FIOSPlatformRHIFramePacer::Resume

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 285 · function

```
void FIOSPlatformRHIFramePacer::Resume()
```

AST · строки 285–288

```
286 Пустое тело функции.
```

<a id="sym-1170723"></a>

## FIOSPlatformRHIFramePacer::Destroy

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformFramePacer.cpp, строка 290 · function

```
void FIOSPlatformRHIFramePacer::Destroy()
```

AST с фрагментами · строки 290–297

```
292 Если ( FramePacer != nil )
294   Фрагмент с неоднозначным синтаксисом — [FramePacer release]
294   Операция — ;
295   Записывает в FramePacer значение nil
```

<a id="sym-1170724"></a>

## FIOSPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Private/IOS/IOSPlatformSurvey.cpp, строка 12 · function

```
bool FIOSPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait)
```

AST с фрагментами · строки 12–34

```
14 Вызывает FCString::Strcpy(OutResults.Platform, FPlatformMisc::GetDefaultDeviceProfileName())
15 Вызывает FCString::Strcpy(OutResults.OSVersion, *FString([[UIDevice currentDevice] systemVersion]))
16 Записывает в OutResults.OSBits значение 64
17 Вызывает FCString::Strcpy(OutResults.OSLanguage, *FString([[NSLocale preferredLanguages] objectAtIndex:0]))
18 Вызывает FCString::Strcpy(OutResults.RenderingAPI, TEXT("Metal"))
19 Записывает в OutResults.CPUCount значение FPlatformMisc::NumberOfCores()
21 Ветка препроцессора — #if !PLATFORM_VISIONOS
23   Объявляет — CGRect MainFrame = [[UIScreen mainScreen] bounds];
24   Объявляет — double Scale = [[UIScreen mainScreen] scale]; OutResults.Displays[0].CurrentModeWidth = FMath::TruncToInt(MainFrame.size.width * Scale);
26   Записывает в OutResults.Displays[0].CurrentModeHeight значение FMath::TruncToInt(MainFrame.size.height * Scale)
29   Объявляет — FPlatformRect ScreenSize = FIOSWindow::GetScreenRect();
30   Записывает в OutResults.Displays[1].CurrentModeWidth значение ScreenSize.Right - ScreenSize.Left
31   Записывает в OutResults.Displays[1].CurrentModeHeight значение ScreenSize.Bottom - ScreenSize.Top
33 Возвращает true
```

<a id="sym-1170725"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 182 · prototype

```
check(GMetalDevice)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

<a id="sym-1170726"></a>

## FMemory::Memzero

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 216 · prototype

```
FMemory::Memzero(AllTouches,sizeof (AllTouches))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-1171.md#sym-1170177) · [строка 550](symbols-1171.md#sym-1170186) · [строка 147](symbols-1171.md#sym-1170542) · [строка 140](symbols-1171.md#sym-1170654)

<a id="sym-1170727"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 334 · prototype

```
dispatch_async (,^{ blockSelf.contentScaleFactor = newScaleFactor; blockSelf = nil; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170728"></a>

## FIOSApplication::OrientationChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 366 · prototype

```
FIOSApplication::OrientationChanged(CurrentOrientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170729"></a>

## FIOSApplication::OrientationChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 383 · prototype

```
FIOSApplication::OrientationChanged(CurrentOrientation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170730"></a>

## check

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 407 · prototype

```
check(MetalLayer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

<a id="sym-1170731"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 411 · prototype

```
dispatch_sync (,^{ MetalLayer = (CAMetalLayer*)[self layer]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170732"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 521 · prototype

```
TouchesArray. Add(FirstMoveMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170733"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 524 · prototype

```
TouchesArray. Add(TouchMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170734"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 534 · prototype

```
TouchesArray. Add(ForceMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170735"></a>

## FIOSInputInterface::QueueTouchInput

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 630 · prototype

```
FIOSInputInterface::QueueTouchInput(TouchesArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170736"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 746 · prototype

```
dispatch_async (,^{ volatile int32 ShowCount = KeyboardShowCount; if (ShowCount == 1) { bool bKeyboardSettingsChanged = self.keyboardType != KeyboardConfig.KeyboardType || self.autocorrectionType != KeyboardConfig.AutocorrectionType || self.autocapitalizationType != KeyboardConfig.AutocapitalizationType || self.secureTextEntry != KeyboardConfig.bSecureTextEntry; self.keyboardType = KeyboardConfig.KeyboardType; self.autocorrectionType = KeyboardConfig.AutocorrectionType; self.autocapitalizationType = KeyboardConfig.AutocapitalizationType; self.secureTextEntry = KeyboardConfig.bSecureTextEntry; bSendEscapeOnClose = bInSendEscapeOnClose; if (bKeyboardSettingsChanged || !bIsUsingIntegratedKeyboard) { [self endEditing:YES]; } [self becomeFirstResponder]; } FPlatformAtomics::InterlockedDecrement(&KeyboardShowCount); }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170737"></a>

## dispatch_get_main_queue

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 778 · prototype

```
dispatch_async (,^{ volatile int32 ShowCount = KeyboardShowCount; if (ShowCount == 0) { FPlatformProcess::Sleep(0.1F); ShowCount = KeyboardShowCount; if (ShowCount == 0) { [self endEditing:YES]; } } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170738"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1190 · prototype

```
Gestures. Add(G)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170739"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1209 · prototype

```
Gestures. Add(Flick)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170740"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1213 · prototype

```
FIOSInputInterface::QueueGestureInput(Gestures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170741"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1228 · prototype

```
Gestures. Add(G)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170742"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1229 · prototype

```
FIOSInputInterface::QueueGestureInput(Gestures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170743"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1244 · prototype

```
Gestures. Add(G)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170744"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1245 · prototype

```
FIOSInputInterface::QueueGestureInput(Gestures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170745"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1270 · prototype

```
Gestures. Add(Tap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170746"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1271 · prototype

```
FIOSInputInterface::QueueGestureInput(Gestures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170747"></a>

## Add

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1291 · prototype

```
Gestures. Add(G)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170748"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Private/IOS/IOSView.cpp, строка 1292 · prototype

```
FIOSInputInterface::QueueGestureInput(Gestures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170749"></a>

## FIOSWindow::~FIOSWindow

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 8 · function

```
FIOSWindow::~FIOSWindow()
```

AST · строки 8–12

```
9 Пустое тело функции.
```

<a id="sym-1170750"></a>

## FIOSWindow::Make

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 14 · function

```
TSharedRef<FIOSWindow> FIOSWindow::Make()
```

AST · строки 14–17

```
16 Возвращает MakeShareable( new FIOSWindow() )
```

<a id="sym-1170751"></a>

## FIOSWindow::FIOSWindow

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 19 · function

```
FIOSWindow::FIOSWindow()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1170752"></a>

## FIOSWindow::Initialize

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 23 · function

```
void FIOSWindow::Initialize(class FIOSApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FIOSWindow> & InParent,const bool bShowImmediately)
```

AST с фрагментами · строки 23–66

```
25 Записывает в OwningApplication значение Application
26 Записывает в Definition значение InDefinition
28 Объявляет — NSArray<UIScene*> *windowScenes = [[[UIApplication sharedApplication] connectedScenes] allObjects];
32 Объявляет — UIWindowScene *windowScene = (UIWindowScene*)[windowScenes firstObject]; for (UIWindow *currentWindow in windowScene.windows) { if (currentWindow.isKeyWindow) { Window = currentWindow; break; } }
42 Ветка препроцессора — #if !PLATFORM_TVOS
43   Если (InParent.Get() != NULL)
45     Вызывает dispatch_async(dispatch_get_main_queue(),^ { if ([UIAlertController class]) { UIAlertController* AlertController = [UIAlertController alertControllerWithTitle:@"" message:@"Error: Only one UIWindow may be created on iOS." preferredStyle:UIAlertControllerStyleAlert]; UIAlertAction* okAction = [UIAlertAction actionWithTitle:NSLocalizedString(@"OK", nil) style:UIAlertActionStyleDefault handler:^(UIAlertAction* action) { [AlertController dismissViewControllerAnimated : YES completion : nil]; } ]; [AlertController addAction : okAction]; [[IOSAppDelegate GetDelegate].IOSController presentViewController : AlertController animated : YES completion : nil]; } } )
```

<a id="sym-1170753"></a>

## FIOSWindow::OnScaleFactorChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 68 · function

```
void FIOSWindow::OnScaleFactorChanged(IConsoleVariable * CVar)
```

AST с фрагментами · строки 68–105

```
70 Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; FIOSView* View = AppDelegate.IOSView;
74 Если ((CVar->GetFlags() & ECVF_SetByMask) == ECVF_SetByConsole)
76   Объявляет — IConsoleVariable* CVarResX = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResX"));
77   Объявляет — IConsoleVariable* CVarResY = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResY"));
80   Объявляет — bool OtherCVarChanged = false;
81   Если (CVarResX && CVarResX->GetInt() != 0)
83     Вызывает CVarResX->Set(0, ECVF_SetByConsole)
84     Записывает в OtherCVarChanged значение true
86   Если (CVarResY && CVarResY->GetInt() != 0)
88     Вызывает CVarResY->Set(0, ECVF_SetByConsole)
89     Записывает в OtherCVarChanged значение true
92   Если (OtherCVarChanged)
94     Завершает вызов без значения
99 Фрагмент с неоднозначным синтаксисом — [AppDelegate LoadScreenResolutionModifiers]
99 Операция — ;
102 Объявляет — CGRect Frame = [View frame]; [View CalculateContentScaleFactor:FMath::TruncToInt(Frame.size.width) ScreenHeight:FMath::TruncToInt(Frame.size.height)]; [View forceLayoutSubviews];
```

<a id="sym-1170754"></a>

## FIOSWindow::OnConsoleResolutionChanged

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 107 · function

```
void FIOSWindow::OnConsoleResolutionChanged(IConsoleVariable * CVar)
```

AST с фрагментами · строки 107–119

```
109 Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; FIOSView* View = AppDelegate.IOSView;
113 Фрагмент с неоднозначным синтаксисом — [AppDelegate LoadScreenResolutionModifiers]
113 Операция — ;
116 Объявляет — CGRect Frame = [View frame]; [View CalculateContentScaleFactor:FMath::TruncToInt(Frame.size.width) ScreenHeight:FMath::TruncToInt(Frame.size.height)]; [View forceLayoutSubviews];
```

<a id="sym-1170755"></a>

## FIOSWindow::GetScreenRect

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 121 · function

```
FPlatformRect FIOSWindow::GetScreenRect()
```

AST с фрагментами · строки 121–173

```
124 Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; FIOSView* View = AppDelegate.IOSView;
127 Объявляет — FPlatformRect ScreenRect;
128 Если (View != nil)
130   Объявляет — CGRect Frame = [View frame];
131   Объявляет — CGFloat Scale = View.contentScaleFactor;
133   Записывает в ScreenRect.Top значение FMath::TruncToInt(Frame.origin.y * Scale)
134   Записывает в ScreenRect.Left значение FMath::TruncToInt(Frame.origin.x * Scale)
135   Записывает в ScreenRect.Bottom значение FMath::TruncToInt((Frame.origin.y + Frame.size.height) * Scale)
136   Записывает в ScreenRect.Right значение FMath::TruncToInt((Frame.origin.x + Frame.size.width) * Scale)
138   Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
139     Если (GIOSDelayRotationUntilPresent)
141       Объявляет — int32 WindowWidth = ScreenRect.Right - ScreenRect.Left;
142       Объявляет — int32 WindowHeight = ScreenRect.Bottom - ScreenRect.Top;
144       Если ((UIInterfaceOrientationIsPortrait(FIOSApplication::CachedOrientation) && WindowWidth > WindowHeight) || (UIInterfaceOrientationIsLandscape(FIOSApplication::CachedOrientation) && WindowHeight > WindowWidth))
147         Вызывает Exchange(ScreenRect.Top, ScreenRect.Left)
148         Вызывает Exchange(ScreenRect.Bottom, ScreenRect.Right)
154   Объявляет — const uint32 DividableBy = 4;
155   Объявляет — const uint32 Mask = ~(DividableBy - 1);
156   Записывает в ScreenRect.Top значение (ScreenRect.Top + DividableBy - 1) & Mask
157   Записывает в ScreenRect.Left значение (ScreenRect.Left + DividableBy - 1) & Mask
158   Записывает в ScreenRect.Bottom значение (ScreenRect.Bottom + DividableBy - 1) & Mask
159   Записывает в ScreenRect.Right значение (ScreenRect.Right + DividableBy - 1) & Mask
161 Ветка препроцессора — #if PLATFORM_VISIONOS
162   Объявляет — else if (AppDelegate.SwiftLayer != nullptr)
165   Объявляет — CGRect LastViewport = [[AppDelegate.SwiftLayerViewports lastObject] CGRectValue]; ScreenRect.Left = 0;
167   Записывает в ScreenRect.Top значение 0
168   Записывает в ScreenRect.Right значение (int)(LastViewport.origin.x + LastViewport.size.width)
169   Записывает в ScreenRect.Bottom значение (int)(LastViewport.origin.y + LastViewport.size.height)
172 Возвращает ScreenRect
```

<a id="sym-1170756"></a>

## FIOSWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Private/IOS/IOSWindow.cpp, строка 175 · function

```
bool FIOSWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

AST · строки 175–185

```
177 Объявляет — FPlatformRect ScreenRect = GetScreenRect();
179 Записывает в X значение ScreenRect.Left
180 Записывает в Y значение ScreenRect.Top
181 Записывает в Width значение ScreenRect.Right - ScreenRect.Left
182 Записывает в Height значение ScreenRect.Bottom - ScreenRect.Top
184 Возвращает true
```

<a id="sym-1170757"></a>

## __anonad460f220111::MaskAwayHigherBits

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 31 · function

```
int __anonad460f220111::MaskAwayHigherBits(int Input)
```

AST · строки 31–39

```
33 Если (Input < 0)
35   Возвращает -(-Input & 0xFFFF)
38 Возвращает Input & 0xFFFF
```

<a id="sym-1170758"></a>

## __anonad460f220111::GetWindowScreenPosition

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 44 · function

```
void __anonad460f220111::GetWindowScreenPosition(SDL_HWindow Window,int32 & OutX,int32 & OutY)
```

AST · строки 44–64

```
46 Записывает в OutX значение 0
47 Записывает в OutY значение 0
48 Объявляет — SDL_HWindow Current = Window;
49 Цикл с условием — while (Current)
51   Объявляет — int32 CurX = 0;
52   Объявляет — int32 CurY = 0;
53   Вызывает SDL_GetWindowPosition(Current, &CurX, &CurY)
54   Обновляет OutX операцией += с MaskAwayHigherBits(CurX)
55   Обновляет OutY операцией += с MaskAwayHigherBits(CurY)
57   Объявляет — const SDL_WindowFlags Flags = SDL_GetWindowFlags(Current);
58   Если (!(Flags & (SDL_WINDOW_POPUP_MENU | SDL_WINDOW_TOOLTIP)))
60     Выходит из ближайшего цикла или switch — break;
62   Записывает в Current значение SDL_GetWindowParent(Current)
```

<a id="sym-1170759"></a>

## ShortToNormalFloat

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 67 · function

```
float ShortToNormalFloat(short AxisVal)
```

AST · строки 67–72

```
70 Объявляет — const float Norm = (AxisVal <= 0 ? 32768.f : 32767.f);
71 Возвращает float(AxisVal) / Norm
```

<a id="sym-1170760"></a>

## UE::Input::ConvertInputDeviceToInt

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 77 · function

```
int32 UE::Input::ConvertInputDeviceToInt(FInputDeviceId DeviceId)
```

AST · строки 77–86

```
79 Объявляет — int32 UserStateControllerId = INDEX_NONE;
80 Объявляет — IPlatformInputDeviceMapper& Mapper = IPlatformInputDeviceMapper::Get();
82 Объявляет — FPlatformUserId UserId = Mapper.GetUserForInputDevice(DeviceId);
83 Вызывает Mapper.RemapUserAndDeviceToControllerId(UserId, UserStateControllerId, DeviceId)
85 Возвращает UserStateControllerId
```

<a id="sym-1170761"></a>

## FLinuxApplication::CreateLinuxApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 91 · function

```
FLinuxApplication * FLinuxApplication::CreateLinuxApplication()
```

AST · строки 91–131

```
93 Если (!FApp::CanEverRender())
95   Возвращает new FLinuxApplication()
98 Если (!FLinuxPlatformApplicationMisc::InitSDL())
100   Вызывает UE_LOGF(LogInit, Error, "FLinuxApplication::CreateLinuxApplication() : InitSDL() failed, cannot create application instance.")
101   Вызывает FLinuxPlatformMisc::RequestExitWithStatus(true, 1)
103   Возвращает nullptr
106 Ветка препроцессора — #if DO_CHECK
107   Объявляет — uint32 InitializedSubsystems = SDL_WasInit(0);
108   Вызывает check(InitializedSubsystems & SDL_INIT_EVENTS)
109   Вызывает check(InitializedSubsystems & SDL_INIT_JOYSTICK)
110   Вызывает check(InitializedSubsystems & SDL_INIT_GAMEPAD)
113 Записывает в LinuxApplication значение new FLinuxApplication()
115 Объявляет — int NumJoysticks;
116 Объявляет — SDL_JoystickID* Joysticks = SDL_GetJoysticks(&NumJoysticks);
117 Если (Joysticks)
119   Цикл — for (int i = 0; i < NumJoysticks; ++i)
121     Объявляет — SDL_JoystickID InstanceID = Joysticks[i];
122     Если (SDL_IsGamepad(InstanceID))
124       Вызывает LinuxApplication->AddGameController(InstanceID)
127   Вызывает SDL_free(Joysticks)
130 Возвращает LinuxApplication
```

<a id="sym-1170762"></a>

## FLinuxApplication::FLinuxApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 134 · function

```
FLinuxApplication::FLinuxApplication()
```

AST · строки 134–161

```
135 Инициализирует — : GenericApplication( MakeShareable( new FLinuxCursor() ) ) , SDLDoubleClickTime(0) , SDLDoubleClickRadius(0) , bIsMouseCursorLocked(false) , bIsMouseCaptureEnabled(false) , LastTitleBarClickX(0.0f) , LastTitleBarClickY(0.0f) , LastTitleBarClickTimestampNS(0ULL) , LastTitleBarClickWindow(nullptr) , LastHitTestTimestampNS(0ULL) , bHasLoadedInputPlugins(false) , bInsideOwnWindow(false) , bIsDragWindowButtonPressed(false) , bActivateApp(false) , FocusOutDeactivationTime(0.0) , LastTimeCachedDisplays(-1.0)
152 Записывает в bUsingHighPrecisionMouseInput значение false
153 Записывает в bAllowedToDeferMessageProcessing значение true
154 Записывает в MouseCaptureWindow значение NULL
156 Записывает в fMouseWheelScrollAccel значение 1.0f
157 Если (GConfig)
159   Вызывает GConfig->GetFloat(TEXT("X11.Tweaks"), TEXT( "MouseWheelScrollAcceleration" ), fMouseWheelScrollAccel, GEngineIni)
```

<a id="sym-1170763"></a>

## FLinuxApplication::~FLinuxApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 163 · function

```
FLinuxApplication::~FLinuxApplication()
```

AST · строки 163–172

```
165 Если ( GConfig )
167   Вызывает GConfig->GetFloat(TEXT("X11.Tweaks"), TEXT("MouseWheelScrollAcceleration"), fMouseWheelScrollAccel, GEngineIni)
168   Вызывает GConfig->Flush(false, GEngineIni)
171 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-1170764"></a>

## FLinuxApplication::DestroyApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 174 · function

```
void FLinuxApplication::DestroyApplication()
```

AST · строки 174–184

```
176 Цикл — for(auto ControllerIt = ControllerStates.CreateConstIterator(); ControllerIt; ++ControllerIt)
178   Если (ControllerIt.Value().Controller != nullptr)
180     Вызывает SDL_CloseGamepad(ControllerIt.Value().Controller)
183 Вызывает ControllerStates.Empty()
```

<a id="sym-1170765"></a>

## FLinuxApplication::MakeWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 186 · function

```
TSharedRef<FGenericWindow> FLinuxApplication::MakeWindow()
```

Возвращает результат FLinuxWindow::Make без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FLinuxWindow::Make()
```

<a id="sym-1170766"></a>

## FLinuxApplication::InitializeWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 191 · function

```
void FLinuxApplication::InitializeWindow(const TSharedRef<FGenericWindow> & InWindow,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

AST · строки 191–213

```
196 Объявляет — const TSharedRef< FLinuxWindow > Window = StaticCastSharedRef< FLinuxWindow >( InWindow );
197 Объявляет — const TSharedPtr< FLinuxWindow > ParentWindow = StaticCastSharedPtr< FLinuxWindow >( InParent );
199 Вызывает Window->Initialize( this, InDefinition, ParentWindow, bShowImmediately )
200 Вызывает Windows.Add(Window)
203 Если (Window->IsFocusWhenFirstShown())
205   Вызывает RevertFocusStack.Add(Window)
209 Если (Window->IsNotificationWindow())
211   Вызывает NotificationWindows.Add(Window)
```

<a id="sym-1170767"></a>

## FLinuxApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 215 · function

```
void FLinuxApplication::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Передаёт управление GenericApplication::SetMessageHandler с аргументами InMessageHandler. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает GenericApplication::SetMessageHandler(InMessageHandler)
```

<a id="sym-1170768"></a>

## __anonad460f220211::FindWindowBySDLWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 222 · function

```
TSharedPtr<FLinuxWindow> __anonad460f220211::FindWindowBySDLWindow(const TArray<TSharedRef<FLinuxWindow>> & WindowsToSearch,SDL_HWindow const WindowHandle)
```

AST · строки 222–234

```
224 Цикл — for (int32 WindowIndex=0; WindowIndex < WindowsToSearch.Num(); ++WindowIndex)
226   Объявляет — TSharedRef< FLinuxWindow > Window = WindowsToSearch[WindowIndex];
227   Если (Window->GetHWnd() == WindowHandle)
229     Возвращает Window
233 Возвращает TSharedPtr< FLinuxWindow >(nullptr)
```

<a id="sym-1170769"></a>

## FLinuxApplication::FindWindowBySDLWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 237 · function

```
TSharedPtr<FLinuxWindow> FLinuxApplication::FindWindowBySDLWindow(SDL_Window * win)
```

AST · строки 237–240

```
239 Возвращает ::FindWindowBySDLWindow(Windows, win)
```

<a id="sym-1170770"></a>

## FLinuxApplication::PumpMessages

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 242 · function

```
void FLinuxApplication::PumpMessages(const float TimeDelta)
```

AST · строки 242–248

```
244 Вызывает FPlatformApplicationMisc::PumpMessages( true )
247 Вызывает FPlatformMisc::CheckNetworkConnectionEvents()
```

<a id="sym-1170771"></a>

## FLinuxApplication::IsCursorDirectlyOverSlateWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 250 · function

```
bool FLinuxApplication::IsCursorDirectlyOverSlateWindow() const
```

AST · строки 250–253

```
252 Возвращает bInsideOwnWindow
```

<a id="sym-1170772"></a>

## FLinuxApplication::RequiresPerWindowTooltips

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 255 · function

```
bool FLinuxApplication::RequiresPerWindowTooltips() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–261

```
260 Возвращает true
```

<a id="sym-1170773"></a>

## FLinuxApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 263 · function

```
TSharedPtr<FGenericWindow> FLinuxApplication::GetWindowUnderCursor()
```

AST · строки 263–273

```
267 Если (CurrentUnderCursorWindow.IsValid() && CurrentUnderCursorWindow->IsDragAndDropWindow())
269   Возвращает nullptr
272 Возвращает CurrentUnderCursorWindow
```

<a id="sym-1170774"></a>

## FLinuxApplication::AddPendingEvent

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 275 · function

```
void FLinuxApplication::AddPendingEvent(SDL_Event SDLEvent)
```

AST · строки 275–286

```
277 Если ( GPumpingMessagesOutsideOfMainLoop && bAllowedToDeferMessageProcessing )
279   Вызывает PendingEvents.Add( SDLEvent )
281 Иначе
284   Вызывает ProcessDeferredMessage( SDLEvent )
```

<a id="sym-1170775"></a>

## FLinuxApplication::GeneratesKeyCharMessage

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 288 · function

```
bool FLinuxApplication::GeneratesKeyCharMessage(const SDL_KeyboardEvent & KeyDownEvent)
```

AST · строки 288–296

```
290 Объявляет — bool bCmdKeyPressed = (KeyDownEvent.mod & (SDL_KMOD_LCTRL | SDL_KMOD_RCTRL)) != 0;
291 Объявляет — const SDL_Keycode Sym = KeyDownEvent.key;
294 Возвращает !bCmdKeyPressed && Sym < 128 && (Sym != SDLK_DOWN && Sym != SDLK_LEFT && Sym != SDLK_RIGHT && Sym != SDLK_UP && Sym != SDLK_DELETE)
```

<a id="sym-1170776"></a>

## TranslateNumLockKeySyms

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 299 · function

```
SDL_Keycode TranslateNumLockKeySyms(const SDL_Keycode KeySym)
```

AST · строки 299–318

```
301 Если ((SDL_GetModState() & SDL_KMOD_NUM) == 0)
303   Выбор ветви — switch (KeySym)
305     Ветка SDLK_KP_2
306       Возвращает SDLK_DOWN
307     Ветка SDLK_KP_4
308       Возвращает SDLK_LEFT
309     Ветка SDLK_KP_6
310       Возвращает SDLK_RIGHT
311     Ветка SDLK_KP_8
312       Возвращает SDLK_UP
313     Ветка default
314       Выходит из ближайшего цикла или switch — break;
317 Возвращает KeySym
```

<a id="sym-1170777"></a>

## CharCodeFromSDLKeySym

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 320 · function

```
uint32 CharCodeFromSDLKeySym(const SDL_Keycode KeySym)
```

AST · строки 320–336

```
323 Если (KeySym == SDLK_KP_2 || KeySym == SDLK_KP_4 || KeySym == SDLK_KP_6 || KeySym == SDLK_KP_8)
325   Возвращает (uint32) KeySym
327 Иначе
327   Если ((KeySym & SDLK_SCANCODE_MASK) != 0)
329     Возвращает 0
331   Иначе
331     Если (KeySym == SDLK_DELETE)
333       Возвращает 0
335 Возвращает (uint32) KeySym
```

<a id="sym-1170778"></a>

## FLinuxApplication::ProcessDeferredMessage

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 338 · function

```
void FLinuxApplication::ProcessDeferredMessage(SDL_Event Event)
```

AST · строки 338–1309

```
342 Объявляет — SDL_HWindow NativeWindow = NULL;
345 Объявляет — bool bWindowlessEvent = false;
346 Объявляет — TSharedPtr< FLinuxWindow > CurrentEventWindow = FindEventWindow(&Event, bWindowlessEvent);
348 Если (CurrentEventWindow.IsValid())
350   Записывает в NativeWindow значение CurrentEventWindow->GetHWnd()
352 Если (!NativeWindow && !bWindowlessEvent)
354   Завершает вызов без значения
357 Выбор ветви — switch(Event.type)
359   Ветка SDL_EVENT_KEY_DOWN
361     Объявляет — const SDL_KeyboardEvent &KeyEvent = Event.key;
362     Объявляет — SDL_Keycode KeySym = KeyEvent.key;
363     Объявляет — const uint32 CharCode = CharCodeFromSDLKeySym(KeySym);
364     Записывает в KeySym значение TranslateNumLockKeySyms(KeySym)
365     Объявляет — const bool bIsRepeated = KeyEvent.repeat != 0;
368     Вызывает MessageHandler->OnKeyDown(KeySym, CharCode, bIsRepeated)
371     Если (KeySym == SDLK_BACKSPACE)
373       Вызывает MessageHandler->OnKeyChar('\b', bIsRepeated)
375     Иначе
375       Если (KeySym == SDLK_RETURN)
377         Вызывает MessageHandler->OnKeyChar('\r', bIsRepeated)
380     Выходит из ближайшего цикла или switch — break;
381   Ветка SDL_EVENT_KEY_UP
383     Объявляет — const SDL_KeyboardEvent &KeyEvent = Event.key;
384     Объявляет — const SDL_Keycode KeySym = KeyEvent.key;
385     Объявляет — const uint32 CharCode = CharCodeFromSDLKeySym(KeySym);
386     Объявляет — const bool IsRepeat = KeyEvent.repeat != 0;
388     Вызывает MessageHandler->OnKeyUp( KeySym, CharCode, IsRepeat )
390     Выходит из ближайшего цикла или switch — break;
391   Ветка SDL_EVENT_TEXT_INPUT
394     Объявляет — const bool bIsRepeated = false;
395     Объявляет — const FString TextStr(UTF8_TO_TCHAR(Event.text.text));
396     Цикл — for (auto TextIter = TextStr.CreateConstIterator(); TextIter; ++TextIter)
398       Вызывает MessageHandler->OnKeyChar(*TextIter, bIsRepeated)
401     Выходит из ближайшего цикла или switch — break;
402   Ветка SDL_EVENT_MOUSE_MOTION
404     Объявляет — SDL_MouseMotionEvent motionEvent = Event.motion;
405     Объявляет — FLinuxCursor *LinuxCursor = (FLinuxCursor*)Cursor.Get();
406     Вызывает LinuxCursor->InvalidateCaches()
408     Если (!LinuxCursor->IsHidden())
410       Объявляет — FWindowProperties Props;
411       Вызывает GetWindowPropertiesInEventLoop(NativeWindow, Props)
415       Если (!GIsEditor)
417         Объявляет — int32 BorderSizeX, BorderSizeY;
418         Вызывает CurrentEventWindow->GetNativeBordersSize(BorderSizeX, BorderSizeY)
420         Вызывает LinuxCursor->SetCachedPosition((float)(motionEvent.x + Props.Location.X + BorderSizeX), (float)(motionEvent.y + Props.Location.Y + BorderSizeY))
426       Если (UE_LOG_ACTIVE(LogLinuxWindow, VeryVerbose))
428         Объявляет — float GlobalX = 0.0f;
429         Объявляет — float GlobalY = 0.0f;
430         Вызывает SDL_GetGlobalMouseState(&GlobalX, &GlobalY)
431         Объявляет — int32 ParentX = 0;
432         Объявляет — int32 ParentY = 0;
433         Вызывает SDL_GetWindowPosition(NativeWindow, &ParentX, &ParentY)
434         Объявляет — FVector2D Cached = LinuxCursor->GetPosition();
435         Вызывает UE_LOGF(LogLinuxWindow, VeryVerbose, "MOUSE_MOTION wid=%u local=(%.1f,%.1f) sdl_win_pos=(%d,%d) props_loc=(%.1f,%.1f) global=(%.1f,%.1f) cached=(%.1f,%.1f)", motionEvent.windowID, motionEvent.x, motionEvent.y, ParentX, ParentY, Props.Location.X, Props.Location.Y, GlobalX, GlobalY, Cached.X, Cached.Y)
445       Если ( !CurrentEventWindow->GetDefinition().HasOSWindowBorder )
447         Если ( CurrentEventWindow->IsRegularWindow() )
449           Объявляет — FVector2D CurrentPosition = LinuxCursor->GetPosition();
450           Вызывает MessageHandler->GetWindowZoneForPoint(CurrentEventWindow.ToSharedRef(), (int32)(CurrentPosition.X - Props.Location.X), (int32)(CurrentPosition.Y - Props.Location.Y))
451           Вызывает MessageHandler->OnCursorSet()
456     Если (bUsingHighPrecisionMouseInput)
458       Вызывает MessageHandler->OnRawMouseMove((int32)motionEvent.xrel, (int32)motionEvent.yrel)
460     Иначе
462       Вызывает MessageHandler->OnMouseMove()
465     Выходит из ближайшего цикла или switch — break;
466   Ветка SDL_EVENT_MOUSE_BUTTON_DOWN
467   Ветка SDL_EVENT_MOUSE_BUTTON_UP
469     Объявляет — SDL_MouseButtonEvent buttonEvent = Event.button;
471     Объявляет — EMouseButtons::Type button;
472     Выбор ветви — switch(buttonEvent.button)
474       Ветка SDL_BUTTON_LEFT
475         Записывает в button значение EMouseButtons::Left
476         Выходит из ближайшего цикла или switch — break;
477       Ветка SDL_BUTTON_MIDDLE
478         Записывает в button значение EMouseButtons::Middle
479         Выходит из ближайшего цикла или switch — break;
480       Ветка SDL_BUTTON_RIGHT
481         Записывает в button значение EMouseButtons::Right
482         Выходит из ближайшего цикла или switch — break;
483       Ветка SDL_BUTTON_X1
484         Записывает в button значение EMouseButtons::Thumb01
485         Выходит из ближайшего цикла или switch — break;
486       Ветка SDL_BUTTON_X2
487         Записывает в button значение EMouseButtons::Thumb02
488         Выходит из ближайшего цикла или switch — break;
489       Ветка default
490         Записывает в button значение EMouseButtons::Invalid
491         Выходит из ближайшего цикла или switch — break;
494     Если (buttonEvent.type == SDL_EVENT_MOUSE_BUTTON_UP)
496       Вызывает MessageHandler->OnMouseUp(button)
498       Если (buttonEvent.button == SDL_BUTTON_LEFT)
500         Записывает в bIsDragWindowButtonPressed значение false
503     Иначе
505       Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "MOUSE_DOWN                                 : %d", CurrentEventWindow->GetID())
507       Если (!bActivateApp)
509         Вызывает ActivateApplication()
512       Если (buttonEvent.button == SDL_BUTTON_LEFT)
514         Записывает в bIsDragWindowButtonPressed значение true
517       Если (buttonEvent.clicks == 2)
519         Вызывает MessageHandler->OnMouseDoubleClick(CurrentEventWindow, button)
521       Иначе
524         Если (CurrentlyActiveWindow != CurrentEventWindow)
526           Вызывает ActivateWindow(CurrentEventWindow)
530         Если (CurrentFocusWindow != CurrentEventWindow)
532           Вызывает SDL_RaiseWindow(CurrentEventWindow->GetHWnd())
535         Вызывает MessageHandler->OnMouseDown(CurrentEventWindow, button)
537         Если (NotificationWindows.Num() > 0)
539           Вызывает RaiseNotificationWindows(CurrentEventWindow)
544     Выходит из ближайшего цикла или switch — break;
545   Ветка SDL_EVENT_MOUSE_WHEEL
547     Объявляет — SDL_MouseWheelEvent *WheelEvent = &Event.wheel;
548     Объявляет — float Amount = (float)WheelEvent->y * fMouseWheelScrollAccel;
550     Вызывает MessageHandler->OnMouseWheel(Amount)
552     Выходит из ближайшего цикла или switch — break;
553   Ветка SDL_EVENT_GAMEPAD_ADDED
555     Объявляет — SDL_GamepadDeviceEvent& GamepadEvent = Event.gdevice;
556     Вызывает AddGameController(GamepadEvent.which)
558     Выходит из ближайшего цикла или switch — break;
559   Ветка SDL_EVENT_GAMEPAD_REMOVED
561     Объявляет — SDL_GamepadDeviceEvent& GamepadEvent = Event.gdevice;
562     Вызывает RemoveGameController(GamepadEvent.which)
564     Выходит из ближайшего цикла или switch — break;
565   Ветка SDL_EVENT_GAMEPAD_AXIS_MOTION
567     Объявляет — SDL_GamepadAxisEvent caxisEvent = Event.gaxis;
568     Объявляет — FGamepadKeyNames::Type Axis = FGamepadKeyNames::Invalid;
569     Объявляет — float AxisValue = ShortToNormalFloat(caxisEvent.value);
571     Если (!ControllerStates.Contains(caxisEvent.which))
573       Выходит из ближайшего цикла или switch — break;
576     Объявляет — SDLControllerState &ControllerState = ControllerStates[caxisEvent.which];
577     Объявляет — FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(ControllerState.DeviceId);
579     Выбор ветви — switch (caxisEvent.axis)
581       Ветка SDL_GAMEPAD_AXIS_LEFTX
582         Записывает в Axis значение FGamepadKeyNames::LeftAnalogX
583         Если (caxisEvent.value > GAMECONTROLLER_LEFT_THUMB_DEADZONE)
585           Если (!ControllerState.AnalogOverThreshold[0])
587             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::LeftStickRight, UserId, ControllerState.DeviceId, false)
588             Записывает в ControllerState.AnalogOverThreshold[0] значение true
591         Иначе
591           Если (ControllerState.AnalogOverThreshold[0])
593             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::LeftStickRight, UserId, ControllerState.DeviceId, false)
594             Записывает в ControllerState.AnalogOverThreshold[0] значение false
596         Если (caxisEvent.value < -GAMECONTROLLER_LEFT_THUMB_DEADZONE)
598           Если (!ControllerState.AnalogOverThreshold[1])
600             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::LeftStickLeft, UserId, ControllerState.DeviceId, false)
601             Записывает в ControllerState.AnalogOverThreshold[1] значение true
604         Иначе
604           Если (ControllerState.AnalogOverThreshold[1])
606             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::LeftStickLeft, UserId, ControllerState.DeviceId, false)
607             Записывает в ControllerState.AnalogOverThreshold[1] значение false
609         Выходит из ближайшего цикла или switch — break;
610       Ветка SDL_GAMEPAD_AXIS_LEFTY
611         Записывает в Axis значение FGamepadKeyNames::LeftAnalogY
612         Обновляет AxisValue операцией *= с -1
613         Если (caxisEvent.value > GAMECONTROLLER_LEFT_THUMB_DEADZONE)
615           Если (!ControllerState.AnalogOverThreshold[2])
617             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::LeftStickDown, UserId, ControllerState.DeviceId, false)
618             Записывает в ControllerState.AnalogOverThreshold[2] значение true
621         Иначе
621           Если (ControllerState.AnalogOverThreshold[2])
623             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::LeftStickDown, UserId, ControllerState.DeviceId, false)
624             Записывает в ControllerState.AnalogOverThreshold[2] значение false
626         Если (caxisEvent.value < -GAMECONTROLLER_LEFT_THUMB_DEADZONE)
628           Если (!ControllerState.AnalogOverThreshold[3])
630             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::LeftStickUp, UserId, ControllerState.DeviceId, false)
631             Записывает в ControllerState.AnalogOverThreshold[3] значение true
634         Иначе
634           Если (ControllerState.AnalogOverThreshold[3])
636             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::LeftStickUp, UserId, ControllerState.DeviceId, false)
637             Записывает в ControllerState.AnalogOverThreshold[3] значение false
639         Выходит из ближайшего цикла или switch — break;
640       Ветка SDL_GAMEPAD_AXIS_RIGHTX
641         Записывает в Axis значение FGamepadKeyNames::RightAnalogX
642         Если (caxisEvent.value > GAMECONTROLLER_RIGHT_THUMB_DEADZONE)
644           Если (!ControllerState.AnalogOverThreshold[4])
646             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::RightStickRight, UserId, ControllerState.DeviceId, false)
647             Записывает в ControllerState.AnalogOverThreshold[4] значение true
650         Иначе
650           Если (ControllerState.AnalogOverThreshold[4])
652             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::RightStickRight, UserId, ControllerState.DeviceId, false)
653             Записывает в ControllerState.AnalogOverThreshold[4] значение false
655         Если (caxisEvent.value < -GAMECONTROLLER_RIGHT_THUMB_DEADZONE)
657           Если (!ControllerState.AnalogOverThreshold[5])
659             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::RightStickLeft, UserId, ControllerState.DeviceId, false)
660             Записывает в ControllerState.AnalogOverThreshold[5] значение true
663         Иначе
663           Если (ControllerState.AnalogOverThreshold[5])
665             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::RightStickLeft, UserId, ControllerState.DeviceId, false)
666             Записывает в ControllerState.AnalogOverThreshold[5] значение false
668         Выходит из ближайшего цикла или switch — break;
669       Ветка SDL_GAMEPAD_AXIS_RIGHTY
670         Записывает в Axis значение FGamepadKeyNames::RightAnalogY
671         Обновляет AxisValue операцией *= с -1
672         Если (caxisEvent.value > GAMECONTROLLER_RIGHT_THUMB_DEADZONE)
674           Если (!ControllerState.AnalogOverThreshold[6])
676             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::RightStickDown, UserId, ControllerState.DeviceId, false)
677             Записывает в ControllerState.AnalogOverThreshold[6] значение true
680         Иначе
680           Если (ControllerState.AnalogOverThreshold[6])
682             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::RightStickDown, UserId, ControllerState.DeviceId, false)
683             Записывает в ControllerState.AnalogOverThreshold[6] значение false
685         Если (caxisEvent.value < -GAMECONTROLLER_RIGHT_THUMB_DEADZONE)
687           Если (!ControllerState.AnalogOverThreshold[7])
689             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::RightStickUp, UserId, ControllerState.DeviceId, false)
690             Записывает в ControllerState.AnalogOverThreshold[7] значение true
693         Иначе
693           Если (ControllerState.AnalogOverThreshold[7])
695             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::RightStickUp, UserId, ControllerState.DeviceId, false)
696             Записывает в ControllerState.AnalogOverThreshold[7] значение false
698         Выходит из ближайшего цикла или switch — break;
699       Ветка SDL_GAMEPAD_AXIS_LEFT_TRIGGER
700         Записывает в Axis значение FGamepadKeyNames::LeftTriggerAnalog
701         Если (caxisEvent.value > GAMECONTROLLER_TRIGGER_THRESHOLD)
703           Если (!ControllerState.AnalogOverThreshold[8])
705             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::LeftTriggerThreshold, UserId, ControllerState.DeviceId, false)
706             Записывает в ControllerState.AnalogOverThreshold[8] значение true
709         Иначе
709           Если (ControllerState.AnalogOverThreshold[8])
711             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::LeftTriggerThreshold, UserId, ControllerState.DeviceId, false)
712             Записывает в ControllerState.AnalogOverThreshold[8] значение false
714         Выходит из ближайшего цикла или switch — break;
715       Ветка SDL_GAMEPAD_AXIS_RIGHT_TRIGGER
716         Записывает в Axis значение FGamepadKeyNames::RightTriggerAnalog
717         Если (caxisEvent.value > GAMECONTROLLER_TRIGGER_THRESHOLD)
719           Если (!ControllerState.AnalogOverThreshold[9])
721             Вызывает MessageHandler->OnControllerButtonPressed(FGamepadKeyNames::RightTriggerThreshold, UserId, ControllerState.DeviceId, false)
722             Записывает в ControllerState.AnalogOverThreshold[9] значение true
725         Иначе
725           Если (ControllerState.AnalogOverThreshold[9])
727             Вызывает MessageHandler->OnControllerButtonReleased(FGamepadKeyNames::RightTriggerThreshold, UserId, ControllerState.DeviceId, false)
728             Записывает в ControllerState.AnalogOverThreshold[9] значение false
730         Выходит из ближайшего цикла или switch — break;
731       Ветка default
732         Выходит из ближайшего цикла или switch — break;
735     Если (Axis != FGamepadKeyNames::Invalid)
737       Объявляет — float & ExistingAxisEventValue = ControllerState.AxisEvents.FindOrAdd(Axis);
738       Записывает в ExistingAxisEventValue значение AxisValue
741     Выходит из ближайшего цикла или switch — break;
742   Ветка SDL_EVENT_GAMEPAD_BUTTON_DOWN
743   Ветка SDL_EVENT_GAMEPAD_BUTTON_UP
745     Объявляет — SDL_GamepadButtonEvent cbuttonEvent = Event.gbutton;
746     Объявляет — FGamepadKeyNames::Type Button = FGamepadKeyNames::Invalid;
748     Если (!ControllerStates.Contains(cbuttonEvent.which))
750       Выходит из ближайшего цикла или switch — break;
753     Выбор ветви — switch (cbuttonEvent.button)
755       Ветка SDL_GAMEPAD_BUTTON_SOUTH
756         Записывает в Button значение FGamepadKeyNames::FaceButtonBottom
757         Выходит из ближайшего цикла или switch — break;
758       Ветка SDL_GAMEPAD_BUTTON_EAST
759         Записывает в Button значение FGamepadKeyNames::FaceButtonRight
760         Выходит из ближайшего цикла или switch — break;
761       Ветка SDL_GAMEPAD_BUTTON_WEST
762         Записывает в Button значение FGamepadKeyNames::FaceButtonLeft
763         Выходит из ближайшего цикла или switch — break;
764       Ветка SDL_GAMEPAD_BUTTON_NORTH
765         Записывает в Button значение FGamepadKeyNames::FaceButtonTop
766         Выходит из ближайшего цикла или switch — break;
767       Ветка SDL_GAMEPAD_BUTTON_BACK
768         Записывает в Button значение FGamepadKeyNames::SpecialLeft
769         Выходит из ближайшего цикла или switch — break;
770       Ветка SDL_GAMEPAD_BUTTON_START
771         Записывает в Button значение FGamepadKeyNames::SpecialRight
772         Выходит из ближайшего цикла или switch — break;
773       Ветка SDL_GAMEPAD_BUTTON_LEFT_STICK
774         Записывает в Button значение FGamepadKeyNames::LeftThumb
775         Выходит из ближайшего цикла или switch — break;
776       Ветка SDL_GAMEPAD_BUTTON_RIGHT_STICK
777         Записывает в Button значение FGamepadKeyNames::RightThumb
778         Выходит из ближайшего цикла или switch — break;
779       Ветка SDL_GAMEPAD_BUTTON_LEFT_SHOULDER
780         Записывает в Button значение FGamepadKeyNames::LeftShoulder
781         Выходит из ближайшего цикла или switch — break;
782       Ветка SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER
783         Записывает в Button значение FGamepadKeyNames::RightShoulder
784         Выходит из ближайшего цикла или switch — break;
785       Ветка SDL_GAMEPAD_BUTTON_DPAD_UP
786         Записывает в Button значение FGamepadKeyNames::DPadUp
787         Выходит из ближайшего цикла или switch — break;
788       Ветка SDL_GAMEPAD_BUTTON_DPAD_DOWN
789         Записывает в Button значение FGamepadKeyNames::DPadDown
790         Выходит из ближайшего цикла или switch — break;
791       Ветка SDL_GAMEPAD_BUTTON_DPAD_LEFT
792         Записывает в Button значение FGamepadKeyNames::DPadLeft
793         Выходит из ближайшего цикла или switch — break;
794       Ветка SDL_GAMEPAD_BUTTON_DPAD_RIGHT
795         Записывает в Button значение FGamepadKeyNames::DPadRight
796         Выходит из ближайшего цикла или switch — break;
797       Ветка default
798         Выходит из ближайшего цикла или switch — break;
801     Если (Button != FGamepadKeyNames::Invalid)
803       Объявляет — FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(ControllerStates[cbuttonEvent.which].DeviceId);
805       Если (cbuttonEvent.type == SDL_EVENT_GAMEPAD_BUTTON_DOWN)
807         Вызывает MessageHandler->OnControllerButtonPressed(Button, UserId, ControllerStates[cbuttonEvent.which].DeviceId, false)
809       Иначе
811         Вызывает MessageHandler->OnControllerButtonReleased(Button, UserId, ControllerStates[cbuttonEvent.which].DeviceId, false)
815     Выходит из ближайшего цикла или switch — break;
817   Ветка SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED
819     Объявляет — int NewWidth = Event.window.data1;
820     Объявляет — int NewHeight = Event.window.data2;
822     Вызывает MessageHandler->OnSizeChanged( CurrentEventWindow.ToSharedRef(), NewWidth, NewHeight, // bWasMinimized false )
830     Выходит из ближайшего цикла или switch — break;
832   Ветка SDL_EVENT_WINDOW_RESIZED
834     Вызывает MessageHandler->OnResizingWindow( CurrentEventWindow.ToSharedRef() )
836     Выходит из ближайшего цикла или switch — break;
838   Ветка SDL_EVENT_WINDOW_CLOSE_REQUESTED
840     Вызывает MessageHandler->OnWindowClose( CurrentEventWindow.ToSharedRef() )
842     Выходит из ближайшего цикла или switch — break;
844   Ветка SDL_EVENT_WINDOW_SHOWN
850     Если (!bActivateApp && !CurrentEventWindow->IsTooltipWindow())
852       Вызывает ActivateApplication()
857     Если (CurrentlyActiveWindow != CurrentEventWindow)
859       Вызывает ActivateWindow(CurrentEventWindow)
863     Если (CurrentEventWindow->IsFocusWhenFirstShown())
867       Объявляет — bool bActivate = SDL_GetHintBoolean(SDL_HINT_WINDOW_ACTIVATE_WHEN_RAISED, true);
868       Вызывает SDL_SetHint(SDL_HINT_WINDOW_ACTIVATE_WHEN_RAISED, "0")
869       Вызывает SDL_RaiseWindow(CurrentEventWindow->GetHWnd())
870       Вызывает SDL_SetHint(SDL_HINT_WINDOW_ACTIVATE_WHEN_RAISED, bActivate ? "1" : "0")
873     Выходит из ближайшего цикла или switch — break;
875   Ветка SDL_EVENT_WINDOW_MOVED
879     Объявляет — int32 ClientScreenX = MaskAwayHigherBits(Event.window.data1);
880     Объявляет — int32 ClientScreenY = MaskAwayHigherBits(Event.window.data2);
884     Объявляет — const SDL_WindowFlags MovedFlags = SDL_GetWindowFlags(CurrentEventWindow->GetHWnd());
885     Если (MovedFlags & (SDL_WINDOW_POPUP_MENU | SDL_WINDOW_TOOLTIP))
887       Объявляет — SDL_HWindow Parent = SDL_GetWindowParent(CurrentEventWindow->GetHWnd());
888       Если (Parent)
890         Объявляет — int32 ParentScreenX = 0;
891         Объявляет — int32 ParentScreenY = 0;
892         Вызывает GetWindowScreenPosition(Parent, ParentScreenX, ParentScreenY)
893         Обновляет ClientScreenX операцией += с ParentScreenX
894         Обновляет ClientScreenY операцией += с ParentScreenY
898     Объявляет — int32 BorderSizeX, BorderSizeY;
899     Вызывает CurrentEventWindow->GetNativeBordersSize(BorderSizeX, BorderSizeY)
900     Обновляет ClientScreenX операцией += с BorderSizeX
901     Обновляет ClientScreenY операцией += с BorderSizeY
903     Вызывает UE_LOGF(LogLinuxWindow, VeryVerbose, "WINDOW_MOVED wid=%u event_xy=(%d,%d) screen_xy=(%d,%d)", SDL_GetWindowID(CurrentEventWindow->GetHWnd()), MaskAwayHigherBits(Event.window.data1), MaskAwayHigherBits(Event.window.data2), ClientScreenX, ClientScreenY)
910     Вызывает MessageHandler->OnMovedWindow(CurrentEventWindow.ToSharedRef(), ClientScreenX, ClientScreenY)
912     Если (bFirstFrameOfWindowMove)
914       Записывает в bFirstFrameOfWindowMove значение false
916       Если (NotificationWindows.Num() > 0)
918         Вызывает RaiseNotificationWindows(CurrentEventWindow)
923     Объявляет — FLinuxCursor *LinuxCursor = static_cast<FLinuxCursor*>(Cursor.Get());
924     Вызывает LinuxCursor->InvalidateCaches()
926     Выходит из ближайшего цикла или switch — break;
928   Ветка SDL_EVENT_WINDOW_MAXIMIZED
930     Вызывает MessageHandler->OnWindowAction(CurrentEventWindow.ToSharedRef(), EWindowAction::Maximize)
931     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "Window: '%d' got maximized", CurrentEventWindow->GetID())
933     Если (NotificationWindows.Num() > 0)
935       Вызывает RaiseNotificationWindows(CurrentEventWindow)
938     Выходит из ближайшего цикла или switch — break;
940   Ветка SDL_EVENT_WINDOW_RESTORED
942     Вызывает MessageHandler->OnWindowAction(CurrentEventWindow.ToSharedRef(), EWindowAction::Restore)
943     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "Window: '%d' got restored", CurrentEventWindow->GetID())
945     Если (NotificationWindows.Num() > 0)
947       Вызывает RaiseNotificationWindows(CurrentEventWindow)
950     Выходит из ближайшего цикла или switch — break;
952   Ветка SDL_EVENT_WINDOW_MOUSE_ENTER
954     Если (CurrentEventWindow.IsValid())
956       Вызывает MessageHandler->OnCursorSet()
961       Если (!CurrentEventWindow->IsTooltipWindow())
963         Записывает в CurrentUnderCursorWindow значение CurrentEventWindow
964         Записывает в bInsideOwnWindow значение true
967       Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Entered one of application windows. Cursor under Window: '%d'%hs", CurrentEventWindow->GetID(), CurrentEventWindow->IsTooltipWindow() ? " (tooltip -- cache not updated)" : "")
972     Выходит из ближайшего цикла или switch — break;
974   Ветка SDL_EVENT_WINDOW_MOUSE_LEAVE
976     Если (CurrentEventWindow.IsValid())
978       Если (GetCapture() != nullptr)
980         Вызывает UpdateMouseCaptureWindow((SDL_HWindow)GetCapture())
986       Если (CurrentEventWindow->IsTooltipWindow())
988         Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Left tooltip Window '%d'. Cache not touched.", CurrentEventWindow->GetID())
989         Выходит из ближайшего цикла или switch — break;
992       Объявляет — SDL_Window* const SDLFocusWindow = SDL_GetMouseFocus();
993       Если (SDLFocusWindow != nullptr)
995         Объявляет — TSharedPtr<FLinuxWindow> FocusedLinuxWindow = FindWindowBySDLWindow(SDLFocusWindow);
996         Если (FocusedLinuxWindow.IsValid() && !FocusedLinuxWindow->IsTooltipWindow())
998           Записывает в CurrentUnderCursorWindow значение FocusedLinuxWindow
999           Записывает в bInsideOwnWindow значение true
1000           Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Left Window '%d' but pointer is still inside Window '%d'. Keeping under-cursor cache.", CurrentEventWindow->GetID(), FocusedLinuxWindow->GetID())
1002           Выходит из ближайшего цикла или switch — break;
1006       Записывает в CurrentUnderCursorWindow значение nullptr
1007       Записывает в bInsideOwnWindow значение false
1008       Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Left an application window we were hovering above.")
1011     Выходит из ближайшего цикла или switch — break;
1013   Ветка SDL_EVENT_WINDOW_HIT_TEST
1015     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "SDL_EVENT_WINDOW_HIT_TEST received")
1028     Объявляет — const uint64 HitTestEventTimeNS = Event.window.timestamp;
1029     Объявляет — static constexpr uint64 HitTestDedupWindowNS = 50ULL * 1000000ULL;
1030     Если (LastHitTestTimestampNS != 0 && (HitTestEventTimeNS - LastHitTestTimestampNS) < HitTestDedupWindowNS)
1032       Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "  ignoring duplicate HIT_TEST within %llu ns of previous", static_cast<unsigned long long>(HitTestEventTimeNS - LastHitTestTimestampNS))
1033       Выходит из ближайшего цикла или switch — break;
1035     Записывает в LastHitTestTimestampNS значение HitTestEventTimeNS
1039     Если (!bActivateApp && !CurrentEventWindow->IsTooltipWindow())
1041       Вызывает ActivateApplication()
1046     Если (CurrentlyActiveWindow != CurrentEventWindow)
1048       Вызывает ActivateWindow(CurrentEventWindow)
1052     Если (CurrentEventWindow.IsValid())
1054       Вызывает SDL_RaiseWindow(CurrentEventWindow->GetHWnd())
1057     Если (NotificationWindows.Num() > 0)
1059       Вызывает RaiseNotificationWindows(CurrentEventWindow)
1062     Записывает в bFirstFrameOfWindowMove значение true
1068     Объявляет — uint64 EventTimeNS;
1069     Объявляет — float MouseX;
1070     Объявляет — float MouseY;
1073     Объявляет — const SDL_WindowEvent &WindowEvent = Event.window;
1074     Записывает в EventTimeNS значение WindowEvent.timestamp
1076     Вызывает SDL_GetGlobalMouseState(&MouseX, &MouseY)
1078     Если (LastTitleBarClickTimestampNS > 0 && LastTitleBarClickWindow.IsValid() && LastTitleBarClickWindow == CurrentEventWindow && ((EventTimeNS - LastTitleBarClickTimestampNS) <= (GetSDLDoubleClickTime() * 1000000ULL)) && (FMath::Abs(MouseX - LastTitleBarClickX) <= (float)GetSDLDoubleClickRadius()) && (FMath::Abs(MouseY - LastTitleBarClickY) <= (float)GetSDLDoubleClickRadius()))
1085       Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "MOUSE Double Click on Titlebar X:%f Y:%f", MouseX, MouseY)
1086       Если (CurrentEventWindow->IsMaximized())
1088         Вызывает CurrentEventWindow->Restore()
1090       Иначе
1092         Вызывает CurrentEventWindow->Maximize()
1095       Записывает в LastTitleBarClickTimestampNS значение 0
1096       Записывает в LastTitleBarClickWindow значение nullptr
1098     Иначе
1101       Записывает в LastTitleBarClickTimestampNS значение EventTimeNS
1102       Записывает в LastTitleBarClickX значение MouseX
1103       Записывает в LastTitleBarClickY значение MouseY
1104       Записывает в LastTitleBarClickWindow значение CurrentEventWindow
1107     Выходит из ближайшего цикла или switch — break;
1109   Ветка SDL_EVENT_WINDOW_FOCUS_GAINED
1111     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "WM_SETFOCUS                                 : %d", CurrentEventWindow->GetID())
1113     Записывает в CurrentFocusWindow значение CurrentEventWindow
1115     Если (NotificationWindows.Num() > 0)
1117       Вызывает RaiseNotificationWindows(CurrentEventWindow)
1121     Записывает в FocusOutDeactivationTime значение 0.0
1123     Выходит из ближайшего цикла или switch — break;
1125   Ветка SDL_EVENT_WINDOW_FOCUS_LOST
1127     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "WM_KILLFOCUS                                : %d", CurrentEventWindow->GetID())
1133     Если (CurrentFocusWindow == CurrentEventWindow)
1136       Если (bActivateApp)
1138         Записывает в FocusOutDeactivationTime значение FPlatformTime::Seconds() + DeactivationThreadshold
1141     Записывает в CurrentFocusWindow значение nullptr
1143     Выходит из ближайшего цикла или switch — break;
1145   Ветка SDL_EVENT_WINDOW_HIDDEN
1146   Ветка SDL_EVENT_WINDOW_EXPOSED
1147   Ветка SDL_EVENT_WINDOW_MINIMIZED
1148     Выходит из ближайшего цикла или switch — break;
1150   Ветка SDL_EVENT_DROP_BEGIN
1152     Вызывает check(DragAndDropQueue.Num() == 0)
1153     Вызывает check(DragAndDropTextQueue.Num() == 0)
1155     Выходит из ближайшего цикла или switch — break;
1157   Ветка SDL_EVENT_DROP_FILE
1159     Объявляет — FString tmp = StringUtility::UnescapeURI(UTF8_TO_TCHAR(Event.drop.data));
1160     Вызывает DragAndDropQueue.Add(tmp)
1161     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "File dropped: %ls", *tmp)
1163     Выходит из ближайшего цикла или switch — break;
1165   Ветка SDL_EVENT_DROP_TEXT
1167     Объявляет — FString tmp = UTF8_TO_TCHAR(Event.drop.data);
1168     Вызывает DragAndDropTextQueue.Add(tmp)
1169     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "Text dropped: %ls", *tmp)
1171     Выходит из ближайшего цикла или switch — break;
1173   Ветка SDL_EVENT_DROP_COMPLETE
1175     Если (DragAndDropQueue.Num() > 0)
1177       Вызывает MessageHandler->OnDragEnterFiles(CurrentEventWindow.ToSharedRef(), DragAndDropQueue)
1178       Вызывает MessageHandler->OnDragDrop(CurrentEventWindow.ToSharedRef())
1179       Вызывает DragAndDropQueue.Empty()
1182     Если (DragAndDropTextQueue.Num() > 0)
1184       Перебор — for (const auto & Text : DragAndDropTextQueue)
1186         Вызывает MessageHandler->OnDragEnterText(CurrentEventWindow.ToSharedRef(), Text)
1187         Вызывает MessageHandler->OnDragDrop(CurrentEventWindow.ToSharedRef())
1189       Вызывает DragAndDropTextQueue.Empty()
1191     Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "DragAndDrop finished for Window              : %d", CurrentEventWindow->GetID())
1193     Выходит из ближайшего цикла или switch — break;
1195   Ветка SDL_EVENT_FINGER_DOWN
1197     Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Finger %llu is down at (%f, %f)", Event.tfinger.fingerID, Event.tfinger.x, Event.tfinger.y)
1200     Если (LIKELY(!bWindowlessEvent))
1203       Объявляет — uint64 FingerId = static_cast<uint64>(Event.tfinger.fingerID);
1205       Объявляет — FTouchContext* TouchContext = Touches.Find(FingerId);
1206       Если (UNLIKELY(Touches.Find(FingerId) != nullptr))
1208         Записывает в TouchIds[TouchContext->TouchIndex] значение TOptional<uint64>()
1209         Вызывает Touches.Remove(FingerId)
1210         Вызывает UE_LOGF(LogLinuxWindow, Warning, "Received another SDL_FINGERDOWN for finger %llu which was already down.", FingerId)
1213       Объявляет — FTouchContext NewTouch;
1214       Записывает в NewTouch.TouchIndex значение GetFirstFreeTouchId()
1215       Записывает в NewTouch.Location значение GetTouchEventLocation(NativeWindow, Event)
1216       Записывает в NewTouch.DeviceId значение Event.tfinger.touchID
1217       Вызывает Touches.Add(FingerId, NewTouch)
1218       Записывает в TouchIds[NewTouch.TouchIndex] значение TOptional<uint64>(FingerId)
1220       Вызывает UE_LOGF(LogLinuxWindow, Verbose, "OnTouchStarted at (%f, %f), finger %lld (system touch id %u)", NewTouch.Location.X, NewTouch.Location.Y, FingerId, NewTouch.TouchIndex)
1221       Вызывает MessageHandler->OnTouchStarted(CurrentEventWindow, NewTouch.Location, 1.0f, NewTouch.TouchIndex, 0)
1223     Иначе
1225       Вызывает UE_LOGF(LogLinuxWindow, Warning, "Ignoring touch event SDL_FINGERDOWN (finger: %llu, x=%f, y=%f) that doesn't have a window associated with it", Event.tfinger.fingerID, Event.tfinger.x, Event.tfinger.y)
1229     Выходит из ближайшего цикла или switch — break;
1230   Ветка SDL_EVENT_FINGER_UP
1232     Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Finger %llu is up at (%f, %f)", Event.tfinger.fingerID, Event.tfinger.x, Event.tfinger.y)
1235     Если (LIKELY(!bWindowlessEvent))
1237       Объявляет — uint64 FingerId = static_cast<uint64>(Event.tfinger.fingerID);
1238       Объявляет — FTouchContext* TouchContext = Touches.Find(FingerId);
1239       Если (UNLIKELY(TouchContext == nullptr))
1241         Вызывает UE_LOGF(LogLinuxWindow, Warning, "Received SDL_FINGERUP for finger %llu which was already up.", FingerId)
1244       Иначе
1246         Записывает в TouchContext->Location значение GetTouchEventLocation(NativeWindow, Event)
1249         Вызывает UE_LOGF(LogLinuxWindow, Verbose, "OnTouchEnded at (%f, %f), finger %lld (system touch id %u)", TouchContext->Location.X, TouchContext->Location.Y, FingerId, TouchContext->TouchIndex)
1250         Вызывает MessageHandler->OnTouchEnded(TouchContext->Location, TouchContext->TouchIndex, 0)
1253         Записывает в TouchIds[TouchContext->TouchIndex] значение TOptional<uint64>()
1254         Вызывает Touches.Remove(FingerId)
1257     Иначе
1259       Вызывает UE_LOGF(LogLinuxWindow, Warning, "Ignoring touch event SDL_FINGERUP (finger: %llu, x=%f, y=%f) that doesn't have a window associated with it", Event.tfinger.fingerID, Event.tfinger.x, Event.tfinger.y)
1263     Выходит из ближайшего цикла или switch — break;
1264   Ветка SDL_EVENT_FINGER_MOTION
1267     Если (LIKELY(!bWindowlessEvent))
1269       Объявляет — uint64 FingerId = static_cast<uint64>(Event.tfinger.fingerID);
1270       Объявляет — FTouchContext* TouchContext = Touches.Find(FingerId);
1271       Если (UNLIKELY(TouchContext == nullptr))
1273         Вызывает UE_LOGF(LogLinuxWindow, Warning, "Received SDL_FINGERMOTION for finger %llu which was not down.", FingerId)
1276       Иначе
1279         Объявляет — FVector2D Location = GetTouchEventLocation(NativeWindow, Event);
1280         Если (LIKELY((Location - TouchContext->Location).IsNearlyZero() == false))
1282           Записывает в TouchContext->Location значение Location
1283           Вызывает UE_LOGF(LogLinuxWindow, Verbose, "OnTouchMoved at (%f, %f), finger %d (system touch id %llu)", TouchContext->Location.X, TouchContext->Location.Y, TouchContext->TouchIndex, FingerId)
1284           Вызывает MessageHandler->OnTouchMoved(TouchContext->Location, 1.0f, TouchContext->TouchIndex, 0)
1288     Иначе
1290       Вызывает UE_LOGF(LogLinuxWindow, Warning, "Ignoring touch event SDL_FINGERMOTION (finger: %llu, x=%f, y=%f) that doesn't have a window associated with it", Event.tfinger.fingerID, Event.tfinger.x, Event.tfinger.y)
1294     Выходит из ближайшего цикла или switch — break;
1296   Ветка SDL_EVENT_QUIT
1300     Вызывает UE_LOGF(LogLinuxWindow, Warning, "Received SDL_EVENT_QUIT, requesting engine exit.")
1301     Вызывает FLinuxPlatformMisc::RequestExitWithStatus(true, 0)
1303     Выходит из ближайшего цикла или switch — break;
1305   Ветка default
1306     Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Received unknown SDL event type=%d", Event.type)
1307     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170779"></a>

## FLinuxApplication::CheckIfApplicatioNeedsDeactivation

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1311 · function

```
void FLinuxApplication::CheckIfApplicatioNeedsDeactivation()
```

AST · строки 1311–1334

```
1314 Если (!FMath::IsNearlyZero(FocusOutDeactivationTime))
1317   Если (FocusOutDeactivationTime > FPlatformTime::Seconds())
1319     Завершает вызов без значения
1323   Иначе
1323     Если (!CurrentFocusWindow.IsValid() && !bIsDragWindowButtonPressed)
1325       Вызывает DeactivateApplication()
1327       Записывает в FocusOutDeactivationTime значение 0.0
1329     Иначе
1331       Записывает в FocusOutDeactivationTime значение 0.0
```

<a id="sym-1170780"></a>

## FLinuxApplication::GetFirstFreeTouchId

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1336 · function

```
int FLinuxApplication::GetFirstFreeTouchId()
```

AST · строки 1336–1347

```
1338 Цикл — for (int i = 0; i < TouchIds.Num(); i++)
1340   Если (TouchIds[i].IsSet() == false)
1342     Возвращает i
1346 Возвращает TouchIds.Add(TOptional<uint64>())
```

<a id="sym-1170781"></a>

## FLinuxApplication::GetTouchEventLocation

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1349 · function

```
FVector2D FLinuxApplication::GetTouchEventLocation(SDL_HWindow NativeWindow,SDL_Event TouchEvent)
```

AST · строки 1349–1357

```
1351 Вызывает checkf(TouchEvent.type == SDL_EVENT_FINGER_DOWN || TouchEvent.type == SDL_EVENT_FINGER_UP || TouchEvent.type == SDL_EVENT_FINGER_MOTION, TEXT("Wrong touch event."))
1353 Объявляет — FWindowProperties Props;
1354 Вызывает GetWindowPropertiesInEventLoop(NativeWindow, Props)
1356 Возвращает FVector2D(Props.Location.X + Props.Size.X * TouchEvent.tfinger.x, Props.Location.Y + Props.Size.Y * TouchEvent.tfinger.y)
```

<a id="sym-1170782"></a>

## FLinuxApplication::WindowHitTest

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1359 · function

```
EWindowZone::Type FLinuxApplication::WindowHitTest(const TSharedPtr<FLinuxWindow> & Window,int x,int y)
```

AST · строки 1359–1362

```
1361 Возвращает MessageHandler->GetWindowZoneForPoint(Window.ToSharedRef(), x, y)
```

<a id="sym-1170783"></a>

## FLinuxApplication::ProcessDeferredEvents

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1364 · function

```
void FLinuxApplication::ProcessDeferredEvents(const float TimeDelta)
```

AST · строки 1364–1377

```
1368 Объявляет — SDL_HWindow NativeWindow = NULL;
1370 Объявляет — TArray< SDL_Event > Events( PendingEvents );
1371 Вызывает PendingEvents.Empty()
1373 Цикл — for( int32 Index = 0; Index < Events.Num(); ++Index )
1375   Вызывает ProcessDeferredMessage( Events[Index] )
```

<a id="sym-1170784"></a>

## FLinuxApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1379 · function

```
void FLinuxApplication::PollGameDeviceState(const float TimeDelta)
```

AST · строки 1379–1420

```
1381 Объявляет — IPlatformInputDeviceMapper& Mapper = IPlatformInputDeviceMapper::Get();
1382 Цикл — for(auto ControllerIt = ControllerStates.CreateIterator(); ControllerIt; ++ControllerIt)
1384   Цикл — for(auto Event = ControllerIt.Value().AxisEvents.CreateConstIterator(); Event; ++Event)
1386     Объявляет — FPlatformUserId UserId = Mapper.GetUserForInputDevice(ControllerIt.Value().DeviceId);
1387     Вызывает MessageHandler->OnControllerAnalog(Event.Key(), UserId, ControllerIt.Value().DeviceId, Event.Value())
1389   Вызывает ControllerIt.Value().AxisEvents.Empty()
1391   Вызывает ControllerIt.Value().UpdateHapticEffect()
1394 Если (!bHasLoadedInputPlugins)
1397   Объявляет — TArray<IInputDeviceModule*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<IInputDeviceModule>(IInputDeviceModule::GetModularFeatureName());
1398   Цикл — for (auto InputPluginIt = PluginImplementations.CreateIterator(); InputPluginIt; ++InputPluginIt)
1400     Объявляет — TSharedPtr<IInputDevice> Device = (*InputPluginIt)->CreateInputDevice(MessageHandler);
1401     Если (Device.IsValid())
1403       Вызывает UE_LOGF(LogInit, Log, "Adding external input plugin.")
1404       Вызывает ExternalInputDevices.Add(MoveTemp(Device))
1409   Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FLinuxApplication::OnInputDeviceModuleRegistered)
1411   Записывает в bHasLoadedInputPlugins значение true
1415 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
1417   Вызывает (*DeviceIt)->Tick(TimeDelta)
1418   Вызывает (*DeviceIt)->SendControllerEvents()
```

<a id="sym-1170785"></a>

## FLinuxApplication::FindEventWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1422 · function

```
TSharedPtr<FLinuxWindow> FLinuxApplication::FindEventWindow(SDL_Event * Event,bool & bOutWindowlessEvent)
```

AST · строки 1422–1489

```
1424 Объявляет — uint32 WindowID = 0;
1425 Записывает в bOutWindowlessEvent значение false
1427 Если (Event->type >= SDL_EVENT_WINDOW_FIRST && Event->type <= SDL_EVENT_WINDOW_LAST)
1429   Записывает в WindowID значение Event->window.windowID
1431 Иначе
1431   Выбор ветви — switch (Event->type)
1433     Ветка SDL_EVENT_TEXT_INPUT
1434       Записывает в WindowID значение Event->text.windowID
1435       Выходит из ближайшего цикла или switch — break;
1436     Ветка SDL_EVENT_TEXT_EDITING
1437       Записывает в WindowID значение Event->edit.windowID
1438       Выходит из ближайшего цикла или switch — break;
1439     Ветка SDL_EVENT_KEY_DOWN
1440     Ветка SDL_EVENT_KEY_UP
1441       Записывает в WindowID значение Event->key.windowID
1442       Выходит из ближайшего цикла или switch — break;
1443     Ветка SDL_EVENT_MOUSE_MOTION
1444       Записывает в WindowID значение Event->motion.windowID
1445       Выходит из ближайшего цикла или switch — break;
1446     Ветка SDL_EVENT_MOUSE_BUTTON_DOWN
1447     Ветка SDL_EVENT_MOUSE_BUTTON_UP
1448       Записывает в WindowID значение Event->button.windowID
1449       Выходит из ближайшего цикла или switch — break;
1450     Ветка SDL_EVENT_MOUSE_WHEEL
1451       Записывает в WindowID значение Event->wheel.windowID
1452       Выходит из ближайшего цикла или switch — break;
1453     Ветка SDL_EVENT_DROP_BEGIN
1454     Ветка SDL_EVENT_DROP_FILE
1455     Ветка SDL_EVENT_DROP_TEXT
1456     Ветка SDL_EVENT_DROP_COMPLETE
1457       Записывает в WindowID значение Event->drop.windowID
1458       Выходит из ближайшего цикла или switch — break;
1459     Ветка SDL_EVENT_FINGER_DOWN
1460     Ветка SDL_EVENT_FINGER_UP
1461     Ветка SDL_EVENT_FINGER_MOTION
1464       Если (CurrentFocusWindow.IsValid())
1466         Возвращает CurrentFocusWindow
1468       Иначе
1470         Записывает в bOutWindowlessEvent значение true
1471         Возвращает TSharedPtr<FLinuxWindow>(nullptr)
1473     Ветка default
1474       Записывает в bOutWindowlessEvent значение true
1475       Возвращает TSharedPtr< FLinuxWindow >(nullptr)
1478 Цикл — for (int32 WindowIndex=0; WindowIndex < Windows.Num(); ++WindowIndex)
1480   Объявляет — TSharedRef< FLinuxWindow > Window = Windows[WindowIndex];
1482   Если (SDL_GetWindowID(Window->GetHWnd()) == WindowID)
1484     Возвращает Window
1488 Возвращает TSharedPtr< FLinuxWindow >(nullptr)
```

<a id="sym-1170786"></a>

## FLinuxApplication::RemoveEventWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1491 · function

```
void FLinuxApplication::RemoveEventWindow(SDL_HWindow HWnd)
```

AST · строки 1491–1503

```
1493 Цикл — for (int32 WindowIndex=0; WindowIndex < Windows.Num(); ++WindowIndex)
1495   Объявляет — TSharedRef< FLinuxWindow > Window = Windows[ WindowIndex ];
1497   Если ( Window->GetHWnd() == HWnd )
1499     Вызывает Windows.RemoveAt(WindowIndex)
1500     Завершает вызов без значения
```

<a id="sym-1170787"></a>

## FLinuxApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1505 · function

```
FModifierKeysState FLinuxApplication::GetModifierKeys() const
```

AST · строки 1505–1518

```
1507 Объявляет — SDL_Keymod modifiers = SDL_GetModState();
1509 Объявляет — const bool bIsLeftShiftDown = (modifiers & SDL_KMOD_LSHIFT) != 0;
1510 Объявляет — const bool bIsRightShiftDown = (modifiers & SDL_KMOD_RSHIFT) != 0;
1511 Объявляет — const bool bIsLeftControlDown = (modifiers & SDL_KMOD_LCTRL) != 0;
1512 Объявляет — const bool bIsRightControlDown = (modifiers & SDL_KMOD_RCTRL) != 0;
1513 Объявляет — const bool bIsLeftAltDown = (modifiers & SDL_KMOD_LALT) != 0;
1514 Объявляет — const bool bIsRightAltDown = (modifiers & SDL_KMOD_RALT) != 0;
1515 Объявляет — const bool bAreCapsLocked = (modifiers & SDL_KMOD_CAPS) != 0;
1517 Возвращает FModifierKeysState( bIsLeftShiftDown, bIsRightShiftDown, bIsLeftControlDown, bIsRightControlDown, bIsLeftAltDown, bIsRightAltDown, false, false, bAreCapsLocked )
```

<a id="sym-1170788"></a>

## FLinuxApplication::SetCapture

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1520 · function

```
void FLinuxApplication::SetCapture(const TSharedPtr<FGenericWindow> & InWindow)
```

AST · строки 1520–1524

```
1522 Записывает в bIsMouseCaptureEnabled значение InWindow.IsValid()
1523 Вызывает UpdateMouseCaptureWindow( bIsMouseCaptureEnabled ? ((FLinuxWindow*)InWindow.Get())->GetHWnd() : NULL )
```

<a id="sym-1170789"></a>

## FLinuxApplication::GetCapture

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1526 · function

```
void * FLinuxApplication::GetCapture(void) const
```

AST · строки 1526–1529

```
1528 Возвращает ( bIsMouseCaptureEnabled && MouseCaptureWindow ) ? MouseCaptureWindow : NULL
```

<a id="sym-1170790"></a>

## FLinuxApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1531 · function

```
bool FLinuxApplication::IsGamepadAttached() const
```

AST · строки 1531–1542

```
1533 Перебор — for (const TPair<SDL_JoystickID, SDLControllerState>& ControllerState : ControllerStates)
1535   Если (SDL_GamepadConnected(ControllerState.Value.Controller))
1537     Возвращает true
1541 Возвращает false
```

<a id="sym-1170791"></a>

## FLinuxApplication::UpdateMouseCaptureWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1544 · function

```
void FLinuxApplication::UpdateMouseCaptureWindow(SDL_HWindow TargetWindow)
```

AST · строки 1544–1567

```
1546 Объявляет — const bool bEnable = bIsMouseCaptureEnabled || bIsMouseCursorLocked;
1547 Объявляет — FLinuxCursor *LinuxCursor = static_cast<FLinuxCursor*>(Cursor.Get());
1550 Объявляет — bool bShouldGrab = (IS_PROGRAM != 0 || WITH_ENGINE != 0 || GIsEditor) && !LinuxCursor->IsHidden();
1551 Если (bEnable)
1553   Если (TargetWindow)
1555     Записывает в MouseCaptureWindow значение TargetWindow
1557   Если (bShouldGrab && MouseCaptureWindow)
1559     Вызывает SDL_CaptureMouse(true)
1562 Иначе
1564   Вызывает SDL_CaptureMouse(false)
1565   Записывает в MouseCaptureWindow значение nullptr
```

<a id="sym-1170792"></a>

## FLinuxApplication::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1569 · function

```
void FLinuxApplication::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

AST · строки 1569–1586

```
1571 Объявляет — static const FString EnvValue = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_NORELATIVEMOUSEMODE"));
1572 Объявляет — static const bool bNoRelativeMouseMode = (FParse::Param(FCommandLine::Get(), TEXT("norelativemousemode")) || !EnvValue.IsEmpty());
1574 Вызывает MessageHandler->OnCursorSet()
1575 Записывает в bUsingHighPrecisionMouseInput значение Enable
1577 Если (!bNoRelativeMouseMode)
1579   Если (!InWindow.Get())
1581     Завершает вызов без значения
1584   Вызывает SDL_SetWindowRelativeMouseMode(((FLinuxWindow*)InWindow.Get())->GetHWnd(), Enable)
```

<a id="sym-1170793"></a>

## FLinuxApplication::RefreshDisplayCache

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1588 · function

```
void FLinuxApplication::RefreshDisplayCache()
```

AST · строки 1588–1613

```
1590 Объявляет — const double kCacheLifetime = 5.0;
1592 Объявляет — double CurrentTime = FPlatformTime::Seconds();
1593 Если (CurrentTime - LastTimeCachedDisplays > kCacheLifetime)
1595   Вызывает CachedDisplays.Empty()
1597   Объявляет — int NumDisplays = 0;
1598   Объявляет — SDL_DisplayID* Displays = SDL_GetDisplays(&NumDisplays);
1600   Цикл — for (int DisplayIdx = 0; DisplayIdx < NumDisplays; ++DisplayIdx)
1602     Объявляет — FCachedDisplay Entry;
1603     Записывает в Entry.Id значение Displays[DisplayIdx]
1604     Если (SDL_GetDisplayUsableBounds(Entry.Id, &Entry.UsableBounds))
1606       Вызывает CachedDisplays.Add(Entry)
1609   Вызывает SDL_free(Displays)
1611   Записывает в LastTimeCachedDisplays значение CurrentTime
```

<a id="sym-1170794"></a>

## FLinuxApplication::GetWorkArea

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1615 · function

```
FPlatformRect FLinuxApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

AST · строки 1615–1659

```
1617 Вызывает (const_cast<FLinuxApplication *>(this))->RefreshDisplayCache()
1619 Если (CachedDisplays.Num() <= 0)
1621   Возвращает CurrentWindow
1626 Объявляет — SDL_Rect QueryRect;
1627 Записывает в QueryRect.x значение CurrentWindow.Left
1628 Записывает в QueryRect.y значение CurrentWindow.Top
1629 Записывает в QueryRect.w значение FMath::Max(1, CurrentWindow.Right - CurrentWindow.Left)
1630 Записывает в QueryRect.h значение FMath::Max(1, CurrentWindow.Bottom - CurrentWindow.Top)
1632 Объявляет — SDL_DisplayID PickedId = SDL_GetDisplayForRect(&QueryRect);
1634 Объявляет — const SDL_Rect* PickedUsable = nullptr;
1635 Перебор — for (const FCachedDisplay& Cached : CachedDisplays)
1637   Если (Cached.Id == PickedId)
1639     Записывает в PickedUsable значение &Cached.UsableBounds
1640     Выходит из ближайшего цикла или switch — break;
1643 Если (PickedUsable == nullptr)
1645   Записывает в PickedUsable значение &CachedDisplays[0].UsableBounds
1648 Объявляет — FPlatformRect WorkArea;
1649 Записывает в WorkArea.Left значение PickedUsable->x
1650 Записывает в WorkArea.Top значение PickedUsable->y
1651 Записывает в WorkArea.Right значение PickedUsable->x + PickedUsable->w
1652 Записывает в WorkArea.Bottom значение PickedUsable->y + PickedUsable->h
1654 Вызывает UE_LOGF(LogLinuxWindow, Verbose, "GetWorkArea: input=(L=%d,T=%d,R=%d,B=%d) -> WorkArea=(L=%d,T=%d,R=%d,B=%d)", CurrentWindow.Left, CurrentWindow.Top, CurrentWindow.Right, CurrentWindow.Bottom, WorkArea.Left, WorkArea.Top, WorkArea.Right, WorkArea.Bottom)
1658 Возвращает WorkArea
```

<a id="sym-1170795"></a>

## FDisplayMetrics::RebuildDisplayMetrics

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1661 · function

```
void FDisplayMetrics::RebuildDisplayMetrics(FDisplayMetrics & OutDisplayMetrics)
```

AST · строки 1661–1783

```
1663 Если (FNullPlatformApplicationMisc::IsUsingNullApplication())
1665   Вызывает FNullPlatformDisplayMetrics::RebuildDisplayMetrics(OutDisplayMetrics)
1667 Иначе
1669   Если (LIKELY(FApp::CanEverRender()))
1671     Если (!FLinuxPlatformApplicationMisc::InitSDL())
1673       Вызывает UE_LOGF(LogInit, Warning, "FDisplayMetrics::GetDisplayMetrics: InitSDL() failed, cannot get display metrics")
1677   Объявляет — int NumDisplays = 0;
1678   Объявляет — SDL_DisplayID* Displays = nullptr;
1680   Если (SDL_WasInit(SDL_INIT_VIDEO))
1682     Записывает в Displays значение SDL_GetDisplays(&NumDisplays)
1685   Вызывает OutDisplayMetrics.MonitorInfo.Empty()
1687   Если (NumDisplays <= 0)
1689     Если (IsRunningDedicatedServer())
1692       Записывает в OutDisplayMetrics.PrimaryDisplayWorkAreaRect значение FPlatformRect(0, 0, 0, 0)
1693       Записывает в OutDisplayMetrics.VirtualDisplayRect значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect
1694       Записывает в OutDisplayMetrics.PrimaryDisplayWidth значение 0
1695       Записывает в OutDisplayMetrics.PrimaryDisplayHeight значение 0
1697       Если (Displays)
1699         Вызывает SDL_free(Displays)
1700         Записывает в Displays значение nullptr
1702       Завершает вызов без значения
1704     Иначе
1707       Объявляет — int32 Width = 1920;
1708       Объявляет — int32 Height = 1080;
1710       Объявляет — FMonitorInfo Display;
1711       Записывает в Display.bIsPrimary значение true
1712       Если (FPlatformApplicationMisc::IsHighDPIAwarenessEnabled())
1714         Записывает в Display.DPI значение 96
1716       Записывает в Display.ID значение TEXT("fakedisplay")
1717       Записывает в Display.NativeWidth значение Width
1718       Записывает в Display.NativeHeight значение Height
1719       Записывает в Display.MaxResolution значение FIntPoint(Width, Height)
1720       Записывает в Display.DisplayRect значение FPlatformRect(0, 0, Width, Height)
1721       Записывает в Display.WorkArea значение FPlatformRect(0, 0, Width, Height)
1723       Записывает в OutDisplayMetrics.PrimaryDisplayWorkAreaRect значение Display.WorkArea
1724       Записывает в OutDisplayMetrics.VirtualDisplayRect значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect
1725       Записывает в OutDisplayMetrics.PrimaryDisplayWidth значение Display.NativeWidth
1726       Записывает в OutDisplayMetrics.PrimaryDisplayHeight значение Display.NativeHeight
1727       Вызывает OutDisplayMetrics.MonitorInfo.Add(Display)
1731   Цикл — for (int32 DisplayIdx = 0; DisplayIdx < NumDisplays; ++DisplayIdx)
1733     Объявляет — SDL_Rect DisplayBounds, UsableBounds;
1734     Объявляет — FMonitorInfo Display;
1735     Вызывает SDL_GetDisplayBounds(Displays[DisplayIdx], &DisplayBounds)
1736     Вызывает SDL_GetDisplayUsableBounds(Displays[DisplayIdx], &UsableBounds)
1738     Записывает в Display.Name значение UTF8_TO_TCHAR(SDL_GetDisplayName(Displays[DisplayIdx]))
1739     Записывает в Display.ID значение FString::Printf(TEXT("display%d"), DisplayIdx)
1740     Записывает в Display.NativeWidth значение DisplayBounds.w
1741     Записывает в Display.NativeHeight значение DisplayBounds.h
1742     Записывает в Display.MaxResolution значение FIntPoint(DisplayBounds.w, DisplayBounds.h)
1743     Записывает в Display.DisplayRect значение FPlatformRect(DisplayBounds.x, DisplayBounds.y, DisplayBounds.x + DisplayBounds.w, DisplayBounds.y + DisplayBounds.h)
1744     Записывает в Display.WorkArea значение FPlatformRect(UsableBounds.x, UsableBounds.y, UsableBounds.x + UsableBounds.w, UsableBounds.y + UsableBounds.h)
1745     Записывает в Display.bIsPrimary значение DisplayIdx == 0
1747     Если (FPlatformApplicationMisc::IsHighDPIAwarenessEnabled())
1750       Записывает в Display.DPI значение (int32)(SDL_GetDisplayContentScale(Displays[DisplayIdx]) * 96.0f)
1753     Вызывает OutDisplayMetrics.MonitorInfo.Add(Display)
1755     Если (Display.bIsPrimary)
1757       Записывает в OutDisplayMetrics.PrimaryDisplayWorkAreaRect значение FPlatformRect(UsableBounds.x, UsableBounds.y, UsableBounds.x + UsableBounds.w, UsableBounds.y + UsableBounds.h)
1759       Записывает в OutDisplayMetrics.PrimaryDisplayWidth значение DisplayBounds.w
1760       Записывает в OutDisplayMetrics.PrimaryDisplayHeight значение DisplayBounds.h
1766       Записывает в OutDisplayMetrics.VirtualDisplayRect значение FPlatformRect(DisplayBounds.x, DisplayBounds.y, DisplayBounds.x + DisplayBounds.w, DisplayBounds.y + DisplayBounds.h)
1768     Иначе
1771       Записывает в OutDisplayMetrics.VirtualDisplayRect.Left значение FMath::Min(DisplayBounds.x, OutDisplayMetrics.VirtualDisplayRect.Left)
1772       Записывает в OutDisplayMetrics.VirtualDisplayRect.Right значение FMath::Max(OutDisplayMetrics.VirtualDisplayRect.Right, DisplayBounds.x + DisplayBounds.w)
1773       Записывает в OutDisplayMetrics.VirtualDisplayRect.Top значение FMath::Min(DisplayBounds.y, OutDisplayMetrics.VirtualDisplayRect.Top)
1774       Записывает в OutDisplayMetrics.VirtualDisplayRect.Bottom значение FMath::Max(OutDisplayMetrics.VirtualDisplayRect.Bottom, DisplayBounds.y + DisplayBounds.h)
1778   Вызывает SDL_free(Displays)
1782 Вызывает OutDisplayMetrics.ApplyDefaultSafeZones()
```

<a id="sym-1170796"></a>

## FLinuxApplication::RemoveNotificationWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1785 · function

```
void FLinuxApplication::RemoveNotificationWindow(SDL_HWindow HWnd)
```

AST · строки 1785–1797

```
1787 Цикл — for (int32 WindowIndex=0; WindowIndex < NotificationWindows.Num(); ++WindowIndex)
1789   Объявляет — TSharedRef< FLinuxWindow > Window = NotificationWindows[ WindowIndex ];
1791   Если ( Window->GetHWnd() == HWnd )
1793     Вызывает NotificationWindows.RemoveAt(WindowIndex)
1794     Завершает вызов без значения
```

<a id="sym-1170797"></a>

## FLinuxApplication::RaiseNotificationWindows

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1799 · function

```
void FLinuxApplication::RaiseNotificationWindows(const TSharedPtr<FLinuxWindow> & ParentWindow)
```

AST · строки 1799–1811

```
1802 Цикл — for (int32 WindowIndex=0; WindowIndex < NotificationWindows.Num(); ++WindowIndex)
1804   Объявляет — TSharedRef< FLinuxWindow > NotificationWindow = NotificationWindows[WindowIndex];
1806   Если (!ParentWindow->IsModalWindow())
1808     Вызывает SDL_RaiseWindow(NotificationWindow->GetHWnd())
```

<a id="sym-1170798"></a>

## FLinuxApplication::RemoveRevertFocusWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1813 · function

```
void FLinuxApplication::RemoveRevertFocusWindow(SDL_HWindow HWnd)
```

AST · строки 1813–1869

```
1815 Цикл — for (int32 WindowIndex=0; WindowIndex < RevertFocusStack.Num(); ++WindowIndex)
1817   Объявляет — TSharedRef< FLinuxWindow > Window = RevertFocusStack[ WindowIndex ];
1819   Если (Window->GetHWnd() == HWnd)
1821     Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Found Window that is going to be destroyed. Going to revert focus ...")
1822     Вызывает RevertFocusStack.RemoveAt(WindowIndex)
1824     Если (Window->IsUtilityWindow() || Window->IsDialogWindow())
1826       Вызывает ActivateWindow(Window->GetParent())
1829     Иначе
1829       Если (Window->IsNotificationWindow())
1832         Объявляет — TSharedPtr<FLinuxWindow> RevertFocusToWindow = Window->GetParent();
1833         Объявляет — TSharedPtr<FLinuxWindow> RootWindow = GetRootWindow(Window);
1834         Вызывает UE_LOGF(LogLinuxWindow, Verbose, "CurrentlyActiveWindow: %d, RootParentWindow: %d ", CurrentlyActiveWindow.IsValid() ? CurrentlyActiveWindow->GetID() : -1, RootWindow.IsValid() ? RootWindow->GetID() : -1)
1841         Если (CurrentlyActiveWindow.IsValid() && RootWindow.IsValid() && (CurrentlyActiveWindow != RootWindow) && (CurrentlyActiveWindow != Window) )
1843           Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Root Parent is different, going to set focus to CurrentlyActiveWindow: %d", CurrentlyActiveWindow.IsValid() ? CurrentlyActiveWindow->GetID() : -1)
1844           Записывает в RevertFocusToWindow значение CurrentlyActiveWindow
1847         Вызывает ActivateWindow(RevertFocusToWindow)
1850       Иначе
1850         Если (Window->IsTopLevelWindow() && (RevertFocusStack.Num() > 0))
1853           Объявляет — TSharedPtr< FLinuxWindow > TopmostWindow = RevertFocusStack.Top();
1854           Если (TopmostWindow.IsValid())
1856             Вызывает ActivateWindow(TopmostWindow)
1860         Иначе
1860           Если (Window->IsPopupMenuWindow() && bActivateApp)
1862             Вызывает ActivateWindow(Window->GetParent())
1864             Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "FLinuxWindow::Destroy: Going to revert focus to %d", Window->GetParent()->GetID())
1866     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170799"></a>

## FLinuxApplication::ActivateApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1871 · function

```
void FLinuxApplication::ActivateApplication()
```

AST · строки 1871–1876

```
1873 Вызывает MessageHandler->OnApplicationActivationChanged( true )
1874 Записывает в bActivateApp значение true
1875 Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "WM_ACTIVATEAPP, wParam = 1")
```

<a id="sym-1170800"></a>

## FLinuxApplication::DeactivateApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1878 · function

```
void FLinuxApplication::DeactivateApplication()
```

AST · строки 1878–1885

```
1880 Вызывает MessageHandler->OnApplicationActivationChanged( false )
1881 Записывает в CurrentlyActiveWindow значение nullptr
1882 Записывает в CurrentFocusWindow значение nullptr
1883 Записывает в bActivateApp значение false
1884 Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "WM_ACTIVATEAPP, wParam = 0")
```

<a id="sym-1170801"></a>

## FLinuxApplication::ActivateWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1887 · function

```
void FLinuxApplication::ActivateWindow(const TSharedPtr<FLinuxWindow> & Window)
```

AST · строки 1887–1903

```
1889 Если (Window->GetActivationPolicy() == EWindowActivationPolicy::Never)
1891   Завершает вызов без значения
1894 Записывает в PreviousActiveWindow значение CurrentlyActiveWindow
1895 Записывает в CurrentlyActiveWindow значение Window
1896 Если (PreviousActiveWindow.IsValid())
1898   Вызывает MessageHandler->OnWindowActivationChanged(PreviousActiveWindow.ToSharedRef(), EWindowActivation::Deactivate)
1899   Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "WM_ACTIVATE,    wParam = WA_INACTIVE     : %d", PreviousActiveWindow->GetID())
1901 Вызывает MessageHandler->OnWindowActivationChanged(CurrentlyActiveWindow.ToSharedRef(), EWindowActivation::Activate)
1902 Вызывает UE_LOGF(LogLinuxWindowEvent, Verbose, "WM_ACTIVATE,    wParam = WA_ACTIVE       : %d", CurrentlyActiveWindow->GetID())
```

<a id="sym-1170802"></a>

## FLinuxApplication::ActivateRootWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1905 · function

```
void FLinuxApplication::ActivateRootWindow(const TSharedPtr<FLinuxWindow> & Window)
```

AST · строки 1905–1913

```
1907 Объявляет — TSharedPtr< FLinuxWindow > ParentWindow = Window;
1908 Цикл с условием — while(ParentWindow.IsValid() && ParentWindow->GetParent().IsValid())
1910   Записывает в ParentWindow значение ParentWindow->GetParent()
1912 Вызывает ActivateWindow(ParentWindow)
```

<a id="sym-1170803"></a>

## FLinuxApplication::GetRootWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1915 · function

```
TSharedPtr<FLinuxWindow> FLinuxApplication::GetRootWindow(const TSharedPtr<FLinuxWindow> & Window)
```

AST · строки 1915–1923

```
1917 Объявляет — TSharedPtr< FLinuxWindow > ParentWindow = Window;
1918 Цикл с условием — while(ParentWindow->GetParent().IsValid())
1920   Записывает в ParentWindow значение ParentWindow->GetParent()
1922 Возвращает ParentWindow
```

<a id="sym-1170804"></a>

## FLinuxApplication::Exec

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1925 · function

```
bool FLinuxApplication::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1925–1943

```
1928 Если (!FParse::Command(&Cmd, TEXT("LinuxApp")))
1930   Возвращает false
1933 Если (FParse::Command(&Cmd, TEXT("Cursor")))
1935   Возвращает HandleCursorCommand(Cmd, Ar)
1937 Иначе
1937   Если (FParse::Command(&Cmd, TEXT("Window")))
1939     Возвращает HandleWindowCommand(Cmd, Ar)
1942 Возвращает false
```

<a id="sym-1170805"></a>

## FLinuxApplication::HandleCursorCommand

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1945 · function

```
bool FLinuxApplication::HandleCursorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1945–1963

```
1947 Если (FParse::Command(&Cmd, TEXT("Status")))
1949   Объявляет — FLinuxCursor *LinuxCursor = static_cast<FLinuxCursor*>(Cursor.Get());
1950   Объявляет — FVector2D CurrentPosition = LinuxCursor->GetPosition();
1952   Вызывает Ar.Logf(TEXT("Cursor status:"))
1953   Вызывает Ar.Logf(TEXT("Position: (%f, %f)"), CurrentPosition.X, CurrentPosition.Y)
1954   Вызывает Ar.Logf(TEXT("IsHidden: %s"), LinuxCursor->IsHidden() ? TEXT("true") : TEXT("false"))
1955   Вызывает Ar.Logf(TEXT("bIsMouseCaptureEnabled: %s"), bIsMouseCaptureEnabled ? TEXT("true") : TEXT("false"))
1956   Вызывает Ar.Logf(TEXT("bUsingHighPrecisionMouseInput: %s"), bUsingHighPrecisionMouseInput ? TEXT("true") : TEXT("false"))
1957   Вызывает Ar.Logf(TEXT("bIsMouseCaptureEnabled: %s"), bIsMouseCaptureEnabled ? TEXT("true") : TEXT("false"))
1959   Возвращает true
1962 Возвращает false
```

<a id="sym-1170806"></a>

## FLinuxApplication::HandleWindowCommand

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1965 · function

```
bool FLinuxApplication::HandleWindowCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1965–1979

```
1967 Если (FParse::Command(&Cmd, TEXT("List")))
1969   Вызывает Ar.Logf(TEXT("Window list:"))
1970   Цикл — for (int WindowIdx = 0, NumWindows = Windows.Num(); WindowIdx < NumWindows; ++WindowIdx)
1972     Вызывает Ar.Logf(TEXT("%d: native handle: %p, debugging ID: %d"), WindowIdx, Windows[WindowIdx]->GetHWnd(), Windows[WindowIdx]->GetID())
1975   Возвращает true
1978 Возвращает false
```

<a id="sym-1170807"></a>

## FLinuxApplication::SaveWindowPropertiesForEventLoop

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 1981 · function

```
void FLinuxApplication::SaveWindowPropertiesForEventLoop(void)
```

AST · строки 1981–1999

```
1983 Цикл — for (int32 WindowIndex = 0; WindowIndex < Windows.Num(); ++WindowIndex)
1985   Объявляет — TSharedRef< FLinuxWindow > Window = Windows[WindowIndex];
1986   Объявляет — int X = 0;
1987   Объявляет — int Y = 0;
1988   Объявляет — int Width = 0;
1989   Объявляет — int Height = 0;
1990   Объявляет — SDL_HWindow NativeWindow = Window->GetHWnd();
1991   Вызывает GetWindowScreenPosition(NativeWindow, X, Y)
1992   Вызывает SDL_GetWindowSize(NativeWindow, &Width, &Height)
1994   Объявляет — FWindowProperties Props;
1995   Записывает в Props.Location значение FVector2D(static_cast<float>(X), static_cast<float>(Y))
1996   Записывает в Props.Size значение FVector2D(static_cast<float>(Width), static_cast<float>(Height))
1997   Записывает в SavedWindowPropertiesForEventLoop.FindOrAdd(NativeWindow) значение Props
```

<a id="sym-1170808"></a>

## FLinuxApplication::ClearWindowPropertiesAfterEventLoop

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2001 · function

```
void FLinuxApplication::ClearWindowPropertiesAfterEventLoop(void)
```

AST · строки 2001–2031

```
2003 Вызывает SavedWindowPropertiesForEventLoop.Empty()
2011 Если (!FMath::IsNearlyZero(FocusOutDeactivationTime))
2014   Если (FocusOutDeactivationTime > FPlatformTime::Seconds())
2016     Завершает вызов без значения
2020   Иначе
2020     Если (!CurrentFocusWindow.IsValid() && !bIsDragWindowButtonPressed)
2022       Вызывает DeactivateApplication()
2024       Записывает в FocusOutDeactivationTime значение 0.0
2026     Иначе
2028       Записывает в FocusOutDeactivationTime значение 0.0
```

<a id="sym-1170809"></a>

## FLinuxApplication::GetWindowPropertiesInEventLoop

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2033 · function

```
void FLinuxApplication::GetWindowPropertiesInEventLoop(SDL_HWindow NativeWindow,FWindowProperties & Properties)
```

AST · строки 2033–2062

```
2035 Объявляет — FWindowProperties *SavedProps = SavedWindowPropertiesForEventLoop.Find(NativeWindow);
2036 Если (SavedProps)
2038   Записывает в Properties значение *SavedProps
2040 Иначе
2040   Если (NativeWindow)
2042     Объявляет — int X = 0;
2043     Объявляет — int Y = 0;
2044     Объявляет — int Width = 0;
2045     Объявляет — int Height = 0;
2046     Вызывает GetWindowScreenPosition(NativeWindow, X, Y)
2047     Вызывает SDL_GetWindowSize(NativeWindow, &Width, &Height)
2048     Записывает в Properties.Location значение FVector2D(static_cast<float>(X), static_cast<float>(Y))
2049     Записывает в Properties.Size значение FVector2D(static_cast<float>(Width), static_cast<float>(Height))
2054     Записывает в SavedWindowPropertiesForEventLoop.FindOrAdd(NativeWindow) значение Properties
2056   Иначе
2058     Вызывает UE_LOGF(LogLinuxWindowEvent, Error, "Tried to get the location of a non-existent window\n")
2059     Записывает в Properties.Location значение FVector2D(0, 0)
2060     Записывает в Properties.Size значение FVector2D(0, 0)
```

<a id="sym-1170810"></a>

## FLinuxApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2064 · function

```
bool FLinuxApplication::IsMouseAttached() const
```

AST · строки 2064–2081

```
2066 Объявляет — int rc;
2067 Объявляет — char Mouse[64] = "/sys/class/input/mouse0";
2068 Объявляет — int MouseIdx = strlen(Mouse) - 1;
2069 Вызывает FCStringAnsi::StrncatTruncateDest(Mouse, UE_ARRAY_COUNT(Mouse), "/device/name")
2071 Цикл — for (int i=0; i<9; i++)
2073   Записывает в Mouse[MouseIdx] значение (char)('0' + i)
2074   Если (access(Mouse, F_OK) == 0)
2076     Возвращает true
2080 Возвращает false
```

<a id="sym-1170811"></a>

## FLinuxApplication::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2083 · function

```
void FLinuxApplication::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 2083–2120

```
2085 Если (FApp::UseVRFocus() && !FApp::HasVRFocus())
2087   Завершает вызов без значения
2090 Цикл — for (auto ControllerIt = ControllerStates.CreateIterator(); ControllerIt; ++ControllerIt)
2092   Объявляет — auto& ControllerState = ControllerIt.Value();
2093   Объявляет — int32 ControllerIndex = UE::Input::ConvertInputDeviceToInt(ControllerState.DeviceId);
2094   Если (ControllerIndex == ControllerId)
2096     Выбор ветви — switch (ChannelType)
2098       Ветка FForceFeedbackChannelType::LEFT_LARGE
2099         Записывает в ControllerState.ForceFeedbackValues.LeftLarge значение Value
2100         Выходит из ближайшего цикла или switch — break;
2101       Ветка FForceFeedbackChannelType::LEFT_SMALL
2102         Записывает в ControllerState.ForceFeedbackValues.LeftSmall значение Value
2103         Выходит из ближайшего цикла или switch — break;
2104       Ветка FForceFeedbackChannelType::RIGHT_LARGE
2105         Записывает в ControllerState.ForceFeedbackValues.RightLarge значение Value
2106         Выходит из ближайшего цикла или switch — break;
2107       Ветка FForceFeedbackChannelType::RIGHT_SMALL
2108         Записывает в ControllerState.ForceFeedbackValues.RightSmall значение Value
2109         Выходит из ближайшего цикла или switch — break;
2111     Выходит из ближайшего цикла или switch — break;
2116 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
2118   Вызывает (*DeviceIt)->SetChannelValue(ControllerId, ChannelType, Value)
```

<a id="sym-1170812"></a>

## FLinuxApplication::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2121 · function

```
void FLinuxApplication::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 2121–2147

```
2123 Если (FApp::UseVRFocus() && !FApp::HasVRFocus())
2125   Завершает вызов без значения
2128 Цикл — for (auto ControllerIt = ControllerStates.CreateIterator(); ControllerIt; ++ControllerIt)
2130   Объявляет — auto& ControllerState = ControllerIt.Value();
2131   Объявляет — int32 ControllerIndex = UE::Input::ConvertInputDeviceToInt(ControllerState.DeviceId);
2132   Если (ControllerIndex == ControllerId)
2134     Записывает в ControllerState.ForceFeedbackValues значение Values
2135     Выходит из ближайшего цикла или switch — break;
2140 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
2142   Если ((*DeviceIt)->IsGamepadAttached())
2144     Вызывает (*DeviceIt)->SetChannelValues(ControllerId, Values)
```

<a id="sym-1170813"></a>

## FLinuxApplication::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2149 · function

```
void FLinuxApplication::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

AST · строки 2149–2163

```
2151 Если (FApp::UseVRFocus() && !FApp::HasVRFocus())
2153   Завершает вызов без значения
2155 Цикл — for (auto DeviceIt = ExternalInputDevices.CreateIterator(); DeviceIt; ++DeviceIt)
2157   Объявляет — IHapticDevice* HapticDevice = (*DeviceIt)->GetHapticDevice();
2158   Если (HapticDevice)
2160     Вызывает HapticDevice->SetHapticFeedbackValues(ControllerId, Hand, Values)
```

<a id="sym-1170814"></a>

## FLinuxApplication::SDLControllerState::UpdateHapticEffect

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2165 · function

```
void FLinuxApplication::SDLControllerState::UpdateHapticEffect()
```

Границы Ctags · строки 2165–2182

```
2167 Если (Controller == nullptr)
2169   Завершает вызов без значения
2172 Объявляет — const float LargeValue = FMath::Max(ForceFeedbackValues.LeftLarge, ForceFeedbackValues.RightLarge);
2173 Объявляет — const float SmallValue = FMath::Max(ForceFeedbackValues.LeftSmall, ForceFeedbackValues.RightSmall);
2175 Объявляет — const uint16 LowFrequencyRumble = (uint16)(FMath::Clamp(LargeValue, 0.0f, 1.0f) * 65535.0f);
2176 Объявляет — const uint16 HighFrequencyRumble = (uint16)(FMath::Clamp(SmallValue, 0.0f, 1.0f) * 65535.0f);
2178 Если (!SDL_RumbleGamepad(Controller, LowFrequencyRumble, HighFrequencyRumble, 1000))
2180   Вызывает UE_LOGF(LogLinux, Warning, "SDL_RumbleGamepad failed: %s", SDL_GetError())
```

<a id="sym-1170815"></a>

## FLinuxApplication::AddGameController

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2184 · function

```
void FLinuxApplication::AddGameController(SDL_JoystickID Id)
```

AST · строки 2184–2232

```
2186 Если (ControllerStates.Contains(Id))
2188   Завершает вызов без значения
2191 Объявляет — auto Controller = SDL_OpenGamepad(Id);
2192 Если (Controller == nullptr)
2194   Вызывает UE_LOGF(LogLinux, Warning, "Could not open gamecontroller %i: %ls", Id, UTF8_TO_TCHAR(SDL_GetError()) )
2195   Завершает вызов без значения
2198 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
2200 Объявляет — uint32 UsedBits = 0;
2201 Цикл — for (auto ControllerIt = ControllerStates.CreateIterator(); ControllerIt; ++ControllerIt)
2203   Объявляет — FPlatformUserId UserId = DeviceMapper.GetUserForInputDevice(ControllerIt.Value().DeviceId);
2204   Обновляет UsedBits операцией |= с (1 << UserId.GetInternalId())
2207 Объявляет — int32 FirstUnusedIndex = FMath::CountTrailingZeros(~UsedBits);
2209 Вызывает UE_LOGF(LogLinux, Verbose, "Adding controller %i '%ls'", FirstUnusedIndex, UTF8_TO_TCHAR(SDL_GetGamepadName(Controller)))
2210 Объявляет — auto& ControllerState = ControllerStates.Add(Id);
2211 Записывает в ControllerState.Controller значение Controller
2213 Объявляет — const SDL_PropertiesID GamepadProps = SDL_GetGamepadProperties(Controller);
2214 Объявляет — const bool bHasRumble = SDL_GetBooleanProperty(GamepadProps, SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN, false);
2215 Объявляет — const bool bHasTriggerRumble = SDL_GetBooleanProperty(GamepadProps, SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN, false);
2216 Вызывает UE_LOGF(LogLinux, Log, "Gamepad %i '%s' caps: rumble=%d trigger_rumble=%d", FirstUnusedIndex, SDL_GetGamepadName(Controller), bHasRumble ? 1 : 0, bHasTriggerRumble ? 1 : 0)
2220 Объявляет — FPlatformUserId UserId = FPlatformUserId::CreateFromInternalId(FirstUnusedIndex);
2221 Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(FirstUnusedIndex, UserId, ControllerState.DeviceId)
2224 Объявляет — static const FName LinuxGamepadInputDeviceName(TEXT("FLinuxApplication"));
2225 Объявляет — FInputDeviceDescriptor Desc;
2226 Записывает в Desc.HardwareDeviceHandle значение ControllerState.DeviceId
2227 Записывает в Desc.InputDeviceName значение LinuxGamepadInputDeviceName
2228 Записывает в Desc.HardwareDeviceIdentifier значение FName(UTF8_TO_TCHAR(SDL_GetGamepadName(Controller)))
2229 Вызывает FInputDeviceRegistry::RegisterDevice(Desc)
2231 Вызывает DeviceMapper.Internal_MapInputDeviceToUser(ControllerState.DeviceId, UserId, EInputDeviceConnectionState::Connected)
```

<a id="sym-1170816"></a>

## FLinuxApplication::RemoveGameController

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2234 · function

```
void FLinuxApplication::RemoveGameController(SDL_JoystickID Id)
```

AST · строки 2234–2254

```
2236 Если (!ControllerStates.Contains(Id))
2238   Завершает вызов без значения
2241 Объявляет — SDLControllerState& ControllerState = ControllerStates[Id];
2242 Вызывает UE_LOGF(LogLinux, Verbose, "Removing controller %i '%ls'", ControllerState.DeviceId.GetId(), UTF8_TO_TCHAR(SDL_GetGamepadName(ControllerState.Controller)))
2244 Вызывает SDL_CloseGamepad(ControllerState.Controller)
2247 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
2248 Объявляет — FInputDeviceId DeviceId = ControllerState.DeviceId;
2249 Объявляет — FPlatformUserId PlatformUserId = DeviceMapper.GetUserForInputDevice(DeviceId);
2251 Вызывает ControllerStates.Remove(Id)
2253 Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, PlatformUserId, EInputDeviceConnectionState::Disconnected)
```

<a id="sym-1170817"></a>

## FLinuxApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2256 · function

```
void FLinuxApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 2256–2269

```
2258 Если (Type == IInputDeviceModule::GetModularFeatureName())
2260   Объявляет — IInputDeviceModule* Module = static_cast<IInputDeviceModule*>(ModularFeature);
2262   Объявляет — TSharedPtr<IInputDevice> Device = Module->CreateInputDevice(MessageHandler);
2263   Если (Device.IsValid())
2265     Вызывает UE_LOGF(LogInit, Log, "Adding external input plugin.")
2266     Вызывает ExternalInputDevices.Add(MoveTemp(Device))
```

<a id="sym-1170818"></a>

## FLinuxApplication::GetSDLDoubleClickTime

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2272 · function

```
const uint32 FLinuxApplication::GetSDLDoubleClickTime()
```

AST · строки 2272–2290

```
2274 Если (SDLDoubleClickTime == 0)
2276   Объявляет — const char *hint = SDL_GetHint(SDL_HINT_MOUSE_DOUBLE_CLICK_TIME);
2277   Если (hint && *hint)
2279     Объявляет — int i = SDL_atoi(hint);
2281     Записывает в SDLDoubleClickTime значение SDL_max(0, i)
2284   Если (SDLDoubleClickTime == 0)
2286     Записывает в SDLDoubleClickTime значение 500
2289 Возвращает SDLDoubleClickTime
```

<a id="sym-1170819"></a>

## FLinuxApplication::GetSDLDoubleClickRadius

Source/Runtime/ApplicationCore/Private/Linux/LinuxApplication.cpp, строка 2292 · function

```
const uint32 FLinuxApplication::GetSDLDoubleClickRadius()
```

AST · строки 2292–2311

```
2294 Если (SDLDoubleClickRadius == 0)
2296   Объявляет — const char *hint = SDL_GetHint(SDL_HINT_MOUSE_DOUBLE_CLICK_RADIUS);
2297   Если (hint && *hint)
2299     Объявляет — int i = SDL_atoi(hint);
2301     Записывает в SDLDoubleClickRadius значение SDL_max(0, i)
2304   Если (SDLDoubleClickRadius == 0)
2306     Записывает в SDLDoubleClickRadius значение 32
2310 Возвращает SDLDoubleClickRadius
```

<a id="sym-1170820"></a>

## FLinuxConsoleOutputDevice::FLinuxConsoleOutputDevice

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 21 · function

```
FLinuxConsoleOutputDevice::FLinuxConsoleOutputDevice()
```

AST · строки 21–45

```
22 Инициализирует — : bOverrideColorSet(false), bOutputtingToTerminal(isatty(STDOUT_FILENO)), bIsWindowShown(true), bIsStdoutSet(false)
27 Объявляет — FString CommandLine = FCommandLine::Get();
32 Если (FParse::Param(*CommandLine, TEXT("nostdout")) && !FParse::Param(*CommandLine, TEXT("stdout")))
35   Записывает в bIsWindowShown значение false
39 Записывает в bIsStdoutSet значение FParse::Param(*CommandLine, TEXT("stdout"))
41 Если (FParse::Param(*CommandLine, TEXT("SuppressConsoleOutputVerboseLogging")))
43   Записывает в AllowedLogVerbosity значение ELogVerbosity::Log
```

<a id="sym-1170821"></a>

## FLinuxConsoleOutputDevice::~FLinuxConsoleOutputDevice

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 47 · function

```
FLinuxConsoleOutputDevice::~FLinuxConsoleOutputDevice()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1170822"></a>

## FLinuxConsoleOutputDevice::Show

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 51 · function

```
void FLinuxConsoleOutputDevice::Show(bool bShowWindow)
```

Выполняет присваивание bIsWindowShown из bShowWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в bIsWindowShown значение bShowWindow
```

<a id="sym-1170823"></a>

## FLinuxConsoleOutputDevice::IsShown

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 56 · function

```
bool FLinuxConsoleOutputDevice::IsShown()
```

AST · строки 56–59

```
58 Возвращает bIsWindowShown
```

<a id="sym-1170824"></a>

## FLinuxConsoleOutputDevice::Serialize

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 61 · function

```
void FLinuxConsoleOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST с фрагментами · строки 61–115

```
63 Если (!bIsWindowShown || bIsStdoutSet)
64   Завершает вызов без значения
66 Если ((Verbosity & ELogVerbosity::VerbosityMask) > AllowedLogVerbosity)
67   Завершает вызов без значения
69 Объявляет — static bool bEntry=false;
70 Если (!GIsCriticalError || bEntry)
72   Если (Verbosity == ELogVerbosity::SetColor)
74     Вызывает printf("%s", TCHAR_TO_UTF8(Data))
76   Иначе
78     Объявляет — const ANSICHAR *ConsoleColorStr = "";
80     Если (bOutputtingToTerminal && !bOverrideColorSet)
82       Если (Verbosity == ELogVerbosity::Error)
84         Записывает в ConsoleColorStr значение CONSOLE_RED
86       Иначе
86         Если (Verbosity == ELogVerbosity::Warning)
88           Записывает в ConsoleColorStr значение CONSOLE_YELLOW
92     Вызывает printf("%s%s%s\n", ConsoleColorStr, TCHAR_TO_UTF8(*FOutputDeviceHelper::FormatLogLine(Verbosity, Category, Data, GPrintLogTimes)), ConsoleColorStr[0] ? CONSOLE_NONE : "")
98 Иначе
100   Записывает в bEntry значение true
101   Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
102     Защищённый блок — try
104       Операция — #endif // !PLATFORM_EXCEPTIONS_DISABLED
106       Вызывает Serialize(Data, Verbosity, Category)
107       Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
109       Обработчик исключения — catch (...)
113   Записывает в bEntry значение false
```

<a id="sym-1170825"></a>

## FLinuxConsoleOutputDevice::CanBeUsedOnAnyThread

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 117 · function

```
bool FLinuxConsoleOutputDevice::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–120

```
119 Возвращает true
```

<a id="sym-1170826"></a>

## FLinuxConsoleOutputDevice::CanBeUsedOnPanicThread

Source/Runtime/ApplicationCore/Private/Linux/LinuxConsoleOutputDevice.cpp, строка 122 · function

```
bool FLinuxConsoleOutputDevice::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-1170827"></a>

## FLinuxCursor::FLinuxCursor

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 10 · function

```
FLinuxCursor::FLinuxCursor()
```

AST · строки 10–137

```
11 Инициализирует — : bHidden(false) , CachedGlobalXPosition(0.0f) , CachedGlobalYPosition(0.0f) , bPositionCacheIsValid(false)
16 Если (!FApp::CanEverRender())
19   Вызывает UE_LOGF(LogInit, Log, "Not creating cursor resources due to headless application.")
20   Завершает вызов без значения
23 Если (!FLinuxPlatformApplicationMisc::InitSDL())
25   Вызывает UE_LOGF(LogInit, Fatal, "FLinuxCursor::FLinuxCursor() : InitSDL() failed, cannot construct cursor.")
27   Завершает вызов без значения
30 Ветка препроцессора — #if DO_CHECK
31   Объявляет — uint32 InitializedSubsystems = SDL_WasInit(SDL_INIT_VIDEO);
32   Вызывает check(InitializedSubsystems & SDL_INIT_VIDEO)
36 Цикл — for( int32 CurCursorIndex = 0; CurCursorIndex < EMouseCursor::TotalCursorCount; ++CurCursorIndex )
38   Записывает в CursorHandles[ CurCursorIndex ] значение NULL
39   Записывает в CursorOverrideHandles[ CurCursorIndex ] значение NULL
41   Объявляет — SDL_HCursor CursorHandle = NULL;
42   Выбор ветви — switch( CurCursorIndex )
44     Ветка EMouseCursor::None
45     Ветка EMouseCursor::Custom
47       Выходит из ближайшего цикла или switch — break;
49     Ветка EMouseCursor::Default
50       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_DEFAULT )
51       Выходит из ближайшего цикла или switch — break;
53     Ветка EMouseCursor::TextEditBeam
54       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_TEXT )
55       Выходит из ближайшего цикла или switch — break;
57     Ветка EMouseCursor::ResizeLeftRight
58       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_EW_RESIZE )
59       Выходит из ближайшего цикла или switch — break;
61     Ветка EMouseCursor::ResizeUpDown
62       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_NS_RESIZE )
63       Выходит из ближайшего цикла или switch — break;
65     Ветка EMouseCursor::ResizeSouthEast
66       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_NWSE_RESIZE )
67       Выходит из ближайшего цикла или switch — break;
69     Ветка EMouseCursor::ResizeSouthWest
70       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_NESW_RESIZE )
71       Выходит из ближайшего цикла или switch — break;
73     Ветка EMouseCursor::CardinalCross
74       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_MOVE )
75       Выходит из ближайшего цикла или switch — break;
77     Ветка EMouseCursor::Crosshairs
78       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_CROSSHAIR )
79       Выходит из ближайшего цикла или switch — break;
81     Ветка EMouseCursor::Hand
82       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_POINTER )
83       Выходит из ближайшего цикла или switch — break;
85     Ветка EMouseCursor::GrabHand
87       Объявляет — FString path(FPlatformProcess::BaseDir() / FPaths::EngineContentDir() / FString("Editor/Slate/Cursor/grabhand.bmp") );
88       Объявляет — SDL_Surface *surf = SDL_LoadBMP(TCHAR_TO_ANSI(*path));
89       Записывает в CursorHandle значение SDL_CreateColorCursor(surf, 15, 15)
90       Вызывает SDL_DestroySurface(surf)
92       Выходит из ближайшего цикла или switch — break;
94     Ветка EMouseCursor::GrabHandClosed
96       Объявляет — FString path(FPlatformProcess::BaseDir() / FPaths::EngineContentDir() / FString("Editor/Slate/Cursor/grabhand_closed.bmp") );
97       Объявляет — SDL_Surface *surf = SDL_LoadBMP(TCHAR_TO_ANSI(*path));
98       Записывает в CursorHandle значение SDL_CreateColorCursor(surf, 8, 8)
99       Вызывает SDL_DestroySurface(surf)
101       Выходит из ближайшего цикла или switch — break;
103     Ветка EMouseCursor::SlashedCircle
104       Записывает в CursorHandle значение SDL_CreateSystemCursor( SDL_SYSTEM_CURSOR_NOT_ALLOWED )
105       Выходит из ближайшего цикла или switch — break;
107     Ветка EMouseCursor::EyeDropper
109       Объявляет — Uint8 mask[32]={0x00, 0x07, 0x00, 0x0f, 0x00, 0x5f, 0x00, 0xfe, 0x01, 0xfc, 0x00, 0xf8, 0x01, 0xfc, 0x02, 0xf8, 0x07, 0xd0, 0x0f, 0x80, 0x1f, 0x00, 0x3e, 0x00, 0x7c, 0x00, 0x78, 0x00, 0xf0, 0x00, 0x40, 0x00};
114       Объявляет — Uint8 data[32]={0x00, 0x07, 0x00, 0x0b, 0x00, 0x53, 0x00, 0xa6, 0x01, 0x0c, 0x00, 0xf8, 0x01, 0x7c, 0x02, 0x38, 0x04, 0x50, 0x08, 0x80, 0x11, 0x00, 0x22, 0x00, 0x44, 0x00, 0x48, 0x00, 0xb0, 0x00, 0x40, 0x00};
119       Записывает в CursorHandle значение SDL_CreateCursor(data, mask, 16, 16, 0, 15)
121       Выходит из ближайшего цикла или switch — break;
126     Ветка default
128       Вызывает check( 0 )
129       Выходит из ближайшего цикла или switch — break;
132   Записывает в CursorHandles[ CurCursorIndex ] значение CursorHandle
136 Вызывает SetType( EMouseCursor::Default )
```

<a id="sym-1170828"></a>

## FLinuxCursor::~FLinuxCursor

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 139 · function

```
FLinuxCursor::~FLinuxCursor()
```

AST · строки 139–174

```
144 Цикл — for( int32 CurCursorIndex = 0; CurCursorIndex < EMouseCursor::TotalCursorCount; ++CurCursorIndex )
146   Выбор ветви — switch( CurCursorIndex )
148     Ветка EMouseCursor::None
149     Ветка EMouseCursor::Default
150     Ветка EMouseCursor::TextEditBeam
151     Ветка EMouseCursor::ResizeLeftRight
152     Ветка EMouseCursor::ResizeUpDown
153     Ветка EMouseCursor::ResizeSouthEast
154     Ветка EMouseCursor::ResizeSouthWest
155     Ветка EMouseCursor::CardinalCross
156     Ветка EMouseCursor::Crosshairs
157     Ветка EMouseCursor::Hand
158     Ветка EMouseCursor::SlashedCircle
159     Ветка EMouseCursor::Custom
161       Выходит из ближайшего цикла или switch — break;
162     Ветка EMouseCursor::GrabHand
163     Ветка EMouseCursor::GrabHandClosed
164     Ветка EMouseCursor::EyeDropper
165       Вызывает SDL_DestroyCursor(CursorHandles[CurCursorIndex])
166       Выходит из ближайшего цикла или switch — break;
168     Ветка default
170       Вызывает check( 0 )
171       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170829"></a>

## FLinuxCursor::CreateCursorFromRGBABuffer

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 176 · function

```
void * FLinuxCursor::CreateCursorFromRGBABuffer(const FColor * Pixels,int32 Width,int32 Height,FVector2D InHotSpot)
```

AST · строки 176–194

```
178 Объявляет — uint32 Rmask = 0x000000ff;
179 Объявляет — uint32 Gmask = 0x0000ff00;
180 Объявляет — uint32 Bmask = 0x00ff0000;
181 Объявляет — uint32 Amask = 0xff000000;
183 Объявляет — SDL_Surface* Surface = SDL_CreateSurfaceFrom(Width, Height, SDL_GetPixelFormatForMasks(32, Rmask, Gmask, Bmask, Amask),(void*) Pixels, Width*4);
184 Если (Surface)
186   Объявляет — SDL_HCursor CursorHandle = SDL_CreateColorCursor(Surface, FMath::RoundToInt(InHotSpot.X * Width), FMath::RoundToInt(InHotSpot.Y * Height));
188   Вызывает SDL_DestroySurface(Surface)
190   Возвращает CursorHandle
193 Возвращает nullptr
```

<a id="sym-1170830"></a>

## FLinuxCursor::SetCustomShape

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 196 · function

```
void FLinuxCursor::SetCustomShape(SDL_HCursor CursorHandle)
```

AST · строки 196–199

```
198 Записывает в CursorHandles[EMouseCursor::Custom] значение CursorHandle
```

<a id="sym-1170831"></a>

## FLinuxCursor::GetPosition

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 201 · function

```
FVector2D FLinuxCursor::GetPosition() const
```

AST · строки 201–213

```
203 Если (FApp::CanEverRender() && !bPositionCacheIsValid)
205   Вызывает SDL_GetGlobalMouseState(&CachedGlobalXPosition, &CachedGlobalYPosition)
206   Записывает в bPositionCacheIsValid значение true
209 Объявляет — float CursorX = CachedGlobalXPosition;
210 Объявляет — float CursorY = CachedGlobalYPosition;
212 Возвращает FVector2D( CursorX, CursorY )
```

<a id="sym-1170832"></a>

## FLinuxCursor::InvalidateCaches

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 215 · function

```
void FLinuxCursor::InvalidateCaches()
```

Выполняет присваивание bPositionCacheIsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в bPositionCacheIsValid значение false
```

<a id="sym-1170833"></a>

## FLinuxCursor::SetCachedPosition

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 220 · function

```
void FLinuxCursor::SetCachedPosition(const float X,const float Y)
```

AST · строки 220–225

```
222 Записывает в CachedGlobalXPosition значение X
223 Записывает в CachedGlobalYPosition значение Y
224 Записывает в bPositionCacheIsValid значение true
```

<a id="sym-1170834"></a>

## FLinuxCursor::SetPosition

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 227 · function

```
void FLinuxCursor::SetPosition(const int32 X,const int32 Y)
```

AST · строки 227–257

```
230 Объявляет — SDL_HWindow WndFocus = SDL_GetMouseFocus();
232 Если (WndFocus)
234   Объявляет — int WndX, WndY;
237   Если (LinuxApplication)
239     Объявляет — FLinuxApplication::FWindowProperties Props;
240     Вызывает LinuxApplication->GetWindowPropertiesInEventLoop(WndFocus, Props)
241     Записывает в WndX значение static_cast<int>(Props.Location.X)
242     Записывает в WndY значение static_cast<int>(Props.Location.Y)
244   Иначе
246     Вызывает SDL_GetWindowPosition(WndFocus, &WndX, &WndY)
249   Вызывает SDL_WarpMouseInWindow(WndFocus, (float)(X - WndX), (float)(Y - WndY))
251 Иначе
253   Вызывает SDL_WarpMouseGlobal((float)X, (float)Y)
256 Вызывает SetCachedPosition((float)X, (float)Y)
```

<a id="sym-1170835"></a>

## FLinuxCursor::SetType

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 259 · function

```
void FLinuxCursor::SetType(const EMouseCursor::Type InNewCursor)
```

AST · строки 259–281

```
261 Вызывает checkf(InNewCursor < EMouseCursor::TotalCursorCount, TEXT("Invalid cursor(%d) supplied"), InNewCursor)
262 Записывает в CurrentType значение InNewCursor
264 Объявляет — SDL_HCursor CurrentCursor = CursorOverrideHandles[InNewCursor] ? CursorOverrideHandles[InNewCursor] : CursorHandles[InNewCursor];
266 Если (CurrentCursor == nullptr)
268   Если (InNewCursor != EMouseCursor::Custom)
270     Записывает в bHidden значение true
272   Вызывает SDL_HideCursor()
273   Вызывает SDL_SetCursor(CursorHandles[0])
275 Иначе
277   Записывает в bHidden значение false
278   Вызывает SDL_ShowCursor()
279   Вызывает SDL_SetCursor(CurrentCursor)
```

<a id="sym-1170836"></a>

## FLinuxCursor::GetSize

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 283 · function

```
void FLinuxCursor::GetSize(int32 & Width,int32 & Height) const
```

AST · строки 283–287

```
285 Записывает в Width значение 16
286 Записывает в Height значение 16
```

<a id="sym-1170837"></a>

## FLinuxCursor::Show

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 289 · function

```
void FLinuxCursor::Show(bool bShow)
```

AST · строки 289–303

```
291 Если ( bShow )
294   Записывает в bHidden значение false
295   Вызывает SDL_ShowCursor()
297 Иначе
300   Записывает в bHidden значение true
301   Вызывает SDL_HideCursor()
```

<a id="sym-1170838"></a>

## GetConfinementRect

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 305 · function

```
SDL_Rect GetConfinementRect(const RECT * const Bounds,const TSharedPtr<FLinuxWindow> & CurrentFocusWindow)
```

AST · строки 305–330

```
307 Объявляет — SDL_Rect ConfineRect;
309 Объявляет — int Left = 0;
310 Объявляет — int Top = 0;
311 Объявляет — int Right = 0;
312 Объявляет — int Bottom = 0;
313 Вызывает SDL_GetWindowBordersSize(CurrentFocusWindow->GetHWnd(), &Top, &Left, &Bottom, &Right)
315 Записывает в ConfineRect.x значение Bounds->left + Left
316 Записывает в ConfineRect.y значение Bounds->top - Top
318 Записывает в ConfineRect.w значение Bounds->right - Bounds->left - 1
319 Записывает в ConfineRect.h значение Bounds->bottom - Bounds->top - 1
326 Обновляет ConfineRect.w операцией -= с FMath::CeilToInt(ConfineRect.w * 0.002)
327 Обновляет ConfineRect.h операцией -= с FMath::CeilToInt(ConfineRect.h * 0.002)
329 Возвращает ConfineRect
```

<a id="sym-1170839"></a>

## FLinuxCursor::Lock

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 332 · function

```
void FLinuxCursor::Lock(const RECT * const Bounds)
```

AST · строки 332–360

```
334 Если (!LinuxApplication)
336   Завершает вызов без значения
339 Объявляет — TSharedPtr< FLinuxWindow > CurrentFocusWindow = LinuxApplication->GetCurrentFocusWindow();
340 Если (!CurrentFocusWindow.IsValid())
342   Завершает вызов без значения
346 Если ( Bounds == nullptr )
348   Вызывает SDL_SetWindowMouseRect(CurrentFocusWindow->GetHWnd(), nullptr)
350 Иначе
352   Записывает в CursorClipRect значение GetConfinementRect(Bounds, CurrentFocusWindow)
355   Если (CursorClipRect.x >= 0 && CursorClipRect.y >= 0 && CursorClipRect.w > 0 && CursorClipRect.h > 0)
357     Вызывает SDL_SetWindowMouseRect(CurrentFocusWindow->GetHWnd(), &CursorClipRect)
```

<a id="sym-1170840"></a>

## FLinuxCursor::IsHidden

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 362 · function

```
bool FLinuxCursor::IsHidden()
```

AST · строки 362–365

```
364 Возвращает bHidden
```

<a id="sym-1170841"></a>

## FLinuxCursor::SetTypeShape

Source/Runtime/ApplicationCore/Private/Linux/LinuxCursor.cpp, строка 367 · function

```
void FLinuxCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * InCursorHandle)
```

AST · строки 367–378

```
369 Вызывает checkf(InCursorType < EMouseCursor::TotalCursorCount, TEXT("Invalid cursor(%d) supplied"), (int)InCursorType)
371 Объявляет — SDL_Cursor* CursorHandle = (SDL_Cursor*)InCursorHandle;
372 Записывает в CursorOverrideHandles[InCursorType] значение CursorHandle
374 Если (CurrentType == InCursorType)
376   Вызывает SetType(CurrentType)
```

<a id="sym-1170842"></a>

## __anon76a42ab30111::GetHeadlessMessageBoxMessage

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 39 · function

```
FString __anon76a42ab30111::GetHeadlessMessageBoxMessage(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption,EAppReturnType::Type & Answer)
```

AST · строки 39–70

```
41 Объявляет — FString MessageSuffix;
42 Выбор ветви — switch (MsgType)
44   Ветка EAppMsgType::YesNo
45   Ветка EAppMsgType::YesNoYesAllNoAll
46   Ветка EAppMsgType::YesNoYesAll
47     Записывает в Answer значение EAppReturnType::No
48     Записывает в MessageSuffix значение FString("No is implied.")
49     Выходит из ближайшего цикла или switch — break;
51   Ветка EAppMsgType::OkCancel
52   Ветка EAppMsgType::YesNoCancel
53   Ветка EAppMsgType::CancelRetryContinue
54   Ветка EAppMsgType::YesNoYesAllNoAllCancel
55     Записывает в Answer значение EAppReturnType::Cancel
56     Записывает в MessageSuffix значение FString("Cancel is implied.")
57     Выходит из ближайшего цикла или switch — break;
60 Объявляет — FString Message = UTF8_TO_TCHAR(SDL_GetError());
61 Если (Message != FString("No message system available"))
63   Записывает в Message значение FString::Printf(TEXT("MessageBox: %s: %s: %s: %s"), Caption, Text, *Message, *MessageSuffix)
65 Иначе
67   Записывает в Message значение FString::Printf(TEXT("MessageBox: %s: %s: %s"), Caption, Text, *MessageSuffix)
69 Возвращает Message
```

<a id="sym-1170843"></a>

## IsSDLDummyDriver

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 76 · function

```
bool IsSDLDummyDriver()
```

AST · строки 76–80

```
78 Объявляет — char const* SdlVideoDriver = SDL_GetCurrentVideoDriver();
79 Возвращает (SdlVideoDriver && !strcmp(SdlVideoDriver, "dummy"))
```

<a id="sym-1170844"></a>

## MessageBoxExtImpl

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 82 · function

```
EAppReturnType::Type MessageBoxExtImpl(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 82–245

```
84 Объявляет — int NumberOfButtons = 0;
87 Если (!FPlatformApplicationMisc::InitSDL() || IsSDLDummyDriver())
89   Объявляет — EAppReturnType::Type Answer = EAppReturnType::Type::Cancel;
90   Объявляет — FString Message = GetHeadlessMessageBoxMessage(MsgType, Caption, Text, Answer);
91   Вызывает UE_LOGF(LogLinux, Warning, "%ls", *Message)
92   Возвращает Answer
96 Ветка препроцессора — #if DO_CHECK
97   Объявляет — uint32 InitializedSubsystems = SDL_WasInit(SDL_INIT_VIDEO);
98   Вызывает check(InitializedSubsystems & SDL_INIT_VIDEO)
101 Объявляет — SDL_MessageBoxButtonData *Buttons = nullptr;
103 Выбор ветви — switch (MsgType)
105   Ветка EAppMsgType::Ok
106     Записывает в NumberOfButtons значение 1
107     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
108     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_RETURNKEY_DEFAULT
109     Записывает в Buttons[0].text значение "Ok"
110     Записывает в Buttons[0].buttonID значение EAppReturnType::Ok
111     Выходит из ближайшего цикла или switch — break;
113   Ветка EAppMsgType::YesNo
114     Записывает в NumberOfButtons значение 2
115     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
116     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
117     Записывает в Buttons[0].text значение "Yes"
118     Записывает в Buttons[0].buttonID значение EAppReturnType::Yes
119     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
120     Записывает в Buttons[1].text значение "No"
121     Записывает в Buttons[1].buttonID значение EAppReturnType::No
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EAppMsgType::OkCancel
125     Записывает в NumberOfButtons значение 2
126     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
127     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
128     Записывает в Buttons[0].text значение "Ok"
129     Записывает в Buttons[0].buttonID значение EAppReturnType::Ok
130     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
131     Записывает в Buttons[1].text значение "Cancel"
132     Записывает в Buttons[1].buttonID значение EAppReturnType::Cancel
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EAppMsgType::YesNoCancel
136     Записывает в NumberOfButtons значение 3
137     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
138     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
139     Записывает в Buttons[0].text значение "Yes"
140     Записывает в Buttons[0].buttonID значение EAppReturnType::Yes
141     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
142     Записывает в Buttons[1].text значение "No"
143     Записывает в Buttons[1].buttonID значение EAppReturnType::No
144     Записывает в Buttons[2].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
145     Записывает в Buttons[2].text значение "Cancel"
146     Записывает в Buttons[2].buttonID значение EAppReturnType::Cancel
147     Выходит из ближайшего цикла или switch — break;
149   Ветка EAppMsgType::CancelRetryContinue
150     Записывает в NumberOfButtons значение 3
151     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
152     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
153     Записывает в Buttons[0].text значение "Continue"
154     Записывает в Buttons[0].buttonID значение EAppReturnType::Continue
155     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
156     Записывает в Buttons[1].text значение "Retry"
157     Записывает в Buttons[1].buttonID значение EAppReturnType::Retry
158     Записывает в Buttons[2].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
159     Записывает в Buttons[2].text значение "Cancel"
160     Записывает в Buttons[2].buttonID значение EAppReturnType::Cancel
161     Выходит из ближайшего цикла или switch — break;
163   Ветка EAppMsgType::YesNoYesAllNoAll
164     Записывает в NumberOfButtons значение 4
165     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
166     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
167     Записывает в Buttons[0].text значение "Yes"
168     Записывает в Buttons[0].buttonID значение EAppReturnType::Yes
169     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
170     Записывает в Buttons[1].text значение "No"
171     Записывает в Buttons[1].buttonID значение EAppReturnType::No
172     Записывает в Buttons[2].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
173     Записывает в Buttons[2].text значение "Yes to all"
174     Записывает в Buttons[2].buttonID значение EAppReturnType::YesAll
175     Записывает в Buttons[3].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
176     Записывает в Buttons[3].text значение "No to all"
177     Записывает в Buttons[3].buttonID значение EAppReturnType::NoAll
178     Выходит из ближайшего цикла или switch — break;
180   Ветка EAppMsgType::YesNoYesAllNoAllCancel
181     Записывает в NumberOfButtons значение 5
182     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
183     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
184     Записывает в Buttons[0].text значение "Yes"
185     Записывает в Buttons[0].buttonID значение EAppReturnType::Yes
186     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
187     Записывает в Buttons[1].text значение "No"
188     Записывает в Buttons[1].buttonID значение EAppReturnType::No
189     Записывает в Buttons[2].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
190     Записывает в Buttons[2].text значение "Yes to all"
191     Записывает в Buttons[2].buttonID значение EAppReturnType::YesAll
192     Записывает в Buttons[3].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
193     Записывает в Buttons[3].text значение "No to all"
194     Записывает в Buttons[3].buttonID значение EAppReturnType::NoAll
195     Записывает в Buttons[4].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
196     Записывает в Buttons[4].text значение "Cancel"
197     Записывает в Buttons[4].buttonID значение EAppReturnType::Cancel
198     Выходит из ближайшего цикла или switch — break;
200   Ветка EAppMsgType::YesNoYesAll
201     Записывает в NumberOfButtons значение 3
202     Записывает в Buttons значение new SDL_MessageBoxButtonData[NumberOfButtons]
203     Записывает в Buttons[0].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
204     Записывает в Buttons[0].text значение "Yes"
205     Записывает в Buttons[0].buttonID значение EAppReturnType::Yes
206     Записывает в Buttons[1].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
207     Записывает в Buttons[1].text значение "No"
208     Записывает в Buttons[1].buttonID значение EAppReturnType::No
209     Записывает в Buttons[2].flags значение SDL_MESSAGEBOX_BUTTON_ESCAPEKEY_DEFAULT
210     Записывает в Buttons[2].text значение "Yes to all"
211     Записывает в Buttons[2].buttonID значение EAppReturnType::YesAll
212     Выходит из ближайшего цикла или switch — break;
215 Объявляет — FTCHARToUTF8 CaptionUTF8(Caption);
216 Объявляет — FTCHARToUTF8 TextUTF8(Text);
217 Объявляет — SDL_MessageBoxData MessageBoxData = { SDL_MESSAGEBOX_INFORMATION, NULL, // No parent window CaptionUTF8.Get(), TextUTF8.Get(), NumberOfButtons, Buttons, NULL // Default color scheme };
228 Объявляет — int ButtonPressed = -1;
229 Объявляет — EAppReturnType::Type Answer = EAppReturnType::Type::Cancel;
231 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
232 Если (!SDL_ShowMessageBox(&MessageBoxData, &ButtonPressed))
234   Объявляет — FString Message = GetHeadlessMessageBoxMessage(MsgType, Caption, Text, Answer);
235   Вызывает UE_LOGF(LogLinux, Warning, "%ls", *Message)
237 Иначе
239   Записывает в Answer значение ButtonPressed == -1 ? EAppReturnType::Cancel : static_cast<EAppReturnType::Type>(ButtonPressed)
242 Операция — delete[] Buttons
244 Возвращает Answer
```

<a id="sym-1170845"></a>

## UngrabAllInputImpl

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 247 · function

```
void UngrabAllInputImpl()
```

AST · строки 247–268

```
249 Если (GInitializedSDL)
251   Объявляет — SDL_Window* GrabbedWindow = SDL_GetGrabbedWindow();
252   Если (GrabbedWindow)
254     Вызывает SDL_SetWindowMouseGrab(GrabbedWindow, false)
255     Вызывает SDL_SetWindowKeyboardGrab(GrabbedWindow, false)
258   Объявляет — SDL_Window* MouseFocusedWindow = SDL_GetMouseFocus();
259   Если (MouseFocusedWindow)
261     Вызывает SDL_SetWindowMouseRect(MouseFocusedWindow, nullptr)
264   Вызывает SDL_SetWindowRelativeMouseMode(GrabbedWindow, false)
265   Вызывает SDL_ShowCursor()
266   Вызывает SDL_CaptureMouse(false)
```

<a id="sym-1170846"></a>

## FLinuxPlatformApplicationMisc::WindowStyle

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 270 · function

```
uint64 FLinuxPlatformApplicationMisc::WindowStyle()
```

AST · строки 270–273

```
272 Возвращает GWindowStyleSDL
```

<a id="sym-1170847"></a>

## FLinuxPlatformApplicationMisc::PreInit

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 275 · function

```
void FLinuxPlatformApplicationMisc::PreInit()
```

AST · строки 275–279

```
277 Записывает в MessageBoxExtCallback значение MessageBoxExtImpl
278 Вызывает FApp::SetHasFocusFunction(&FLinuxPlatformApplicationMisc::IsThisApplicationForeground)
```

<a id="sym-1170848"></a>

## FLinuxPlatformApplicationMisc::Init

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 281 · function

```
void FLinuxPlatformApplicationMisc::Init()
```

AST · строки 281–293

```
284 Объявляет — bool bIsNullRHI = !FApp::CanEverRender();
285 Если (!IS_PROGRAM && !bIsNullRHI)
287   Вызывает InitSDL()
290 Вызывает FGenericPlatformApplicationMisc::Init()
292 Записывает в UngrabAllInputCallback значение UngrabAllInputImpl
```

<a id="sym-1170849"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 295 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSDL3,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1170850"></a>

## SDLLogOutputFunction

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 297 · function

```
void SDLCALL SDLLogOutputFunction(void * userdata,int category,SDL_LogPriority priority,const char * message)
```

AST · строки 297–300

```
299 Вызывает UE_LOGF(LogSDL3, Log, "%ls", UTF8_TO_TCHAR(message))
```

<a id="sym-1170851"></a>

## UEX11ErrorHandler

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 302 · function

```
int UEX11ErrorHandler(const char * errortext,int error_code,int request_code,int minor_code,void * userdata)
```

AST · строки 302–311

```
304 Вызывает UE_LOGF(LogInit, Warning, "X11 Error: %ls.  Error Code: %d.  Request Code: %d.  Minor Code: %d.", UTF8_TO_TCHAR(errortext), error_code, request_code, minor_code)
310 Возвращает 0
```

<a id="sym-1170852"></a>

## UEX11IOErrorHandler

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 313 · function

```
int UEX11IOErrorHandler(void * userdata)
```

AST · строки 313–320

```
315 Вызывает UE_LOGF(LogInit, Error, "Fatal X11 IO Error: Lost connection to X Server")
316 Вызывает ensure(false)
317 Вызывает FLinuxPlatformMisc::RequestExit(true)
319 Возвращает 0
```

<a id="sym-1170853"></a>

## FLinuxPlatformApplicationMisc::InitSDL

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 322 · function

```
bool FLinuxPlatformApplicationMisc::InitSDL()
```

AST · строки 322–457

```
324 Если (!GInitializedSDL)
326   Вызывает UE_LOGF(LogInit, Log, "Initializing SDL.")
328   Ветка препроцессора — #if !UE_BUILD_SHIPPING || USE_LOGGING_IN_SHIPPING
329     Вызывает SDL_SetLogOutputFunction(SDLLogOutputFunction, NULL)
330     Ветка препроцессора — #else
331       Вызывает SDL_SetLogOutputFunction(NULL, NULL)
335   Ветка препроцессора — #if UE_BUILD_DEBUG
336     Вызывает SDL_SetLogPriorities(SDL_LOG_PRIORITY_VERBOSE)
342   Объявляет — FString EglDeviceHint;
343   Если (FParse::Value(FCommandLine::Get(), TEXT("-egldevice="), EglDeviceHint))
345     Вызывает UE_LOGF(LogInit, Log, "Hinting SDL to choose EGL device '%ls'", *EglDeviceHint)
346     Вызывает SDL_SetHint("SDL_HINT_EGL_DEVICE", TCHAR_TO_UTF8(*EglDeviceHint))
350   Вызывает SDL_SetHint(SDL_HINT_MOUSE_FOCUS_CLICKTHROUGH, "1")
354   Вызывает SDL_SetHint(SDL_HINT_TOUCH_MOUSE_EVENTS, "0")
359   Вызывает SDL_SetHint(SDL_HINT_MOUSE_RELATIVE_CURSOR_VISIBLE, "1")
368   Объявляет — FString VideoDriverOverride;
369   Если (FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")))
371     Вызывает UE_LOGF(LogInit, Log, "Hinting SDL to use 'dummy' video driver for offscreen rendering.")
372     Вызывает SDL_SetHint(SDL_HINT_VIDEO_DRIVER, "dummy")
374   Иначе
374     Если (FParse::Value(FCommandLine::Get(), TEXT("-sdlvideodriver="), VideoDriverOverride))
377       Вызывает UE_LOGF(LogInit, Log, "Command line override: SDL video driver set to '%ls'", *VideoDriverOverride)
378       Вызывает SDL_SetHintWithPriority(SDL_HINT_VIDEO_DRIVER, TCHAR_TO_UTF8(*VideoDriverOverride), SDL_HINT_OVERRIDE)
380     Иначе
380       Если (!(getenv("SDL_VIDEO_DRIVER") || getenv("SDL_VIDEODRIVER")))
383         Если (GConfig)
385           Объявляет — FString VideoDriverConfig;
386           Если (GConfig->GetString(TEXT("Linux.SDL"), TEXT("VideoDriver"), VideoDriverConfig, GEngineIni) && !VideoDriverConfig.IsEmpty())
389             Вызывает UE_LOGF(LogInit, Log, "INI override: SDL video driver set to '%ls'", *VideoDriverConfig)
390             Вызывает SDL_SetHint(SDL_HINT_VIDEO_DRIVER, TCHAR_TO_UTF8(*VideoDriverConfig))
399   Если (GIsEditor && !getenv("SDL_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR"))
401     Вызывает SDL_SetHint(SDL_HINT_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR, "0")
405   Если (!SDL_Init(SDL_INIT_VIDEO | SDL_INIT_GAMEPAD | SDL_INIT_EVENTS | SDL_INIT_SENSOR | SDL_INIT_CAMERA | SDL_INIT_JOYSTICK ))
407     Объявляет — FString ErrorMessage = UTF8_TO_TCHAR(SDL_GetError());
408     Если (ErrorMessage != FString("No message system available"))
411       Вызывает UE_LOGF(LogInit, Warning, "Could not initialize SDL: %ls", *ErrorMessage)
413     Возвращает false
418   Вызывает SDL_EnableScreenSaver()
421   Объявляет — int CompileTimeSDLVersion = SDL_VERSION;
422   Объявляет — int RunTimeSDLVersion = SDL_GetVersion();
423   Объявляет — FString SdlRevision = UTF8_TO_TCHAR(SDL_GetRevision());
424   Вызывает UE_LOGF(LogInit, Log, "Initialized SDL %d.%d.%d revision: %ls (compiled against %d.%d.%d)", SDL_VERSIONNUM_MAJOR(RunTimeSDLVersion), SDL_VERSIONNUM_MINOR(RunTimeSDLVersion), SDL_VERSIONNUM_MICRO(RunTimeSDLVersion), *SdlRevision, SDL_VERSIONNUM_MAJOR(CompileTimeSDLVersion), SDL_VERSIONNUM_MINOR(CompileTimeSDLVersion), SDL_VERSIONNUM_MICRO(CompileTimeSDLVersion) )
430   Объявляет — char const* SdlVideoDriver = SDL_GetCurrentVideoDriver();
431   Если (SdlVideoDriver)
433     Вызывает UE_LOGF(LogInit, Log, "Using SDL video driver '%ls'", UTF8_TO_TCHAR(SdlVideoDriver) )
437     Если (!strcmp(SdlVideoDriver, "x11"))
440       Вызывает SDL_SetX11ErrorHandler(UEX11ErrorHandler, nullptr, UEX11IOErrorHandler, nullptr)
445   Записывает в GInitializedSDL значение true
448   Если (!UE_BUILD_SHIPPING)
451     Объявляет — FDisplayMetrics DisplayMetrics;
452     Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
453     Вызывает DisplayMetrics.PrintToLog()
456 Возвращает true
```

<a id="sym-1170854"></a>

## FLinuxPlatformApplicationMisc::IsUsingWayland

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 459 · function

```
bool FLinuxPlatformApplicationMisc::IsUsingWayland()
```

AST · строки 459–484

```
461 Объявляет — static int IsUsingWayland = -1;
464 Если (!GInitializedSDL)
466   Вызывает UE_LOGF(LogInit, Warning, "Querying IsUsingWayland before SDL is initialized")
467   Возвращает false
470 Если (IsUsingWayland == -1)
472   Объявляет — char const* SdlVideoDriver = SDL_GetCurrentVideoDriver();
473   Если (SdlVideoDriver)
475     Записывает в IsUsingWayland значение !strcmp(SdlVideoDriver, "wayland")
477   Иначе
479     Вызывает UE_LOGF(LogInit, Warning, "SDL is not returning a video driver while querying IsUsingWayland")
480     Возвращает false
483 Возвращает IsUsingWayland
```

<a id="sym-1170855"></a>

## FLinuxPlatformApplicationMisc::IsUsingX11

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 486 · function

```
bool FLinuxPlatformApplicationMisc::IsUsingX11()
```

AST · строки 486–511

```
488 Объявляет — static int IsUsingX11 = -1;
491 Если (!GInitializedSDL)
493   Вызывает UE_LOGF(LogInit, Warning, "Querying IsUsingX11 before SDL is initialized")
494   Возвращает false
497 Если (IsUsingX11 == -1)
499   Объявляет — char const* SdlVideoDriver = SDL_GetCurrentVideoDriver();
500   Если (SdlVideoDriver)
502     Записывает в IsUsingX11 значение !strcmp(SdlVideoDriver, "x11")
504   Иначе
506     Вызывает UE_LOGF(LogInit, Warning, "SDL is not returning a video driver while querying IsUsingX11")
507     Возвращает false
510 Возвращает IsUsingX11
```

<a id="sym-1170856"></a>

## FLinuxPlatformApplicationMisc::RequiresParentedNotifications

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 513 · function

```
bool FLinuxPlatformApplicationMisc::RequiresParentedNotifications()
```

Возвращает результат IsUsingWayland без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–517

```
516 Возвращает IsUsingWayland()
```

<a id="sym-1170857"></a>

## FLinuxPlatformApplicationMisc::TearDown

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 540 · function

```
void FLinuxPlatformApplicationMisc::TearDown()
```

AST · строки 540–575

```
542 Вызывает FGenericPlatformApplicationMisc::TearDown()
544 Если (GInitializedSDL)
546   Вызывает UE_LOGF(LogInit, Log, "Tearing down SDL.")
549   Вызывает GWindowsPendingHide.Empty()
556   Объявляет — FScopeLock Lock(&GRHIWindowRegistryCS);
557   Перебор — for (auto& Pair : GRHIWindowRegistry)
559     Вызывает UE_LOGF(LogInit, Log, "TearDown: Destroying tracked window %p (refs=%d)", Pair.Value.Window, Pair.Value.RefCount)
560     Вызывает SDL_DestroyWindow(Pair.Value.Window)
562   Вызывает GRHIWindowRegistry.Empty()
565   Если (IsUsingX11())
567     Вызывает SDL_SetX11ErrorHandler(nullptr, nullptr, nullptr, nullptr)
569   Вызывает SDL_Quit()
570   Записывает в GInitializedSDL значение false
572   Записывает в MessageBoxExtCallback значение nullptr
573   Записывает в UngrabAllInputCallback значение nullptr
```

<a id="sym-1170858"></a>

## FLinuxPlatformApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 578 · function

```
void FLinuxPlatformApplicationMisc::LoadPreInitModules()
```

AST · строки 578–583

```
580 Ветка препроцессора — #if WITH_EDITOR
581   Вызывает FModuleManager::Get().LoadModule(TEXT("OpenGLDrv"))
```

<a id="sym-1170859"></a>

## FLinuxPlatformApplicationMisc::LoadStartupModules

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 585 · function

```
void FLinuxPlatformApplicationMisc::LoadStartupModules()
```

AST · строки 585–599

```
587 Ветка препроцессора — #if !IS_PROGRAM && !UE_SERVER
588   Вызывает FModuleManager::Get().LoadModule(TEXT("AudioMixerSDL"))
589   Вызывает FModuleManager::Get().LoadModule(TEXT("HeadMountedDisplay"))
592 Ветка препроцессора — #if defined(WITH_STEAMCONTROLLER) && WITH_STEAMCONTROLLER
593   Вызывает FModuleManager::Get().LoadModule(TEXT("SteamController"))
596 Ветка препроцессора — #if WITH_EDITOR
597   Вызывает FModuleManager::Get().LoadModule(TEXT("SourceCodeAccess"))
```

<a id="sym-1170860"></a>

## FLinuxPlatformApplicationMisc::CreateConsoleOutputDevice

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 601 · function

```
class:FOutputDeviceConsole * FLinuxPlatformApplicationMisc::CreateConsoleOutputDevice()
```

AST · строки 601–605

```
604 Возвращает new FLinuxConsoleOutputDevice()
```

<a id="sym-1170861"></a>

## FLinuxPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 607 · function

```
class:FOutputDeviceError * FLinuxPlatformApplicationMisc::GetErrorOutputDevice()
```

AST · строки 607–611

```
609 Объявляет — static FUnixApplicationErrorOutputDevice Singleton;
610 Возвращает &Singleton
```

<a id="sym-1170862"></a>

## FLinuxPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 613 · function

```
class:FFeedbackContext * FLinuxPlatformApplicationMisc::GetFeedbackContext()
```

AST · строки 613–617

```
615 Объявляет — static FUnixFeedbackContext Singleton;
616 Возвращает &Singleton
```

<a id="sym-1170863"></a>

## FLinuxPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 619 · function

```
GenericApplication * FLinuxPlatformApplicationMisc::CreateApplication()
```

AST · строки 619–627

```
621 Если (FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen")))
623   Возвращает FNullPlatformApplicationMisc::CreateApplication()
626 Возвращает FLinuxApplication::CreateLinuxApplication()
```

<a id="sym-1170864"></a>

## FLinuxPlatformApplicationMisc::IsThisApplicationForeground

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 629 · function

```
bool FLinuxPlatformApplicationMisc::IsThisApplicationForeground()
```

AST · строки 629–632

```
631 Возвращает (LinuxApplication != nullptr) ? LinuxApplication->IsForeground() : true
```

<a id="sym-1170865"></a>

## FLinuxPlatformApplicationMisc::AcquireWindowForRHI

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 634 · function

```
uint32 FLinuxPlatformApplicationMisc::AcquireWindowForRHI(void * SdlWindow)
```

AST · строки 634–659

```
636 Объявляет — SDL_Window* Window = static_cast<SDL_Window*>(SdlWindow);
637 Если (!Window)
639   Возвращает 0
646 Объявляет — const Uint32 Id = SDL_GetWindowID(Window);
647 Если (Id == 0)
649   Вызывает UE_LOGF(LogLinuxWindow, Verbose, "AcquireWindowForRHI failed with stale Window pointer")
650   Возвращает 0
653 Объявляет — FScopeLock Lock(&GRHIWindowRegistryCS);
654 Объявляет — FRHIWindowRegistryEntry& Entry = GRHIWindowRegistry.FindOrAdd(Id);
655 Записывает в Entry.Window значение Window
656 Операция — ++Entry.RefCount
657 Вызывает UE_LOGF(LogLinuxWindow, Verbose, "AcquireWindowForRHI id=%u win=%p refs=%d", Id, Window, Entry.RefCount)
658 Возвращает Id
```

<a id="sym-1170866"></a>

## FLinuxPlatformApplicationMisc::ReleaseWindowForRHI

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 661 · function

```
void FLinuxPlatformApplicationMisc::ReleaseWindowForRHI(uint32 WindowId)
```

AST · строки 661–681

```
663 Если (WindowId == 0)
665   Завершает вызов без значения
673 Объявляет — FScopeLock Lock(&GRHIWindowRegistryCS);
674 Объявляет — FRHIWindowRegistryEntry* Entry = GRHIWindowRegistry.Find(WindowId);
675 Если (Entry && Entry->RefCount > 0)
677   Операция — --Entry->RefCount
679 Вызывает UE_LOGF(LogLinuxWindow, Verbose, "ReleaseWindowForRHI id=%u refs=%d", WindowId, Entry ? Entry->RefCount : -1)
```

<a id="sym-1170867"></a>

## FLinuxPlatformApplicationMisc::DeferDestroyWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 683 · function

```
void FLinuxPlatformApplicationMisc::DeferDestroyWindow(SDL_Window * Window)
```

AST · строки 683–708

```
685 Если (!Window)
687   Завершает вызов без значения
691 Объявляет — const Uint32 Id = SDL_GetWindowID(Window);
693 Объявляет — FScopeLock Lock(&GRHIWindowRegistryCS);
694 Объявляет — FRHIWindowRegistryEntry& Entry = GRHIWindowRegistry.FindOrAdd(Id);
695 Записывает в Entry.Window значение Window
696 Записывает в Entry.bDestroyRequested значение true
697 Записывает в Entry.DestroyRequestedTime значение FPlatformTime::Seconds()
701 Цикл — for (int32 i = GWindowsPendingHide.Num() - 1; i >= 0; --i)
703   Если (GWindowsPendingHide[i].Window == Window)
705     Вызывает GWindowsPendingHide.RemoveAt(i)
```

<a id="sym-1170868"></a>

## FLinuxPlatformApplicationMisc::DeferHideWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 710 · function

```
void FLinuxPlatformApplicationMisc::DeferHideWindow(SDL_Window * Window)
```

AST · строки 710–726

```
718 Перебор — for (const FDeferredHideWindow& Pending : GWindowsPendingHide)
720   Если (Pending.Window == Window)
722     Завершает вызов без значения
725 Вызывает GWindowsPendingHide.Add({Window, 3})
```

<a id="sym-1170869"></a>

## FLinuxPlatformApplicationMisc::CancelDeferredHideWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 728 · function

```
void FLinuxPlatformApplicationMisc::CancelDeferredHideWindow(SDL_Window * Window)
```

AST · строки 728–738

```
731 Цикл — for (int32 i = GWindowsPendingHide.Num() - 1; i >= 0; --i)
733   Если (GWindowsPendingHide[i].Window == Window)
735     Вызывает GWindowsPendingHide.RemoveAt(i)
```

<a id="sym-1170870"></a>

## FLinuxPlatformApplicationMisc::PumpMessages

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 740 · function

```
void FLinuxPlatformApplicationMisc::PumpMessages(bool bFromMainLoop)
```

AST · строки 740–822

```
742 Если (GInitializedSDL && bFromMainLoop)
746   Цикл — for (int32 i = GWindowsPendingHide.Num() - 1; i >= 0; --i)
748     Если (--GWindowsPendingHide[i].FramesRemaining <= 0)
750       Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Deferred SDL_HideWindow(%p)", GWindowsPendingHide[i].Window)
751       Вызывает SDL_HideWindow(GWindowsPendingHide[i].Window)
752       Вызывает GWindowsPendingHide.RemoveAt(i)
761   Объявляет — TArray<SDL_Window*> DestroyedWindows;
763   Объявляет — FScopeLock Lock(&GRHIWindowRegistryCS);
764   Объявляет — const double Now = FPlatformTime::Seconds();
765   Цикл — for (auto It = GRHIWindowRegistry.CreateIterator(); It; ++It)
767     Объявляет — FRHIWindowRegistryEntry& Entry = It.Value();
768     Если (!Entry.bDestroyRequested)
770       Переходит к следующей итерации — continue;
773     Объявляет — const bool bRefsClear = (Entry.RefCount <= 0);
774     Объявляет — const bool bTimedOut = (Now - Entry.DestroyRequestedTime) >= GWindowDestroyBackstopSeconds;
775     Если (bRefsClear || bTimedOut)
777       Вызывает UE_CLOGF(bTimedOut && !bRefsClear, LogLinuxWindow, Warning, "SDL_DestroyWindow(%p) firing on BACKSTOP timeout with %d RHI ref(s) still held -- possible leaked surface.", Entry.Window, Entry.RefCount)
780       Вызывает UE_LOGF(LogLinuxWindow, Verbose, "SDL_DestroyWindow(%p) (refs=%d, requested)", Entry.Window, Entry.RefCount)
781       Вызывает DestroyedWindows.Add(Entry.Window)
782       Вызывает It.RemoveCurrent()
787   Перебор — for (SDL_Window* SDLWindow : DestroyedWindows)
789     Вызывает SDL_DestroyWindow(SDLWindow)
792   Если ( LinuxApplication )
794     Вызывает LinuxApplication->SaveWindowPropertiesForEventLoop()
796     Объявляет — SDL_Event event;
798     Цикл с условием — while (SDL_PollEvent(&event))
800       Вызывает LinuxApplication->AddPendingEvent( event )
803     Вызывает LinuxApplication->CheckIfApplicatioNeedsDeactivation()
804     Вызывает LinuxApplication->ClearWindowPropertiesAfterEventLoop()
806   Иначе
810     Объявляет — SDL_Event event;
811     Цикл с условием — while (SDL_PollEvent(&event))
817   Объявляет — bool bHasFocus = FApp::HasFocus();
820   Вызывает FApp::SetVolumeMultiplier( bHasFocus ? 1.0f : FApp::GetUnfocusedVolumeMultiplier() )
```

<a id="sym-1170871"></a>

## FLinuxPlatformApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 824 · function

```
bool FLinuxPlatformApplicationMisc::IsScreensaverEnabled()
```

Возвращает результат SDL_ScreenSaverEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает SDL_ScreenSaverEnabled()
```

<a id="sym-1170872"></a>

## FLinuxPlatformApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 829 · function

```
bool FLinuxPlatformApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

AST · строки 829–840

```
831 Если (Action == FGenericPlatformApplicationMisc::EScreenSaverAction::Disable)
833   Вызывает SDL_DisableScreenSaver()
835 Иначе
837   Вызывает SDL_EnableScreenSaver()
839 Возвращает true
```

<a id="sym-1170873"></a>

## LinuxPlatformApplicationMisc::QuantizeScale

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 847 · function

```
float LinuxPlatformApplicationMisc::QuantizeScale(float Scale)
```

AST · строки 847–851

```
849 Объявляет — float NewScale = FMath::FloorToFloat((64.0f * Scale / 32.0f) + 0.5f) / 2.0f;
850 Возвращает NewScale > 0.0f ? NewScale : 1.0f
```

<a id="sym-1170874"></a>

## FLinuxPlatformApplicationMisc::GetDPIScaleFactorAtPoint

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 854 · function

```
float FLinuxPlatformApplicationMisc::GetDPIScaleFactorAtPoint(float X,float Y)
```

AST · строки 854–863

```
856 Объявляет — SDL_Point Point = {(int)X, (int)Y};
857 Объявляет — SDL_DisplayID DisplayID = SDL_GetDisplayForPoint(&Point);
858 Объявляет — float Scale = LinuxPlatformApplicationMisc::QuantizeScale(SDL_GetDisplayContentScale(DisplayID));
860 Вызывает UE_LOGF(LogLinux, Verbose, "Scale at X=%f, Y=%f: %f (monitor=#%d)", X, Y, Scale, DisplayID)
861 Возвращает Scale
```

<a id="sym-1170875"></a>

## FLinuxPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 865 · function

```
void FLinuxPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

AST · строки 865–871

```
867 Если (SDL_WasInit(SDL_INIT_VIDEO) && !SDL_SetClipboardText(TCHAR_TO_UTF8(Str)))
869   Вызывает UE_LOGF(LogInit, Warning, "Error copying clipboard contents: %ls\n", UTF8_TO_TCHAR(SDL_GetError()))
```

<a id="sym-1170876"></a>

## FLinuxPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 873 · function

```
void FLinuxPlatformApplicationMisc::ClipboardPaste(class FString & Result)
```

AST · строки 873–889

```
875 Объявляет — char* ClipContent;
876 Записывает в ClipContent значение SDL_GetClipboardText()
878 Если (!ClipContent)
880   Вызывает UE_LOGF(LogInit, Fatal, "Error pasting clipboard contents: %ls\n", UTF8_TO_TCHAR(SDL_GetError()))
882   Записывает в Result значение TEXT("")
884 Иначе
886   Записывает в Result значение FString(UTF8_TO_TCHAR(ClipContent))
888 Вызывает SDL_free(ClipContent)
```

<a id="sym-1170877"></a>

## FLinuxPlatformApplicationMisc::EarlyUnixInitialization

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 891 · function

```
void FLinuxPlatformApplicationMisc::EarlyUnixInitialization(FString & OutCommandLine)
```

AST · строки 891–893

```
892 Пустое тело функции.
```

<a id="sym-1170878"></a>

## FLinuxPlatformApplicationMisc::UsingVulkan

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 895 · function

```
void FLinuxPlatformApplicationMisc::UsingVulkan()
```

AST · строки 895–899

```
897 Вызывает UE_LOGF(LogInit, Log, "Using SDL_WINDOW_VULKAN")
898 Записывает в GWindowStyleSDL значение SDL_WINDOW_VULKAN
```

<a id="sym-1170879"></a>

## FLinuxPlatformApplicationMisc::UsingOpenGL

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformApplicationMisc.cpp, строка 901 · function

```
void FLinuxPlatformApplicationMisc::UsingOpenGL()
```

AST · строки 901–905

```
903 Вызывает UE_LOGF(LogInit, Log, "Using SDL_WINDOW_OPENGL")
904 Записывает в GWindowStyleSDL значение SDL_WINDOW_OPENGL
```

<a id="sym-1170880"></a>

## Rect::Rect

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 44 · function

```
Rect::Rect(const int32 t=0,const int32 l=0,const int32 r=0,const int32 b=0)
```

AST · строки 44–44

```
44 Инициализирует — : Top(t), Left(l), Right(r), Bottom(b)
44 Пустое тело функции.
```

<a id="sym-1170881"></a>

## FLinuxSplashState::~FLinuxSplashState

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 55 · prototype

```
FLinuxSplashState::~FLinuxSplashState()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170890)

<a id="sym-1170882"></a>

## FLinuxSplashState::InitSplashResources

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 56 · prototype

```
bool FLinuxSplashState::InitSplashResources(const FText & AppName,const FString & SplashPath,const FString & IconPath)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170895)

<a id="sym-1170883"></a>

## FLinuxSplashState::SetSplashText

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 57 · prototype

```
void FLinuxSplashState::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170896)

<a id="sym-1170884"></a>

## FLinuxSplashState::Pump

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 58 · prototype

```
void FLinuxSplashState::Pump()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170898)

<a id="sym-1170885"></a>

## FLinuxSplashState::LoadImage

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 61 · prototype

```
SDL_Surface * FLinuxSplashState::LoadImage(const FString & InImagePath)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170894)

<a id="sym-1170886"></a>

## FLinuxSplashState::Redraw

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 62 · prototype

```
void FLinuxSplashState::Redraw()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170897)

<a id="sym-1170887"></a>

## FLinuxSplashState::DrawCharacter

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 65 · prototype

```
void FLinuxSplashState::DrawCharacter(int32 penx,int32 peny,FT_GlyphSlot Glyph,int32 CurTypeIndex,float Red,float Green,float Blue)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170892)

<a id="sym-1170888"></a>

## FLinuxSplashState::RenderStrings

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 66 · prototype

```
void FLinuxSplashState::RenderStrings()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170893)

<a id="sym-1170889"></a>

## FLinuxSplashState::OpenFonts

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 67 · prototype

```
bool FLinuxSplashState::OpenFonts()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170891)

<a id="sym-1170890"></a>

## FLinuxSplashState::~FLinuxSplashState

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 93 · function

```
FLinuxSplashState::~FLinuxSplashState()
```

AST · строки 93–145

```
95 Ветка препроцессора — #if WITH_EDITOR
96   Если (SplashTexture)
98     Вызывает SDL_DestroyTexture(SplashTexture)
101   Если (SplashRenderer)
103     Вызывает SDL_DestroyRenderer(SplashRenderer)
107 Если (SplashSurface)
109   Вызывает SDL_DestroySurface(SplashSurface)
112 Если (SplashWindow)
114   Вызывает SDL_DestroyWindow(SplashWindow)
117 Ветка препроцессора — #if WITH_EDITOR
118   Если (ScratchSpace)
120     Вызывает FMemory::Free(ScratchSpace)
123   Если (FontSmall)
125     Вызывает FT_Done_Face(FontSmall)
128   Если (FontNormal)
130     Вызывает FT_Done_Face(FontNormal)
133   Если (FontLarge)
135     Вызывает FT_Done_Face(FontLarge)
138   Если (FontLibrary)
140     Вызывает FT_Done_FreeType(FontLibrary)
```

<a id="sym-1170891"></a>

## FLinuxSplashState::OpenFonts

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 150 · function

```
bool FLinuxSplashState::OpenFonts()
```

AST · строки 150–195

```
152 Если (FT_Init_FreeType(&FontLibrary))
154   Вызывает UE_LOGF(LogHAL, Error, "*** Unable to initialize font library.")
155   Возвращает false
159 Объявляет — FString FontPath = FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir() / TEXT("Slate/Fonts/Roboto-Light.ttf"));
161 Если (FT_New_Face(FontLibrary, TCHAR_TO_UTF8(*FontPath), 0, &FontSmall))
163   Вызывает UE_LOGF(LogHAL, Error, "*** Unable to open small font face for splash screen.")
165 Иначе
167   Вызывает FT_Set_Pixel_Sizes(FontSmall, 0, 10)
171 Записывает в FontPath значение FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir() / TEXT("Slate/Fonts/Roboto-Regular.ttf"))
173 Если (FT_New_Face(FontLibrary, TCHAR_TO_UTF8(*FontPath), 0, &FontNormal))
175   Вызывает UE_LOGF(LogHAL, Error, "*** Unable to open normal font face for splash screen.")
177 Иначе
179   Вызывает FT_Set_Pixel_Sizes(FontNormal, 0, 16)
183 Записывает в FontPath значение FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir() / TEXT("Slate/Fonts/Roboto-Bold.ttf"))
185 Если (FT_New_Face(FontLibrary, TCHAR_TO_UTF8(*FontPath), 0, &FontLarge))
187   Вызывает UE_LOGF(LogHAL, Error, "*** Unable to open large font face for splash screen.")
189 Иначе
191   Вызывает FT_Set_Pixel_Sizes(FontLarge, 0, 32)
194 Возвращает true
```

<a id="sym-1170892"></a>

## FLinuxSplashState::DrawCharacter

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 199 · function

```
void FLinuxSplashState::DrawCharacter(int32 PenX,int32 PenY,FT_GlyphSlot Glyph,int32 CurTypeIndex,float Red,float Green,float Blue)
```

AST · строки 199–245

```
202 Объявляет — const int32 MinX = SplashTextRects[CurTypeIndex].Left;
203 Объявляет — const int32 MaxX = SplashTextRects[CurTypeIndex].Right;
204 Объявляет — const int32 MaxY = SplashTextRects[CurTypeIndex].Bottom;
205 Объявляет — const int32 MinY = SplashTextRects[CurTypeIndex].Top;
208 Объявляет — const int32 GlyphWidth = Glyph->bitmap.width;
209 Объявляет — const int32 GlyphHeight = Glyph->bitmap.rows;
210 Объявляет — const int32 GlyphPitch = Glyph->bitmap.pitch;
212 Объявляет — unsigned char *Pixels = Glyph->bitmap.buffer;
214 Объявляет — const int SplashWidth = SplashSurface->w;
215 Объявляет — const SDL_PixelFormatDetails *PixelFormat = SDL_GetPixelFormatDetails(SplashSurface->format);
216 Объявляет — const int SplashBPP = PixelFormat->bytes_per_pixel;
219 Цикл — for (int GlyphY = 0; GlyphY < GlyphHeight; GlyphY++)
221   Цикл — for (int GlyphX = 0; GlyphX < GlyphWidth; GlyphX++)
224     Объявляет — const int PosX = PenX + GlyphX + (Glyph->metrics.horiBearingX >> 6);
225     Объявляет — const int PosY = PenY + GlyphY - (Glyph->metrics.horiBearingY >> 6);
228     Если (PosX < MinX || PosX >= MaxX || PosY < MinY || PosY >= MaxY)
229       Переходит к следующей итерации — continue;
232     Объявляет — const int32 SourceIndex = (GlyphY * GlyphPitch) + GlyphX;
233     Объявляет — int32 DestIndex = (PosY * SplashWidth + PosX) * SplashBPP;
236     Объявляет — const float Alpha = Pixels[SourceIndex] / 255.0f;
238     Записывает в ScratchSpace[DestIndex] значение (uint8)(ScratchSpace[DestIndex]*(1.0 - Alpha) + Alpha*Red)
239     Операция — DestIndex++
240     Записывает в ScratchSpace[DestIndex] значение (uint8)(ScratchSpace[DestIndex]*(1.0 - Alpha) + Alpha*Green)
241     Операция — DestIndex++
242     Записывает в ScratchSpace[DestIndex] значение (uint8)(ScratchSpace[DestIndex]*(1.0 - Alpha) + Alpha*Blue)
```

<a id="sym-1170893"></a>

## FLinuxSplashState::RenderStrings

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 249 · function

```
void FLinuxSplashState::RenderStrings()
```

AST · строки 249–394

```
251 Объявляет — FT_UInt LastGlyph = 0;
252 Объявляет — FT_Vector Kerning;
253 Объявляет — bool bRightJustify = false;
254 Объявляет — float Red, Blue, Green;
256 Если (!bStringsChanged)
258   Завершает вызов без значения
261 Записывает в bStringsChanged значение false
262 Записывает в bNeedsRedraw значение true
264 Объявляет — const int SplashWidth = SplashSurface->w;
265 Объявляет — const int SplashHeight = SplashSurface->h;
266 Объявляет — const SDL_PixelFormatDetails *PixelFormat = SDL_GetPixelFormatDetails(SplashSurface->format);
267 Объявляет — const int SplashBPP = PixelFormat->bytes_per_pixel;
268 Объявляет — unsigned char *SplashPixels = reinterpret_cast<unsigned char *>(SplashSurface->pixels);
271 Цикл — for (int y = 0; y < SplashHeight; ++y)
273   Объявляет — unsigned char *Src = SplashPixels + y * SplashSurface->pitch;
274   Объявляет — unsigned char *Dst = ScratchSpace + y * SplashWidth * SplashBPP;
276   Вызывает FMemory::Memcpy(Dst, Src, SplashWidth * SplashBPP)
280 Цикл — for (int CurTypeIndex=0; CurTypeIndex<SplashTextType::NumTextTypes; CurTypeIndex++)
282   Объявляет — FT_Face Font = nullptr;
285   Объявляет — uint32 PenX = SplashTextRects[ CurTypeIndex].Left;
286   Объявляет — uint32 PenY = SplashTextRects[ CurTypeIndex].Bottom;
287   Записывает в Kerning.x значение 0
288   Записывает в bRightJustify значение false
291   Если (CurTypeIndex == SplashTextType::StartupProgress)
293     Записывает в Red значение Green = Blue = 200.0f
294     Записывает в Font значение FontSmall
296   Иначе
296     Если (CurTypeIndex == SplashTextType::VersionInfo1)
298       Записывает в Red значение Green = Blue = 240.0f
299       Записывает в Font значение FontSmall
301     Иначе
301       Если (CurTypeIndex == SplashTextType::GameName)
303         Записывает в Red значение Green = Blue = 240.0f
304         Если (GIsEditor)
306           Записывает в Font значение FontNormal
308         Иначе
310           Записывает в Font значение FontLarge
313       Иначе
313         Если (CurTypeIndex == SplashTextType::CopyrightInfo)
315           Записывает в Red значение Green = Blue = 160.0f
316           Записывает в Font значение FontSmall
317           Записывает в PenX значение SplashTextRects[ CurTypeIndex].Right
318           Записывает в bRightJustify значение true
320         Иначе
322           Записывает в Red значение Green = Blue = 160.0f
323           Записывает в Font значение FontSmall
327   Если (!Font)
329     Переходит к следующей итерации — continue;
333   Обновляет PenY операцией += с Font->descender >> 6
337   Объявляет — FString Text = SplashText[CurTypeIndex].ToString();
339   Цикл — for (int i=0; i<Text.Len(); i++)
341     Объявляет — FT_ULong CharacterCode;
344     Если (bRightJustify)
346       Записывает в CharacterCode значение (Uint32)(Text[Text.Len() - i - 1])
348     Иначе
350       Записывает в CharacterCode значение (Uint32)(Text[i])
353     Объявляет — FT_UInt GlyphIndex = FT_Get_Char_Index(Font, CharacterCode);
354     Вызывает FT_Load_Glyph(Font, GlyphIndex, FT_LOAD_DEFAULT)
356     Если (Font->glyph->format != FT_GLYPH_FORMAT_BITMAP)
358       Вызывает FT_Render_Glyph(Font->glyph, FT_RENDER_MODE_NORMAL)
362     Если (bRightJustify)
364       Если (LastGlyph != 0)
366         Вызывает FT_Get_Kerning(Font, GlyphIndex, LastGlyph, FT_KERNING_DEFAULT, &Kerning)
369       Обновляет PenX операцией -= с (Font->glyph->metrics.horiAdvance - Kerning.x) >> 6
371     Иначе
373       Если (LastGlyph != 0)
375         Вызывает FT_Get_Kerning(Font, LastGlyph, GlyphIndex, FT_KERNING_DEFAULT, &Kerning)
379     Записывает в LastGlyph значение GlyphIndex
382     Вызывает DrawCharacter(PenX, PenY, Font->glyph, CurTypeIndex, Red, Green, Blue)
384     Если (!bRightJustify)
386       Обновляет PenX операцией += с (Font->glyph->metrics.horiAdvance - Kerning.x) >> 6
392   Вызывает SDL_UpdateTexture(SplashTexture, NULL, ScratchSpace, SplashWidth * SplashBPP)
```

<a id="sym-1170894"></a>

## FLinuxSplashState::LoadImage

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 406 · function

```
SDL_Surface * FLinuxSplashState::LoadImage(const FString & ImagePath)
```

AST · строки 406–440

```
408 Ветка препроцессора — #if WITH_EDITOR
409   Объявляет — TArray<uint8> RawFileData;
412   Если (!ImagePath.EndsWith(TEXT("bmp"), ESearchCase::IgnoreCase) && FFileHelper::LoadFileToArray(RawFileData, *ImagePath))
414     Объявляет — auto& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
415     Объявляет — auto Format = ImageWrapperModule.DetectImageFormat(RawFileData.GetData(), RawFileData.Num());
416     Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(Format);
418     Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
420       Объявляет — TArray<uint8> RawData;
421       Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawData))
423         Объявляет — SDL_Surface *Surface = SDL_CreateSurface(ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), SDL_PIXELFORMAT_BGRA32);
424         Если (Surface)
426           Объявляет — const int Width = Surface->w;
427           Объявляет — const int Height = Surface->h;
428           Объявляет — const SDL_PixelFormatDetails *PixelFormat = SDL_GetPixelFormatDetails(Surface->format);
429           Объявляет — const int BytesPerPixel = PixelFormat->bytes_per_pixel;
430           Вызывает FMemory::Memcpy(Surface->pixels, (void*)RawData.GetData(), Width * Height * BytesPerPixel)
431           Возвращает Surface
439 Возвращает SDL_LoadBMP(TCHAR_TO_UTF8(*ImagePath))
```

<a id="sym-1170895"></a>

## FLinuxSplashState::InitSplashResources

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 444 · function

```
bool FLinuxSplashState::InitSplashResources(const FText & AppName,const FString & SplashPath,const FString & IconPath)
```

AST · строки 444–620

```
446 Вызывает checkf(SplashWindow == nullptr, TEXT("FLinuxSplashState::InitSplashResources() has been called multiple times."))
448 Если (!FPlatformApplicationMisc::InitSDL())
450   Вызывает UE_LOGF(LogInit, Warning, "FLinuxSplashState::InitSplashResources() : InitSDL() failed, there will be no splash.")
451   Возвращает false
455 Записывает в SplashSurface значение LoadImage(SplashPath)
456 Если (SplashSurface == nullptr)
458   Вызывает UE_LOGF(LogHAL, Warning, "FLinuxSplashState::InitSplashResources() : Could not load splash BMP! SDL_Error: %ls", UTF8_TO_TCHAR(SDL_GetError()))
459   Возвращает false
462 Объявляет — const int SplashWidth = SplashSurface->w;
463 Объявляет — const int SplashHeight = SplashSurface->h;
464 Объявляет — const SDL_PixelFormatDetails *PixelFormat = SDL_GetPixelFormatDetails(SplashSurface->format);
465 Объявляет — const int SplashBPP = PixelFormat->bytes_per_pixel;
467 Если (SplashWidth <= 0 || SplashHeight <= 0)
469   Вызывает UE_LOGF(LogHAL, Warning, "Invalid splash image dimensions.")
470   Возвращает false
479 Объявляет — const char *_OriginalHint = SDL_GetHint(SDL_HINT_VIDEO_X11_NET_WM_PING);
480 Объявляет — char *OriginalHint = _OriginalHint ? SDL_strdup(_OriginalHint) : NULL;
481 Вызывает SDL_SetHint(SDL_HINT_VIDEO_X11_NET_WM_PING, "0")
482 Объявляет — SDL_PropertiesID Props = SDL_CreateProperties();
483 Если (Props == 0)
485   Если (OriginalHint)
487     Вызывает SDL_free(OriginalHint)
489   Вызывает UE_LOGF(LogHAL, Error, "Failed to create SDL properties")
490   Возвращает false
493 Объявляет — SDL_DisplayID DisplayID = SDL_GetPrimaryDisplay();
494 Объявляет — float SplashScale = SDL_GetDisplayContentScale(DisplayID);
496 Если (SplashScale == 0.0f)
498   Записывает в SplashScale значение 1.0f
501 Объявляет — const int ScaledSplashWidth = (int)((float)SplashWidth * SplashScale);
502 Объявляет — const int ScaledSplashHeight = (int)((float)SplashHeight * SplashScale);
504 Вызывает SDL_SetStringProperty(Props, SDL_PROP_WINDOW_CREATE_TITLE_STRING, TCHAR_TO_UTF8(*AppName.ToString()))
505 Вызывает SDL_SetNumberProperty(Props, SDL_PROP_WINDOW_CREATE_WIDTH_NUMBER, ScaledSplashWidth)
506 Вызывает SDL_SetNumberProperty(Props, SDL_PROP_WINDOW_CREATE_HEIGHT_NUMBER, ScaledSplashHeight)
507 Вызывает SDL_SetNumberProperty(Props, SDL_PROP_WINDOW_CREATE_X_NUMBER, SDL_WINDOWPOS_CENTERED_DISPLAY(0))
508 Вызывает SDL_SetNumberProperty(Props, SDL_PROP_WINDOW_CREATE_Y_NUMBER, SDL_WINDOWPOS_CENTERED_DISPLAY(0))
509 Вызывает SDL_SetBooleanProperty(Props, SDL_PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN, true)
510 Вызывает SDL_SetBooleanProperty(Props, SDL_PROP_WINDOW_CREATE_HIDDEN_BOOLEAN, true)
512 Записывает в SplashWindow значение SDL_CreateWindowWithProperties(Props)
514 Если (SplashWindow == nullptr)
516   Вызывает UE_LOGF(LogHAL, Error, "FLinuxSplashState::InitSplashResources() : Splash screen window could not be created! SDL_Error: %ls", UTF8_TO_TCHAR(SDL_GetError()))
517   Вызывает SDL_SetHint(SDL_HINT_VIDEO_X11_NET_WM_PING, OriginalHint ? OriginalHint : "1")
518   Вызывает SDL_free(OriginalHint)
519   Возвращает false
522 Если (!IconPath.IsEmpty())
524   Объявляет — SDL_Surface *SplashIconImage = LoadImage(IconPath);
526   Если (SplashIconImage == nullptr)
528     Вызывает UE_LOGF(LogHAL, Warning, "FLinuxSplashState::InitSplashResources() : Splash icon could not be created! SDL_Error: %ls", UTF8_TO_TCHAR(SDL_GetError()))
530   Иначе
532     Вызывает SDL_SetWindowIcon(SplashWindow, SplashIconImage)
533     Вызывает SDL_DestroySurface(SplashIconImage)
537 Ветка препроцессора — #if WITH_EDITOR
538   Записывает в SplashRenderer значение SDL_CreateRenderer(SplashWindow, nullptr)
542 Вызывает SDL_SetHint(SDL_HINT_VIDEO_X11_NET_WM_PING, OriginalHint ? OriginalHint : "1")
543 Вызывает SDL_free(OriginalHint)
545 Ветка препроцессора — #if WITH_EDITOR
547   Если (SplashRenderer == nullptr)
549     Вызывает UE_LOGF(LogHAL, Error, "FLinuxSplashState::InitSplashResources() : Splash screen renderer could not be created! SDL_Error: %ls", UTF8_TO_TCHAR(SDL_GetError()))
550     Возвращает false
553   Записывает в SplashTexture значение SDL_CreateTexture(SplashRenderer, SDL_GetPixelFormatDetails(SplashSurface->format)->format, SDL_TEXTUREACCESS_STATIC, SplashSurface->w, SplashSurface->h)
554   Если (SplashTexture == nullptr)
556     Вызывает UE_LOGF(LogHAL, Error, "FLinuxSplashState::InitSplashResources() : Splash screen texture could not be created! SDL_Error: %ls", UTF8_TO_TCHAR(SDL_GetError()))
557     Возвращает false
561   Записывает в ScratchSpace значение reinterpret_cast<unsigned char *>(FMemory::Malloc(SplashHeight*SplashWidth*SplashBPP))
564   Если (GIsEditor)
566     Записывает в SplashTextRects[ SplashTextType::GameName ].Top значение SplashHeight - 60
567     Записывает в SplashTextRects[ SplashTextType::GameName ].Bottom значение SplashHeight - 40
569   Иначе
571     Записывает в SplashTextRects[ SplashTextType::GameName ].Top значение SplashHeight - 60
572     Записывает в SplashTextRects[ SplashTextType::GameName ].Bottom значение SplashHeight - 20
575   Записывает в SplashTextRects[ SplashTextType::GameName ].Left значение 10
576   Записывает в SplashTextRects[ SplashTextType::GameName ].Right значение SplashWidth - 10
579   Записывает в SplashTextRects[ SplashTextType::VersionInfo1 ].Top значение SplashHeight - 35
580   Записывает в SplashTextRects[ SplashTextType::VersionInfo1 ].Bottom значение SplashHeight - 20
581   Записывает в SplashTextRects[ SplashTextType::VersionInfo1 ].Left значение 10
582   Записывает в SplashTextRects[ SplashTextType::VersionInfo1 ].Right значение SplashWidth - 10
585   Записывает в SplashTextRects[ SplashTextType::CopyrightInfo ].Top значение SplashHeight - 16
586   Записывает в SplashTextRects[ SplashTextType::CopyrightInfo ].Bottom значение SplashHeight
587   Записывает в SplashTextRects[ SplashTextType::CopyrightInfo ].Left значение 0
588   Записывает в SplashTextRects[ SplashTextType::CopyrightInfo ].Right значение SplashWidth - 12
591   Записывает в SplashTextRects[ SplashTextType::StartupProgress ].Top значение SplashHeight - 20
592   Записывает в SplashTextRects[ SplashTextType::StartupProgress ].Bottom значение SplashHeight
593   Записывает в SplashTextRects[ SplashTextType::StartupProgress ].Left значение 10
594   Записывает в SplashTextRects[ SplashTextType::StartupProgress ].Right значение SplashWidth - 20
596   Вызывает OpenFonts()
598   Записывает в bStringsChanged значение true
599   Вызывает RenderStrings()
600   Вызывает SDL_ShowWindow(SplashWindow)
601   Вызывает Redraw()
603   Ветка препроцессора — #else
605     Объявляет — SDL_Surface *WindowSurface = SDL_GetWindowSurface( SplashWindow );
606     Если (WindowSurface == nullptr)
608       Вызывает UE_LOGF(LogHAL, Error, "FLinuxSplashState::InitSplashResources() : Splash window surface could not be created! SDL_Error: %ls", UTF8_TO_TCHAR(SDL_GetError()))
609       Возвращает false
612     Вызывает SDL_BlitSurface(SplashSurface, NULL, WindowSurface, NULL)
614     Вызывает SDL_ShowWindow(SplashWindow)
615     Вызывает Pump()
619 Возвращает true
```

<a id="sym-1170896"></a>

## FLinuxSplashState::SetSplashText

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 629 · function

```
void FLinuxSplashState::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

AST · строки 629–638

```
631 Ветка препроцессора — #if WITH_EDITOR
632   Если (!InText.IdenticalTo(SplashText[ InType ], ETextIdenticalModeFlags::LexicalCompareInvariants))
634     Записывает в SplashText[ InType ] значение InText
635     Записывает в bStringsChanged значение true
```

<a id="sym-1170897"></a>

## FLinuxSplashState::Redraw

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 642 · function

```
void FLinuxSplashState::Redraw()
```

AST · строки 642–659

```
644 Ветка препроцессора — #if WITH_EDITOR
645   Если (bNeedsRedraw || bStringsChanged)
647     Вызывает RenderStrings()
648     Вызывает SDL_RenderTexture(SplashRenderer, SplashTexture, NULL, NULL)
649     Вызывает SDL_RenderPresent(SplashRenderer)
650     Записывает в bNeedsRedraw значение false
652   Ветка препроцессора — #else
653     Если (bNeedsRedraw)
655       Вызывает SDL_UpdateWindowSurface(SplashWindow)
656       Записывает в bNeedsRedraw значение false
```

<a id="sym-1170898"></a>

## FLinuxSplashState::Pump

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 662 · function

```
void FLinuxSplashState::Pump()
```

AST · строки 662–677

```
664 Если (SplashWindow)
666   Объявляет — SDL_Event Event;
667   Цикл с условием — while (SDL_PollEvent(&Event))
669     Если ((Event.type == SDL_EVENT_WINDOW_EXPOSED) && (SDL_GetWindowID(SplashWindow) == Event.window.windowID))
671       Записывает в bNeedsRedraw значение true
675   Вызывает Redraw()
```

<a id="sym-1170899"></a>

## FLinuxPlatformSplash::Show

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 684 · function

```
void FLinuxPlatformSplash::Show()
```

AST · строки 684–800

```
687 Если (GSplashState || !FApp::CanEverRender() || FParse::Param(FCommandLine::Get(), TEXT("NOSPLASH")) == true)
689   Завершает вызов без значения
693 Объявляет — FString FinalGameName = FApp::GetProjectName();
694 Если (GIsEditor)
696   Если (!FApp::HasProjectName())
698     Записывает в FinalGameName значение FString("Unreal Editor")
700   Иначе
702     Записывает в FinalGameName значение FString("Unreal Editor - ") + FinalGameName
706 Объявляет — const FText GameName = FText::FromString(FinalGameName);
708 Объявляет — bool IsCustom = false;
711 Объявляет — FString SplashPath;
713 Объявляет — const TCHAR* SplashImage = GIsEditor ? TEXT("EdSplash") : TEXT("Splash");
714 Если (!GetSplashPath(SplashImage, SplashPath, IsCustom))
716   Вызывает UE_LOGF(LogHAL, Warning, "Splash screen image not found.")
717   Завершает вызов без значения
722 Объявляет — FString IconPath;
724 Объявляет — const TCHAR* EditorIcons[] = { TEXT("EdIcon"), TEXT("EdIconDefault"), nullptr };
731 Объявляет — const TCHAR* GameIcons[] = { TEXT("Icon"), TEXT("IconDefault"), nullptr };
738 Объявляет — const TCHAR** IconsToTry = GIsEditor? EditorIcons : GameIcons;
739 Объявляет — bool bIconFound = false;
740 Цикл — for (const TCHAR* IconImage = *IconsToTry; IconImage != nullptr && !bIconFound; IconImage = *(++IconsToTry))
742   Объявляет — bool bDummy;
743   Если (GetSplashPath(IconImage, IconPath, bDummy))
745     Записывает в bIconFound значение true
749 Если (!bIconFound)
751   Вызывает UE_LOGF(LogHAL, Warning, "Game icon not found.")
752   Вызывает IconPath.Reset()
756 Записывает в GSplashState значение new FLinuxSplashState
759 Объявляет — FText AppName;
760 Если ( GIsEditor )
764   Вызывает GSplashState->SetSplashText( SplashTextType::StartupProgress, NSLOCTEXT("UnrealEd", "SplashScreen_InitialStartupProgress", "Loading..." ) )
770   Объявляет — const FText Version = FText::FromString( FEngineVersion::Current().ToString( FEngineBuildSettings::IsPerforceBuild() ? EVersionComponent::Branch : EVersionComponent::Patch ) );
772   Объявляет — FText VersionInfo = FText::Format( NSLOCTEXT( "UnrealEd", "UnrealEdTitleWithVersionNoGameName_F", "Unreal Editor {0}" ), Version );
773   Записывает в AppName значение NSLOCTEXT( "UnrealEd", "UnrealEdTitleNoGameName_F", "Unreal Editor" )
775   Вызывает GSplashState->SetSplashText( SplashTextType::VersionInfo1, VersionInfo )
780   Объявляет — const FText CopyrightInfo = NSLOCTEXT( "UnrealEd", "SplashScreen_CopyrightInfo", "Copyright \u00a9   Epic Games, Inc.   All rights reserved." );
781   Вызывает GSplashState->SetSplashText( SplashTextType::CopyrightInfo, CopyrightInfo )
786   Вызывает GSplashState->SetSplashText( SplashTextType::GameName, GameName )
790 Иначе
790   Если ( !IsCustom )
792     Вызывает GSplashState->SetSplashText( SplashTextType::GameName, GameName )
795 Если (!GSplashState->InitSplashResources(AppName, SplashPath, IconPath))
797   Операция — delete GSplashState
798   Записывает в GSplashState значение nullptr
```

<a id="sym-1170900"></a>

## FLinuxPlatformSplash::Hide

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 806 · function

```
void FLinuxPlatformSplash::Hide()
```

AST · строки 806–810

```
808 Операция — delete GSplashState
809 Записывает в GSplashState значение nullptr
```

<a id="sym-1170901"></a>

## FLinuxPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Private/Linux/LinuxPlatformSplash.cpp, строка 819 · function

```
void FLinuxPlatformSplash::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

AST · строки 819–831

```
821 Если (GSplashState)
825   Если (InType == SplashTextType::CopyrightInfo || GIsEditor)
827     Вызывает GSplashState->SetSplashText(InType, InText)
829   Вызывает GSplashState->Pump()
```

<a id="sym-1170902"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogLinuxWindow)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170903"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogLinuxWindowType)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170904"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogLinuxWindowEvent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1170905"></a>

## FLinuxWindow::~FLinuxWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 31 · function

```
FLinuxWindow::~FLinuxWindow()
```

AST · строки 31–36

```
32 Пустое тело функции.
```

<a id="sym-1170906"></a>

## FLinuxWindow::Make

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 38 · function

```
TSharedRef<FLinuxWindow> FLinuxWindow::Make()
```

AST · строки 38–43

```
42 Возвращает MakeShareable( new FLinuxWindow() )
```

<a id="sym-1170907"></a>

## FLinuxWindow::FLinuxWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 45 · function

```
FLinuxWindow::FLinuxWindow()
```

AST · строки 45–65

```
46 Инициализирует — : HWnd(NULL) , WindowMode( EWindowMode::Windowed ) , bIsVisible( false ) , bWasFullscreen( false ) , bIsPopupWindow(false) , bIsTooltipWindow(false) , bIsConsoleWindow(false) , bIsDialogWindow(false) , bIsNotificationWindow(false) , bIsTopLevelWindow(false) , bIsDragAndDropWindow(false) , bIsUtilityWindow(false) , bIsPointerInsideWindow(false) , LeftBorderWidth(0) , TopBorderHeight(0) , bValidNativePropertiesCache(false) , DPIScaleFactor(1.0f)
64 Записывает в PreFullscreenWindowRect.left значение PreFullscreenWindowRect.top = PreFullscreenWindowRect.right = PreFullscreenWindowRect.bottom = 0
```

<a id="sym-1170908"></a>

## FLinuxWindow::GetHWnd

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 67 · function

```
SDL_HWindow FLinuxWindow::GetHWnd() const
```

AST · строки 67–70

```
69 Возвращает HWnd
```

<a id="sym-1170909"></a>

## FLinuxWindow::Initialize

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 73 · function

```
void FLinuxWindow::Initialize(FLinuxApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FLinuxWindow> & InParent,const bool bShowImmediately)
```

AST · строки 73–529

```
75 Записывает в Definition значение InDefinition
76 Записывает в OwningApplication значение Application
77 Записывает в ParentWindow значение InParent
79 Если (!FPlatformApplicationMisc::InitSDL())
81   Вызывает UE_LOGF(LogInit, Fatal, "FLinuxWindow::Initialize() : InitSDL() failed, cannot initialize window.")
83   Завершает вызов без значения
86 Ветка препроцессора — #if DO_CHECK
87   Объявляет — uint32 InitializedSubsystems = SDL_WasInit(SDL_INIT_VIDEO);
88   Вызывает check(InitializedSubsystems & SDL_INIT_VIDEO)
94 Записывает в RegionWidth значение RegionHeight = INDEX_NONE
96 Объявляет — const float XInitialRect = Definition->XDesiredPositionOnScreen;
97 Объявляет — const float YInitialRect = Definition->YDesiredPositionOnScreen;
99 Объявляет — const float WidthInitial = Definition->WidthDesiredOnScreen;
100 Объявляет — const float HeightInitial = Definition->HeightDesiredOnScreen;
103 Объявляет — float XCenter = XInitialRect + WidthInitial / 2.0f;
104 Объявляет — float YCenter = YInitialRect + HeightInitial / 2.0f;
105 Записывает в DPIScaleFactor значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(XCenter, YCenter)
107 Объявляет — int32 X = FMath::TruncToInt( XInitialRect + 0.5f );
108 Объявляет — int32 Y = FMath::TruncToInt( YInitialRect + 0.5f );
109 Объявляет — int32 ClientWidth = FMath::TruncToInt( WidthInitial + 0.5f );
110 Объявляет — int32 ClientHeight = FMath::TruncToInt( HeightInitial + 0.5f );
114 Записывает в ClientWidth значение FMath::Max(ClientWidth, 1)
115 Записывает в ClientHeight значение FMath::Max(ClientHeight, 1)
116 Объявляет — int32 WindowWidth = ClientWidth;
117 Объявляет — int32 WindowHeight = ClientHeight;
122 Объявляет — bool bIsResizable = false;
124 Объявляет — SDL_PropertiesID Props = SDL_CreateProperties();
125 Вызывает SDL_SetStringProperty( Props, SDL_PROP_WINDOW_CREATE_TITLE_STRING, TCHAR_TO_ANSI( *Definition->Title ) )
126 Вызывает SDL_SetNumberProperty( Props, SDL_PROP_WINDOW_CREATE_WIDTH_NUMBER, ClientWidth )
127 Вызывает SDL_SetNumberProperty( Props, SDL_PROP_WINDOW_CREATE_HEIGHT_NUMBER, ClientHeight )
129 Вызывает SDL_SetBooleanProperty(Props, SDL_PROP_WINDOW_CREATE_HIDDEN_BOOLEAN, true)
133 Вызывает SDL_SetBooleanProperty(Props, SDL_PROP_WINDOW_CREATE_CONSTRAIN_POPUP_BOOLEAN, false)
135 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "Linux Window: X=%d Y=%d, Width=%d, Height=%d", X, Y, ClientWidth, ClientHeight)
136 Выбор ветви — switch(FLinuxPlatformApplicationMisc::WindowStyle())
138   Ветка SDL_WINDOW_VULKAN
139     Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_VULKAN_BOOLEAN, true )
140     Выходит из ближайшего цикла или switch — break;
141   Ветка SDL_WINDOW_OPENGL
142     Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_OPENGL_BOOLEAN, true )
143     Выходит из ближайшего цикла или switch — break;
146 Если (Definition->IsRegularWindow && Definition->HasSizingFrame)
148   Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_RESIZABLE_BOOLEAN, true )
149   Записывает в bIsResizable значение true
152 Объявляет — const bool bShouldActivate = Definition->ActivationPolicy != EWindowActivationPolicy::Never;
153 Объявляет — const char *SDLWindowType = nullptr;
158 Если (!Definition->HasOSWindowBorder && (Definition->Type == EWindowType::ToolTip || (!InParent.IsValid() && !Definition->AcceptsInput)) && // tooltips can be interactive Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && !Definition->IsModalWindow && !Definition->IsRegularWindow && Definition->SizeWillChangeOften)
167   Объявляет — SDL_Window* TooltipParent = InParent.IsValid() ? InParent->GetHWnd() : SDL_GetMouseFocus();
168   Если (TooltipParent)
170     Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN, true )
171     Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, TooltipParent )
173   Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_FOCUSABLE_BOOLEAN, false )
174   Записывает в bIsTooltipWindow значение true
175   Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a Tooltip Window ***")
178 Иначе
178   Если (InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && !Definition->IsModalWindow && !Definition->IsRegularWindow && !bShouldActivate && Definition->SizeWillChangeOften)
184     Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, InParent->GetHWnd() )
189     Если (FLinuxPlatformApplicationMisc::IsUsingWayland())
191       Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MENU_BOOLEAN, true )
192       Записывает в bIsPopupWindow значение true
194     Иначе
196       Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_UTILITY_BOOLEAN, true )
198     Записывает в bIsNotificationWindow значение true
199     Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a Notification Window ***")
202   Иначе
202     Если (InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && Definition->IsModalWindow && !Definition->IsRegularWindow && bShouldActivate && !Definition->SizeWillChangeOften)
208       Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MODAL_BOOLEAN, true )
209       Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, InParent->GetHWnd() )
210       Записывает в bIsNotificationWindow значение true
211       Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is another Notification Window ***")
213     Иначе
213       Если (!InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && !Definition->IsModalWindow && !Definition->IsRegularWindow && !bShouldActivate && Definition->SizeWillChangeOften && Definition->Type == EWindowType::Notification)
221         Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_UTILITY_BOOLEAN, true )
222         Записывает в bIsNotificationWindow значение true
223         Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a parentless Notification Window ***")
226       Иначе
226         Если (InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && !Definition->IsModalWindow && !Definition->IsRegularWindow && bShouldActivate && !Definition->SizeWillChangeOften)
232           Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_TRANSPARENT_BOOLEAN, true )
233           Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN, true )
234           Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, InParent->GetHWnd() )
242           Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MENU_BOOLEAN, true )
243           Записывает в bIsPopupWindow значение true
244           Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a Popup Menu Window ***")
247         Иначе
247           Если ( InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && !Definition->IsModalWindow && !Definition->IsRegularWindow && !bShouldActivate && !Definition->SizeWillChangeOften)
253             Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_TRANSPARENT_BOOLEAN, true )
254             Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN, true )
257             Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, InParent->GetHWnd() )
258             Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MENU_BOOLEAN, true )
259             Записывает в bIsConsoleWindow значение true
260             Записывает в bIsPopupWindow значение true
261             Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a Console Window ***")
264           Иначе
264             Если (!InParent.IsValid() && !Definition->HasOSWindowBorder && !Definition->AcceptsInput && Definition->IsTopmostWindow && !Definition->AppearsInTaskbar && !Definition->HasSizingFrame && !Definition->IsModalWindow && !Definition->IsRegularWindow && !bShouldActivate && !Definition->SizeWillChangeOften)
271               Записывает в SDLWindowType значение "_NET_WM_WINDOW_TYPE_DND"
272               Записывает в bIsDragAndDropWindow значение true
273               Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a Drag and Drop Window ***")
276             Иначе
276               Если (InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && Definition->AppearsInTaskbar && Definition->IsModalWindow && Definition->IsRegularWindow && bShouldActivate && !Definition->SizeWillChangeOften)
282                 Записывает в SDLWindowType значение "_NET_WM_WINDOW_TYPE_DIALOG"
283                 Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MODAL_BOOLEAN, true )
284                 Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, InParent->GetHWnd() )
285                 Записывает в bIsDialogWindow значение true
286                 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a Modal Dialog Window ***")
289               Иначе
289                 Если (InParent.IsValid() && !Definition->HasOSWindowBorder && Definition->AcceptsInput && !Definition->IsTopmostWindow && Definition->AppearsInTaskbar && Definition->HasSizingFrame && !Definition->IsModalWindow && Definition->IsRegularWindow && bShouldActivate && !Definition->SizeWillChangeOften)
295                   Записывает в bIsUtilityWindow значение true
296                   Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is a BP, Cascade, etc. Window ***")
298                 Иначе
300                   Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "*** New Window is TopLevel Window ***")
301                   Записывает в bIsTopLevelWindow значение true
304 Если ( !Definition->HasOSWindowBorder )
306   Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN, true )
308   Если (Definition->IsTopmostWindow)
310     Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_ALWAYS_ON_TOP_BOOLEAN, true )
315   Если (!Definition->AppearsInTaskbar && !Definition->IsModalWindow && !bIsNotificationWindow && !SDL_GetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MENU_BOOLEAN, false ) && !SDL_GetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN, false ))
320     Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_UTILITY_BOOLEAN, true )
332 Если (bIsUtilityWindow || bIsDialogWindow || bIsConsoleWindow)
334   Вызывает SDL_SetPointerProperty( Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, InParent->GetHWnd() )
335   Если (Definition->IsModalWindow)
337     Вызывает SDL_SetBooleanProperty( Props, SDL_PROP_WINDOW_CREATE_MODAL_BOOLEAN, true )
342 Если (SDLWindowType != nullptr)
344   Вызывает SDL_SetHint(SDL_HINT_X11_WINDOW_TYPE, SDLWindowType)
348 Объявляет — int32 ToParentX = 0;
349 Объявляет — int32 ToParentY = 0;
350 Объявляет — SDL_Window* ParentHWnd = InParent.IsValid() ? InParent->GetHWnd() : nullptr;
351 Если (!ParentHWnd)
355   Записывает в ParentHWnd значение static_cast<SDL_Window*>(SDL_GetPointerProperty(Props, SDL_PROP_WINDOW_CREATE_PARENT_POINTER, nullptr))
357 Если (ParentHWnd)
359   Вызывает GetParentRelativeOffset(Props, ParentHWnd, ToParentX, ToParentY)
362 Объявляет — const int32 CreateX = X + ToParentX;
363 Объявляет — const int32 CreateY = Y + ToParentY;
364 Вызывает SDL_SetNumberProperty( Props, SDL_PROP_WINDOW_CREATE_X_NUMBER, CreateX )
365 Вызывает SDL_SetNumberProperty( Props, SDL_PROP_WINDOW_CREATE_Y_NUMBER, CreateY )
369 Если (UE_LOG_ACTIVE(LogLinuxWindowType, Verbose))
371   Если (ParentHWnd)
373     Объявляет — int32 ParentScreenX = 0;
374     Объявляет — int32 ParentScreenY = 0;
375     Вызывает SDL_GetWindowPosition(ParentHWnd, &ParentScreenX, &ParentScreenY)
376     Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "Window create coords: req_abs=(%d,%d) parent=%p parent_pos=(%d,%d) to_parent_offset=(%d,%d) create_xy=(%d,%d)", X, Y, ParentHWnd, ParentScreenX, ParentScreenY, ToParentX, ToParentY, CreateX, CreateY)
380   Иначе
382     Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "Window create coords: req_abs=(%d,%d) no parent, create_xy=(%d,%d)", X, Y, CreateX, CreateY)
388 Записывает в HWnd значение SDL_CreateWindowWithProperties( Props )
389 Вызывает SDL_DestroyProperties( Props )
391 Если (HWnd && UE_LOG_ACTIVE(LogLinuxWindowType, Verbose))
393   Объявляет — int32 PostCreateX = 0;
394   Объявляет — int32 PostCreateY = 0;
395   Вызывает SDL_GetWindowPosition(HWnd, &PostCreateX, &PostCreateY)
396   Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "Window create coords: post-create SDL_GetWindowPosition=(%d,%d) (sdl_id=%u)", PostCreateX, PostCreateY, SDL_GetWindowID(HWnd))
403 Если (HWnd)
405   Вызывает SDL_SetBooleanProperty(SDL_GetWindowProperties(HWnd), "UE.window.present_enabled", false)
409 Если (SDLWindowType != nullptr)
411   Вызывает SDL_ResetHint(SDL_HINT_X11_WINDOW_TYPE)
415 Если (HWnd == nullptr)
417   Объявляет — FString ErrorMessage;
419   Записывает в ErrorMessage значение FText::Format(LOCTEXT("SDLWindowCreationFailedLinuxFmt", "Window creation failed (SDL error: '{0}'')"), FText::FromString(UTF8_TO_TCHAR(SDL_GetError()))).ToString()
420   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ErrorMessage, *LOCTEXT("SDLWindowCreationFailedLinuxTitle", "Unable to create an SDL window.").ToString())
423   Вызывает checkf(false, TEXT("%s"), *ErrorMessage)
425   Завершает вызов без значения
430 Если (Definition->AcceptsInput)
432   Вызывает SDL_StartTextInput(HWnd)
436 Объявляет — const bool bIsMinSizeSet = Definition->SizeLimits.GetMinWidth().IsSet() && Definition->SizeLimits.GetMinHeight().IsSet();
437 Объявляет — const bool bIsMaxSizeSet = Definition->SizeLimits.GetMaxWidth().IsSet() && Definition->SizeLimits.GetMaxHeight().IsSet();
439 Если (bIsResizable && !bIsMinSizeSet)
443   Вызывает SDL_SetWindowMinimumSize(HWnd, DefaultMinWindowWidth, DefaultMinWindowHeight)
445 Иначе
445   Если (bIsMinSizeSet)
447     Вызывает SDL_SetWindowMinimumSize(HWnd, (int)*Definition->SizeLimits.GetMinWidth(), (int)*Definition->SizeLimits.GetMinHeight())
450 Если (bIsMaxSizeSet)
452   Вызывает SDL_SetWindowMaximumSize(HWnd, (int)*Definition->SizeLimits.GetMaxWidth(), (int)*Definition->SizeLimits.GetMaxHeight())
455 Если (Definition->AppearsInTaskbar)
458   Объявляет — const FText GameName = FText::FromString(FApp::GetProjectName());
459   Объявляет — FString Iconpath;
460   Объявляет — SDL_Surface *IconImage = nullptr;
462   Если (!GameName.IsEmpty())
464     Если (GIsEditor)
466       Записывает в Iconpath значение FPaths::ProjectContentDir() / TEXT("Splash/EdIcon.bmp")
468     Иначе
470       Записывает в Iconpath значение FPaths::ProjectContentDir() / TEXT("Splash/Icon.bmp")
473     Записывает в Iconpath значение FPaths::FPaths::ConvertRelativePathToFull(Iconpath)
474     Если (IFileManager::Get().FileSize(*Iconpath) != -1)
476       Записывает в IconImage значение SDL_LoadBMP(TCHAR_TO_UTF8(*Iconpath))
480   Если (IconImage == nullptr)
483     Если (GIsEditor)
485       Записывает в Iconpath значение FPaths::EngineContentDir() / TEXT("Splash/EdIconDefault.bmp")
487     Иначе
489       Записывает в Iconpath значение FPaths::EngineContentDir() / TEXT("Splash/IconDefault.bmp")
492     Записывает в Iconpath значение FPaths::FPaths::ConvertRelativePathToFull(Iconpath)
493     Если (IFileManager::Get().FileSize(*Iconpath) != -1)
495       Записывает в IconImage значение SDL_LoadBMP(TCHAR_TO_UTF8(*Iconpath))
499   Если (IconImage != nullptr)
501     Вызывает SDL_SetWindowIcon(HWnd, IconImage)
503     Вызывает SDL_DestroySurface(IconImage)
504     Записывает в IconImage значение nullptr
508 Вызывает SDL_SetWindowHitTest( HWnd, FLinuxWindow::HitTest, this )
510 Записывает в VirtualWidth значение ClientWidth
511 Записывает в VirtualHeight значение ClientHeight
514 Вызывает CacheNativeProperties()
520 Вызывает ReshapeWindow( X, Y, ClientWidth, ClientHeight )
522 Если ( Definition->TransparencySupport == EWindowTransparency::PerWindow )
524   Вызывает SetOpacity( Definition->Opacity )
528 Записывает в WindowSDLID значение SDL_GetWindowID( HWnd )
```

<a id="sym-1170910"></a>

## FLinuxWindow::HitTest

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 531 · function

```
SDL_HitTestResult FLinuxWindow::HitTest(SDL_Window * SDLwin,const SDL_Point * point,void * data)
```

AST · строки 531–570

```
533 Объявляет — FLinuxWindow *pself = static_cast<FLinuxWindow *>( data );
534 Объявляет — TSharedPtr< FLinuxWindow > self = pself->OwningApplication->FindWindowBySDLWindow( SDLwin );
535 Если ( !self.IsValid() )
539   Если (pself->GetHWnd() == SDLwin)
541     Возвращает SDL_HITTEST_NORMAL
544   Вызывает UE_LOGF(LogLinuxWindow, Warning, "BAD HIT TEST EVENT: SDL window = %p\n", SDLwin)
545   Возвращает SDL_HITTEST_NORMAL
548 Объявляет — EWindowZone::Type eventZone = pself->OwningApplication->WindowHitTest( self, point->x, point->y );
550 Объявляет — static const SDL_HitTestResult Results[] = { SDL_HITTEST_NORMAL, SDL_HITTEST_NORMAL, SDL_HITTEST_RESIZE_TOPLEFT, SDL_HITTEST_RESIZE_TOP, SDL_HITTEST_RESIZE_TOPRIGHT, SDL_HITTEST_RESIZE_LEFT, SDL_HITTEST_RESIZE_RIGHT, SDL_HITTEST_RESIZE_BOTTOMLEFT, SDL_HITTEST_RESIZE_BOTTOM, SDL_HITTEST_RESIZE_BOTTOMRIGHT, SDL_HITTEST_DRAGGABLE, SDL_HITTEST_NORMAL, SDL_HITTEST_NORMAL, SDL_HITTEST_NORMAL, SDL_HITTEST_NORMAL };
569 Возвращает Results[eventZone]
```

<a id="sym-1170911"></a>

## FLinuxWindow::ConvertToParentRelativePosition

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 572 · function

```
void FLinuxWindow::ConvertToParentRelativePosition(SDL_Window * ThisWindow,int32 & X,int32 & Y)
```

AST · строки 572–591

```
576 Объявляет — SDL_Window* Current = ThisWindow;
577 Цикл с условием — while (SDL_GetWindowFlags(Current) & (SDL_WINDOW_POPUP_MENU | SDL_WINDOW_TOOLTIP))
579   Объявляет — SDL_Window* Parent = SDL_GetWindowParent(Current);
580   Если (!Parent)
582     Выходит из ближайшего цикла или switch — break;
585   Объявляет — int32 ParentX, ParentY;
586   Вызывает SDL_GetWindowPosition(Parent, &ParentX, &ParentY)
587   Обновляет X операцией -= с ParentX
588   Обновляет Y операцией -= с ParentY
589   Записывает в Current значение Parent
```

<a id="sym-1170912"></a>

## FLinuxWindow::GetParentRelativeOffset

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 593 · function

```
void FLinuxWindow::GetParentRelativeOffset(SDL_PropertiesID Props,SDL_Window * StartParent,int32 & X,int32 & Y)
```

AST · строки 593–611

```
595 Записывает в X значение 0
596 Записывает в Y значение 0
601 Если (StartParent != nullptr && (SDL_GetBooleanProperty(Props, SDL_PROP_WINDOW_CREATE_MENU_BOOLEAN, false) || SDL_GetBooleanProperty(Props, SDL_PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN, false)))
605   Объявляет — int32 ParentX, ParentY;
606   Вызывает SDL_GetWindowPosition(StartParent, &ParentX, &ParentY)
607   Обновляет X операцией -= с ParentX
608   Обновляет Y операцией -= с ParentY
609   Вызывает ConvertToParentRelativePosition(StartParent, X, Y)
```

<a id="sym-1170913"></a>

## FLinuxWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 614 · function

```
void FLinuxWindow::MoveWindowTo(int32 X,int32 Y)
```

AST · строки 614–668

```
618 Если (FLinuxPlatformApplicationMisc::IsUsingWayland() && !(SDL_GetWindowFlags(HWnd) & (SDL_WINDOW_POPUP_MENU | SDL_WINDOW_TOOLTIP)))
621   Вызывает SDL_SetWindowPosition(HWnd, 0, 0)
622   Объявляет — TSharedPtr<FLinuxWindow> LinuxWindow = OwningApplication->FindWindowBySDLWindow(HWnd);
623   Если (LinuxWindow)
625     Вызывает OwningApplication->GetMessageHandler()->OnMovedWindow(LinuxWindow.ToSharedRef(), 0, 0)
627   Завершает вызов без значения
630 Объявляет — const int32 RequestedAbsX = X;
631 Объявляет — const int32 RequestedAbsY = Y;
634 Вызывает ConvertToParentRelativePosition(HWnd, X, Y)
638 Если (UE_LOG_ACTIVE(LogLinuxWindow, Verbose))
640   Объявляет — int32 ParentScreenX = 0;
641   Объявляет — int32 ParentScreenY = 0;
642   Объявляет — SDL_Window* WalkParent = SDL_GetWindowParent(HWnd);
643   Если (WalkParent)
645     Вызывает SDL_GetWindowPosition(WalkParent, &ParentScreenX, &ParentScreenY)
647   Объявляет — const SDL_WindowFlags HwndFlags = SDL_GetWindowFlags(HWnd);
648   Вызывает UE_LOGF(LogLinuxWindow, Verbose, "MoveWindowTo wid=%u flags=0x%llx req_abs=(%d,%d) parent_pos=(%d,%d) parent_relative=(%d,%d)", SDL_GetWindowID(HWnd), static_cast<unsigned long long>(HwndFlags), RequestedAbsX, RequestedAbsY, ParentScreenX, ParentScreenY, X, Y)
657 Если (UE_USING_BORDERS_AWARE_SDL)
659   Вызывает SDL_SetWindowPosition( HWnd, X, Y )
661 Иначе
664   Вызывает checkf(bValidNativePropertiesCache, TEXT("Attempted to use border sizes too early, native properties aren't yet cached. Review the flow"))
666   Вызывает SDL_SetWindowPosition( HWnd, X - LeftBorderWidth, Y - TopBorderHeight )
```

<a id="sym-1170914"></a>

## FLinuxWindow::BringToFront

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 676 · function

```
void FLinuxWindow::BringToFront(bool bForce)
```

AST · строки 676–688

```
680 Если (bForce)
682   Вызывает SDL_RaiseWindow(HWnd)
684 Иначе
686   Вызывает Show()
```

<a id="sym-1170915"></a>

## FLinuxWindow::Destroy

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 691 · function

```
void FLinuxWindow::Destroy()
```

AST · строки 691–713

```
693 Если (HWnd)
695   Вызывает OwningApplication->RemoveRevertFocusWindow( HWnd )
696   Вызывает OwningApplication->RemoveEventWindow( HWnd )
697   Вызывает OwningApplication->RemoveNotificationWindow( HWnd )
699   Вызывает UE_LOGF(LogLinuxWindow, Verbose, "Requesting SDL_DestroyWindow(%p) once RHI surface refs are released", HWnd)
704   Вызывает SDL_SetBooleanProperty(SDL_GetWindowProperties(HWnd), "UE.window.present_enabled", false)
708   Вызывает SDL_SetWindowHitTest(HWnd, nullptr, nullptr)
710   Вызывает FLinuxPlatformApplicationMisc::DeferDestroyWindow(HWnd)
711   Записывает в HWnd значение nullptr
```

<a id="sym-1170916"></a>

## FLinuxWindow::Minimize

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 716 · function

```
void FLinuxWindow::Minimize()
```

Передаёт управление SDL_MinimizeWindow с аргументами  HWnd . Сам вызов записан как отдельная инструкция.

AST · строки 716–719

```
718 Вызывает SDL_MinimizeWindow( HWnd )
```

<a id="sym-1170917"></a>

## FLinuxWindow::Maximize

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 722 · function

```
void FLinuxWindow::Maximize()
```

Передаёт управление SDL_MaximizeWindow с аргументами  HWnd . Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает SDL_MaximizeWindow( HWnd )
```

<a id="sym-1170918"></a>

## FLinuxWindow::Restore

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 728 · function

```
void FLinuxWindow::Restore()
```

AST · строки 728–740

```
732 Если (SDL_GetWindowFlags(HWnd) & SDL_WINDOW_FULLSCREEN)
734   Вызывает SDL_SetWindowFullscreen(HWnd, false)
736 Иначе
738   Вызывает SDL_RestoreWindow(HWnd)
```

<a id="sym-1170919"></a>

## FLinuxWindow::Show

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 750 · function

```
void FLinuxWindow::Show()
```

AST · строки 750–782

```
752 Если ( IsMinimized() )
754   Вызывает Restore()
757 Если (!HWnd)
759   Записывает в bIsVisible значение true
760   Завершает вызов без значения
763 Вызывает FLinuxPlatformApplicationMisc::CancelDeferredHideWindow(HWnd)
765 Если ((SDL_GetWindowFlags(HWnd) & SDL_WINDOW_HIDDEN) != 0)
767   Вызывает SDL_ShowWindow(HWnd)
770   Вызывает SDL_SetBooleanProperty(SDL_GetWindowProperties(HWnd), "UE.window.swapchain_needs_recreate", true)
773 Вызывает SDL_SetBooleanProperty(SDL_GetWindowProperties(HWnd), "UE.window.present_enabled", true)
776 Если (FLinuxPlatformApplicationMisc::IsUsingWayland())
778   Вызывает SDL_SetBooleanProperty(SDL_GetWindowProperties(HWnd), "UE.wayland.skip_surface_detach", true)
781 Записывает в bIsVisible значение true
```

<a id="sym-1170920"></a>

## FLinuxWindow::Hide

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 791 · function

```
void FLinuxWindow::Hide()
```

AST · строки 791–808

```
793 Если (!HWnd)
795   Завершает вызов без значения
798 Если (SDL_GetWindowFlags(HWnd) & SDL_WINDOW_HIDDEN)
800   Записывает в bIsVisible значение false
801   Завершает вызов без значения
804 Вызывает SDL_SetBooleanProperty(SDL_GetWindowProperties(HWnd), "UE.window.present_enabled", false)
805 Вызывает FLinuxPlatformApplicationMisc::DeferHideWindow(HWnd)
807 Записывает в bIsVisible значение false
```

<a id="sym-1170921"></a>

## GetBestFullscreenResolution

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 811 · function

```
void GetBestFullscreenResolution(SDL_HWindow hWnd,int32 * pWidth,int32 * pHeight)
```

AST · строки 811–849

```
813 Объявляет — uint32 InitializedMode = false;
814 Объявляет — uint32 BestWidth = 0;
815 Объявляет — uint32 BestHeight = 0;
816 Объявляет — uint32 ModeIndex = 0;
818 Объявляет — int32 DisplayIndex = SDL_GetDisplayForWindow( hWnd );
819 Если ( DisplayIndex < 0 )
821   Записывает в DisplayIndex значение 0
824 Объявляет — int NumModes = 0;
825 Объявляет — SDL_DisplayMode** Modes = SDL_GetFullscreenDisplayModes(DisplayIndex, &NumModes);
826 Если (Modes)
828   Цикл — for (int i = 0; i < NumModes; ++i)
830     Объявляет — SDL_DisplayMode* Mode = Modes[i];
831     Объявляет — bool IsEqualOrBetterWidth = FMath::Abs((int32)Mode->w - (int32)(*pWidth)) <= FMath::Abs((int32)BestWidth - (int32)(*pWidth ));
832     Объявляет — bool IsEqualOrBetterHeight = FMath::Abs((int32)Mode->h - (int32)(*pHeight)) <= FMath::Abs((int32)BestHeight - (int32)(*pHeight));
833     Если (!InitializedMode || (IsEqualOrBetterWidth && IsEqualOrBetterHeight))
835       Записывает в BestWidth значение Mode->w
836       Записывает в BestHeight значение Mode->h
837       Записывает в InitializedMode значение true
842   Вызывает SDL_free(Modes)
845 Вызывает check(InitializedMode)
847 Записывает в *pWidth значение BestWidth
848 Записывает в *pHeight значение BestHeight
```

<a id="sym-1170922"></a>

## FLinuxWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 851 · function

```
void FLinuxWindow::ReshapeWindow(int32 NewX,int32 NewY,int32 NewWidth,int32 NewHeight)
```

AST · строки 851–953

```
855 Записывает в NewWidth значение FMath::Max(NewWidth, 1)
856 Записывает в NewHeight значение FMath::Max(NewHeight, 1)
865 Объявляет — TSharedPtr< FLinuxWindow > LinuxWindow = OwningApplication->FindWindowBySDLWindow(HWnd);
866 Если ( LinuxWindow )
868   Вызывает OwningApplication->GetMessageHandler()->OnResizingWindow( LinuxWindow.ToSharedRef() )
871 Выбор ветви — switch( WindowMode )
877   Ветка EWindowMode::Fullscreen
878   Ветка EWindowMode::WindowedFullscreen
881     Вызывает SDL_SetWindowFullscreen( HWnd, true )
882     Вызывает SDL_SyncWindow( HWnd )
883     Записывает в bWasFullscreen значение true
885     Выходит из ближайшего цикла или switch — break;
887   Ветка EWindowMode::Windowed
890     Вызывает ConvertToParentRelativePosition(HWnd, NewX, NewY)
892     Если (UE_USING_BORDERS_AWARE_SDL == 0 && Definition->HasOSWindowBorder)
895       Вызывает checkf(bValidNativePropertiesCache, TEXT("Attempted to use border sizes too early, native properties aren't yet cached. Review the flow"))
896       Обновляет NewX операцией -= с LeftBorderWidth
897       Обновляет NewY операцией -= с TopBorderHeight
901     Объявляет — const bool bIsWaylandToplevel = FLinuxPlatformApplicationMisc::IsUsingWayland() && !(SDL_GetWindowFlags(HWnd) & (SDL_WINDOW_POPUP_MENU | SDL_WINDOW_TOOLTIP));
908     Вызывает SDL_SetWindowSize( HWnd, NewWidth, NewHeight )
914     Объявляет — const bool bIsWaylandPopup = FLinuxPlatformApplicationMisc::IsUsingWayland() && !bIsWaylandToplevel;
915     Если (bIsWaylandPopup)
917       Вызывает SDL_SyncWindow( HWnd )
920     Если (!bIsWaylandToplevel)
922       Вызывает SDL_SetWindowPosition( HWnd, NewX, NewY )
924     Иначе
931       Если (LinuxWindow)
933         Вызывает OwningApplication->GetMessageHandler()->OnMovedWindow(LinuxWindow.ToSharedRef(), 0, 0)
936     Вызывает SDL_SetWindowFullscreen(HWnd, false)
937     Вызывает SDL_SyncWindow( HWnd )
939     Записывает в bWasFullscreen значение false
942     Выходит из ближайшего цикла или switch — break;
945 Записывает в RegionWidth значение NewWidth
946 Записывает в RegionHeight значение NewHeight
947 Записывает в VirtualWidth значение NewWidth
948 Записывает в VirtualHeight значение NewHeight
```

<a id="sym-1170923"></a>

## FLinuxWindow::SetWindowMode

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 956 · function

```
void FLinuxWindow::SetWindowMode(EWindowMode::Type NewWindowMode)
```

AST · строки 956–1019

```
958 Если ( NewWindowMode != WindowMode )
960   Выбор ветви — switch( NewWindowMode )
966     Ветка EWindowMode::Fullscreen
967     Ветка EWindowMode::WindowedFullscreen
969       Если ( bWasFullscreen != true )
971         Объявляет — TSharedPtr< FLinuxWindow > LinuxWindow = OwningApplication->FindWindowBySDLWindow(HWnd);
972         Если ( LinuxWindow )
974           Вызывает OwningApplication->GetMessageHandler()->OnResizingWindow( LinuxWindow.ToSharedRef() )
977         Вызывает SDL_SetWindowFullscreen( HWnd, true )
978         Вызывает SDL_SyncWindow( HWnd )
979         Записывает в bWasFullscreen значение true
981         Если ( LinuxWindow )
983           Вызывает OwningApplication->GetMessageHandler()->OnSizeChanged( LinuxWindow.ToSharedRef(), VirtualWidth, VirtualHeight, // bWasMinimized false )
993       Выходит из ближайшего цикла или switch — break;
995     Ветка EWindowMode::Windowed
1000       Объявляет — int SmallerWidth = FMath::Max(100, VirtualWidth - 100);
1001       Объявляет — int SmallerHeight = FMath::Max(100, VirtualHeight - 100);
1002       Вызывает SDL_SetWindowSize(HWnd, SmallerWidth, SmallerHeight)
1004       Вызывает SDL_SetWindowFullscreen( HWnd, false )
1005       Вызывает SDL_SetWindowBordered( HWnd, true )
1007       Вызывает SDL_SetWindowMouseGrab( HWnd, false )
1009       Вызывает SDL_SyncWindow( HWnd )
1011       Записывает в bWasFullscreen значение false
1013       Выходит из ближайшего цикла или switch — break;
1017   Записывает в WindowMode значение NewWindowMode
```

<a id="sym-1170924"></a>

## FLinuxWindow::AdjustCachedSize

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1024 · function

```
void FLinuxWindow::AdjustCachedSize(FVector2D & Size) const
```

AST · строки 1024–1055

```
1026 Если ( Definition.IsValid() && Definition->SizeWillChangeOften )
1028   Записывает в Size значение FVector2D( VirtualWidth, VirtualHeight )
1030 Иначе
1030   Если ( HWnd )
1032     Объявляет — int SizeW, SizeH;
1034     Вызывает SDL_GetWindowSize( HWnd, &SizeW, &SizeH )
1053     Записывает в Size значение FVector2D( SizeW, SizeH )
```

<a id="sym-1170925"></a>

## FLinuxWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1057 · function

```
bool FLinuxWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

AST · строки 1057–1073

```
1059 Объявляет — SDL_Rect DisplayRect;
1061 Объявляет — int DisplayIdx = SDL_GetDisplayForWindow(HWnd);
1062 Если (DisplayIdx >= 0 && SDL_GetDisplayBounds(DisplayIdx, &DisplayRect))
1064   Записывает в X значение DisplayRect.x
1065   Записывает в Y значение DisplayRect.y
1066   Записывает в Width значение DisplayRect.w
1067   Записывает в Height значение DisplayRect.h
1069   Возвращает true
1072 Возвращает false
```

<a id="sym-1170926"></a>

## FLinuxWindow::IsMaximized

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1076 · function

```
bool FLinuxWindow::IsMaximized() const
```

AST · строки 1076–1081

```
1079 Объявляет — const SDL_WindowFlags Flags = SDL_GetWindowFlags(HWnd);
1080 Возвращает (Flags & (SDL_WINDOW_MAXIMIZED | SDL_WINDOW_FULLSCREEN)) != 0
```

<a id="sym-1170927"></a>

## FLinuxWindow::IsMinimized

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1084 · function

```
bool FLinuxWindow::IsMinimized() const
```

AST · строки 1084–1087

```
1086 Возвращает SDL_GetWindowFlags(HWnd) & SDL_WINDOW_MINIMIZED || SDL_GetWindowFlags(HWnd) & SDL_WINDOW_HIDDEN
```

<a id="sym-1170928"></a>

## FLinuxWindow::IsVisible

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1090 · function

```
bool FLinuxWindow::IsVisible() const
```

AST · строки 1090–1093

```
1092 Возвращает bIsVisible
```

<a id="sym-1170929"></a>

## FLinuxWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1096 · function

```
bool FLinuxWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

AST · строки 1096–1102

```
1098 Вызывает SDL_GetWindowPosition(HWnd, &X, &Y)
1099 Вызывает SDL_GetWindowSize(HWnd, &Width, &Height)
1101 Возвращает true
```

<a id="sym-1170930"></a>

## FLinuxWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1105 · function

```
void FLinuxWindow::SetWindowFocus()
```

AST · строки 1105–1112

```
1106 Пустое тело функции.
```

<a id="sym-1170931"></a>

## FLinuxWindow::SetOpacity

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1119 · function

```
void FLinuxWindow::SetOpacity(const float InOpacity)
```

Передаёт управление SDL_SetWindowOpacity с аргументами HWnd, InOpacity. Сам вызов записан как отдельная инструкция.

AST · строки 1119–1122

```
1121 Вызывает SDL_SetWindowOpacity(HWnd, InOpacity)
```

<a id="sym-1170932"></a>

## FLinuxWindow::Enable

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1129 · function

```
void FLinuxWindow::Enable(bool bEnable)
```

AST · строки 1129–1133

```
1130 Пустое тело функции.
```

<a id="sym-1170933"></a>

## FLinuxWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1136 · function

```
bool FLinuxWindow::IsPointInWindow(int32 X,int32 Y) const
```

AST · строки 1136–1143

```
1138 Объявляет — int32 width = 0, height = 0;
1140 Вызывает SDL_GetWindowSize( HWnd, &width, &height )
1142 Возвращает X >= 0 && Y >= 0 && X < width && Y < height
```

<a id="sym-1170934"></a>

## FLinuxWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1145 · function

```
int32 FLinuxWindow::GetWindowBorderSize() const
```

AST · строки 1145–1148

```
1147 Возвращает 0
```

<a id="sym-1170935"></a>

## FLinuxWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1150 · function

```
bool FLinuxWindow::IsForegroundWindow() const
```

AST · строки 1150–1160

```
1152 Если (OwningApplication->GetCurrentActiveWindow().IsValid())
1154   Возвращает OwningApplication->GetCurrentActiveWindow()->GetHWnd() == HWnd
1156 Иначе
1158   Возвращает false
```

<a id="sym-1170936"></a>

## FLinuxWindow::SetText

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1162 · function

```
void FLinuxWindow::SetText(const TCHAR * const Text)
```

AST · строки 1162–1165

```
1164 Вызывает SDL_SetWindowTitle( HWnd, TCHAR_TO_ANSI(Text))
```

<a id="sym-1170937"></a>

## FLinuxWindow::IsRegularWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1167 · function

```
bool FLinuxWindow::IsRegularWindow() const
```

AST · строки 1167–1170

```
1169 Возвращает Definition->IsRegularWindow
```

<a id="sym-1170938"></a>

## FLinuxWindow::IsPopupMenuWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1172 · function

```
bool FLinuxWindow::IsPopupMenuWindow() const
```

AST · строки 1172–1175

```
1174 Возвращает bIsPopupWindow
```

<a id="sym-1170939"></a>

## FLinuxWindow::IsTooltipWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1177 · function

```
bool FLinuxWindow::IsTooltipWindow() const
```

AST · строки 1177–1180

```
1179 Возвращает bIsTooltipWindow
```

<a id="sym-1170940"></a>

## FLinuxWindow::IsNotificationWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1182 · function

```
bool FLinuxWindow::IsNotificationWindow() const
```

AST · строки 1182–1185

```
1184 Возвращает bIsNotificationWindow
```

<a id="sym-1170941"></a>

## FLinuxWindow::IsTopLevelWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1187 · function

```
bool FLinuxWindow::IsTopLevelWindow() const
```

AST · строки 1187–1190

```
1189 Возвращает bIsTopLevelWindow
```

<a id="sym-1170942"></a>

## FLinuxWindow::IsModalWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1192 · function

```
bool FLinuxWindow::IsModalWindow() const
```

AST · строки 1192–1195

```
1194 Возвращает Definition->IsModalWindow
```

<a id="sym-1170943"></a>

## FLinuxWindow::IsDialogWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1197 · function

```
bool FLinuxWindow::IsDialogWindow() const
```

AST · строки 1197–1200

```
1199 Возвращает bIsDialogWindow
```

<a id="sym-1170944"></a>

## FLinuxWindow::IsDragAndDropWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1202 · function

```
bool FLinuxWindow::IsDragAndDropWindow() const
```

AST · строки 1202–1205

```
1204 Возвращает bIsDragAndDropWindow
```

<a id="sym-1170945"></a>

## FLinuxWindow::IsUtilityWindow

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1207 · function

```
bool FLinuxWindow::IsUtilityWindow() const
```

AST · строки 1207–1210

```
1209 Возвращает bIsUtilityWindow
```

<a id="sym-1170946"></a>

## FLinuxWindow::GetActivationPolicy

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1212 · function

```
EWindowActivationPolicy FLinuxWindow::GetActivationPolicy() const
```

AST · строки 1212–1215

```
1214 Возвращает Definition->ActivationPolicy
```

<a id="sym-1170947"></a>

## FLinuxWindow::IsFocusWhenFirstShown

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1217 · function

```
bool FLinuxWindow::IsFocusWhenFirstShown() const
```

AST · строки 1217–1220

```
1219 Возвращает Definition->FocusWhenFirstShown
```

<a id="sym-1170948"></a>

## FLinuxWindow::GetID

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1222 · function

```
uint32 FLinuxWindow::GetID() const
```

AST · строки 1222–1225

```
1224 Возвращает WindowSDLID
```

<a id="sym-1170949"></a>

## FLinuxWindow::LogInfo

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1227 · function

```
void FLinuxWindow::LogInfo()
```

AST · строки 1227–1241

```
1229 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "---------- Windows ID: %d Properties -----------)", GetID())
1230 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "InParent: %d Parent Window ID: %d", ParentWindow.IsValid(), ParentWindow.IsValid() ? ParentWindow->GetID() : -1)
1231 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "HasOSWindowBorder: %d", Definition->HasOSWindowBorder)
1232 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "IsTopmostWindow: %d", Definition->IsTopmostWindow)
1233 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "HasSizingFrame: %d", Definition->HasSizingFrame)
1234 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "AppearsInTaskbar: %d", Definition->AppearsInTaskbar)
1235 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "AcceptsInput: %d", Definition->AcceptsInput)
1236 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "IsModalWindow: %d", Definition->IsModalWindow)
1237 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "IsRegularWindow: %d", Definition->IsRegularWindow)
1238 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "ActivationPolicy: %d", (int)Definition->ActivationPolicy)
1239 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "FocusWhenFirstShown: %d", Definition->FocusWhenFirstShown)
1240 Вызывает UE_LOGF(LogLinuxWindowType, Verbose, "SizeWillChangeOften: %d", Definition->SizeWillChangeOften)
```

<a id="sym-1170950"></a>

## FLinuxWindow::GetParent

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1243 · function

```
const TSharedPtr<FLinuxWindow> & FLinuxWindow::GetParent() const
```

Границы Ctags · строки 1243–1246

```
1245 Возвращает ParentWindow
```

<a id="sym-1170951"></a>

## FLinuxWindow::GetNativeBordersSize

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1248 · function

```
void FLinuxWindow::GetNativeBordersSize(int32 & OutLeftBorderWidth,int32 & OutTopBorderHeight) const
```

AST · строки 1248–1253

```
1250 Вызывает checkf(bValidNativePropertiesCache, TEXT("Attempted to get border sizes too early, native properties aren't yet cached. Review the flow"))
1251 Записывает в OutLeftBorderWidth значение LeftBorderWidth
1252 Записывает в OutTopBorderHeight значение TopBorderHeight
```

<a id="sym-1170952"></a>

## FLinuxWindow::CacheNativeProperties

Source/Runtime/ApplicationCore/Private/Linux/LinuxWindow.cpp, строка 1255 · function

```
void FLinuxWindow::CacheNativeProperties()
```

AST · строки 1255–1266

```
1258 Объявляет — int Top, Left;
1259 Если (SDL_GetWindowBordersSize(HWnd, &Top, &Left, nullptr, nullptr) == 0)
1261   Записывает в LeftBorderWidth значение Left
1262   Записывает в TopBorderHeight значение Top
1265 Записывает в bValidNativePropertiesCache значение true
```

<a id="sym-1170953"></a>

## NSAccessibilityPostNotification

Source/Runtime/ApplicationCore/Private/Mac/Accessibility/MacAccessibilityElement.cpp, строка 174 · prototype

```
NSAccessibilityPostNotification(self,NSAccessibilityUIElementDestroyedNotification)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170954"></a>

## Reserve

Source/Runtime/ApplicationCore/Private/Mac/Accessibility/MacAccessibilityElement.cpp, строка 324 · prototype

```
HiddenString. Reserve(PasswordLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170955"></a>

## DumpAccessibilityStatsForwarder

Source/Runtime/ApplicationCore/Private/Mac/Accessibility/MacAccessibilityManager.cpp, строка 21 · function

```
void DumpAccessibilityStatsForwarder()
```

AST с фрагментами · строки 21–24

```
23 Фрагмент с неоднозначным синтаксисом — [[FMacAccessibilityManager AccessibilityManager] DumpAccessibilityStats]
23 Операция — ;
```

<a id="sym-1170956"></a>

## Push

Source/Runtime/ApplicationCore/Private/Mac/Accessibility/MacAccessibilityManager.cpp, строка 117 · prototype

```
Queue. Push(RootId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170957"></a>

## Push

Source/Runtime/ApplicationCore/Private/Mac/Accessibility/MacAccessibilityManager.cpp, строка 129 · prototype

```
Queue. Push(ChildId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170958"></a>

## Sort

Source/Runtime/ApplicationCore/Private/Mac/Accessibility/MacAccessibilityManager.cpp, строка 271 · prototype

```
Ids. Sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1170959"></a>

## CFRelease

Source/Runtime/ApplicationCore/Private/Mac/CocoaTextView.cpp, строка 447 · prototype

```
CFRelease(CFString)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 151](symbols-1171.md#sym-1170693)

<a id="sym-1170960"></a>

## RecursiveThreadCall

Source/Runtime/ApplicationCore/Private/Mac/CocoaThreadTesting.cpp, строка 9 · function

```
void RecursiveThreadCall(int Depth,bool bFromGameThread,int MaxDepth)
```

AST с фрагментами · строки 9–34

```
11 Если (Depth < MaxDepth)
13   Если (bFromGameThread)
16     Вызывает MainThreadCall(^{ RecursiveThreadCall(Depth + 1, false, MaxDepth); }, true, UnrealNilEventMode)
21     Вызывает GameThreadCall(^{})
23   Иначе
26     Вызывает GameThreadCall(^{ RecursiveThreadCall(Depth + 1, true, MaxDepth); })
31     Вызывает MainThreadCall(^{})
```

<a id="sym-1170961"></a>

## TestCocoaThread

Source/Runtime/ApplicationCore/Private/Mac/CocoaThreadTesting.cpp, строка 36 · function

```
void TestCocoaThread()
```

Передаёт управление RecursiveThreadCall с аргументами 0, true, 100. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает RecursiveThreadCall(0, true, 100)
```

<a id="sym-1170962"></a>

## check

Source/Runtime/ApplicationCore/Private/Mac/CocoaWindow.cpp, строка 218 · prototype

```
check(CVar)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-1171.md#sym-1170163) · [строка 523](symbols-1171.md#sym-1170164) · [строка 115](symbols-1171.md#sym-1170654) · [строка 98](symbols-1171.md#sym-1170844)

<a id="sym-1170963"></a>

## GetDevicePropertyAsInt32

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 11 · function

```
int32 GetDevicePropertyAsInt32(IOHIDDeviceRef DeviceRef,CFStringRef Property)
```

AST · строки 11–21

```
13 Объявляет — CFTypeRef Ref = IOHIDDeviceGetProperty(DeviceRef, Property);
14 Если (Ref && CFGetTypeID(Ref) == CFNumberGetTypeID())
16   Объявляет — int32 Value = 0;
17   Вызывает CFNumberGetValue((CFNumberRef)Ref, kCFNumberSInt32Type, &Value)
18   Возвращает Value
20 Возвращает 0
```

<a id="sym-1170964"></a>

## HIDInputInterface::Create

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 23 · function

```
TSharedRef<HIDInputInterface> HIDInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 23–26

```
25 Возвращает MakeShareable(new HIDInputInterface(InMessageHandler))
```

<a id="sym-1170965"></a>

## HIDInputInterface::HIDInputInterface

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 28 · function

```
HIDInputInterface::HIDInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 28–128

```
29 Инициализирует — : MessageHandler(InMessageHandler)
31 Цикл — for (int32 ControllerIndex=0; ControllerIndex < MAX_NUM_HIDINPUT_CONTROLLERS; ++ControllerIndex)
33   Объявляет — FControllerState& ControllerState = ControllerStates[ControllerIndex];
34   Вызывает FMemory::Memzero(&ControllerState, sizeof(FControllerState))
36   Записывает в ControllerState.ControllerId значение ControllerIndex
39 Записывает в bIsGamepadAttached значение false
40 Записывает в InitialButtonRepeatDelay значение 0.2f
41 Записывает в ButtonRepeatDelay значение 0.1f
43 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("InitialButtonRepeatDelay"), InitialButtonRepeatDelay, GInputIni)
44 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("ButtonRepeatDelay"), ButtonRepeatDelay, GInputIni)
46 Записывает в Buttons[0] значение FGamepadKeyNames::FaceButtonBottom
47 Записывает в Buttons[1] значение FGamepadKeyNames::FaceButtonRight
48 Записывает в Buttons[2] значение FGamepadKeyNames::FaceButtonLeft
49 Записывает в Buttons[3] значение FGamepadKeyNames::FaceButtonTop
50 Записывает в Buttons[4] значение FGamepadKeyNames::LeftShoulder
51 Записывает в Buttons[5] значение FGamepadKeyNames::RightShoulder
52 Записывает в Buttons[6] значение FGamepadKeyNames::SpecialRight
53 Записывает в Buttons[7] значение FGamepadKeyNames::SpecialLeft
54 Записывает в Buttons[8] значение FGamepadKeyNames::LeftThumb
55 Записывает в Buttons[9] значение FGamepadKeyNames::RightThumb
56 Записывает в Buttons[10] значение FGamepadKeyNames::LeftTriggerThreshold
57 Записывает в Buttons[11] значение FGamepadKeyNames::RightTriggerThreshold
58 Записывает в Buttons[12] значение FGamepadKeyNames::DPadUp
59 Записывает в Buttons[13] значение FGamepadKeyNames::DPadDown
60 Записывает в Buttons[14] значение FGamepadKeyNames::DPadLeft
61 Записывает в Buttons[15] значение FGamepadKeyNames::DPadRight
62 Записывает в Buttons[16] значение FGamepadKeyNames::LeftStickUp
63 Записывает в Buttons[17] значение FGamepadKeyNames::LeftStickDown
64 Записывает в Buttons[18] значение FGamepadKeyNames::LeftStickLeft
65 Записывает в Buttons[19] значение FGamepadKeyNames::LeftStickRight
66 Записывает в Buttons[20] значение FGamepadKeyNames::RightStickUp
67 Записывает в Buttons[21] значение FGamepadKeyNames::RightStickDown
68 Записывает в Buttons[22] значение FGamepadKeyNames::RightStickLeft
69 Записывает в Buttons[23] значение FGamepadKeyNames::RightStickRight
72 Записывает в HIDManager значение IOHIDManagerCreate(kCFAllocatorDefault, 0L)
73 Если (!HIDManager)
75   Завершает вызов без значения
78 Объявляет — IOReturn Result = IOHIDManagerOpen(HIDManager, kIOHIDOptionsTypeNone);
79 Если (Result != kIOReturnSuccess)
81   Вызывает CFRelease(HIDManager)
82   Записывает в HIDManager значение NULL
83   Завершает вызов без значения
87 Объявляет — CFMutableArrayRef MatchingArray = CFArrayCreateMutable(kCFAllocatorDefault, 0, &kCFTypeArrayCallBacks);
88 Если (!MatchingArray)
90   Вызывает CFRelease(HIDManager)
91   Записывает в HIDManager значение NULL
92   Завершает вызов без значения
95 Объявляет — CFDictionaryRef MatchingJoysticks = CreateDeviceMatchingDictionary(kHIDPage_GenericDesktop, kHIDUsage_GD_Joystick);
96 Если (!MatchingJoysticks)
98   Вызывает CFRelease(MatchingArray)
99   Вызывает CFRelease(HIDManager)
100   Записывает в HIDManager значение 0
101   Завершает вызов без значения
104 Вызывает CFArrayAppendValue(MatchingArray, MatchingJoysticks)
105 Вызывает CFRelease(MatchingJoysticks)
107 Объявляет — CFDictionaryRef MatchingGamepads = CreateDeviceMatchingDictionary(kHIDPage_GenericDesktop, kHIDUsage_GD_GamePad);
108 Если (!MatchingGamepads)
110   Вызывает CFRelease(MatchingArray)
111   Вызывает CFRelease(HIDManager)
112   Записывает в HIDManager значение 0
113   Завершает вызов без значения
116 Вызывает CFArrayAppendValue(MatchingArray, MatchingGamepads)
117 Вызывает CFRelease(MatchingGamepads)
119 Вызывает IOHIDManagerSetDeviceMatchingMultiple(HIDManager, MatchingArray)
120 Вызывает CFRelease(MatchingArray)
123 Вызывает IOHIDManagerRegisterDeviceMatchingCallback(HIDManager, HIDDeviceMatchingCallback, this)
124 Вызывает IOHIDManagerRegisterDeviceRemovalCallback(HIDManager, HIDDeviceRemovalCallback, this)
127 Вызывает IOHIDManagerScheduleWithRunLoop(HIDManager, CFRunLoopGetCurrent(), kCFRunLoopDefaultMode)
```

<a id="sym-1170966"></a>

## HIDInputInterface::FHIDDeviceInfo::SetupMappings

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 130 · function

```
void HIDInputInterface::FHIDDeviceInfo::SetupMappings()
```

Границы Ctags · строки 130–399

```
132 Вызывает FMemory::Memset(ButtonsMapping, -1, sizeof(ButtonsMapping))
134 Объявляет — const int32 VendorID = GetDevicePropertyAsInt32(DeviceRef, CFSTR(kIOHIDVendorIDKey));
135 Объявляет — const int32 ProductID = GetDevicePropertyAsInt32(DeviceRef, CFSTR(kIOHIDProductIDKey));
137 Вызывает UE_LOGF(LogMac, Log, "Controller attached: VendorID 0x%x, ProductID 0x%x", VendorID, ProductID)
139 Если (VendorID == 0x54c && ProductID == 0x268)
142   Записывает в ButtonsMapping[1] значение 7
143   Записывает в ButtonsMapping[2] значение 8
144   Записывает в ButtonsMapping[3] значение 9
145   Записывает в ButtonsMapping[4] значение 6
146   Записывает в ButtonsMapping[5] значение 12
147   Записывает в ButtonsMapping[6] значение 15
148   Записывает в ButtonsMapping[7] значение 13
149   Записывает в ButtonsMapping[8] значение 14
150   Записывает в ButtonsMapping[9] значение 10
151   Записывает в ButtonsMapping[10] значение 11
152   Записывает в ButtonsMapping[11] значение 4
153   Записывает в ButtonsMapping[12] значение 5
154   Записывает в ButtonsMapping[13] значение 3
155   Записывает в ButtonsMapping[14] значение 1
156   Записывает в ButtonsMapping[15] значение 0
157   Записывает в ButtonsMapping[16] значение 2
159   Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
160   Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
161   Записывает в LeftTriggerAnalogMapping значение kHIDUsage_GD_Rx
162   Записывает в RightAnalogXMapping значение kHIDUsage_GD_Z
163   Записывает в RightAnalogYMapping значение kHIDUsage_GD_Rz
164   Записывает в RightTriggerAnalogMapping значение kHIDUsage_GD_Ry
166 Иначе
166   Если (VendorID == 0x54c && (ProductID == 0x5c4 || ProductID == 0x9cc))
169     Записывает в ButtonsMapping[1] значение 2
170     Записывает в ButtonsMapping[2] значение 0
171     Записывает в ButtonsMapping[3] значение 1
172     Записывает в ButtonsMapping[4] значение 3
173     Записывает в ButtonsMapping[5] значение 4
174     Записывает в ButtonsMapping[6] значение 5
175     Записывает в ButtonsMapping[7] значение 10
176     Записывает в ButtonsMapping[8] значение 11
177     Записывает в ButtonsMapping[10] значение 6
178     Записывает в ButtonsMapping[11] значение 8
179     Записывает в ButtonsMapping[12] значение 9
180     Записывает в ButtonsMapping[14] значение 7
182     Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
183     Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
184     Записывает в LeftTriggerAnalogMapping значение kHIDUsage_GD_Rx
185     Записывает в RightAnalogXMapping значение kHIDUsage_GD_Z
186     Записывает в RightAnalogYMapping значение kHIDUsage_GD_Rz
187     Записывает в RightTriggerAnalogMapping значение kHIDUsage_GD_Ry
189   Иначе
189     Если (VendorID == 0x45e && (ProductID == 0x2d1 || ProductID == 0x2ea))
192       Записывает в ButtonsMapping[1] значение 0
193       Записывает в ButtonsMapping[2] значение 1
194       Записывает в ButtonsMapping[3] значение 2
195       Записывает в ButtonsMapping[4] значение 3
196       Записывает в ButtonsMapping[5] значение 4
197       Записывает в ButtonsMapping[6] значение 5
198       Записывает в ButtonsMapping[7] значение 8
199       Записывает в ButtonsMapping[8] значение 9
200       Записывает в ButtonsMapping[9] значение 6
201       Записывает в ButtonsMapping[10] значение 7
202       Записывает в ButtonsMapping[12] значение 12
203       Записывает в ButtonsMapping[13] значение 13
204       Записывает в ButtonsMapping[14] значение 14
205       Записывает в ButtonsMapping[15] значение 15
207       Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
208       Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
209       Записывает в LeftTriggerAnalogMapping значение kHIDUsage_GD_Z
210       Записывает в RightAnalogXMapping значение kHIDUsage_GD_Rx
211       Записывает в RightAnalogYMapping значение kHIDUsage_GD_Ry
212       Записывает в RightTriggerAnalogMapping значение kHIDUsage_GD_Rz
214     Иначе
214       Если (VendorID == 0x45e && (ProductID == 0x2fd || ProductID == 0xb13))
221         Записывает в ButtonsMapping[1] значение 0
222         Записывает в ButtonsMapping[2] значение 1
223         Записывает в ButtonsMapping[4] значение 2
224         Записывает в ButtonsMapping[5] значение 3
225         Записывает в ButtonsMapping[7] значение 4
226         Записывает в ButtonsMapping[8] значение 5
227         Записывает в ButtonsMapping[12] значение 6
228         Записывает в ButtonsMapping[14] значение 8
229         Записывает в ButtonsMapping[15] значение 9
231         Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
232         Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
233         Записывает в LeftTriggerAnalogMapping значение 0xc5
234         Записывает в RightAnalogXMapping значение kHIDUsage_GD_Z
235         Записывает в RightAnalogYMapping значение kHIDUsage_GD_Rz
236         Записывает в RightTriggerAnalogMapping значение 0xc4
238       Иначе
238         Если (VendorID == 0x57e && ProductID == 0x2009)
241           Записывает в ButtonsMapping[1] значение 0
242           Записывает в ButtonsMapping[2] значение 1
243           Записывает в ButtonsMapping[3] значение 2
244           Записывает в ButtonsMapping[4] значение 3
245           Записывает в ButtonsMapping[5] значение 4
246           Записывает в ButtonsMapping[6] значение 5
247           Записывает в ButtonsMapping[7] значение 10
248           Записывает в ButtonsMapping[8] значение 11
249           Записывает в ButtonsMapping[9] значение 7
250           Записывает в ButtonsMapping[10] значение 6
251           Записывает в ButtonsMapping[11] значение 8
252           Записывает в ButtonsMapping[12] значение 9
254           Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
255           Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
256           Записывает в RightAnalogXMapping значение kHIDUsage_GD_Rx
257           Записывает в RightAnalogYMapping значение kHIDUsage_GD_Ry
259         Иначе
262           Объявляет — static const FXBox360ControllerID XBox360Controllers[] = { { 0x0E6F, 0x0113 }, // AfterglowGamepadforXbox360 { 0x0E6F, 0x0213 }, // AfterglowGamepadforXbox360 { 0x1BAD, 0xF900 }, // AfterglowGamepadforXbox360 { 0x0738, 0xCB29 }, // AviatorforXbox360PC { 0x15E4, 0x3F10 }, // BatarangwiredcontrollerXBOX { 0x146B, 0x0601 }, // BigbenControllerBB7201 { 0x0738, 0xF401 }, // Controller { 0x0E6F, 0xF501 }, // Controller { 0x1430, 0xF801 }, // Controller { 0x1BAD, 0x028E }, // Controller { 0x1BAD, 0xFA01 }, // Controller { 0x12AB, 0x0004 }, // DDRUniverse2Mat { 0x24C6, 0x5B00 }, // Ferrari458Racingwheel { 0x1430, 0x4734 }, // GH4Guitar { 0x046D, 0xC21D }, // GamepadF310 { 0x0E6F, 0x0301 }, // GamepadforXbox360 { 0x0E6F, 0x0401 }, // GamepadforXbox360Z { 0x12AB, 0x0302 }, // GamepadforXbox360ZZ { 0x1BAD, 0xF902 }, // GamepadforXbox360ZZZ { 0x1BAD, 0xF901 }, // GamestopXbox360Controller { 0x1430, 0x474C }, // GuitarHeroforPCMAC { 0x1BAD, 0xF501 }, // HORIPADEX2TURBO { 0x1BAD, 0x0003 }, // HarmonixDrumKitforXbox360 { 0x1BAD, 0x0002 }, // HarmonixGuitarforXbox360 { 0x0F0D, 0x000A }, // HoriCoDOA4FightStick { 0x0F0D, 0x000D }, // HoriFightingStickEx2 { 0x0F0D, 0x0016 }, // HoriRealArcadeProEx { 0x24C6, 0x5501 }, // HoriRealArcadeProVXSA { 0x24C6, 0x5506 }, // HoriSOULCALIBURVStick { 0x1BAD, 0xF02D }, // JoytechNeoSe { 0x162E, 0xBEEF }, // JoytechNeoSeTake2 { 0x046D, 0xC242 }, // LogitechChillStream { 0x046D, 0xC21E }, // LogitechF510 { 0x1BAD, 0xFD01 }, // MadCatz360 { 0x0738, 0x4740 }, // MadCatzBeatPad { 0x1BAD, 0xF025 }, // MadCatzCallofDutyGamePad { 0x1BAD, 0xF027 }, // MadCatzFPSProGamePad { 0x1BAD, 0xF021 }, // MadCatzGhostReconFSGamePad { 0x0738, 0x4736 }, // MadCatzMicroConGamePadPro { 0x1BAD, 0xF036 }, // MadCatzMicroConGamePadProZ { 0x0738, 0x9871 }, // MadCatzPortableDrumKit { 0x0738, 0x4728 }, // MadCatzStreetFighterIVFightPad { 0x0738, 0x4718 }, // MadCatzStreetFighterIVFightStickSE { 0x0738, 0x4716 }, // MadCatzXbox360Controller { 0x0738, 0x4726 }, // MadCatzXbox360Controller { 0x0738, 0xBEEF }, // MadCatzXbox360Controller { 0x1BAD, 0xF016 }, // MadCatzXbox360Controller { 0x0738, 0xB726 }, // MadCatzXboxcontrollerMW2 { 0x045E, 0x028E }, // MicrosoftXbox360Controller { 0x045E, 0x0719 }, // MicrosoftXbox360Controller { 0x12AB, 0x0301 }, // PDPAFTERGLOWAX1 { 0x0E6F, 0x0105 }, // PDPDancePad { 0x0E6F, 0x0201 }, // PelicanTSZ360Pad { 0x15E4, 0x3F00 }, // PowerAMiniProElite { 0x24C6, 0x5300 }, // PowerAMiniProEliteGlow { 0x1BAD, 0xF504 }, // REALARCADEPROEX { 0x1BAD, 0xF502 }, // REALARCADEProVX { 0x1689, 0xFD00 }, // RazerOnza { 0x1689, 0xFD01 }, // RazerOnzaTournamentEdition { 0x1430, 0x4748 }, // RedOctaneGuitarHeroXplorer { 0x0E6F, 0x011F }, // RockCandyGamepadforXbox360 { 0x12AB, 0x0006 }, // RockRevolutionforXbox360 { 0x0738, 0xCB02 }, // SaitekCyborgRumblePadPCXbox360 { 0x0738, 0xCB03 }, // SaitekP3200RumblePadPCXbox360 { 0x1BAD, 0xF028 }, // StreetFighterIVFightPad { 0x0738, 0x4738 }, // StreetFighterIVFightStickTE { 0x0738, 0xF738 }, // SuperSFIVFightStickTES { 0x1BAD, 0xF903 }, // TronXbox360controller { 0x1BAD, 0x5500 }, // USBGamepad { 0x1BAD, 0xF906 }, // XB360MortalKombatFightStick { 0x15E4, 0x3F0A }, // XboxAirflowiredcontroller { 0x0E6F, 0x0401 }, // GameStop XBox 360 Controller };
338           Объявляет — bool bIsXbox360Controller = false;
340           Цикл — for (int i = 0; i < UE_ARRAY_COUNT(XBox360Controllers); ++i)
342             Объявляет — const FXBox360ControllerID ControllerID = XBox360Controllers[i];
343             Если (ControllerID.VendorID == VendorID && ControllerID.ProductID == ProductID)
345               Записывает в bIsXbox360Controller значение true
346               Выходит из ближайшего цикла или switch — break;
350           Если (bIsXbox360Controller)
353             Записывает в ButtonsMapping[1] значение 0
354             Записывает в ButtonsMapping[2] значение 1
355             Записывает в ButtonsMapping[3] значение 2
356             Записывает в ButtonsMapping[4] значение 3
357             Записывает в ButtonsMapping[5] значение 4
358             Записывает в ButtonsMapping[6] значение 5
359             Записывает в ButtonsMapping[7] значение 8
360             Записывает в ButtonsMapping[8] значение 9
361             Записывает в ButtonsMapping[9] значение 6
362             Записывает в ButtonsMapping[10] значение 7
363             Записывает в ButtonsMapping[12] значение 12
364             Записывает в ButtonsMapping[13] значение 13
365             Записывает в ButtonsMapping[14] значение 14
366             Записывает в ButtonsMapping[15] значение 15
368             Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
369             Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
370             Записывает в LeftTriggerAnalogMapping значение kHIDUsage_GD_Z
371             Записывает в RightAnalogXMapping значение kHIDUsage_GD_Rx
372             Записывает в RightAnalogYMapping значение kHIDUsage_GD_Ry
373             Записывает в RightTriggerAnalogMapping значение kHIDUsage_GD_Rz
375           Иначе
378             Записывает в ButtonsMapping[1] значение 2
379             Записывает в ButtonsMapping[2] значение 0
380             Записывает в ButtonsMapping[3] значение 1
381             Записывает в ButtonsMapping[4] значение 3
382             Записывает в ButtonsMapping[5] значение 4
383             Записывает в ButtonsMapping[6] значение 5
384             Записывает в ButtonsMapping[7] значение 10
385             Записывает в ButtonsMapping[8] значение 11
386             Записывает в ButtonsMapping[9] значение 7
387             Записывает в ButtonsMapping[10] значение 6
388             Записывает в ButtonsMapping[11] значение 8
389             Записывает в ButtonsMapping[12] значение 9
391             Записывает в LeftAnalogXMapping значение kHIDUsage_GD_X
392             Записывает в LeftAnalogYMapping значение kHIDUsage_GD_Y
393             Записывает в LeftTriggerAnalogMapping значение kHIDUsage_GD_Rx
394             Записывает в RightAnalogXMapping значение kHIDUsage_GD_Z
395             Записывает в RightAnalogYMapping значение kHIDUsage_GD_Rz
396             Записывает в RightTriggerAnalogMapping значение kHIDUsage_GD_Ry
```

<a id="sym-1170967"></a>

## HIDInputInterface::OnNewHIDController

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 401 · function

```
void HIDInputInterface::OnNewHIDController(IOReturn Result,IOHIDDeviceRef DeviceRef)
```

AST с фрагментами · строки 401–466

```
403 Объявляет — int32 ControllerIndex = -1;
405 Цикл — for (int32 Index = 0; Index < MAX_NUM_HIDINPUT_CONTROLLERS; ++Index)
407   Если (ControllerStates[Index].Device.DeviceRef == NULL)
409     Записывает в ControllerIndex значение Index
410     Выходит из ближайшего цикла или switch — break;
414 Если (ControllerIndex != -1 && (Result = IOHIDDeviceOpen(DeviceRef, kIOHIDOptionsTypeNone)) == kIOReturnSuccess)
416   Объявляет — CFArrayRef ElementsArray = IOHIDDeviceCopyMatchingElements(DeviceRef, NULL, 0);
417   Если (ElementsArray)
419     Объявляет — FHIDDeviceInfo& DeviceInfo = ControllerStates[ControllerIndex].Device;
420     Записывает в DeviceInfo.DeviceRef значение DeviceRef
421     Вызывает DeviceInfo.Elements.Empty()
422     Вызывает DeviceInfo.SetupMappings()
424     Объявляет — CFIndex ElementsCount = CFArrayGetCount(ElementsArray);
425     Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
426     Цикл — for (CFIndex ElementIndex = 0; ElementIndex < ElementsCount; ++ElementIndex)
428       Объявляет — FHIDElementInfo Element;
429       Записывает в Element.ElementRef значение (IOHIDElementRef)CFArrayGetValueAtIndex(ElementsArray, ElementIndex)
430       Записывает в Element.Type значение IOHIDElementGetType(Element.ElementRef)
431       Записывает в Element.UsagePage значение IOHIDElementGetUsagePage(Element.ElementRef)
432       Записывает в Element.Usage значение IOHIDElementGetUsage(Element.ElementRef)
433       Записывает в Element.MinValue значение IOHIDElementGetLogicalMin(Element.ElementRef)
434       Записывает в Element.MaxValue значение IOHIDElementGetLogicalMax(Element.ElementRef)
436       Если ((Element.Type == kIOHIDElementTypeInput_Button && Element.UsagePage == kHIDPage_Button && Element.Usage < MAX_NUM_CONTROLLER_BUTTONS) || ((Element.Type == kIOHIDElementTypeInput_Misc || Element.Type == kIOHIDElementTypeInput_Axis) && (Element.UsagePage == kHIDPage_GenericDesktop || Element.UsagePage == kHIDPage_Simulation)))
439         Вызывает DeviceInfo.Elements.Add(Element)
443     Вызывает CFRelease(ElementsArray)
445     Объявляет — FPlatformUserId PlatformUserId = PLATFORMUSERID_NONE;
446     Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
448     Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(ControllerIndex, OUT PlatformUserId, OUT DeviceId)
450     Объявляет — static const FName HIDInputDeviceName(TEXT("HIDInputInterface"));
451     Объявляет — FInputDeviceDescriptor Desc;
452     Записывает в Desc.HardwareDeviceHandle значение DeviceId
453     Записывает в Desc.InputDeviceName значение HIDInputDeviceName
454     Записывает в Desc.HardwareDeviceIdentifier значение FName(TEXT("Mac_HIDController"))
455     Вызывает FInputDeviceRegistry::RegisterDevice(Desc)
457     Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, PlatformUserId, EInputDeviceConnectionState::Connected)
459     Записывает в bIsGamepadAttached значение true
461   Иначе
463     Вызывает IOHIDDeviceClose(DeviceRef, kIOHIDOptionsTypeNone)
```

<a id="sym-1170968"></a>

## HIDInputInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 468 · function

```
void HIDInputInterface::SendControllerEvents()
```

AST · строки 468–605

```
470 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < MAX_NUM_HIDINPUT_CONTROLLERS; ++ControllerIndex)
472   Объявляет — FControllerState& ControllerState = ControllerStates[ControllerIndex];
474   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
475   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerState.ControllerId);
476   Объявляет — FInputDeviceId DeviceId = DeviceMapper.GetPrimaryInputDeviceForUser(UserId);
478   Если ( ControllerState.Device.DeviceRef )
480     Объявляет — bool CurrentButtonStates[MAX_NUM_CONTROLLER_BUTTONS] = {0};
482     Цикл — for (int Index = 0; Index < ControllerState.Device.Elements.Num(); ++Index)
484       Объявляет — FHIDElementInfo& Element = ControllerState.Device.Elements[Index];
486       Объявляет — IOHIDValueRef ValueRef;
487       Объявляет — IOReturn Result = IOHIDDeviceGetValue(ControllerState.Device.DeviceRef, Element.ElementRef, &ValueRef);
488       Если (Result == kIOReturnSuccess && IOHIDValueGetLength(ValueRef) <= sizeof(int32))
490         Объявляет — const int32 NewValue = IOHIDValueGetIntegerValue(ValueRef);
491         Если (Element.UsagePage == kHIDPage_Button)
493           Объявляет — const int8 MappedIndex = ControllerState.Device.ButtonsMapping[Element.Usage];
494           Если (MappedIndex != -1)
496             Записывает в CurrentButtonStates[MappedIndex] значение NewValue > 0
499         Иначе
501           Объявляет — const bool bIsTrigger = Element.Usage == ControllerState.Device.LeftTriggerAnalogMapping || Element.Usage == ControllerState.Device.RightTriggerAnalogMapping;
502           Объявляет — const float Percentage = FMath::GetRangePct((float)Element.MinValue, (float)Element.MaxValue, (float)NewValue);
503           Объявляет — const float FloatValue = bIsTrigger ? Percentage : Percentage * 2.0f - 1.0f;
505           Если (Element.Usage == ControllerState.Device.LeftAnalogXMapping && ControllerState.LeftAnalogX != NewValue)
507             Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::LeftAnalogX, UserId, DeviceId, FloatValue)
508             Записывает в CurrentButtonStates[18] значение FloatValue < -0.2f
509             Записывает в CurrentButtonStates[19] значение FloatValue > 0.2f
510             Записывает в ControllerState.LeftAnalogX значение NewValue
512           Иначе
512             Если (Element.Usage == ControllerState.Device.LeftAnalogYMapping && ControllerState.LeftAnalogY != NewValue)
514               Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::LeftAnalogY, UserId, DeviceId, -FloatValue)
515               Записывает в CurrentButtonStates[16] значение FloatValue < -0.2f
516               Записывает в CurrentButtonStates[17] значение FloatValue > 0.2f
517               Записывает в ControllerState.LeftAnalogY значение NewValue
519             Иначе
519               Если (Element.Usage == ControllerState.Device.RightAnalogXMapping && ControllerState.RightAnalogX != NewValue)
521                 Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::RightAnalogX, UserId, DeviceId, FloatValue)
522                 Записывает в CurrentButtonStates[22] значение FloatValue < -0.2f
523                 Записывает в CurrentButtonStates[23] значение FloatValue > 0.2f
524                 Записывает в ControllerState.RightAnalogX значение NewValue
526               Иначе
526                 Если (Element.Usage == ControllerState.Device.RightAnalogYMapping && ControllerState.RightAnalogY != NewValue)
528                   Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::RightAnalogY, UserId, DeviceId, -FloatValue)
529                   Записывает в CurrentButtonStates[20] значение FloatValue < -0.2f
530                   Записывает в CurrentButtonStates[21] значение FloatValue > 0.2f
531                   Записывает в ControllerState.RightAnalogY значение NewValue
533                 Иначе
533                   Если (Element.Usage == ControllerState.Device.LeftTriggerAnalogMapping)
535                     Если (ControllerState.LeftTriggerAnalog != NewValue)
537                       Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::LeftTriggerAnalog, UserId, DeviceId, FloatValue)
538                       Записывает в ControllerState.LeftTriggerAnalog значение NewValue
540                     Записывает в CurrentButtonStates[10] значение FloatValue > 0.01f
542                   Иначе
542                     Если (Element.Usage == ControllerState.Device.RightTriggerAnalogMapping)
544                       Если (ControllerState.RightTriggerAnalog != NewValue)
546                         Вызывает MessageHandler->OnControllerAnalog(FGamepadKeyNames::RightTriggerAnalog, UserId, DeviceId, FloatValue)
547                         Записывает в ControllerState.RightTriggerAnalog значение NewValue
549                       Записывает в CurrentButtonStates[11] значение FloatValue > 0.01f
551                     Иначе
551                       Если (Element.Usage == kHIDUsage_GD_Hatswitch)
554                         Выбор ветви — switch (NewValue - Element.MinValue)
556                           Ветка 0
556                             Записывает в CurrentButtonStates[12] значение true
556                             Выходит из ближайшего цикла или switch — break;
557                           Ветка 1
557                             Записывает в CurrentButtonStates[12] значение true
557                             Записывает в CurrentButtonStates[15] значение true
557                             Выходит из ближайшего цикла или switch — break;
558                           Ветка 2
558                             Записывает в CurrentButtonStates[15] значение true
558                             Выходит из ближайшего цикла или switch — break;
559                           Ветка 3
559                             Записывает в CurrentButtonStates[15] значение true
559                             Записывает в CurrentButtonStates[13] значение true
559                             Выходит из ближайшего цикла или switch — break;
560                           Ветка 4
560                             Записывает в CurrentButtonStates[13] значение true
560                             Выходит из ближайшего цикла или switch — break;
561                           Ветка 5
561                             Записывает в CurrentButtonStates[13] значение true
561                             Записывает в CurrentButtonStates[14] значение true
561                             Выходит из ближайшего цикла или switch — break;
562                           Ветка 6
562                             Записывает в CurrentButtonStates[14] значение true
562                             Выходит из ближайшего цикла или switch — break;
563                           Ветка 7
563                             Записывает в CurrentButtonStates[14] значение true
563                             Записывает в CurrentButtonStates[12] значение true
563                             Выходит из ближайшего цикла или switch — break;
570     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
573     Цикл — for (int32 ButtonIndex = 0; ButtonIndex < MAX_NUM_CONTROLLER_BUTTONS; ++ButtonIndex)
575       Если (CurrentButtonStates[ButtonIndex] != ControllerState.ButtonStates[ButtonIndex])
577         Если (CurrentButtonStates[ButtonIndex])
579           Вызывает MessageHandler->OnControllerButtonPressed(Buttons[ButtonIndex], UserId, DeviceId, false)
581         Иначе
583           Вызывает MessageHandler->OnControllerButtonReleased(Buttons[ButtonIndex], UserId, DeviceId, false)
586         Если (CurrentButtonStates[ButtonIndex] != 0)
589           Записывает в ControllerState.NextRepeatTime[ButtonIndex] значение CurrentTime + InitialButtonRepeatDelay
592       Иначе
592         Если (CurrentButtonStates[ButtonIndex] != 0 && ControllerState.NextRepeatTime[ButtonIndex] <= CurrentTime)
594           Вызывает MessageHandler->OnControllerButtonPressed(Buttons[ButtonIndex], UserId, DeviceId, true)
597           Записывает в ControllerState.NextRepeatTime[ButtonIndex] значение CurrentTime + ButtonRepeatDelay
601       Записывает в ControllerState.ButtonStates[ButtonIndex] значение CurrentButtonStates[ButtonIndex]
```

<a id="sym-1170969"></a>

## HIDInputInterface::CreateDeviceMatchingDictionary

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 607 · function

```
CFMutableDictionaryRef HIDInputInterface::CreateDeviceMatchingDictionary(UInt32 UsagePage,UInt32 Usage)
```

AST · строки 607–633

```
610 Объявляет — CFMutableDictionaryRef Dict = CFDictionaryCreateMutable(kCFAllocatorDefault, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
611 Если (Dict)
614   Объявляет — CFNumberRef PageCFNumberRef = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &UsagePage);
615   Если (PageCFNumberRef)
617     Вызывает CFDictionarySetValue(Dict, CFSTR(kIOHIDDeviceUsagePageKey), PageCFNumberRef)
618     Вызывает CFRelease(PageCFNumberRef)
621     Объявляет — CFNumberRef UsageCFNumberRef = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &Usage);
622     Если (UsageCFNumberRef)
624       Вызывает CFDictionarySetValue(Dict, CFSTR(kIOHIDDeviceUsageKey), UsageCFNumberRef)
625       Вызывает CFRelease(UsageCFNumberRef)
627       Возвращает Dict
632 Возвращает NULL
```

<a id="sym-1170970"></a>

## HIDInputInterface::HIDDeviceMatchingCallback

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 635 · function

```
void HIDInputInterface::HIDDeviceMatchingCallback(void * Context,IOReturn Result,void * Sender,IOHIDDeviceRef DeviceRef)
```

AST · строки 635–639

```
637 Объявляет — HIDInputInterface* HIDInput = (HIDInputInterface*)Context;
638 Вызывает HIDInput->OnNewHIDController(Result, DeviceRef)
```

<a id="sym-1170971"></a>

## HIDInputInterface::HIDDeviceRemovalCallback

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.cpp, строка 641 · function

```
void HIDInputInterface::HIDDeviceRemovalCallback(void * Context,IOReturn Result,void * Sender,IOHIDDeviceRef DeviceRef)
```

AST с фрагментами · строки 641–670

```
643 Объявляет — HIDInputInterface* HIDInput = (HIDInputInterface*)Context;
644 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
646 Цикл — for (int32 Index = 0; Index < MAX_NUM_HIDINPUT_CONTROLLERS; ++Index)
648   Если (HIDInput->ControllerStates[Index].Device.DeviceRef == DeviceRef)
650     Объявляет — FPlatformUserId PlatformUserId = PLATFORMUSERID_NONE;
651     Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
653     Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(Index, OUT PlatformUserId, OUT DeviceId)
654     Вызывает DeviceMapper.Internal_MapInputDeviceToUser(DeviceId, PlatformUserId, EInputDeviceConnectionState::Disconnected)
656     Записывает в HIDInput->ControllerStates[Index].Device.DeviceRef значение NULL
657     Выходит из ближайшего цикла или switch — break;
661 Записывает в HIDInput->bIsGamepadAttached значение false
662 Цикл — for (int32 Index = 0; Index < MAX_NUM_HIDINPUT_CONTROLLERS; ++Index)
664   Если (HIDInput->ControllerStates[Index].Device.DeviceRef)
666     Записывает в HIDInput->bIsGamepadAttached значение true
667     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1170972"></a>

## HIDInputInterface::Create

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 21 · prototype

```
TSharedRef<HIDInputInterface> HIDInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170964)

<a id="sym-1170973"></a>

## HIDInputInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 23 · prototype

```
void HIDInputInterface::SendControllerEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170968)

<a id="sym-1170974"></a>

## HIDInputInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 25 · function

```
void HIDInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-1170975"></a>

## HIDInputInterface::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 30 · function

```
bool HIDInputInterface::IsGamepadAttached() const
```

AST · строки 30–30

```
30 Возвращает bIsGamepadAttached
```

<a id="sym-1170976"></a>

## HIDInputInterface::HIDInputInterface

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 34 · prototype

```
HIDInputInterface::HIDInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & MessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170965)

<a id="sym-1170977"></a>

## HIDInputInterface::OnNewHIDController

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 36 · prototype

```
void HIDInputInterface::OnNewHIDController(IOReturn Result,IOHIDDeviceRef DeviceRef)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170967)

<a id="sym-1170978"></a>

## HIDInputInterface::CreateDeviceMatchingDictionary

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 38 · prototype

```
CFMutableDictionaryRef HIDInputInterface::CreateDeviceMatchingDictionary(UInt32 UsagePage,UInt32 Usage)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170969)

<a id="sym-1170979"></a>

## HIDInputInterface::HIDDeviceMatchingCallback

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 39 · prototype

```
void HIDInputInterface::HIDDeviceMatchingCallback(void * Context,IOReturn Result,void * Sender,IOHIDDeviceRef DeviceRef)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170970)

<a id="sym-1170980"></a>

## HIDInputInterface::HIDDeviceRemovalCallback

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 40 · prototype

```
void HIDInputInterface::HIDDeviceRemovalCallback(void * Context,IOReturn Result,void * Sender,IOHIDDeviceRef DeviceRef)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170971)

<a id="sym-1170981"></a>

## HIDInputInterface::FHIDDeviceInfo::SetupMappings

Source/Runtime/ApplicationCore/Private/Mac/HIDInputInterface.h, строка 66 · prototype

```
void HIDInputInterface::FHIDDeviceInfo::SetupMappings()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170966)

<a id="sym-1170982"></a>

## MTDeviceCreateList

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 46 · prototype

```
CFMutableArrayRef MTDeviceCreateList(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170983"></a>

## MTRegisterContactFrameCallback

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 47 · prototype

```
void MTRegisterContactFrameCallback(void *,MTContactCallbackFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170984"></a>

## MTDeviceStart

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 48 · prototype

```
void MTDeviceStart(void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170985"></a>

## MTDeviceIsBuiltIn

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 49 · prototype

```
bool MTDeviceIsBuiltIn(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1170986"></a>

## FMacControllerInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 76 · function

```
void FMacControllerInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 76–80

```
78 Если (AppleControllerInterface.IsValid())
78   Вызывает AppleControllerInterface->SetMessageHandler(InMessageHandler)
79 Иначе
79   Если (HIDControllerInterface.IsValid())
79     Вызывает HIDControllerInterface->SetMessageHandler(InMessageHandler)
```

<a id="sym-1170987"></a>

## FMacControllerInterface::Tick

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 81 · function

```
void FMacControllerInterface::Tick(float DeltaTime)
```

AST · строки 81–85

```
83 Если (AppleControllerInterface.IsValid())
83   Вызывает AppleControllerInterface->Tick(DeltaTime)
```

<a id="sym-1170988"></a>

## FMacControllerInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 86 · function

```
void FMacControllerInterface::SendControllerEvents()
```

AST · строки 86–90

```
88 Если (AppleControllerInterface.IsValid())
88   Вызывает AppleControllerInterface->SendControllerEvents()
89 Иначе
89   Если (HIDControllerInterface.IsValid())
89     Вызывает HIDControllerInterface->SendControllerEvents()
```

<a id="sym-1170989"></a>

## FMacControllerInterface::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 91 · function

```
bool FMacControllerInterface::IsGamepadAttached() const
```

AST · строки 91–96

```
93 Если (AppleControllerInterface.IsValid())
93   Возвращает AppleControllerInterface->IsGamepadAttached()
94 Иначе
94   Если (HIDControllerInterface.IsValid())
94     Возвращает HIDControllerInterface->IsGamepadAttached()
95 Возвращает false
```

<a id="sym-1170990"></a>

## FMacControllerInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 100 · function

```
void FMacControllerInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 100–103

```
102 Если (AppleControllerInterface.IsValid())
102   Вызывает AppleControllerInterface->SetForceFeedbackChannelValue(ControllerId, ChannelType, Value)
```

<a id="sym-1170991"></a>

## FMacControllerInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 104 · function

```
void FMacControllerInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 104–107

```
106 Если (AppleControllerInterface.IsValid())
106   Вызывает AppleControllerInterface->SetForceFeedbackChannelValues(ControllerId, Values)
```

<a id="sym-1170992"></a>

## FMacControllerInterface::SetLightColor

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 108 · function

```
void FMacControllerInterface::SetLightColor(int32 ControllerId,FColor Color)
```

AST · строки 108–111

```
110 Если (AppleControllerInterface.IsValid())
110   Вызывает AppleControllerInterface->SetLightColor(ControllerId, Color)
```

<a id="sym-1170993"></a>

## FMacControllerInterface::ResetLightColor

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 112 · function

```
void FMacControllerInterface::ResetLightColor(int32 ControllerId)
```

AST · строки 112–115

```
114 Если (AppleControllerInterface.IsValid())
114   Вызывает AppleControllerInterface->ResetLightColor(ControllerId)
```

<a id="sym-1170994"></a>

## FMacControllerInterface::SetDeviceProperty

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 116 · function

```
void FMacControllerInterface::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

AST · строки 116–119

```
118 Если (AppleControllerInterface.IsValid())
118   Вызывает AppleControllerInterface->SetDeviceProperty(ControllerId, Property)
```

<a id="sym-1170995"></a>

## FMacControllerInterface::FMacControllerInterface

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 121 · function

```
FMacControllerInterface::FMacControllerInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 121–131

```
123 Если (CVarMacControllerPreferGCImpl.GetValueOnAnyThread() > 0)
125   Записывает в AppleControllerInterface значение FAppleControllerInterface::Create(InMessageHandler)
127 Иначе
129   Записывает в HIDControllerInterface значение HIDInputInterface::Create(InMessageHandler)
```

<a id="sym-1170996"></a>

## FMacApplication::CreateMacApplication

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 139 · function

```
FMacApplication * FMacApplication::CreateMacApplication()
```

AST · строки 139–143

```
141 Записывает в MacApplication значение new FMacApplication()
142 Возвращает MacApplication
```

<a id="sym-1170997"></a>

## FMacApplication::FMacApplication

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 145 · function

```
FMacApplication::FMacApplication()
```

AST с фрагментами · строки 145–257

```
146 Инициализирует — : GenericApplication(MakeShareable(new FMacCursor())) , bUsingHighPrecisionMouseInput(false) , bUsingTrackpad(false) , LastPressedMouseButton(EMouseButtons::Invalid) , bIsProcessingDeferredEvents(false) , HIDInput(MakeShareable(new FMacControllerInterface(MessageHandler))) , bHasLoadedInputPlugins(false) , DraggedWindow(nullptr) , WindowUnderCursor(nullptr) , SystemResolutionX(0) , SystemResolutionY(0) , bSystemModalMode(false) , ModifierKeysFlags(0) , CurrentModifierFlags(0) , bIsRightClickEmulationEnabled(true) , bEmulatingRightClick(false) , bIgnoreMouseMoveDelta(0) , bMouseInputNeedsReassociation(false) , bIsWorkspaceSessionActive(true) , KeyBoardLayoutData(nil) #if WITH_ACCESSIBILITY , AccessibilityCacheTimer(Nil) , AccessibilityAnnouncementDelayTimer(Nil) #endif , LastNativeEvent(nil) , bDisplayReconfiguring(false)
173 Записывает в TextInputMethodSystem значение MakeShareable(new FMacTextInputMethodSystem)
174 Если (!TextInputMethodSystem->Initialize())
176   Вызывает TextInputMethodSystem.Reset()
179 Вызывает MainThreadCall(^{ AppActivationObserver = [[NSNotificationCenter defaultCenter] addObserverForName:NSApplicationDidBecomeActiveNotification object:[NSApplication sharedApplication] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification) { OnApplicationDidBecomeActive(); }]; AppDeactivationObserver = [[NSNotificationCenter defaultCenter] addObserverForName:NSApplicationWillResignActiveNotification object:[NSApplication sharedApplication] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification) { OnApplicationWillResignActive(); }]; WorkspaceActivationObserver = [[[NSWorkspace sharedWorkspace] notificationCenter] addObserverForName:NSWorkspaceSessionDidBecomeActiveNotification object:[NSWorkspace sharedWorkspace] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification){ bIsWorkspaceSessionActive = true; }]; WorkspaceDeactivationObserver = [[[NSWorkspace sharedWorkspace] notificationCenter] addObserverForName:NSWorkspaceSessionDidResignActiveNotification object:[NSWorkspace sharedWorkspace] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification){ bIsWorkspaceSessionActive = false; }]; WorkspaceActiveSpaceChangeObserver = [[[NSWorkspace sharedWorkspace] notificationCenter] addObserverForName:NSWorkspaceActiveSpaceDidChangeNotification object:[NSWorkspace sharedWorkspace] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification){ OnActiveSpaceDidChange(); }]; ScreensDidWakeObserver = [[[NSWorkspace sharedWorkspace] notificationCenter] addObserverForName:NSWorkspaceScreensDidWakeNotification object:[NSWorkspace sharedWorkspace] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification){ ReassociateMouseInput(); }]; SystemDidWakeObserver = [[[NSWorkspace sharedWorkspace] notificationCenter] addObserverForName:NSWorkspaceDidWakeNotification object:[NSWorkspace sharedWorkspace] queue:[NSOperationQueue mainQueue] usingBlock:^(NSNotification* Notification){ ReassociateMouseInput(); }]; MouseMovedEventMonitor = [NSEvent addGlobalMonitorForEventsMatchingMask:NSEventMaskMouseMoved handler:^(NSEvent* Event) { DeferEvent(Event); }]; EventMonitor = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskAny handler:^(NSEvent* Event) { return HandleNSEvent(Event); }]; CGDisplayRegisterReconfigurationCallback(FMacApplication::OnDisplayReconfiguration, this); CacheKeyboardInputSource(); WindowUnderCursor = [FindSlateWindowUnderCursor() retain]; })
225 Фрагмент с неоднозначным синтаксисом — #if WITH_EDITOR NSMutableArray* MultiTouchDevices = (__bridge NSMutableArray*)MTDeviceCreateList(); for (id Device in MultiTouchDevices) { MTRegisterContactFrameCallback((void*)Device, FMacApplication::MTContactCallback); MTDeviceStart((void*)Device, 0); } [MultiTouchDevices release]; FMemory::Memzero(GestureUsage); LastGestureUsed = EGestureEvent::None; FCoreDelegates::PreSlateModalWithContext.AddRaw(this, &FMacApplication::StartScopedModalEvent); FCoreDelegates::PostSlateModalWithContext.AddRaw(this, &FMacApplication::EndScopedModalEvent); #endif FMacApplication::OnDisplayReconfiguration(kCGNullDirectDisplay, kCGDisplayDesktopShapeChangedFlag, this); // Listen for res changes to update targeted fullscreen res FCoreDelegates::OnSystemResolutionChanged.AddLambda([this](uint32 ResolutionX, uint32 ResolutionY) { SystemResolutionX = ResolutionX; SystemResolutionY = ResolutionY; }); if (MacApplicationCVars::bUseNewMouseControllerForMovement) { // Only use the movement capabilities from the controller. For button input handling we need the context about on which window the event is happening // but that is not supported by GC Mouse yet. In this setup we use Appkit to handle Mouse button and non precision movement modes, and the new Mouse controller // (GC Mouse based) for high precision movement MouseController = MakeShared<FAppleMouseController>(MessageHandler, EMouseControllerCapabilities::Movement); MouseController->OnMovementDispatched().AddRaw(this, &FMacApplication::HandleMouseControllerMovement); }
```

<a id="sym-1170998"></a>

## FMacApplication::FMacApplication::__anonc22ba6640102

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 244 · function

```
FMacApplication::FMacApplication::__anonc22ba6640102(uint32 ResolutionX, uint32 ResolutionY)
```

Лямбда AST · строки 244–247

```
244 Захват лямбды — [this]
245 Записывает в SystemResolutionX значение ResolutionX
246 Записывает в SystemResolutionY значение ResolutionY
```

<a id="sym-1170999"></a>

## FMacApplication::~FMacApplication

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 259 · function

```
FMacApplication::~FMacApplication()
```

AST с фрагментами · строки 259–350

```
261 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
263 Если (MenuBarShutdownFunc)
265   Вызывает MenuBarShutdownFunc()
268 Вызывает MainThreadCall(^{ #if WITH_ACCESSIBILITY if(GetAccessibleMessageHandler()->IsActive()) { OnVoiceoverDisabled(); } if(AccessibilityCacheTimer != Nil) { [AccessibilityCacheTimer release]; } if(AccessibilityAnnouncementDelayTimer) { [AccessibilityAnnouncementDelayTimer release]; } [[FMacAccessibilityManager AccessibilityManager] TearDown]; #endif if (MouseMovedEventMonitor) { [NSEvent removeMonitor:MouseMovedEventMonitor]; } if (EventMonitor) { [NSEvent removeMonitor:EventMonitor]; } if (AppActivationObserver) { [[NSNotificationCenter defaultCenter] removeObserver:AppActivationObserver]; } if (AppDeactivationObserver) { [[NSNotificationCenter defaultCenter] removeObserver:AppDeactivationObserver]; } if (WorkspaceActivationObserver) { [[NSNotificationCenter defaultCenter] removeObserver:WorkspaceActivationObserver]; } if (WorkspaceDeactivationObserver) { [[NSNotificationCenter defaultCenter] removeObserver:WorkspaceDeactivationObserver]; } if (WorkspaceActiveSpaceChangeObserver) { [[NSNotificationCenter defaultCenter] removeObserver:WorkspaceActiveSpaceChangeObserver]; } if (ScreensDidWakeObserver) { [[[NSWorkspace sharedWorkspace] notificationCenter] removeObserver:ScreensDidWakeObserver]; } if (SystemDidWakeObserver) { [[[NSWorkspace sharedWorkspace] notificationCenter] removeObserver:SystemDidWakeObserver]; } CGDisplayRemoveReconfigurationCallback(FMacApplication::OnDisplayReconfiguration, this); if(KeyBoardLayoutData != nil) { [KeyBoardLayoutData release]; KeyBoardLayoutData = nil; } [WindowUnderCursor release]; })
334 Если (TextInputMethodSystem.IsValid())
336   Вызывает TextInputMethodSystem->Terminate()
338 Ветка препроцессора — #if WITH_EDITOR
339   Вызывает FCoreDelegates::PreModal.RemoveAll(this)
340   Вызывает FCoreDelegates::PostModal.RemoveAll(this)
343 Если (MouseController)
345   Вызывает MouseController->OnMovementDispatched().RemoveAll(this)
346   Вызывает MouseController.Reset()
349 Записывает в MacApplication значение nullptr
```

<a id="sym-1171000"></a>

## FMacApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Mac/MacApplication.cpp, строка 352 · function

```
void FMacApplication::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 352–361

```
354 Вызывает GenericApplication::SetMessageHandler(InMessageHandler)
355 Вызывает HIDInput->SetMessageHandler(InMessageHandler)
357 Если (MouseController)
359   Вызывает MouseController->SetMessageHandler(InMessageHandler)
```

