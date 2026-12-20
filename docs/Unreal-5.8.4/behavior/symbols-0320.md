# Записи 319001–320000

[По модулям](README.md) · [Предыдущий том](symbols-0319.md) · [Следующий том](symbols-0321.md)

<a id="sym-319001"></a>

## FRecordingMessageHandler::PlayOnKeyChar

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 227 · function

```
void FRecordingMessageHandler::PlayOnKeyChar(FArchive & Ar)
```

AST · строки 227–231

```
229 Объявляет — TwoParamMsg<TCHAR, bool> Msg(Ar);
230 Вызывает OnKeyChar(Msg.Param1, Msg.Param2)
```

<a id="sym-319002"></a>

## FRecordingMessageHandler::OnKeyDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 233 · function

```
bool FRecordingMessageHandler::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 233–247

```
235 Если (IsRecording())
237   Объявляет — ThreeParamMsg<int32, TCHAR, bool> Msg(KeyCode, CharacterCode, IsRepeat);
238   Вызывает RecordMessage(TEXT("OnKeyDown"), Msg.AsData())
241 Если (bConsumeInput)
243   Возвращает true
246 Возвращает FProxyMessageHandler::OnKeyDown(KeyCode, CharacterCode, IsRepeat)
```

<a id="sym-319003"></a>

## FRecordingMessageHandler::PlayOnKeyDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 249 · function

```
void FRecordingMessageHandler::PlayOnKeyDown(FArchive & Ar)
```

AST · строки 249–253

```
251 Объявляет — ThreeParamMsg<int32, TCHAR, bool> Msg(Ar);
252 Вызывает OnKeyDown(Msg.Param1, Msg.Param2, Msg.Param3)
```

<a id="sym-319004"></a>

## FRecordingMessageHandler::OnKeyUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 256 · function

```
bool FRecordingMessageHandler::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 256–270

```
258 Если (IsRecording())
260   Объявляет — ThreeParamMsg<int32, TCHAR, bool> Msg(KeyCode, CharacterCode, IsRepeat);
261   Вызывает RecordMessage(TEXT("OnKeyUp"), Msg.AsData())
264 Если (bConsumeInput)
266   Возвращает true
269 Возвращает FProxyMessageHandler::OnKeyUp(KeyCode, CharacterCode, IsRepeat)
```

<a id="sym-319005"></a>

## FRecordingMessageHandler::PlayOnKeyUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 272 · function

```
void FRecordingMessageHandler::PlayOnKeyUp(FArchive & Ar)
```

AST · строки 272–276

```
274 Объявляет — ThreeParamMsg<int32, TCHAR, bool> Msg(Ar);
275 Вызывает OnKeyUp(Msg.Param1, Msg.Param2, Msg.Param3)
```

<a id="sym-319006"></a>

## FRecordingMessageHandler::OnTouchStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 278 · function

```
bool FRecordingMessageHandler::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 278–321

```
280 Если (IsRecording())
282   Объявляет — FVector2f Normalized;
284   Если (ConvertToNormalizedScreenLocation(Location, Normalized))
287     Объявляет — FourParamMsg<FVector2f, int32, int32, float> Msg(Normalized, TouchIndex, ControllerId, Force);
288     Вызывает RecordMessage(TEXT("OnTouchStarted"), Msg.AsData())
292 Объявляет — bool bRouteMessageResult = true;
293 Если (bTryRouteTouchMessageToWidget)
295   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(Location);
296   Если (WidgetPath.IsValid())
298     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
299     Объявляет — FPointerEvent PointerEvent(ControllerId, TouchIndex, Location, Location, Force, true);
300     Записывает в bRouteMessageResult значение FSlateApplication::Get().RoutePointerDownEvent(WidgetPath, PointerEvent).IsEventHandled()
301     Если (!bRouteMessageResult && OnRouteTouchDownToWidgetFailedDelegate.IsBound())
303       Вызывает OnRouteTouchDownToWidgetFailedDelegate.Broadcast(Location)
308 Записывает в bIsTouching значение true
309 Записывает в LastTouchLocation значение Location
311 Если (bConsumeInput)
313   Возвращает true
315 Если (bTryRouteTouchMessageToWidget)
317   Возвращает bRouteMessageResult
320 Возвращает FProxyMessageHandler::OnTouchStarted(Window, Location, Force, TouchIndex, ControllerId)
```

<a id="sym-319007"></a>

## FRecordingMessageHandler::PlayOnTouchStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 323 · function

```
void FRecordingMessageHandler::PlayOnTouchStarted(FArchive & Ar)
```

AST · строки 323–339

```
327 Объявляет — FourParamMsg<FVector2f, int32, int32, float > Msg(Ar);
328 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(Msg.Param1);
330 Объявляет — TSharedPtr<FGenericWindow> Window;
332 Если (TSharedPtr<SWindow> PlaybackWindowPinned = PlaybackWindow.Pin())
334   Записывает в Window значение PlaybackWindowPinned->GetNativeWindow()
338 Вызывает OnTouchStarted(Window, ScreenLocation, Msg.Param4, Msg.Param2, Msg.Param3 )
```

<a id="sym-319008"></a>

## FRecordingMessageHandler::OnTouchMoved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 341 · function

```
bool FRecordingMessageHandler::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 341–381

```
343 Если (IsRecording())
345   Объявляет — FVector2f Normalized;
347   Если (ConvertToNormalizedScreenLocation(Location, Normalized))
350     Объявляет — FourParamMsg<FVector2f, int32, int32, float> Msg(Normalized, TouchIndex, ControllerId, Force);
351     Вызывает OutputWriter->RecordMessage(TEXT("OnTouchMoved"), Msg.AsData())
355 Объявляет — bool bRouteMessageResult = true;
356 Если (bTryRouteTouchMessageToWidget)
358   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(Location);
359   Если (WidgetPath.IsValid())
361     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
362     Объявляет — FPointerEvent PointerEvent(ControllerId, TouchIndex, Location, LastTouchLocation, Force, true);
363     Объявляет — bool bIsSynthetic = false;
364     Записывает в bRouteMessageResult значение FSlateApplication::Get().RoutePointerMoveEvent(WidgetPath, PointerEvent, bIsSynthetic)
368 Записывает в bIsTouching значение true
369 Записывает в LastTouchLocation значение Location
371 Если (bConsumeInput)
373   Возвращает true
375 Если (bTryRouteTouchMessageToWidget)
377   Возвращает bRouteMessageResult
380 Возвращает FProxyMessageHandler::OnTouchMoved(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-319009"></a>

## FRecordingMessageHandler::PlayOnTouchMoved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 383 · function

```
void FRecordingMessageHandler::PlayOnTouchMoved(FArchive & Ar)
```

AST · строки 383–391

```
387 Объявляет — FourParamMsg<FVector2f, int32, int32, float > Msg(Ar);
388 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(Msg.Param1);
390 Вызывает OnTouchMoved(ScreenLocation, Msg.Param4, Msg.Param2, Msg.Param3)
```

<a id="sym-319010"></a>

## FRecordingMessageHandler::OnTouchEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 393 · function

```
bool FRecordingMessageHandler::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

AST · строки 393–433

```
395 Если (IsRecording())
397   Объявляет — FVector2f Normalized;
400   Если (ConvertToNormalizedScreenLocation(Location, Normalized) == false)
402     Вызывает ConvertToNormalizedScreenLocation(LastTouchLocation, Normalized)
405   Объявляет — ThreeParamMsg<FVector2f, int32, int32> Msg(Normalized, TouchIndex, ControllerId);
406   Вызывает OutputWriter->RecordMessage(TEXT("OnTouchEnded"), Msg.AsData())
409 Объявляет — bool bRouteMessageResult = true;
410 Если (bTryRouteTouchMessageToWidget)
412   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(Location);
413   Если (WidgetPath.IsValid())
415     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
416     Объявляет — FPointerEvent PointerEvent(ControllerId, TouchIndex, Location, Location, 0.0f, true);
417     Записывает в bRouteMessageResult значение FSlateApplication::Get().RoutePointerUpEvent(WidgetPath, PointerEvent).IsEventHandled()
421 Записывает в bIsTouching значение false
423 Если (bConsumeInput)
425   Возвращает true
427 Если (bTryRouteTouchMessageToWidget)
429   Возвращает bRouteMessageResult
432 Возвращает FProxyMessageHandler::OnTouchEnded(Location, TouchIndex, ControllerId)
```

<a id="sym-319011"></a>

## FRecordingMessageHandler::PlayOnTouchEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 436 · function

```
void FRecordingMessageHandler::PlayOnTouchEnded(FArchive & Ar)
```

AST · строки 436–443

```
440 Объявляет — ThreeParamMsg<FVector2f, int32, int32 > Msg(Ar);
441 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(Msg.Param1);
442 Вызывает OnTouchEnded(ScreenLocation, Msg.Param2, Msg.Param3)
```

<a id="sym-319012"></a>

## FRecordingMessageHandler::OnTouchForceChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 445 · function

```
bool FRecordingMessageHandler::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 445–486

```
447 Если (IsRecording())
449   Объявляет — FVector2f Normalized;
451   Если (ConvertToNormalizedScreenLocation(Location, Normalized))
454     Объявляет — FourParamMsg<FVector2f, int32, int32, float> Msg(Normalized, TouchIndex, ControllerId, Force);
455     Вызывает OutputWriter->RecordMessage(TEXT("OnTouchForceChanged"), Msg.AsData())
459 Объявляет — bool bRouteMessageResult = true;
460 Если (bTryRouteTouchMessageToWidget)
462   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(Location);
463   Если (WidgetPath.IsValid())
465     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
466     Объявляет — FPointerEvent PointerEvent(ControllerId, TouchIndex, Location, Location, Force, true, true, false);
467     Объявляет — bool bIsSynthetic = false;
468     Записывает в bRouteMessageResult значение FSlateApplication::Get().RoutePointerMoveEvent(WidgetPath, PointerEvent, bIsSynthetic)
469     Возвращает true
473 Записывает в bIsTouching значение true
474 Записывает в LastTouchLocation значение Location
476 Если (bConsumeInput)
478   Возвращает true
480 Если (bTryRouteTouchMessageToWidget)
482   Возвращает bRouteMessageResult
485 Возвращает FProxyMessageHandler::OnTouchForceChanged(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-319013"></a>

## FRecordingMessageHandler::PlayOnTouchForceChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 488 · function

```
void FRecordingMessageHandler::PlayOnTouchForceChanged(FArchive & Ar)
```

AST · строки 488–495

```
492 Объявляет — FourParamMsg<FVector2f, int32, int32, float > Msg(Ar);
493 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(Msg.Param1);
494 Вызывает OnTouchForceChanged(ScreenLocation, Msg.Param4, Msg.Param2, Msg.Param3)
```

<a id="sym-319014"></a>

## FRecordingMessageHandler::OnTouchFirstMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 497 · function

```
bool FRecordingMessageHandler::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 497–537

```
499 Если (IsRecording())
501   Объявляет — FVector2f Normalized;
503   Если (ConvertToNormalizedScreenLocation(Location, Normalized))
506     Объявляет — FourParamMsg<FVector2f, int32, int32, float> Msg(Normalized, TouchIndex, ControllerId, Force);
507     Вызывает OutputWriter->RecordMessage(TEXT("OnTouchFirstMove"), Msg.AsData())
511 Объявляет — bool bRouteMessageResult = true;
512 Если (bTryRouteTouchMessageToWidget)
514   Объявляет — FWidgetPath WidgetPath = FindRoutingMessageWidget(Location);
515   Если (WidgetPath.IsValid())
517     Объявляет — FScopedSwitchWorldHack SwitchWorld(WidgetPath);
518     Объявляет — FPointerEvent PointerEvent(ControllerId, TouchIndex, Location, LastTouchLocation, Force, true, false, true);
519     Объявляет — bool bIsSynthetic = false;
520     Записывает в bRouteMessageResult значение FSlateApplication::Get().RoutePointerMoveEvent(WidgetPath, PointerEvent, bIsSynthetic)
524 Записывает в bIsTouching значение true
525 Записывает в LastTouchLocation значение Location
527 Если (bConsumeInput)
529   Возвращает true
531 Если (bTryRouteTouchMessageToWidget)
533   Возвращает bRouteMessageResult
536 Возвращает FProxyMessageHandler::OnTouchFirstMove(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-319015"></a>

## FRecordingMessageHandler::PlayOnTouchFirstMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 539 · function

```
void FRecordingMessageHandler::PlayOnTouchFirstMove(FArchive & Ar)
```

AST · строки 539–547

```
543 Объявляет — FourParamMsg<FVector2f, int32, int32, float > Msg(Ar);
544 Объявляет — FVector2D ScreenLocation = ConvertFromNormalizedScreenLocation(Msg.Param1);
546 Вызывает OnTouchFirstMove(ScreenLocation, Msg.Param4, Msg.Param2, Msg.Param3)
```

<a id="sym-319016"></a>

## FRecordingMessageHandler::OnBeginGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 550 · function

```
void FRecordingMessageHandler::OnBeginGesture()
```

AST · строки 550–564

```
552 Если (IsRecording())
554   Объявляет — NoParamMsg Msg;
555   Вызывает OutputWriter->RecordMessage(TEXT("OnBeginGesture"), Msg.AsData())
558 Если (bConsumeInput)
560   Завершает вызов без значения
563 Вызывает FProxyMessageHandler::OnBeginGesture()
```

<a id="sym-319017"></a>

## FRecordingMessageHandler::PlayOnBeginGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 566 · function

```
void FRecordingMessageHandler::PlayOnBeginGesture(FArchive & Ar)
```

Передаёт управление OnBeginGesture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает OnBeginGesture()
```

<a id="sym-319018"></a>

## FRecordingMessageHandler::OnTouchGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 571 · function

```
bool FRecordingMessageHandler::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

AST · строки 571–590

```
573 Если (IsRecording())
576   Объявляет — FourParamMsg<uint32, FVector2f, float, bool> Msg( (uint32)GestureType, FVector2f(Delta.X, Delta.Y), WheelDelta, bIsDirectionInvertedFromDevice);
581   Вызывает OutputWriter->RecordMessage(TEXT("OnTouchGesture"), Msg.AsData())
584 Если (bConsumeInput)
586   Возвращает true
589 Возвращает FProxyMessageHandler::OnTouchGesture(GestureType, Delta, WheelDelta, bIsDirectionInvertedFromDevice)
```

<a id="sym-319019"></a>

## FRecordingMessageHandler::PlayOnTouchGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 592 · function

```
void FRecordingMessageHandler::PlayOnTouchGesture(FArchive & Ar)
```

AST · строки 592–596

```
594 Объявляет — FourParamMsg<uint32, FVector2f, float, bool> Msg(Ar);
595 Вызывает OnTouchGesture((EGestureEvent)Msg.Param1, FVector2D(Msg.Param2.X, Msg.Param2.Y), Msg.Param3, Msg.Param4)
```

<a id="sym-319020"></a>

## FRecordingMessageHandler::OnEndGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 598 · function

```
void FRecordingMessageHandler::OnEndGesture()
```

AST · строки 598–612

```
600 Если (IsRecording())
602   Объявляет — NoParamMsg Msg;
603   Вызывает OutputWriter->RecordMessage(TEXT("OnEndGesture"), Msg.AsData())
606 Если (bConsumeInput)
608   Завершает вызов без значения
611 Вызывает FProxyMessageHandler::OnEndGesture()
```

<a id="sym-319021"></a>

## FRecordingMessageHandler::PlayOnEndGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 614 · function

```
void FRecordingMessageHandler::PlayOnEndGesture(FArchive & Ar)
```

Передаёт управление OnEndGesture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает OnEndGesture()
```

<a id="sym-319022"></a>

## FRecordingMessageHandler::OnMotionDetected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 619 · function

```
bool FRecordingMessageHandler::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

AST · строки 619–639

```
621 Если (IsRecording())
624   Объявляет — FiveParamMsg<FVector3f, FVector3f, FVector3f, FVector3f, int32> Msg( FVector3f(Tilt.X, Tilt.Y, Tilt.Z), FVector3f(RotationRate.X, RotationRate.Y, RotationRate.Z), FVector3f(Gravity.X, Gravity.Y, Gravity.Z), FVector3f(Acceleration.X, Acceleration.Y, Acceleration.Z), ControllerId);
630   Вызывает OutputWriter->RecordMessage(TEXT("OnMotionDetected"), Msg.AsData())
633 Если (bConsumeInput)
635   Возвращает true
638 Возвращает FProxyMessageHandler::OnMotionDetected(Tilt, RotationRate, Gravity, Acceleration, ControllerId)
```

<a id="sym-319023"></a>

## FRecordingMessageHandler::PlayOnMotionDetected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 641 · function

```
void FRecordingMessageHandler::PlayOnMotionDetected(FArchive & Ar)
```

AST · строки 641–651

```
644 Объявляет — FiveParamMsg<FVector3f, FVector3f, FVector3f, FVector3f, int32 > Msg(Ar);
645 Вызывает OnMotionDetected( FVector(Msg.Param1.X, Msg.Param1.Y, Msg.Param1.Z), FVector(Msg.Param2.X, Msg.Param2.Y, Msg.Param2.Z), FVector(Msg.Param3.X, Msg.Param3.Y, Msg.Param3.Z), FVector(Msg.Param4.X, Msg.Param4.Y, Msg.Param4.Z), Msg.Param5)
```

<a id="sym-319024"></a>

## FRecordingMessageHandler::PlayOnControllerAnalog

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 655 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FRecordingMessageHandler::PlayOnControllerAnalog(FArchive & Ar)
```

AST · строки 655–665

```
657 Объявляет — ThreeParamMsg<FString, int32, float > Msg(Ar);
659 Объявляет — const int32 LegacyControllerId = Msg.Param2;
660 Объявляет — FPlatformUserId PlatformUser = PLATFORMUSERID_NONE;
661 Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
662 Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(LegacyControllerId, PlatformUser, DeviceId)
664 Вызывает OnControllerAnalog(FName(*Msg.Param1), PlatformUser, DeviceId, Msg.Param3)
```

<a id="sym-319025"></a>

## FRecordingMessageHandler::PlayOnControllerButtonPressed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 667 · function

```
void FRecordingMessageHandler::PlayOnControllerButtonPressed(FArchive & Ar)
```

AST · строки 667–677

```
669 Объявляет — ThreeParamMsg<FString, int32, bool > Msg(Ar);
671 Объявляет — const int32 LegacyControllerId = Msg.Param2;
672 Объявляет — FPlatformUserId PlatformUser = PLATFORMUSERID_NONE;
673 Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
674 Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(LegacyControllerId, PlatformUser, DeviceId)
676 Вызывает OnControllerButtonPressed(FName(*Msg.Param1), PlatformUser, DeviceId, Msg.Param3)
```

<a id="sym-319026"></a>

## FRecordingMessageHandler::PlayOnControllerButtonReleased

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 679 · function

```
void FRecordingMessageHandler::PlayOnControllerButtonReleased(FArchive & Ar)
```

AST · строки 679–689

```
681 Объявляет — ThreeParamMsg<FString, int32, bool > Msg(Ar);
683 Объявляет — const int32 LegacyControllerId = Msg.Param2;
684 Объявляет — FPlatformUserId PlatformUser = PLATFORMUSERID_NONE;
685 Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
686 Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(LegacyControllerId, PlatformUser, DeviceId)
688 Вызывает OnControllerButtonReleased(FName(*Msg.Param1), PlatformUser, DeviceId, Msg.Param3)
```

<a id="sym-319027"></a>

## FRecordingMessageHandler::OnControllerAnalog

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 692 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FRecordingMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

AST · строки 692–706

```
694 Если (IsRecording())
696   Объявляет — FourParamMsg<FString, int32, int32, float> Msg(KeyName.ToString(), PlatformUserId.GetInternalId(), InputDeviceId.GetId(), AnalogValue);
697   Вызывает RecordMessage(TEXT("OnControllerAnalogWithPlatformUser"), Msg.AsData())
700 Если (bConsumeInput)
702   Возвращает true
705 Возвращает FProxyMessageHandler::OnControllerAnalog(KeyName, PlatformUserId, InputDeviceId, AnalogValue)
```

<a id="sym-319028"></a>

## FRecordingMessageHandler::PlayOnControllerAnalogWithPlatformUser

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 708 · function

```
void FRecordingMessageHandler::PlayOnControllerAnalogWithPlatformUser(FArchive & Ar)
```

AST · строки 708–712

```
710 Объявляет — FourParamMsg<FString, int32, int32, float> Msg(Ar);
711 Вызывает OnControllerAnalog(FName(*Msg.Param1), FPlatformUserId::CreateFromInternalId(Msg.Param2), FInputDeviceId::CreateFromInternalId(Msg.Param3), Msg.Param4)
```

<a id="sym-319029"></a>

## FRecordingMessageHandler::OnControllerButtonPressed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 714 · function

```
bool FRecordingMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 714–728

```
716 Если (IsRecording())
718   Объявляет — FourParamMsg<FString, int32, int32, bool> Msg(KeyName.ToString(), PlatformUserId.GetInternalId(), InputDeviceId.GetId(), IsRepeat);
719   Вызывает RecordMessage(TEXT("OnControllerButtonPressedWithPlatformUser"), Msg.AsData())
722 Если (bConsumeInput)
724   Возвращает true
727 Возвращает FProxyMessageHandler::OnControllerButtonPressed(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
```

<a id="sym-319030"></a>

## FRecordingMessageHandler::PlayOnControllerButtonPressedWithPlatformUser

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 730 · function

```
void FRecordingMessageHandler::PlayOnControllerButtonPressedWithPlatformUser(FArchive & Ar)
```

AST · строки 730–734

```
732 Объявляет — FourParamMsg<FString, int32, int32, bool> Msg(Ar);
733 Вызывает OnControllerButtonPressed(FName(*Msg.Param1), FPlatformUserId::CreateFromInternalId(Msg.Param2), FInputDeviceId::CreateFromInternalId(Msg.Param3), Msg.Param4)
```

<a id="sym-319031"></a>

## FRecordingMessageHandler::OnControllerButtonReleased

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 736 · function

```
bool FRecordingMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 736–750

```
738 Если (IsRecording())
740   Объявляет — FourParamMsg<FString, int32, int32, bool> Msg(KeyName.ToString(), PlatformUserId.GetInternalId(), InputDeviceId.GetId(), IsRepeat);
741   Вызывает RecordMessage(TEXT("OnControllerButtonReleasedWithPlatformUser"), Msg.AsData())
744 Если (bConsumeInput)
746   Возвращает true
749 Возвращает FProxyMessageHandler::OnControllerButtonReleased(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
```

<a id="sym-319032"></a>

## FRecordingMessageHandler::PlayOnControllerButtonReleasedWithPlatformUser

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 752 · function

```
void FRecordingMessageHandler::PlayOnControllerButtonReleasedWithPlatformUser(FArchive & Ar)
```

AST · строки 752–756

```
754 Объявляет — FourParamMsg<FString, int32, int32, bool> Msg(Ar);
755 Вызывает OnControllerButtonReleased(FName(*Msg.Param1), FPlatformUserId::CreateFromInternalId(Msg.Param2), FInputDeviceId::CreateFromInternalId(Msg.Param3), Msg.Param4)
```

<a id="sym-319033"></a>

## FRecordingMessageHandler::FindRoutingMessageWidget

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 758 · function

```
FWidgetPath FRecordingMessageHandler::FindRoutingMessageWidget(const FVector2D & Location) const
```

AST · строки 758–770

```
760 Если (TSharedPtr<SWindow> PlaybackWindowPinned = PlaybackWindow.Pin())
762   Если (PlaybackWindowPinned->AcceptsInput())
764     Объявляет — bool bIgnoreEnabledStatus = false;
765     Объявляет — TArray<FWidgetAndPointer> WidgetsAndCursors = PlaybackWindowPinned->GetHittestGrid().GetBubblePath(Location, FSlateApplication::Get().GetCursorRadius(), bIgnoreEnabledStatus);
766     Возвращает FWidgetPath(MoveTemp(WidgetsAndCursors))
769 Возвращает FWidgetPath()
```

<a id="sym-319034"></a>

## IRecordingMessageHandlerWriter::RecordMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 16 · prototype

```
void IRecordingMessageHandlerWriter::RecordMessage(const TCHAR * MsgName,const TArray<uint8> & Data)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319035"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FRecordedMessageDispatch,FArchive &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FRecordedMessageDispatch,FArchive &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-319036"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnRouteTouchDownToWidgetFailedDelegate,const FVector2D &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRouteTouchDownToWidgetFailedDelegate,const FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-319037"></a>

## FRecordingMessageHandler::FRect::FRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 26 · prototype

```
FRecordingMessageHandler::FRect::FRect()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319038"></a>

## FRecordingMessageHandler::FRect::FRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 28 · function

```
FRecordingMessageHandler::FRect::FRect(EForceInit)
```

AST · строки 28–33

```
29 Инициализирует — : X(0.0f) , Y(0.0f) , Width(0.0f) , Height(0.0f)
33 Пустое тело функции.
```

<a id="sym-319039"></a>

## FRecordingMessageHandler::FRect::FRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 35 · function

```
FRecordingMessageHandler::FRect::FRect(float InX,float InY,float InWidth,float InHeight)
```

AST · строки 35–40

```
36 Инициализирует — : X(InX) , Y(InY) , Width(InWidth) , Height(InHeight)
40 Пустое тело функции.
```

<a id="sym-319040"></a>

## FRecordingMessageHandler::FRect::FRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 42 · function

```
FRecordingMessageHandler::FRect::FRect(const FVector2D & Point,const FVector2D & Extents)
```

AST · строки 42–47

```
43 Инициализирует — : X(Point.X) , Y(Point.Y) , Width(Extents.X) , Height(Extents.Y)
47 Пустое тело функции.
```

<a id="sym-319041"></a>

## FRecordingMessageHandler::FRect::Contains

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 49 · function

```
bool FRecordingMessageHandler::FRect::Contains(FVector2D P) const
```

AST · строки 49–52

```
51 Возвращает P.X >= X && P.X < (X+Width) && P.Y >= Y && P.Y < (Y+Height)
```

<a id="sym-319042"></a>

## FRecordingMessageHandler::FRecordingMessageHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 61 · prototype

```
FRecordingMessageHandler::FRecordingMessageHandler(const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318991)

<a id="sym-319043"></a>

## FRecordingMessageHandler::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 63 · prototype

```
void FRecordingMessageHandler::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318999)

<a id="sym-319044"></a>

## FRecordingMessageHandler::PlayMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 65 · prototype

```
bool FRecordingMessageHandler::PlayMessage(const TCHAR * Message,TArray<uint8> Data)
```

[Разбор связанной реализации](symbols-0319.md#sym-318998)

<a id="sym-319045"></a>

## FRecordingMessageHandler::SetRecordingHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 67 · prototype

```
void FRecordingMessageHandler::SetRecordingHandler(IRecordingMessageHandlerWriter * InOutputWriter)
```

[Разбор связанной реализации](symbols-0319.md#sym-318992)

<a id="sym-319046"></a>

## FRecordingMessageHandler::SetConsumeInput

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 72 · function

```
void FRecordingMessageHandler::SetConsumeInput(bool bConsume)
```

Выполняет присваивание bConsumeInput из bConsume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в bConsumeInput значение bConsume
```

<a id="sym-319047"></a>

## FRecordingMessageHandler::IsConsumingInput

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 77 · function

```
bool FRecordingMessageHandler::IsConsumingInput() const
```

AST · строки 77–77

```
77 Возвращает bConsumeInput
```

<a id="sym-319048"></a>

## FRecordingMessageHandler::IsRecording

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 82 · function

```
bool FRecordingMessageHandler::IsRecording() const
```

Результат определяет оператор != для левого операнда OutputWriter и правого операнда nullptr.

AST · строки 82–82

```
82 Возвращает OutputWriter != nullptr
```

<a id="sym-319049"></a>

## FRecordingMessageHandler::SetPlaybackWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 87 · prototype

```
void FRecordingMessageHandler::SetPlaybackWindow(TWeakPtr<SWindow> InWindow,TWeakPtr<FSceneViewport> InViewport)
```

[Разбор связанной реализации](symbols-0319.md#sym-318994)

Комментарий исходника

```
Set the window to which the input should be forward to
```

<a id="sym-319050"></a>

## FRecordingMessageHandler::SetInputRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 89 · prototype

```
void FRecordingMessageHandler::SetInputRect(const FVector2D & TopLeft,const FVector2D & Extents)
```

[Разбор связанной реализации](symbols-0319.md#sym-318995)

<a id="sym-319051"></a>

## FRecordingMessageHandler::TryRouteTouchMessageToWidget

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 94 · function

```
void FRecordingMessageHandler::TryRouteTouchMessageToWidget(bool bInRouteMessageToWidget)
```

Выполняет присваивание bTryRouteTouchMessageToWidget из bInRouteMessageToWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в bTryRouteTouchMessageToWidget значение bInRouteMessageToWidget
```

<a id="sym-319052"></a>

## FRecordingMessageHandler::GetOnRouteTouchDownToWidgetFailedDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 96 · function

```
FOnRouteTouchDownToWidgetFailedDelegate & FRecordingMessageHandler::GetOnRouteTouchDownToWidgetFailedDelegate()
```

Границы Ctags · строки 96–96

```
96 Возвращает OnRouteTouchDownToWidgetFailedDelegate
```

<a id="sym-319053"></a>

## FRecordingMessageHandler::ShouldUsePlatformUserId

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 101 · function

```
bool FRecordingMessageHandler::ShouldUsePlatformUserId() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-319054"></a>

## FRecordingMessageHandler::OnKeyChar

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 109 · prototype

```
bool FRecordingMessageHandler::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0319.md#sym-319000)

Комментарий исходника

```
Keyboard handling
```

<a id="sym-319055"></a>

## FRecordingMessageHandler::OnKeyDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 110 · prototype

```
bool FRecordingMessageHandler::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0320.md#sym-319002)

<a id="sym-319056"></a>

## FRecordingMessageHandler::OnKeyUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 111 · prototype

```
bool FRecordingMessageHandler::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0320.md#sym-319004)

<a id="sym-319057"></a>

## FRecordingMessageHandler::OnBeginGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 116 · prototype

```
void FRecordingMessageHandler::OnBeginGesture()
```

[Разбор связанной реализации](symbols-0320.md#sym-319016)

Комментарий исходника

```
High-level gesture events
```

<a id="sym-319058"></a>

## FRecordingMessageHandler::OnTouchGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 117 · prototype

```
bool FRecordingMessageHandler::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

[Разбор связанной реализации](symbols-0320.md#sym-319018)

<a id="sym-319059"></a>

## FRecordingMessageHandler::OnEndGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 118 · prototype

```
void FRecordingMessageHandler::OnEndGesture()
```

[Разбор связанной реализации](symbols-0320.md#sym-319020)

<a id="sym-319060"></a>

## FRecordingMessageHandler::OnTouchStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 123 · prototype

```
bool FRecordingMessageHandler::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319006)

Комментарий исходника

```
Raw touch events
```

<a id="sym-319061"></a>

## FRecordingMessageHandler::OnTouchMoved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 124 · prototype

```
bool FRecordingMessageHandler::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319008)

<a id="sym-319062"></a>

## FRecordingMessageHandler::OnTouchEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 125 · prototype

```
bool FRecordingMessageHandler::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319010)

<a id="sym-319063"></a>

## FRecordingMessageHandler::OnTouchForceChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 126 · prototype

```
bool FRecordingMessageHandler::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319012)

<a id="sym-319064"></a>

## FRecordingMessageHandler::OnTouchFirstMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 127 · prototype

```
bool FRecordingMessageHandler::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319014)

<a id="sym-319065"></a>

## FRecordingMessageHandler::OnMotionDetected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 128 · prototype

```
bool FRecordingMessageHandler::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319022)

<a id="sym-319066"></a>

## FRecordingMessageHandler::OnControllerAnalog

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 133 · prototype

```
bool FRecordingMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

[Разбор связанной реализации](symbols-0320.md#sym-319027)

Комментарий исходника

```
Controller handling
```

<a id="sym-319067"></a>

## FRecordingMessageHandler::OnControllerButtonPressed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 134 · prototype

```
bool FRecordingMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0320.md#sym-319029)

<a id="sym-319068"></a>

## FRecordingMessageHandler::OnControllerButtonReleased

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 135 · prototype

```
bool FRecordingMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0320.md#sym-319031)

<a id="sym-319069"></a>

## FRecordingMessageHandler::ConvertToNormalizedScreenLocation

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 140 · prototype

```
bool FRecordingMessageHandler::ConvertToNormalizedScreenLocation(const FVector2D & InLocation,FVector2f & OutLocation)
```

[Разбор связанной реализации](symbols-0319.md#sym-318996)

<a id="sym-319070"></a>

## FRecordingMessageHandler::ConvertFromNormalizedScreenLocation

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 141 · prototype

```
FVector2D FRecordingMessageHandler::ConvertFromNormalizedScreenLocation(const FVector2f & ScreenLocation)
```

[Разбор связанной реализации](symbols-0319.md#sym-318997)

<a id="sym-319071"></a>

## FRecordingMessageHandler::RecordMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 143 · prototype

```
void FRecordingMessageHandler::RecordMessage(const TCHAR * MsgName,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-0319.md#sym-318993)

<a id="sym-319072"></a>

## FRecordingMessageHandler::PlayOnKeyChar

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 145 · prototype

```
void FRecordingMessageHandler::PlayOnKeyChar(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319001)

<a id="sym-319073"></a>

## FRecordingMessageHandler::PlayOnKeyDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 146 · prototype

```
void FRecordingMessageHandler::PlayOnKeyDown(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319003)

<a id="sym-319074"></a>

## FRecordingMessageHandler::PlayOnKeyUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 147 · prototype

```
void FRecordingMessageHandler::PlayOnKeyUp(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319005)

<a id="sym-319075"></a>

## FRecordingMessageHandler::PlayOnBeginGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 149 · prototype

```
void FRecordingMessageHandler::PlayOnBeginGesture(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319017)

<a id="sym-319076"></a>

## FRecordingMessageHandler::PlayOnTouchGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 150 · prototype

```
void FRecordingMessageHandler::PlayOnTouchGesture(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319019)

<a id="sym-319077"></a>

## FRecordingMessageHandler::PlayOnEndGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 151 · prototype

```
void FRecordingMessageHandler::PlayOnEndGesture(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319021)

<a id="sym-319078"></a>

## FRecordingMessageHandler::PlayOnTouchStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 153 · prototype

```
void FRecordingMessageHandler::PlayOnTouchStarted(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319007)

<a id="sym-319079"></a>

## FRecordingMessageHandler::PlayOnTouchMoved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 154 · prototype

```
void FRecordingMessageHandler::PlayOnTouchMoved(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319009)

<a id="sym-319080"></a>

## FRecordingMessageHandler::PlayOnTouchEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 155 · prototype

```
void FRecordingMessageHandler::PlayOnTouchEnded(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319011)

<a id="sym-319081"></a>

## FRecordingMessageHandler::PlayOnTouchForceChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 156 · prototype

```
void FRecordingMessageHandler::PlayOnTouchForceChanged(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319013)

<a id="sym-319082"></a>

## FRecordingMessageHandler::PlayOnTouchFirstMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 157 · prototype

```
void FRecordingMessageHandler::PlayOnTouchFirstMove(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319015)

<a id="sym-319083"></a>

## FRecordingMessageHandler::PlayOnMotionDetected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 158 · prototype

```
void FRecordingMessageHandler::PlayOnMotionDetected(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319023)

<a id="sym-319084"></a>

## FRecordingMessageHandler::PlayOnControllerAnalog

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 160 · prototype

```
void FRecordingMessageHandler::PlayOnControllerAnalog(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319024)

<a id="sym-319085"></a>

## FRecordingMessageHandler::PlayOnControllerButtonPressed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 161 · prototype

```
void FRecordingMessageHandler::PlayOnControllerButtonPressed(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319025)

<a id="sym-319086"></a>

## FRecordingMessageHandler::PlayOnControllerButtonReleased

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 162 · prototype

```
void FRecordingMessageHandler::PlayOnControllerButtonReleased(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319026)

<a id="sym-319087"></a>

## FRecordingMessageHandler::PlayOnControllerAnalogWithPlatformUser

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 164 · prototype

```
void FRecordingMessageHandler::PlayOnControllerAnalogWithPlatformUser(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319028)

<a id="sym-319088"></a>

## FRecordingMessageHandler::PlayOnControllerButtonPressedWithPlatformUser

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 165 · prototype

```
void FRecordingMessageHandler::PlayOnControllerButtonPressedWithPlatformUser(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319030)

<a id="sym-319089"></a>

## FRecordingMessageHandler::PlayOnControllerButtonReleasedWithPlatformUser

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 166 · prototype

```
void FRecordingMessageHandler::PlayOnControllerButtonReleasedWithPlatformUser(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0320.md#sym-319032)

<a id="sym-319090"></a>

## FRecordingMessageHandler::FindRoutingMessageWidget

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.h, строка 168 · prototype

```
FWidgetPath FRecordingMessageHandler::FindRoutingMessageWidget(const FVector2D & Location) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319033)

<a id="sym-319091"></a>

## FRemoteSessionClient::FRemoteSessionClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 13 · function

```
FRemoteSessionClient::FRemoteSessionClient(const TCHAR * InHostAddress)
```

AST · строки 13–65

```
15 Записывает в HostAddress значение InHostAddress
16 Записывает в ConnectionAttemptTimer значение FLT_MAX
17 Записывает в TimeConnectionAttemptStarted значение 0
18 Записывает в ConnectionTimeout значение 5
20 Записывает в IsConnecting значение false
23 Объявляет — bool bHasPort = false;
24 Если (HostAddress.StartsWith(TEXT("[")))
27   Объявляет — int32 CloseBracket;
28   Если (HostAddress.FindChar(TEXT(']'), CloseBracket))
30     Записывает в bHasPort значение HostAddress.Mid(CloseBracket + 1).StartsWith(TEXT(":"))
33 Иначе
37   Объявляет — int32 FirstColon = HostAddress.Find(TEXT(":"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
38   Объявляет — int32 LastColon = HostAddress.Find(TEXT(":"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
39   Записывает в bHasPort значение (FirstColon != INDEX_NONE && FirstColon == LastColon)
42 Если (!bHasPort)
44   Если (HostAddress.StartsWith(TEXT("[")))
47     Обновляет HostAddress операцией += с FString::Printf(TEXT(":%d"), (int32)IRemoteSessionModule::kDefaultPort)
49   Иначе
49     Если (HostAddress.Contains(TEXT(":")))
52       Записывает в HostAddress значение FString::Printf(TEXT("[%s]:%d"), *HostAddress, (int32)IRemoteSessionModule::kDefaultPort)
54     Иначе
57       Обновляет HostAddress операцией += с FString::Printf(TEXT(":%d"), (int32)IRemoteSessionModule::kDefaultPort)
62 Записывает в bIsUsingPixelStreaming значение false
64 Вызывает UE_LOGF(LogRemoteSession, Display, "Will attempt to connect to %ls..", *HostAddress)
```

<a id="sym-319092"></a>

## FRemoteSessionClient::~FRemoteSessionClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 67 · function

```
FRemoteSessionClient::~FRemoteSessionClient()
```

Передаёт управление CloseConnections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает CloseConnections()
```

<a id="sym-319093"></a>

## FRemoteSessionClient::IsConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 72 · function

```
bool FRemoteSessionClient::IsConnected() const
```

AST · строки 72–77

```
76 Возвращает FRemoteSessionRole::IsConnected() && Connection->GetPacketsReceived() > 0
```

<a id="sym-319094"></a>

## FRemoteSessionClient::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 79 · function

```
void FRemoteSessionClient::Tick(float DeltaTime)
```

AST · строки 79–102

```
81 Вызывает SCOPE_CYCLE_COUNTER(STAT_RDClientTick)
83 Если (IsConnected() == false)
85   Если (IsConnecting == false && HasError() == false)
87     Объявляет — const double TimeSinceLastAttempt = FPlatformTime::Seconds() - TimeConnectionAttemptStarted;
89     Если (TimeSinceLastAttempt >= 5.0)
91       Вызывает StartConnection()
95   Если (IsConnecting)
97     Вызывает CheckConnection()
101 Вызывает FRemoteSessionRole::Tick(DeltaTime)
```

<a id="sym-319095"></a>

## FRemoteSessionClient::StartConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 104 · function

```
void FRemoteSessionClient::StartConnection()
```

AST · строки 104–125

```
106 Вызывает check(IsConnecting == false)
108 Вызывает CloseConnections()
110 Если (IBackChannelTransport* Transport = IBackChannelTransport::Get())
112   Записывает в Connection значение Transport->CreateConnection(IBackChannelTransport::TCP)
114   Если (Connection.IsValid())
116     Если (Connection->Connect(*HostAddress))
118       Записывает в IsConnecting значение true
119       Вызывает check(Connection->GetSocket())
124 Записывает в TimeConnectionAttemptStarted значение FPlatformTime::Seconds()
```

<a id="sym-319096"></a>

## FRemoteSessionClient::CheckConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 127 · function

```
void FRemoteSessionClient::CheckConnection()
```

AST · строки 127–172

```
129 Вызывает check(IsConnected() == false && IsConnecting == true)
130 Вызывает check(Connection->GetSocket())
134 Объявляет — bool Success = Connection->WaitForConnection(0, [this](auto InConnection) { CreateOSCConnection(Connection.ToSharedRef()); UE_LOGF(LogRemoteSession, Log, "Connected to host at %ls", *HostAddress); IsConnecting = false; //SetReceiveInBackground(true); return true; });
147 Объявляет — const double TimeSpentConnecting = FPlatformTime::Seconds() - TimeConnectionAttemptStarted;
149 Если (IsConnected() == false)
151   Если (Success == false || TimeSpentConnecting >= ConnectionTimeout)
153     Записывает в IsConnecting значение false
155     Объявляет — FString Msg;
157     Если (TimeSpentConnecting >= ConnectionTimeout)
159       Записывает в Msg значение FString::Printf(TEXT("Timing out connection attempt after %.02f seconds"), TimeSpentConnecting)
161     Иначе
163       Записывает в Msg значение TEXT("Failed to check for connection. Aborting.")
166     Вызывает UE_LOGF(LogRemoteSession, Log, "%ls", *Msg)
168     Вызывает CloseConnections()
169     Записывает в TimeConnectionAttemptStarted значение FPlatformTime::Seconds()
```

<a id="sym-319097"></a>

## FRemoteSessionClient::CheckConnection::__anonfe973f7b0102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 135 · function

```
FRemoteSessionClient::CheckConnection::__anonfe973f7b0102(auto InConnection)
```

Лямбда AST · строки 135–145

```
134 Захват лямбды — [this]
136 Вызывает CreateOSCConnection(Connection.ToSharedRef())
138 Вызывает UE_LOGF(LogRemoteSession, Log, "Connected to host at %ls", *HostAddress)
140 Записывает в IsConnecting значение false
144 Возвращает true
```

<a id="sym-319098"></a>

## FRemoteSessionClient::BindEndpoints

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 174 · function

```
void FRemoteSessionClient::BindEndpoints(TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

AST · строки 174–185

```
176 Вызывает FRemoteSessionRole::BindEndpoints(InConnection)
179 Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionClient::OnReceiveChannelList);
180 Вызывает InConnection->AddRouteDelegate(kLegacyChannelSelectionEndPoint, Delegate)
181 Вызывает InConnection->AddRouteDelegate(kChannelListEndPoint, Delegate)
183 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionClient::OnReceiveHello)
184 Вызывает RegisterHelloRouteMessageDelegate(Delegate)
```

<a id="sym-319099"></a>

## FRemoteSessionClient::ProcessStateChange

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 187 · function

```
bool FRemoteSessionClient::ProcessStateChange(const ConnectionState NewState,const ConnectionState OldState)
```

AST · строки 187–202

```
189 Если (NewState == FRemoteSessionRole::ConnectionState::UnversionedConnection)
191   Вызывает BindEndpoints(OSCConnection)
194   Вызывает SendHello()
196   Вызывает SendLegacyVersionCheck()
198   Вызывает SetPendingState(FRemoteSessionRole::ConnectionState::EstablishingVersion)
201 Возвращает true
```

<a id="sym-319100"></a>

## FRemoteSessionClient::AppendExtraInfoToBackChannelPacket

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 204 · function

```
void FRemoteSessionClient::AppendExtraInfoToBackChannelPacket(TBackChannelSharedPtr<IBackChannelPacket> Packet)
```

AST · строки 204–213

```
206 Если (Packet->GetPath() == kHelloEndPoint)
208   Если (FModuleManager::Get().IsModuleLoaded("PixelStreaming2"))
210     Вызывает Packet->Write(TEXT("PSVersion"), TEXT("PS2"))
```

<a id="sym-319101"></a>

## FRemoteSessionClient::OnReceiveHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 215 · function

```
void FRemoteSessionClient::OnReceiveHello(IBackChannelPacket & Message)
```

AST · строки 215–234

```
218 Вызывает Message.ResetReading()
220 Объявляет — FString VerString;
221 Вызывает Message.Read(TEXT("Version"), VerString)
223 Вызывает RemotePixelStreamingVersion.Empty()
224 Вызывает Message.Read(TEXT("PSVersion"), RemotePixelStreamingVersion)
227 Объявляет — bool bLocalPSCapable = FModuleManager::Get().IsModuleLoaded("PixelStreaming2");
228 Записывает в bIsUsingPixelStreaming значение bLocalPSCapable && RemotePixelStreamingVersion == TEXT("PS2")
230 Вызывает UE_LOGF(LogRemoteSession, Log, "Negotiated streaming mode: %ls (host PSVersion: %ls, local PS2 module: %ls)", bIsUsingPixelStreaming ? TEXT("PixelStreaming") : TEXT("MJPEG"), RemotePixelStreamingVersion.IsEmpty() ? TEXT("none") : *RemotePixelStreamingVersion, bLocalPSCapable ? TEXT("loaded") : TEXT("not loaded"))
```

<a id="sym-319102"></a>

## FRemoteSessionClient::OnReceiveChannelList

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 236 · function

```
void FRemoteSessionClient::OnReceiveChannelList(IBackChannelPacket & Message)
```

AST · строки 236–311

```
238 Вызывает AvailableChannels.Empty()
241 Объявляет — FBackChannelOSCMessage& OSCMessage = *static_cast<FBackChannelOSCMessage*>(&Message);
243 Объявляет — int NumChannels = 0;
245 Если (!IsLegacyConnection())
247   Вызывает OSCMessage.Read(TEXT("ChannelCount"), NumChannels)
249   Если (NumChannels == 0)
251     Вызывает UE_LOGF(LogRemoteSession, Error, "Received ChannelList messsage with no channels!")
254   Объявляет — int ChannelTags = (OSCMessage.GetArgumentCount() - 1) / 2;
255   Вызывает ensureMsgf(NumChannels == ChannelTags, TEXT("Channel count was %d but number of channel pairs was %d"), NumChannels, ChannelTags)
257 Иначе
260   Записывает в NumChannels значение OSCMessage.GetArgumentCount() / 2
263 Цикл — for (int i = 0; i < NumChannels; i++)
265   Объявляет — FString ChannelName;
266   Объявляет — FString ChannelModeStr;
267   Объявляет — ERemoteSessionChannelMode ChannelMode = ERemoteSessionChannelMode::Unknown;
269   Вызывает OSCMessage.Read(TEXT("Name"), ChannelName)
271   Если (IsLegacyConnection())
274     Объявляет — int32 ChannelModeInt = 0;
275     Вызывает OSCMessage.Read(TEXT("Mode"), ChannelModeInt)
276     Записывает в ChannelMode значение (ERemoteSessionChannelMode)(ChannelModeInt+1)
278   Иначе
281     Вызывает OSCMessage.Read(TEXT("Mode"), ChannelModeStr)
282     Вызывает LexFromString(ChannelMode, *ChannelModeStr)
285   Если (ChannelName.Len() && ChannelMode > ERemoteSessionChannelMode::Unknown)
287     Вызывает UE_LOGF(LogRemoteSession, Log, "Remote host supports channel %ls with mode %ls", *ChannelName, ::LexToString((ERemoteSessionChannelMode)ChannelMode))
288     Вызывает AvailableChannels.Emplace(MoveTemp(ChannelName), ChannelMode)
290   Иначе
292     Вызывает UE_LOGF(LogRemoteSession, Error, "Failed to read channel from ChannelSelection message!")
296 Если (IsLegacyConnection())
299   Вызывает AsyncTask(ENamedThreads::GameThread, [this] { CreateChannels(AvailableChannels); })
302   Вызывает UE_LOGF(LogRemoteSession, Log, "Creating all channels for legacy connection")
304 Иначе
307   Вызывает AsyncTask(ENamedThreads::GameThread, [this] { ReceiveChannelListDelegate.Broadcast(this, AvailableChannels); })
```

<a id="sym-319103"></a>

## FRemoteSessionClient::OnReceiveChannelList::__anonfe973f7b0202

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 299 · function

```
FRemoteSessionClient::OnReceiveChannelList::__anonfe973f7b0202
```

Лямбда AST · строки 299–301

```
299 Захват лямбды — [this]
300 Вызывает CreateChannels(AvailableChannels)
```

<a id="sym-319104"></a>

## FRemoteSessionClient::OnReceiveChannelList::__anonfe973f7b0302

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.cpp, строка 307 · function

```
FRemoteSessionClient::OnReceiveChannelList::__anonfe973f7b0302
```

Лямбда AST · строки 307–309

```
307 Захват лямбды — [this]
308 Вызывает ReceiveChannelListDelegate.Broadcast(this, AvailableChannels)
```

<a id="sym-319105"></a>

## FRemoteSessionClient::FRemoteSessionClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 16 · prototype

```
FRemoteSessionClient::FRemoteSessionClient(const TCHAR * InHostAddress)
```

[Разбор связанной реализации](symbols-0320.md#sym-319091)

<a id="sym-319106"></a>

## FRemoteSessionClient::~FRemoteSessionClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 17 · prototype

```
FRemoteSessionClient::~FRemoteSessionClient()
```

[Разбор связанной реализации](symbols-0320.md#sym-319092)

<a id="sym-319107"></a>

## FRemoteSessionClient::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 19 · prototype

```
void FRemoteSessionClient::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319094)

<a id="sym-319108"></a>

## FRemoteSessionClient::IsConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 21 · prototype

```
bool FRemoteSessionClient::IsConnected() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319093)

<a id="sym-319109"></a>

## FRemoteSessionClient::StartConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 25 · prototype

```
void FRemoteSessionClient::StartConnection()
```

[Разбор связанной реализации](symbols-0320.md#sym-319095)

<a id="sym-319110"></a>

## FRemoteSessionClient::CheckConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 26 · prototype

```
void FRemoteSessionClient::CheckConnection()
```

[Разбор связанной реализации](symbols-0320.md#sym-319096)

<a id="sym-319111"></a>

## FRemoteSessionClient::BindEndpoints

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 28 · prototype

```
void FRemoteSessionClient::BindEndpoints(TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

[Разбор связанной реализации](symbols-0320.md#sym-319098)

<a id="sym-319112"></a>

## FRemoteSessionClient::ProcessStateChange

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 29 · prototype

```
bool FRemoteSessionClient::ProcessStateChange(const ConnectionState NewState,const ConnectionState OldState)
```

[Разбор связанной реализации](symbols-0320.md#sym-319099)

<a id="sym-319113"></a>

## FRemoteSessionClient::OnReceiveChannelList

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 31 · prototype

```
void FRemoteSessionClient::OnReceiveChannelList(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319102)

<a id="sym-319114"></a>

## FRemoteSessionClient::RequestChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 33 · prototype

```
void FRemoteSessionClient::RequestChannel(const FRemoteSessionChannelInfo & Info)
```

Реализация для этой записи пока не установлена.

<a id="sym-319115"></a>

## FRemoteSessionClient::OnReceiveHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 35 · prototype

```
void FRemoteSessionClient::OnReceiveHello(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319101)

<a id="sym-319116"></a>

## FRemoteSessionClient::AppendExtraInfoToBackChannelPacket

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionClient.h, строка 36 · prototype

```
void FRemoteSessionClient::AppendExtraInfoToBackChannelPacket(TBackChannelSharedPtr<IBackChannelPacket> Packet)
```

[Разбор связанной реализации](symbols-0320.md#sym-319100)

<a id="sym-319117"></a>

## FRemoteSessionHost::FRemoteSessionHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 44 · function

```
FRemoteSessionHost::FRemoteSessionHost(TArray<FRemoteSessionChannelInfo> InSupportedChannels)
```

AST · строки 44–50

```
45 Инициализирует — : HostTCPPort(0) , IsListenerConnected(false)
48 Записывает в SupportedChannels значение InSupportedChannels
49 Записывает в SavedEditorDragTriggerDistance значение FSlateApplication::Get().GetDragTriggerDistance()
```

<a id="sym-319118"></a>

## FRemoteSessionHost::~FRemoteSessionHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 52 · function

```
FRemoteSessionHost::~FRemoteSessionHost()
```

AST · строки 52–62

```
56 Если (Listener.IsValid())
58   Вызывает Listener->Close()
61 Вызывает CloseConnections()
```

<a id="sym-319119"></a>

## FRemoteSessionHost::CloseConnections

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 64 · function

```
void FRemoteSessionHost::CloseConnections()
```

AST · строки 64–72

```
66 Вызывает FRemoteSessionRole::CloseConnections()
68 Если (FSlateApplication::IsInitialized())
70   Вызывает FSlateApplication::Get().SetDragTriggerDistance(SavedEditorDragTriggerDistance)
```

<a id="sym-319120"></a>

## FRemoteSessionHost::SetScreenSharing

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 74 · function

```
void FRemoteSessionHost::SetScreenSharing(const bool bEnabled)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-319121"></a>

## FRemoteSessionHost::StartListening

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 79 · function

```
bool FRemoteSessionHost::StartListening(const uint16 InPort)
```

AST · строки 79–98

```
81 Если (Listener.IsValid())
83   Возвращает false
86 Если (IBackChannelTransport* Transport = IBackChannelTransport::Get())
88   Записывает в Listener значение Transport->CreateConnection(IBackChannelTransport::TCP)
90   Если (Listener->Listen(InPort) == false)
92     Записывает в Listener значение nullptr
94   Записывает в HostTCPPort значение InPort
97 Возвращает Listener.IsValid()
```

<a id="sym-319122"></a>

## FRemoteSessionHost::ProcessStateChange

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 100 · function

```
bool FRemoteSessionHost::ProcessStateChange(const ConnectionState NewState,const ConnectionState OldState)
```

AST · строки 100–153

```
102 Если (NewState == FRemoteSessionRole::ConnectionState::UnversionedConnection)
104   Вызывает BindEndpoints(OSCConnection)
107   Вызывает SendHello()
109   Вызывает SendLegacyVersionCheck()
111   Вызывает SetPendingState(FRemoteSessionRole::ConnectionState::EstablishingVersion)
113 Иначе
113   Если (NewState == FRemoteSessionRole::ConnectionState::Connected)
115     Вызывает ClearChannels()
117     Записывает в IsListenerConnected значение true
119     Вызывает SendChannelListToConnection()
121     Если (bIsUsingPixelStreaming && !RemotePixelStreamingVersion.IsEmpty())
123       Ветка препроцессора — #if ENABLE_PIXEL_STREAMING_2
124         Если (FModuleManager::Get().IsModuleLoaded("PixelStreaming2"))
126           Вызывает GEngine->Exec(GEngine->GetWorld(), TEXT("PixelStreaming2.WebRTC.DisableReceiveVideo 1"))
127           Вызывает GEngine->Exec(GEngine->GetWorld(), TEXT("PixelStreaming2.DecoupleFrameRate 1"))
128           Вызывает GEngine->Exec(GEngine->GetWorld(), TEXT("PixelStreaming2.WebRTC.MinBitrate 5000000"))
129           Ветка препроцессора — #if WITH_EDITOR
130             Если (FModuleManager::Get().IsModuleLoaded("PixelStreaming2Editor"))
132               Объявляет — bool IsStreaming = false;
133               Вызывает IPixelStreaming2Module::Get().ForEachStreamer([&](TSharedPtr<IPixelStreaming2Streamer> Streamer) { TSharedPtr<IPixelStreaming2VideoProducer> VideoProducer = Streamer->GetVideoProducer().Pin(); if (VideoProducer.IsValid() && (VideoProducer->ToString() == TEXT("the PIE Viewport"))) { if (!Streamer->IsStreaming()) { Streamer->StartStreaming(); } } })
144               Вызывает IPixelStreaming2EditorModule::Get().StartSignalling()
152 Возвращает true
```

<a id="sym-319123"></a>

## FRemoteSessionHost::ProcessStateChange::__anond6c3da5a0102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 133 · function

```
FRemoteSessionHost::ProcessStateChange::__anond6c3da5a0102(TSharedPtr<IPixelStreaming2Streamer> Streamer)
```

Лямбда AST · строки 133–142

```
133 Захват лямбды — [&]
134 Объявляет — TSharedPtr<IPixelStreaming2VideoProducer> VideoProducer = Streamer->GetVideoProducer().Pin();
135 Если (VideoProducer.IsValid() && (VideoProducer->ToString() == TEXT("the PIE Viewport")))
137   Если (!Streamer->IsStreaming())
139     Вызывает Streamer->StartStreaming()
```

<a id="sym-319124"></a>

## FRemoteSessionHost::BindEndpoints

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 156 · function

```
void FRemoteSessionHost::BindEndpoints(TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

AST · строки 156–162

```
158 Вызывает FRemoteSessionRole::BindEndpoints(InConnection)
160 Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionHost::OnReceiveHello);
161 Вызывает RegisterHelloRouteMessageDelegate(Delegate)
```

<a id="sym-319125"></a>

## FRemoteSessionHost::SendChannelListToConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 165 · function

```
void FRemoteSessionHost::SendChannelListToConnection()
```

AST · строки 165–211

```
167 Объявляет — FRemoteSessionModule& RemoteSession = FModuleManager::GetModuleChecked<FRemoteSessionModule>("RemoteSession");
169 Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = OSCConnection->CreatePacket();
171 Если (IsLegacyConnection())
173   Вызывает Packet->SetPath(kLegacyChannelSelectionEndPoint)
175 Иначе
177   Вызывает Packet->SetPath(kChannelListEndPoint)
178   Вызывает Packet->Write(TEXT("ChannelCount"), SupportedChannels.Num())
183 Перебор — for (const FRemoteSessionChannelInfo& Channel : SupportedChannels)
185   Объявляет — ERemoteSessionChannelMode ClientMode = (Channel.Mode == ERemoteSessionChannelMode::Write) ? ERemoteSessionChannelMode::Read : ERemoteSessionChannelMode::Write;
187   Вызывает Packet->Write(TEXT("ChannelName"), Channel.Type)
189   Если (IsLegacyConnection())
192     Объявляет — int32 ClientInt = ClientMode == ERemoteSessionChannelMode::Read ? 0 : 1;
193     Вызывает Packet->Write(TEXT("ChannelMode"), ClientInt)
195   Иначе
198     Вызывает Packet->Write(TEXT("ChannelMode"), ::LexToString(ClientMode))
201   Вызывает UE_LOGF(LogRemoteSession, Log, "Offering channel %ls with mode %d", *Channel.Type, int(ClientMode))
204 Вызывает OSCConnection->SendPacket(Packet)
206 Если (IsLegacyConnection())
208   Вызывает UE_LOGF(LogRemoteSession, Log, "Pre-creating channels for legacy connection")
209   Вызывает CreateChannels(SupportedChannels)
```

<a id="sym-319126"></a>

## FRemoteSessionHost::AppendExtraInfoToBackChannelPacket

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 213 · function

```
void FRemoteSessionHost::AppendExtraInfoToBackChannelPacket(TBackChannelSharedPtr<IBackChannelPacket> Packet)
```

AST · строки 213–252

```
215 Если (Packet->GetPath() == kHelloEndPoint)
217   Ветка препроцессора — #if ENABLE_PIXEL_STREAMING_2
218     Если (FModuleManager::Get().IsModuleLoaded("PixelStreaming2"))
220       Вызывает Packet->Write(TEXT("PSVersion"), TEXT("PS2"))
221       Ветка препроцессора — #if WITH_EDITOR
222         Если (FModuleManager::Get().IsModuleLoaded("PixelStreaming2Editor"))
224           Объявляет — FString ViewerPort = FString::FromInt(IPixelStreaming2EditorModule::Get().GetViewerPort());
225           Если (ViewerPort.IsEmpty() || !ViewerPort.IsNumeric())
227             Записывает в ViewerPort значение TEXT("80")
229           Вызывает Packet->Write(TEXT("PSHostPort"), ViewerPort)
233     Ветка препроцессора — #else //ENABLE_PIXEL_STREAMING_2
234       Если (FModuleManager::Get().IsModuleLoaded("PixelStreaming"))
236         Вызывает Packet->Write(TEXT("PSVersion"), TEXT("PS1"))
237         Ветка препроцессора — #if WITH_EDITOR
238           Если (FModuleManager::Get().IsModuleLoaded("PixelStreamingEditor"))
240             Объявляет — FString ViewerPort;
241             Записывает в ViewerPort значение FString::FromInt(IPixelStreamingEditorModule::Get().GetViewerPort())
242             Если (ViewerPort.IsEmpty() || !ViewerPort.IsNumeric())
244               Записывает в ViewerPort значение TEXT("80")
246             Вызывает Packet->Write(TEXT("PSHostPort"), ViewerPort)
```

<a id="sym-319127"></a>

## FRemoteSessionHost::OnReceiveHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 254 · function

```
void FRemoteSessionHost::OnReceiveHello(IBackChannelPacket & Message)
```

AST · строки 254–272

```
257 Вызывает Message.ResetReading()
259 Объявляет — FString VerString;
260 Вызывает Message.Read(TEXT("Version"), VerString)
262 Вызывает RemotePixelStreamingVersion.Empty()
263 Вызывает Message.Read(TEXT("PSVersion"), RemotePixelStreamingVersion)
264 Если (RemotePixelStreamingVersion.IsEmpty())
266   Записывает в bIsUsingPixelStreaming значение false
268 Иначе
270   Записывает в bIsUsingPixelStreaming значение true
```

<a id="sym-319128"></a>

## FRemoteSessionHost::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 274 · function

```
void FRemoteSessionHost::Tick(float DeltaTime)
```

AST · строки 274–301

```
277 Если (IsConnected() == false)
279   Если (Listener.IsValid() && IsListenerConnected)
281     Вызывает Listener->Close()
282     Записывает в Listener значение nullptr
285     Вызывает StartListening(HostTCPPort)
286     Записывает в IsListenerConnected значение false
289   Если (Listener.IsValid())
291     Вызывает Listener->WaitForConnection(0, [this](TSharedRef<IBackChannelSocketConnection> InConnection) { CloseConnections(); Connection = InConnection; CreateOSCConnection(InConnection); return true; })
300 Вызывает FRemoteSessionRole::Tick(DeltaTime)
```

<a id="sym-319129"></a>

## FRemoteSessionHost::Tick::__anond6c3da5a0202

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.cpp, строка 291 · function

```
FRemoteSessionHost::Tick::__anond6c3da5a0202(TSharedRef<IBackChannelSocketConnection> InConnection)
```

Лямбда AST · строки 291–296

```
291 Захват лямбды — [this]
292 Вызывает CloseConnections()
293 Записывает в Connection значение InConnection
294 Вызывает CreateOSCConnection(InConnection)
295 Возвращает true
```

<a id="sym-319130"></a>

## FRemoteSessionHost::FRemoteSessionHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 20 · prototype

```
FRemoteSessionHost::FRemoteSessionHost(TArray<FRemoteSessionChannelInfo> SupportedChannels)
```

[Разбор связанной реализации](symbols-0320.md#sym-319117)

<a id="sym-319131"></a>

## FRemoteSessionHost::~FRemoteSessionHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 21 · prototype

```
FRemoteSessionHost::~FRemoteSessionHost()
```

[Разбор связанной реализации](symbols-0320.md#sym-319118)

<a id="sym-319132"></a>

## FRemoteSessionHost::StartListening

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 23 · prototype

```
bool FRemoteSessionHost::StartListening(const uint16 Port)
```

[Разбор связанной реализации](symbols-0320.md#sym-319121)

<a id="sym-319133"></a>

## FRemoteSessionHost::SetScreenSharing

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 25 · prototype

```
void FRemoteSessionHost::SetScreenSharing(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0320.md#sym-319120)

<a id="sym-319134"></a>

## FRemoteSessionHost::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 27 · prototype

```
void FRemoteSessionHost::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319128)

<a id="sym-319135"></a>

## FRemoteSessionHost::CloseConnections

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 32 · prototype

```
void FRemoteSessionHost::CloseConnections()
```

[Разбор связанной реализации](symbols-0320.md#sym-319119)

Комментарий исходника

```
Closes all connections. Called by public Close() function which first send a graceful goodbye
```

<a id="sym-319136"></a>

## FRemoteSessionHost::ProcessStateChange

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 34 · prototype

```
bool FRemoteSessionHost::ProcessStateChange(const ConnectionState NewState,const ConnectionState OldState)
```

[Разбор связанной реализации](symbols-0320.md#sym-319122)

<a id="sym-319137"></a>

## FRemoteSessionHost::BindEndpoints

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 36 · prototype

```
void FRemoteSessionHost::BindEndpoints(TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

[Разбор связанной реализации](symbols-0320.md#sym-319124)

<a id="sym-319138"></a>

## FRemoteSessionHost::SendChannelListToConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 38 · prototype

```
void FRemoteSessionHost::SendChannelListToConnection()
```

[Разбор связанной реализации](symbols-0320.md#sym-319125)

<a id="sym-319139"></a>

## FRemoteSessionHost::ProcessIncomingConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 40 · prototype

```
bool FRemoteSessionHost::ProcessIncomingConnection(TSharedRef<IBackChannelSocketConnection> NewConnection)
```

Реализация для этой записи пока не установлена.

<a id="sym-319140"></a>

## FRemoteSessionHost::OnReceiveHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 42 · prototype

```
void FRemoteSessionHost::OnReceiveHello(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319127)

<a id="sym-319141"></a>

## FRemoteSessionHost::AppendExtraInfoToBackChannelPacket

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionHost.h, строка 43 · prototype

```
void FRemoteSessionHost::AppendExtraInfoToBackChannelPacket(TBackChannelSharedPtr<IBackChannelPacket> Packet)
```

[Разбор связанной реализации](symbols-0320.md#sym-319126)

<a id="sym-319142"></a>

## IRemoteSessionModule::GetLocalVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 36 · function

```
FString IRemoteSessionModule::GetLocalVersion()
```

AST · строки 36–39

```
38 Возвращает REMOTE_SESSION_VERSION_STRING
```

<a id="sym-319143"></a>

## IRemoteSessionModule::GetLastSupportedVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 41 · function

```
FString IRemoteSessionModule::GetLastSupportedVersion()
```

AST · строки 41–44

```
43 Возвращает REMOTE_SESSION_LEGACY_VERSION_STRING
```

<a id="sym-319144"></a>

## IRemoteSessionModule::SetClientBuildInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 52 · function

```
void IRemoteSessionModule::SetClientBuildInfo(const FString & BuildInfo)
```

Выполняет присваивание UE::RemoteSession::Private::GClientBuildInfo из BuildInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в UE::RemoteSession::Private::GClientBuildInfo значение BuildInfo
```

<a id="sym-319145"></a>

## IRemoteSessionModule::GetClientBuildInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 57 · function

```
FString IRemoteSessionModule::GetClientBuildInfo()
```

AST · строки 57–60

```
59 Возвращает UE::RemoteSession::Private::GClientBuildInfo
```

<a id="sym-319146"></a>

## IRemoteSessionModule::SetAnalyticsProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 62 · function

```
void IRemoteSessionModule::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> Provider)
```

AST · строки 62–65

```
64 Записывает в UE::RemoteSession::Private::GAnalyticsProvider значение MoveTemp(Provider)
```

<a id="sym-319147"></a>

## FRemoteSessionModule::SetAutoStartWithPIE

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 67 · function

```
void FRemoteSessionModule::SetAutoStartWithPIE(bool bEnable)
```

Выполняет присваивание bAutoHostWithPIE из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bAutoHostWithPIE значение bEnable
```

<a id="sym-319148"></a>

## FRemoteSessionModule::StartupModule

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 72 · function

```
void FRemoteSessionModule::StartupModule()
```

AST · строки 72–86

```
74 Если (PLATFORM_DESKTOP && IsRunningDedicatedServer() == false && IsRunningCommandlet() == false)
78   Ветка препроцессора — #if WITH_EDITOR
79     Записывает в PostPieDelegate значение FEditorDelegates::PostPIEStarted.AddRaw(this, &FRemoteSessionModule::OnPIEStarted)
80     Записывает в EndPieDelegate значение FEditorDelegates::EndPIE.AddRaw(this, &FRemoteSessionModule::OnPIEEnded)
82   Записывает в GameStartDelegate значение FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FRemoteSessionModule::OnPostInit)
83   Записывает в GameStartDelegate значение FCoreDelegates::OnEnginePreExit.AddRaw(this, &FRemoteSessionModule::OnPreExit)
```

<a id="sym-319149"></a>

## FRemoteSessionModule::ShutdownModule

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 88 · function

```
void FRemoteSessionModule::ShutdownModule()
```

AST · строки 88–116

```
92 Ветка препроцессора — #if WITH_EDITOR
93   Если (PostPieDelegate.IsValid())
95     Вызывает FEditorDelegates::PostPIEStarted.Remove(PostPieDelegate)
98   Если (EndPieDelegate.IsValid())
100     Вызывает FEditorDelegates::EndPIE.Remove(EndPieDelegate)
104   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
106   Если (SettingsModule != nullptr)
108     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "RemoteSession")
112 Если (GameStartDelegate.IsValid())
114   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(GameStartDelegate)
```

<a id="sym-319150"></a>

## FRemoteSessionModule::OnPostInit

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 118 · function

```
void FRemoteSessionModule::OnPostInit()
```

AST · строки 118–151

```
120 Ветка препроцессора — #if WITH_EDITOR
122   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
124   Если (SettingsModule != nullptr)
126     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "RemoteSession", LOCTEXT("RemoteSessionSettingsName", "Remote Session"), LOCTEXT("RemoteSessionSettingsDescription", "Configure the Remote Session plugin."), GetMutableDefault<URemoteSessionSettings>() );
132     Если (SettingsSection.IsValid())
134       Вызывает SettingsSection->OnModified().BindRaw(this, &FRemoteSessionModule::HandleSettingsSaved)
140 Вызывает HandleSettingsSaved()
142 Объявляет — bool IsHostGame = PLATFORM_DESKTOP && GIsEditor == false && IsRunningDedicatedServer() == false && IsRunningCommandlet() == false;
147 Если (IsHostGame && bAutoHostWithGame)
149   Вызывает InitHost()
```

<a id="sym-319151"></a>

## FRemoteSessionModule::OnPreExit

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 154 · function

```
void FRemoteSessionModule::OnPreExit()
```

AST · строки 154–165

```
156 Если (IsHostConnected())
158   Вызывает StopHost(TEXT("Host Exited"))
161 Если (Client.IsValid())
163   Вызывает StopClient(Client, TEXT("Client Exited"))
```

<a id="sym-319152"></a>

## FRemoteSessionModule::HandleSettingsSaved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 168 · function

```
bool FRemoteSessionModule::HandleSettingsSaved()
```

AST · строки 168–203

```
170 Объявляет — URemoteSessionSettings* Settings = URemoteSessionSettings::StaticClass()->GetDefaultObject<URemoteSessionSettings>();
172 Записывает в bAutoHostWithPIE значение Settings->bAutoHostWithPIE
173 Записывает в bAutoHostWithGame значение Settings->bAutoHostWithPIE
174 Записывает в DefaultPort значение Settings->HostPort
177 Вызывает FParse::Value(FCommandLine::Get(), TEXT("remote.port="), DefaultPort)
179 Объявляет — TArray<FRemoteSessionChannelInfo> KnownChannels = FRemoteSessionChannelRegistry::Get().GetRegisteredFactories();
182 Перебор — for (const auto& Channel : Settings->AllowedChannels)
184   Если (KnownChannels.ContainsByPredicate([Channel](const FRemoteSessionChannelInfo& Info) { return Info.Type == Channel; }))
188     Вызывает UE_LOGF(LogRemoteSession, Error, "Channel %ls in the ini file allow list is not a recognized channel.", *Channel)
192 Перебор — for (const auto& Channel : Settings->DeniedChannels)
194   Если (KnownChannels.ContainsByPredicate([Channel](const FRemoteSessionChannelInfo& Info) { return Info.Type == Channel; }))
198     Вызывает UE_LOGF(LogRemoteSession, Error, "Channel %ls in the ini file deny list is not a recognized channel.", *Channel)
202 Возвращает true
```

<a id="sym-319153"></a>

## FRemoteSessionModule::HandleSettingsSaved::__anonb11720a20102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 184 · function

```
FRemoteSessionModule::HandleSettingsSaved::__anonb11720a20102(const FRemoteSessionChannelInfo& Info)
```

Лямбда AST · строки 184–186

```
184 Захват лямбды — [Channel]
185 Возвращает Info.Type == Channel
```

<a id="sym-319154"></a>

## FRemoteSessionModule::HandleSettingsSaved::__anonb11720a20202

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 194 · function

```
FRemoteSessionModule::HandleSettingsSaved::__anonb11720a20202(const FRemoteSessionChannelInfo& Info)
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — [Channel]
195 Возвращает Info.Type == Channel
```

<a id="sym-319155"></a>

## FRemoteSessionModule::AddChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 206 · function

```
void FRemoteSessionModule::AddChannelFactory(const FStringView InChannelName,ERemoteSessionChannelMode InHostMode,TWeakPtr<IRemoteSessionChannelFactoryWorker> Worker)
```

AST · строки 206–209

```
208 Вызывает FRemoteSessionChannelRegistry::Get().RegisterChannelFactory(*FString::ConstructFromPtrSize(InChannelName.GetData(), InChannelName.Len()), InHostMode, Worker)
```

<a id="sym-319156"></a>

## FRemoteSessionModule::RemoveChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 211 · function

```
void FRemoteSessionModule::RemoveChannelFactory(TWeakPtr<IRemoteSessionChannelFactoryWorker> Worker)
```

AST · строки 211–214

```
213 Вызывает FRemoteSessionChannelRegistry::Get().RemoveChannelFactory(Worker)
```

<a id="sym-319157"></a>

## FRemoteSessionModule::OnPIEStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 217 · function

```
void FRemoteSessionModule::OnPIEStarted(bool bSimulating)
```

AST · строки 217–223

```
219 Если (bAutoHostWithPIE)
221   Вызывает InitHost()
```

<a id="sym-319158"></a>

## FRemoteSessionModule::OnPIEEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 225 · function

```
void FRemoteSessionModule::OnPIEEnded(bool bSimulating)
```

AST · строки 225–229

```
228 Вызывает StopHost(TEXT("PIE Ended"))
```

<a id="sym-319159"></a>

## FRemoteSessionModule::CreateClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 231 · function

```
TSharedPtr<IRemoteSessionRole> FRemoteSessionModule::CreateClient(const TCHAR * RemoteAddress)
```

AST · строки 231–240

```
234 Если (Client.IsValid())
236   Вызывает StopClient(Client, TEXT("New Client"))
238 Записывает в Client значение MakeShareable(new FRemoteSessionClient(RemoteAddress))
239 Возвращает Client
```

<a id="sym-319160"></a>

## FRemoteSessionModule::StopClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 242 · function

```
void FRemoteSessionModule::StopClient(TSharedPtr<IRemoteSessionRole> InClient,const FString & InReason)
```

AST · строки 242–254

```
244 Если (InClient.IsValid())
246   Объявляет — TSharedPtr<FRemoteSessionClient> CastClient = StaticCastSharedPtr<FRemoteSessionClient>(InClient);
247   Вызывает CastClient->Close(InReason)
249   Если (CastClient == Client)
251     Записывает в Client значение nullptr
```

<a id="sym-319161"></a>

## FRemoteSessionModule::InitHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 256 · function

```
void FRemoteSessionModule::InitHost(const int16 Port)
```

AST · строки 256–319

```
258 Если (Host.IsValid())
265   Объявляет — const FString PreservedEventName = HostAnalyticsEventName;
266   Объявляет — const EAnalyticsRecordEventMode PreservedEventMode = HostAnalyticsEventMode;
267   Вызывает StopHost(TEXT("InitHost replacing existing host"))
268   Записывает в HostAnalyticsEventName значение PreservedEventName
269   Записывает в HostAnalyticsEventMode значение PreservedEventMode
272 Объявляет — TArray<FRemoteSessionChannelInfo> SupportedChannels;
274 Объявляет — const URemoteSessionSettings* Settings = URemoteSessionSettings::StaticClass()->GetDefaultObject<URemoteSessionSettings>();
276 Записывает в SupportedChannels значение FRemoteSessionChannelRegistry::Get().GetRegisteredFactories()
278 Если (Settings->AllowedChannels.Num())
281   Записывает в SupportedChannels значение SupportedChannels.FilterByPredicate([Settings](const FRemoteSessionChannelInfo& Info) { return Settings->AllowedChannels.Contains(Info.Type); })
287 Если (Settings->DeniedChannels.Num())
290   Записывает в SupportedChannels значение SupportedChannels.FilterByPredicate([Settings](const FRemoteSessionChannelInfo& Info) { return Settings->DeniedChannels.Contains(Info.Type) == false; })
295 Объявляет — int16 SelectedPort = Port ? Port : (int16)DefaultPort;
296 Если (TSharedPtr<FRemoteSessionHost> NewHost = CreateHostInternal(MoveTemp(SupportedChannels), SelectedPort))
298   Записывает в Host значение NewHost
299   Записывает в ConnectionChangeDelegateHandle значение Host->RegisterConnectionChangeDelegate( FOnRemoteSessionConnectionChange::FDelegate::CreateRaw(this, &FRemoteSessionModule::OnHostConnectionChanged))
301   Вызывает UE_LOGF(LogRemoteSession, Log, "Started listening on port %d", SelectedPort)
303   Ветка препроцессора — #if WITH_NETWORK_SERVICE_DISCOVERY
305     Если (INetworkServiceDiscoveryModule* Discovery = FModuleManager::GetModulePtr<INetworkServiceDiscoveryModule>("NetworkServiceDiscovery"))
307       Объявляет — TMap<FString, FString> TxtRecord;
308       Вызывает TxtRecord.Add(TEXT("version"), IRemoteSessionModule::GetLocalVersion())
309       Вызывает TxtRecord.Add(TEXT("project"), FApp::GetProjectName())
310       Объявляет — FString ServiceName = FString::Printf(TEXT("%s on %s"), FApp::GetProjectName(), FPlatformProcess::ComputerName());
311       Вызывает Discovery->RegisterService(ServiceName, TEXT("_unrealremote._tcp."), SelectedPort, TxtRecord)
315 Иначе
317   Вызывает UE_LOGF(LogRemoteSession, Error, "Failed to start host listening on port %d", SelectedPort)
```

<a id="sym-319162"></a>

## FRemoteSessionModule::InitHost::__anonb11720a20302

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 281 · function

```
FRemoteSessionModule::InitHost::__anonb11720a20302(const FRemoteSessionChannelInfo& Info)
```

Лямбда AST · строки 281–283

```
281 Захват лямбды — [Settings]
282 Возвращает Settings->AllowedChannels.Contains(Info.Type)
```

<a id="sym-319163"></a>

## FRemoteSessionModule::InitHost::__anonb11720a20402

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 290 · function

```
FRemoteSessionModule::InitHost::__anonb11720a20402(const FRemoteSessionChannelInfo& Info)
```

Лямбда AST · строки 290–292

```
290 Захват лямбды — [Settings]
291 Возвращает Settings->DeniedChannels.Contains(Info.Type) == false
```

<a id="sym-319164"></a>

## FRemoteSessionModule::StopHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 321 · function

```
void FRemoteSessionModule::StopHost(const FString & InReason)
```

AST · строки 321–345

```
323 Ветка препроцессора — #if WITH_NETWORK_SERVICE_DISCOVERY
325   Если (INetworkServiceDiscoveryModule* Discovery = FModuleManager::GetModulePtr<INetworkServiceDiscoveryModule>("NetworkServiceDiscovery"))
327     Объявляет — FString ServiceName = FString::Printf(TEXT("%s on %s"), FApp::GetProjectName(), FPlatformProcess::ComputerName());
328     Вызывает Discovery->UnregisterService(ServiceName)
332 Если (Host.IsValid())
334   Вызывает Host->RemoveAllDelegates(this)
336 Вызывает ConnectionChangeDelegateHandle.Reset()
337 Записывает в HostAnalyticsEventName значение DefaultHostAnalyticsEventName
338 Записывает в HostAnalyticsEventMode значение DefaultHostAnalyticsEventMode
340 Если (IsHostConnected())
342   Вызывает Host->Close(InReason)
344 Записывает в Host значение nullptr
```

<a id="sym-319165"></a>

## FRemoteSessionModule::OnHostConnectionChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 347 · function

```
void FRemoteSessionModule::OnHostConnectionChanged(IRemoteSessionRole * Role,ERemoteSessionConnectionChange Change)
```

AST · строки 347–375

```
349 Если (Change != ERemoteSessionConnectionChange::Connected || Role == nullptr)
351   Завершает вызов без значения
354 Объявляет — IAnalyticsProviderET* Provider = UE::RemoteSession::Private::GAnalyticsProvider.Get();
355 Если (Provider == nullptr && FEngineAnalytics::IsAvailable())
357   Записывает в Provider значение &FEngineAnalytics::GetProvider()
359 Если (Provider == nullptr)
361   Завершает вызов без значения
364 Объявляет — TArray<FAnalyticsEventAttribute> Attrs;
365 Объявляет — auto OrNone = [](const FString& Value) { return Value.IsEmpty() ? FString(TEXT("none")) : Value; };
367 Вызывает Attrs.Emplace(TEXT("Role"), TEXT("Host"))
368 Вызывает Attrs.Emplace(TEXT("LocalVersion"), IRemoteSessionModule::GetLocalVersion())
369 Вызывает Attrs.Emplace(TEXT("RemoteVersion"), OrNone(Role->GetRemoteVersion()))
370 Вызывает Attrs.Emplace(TEXT("UsingPixelStreaming"), Role->IsUsingPixelStreaming())
371 Вызывает Attrs.Emplace(TEXT("RemotePixelStreamingVersion"), OrNone(Role->GetRemotePixelStreamingVersion()))
372 Вызывает Attrs.Emplace(TEXT("RemoteBuildInfo"), OrNone(Role->GetRemoteBuildInfo()))
374 Вызывает Provider->RecordEvent(FString(HostAnalyticsEventName), Attrs, HostAnalyticsEventMode)
```

<a id="sym-319166"></a>

## FRemoteSessionModule::OnHostConnectionChanged::__anonb11720a20502

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 365 · function

```
FRemoteSessionModule::OnHostConnectionChanged::__anonb11720a20502(const FString& Value)
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — []
365 Возвращает Value.IsEmpty() ? FString(TEXT("none")) : Value
```

<a id="sym-319167"></a>

## FRemoteSessionModule::IsHostConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 377 · function

```
bool FRemoteSessionModule::IsHostConnected() const
```

AST · строки 377–380

```
379 Возвращает Host.IsValid() && Host->IsConnected()
```

<a id="sym-319168"></a>

## FRemoteSessionModule::GetHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 382 · function

```
TSharedPtr<IRemoteSessionRole> FRemoteSessionModule::GetHost() const
```

AST · строки 382–385

```
384 Возвращает Host
```

<a id="sym-319169"></a>

## FRemoteSessionModule::CreateHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 387 · function

```
TSharedPtr<IRemoteSessionUnmanagedRole> FRemoteSessionModule::CreateHost(TArray<FRemoteSessionChannelInfo> SupportedChannels,int32 Port) const
```

AST · строки 387–390

```
389 Возвращает CreateHostInternal(MoveTemp(SupportedChannels), Port)
```

<a id="sym-319170"></a>

## FRemoteSessionModule::CreateHostInternal

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 392 · function

```
TSharedPtr<FRemoteSessionHost> FRemoteSessionModule::CreateHostInternal(TArray<FRemoteSessionChannelInfo> SupportedChannels,int32 Port) const
```

AST · строки 392–409

```
394 Ветка препроцессора — #if UE_BUILD_SHIPPING
395   Объявляет — const URemoteSessionSettings* Settings = URemoteSessionSettings::StaticClass()->GetDefaultObject<URemoteSessionSettings>();
396   Если (Settings->bAllowInShipping == false)
398     Вызывает UE_LOGF(LogRemoteSession, Log, "RemoteSession is disabled. Shipping=1")
399     Возвращает TSharedPtr<FRemoteSessionHost>()
403 Объявляет — TSharedPtr<FRemoteSessionHost> NewHost = MakeShared<FRemoteSessionHost>(MoveTemp(SupportedChannels));
404 Если (NewHost->StartListening(Port))
406   Возвращает NewHost
408 Возвращает TSharedPtr<FRemoteSessionHost>()
```

<a id="sym-319171"></a>

## FRemoteSessionModule::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 411 · function

```
void FRemoteSessionModule::Tick(float DeltaTime)
```

AST · строки 411–422

```
413 Если (Client.IsValid())
415   Вызывает Client->Tick(DeltaTime)
418 Если (Host.IsValid())
420   Вызывает Host->Tick(DeltaTime)
```

<a id="sym-319172"></a>

## __anonb11720a20602

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 431 · function

```
__anonb11720a20602()
```

Лямбда AST · строки 431–436

```
430 Захват лямбды — []
432 Если (FRemoteSessionModule* Viewer = FModuleManager::LoadModulePtr<FRemoteSessionModule>("RemoteSession"))
434   Вызывает Viewer->InitHost()
```

<a id="sym-319173"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 424 · prototype

```
IMPLEMENT_MODULE(FRemoteSessionModule,RemoteSession)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-319174"></a>

## __anonb11720a20702

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 444 · function

```
__anonb11720a20702()
```

Лямбда AST · строки 444–450

```
443 Захват лямбды — []
445 Если (FRemoteSessionModule* Viewer = FModuleManager::LoadModulePtr<FRemoteSessionModule>("RemoteSession"))
448   Вызывает Viewer->StopHost(TEXT("Console Disconnect"))
```

<a id="sym-319175"></a>

## __anonb11720a20802

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.cpp, строка 458 · function

```
__anonb11720a20802()
```

Лямбда AST · строки 458–463

```
457 Захват лямбды — []
459 Если (FRemoteSessionModule* Viewer = FModuleManager::LoadModulePtr<FRemoteSessionModule>("RemoteSession"))
461   Вызывает Viewer->SetAutoStartWithPIE(true)
```

<a id="sym-319176"></a>

## FRemoteSessionModule::StartupModule

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 47 · prototype

```
void FRemoteSessionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0320.md#sym-319148)

Комментарий исходника

```
~ Begin IRemoteSessionModule interface
```

<a id="sym-319177"></a>

## FRemoteSessionModule::ShutdownModule

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 48 · prototype

```
void FRemoteSessionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0320.md#sym-319149)

<a id="sym-319178"></a>

## FRemoteSessionModule::AddChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 50 · prototype

```
void FRemoteSessionModule::AddChannelFactory(const FStringView InChannelName,ERemoteSessionChannelMode InHostMode,TWeakPtr<IRemoteSessionChannelFactoryWorker> Worker)
```

[Разбор связанной реализации](symbols-0320.md#sym-319155)

<a id="sym-319179"></a>

## FRemoteSessionModule::RemoveChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 51 · prototype

```
void FRemoteSessionModule::RemoveChannelFactory(TWeakPtr<IRemoteSessionChannelFactoryWorker> Worker)
```

[Разбор связанной реализации](symbols-0320.md#sym-319156)

<a id="sym-319180"></a>

## FRemoteSessionModule::CreateClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 53 · prototype

```
TSharedPtr<IRemoteSessionRole> FRemoteSessionModule::CreateClient(const TCHAR * RemoteAddress)
```

[Разбор связанной реализации](symbols-0320.md#sym-319159)

<a id="sym-319181"></a>

## FRemoteSessionModule::StopClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 54 · prototype

```
void FRemoteSessionModule::StopClient(TSharedPtr<IRemoteSessionRole> InClient,const FString & InReason)
```

[Разбор связанной реализации](symbols-0320.md#sym-319160)

<a id="sym-319182"></a>

## FRemoteSessionModule::InitHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 56 · prototype

```
void FRemoteSessionModule::InitHost(const int16 Port=0)
```

[Разбор связанной реализации](symbols-0320.md#sym-319161)

<a id="sym-319183"></a>

## FRemoteSessionModule::IsHostRunning

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 57 · function

```
bool FRemoteSessionModule::IsHostRunning() const
```

Возвращает результат Host.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Host.IsValid()
```

<a id="sym-319184"></a>

## FRemoteSessionModule::IsHostConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 58 · prototype

```
bool FRemoteSessionModule::IsHostConnected() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319167)

<a id="sym-319185"></a>

## FRemoteSessionModule::StopHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 59 · prototype

```
void FRemoteSessionModule::StopHost(const FString & InReason)
```

[Разбор связанной реализации](symbols-0320.md#sym-319164)

<a id="sym-319186"></a>

## FRemoteSessionModule::GetHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 60 · prototype

```
TSharedPtr<IRemoteSessionRole> FRemoteSessionModule::GetHost() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319168)

<a id="sym-319187"></a>

## FRemoteSessionModule::CreateHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 61 · prototype

```
TSharedPtr<IRemoteSessionUnmanagedRole> FRemoteSessionModule::CreateHost(TArray<FRemoteSessionChannelInfo> SupportedChannels,int32 Port) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319169)

<a id="sym-319188"></a>

## FRemoteSessionModule::SetHostAnalyticsEventName

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 62 · function

```
void FRemoteSessionModule::SetHostAnalyticsEventName(const FString & EventName)
```

Выполняет присваивание HostAnalyticsEventName из EventName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в HostAnalyticsEventName значение EventName
```

<a id="sym-319189"></a>

## FRemoteSessionModule::SetHostAnalyticsEventMode

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 63 · function

```
void FRemoteSessionModule::SetHostAnalyticsEventMode(EAnalyticsRecordEventMode Mode)
```

Выполняет присваивание HostAnalyticsEventMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в HostAnalyticsEventMode значение Mode
```

<a id="sym-319190"></a>

## FRemoteSessionModule::GetStatId

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 67 · function

```
TStatId FRemoteSessionModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRemoteSession, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRemoteSession, STATGROUP_Tickables)
```

<a id="sym-319191"></a>

## FRemoteSessionModule::IsTickable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 68 · function

```
bool FRemoteSessionModule::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-319192"></a>

## FRemoteSessionModule::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 69 · prototype

```
void FRemoteSessionModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319171)

<a id="sym-319193"></a>

## FRemoteSessionModule::SetAutoStartWithPIE

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 72 · prototype

```
void FRemoteSessionModule::SetAutoStartWithPIE(bool bEnable)
```

[Разбор связанной реализации](symbols-0320.md#sym-319147)

<a id="sym-319194"></a>

## FRemoteSessionModule::OnPostInit

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 75 · prototype

```
void FRemoteSessionModule::OnPostInit()
```

[Разбор связанной реализации](symbols-0320.md#sym-319150)

<a id="sym-319195"></a>

## FRemoteSessionModule::OnPreExit

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 76 · prototype

```
void FRemoteSessionModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0320.md#sym-319151)

<a id="sym-319196"></a>

## FRemoteSessionModule::HandleSettingsSaved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 77 · prototype

```
bool FRemoteSessionModule::HandleSettingsSaved()
```

[Разбор связанной реализации](symbols-0320.md#sym-319152)

<a id="sym-319197"></a>

## FRemoteSessionModule::CreateHostInternal

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 79 · prototype

```
TSharedPtr<FRemoteSessionHost> FRemoteSessionModule::CreateHostInternal(TArray<FRemoteSessionChannelInfo> SupportedChannels,int32 Port) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319170)

<a id="sym-319198"></a>

## FRemoteSessionModule::OnPIEStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 81 · prototype

```
void FRemoteSessionModule::OnPIEStarted(bool bSimulating)
```

[Разбор связанной реализации](symbols-0320.md#sym-319157)

<a id="sym-319199"></a>

## FRemoteSessionModule::OnPIEEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 82 · prototype

```
void FRemoteSessionModule::OnPIEEnded(bool bSimulating)
```

[Разбор связанной реализации](symbols-0320.md#sym-319158)

<a id="sym-319200"></a>

## FRemoteSessionModule::OnHostConnectionChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionModule.h, строка 84 · prototype

```
void FRemoteSessionModule::OnHostConnectionChanged(IRemoteSessionRole * Role,ERemoteSessionConnectionChange Change)
```

[Разбор связанной реализации](symbols-0320.md#sym-319165)

<a id="sym-319201"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteSession)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-319202"></a>

## LexToString

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 17 · function

```
const TCHAR * LexToString(ERemoteSessionChannelMode InMode)
```

AST · строки 17–31

```
19 Выбор ветви — switch (InMode)
21   Ветка ERemoteSessionChannelMode::Unknown
22     Возвращает TEXT("Unknown")
23   Ветка ERemoteSessionChannelMode::Read
24     Возвращает TEXT("Read")
25   Ветка ERemoteSessionChannelMode::Write
26     Возвращает TEXT("Write")
27   Ветка default
28     Вызывает check(false)
29     Возвращает TEXT("Unknown")
```

<a id="sym-319203"></a>

## LexFromString

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 33 · function

```
void LexFromString(ERemoteSessionChannelMode & Value,const TCHAR * String)
```

AST · строки 33–45

```
35 Записывает в Value значение ERemoteSessionChannelMode::Unknown
37 Цикл — for (int i = 0; i < (int)ERemoteSessionChannelMode::MaxValue; ++i)
39   Если (FCString::Stricmp(LexToString((ERemoteSessionChannelMode)i), String) == 0)
41     Записывает в Value значение (ERemoteSessionChannelMode)i
42     Завершает вызов без значения
```

<a id="sym-319204"></a>

## __anonfff29f2e0111::WriteNamedPair

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 53 · function

```
void __anonfff29f2e0111::WriteNamedPair(IBackChannelPacket & Packet,const TCHAR * Key,const FString & Value)
```

AST · строки 53–57

```
55 Вызывает Packet.Write(TEXT("Key"), FString(Key))
56 Вызывает Packet.Write(TEXT("Value"), Value)
```

<a id="sym-319205"></a>

## __anonfff29f2e0111::ReadNamedPairs

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 59 · function

```
TMap<FString,FString> __anonfff29f2e0111::ReadNamedPairs(IBackChannelPacket & Message)
```

AST · строки 59–85

```
61 Объявляет — TMap<FString, FString> Result;
62 Вызывает Message.ResetReading()
67 Объявляет — FBackChannelOSCMessage& OSCMessage = static_cast<FBackChannelOSCMessage&>(Message);
68 Объявляет — const int32 NumPairs = OSCMessage.GetArgumentCount() / 2;
70 Цикл — for (int32 i = 0; i < NumPairs; ++i)
72   Объявляет — FString Key;
73   Если (Message.Read(TEXT("Key"), Key) != 0)
75     Выходит из ближайшего цикла или switch — break;
77   Объявляет — FString Value;
78   Если (Message.Read(TEXT("Value"), Value) != 0)
80     Выходит из ближайшего цикла или switch — break;
82   Вызывает Result.Add(MoveTemp(Key), MoveTemp(Value))
84 Возвращает Result
```

<a id="sym-319206"></a>

## FRemoteSessionRole::FRemoteSessionRole

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 94 · function

```
FRemoteSessionRole::FRemoteSessionRole()
```

AST · строки 94–99

```
95 Инициализирует — :bIsUsingPixelStreaming(false)
97 Вызывает ExternalHelloRouteDelegateHandles.Empty()
```

<a id="sym-319207"></a>

## FRemoteSessionRole::~FRemoteSessionRole

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 101 · function

```
FRemoteSessionRole::~FRemoteSessionRole()
```

AST · строки 101–105

```
103 Вызывает RemoveRouteDelegates()
104 Вызывает CloseConnections()
```

<a id="sym-319208"></a>

## FRemoteSessionRole::CloseConnections

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 107 · function

```
void FRemoteSessionRole::CloseConnections()
```

AST · строки 107–124

```
111 Вызывает ConnectionChangeDelegate.Broadcast(this, ERemoteSessionConnectionChange::Disconnected)
113 Записывает в OSCConnection значение nullptr
114 Записывает в Connection значение nullptr
115 Вызывает ClearChannels()
116 Записывает в CurrentState значение ConnectionState::Disconnected
117 Записывает в PendingState значение ConnectionState::Unknown
118 Записывает в RemoteVersion значение TEXT("")
119 Вызывает RemoteBuildInfo.Reset()
120 Записывает в LastPingTime значение 0
121 Записывает в SecondsForPeerResponse значение 0
122 Записывает в LastReponseTime значение 0
123 Вызывает FBackChannelOSCMessage::SetLegacyMode(false)
```

<a id="sym-319209"></a>

## FRemoteSessionRole::Close

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 126 · function

```
void FRemoteSessionRole::Close(const FString & Message)
```

AST · строки 126–137

```
128 Объявляет — FScopeLock Tmp(&CriticalSectionForMainThread);
129 Записывает в ErrorMessage значение Message
131 Если (OSCConnection && OSCConnection->IsConnected())
133   Вызывает SendGoodbye(Message)
136 Вызывает CloseConnections()
```

<a id="sym-319210"></a>

## FRemoteSessionRole::CloseWithError

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 139 · function

```
void FRemoteSessionRole::CloseWithError(const FString & Message)
```

Передаёт управление Close с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Close(Message)
```

<a id="sym-319211"></a>

## FRemoteSessionRole::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 144 · function

```
void FRemoteSessionRole::Tick(float DeltaTime)
```

AST · строки 144–235

```
146 Объявляет — const URemoteSessionSettings* ConnectionSettings = GetDefault<URemoteSessionSettings>();
148 Объявляет — const float kTimeout = FPlatformMisc::IsDebuggerPresent() ? ConnectionSettings->ConnectionTimeoutWhenDebugging : ConnectionSettings->ConnectionTimeout;
149 Объявляет — const float kPingTime = ConnectionSettings->PingTime;
151 Если (PendingState != ConnectionState::Unknown)
153   Вызывает UE_LOGF(LogRemoteSession, Log, "Processing change from %ls to %ls", LexToString(CurrentState), LexToString(PendingState))
155   Объявляет — ConnectionState OldState = CurrentState;
156   Записывает в CurrentState значение PendingState
157   Записывает в PendingState значение ConnectionState::Unknown
158   Если (ProcessStateChange(CurrentState, OldState))
160     Вызывает UE_LOGF(LogRemoteSession, Log, "Changed state to %ls", LexToString(CurrentState))
162     Если (CurrentState == ConnectionState::Connected)
164       Вызывает UE_LOGF(LogRemoteSession, Log, "Starting OSC receive thread for future messages")
165       Вызывает OSCConnection->StartReceiveThread()
166       Вызывает ConnectionChangeDelegate.Broadcast(this, ERemoteSessionConnectionChange::Connected)
169   Иначе
171     Вызывает CloseWithError(TEXT("State change failed! Closing connection"))
175 Объявляет — bool DidHaveConnection = OSCConnection.IsValid() && !OSCConnection->IsConnected();
177 Объявляет — bool HaveLowLevelConnection = OSCConnection.IsValid() && OSCConnection->IsConnected();
179 Если (HaveLowLevelConnection)
181   Если (GetCurrentState() == ConnectionState::Disconnected)
183     Вызывает SetPendingState(ConnectionState::UnversionedConnection)
185   Иначе
187     Если (OSCConnection->IsThreaded() == false)
189       Вызывает OSCConnection->ReceiveAndDispatchMessages()
192     Если (GetCurrentState() == ConnectionState::Connected)
194       Перебор — for (auto& Channel : Channels)
196         Вызывает Channel->Tick(DeltaTime)
202   Объявляет — IBackChannelSocketConnection::FConnectionStats Stats = Connection->GetConnectionStats();
205   Объявляет — const double TimeNow = FPlatformTime::Seconds();
208   Если (TimeNow - LastPingTime >= kPingTime)
210     Вызывает SendPing()
213   Если (LastReponseTime == 0)
215     Записывает в LastReponseTime значение TimeNow
217   Иначе
219     Записывает в LastReponseTime значение FMath::Max(LastReponseTime, Stats.LastReceiveTime)
223   Объявляет — const double TimeWithNoReceive = TimeNow - LastReponseTime;
225   Если (TimeWithNoReceive >= kTimeout)
227     Вызывает CloseWithError(FString::Printf(TEXT("Closing connection to %s after receiving no data for %.02f seconds"), *Connection->GetDescription(), TimeWithNoReceive))
230 Иначе
230   Если (DidHaveConnection)
232     Вызывает UE_LOGF(LogRemoteSession, Warning, "Connection %ls has disconnected.", *OSCConnection->GetDescription())
233     Записывает в OSCConnection значение nullptr
```

<a id="sym-319212"></a>

## FRemoteSessionRole::IsConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 237 · function

```
bool FRemoteSessionRole::IsConnected() const
```

Возвращает результат OSCConnection.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–242

```
241 Возвращает OSCConnection.IsValid()
```

<a id="sym-319213"></a>

## FRemoteSessionRole::HasError

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 244 · function

```
bool FRemoteSessionRole::HasError() const
```

AST · строки 244–248

```
246 Объявляет — FScopeLock Tmp(&CriticalSectionForMainThread);
247 Возвращает ErrorMessage.Len() > 0
```

<a id="sym-319214"></a>

## FRemoteSessionRole::IsLegacyConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 250 · function

```
bool FRemoteSessionRole::IsLegacyConnection() const
```

AST · строки 250–253

```
252 Возвращает RemoteVersion == IRemoteSessionModule::GetLastSupportedVersion()
```

<a id="sym-319215"></a>

## FRemoteSessionRole::GetErrorMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 256 · function

```
FString FRemoteSessionRole::GetErrorMessage() const
```

AST · строки 256–260

```
258 Объявляет — FScopeLock Tmp(&CriticalSectionForMainThread);
259 Возвращает ErrorMessage
```

<a id="sym-319216"></a>

## FRemoteSessionRole::CreateOSCConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 263 · function

```
void FRemoteSessionRole::CreateOSCConnection(TSharedRef<IBackChannelSocketConnection> InConnection)
```

AST · строки 263–268

```
265 Записывает в OSCConnection значение MakeShareable(new FBackChannelOSCConnection(InConnection))
267 Вызывает SetPendingState(ConnectionState::UnversionedConnection)
```

<a id="sym-319217"></a>

## FRemoteSessionRole::RegisterConnectionChangeDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 271 · function

```
FDelegateHandle FRemoteSessionRole::RegisterConnectionChangeDelegate(FOnRemoteSessionConnectionChange::FDelegate InDelegate)
```

Возвращает результат ConnectionChangeDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает ConnectionChangeDelegate.Add(InDelegate)
```

<a id="sym-319218"></a>

## FRemoteSessionRole::RegisterChannelChangeDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 277 · function

```
FDelegateHandle FRemoteSessionRole::RegisterChannelChangeDelegate(FOnRemoteSessionChannelChange::FDelegate InDelegate)
```

Возвращает результат ChannelChangeDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает ChannelChangeDelegate.Add(InDelegate)
```

<a id="sym-319219"></a>

## FRemoteSessionRole::RegisterChannelListDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 283 · function

```
FDelegateHandle FRemoteSessionRole::RegisterChannelListDelegate(FOnRemoteSessionReceiveChannelList::FDelegate InDelegate)
```

Возвращает результат ReceiveChannelListDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает ReceiveChannelListDelegate.Add(InDelegate)
```

<a id="sym-319220"></a>

## FRemoteSessionRole::RegisterHelloRouteMessageDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 288 · function

```
void FRemoteSessionRole::RegisterHelloRouteMessageDelegate(FBackChannelRouteDelegate::FDelegate InDelegate)
```

AST · строки 288–299

```
291 Вызывает ExternalHelloRouteDelegates.Add(InDelegate)
293 Если (BackChannelConnection.IsValid())
295   Объявляет — TBackChannelSharedPtr<IBackChannelConnection> CurrentConnection = BackChannelConnection.Pin();
296   Объявляет — FDelegateHandle Handle = CurrentConnection->AddRouteDelegate(kHelloEndPoint, InDelegate);
297   Вызывает ExternalHelloRouteDelegateHandles.Add(Handle)
```

<a id="sym-319221"></a>

## FRemoteSessionRole::RemoveAllDelegates

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 301 · function

```
void FRemoteSessionRole::RemoveAllDelegates(FDelegateUserObject UserObject)
```

AST · строки 301–325

```
303 Вызывает ConnectionChangeDelegate.RemoveAll(UserObject)
304 Вызывает ChannelChangeDelegate.RemoveAll(UserObject)
305 Вызывает ReceiveChannelListDelegate.RemoveAll(UserObject)
308 Вызывает ExternalHelloRouteDelegates.RemoveAll([UserObject](const FBackChannelRouteDelegate::FDelegate& Delegate) { return Delegate.IsBoundToObject(UserObject); })
313 Если (!BackChannelConnection.IsValid())
315   Завершает вызов без значения
318 Объявляет — TBackChannelSharedPtr<IBackChannelConnection> CurrentConnection = BackChannelConnection.Pin();
319 Перебор — for (FDelegateHandle& Handle : ExternalHelloRouteDelegateHandles)
321   Вызывает CurrentConnection->RemoveRouteDelegate(kHelloEndPoint, Handle)
324 Вызывает ExternalHelloRouteDelegateHandles.Empty()
```

<a id="sym-319222"></a>

## FRemoteSessionRole::RemoveAllDelegates::__anonfff29f2e0202

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 309 · function

```
FRemoteSessionRole::RemoveAllDelegates::__anonfff29f2e0202(const FBackChannelRouteDelegate::FDelegate& Delegate)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [UserObject]
310 Возвращает Delegate.IsBoundToObject(UserObject)
```

<a id="sym-319223"></a>

## FRemoteSessionRole::RemoveRouteDelegates

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 327 · function

```
void FRemoteSessionRole::RemoveRouteDelegates()
```

AST · строки 327–350

```
329 Если (!BackChannelConnection.IsValid())
331   Завершает вызов без значения
333 Объявляет — TBackChannelSharedPtr<IBackChannelConnection> InConnection = BackChannelConnection.Pin();
335 Вызывает InConnection->RemoveRouteDelegate(kHelloEndPoint, RouteDelegates.Hello)
336 Вызывает InConnection->RemoveRouteDelegate(kHelloV2EndPoint, RouteDelegates.HelloV2)
337 Вызывает InConnection->RemoveRouteDelegate(kGoodbyeEndPoint, RouteDelegates.Goodbye)
338 Вызывает InConnection->RemoveRouteDelegate(kPingEndPoint, RouteDelegates.Ping)
339 Вызывает InConnection->RemoveRouteDelegate(kPongEndPoint, RouteDelegates.Pong)
340 Вызывает InConnection->RemoveRouteDelegate(kLegacyVersionEndPoint, RouteDelegates.LegacyReceive)
341 Вызывает InConnection->RemoveRouteDelegate(kChangeChannelEndPoint, RouteDelegates.ChangeChannel)
343 Перебор — for (FDelegateHandle& Handle : ExternalHelloRouteDelegateHandles)
345   Вызывает InConnection->RemoveRouteDelegate(kHelloEndPoint, Handle)
347 Вызывает ExternalHelloRouteDelegateHandles.Empty()
349 Записывает в BackChannelConnection значение {}
```

<a id="sym-319224"></a>

## FRemoteSessionRole::BindEndpoints

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 352 · function

```
void FRemoteSessionRole::BindEndpoints(TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

AST · строки 352–387

```
354 Вызывает RemoveRouteDelegates()
356 Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceiveHello);
357 Записывает в RouteDelegates.Hello значение InConnection->AddRouteDelegate(kHelloEndPoint, Delegate)
359 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceiveHelloV2)
360 Записывает в RouteDelegates.HelloV2 значение InConnection->AddRouteDelegate(kHelloV2EndPoint, Delegate)
362 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceiveGoodbye)
363 Записывает в RouteDelegates.Goodbye значение InConnection->AddRouteDelegate(kGoodbyeEndPoint, Delegate)
365 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceivePing)
366 Записывает в RouteDelegates.Ping значение InConnection->AddRouteDelegate(kPingEndPoint, Delegate)
368 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceivePong)
369 Записывает в RouteDelegates.Pong значение InConnection->AddRouteDelegate(kPongEndPoint, Delegate)
371 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceiveLegacyVersion)
372 Записывает в RouteDelegates.LegacyReceive значение InConnection->AddRouteDelegate(kLegacyVersionEndPoint, Delegate)
374 Записывает в Delegate значение FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionRole::OnReceiveChangeChannel)
375 Записывает в RouteDelegates.ChangeChannel значение InConnection->AddRouteDelegate(kChangeChannelEndPoint, Delegate)
378 Вызывает ExternalHelloRouteDelegateHandles.Empty()
379 Перебор — for (FBackChannelRouteDelegate::FDelegate& ExternalDelegate : ExternalHelloRouteDelegates)
381   Объявляет — FDelegateHandle Handle = InConnection->AddRouteDelegate(kHelloEndPoint, ExternalDelegate);
382   Вызывает ExternalHelloRouteDelegateHandles.Add(Handle)
386 Записывает в BackChannelConnection значение InConnection
```

<a id="sym-319225"></a>

## FRemoteSessionRole::SendLegacyVersionCheck

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 389 · function

```
void FRemoteSessionRole::SendLegacyVersionCheck()
```

AST · строки 389–406

```
391 Если (ensureMsgf(GetCurrentState() == ConnectionState::UnversionedConnection, TEXT("Can only send version check in an unversioned state. Current State is %s"), LexToString(GetCurrentState())))
395   Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = OSCConnection->CreatePacket();
397   Вызывает Packet->SetPath(kLegacyVersionEndPoint)
398   Вызывает Packet->Write(TEXT("Version"), IRemoteSessionModule::GetLastSupportedVersion())
404   Вызывает OSCConnection->SendPacket(Packet)
```

<a id="sym-319226"></a>

## FRemoteSessionRole::OnReceiveLegacyVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 408 · function

```
void FRemoteSessionRole::OnReceiveLegacyVersion(IBackChannelPacket & Message)
```

AST · строки 408–459

```
410 Если (IsStateCurrentOrPending(ConnectionState::Connected))
412   Вызывает UE_LOGF(LogRemoteSession, Log, "Already connected with new protocol. Ignoring legacy connection message.")
413   Завершает вызов без значения
416 Объявляет — FString VersionString;
417 Вызывает Message.Read(TEXT("Version"), VersionString)
419 Объявляет — FString VersionErrorMessage;
421 Если (VersionString.Len() == 0)
423   Записывает в VersionErrorMessage значение TEXT("FRemoteSessionRole: Failed to read version string")
426 Если (VersionString != IRemoteSessionModule::GetLocalVersion())
428   Если (VersionString == IRemoteSessionModule::GetLastSupportedVersion())
430     Вызывает UE_LOGF(LogRemoteSession, Warning, "Detected legacy version %ls. Setting compatibility options.", *VersionString)
431     Записывает в RemoteVersion значение VersionString
433   Иначе
435     Записывает в VersionErrorMessage значение FString::Printf(TEXT("FRemoteSessionRole: Version mismatch. Local=%s, Remote=%s"), *IRemoteSessionModule::GetLocalVersion(), *VersionString)
438 Иначе
441   Объявляет — bool value = ensureMsgf(false, TEXT("Received new protocol version through legacy handshake!"));
442   Если (value)
444     Записывает в RemoteVersion значение VersionString
448 Если (VersionErrorMessage.Len() > 0)
450   Вызывает UE_LOGF(LogRemoteSession, Error, "%ls", *VersionErrorMessage)
451   Вызывает UE_LOGF(LogRemoteSession, Log, "FRemoteSessionRole: Closing connection due to version mismatch")
452   Вызывает CloseWithError(VersionErrorMessage)
454 Иначе
456   Вызывает SetPendingState(ConnectionState::Connected)
457   Вызывает FBackChannelOSCMessage::SetLegacyMode(true)
```

<a id="sym-319227"></a>

## FRemoteSessionRole::SendHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 461 · function

```
void FRemoteSessionRole::SendHello()
```

AST · строки 461–484

```
463 Если (ensureMsgf(GetCurrentState() == ConnectionState::UnversionedConnection, TEXT("Can only send version check in an unversioned state. Current State is %s"), LexToString(GetCurrentState())))
467   Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = OSCConnection->CreatePacket();
475   Вызывает SendHelloV2()
477   Вызывает Packet->SetPath(kHelloEndPoint)
478   Вызывает Packet->Write(TEXT("Version"), IRemoteSessionModule::GetLocalVersion())
480   Вызывает AppendExtraInfoToBackChannelPacket(Packet)
482   Вызывает OSCConnection->SendPacket(Packet)
```

<a id="sym-319228"></a>

## FRemoteSessionRole::SendHelloV2

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 486 · function

```
void FRemoteSessionRole::SendHelloV2()
```

AST · строки 486–498

```
488 Если (!OSCConnection.IsValid())
490   Завершает вызов без значения
493 Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = OSCConnection->CreatePacket();
494 Вызывает Packet->SetPath(kHelloV2EndPoint)
495 Вызывает WriteNamedPair(*Packet, TEXT("BuildInfo"), IRemoteSessionModule::GetClientBuildInfo())
497 Вызывает OSCConnection->SendPacket(Packet)
```

<a id="sym-319229"></a>

## FRemoteSessionRole::OnReceiveHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 500 · function

```
void FRemoteSessionRole::OnReceiveHello(IBackChannelPacket & Message)
```

AST · строки 500–542

```
502 Если (IsStateCurrentOrPending(ConnectionState::Connected) || IsLegacyConnection())
504   Вызывает UE_LOGF(LogRemoteSession, Log, "Received Hello to established legacy connection. Switching to new protocol")
505   Записывает в RemoteVersion значение TEXT("")
506   Вызывает FBackChannelOSCMessage::SetLegacyMode(false)
509 Вызывает Message.ResetReading()
512 Объявляет — FString VersionString;
513 Объявляет — FString VersionErrorMessage;
515 Вызывает Message.Read(TEXT("Version"), VersionString)
517 Если (VersionString.Len() == 0)
519   Записывает в VersionErrorMessage значение TEXT("FRemoteSessionRole: Failed to read version string")
523 Если (VersionString != IRemoteSessionModule::GetLocalVersion())
525   Записывает в VersionErrorMessage значение FString::Printf(TEXT("FRemoteSessionRole: Version mismatch. Local=%s, Remote=%s"), *IRemoteSessionModule::GetLocalVersion(), *VersionString)
527 Иначе
529   Записывает в RemoteVersion значение VersionString
532 Если (VersionErrorMessage.Len() > 0)
534   Вызывает UE_LOGF(LogRemoteSession, Error, "%ls", *VersionErrorMessage)
535   Вызывает UE_LOGF(LogRemoteSession, Log, "FRemoteSessionRole: Closing connection due to version mismatch")
536   Вызывает CloseWithError(VersionErrorMessage)
538 Иначе
540   Вызывает SetPendingState(ConnectionState::Connected)
```

<a id="sym-319230"></a>

## FRemoteSessionRole::OnReceiveHelloV2

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 544 · function

```
void FRemoteSessionRole::OnReceiveHelloV2(IBackChannelPacket & Message)
```

AST · строки 544–551

```
546 Объявляет — const TMap<FString, FString> Pairs = ReadNamedPairs(Message);
547 Если (const FString* BuildInfo = Pairs.Find(TEXT("BuildInfo")))
549   Записывает в RemoteBuildInfo значение *BuildInfo
```

<a id="sym-319231"></a>

## FRemoteSessionRole::SendGoodbye

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 553 · function

```
void FRemoteSessionRole::SendGoodbye(const FString & InReason)
```

AST · строки 553–563

```
555 Если (GetCurrentState() == ConnectionState::Connected && OSCConnection->IsConnected())
557   Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = OSCConnection->CreatePacket();
559   Вызывает Packet->SetPath(kGoodbyeEndPoint)
560   Вызывает Packet->Write(TEXT("Reason"), InReason)
561   Вызывает OSCConnection->SendPacket(Packet)
```

<a id="sym-319232"></a>

## FRemoteSessionRole::OnReceiveGoodbye

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 565 · function

```
void FRemoteSessionRole::OnReceiveGoodbye(IBackChannelPacket & Message)
```

AST · строки 565–589

```
567 Объявляет — FString Reason;
568 Вызывает Message.Read(TEXT("Reason"), Reason)
570 Вызывает UE_LOGF(LogRemoteSession, Display, "FRemoteSessionRole: Closing due to goodbye from peer. '%ls'", *Reason)
571 Записывает в CancelCloseToken значение MakeShared<FRemoteSessionRoleCancellationToken>()
572 Объявляет — TWeakPtr<FRemoteSessionRoleCancellationToken> WeakCloseToken = CancelCloseToken;
576 Вызывает AsyncTask(ENamedThreads::GameThread, [this, WeakCloseToken, Reason] { // We use a weak pointer to track the lifetime of this. It is possible for this // to delete before the async class completes so we check the weak pointer to see // if it is valid. If it is not then we know the lifetime of this has expired and // we should not perform the block. // if (WeakCloseToken.IsValid()) { ErrorMessage = Reason; CloseConnections(); CancelCloseToken = {}; } })
```

<a id="sym-319233"></a>

## FRemoteSessionRole::OnReceiveGoodbye::__anonfff29f2e0302

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 576 · function

```
FRemoteSessionRole::OnReceiveGoodbye::__anonfff29f2e0302
```

Лямбда AST · строки 576–588

```
576 Захват лямбды — [this, WeakCloseToken, Reason]
582 Если (WeakCloseToken.IsValid())
584   Записывает в ErrorMessage значение Reason
585   Вызывает CloseConnections()
586   Записывает в CancelCloseToken значение {}
```

<a id="sym-319234"></a>

## FRemoteSessionRole::SendPing

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 591 · function

```
void FRemoteSessionRole::SendPing()
```

AST · строки 591–600

```
593 Если (OSCConnection.IsValid())
595   Вызывает UE_LOGF(LogRemoteSession, Verbose, "Sending ping to %ls to check connection", *Connection->GetDescription())
596   Объявляет — FBackChannelOSCMessage Msg(kPingEndPoint);
597   Вызывает OSCConnection->SendPacket(Msg)
598   Записывает в LastPingTime значение FPlatformTime::Seconds()
```

<a id="sym-319235"></a>

## FRemoteSessionRole::OnReceivePing

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 602 · function

```
void FRemoteSessionRole::OnReceivePing(IBackChannelPacket & InMessage)
```

AST · строки 602–611

```
605 Если (OSCConnection.IsValid())
607   Вызывает UE_LOGF(LogRemoteSession, Verbose, "Received Ping, Sending Pong")
608   Объявляет — FBackChannelOSCMessage OutMessage(kPongEndPoint);
609   Вызывает OSCConnection->SendPacket(OutMessage)
```

<a id="sym-319236"></a>

## FRemoteSessionRole::OnReceivePong

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 613 · function

```
void FRemoteSessionRole::OnReceivePong(IBackChannelPacket & Message)
```

AST · строки 613–617

```
615 Записывает в SecondsForPeerResponse значение FPlatformTime::Seconds() - LastPingTime
616 Вызывает UE_LOGF(LogRemoteSession, Verbose, "Peer latency is currently %.02f seconds", SecondsForPeerResponse)
```

<a id="sym-319237"></a>

## FRemoteSessionRole::OnReceiveChannelChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 619 · function

```
void FRemoteSessionRole::OnReceiveChannelChanged(IBackChannelPacket & Message)
```

AST · строки 619–633

```
621 Объявляет — FString ChannelName;
622 Объявляет — FString ChannelMode;
624 Вызывает Message.Read(TEXT("Name"), ChannelName)
625 Вызывает Message.Read(TEXT("Mode"), ChannelMode)
627 Вызывает AsyncTask(ENamedThreads::GameThread, [this, ChannelName, ChannelMode] { UE_LOGF(LogRemoteSession, Log, "Peer created Channel %ls with mode %ls", *ChannelName, *ChannelMode); TSharedPtr<IRemoteSessionChannel> NewChannel = GetChannel(*ChannelName); ChannelChangeDelegate.Broadcast(this, NewChannel, ERemoteSessionChannelChange::Created); })
```

<a id="sym-319238"></a>

## FRemoteSessionRole::OnReceiveChannelChanged::__anonfff29f2e0402

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 627 · function

```
FRemoteSessionRole::OnReceiveChannelChanged::__anonfff29f2e0402
```

Лямбда AST · строки 627–632

```
627 Захват лямбды — [this, ChannelName, ChannelMode]
628 Вызывает UE_LOGF(LogRemoteSession, Log, "Peer created Channel %ls with mode %ls", *ChannelName, *ChannelMode)
630 Объявляет — TSharedPtr<IRemoteSessionChannel> NewChannel = GetChannel(*ChannelName);
631 Вызывает ChannelChangeDelegate.Broadcast(this, NewChannel, ERemoteSessionChannelChange::Created)
```

<a id="sym-319239"></a>

## FRemoteSessionRole::CreateChannels

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 635 · function

```
void FRemoteSessionRole::CreateChannels(const TArray<FRemoteSessionChannelInfo> & InChannels)
```

AST · строки 635–646

```
637 Вызывает ClearChannels()
639 Если (OSCConnection != nullptr)
641   Перебор — for (const FRemoteSessionChannelInfo& Channel : InChannels)
643     Вызывает OpenChannel(Channel)
```

<a id="sym-319240"></a>

## FRemoteSessionRole::ClearChannels

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 648 · function

```
void FRemoteSessionRole::ClearChannels()
```

Передаёт управление Channels.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает Channels.Empty()
```

<a id="sym-319241"></a>

## FRemoteSessionRole::GetChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 653 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionRole::GetChannel(const TCHAR * InType)
```

AST · строки 653–668

```
655 Объявляет — TSharedPtr<IRemoteSessionChannel> Channel;
657 Объявляет — TSharedPtr<IRemoteSessionChannel>* FoundChannel = Channels.FindByPredicate([InType](const auto& Item) { const TCHAR* ItemType = Item->GetType(); return FCString::Stricmp(ItemType, InType) == 0; });
662 Если (FoundChannel)
664   Записывает в Channel значение *FoundChannel
667 Возвращает Channel
```

<a id="sym-319242"></a>

## FRemoteSessionRole::GetChannel::__anonfff29f2e0502

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 657 · function

```
FRemoteSessionRole::GetChannel::__anonfff29f2e0502(const auto& Item)
```

Лямбда AST · строки 657–660

```
657 Захват лямбды — [InType]
658 Объявляет — const TCHAR* ItemType = Item->GetType();
659 Возвращает FCString::Stricmp(ItemType, InType) == 0
```

<a id="sym-319243"></a>

## FRemoteSessionRole::OpenChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 671 · function

```
bool FRemoteSessionRole::OpenChannel(const FRemoteSessionChannelInfo & Info)
```

AST · строки 671–729

```
673 Объявляет — bool ChannelExists = Channels.ContainsByPredicate([&Info](auto& Channel) { return Channel->GetType() == Info.Type; });
677 Если (ChannelExists)
679   Вызывает UE_LOGF(LogRemoteSession, Warning, "OpenChannel: OpenChannel called for %ls that already exists", *Info.Type)
680   Возвращает false
683 Объявляет — bool IsSupported = SupportedChannels.Num() == 0 || SupportedChannels.ContainsByPredicate([&Info](FRemoteSessionChannelInfo& Elem) { return Elem.Type == Info.Type; });
687 Если (!IsSupported)
689   Вызывает UE_LOGF(LogRemoteSession, Display, "OpenChannel: OpenChannel called for %ls is not supported", *Info.Type)
690   Возвращает false
694 Объявляет — TSharedPtr<IRemoteSessionChannel> NewChannel;
695 Объявляет — IRemoteSessionModule& RemoteSession = FModuleManager::GetModuleChecked<IRemoteSessionModule>("RemoteSession");
697 Записывает в NewChannel значение FRemoteSessionChannelRegistry::Get().CreateChannel(*Info.Type, Info.Mode, OSCConnection)
700 Если (NewChannel.IsValid())
702   Объявляет — FString ModeString = ::LexToString(Info.Mode);
704   Вызывает UE_LOGF(LogRemoteSession, Log, "OpenChannel: Created Channel %ls with mode %ls", *Info.Type, *ModeString)
705   Вызывает Channels.Add(NewChannel)
707   Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = OSCConnection->CreatePacket();
709   Вызывает Packet->SetPath(kChangeChannelEndPoint)
712   Объявляет — ERemoteSessionChannelMode RequiredMode = Info.Mode == ERemoteSessionChannelMode::Read ? ERemoteSessionChannelMode::Write : ERemoteSessionChannelMode::Read;
713   Объявляет — FString RequiredModeString = ::LexToString(RequiredMode);
715   Вызывает Packet->Write(TEXT("ChannelName"), Info.Type)
716   Вызывает Packet->Write(TEXT("ChannelMode"), RequiredModeString)
717   Вызывает Packet->Write(TEXT("Enabled"), 1)
719   Вызывает UE_LOGF(LogRemoteSession, Log, "OpenChannel: Requesting channel %ls with mode %ls from peer", *Info.Type, *RequiredModeString)
721   Вызывает OSCConnection->SendPacket(Packet)
723 Иначе
725   Вызывает UE_LOGF(LogRemoteSession, Error, "OpenChannel: Requested Channel %ls was not recognized", *Info.Type)
728 Возвращает true
```

<a id="sym-319244"></a>

## FRemoteSessionRole::OpenChannel::__anonfff29f2e0602

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 673 · function

```
FRemoteSessionRole::OpenChannel::__anonfff29f2e0602(auto& Channel)
```

Лямбда AST · строки 673–675

```
673 Захват лямбды — [&Info]
674 Возвращает Channel->GetType() == Info.Type
```

<a id="sym-319245"></a>

## FRemoteSessionRole::OpenChannel::__anonfff29f2e0702

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 683 · function

```
FRemoteSessionRole::OpenChannel::__anonfff29f2e0702(FRemoteSessionChannelInfo& Elem)
```

Лямбда AST · строки 683–685

```
683 Захват лямбды — [&Info]
684 Возвращает Elem.Type == Info.Type
```

<a id="sym-319246"></a>

## FRemoteSessionRole::OnReceiveChangeChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 731 · function

```
void FRemoteSessionRole::OnReceiveChangeChannel(IBackChannelPacket & Message)
```

AST · строки 731–780

```
733 Объявляет — FString ChannelName;
734 Объявляет — FString ChannelMode;
735 Объявляет — int32 Enabled(0);
737 Вызывает Message.Read(TEXT("Name"), ChannelName)
738 Вызывает Message.Read(TEXT("Mode"), ChannelMode)
739 Вызывает Message.Read(TEXT("Enabled"), Enabled)
741 Объявляет — ERemoteSessionChannelMode Mode = ERemoteSessionChannelMode::Unknown;
742 Вызывает ::LexFromString(Mode, *ChannelMode)
744 Если (ChannelName.Len() == 0 || Mode == ERemoteSessionChannelMode::Unknown)
746   Вызывает UE_LOGF(LogRemoteSession, Error, "OnReceiveChangeChannel: Invalid channel details. Name=%ls, Mode=%ls", *ChannelName, *ChannelMode)
748 Иначе
750   Объявляет — TSharedPtr<IRemoteSessionChannel>* ExistingChannel = Channels.FindByPredicate([&ChannelName](auto& Channel) { return Channel->GetType() == ChannelName; });
754   Если (ExistingChannel != nullptr && ExistingChannel->IsValid())
757     Вызывает UE_LOGF(LogRemoteSession, Log, "OnReceiveChangeChannel: Channel %ls exists. Assuming peer response and broadcasting channel creation with mode %ls", *ChannelName, *ChannelMode)
758     Вызывает ChannelChangeDelegate.Broadcast(this, *ExistingChannel, ERemoteSessionChannelChange::Created)
760   Иначе
763     Вызывает AsyncTask(ENamedThreads::GameThread, [this, ChannelName, ChannelMode, Mode] { UE_LOGF(LogRemoteSession, Log, "OnReceiveChangeChannel: Received request for %ls with mode=%ls", *ChannelName, *ChannelMode); FRemoteSessionChannelInfo Info(ChannelName, Mode); if (OpenChannel(Info)) { TSharedPtr<IRemoteSessionChannel> Channel = GetChannel(*ChannelName); check(Channel.IsValid()); // Since we received a request the channel should exist on the other end and we can send to it now. UE_LOGF(LogRemoteSession, Log, "OnReceiveChangeChannel: Broadcasting channel %ls creation with mode %ls", *ChannelName, *ChannelMode); ChannelChangeDelegate.Broadcast(this, Channel, ERemoteSessionChannelChange::Created); } })
```

<a id="sym-319247"></a>

## FRemoteSessionRole::OnReceiveChangeChannel::__anonfff29f2e0802

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 750 · function

```
FRemoteSessionRole::OnReceiveChangeChannel::__anonfff29f2e0802(auto& Channel)
```

Лямбда AST · строки 750–752

```
750 Захват лямбды — [&ChannelName]
751 Возвращает Channel->GetType() == ChannelName
```

<a id="sym-319248"></a>

## FRemoteSessionRole::OnReceiveChangeChannel::__anonfff29f2e0902

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 763 · function

```
FRemoteSessionRole::OnReceiveChangeChannel::__anonfff29f2e0902
```

Лямбда AST · строки 763–776

```
763 Захват лямбды — [this, ChannelName, ChannelMode, Mode]
765 Вызывает UE_LOGF(LogRemoteSession, Log, "OnReceiveChangeChannel: Received request for %ls with mode=%ls", *ChannelName, *ChannelMode)
766 Объявляет — FRemoteSessionChannelInfo Info(ChannelName, Mode);
768 Если (OpenChannel(Info))
770   Объявляет — TSharedPtr<IRemoteSessionChannel> Channel = GetChannel(*ChannelName);
771   Вызывает check(Channel.IsValid())
773   Вызывает UE_LOGF(LogRemoteSession, Log, "OnReceiveChangeChannel: Broadcasting channel %ls creation with mode %ls", *ChannelName, *ChannelMode)
774   Вызывает ChannelChangeDelegate.Broadcast(this, Channel, ERemoteSessionChannelChange::Created)
```

<a id="sym-319249"></a>

## FRemoteSessionRole::SetPendingState

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.cpp, строка 784 · function

```
void FRemoteSessionRole::SetPendingState(const ConnectionState InState)
```

AST · строки 784–788

```
786 Вызывает checkf(PendingState == ConnectionState::Unknown, TEXT("PendingState must be unknown when SetPendingState is called"))
787 Записывает в PendingState значение InState
```

<a id="sym-319250"></a>

## FRemoteSessionRole::LexToString

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 26 · function

```
const TCHAR * FRemoteSessionRole::LexToString(ConnectionState InState)
```

AST · строки 26–44

```
28 Выбор ветви — switch (InState)
30   Ветка ConnectionState::Unknown
31     Возвращает TEXT("Unknown")
32   Ветка ConnectionState::Disconnected
33     Возвращает TEXT("Disconnected")
34   Ветка ConnectionState::UnversionedConnection
35     Возвращает TEXT("UnversionedConnection")
36   Ветка ConnectionState::EstablishingVersion
37     Возвращает TEXT("EstablishingVersion")
38   Ветка ConnectionState::Connected
39     Возвращает TEXT("Connected")
40   Ветка default
41     Вызывает check(false)
42     Возвращает TEXT("Unknown")
```

<a id="sym-319251"></a>

## FRemoteSessionRole::FRemoteSessionRole

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 59 · prototype

```
FRemoteSessionRole::FRemoteSessionRole()
```

[Разбор связанной реализации](symbols-0320.md#sym-319206)

<a id="sym-319252"></a>

## FRemoteSessionRole::~FRemoteSessionRole

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 60 · prototype

```
FRemoteSessionRole::~FRemoteSessionRole()
```

[Разбор связанной реализации](symbols-0320.md#sym-319207)

<a id="sym-319253"></a>

## FRemoteSessionRole::Close

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 62 · prototype

```
void FRemoteSessionRole::Close(const FString & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319209)

<a id="sym-319254"></a>

## FRemoteSessionRole::IsConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 64 · prototype

```
bool FRemoteSessionRole::IsConnected() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319212)

<a id="sym-319255"></a>

## FRemoteSessionRole::HasError

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 66 · prototype

```
bool FRemoteSessionRole::HasError() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319213)

<a id="sym-319256"></a>

## FRemoteSessionRole::GetErrorMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 68 · prototype

```
FString FRemoteSessionRole::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319215)

<a id="sym-319257"></a>

## FRemoteSessionRole::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 70 · prototype

```
void FRemoteSessionRole::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319211)

<a id="sym-319258"></a>

## FRemoteSessionRole::RegisterConnectionChangeDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 73 · prototype

```
FDelegateHandle FRemoteSessionRole::RegisterConnectionChangeDelegate(FOnRemoteSessionConnectionChange::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0320.md#sym-319217)

Комментарий исходника

```
Registers a delegate for notifications of connection changes
```

<a id="sym-319259"></a>

## FRemoteSessionRole::RegisterChannelListDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 76 · prototype

```
FDelegateHandle FRemoteSessionRole::RegisterChannelListDelegate(FOnRemoteSessionReceiveChannelList::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0320.md#sym-319219)

Комментарий исходника

```
Register for notifications when the host sends a list of available channels
```

<a id="sym-319260"></a>

## FRemoteSessionRole::RegisterChannelChangeDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 79 · prototype

```
FDelegateHandle FRemoteSessionRole::RegisterChannelChangeDelegate(FOnRemoteSessionChannelChange::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0320.md#sym-319218)

Комментарий исходника

```
Register for notifications whenever a change in the state of a channel occurs
```

<a id="sym-319261"></a>

## FRemoteSessionRole::RegisterHelloRouteMessageDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 82 · prototype

```
void FRemoteSessionRole::RegisterHelloRouteMessageDelegate(FBackChannelRouteDelegate::FDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0320.md#sym-319220)

Комментарий исходника

```
Register for notifications whenever a hello route message arrives
```

<a id="sym-319262"></a>

## FRemoteSessionRole::RemoveAllDelegates

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 85 · prototype

```
void FRemoteSessionRole::RemoveAllDelegates(FDelegateUserObject UserObject)
```

[Разбор связанной реализации](symbols-0320.md#sym-319221)

Комментарий исходника

```
Unregister all delegates for the specified object
```

<a id="sym-319263"></a>

## FRemoteSessionRole::GetChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 87 · prototype

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionRole::GetChannel(const TCHAR * Type)
```

[Разбор связанной реализации](symbols-0320.md#sym-319241)

<a id="sym-319264"></a>

## FRemoteSessionRole::OpenChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 89 · prototype

```
bool FRemoteSessionRole::OpenChannel(const FRemoteSessionChannelInfo & Info)
```

[Разбор связанной реализации](symbols-0320.md#sym-319243)

<a id="sym-319265"></a>

## FRemoteSessionRole::IsLegacyConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 91 · prototype

```
bool FRemoteSessionRole::IsLegacyConnection() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319214)

<a id="sym-319266"></a>

## FRemoteSessionRole::GetRemoteVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 93 · function

```
FString FRemoteSessionRole::GetRemoteVersion() const
```

AST · строки 93–93

```
93 Возвращает RemoteVersion
```

<a id="sym-319267"></a>

## FRemoteSessionRole::IsUsingPixelStreaming

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 95 · function

```
bool FRemoteSessionRole::IsUsingPixelStreaming() const
```

AST · строки 95–95

```
95 Возвращает bIsUsingPixelStreaming
```

<a id="sym-319268"></a>

## FRemoteSessionRole::GetRemotePixelStreamingVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 97 · function

```
FString FRemoteSessionRole::GetRemotePixelStreamingVersion() const
```

AST · строки 97–97

```
97 Возвращает RemotePixelStreamingVersion
```

<a id="sym-319269"></a>

## FRemoteSessionRole::GetRemoteBuildInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 99 · function

```
FString FRemoteSessionRole::GetRemoteBuildInfo() const
```

AST · строки 99–99

```
99 Возвращает RemoteBuildInfo
```

<a id="sym-319270"></a>

## FRemoteSessionRole::GetPeerResponseInSeconds

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 101 · function

```
float FRemoteSessionRole::GetPeerResponseInSeconds() const
```

AST · строки 101–101

```
101 Возвращает SecondsForPeerResponse
```

<a id="sym-319271"></a>

## FRemoteSessionRole::CloseConnections

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 106 · prototype

```
void FRemoteSessionRole::CloseConnections()
```

[Разбор связанной реализации](symbols-0320.md#sym-319208)

Комментарий исходника

```
Closes all connections. Called by public Close() function which first send a graceful goodbye
```

<a id="sym-319272"></a>

## FRemoteSessionRole::CloseWithError

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 109 · prototype

```
void FRemoteSessionRole::CloseWithError(const FString & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319210)

Комментарий исходника

```
Similar (and calls) Close(Message), but marks us as having closed due to an error
```

<a id="sym-319273"></a>

## FRemoteSessionRole::CreateOSCConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 111 · prototype

```
void FRemoteSessionRole::CreateOSCConnection(TSharedRef<IBackChannelSocketConnection> InConnection)
```

[Разбор связанной реализации](symbols-0320.md#sym-319216)

<a id="sym-319274"></a>

## FRemoteSessionRole::SendLegacyVersionCheck

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 113 · prototype

```
void FRemoteSessionRole::SendLegacyVersionCheck()
```

[Разбор связанной реализации](symbols-0320.md#sym-319225)

<a id="sym-319275"></a>

## FRemoteSessionRole::BindEndpoints

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 115 · prototype

```
void FRemoteSessionRole::BindEndpoints(TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

[Разбор связанной реализации](symbols-0320.md#sym-319224)

<a id="sym-319276"></a>

## FRemoteSessionRole::OnReceiveLegacyVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 117 · prototype

```
void FRemoteSessionRole::OnReceiveLegacyVersion(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319226)

<a id="sym-319277"></a>

## FRemoteSessionRole::SendHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 119 · prototype

```
void FRemoteSessionRole::SendHello()
```

[Разбор связанной реализации](symbols-0320.md#sym-319227)

<a id="sym-319278"></a>

## FRemoteSessionRole::OnReceiveHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 120 · prototype

```
void FRemoteSessionRole::OnReceiveHello(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319229)

<a id="sym-319279"></a>

## FRemoteSessionRole::SendHelloV2

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 122 · prototype

```
void FRemoteSessionRole::SendHelloV2()
```

[Разбор связанной реализации](symbols-0320.md#sym-319228)

<a id="sym-319280"></a>

## FRemoteSessionRole::OnReceiveHelloV2

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 123 · prototype

```
void FRemoteSessionRole::OnReceiveHelloV2(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319230)

<a id="sym-319281"></a>

## FRemoteSessionRole::SendGoodbye

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 125 · prototype

```
void FRemoteSessionRole::SendGoodbye(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0320.md#sym-319231)

<a id="sym-319282"></a>

## FRemoteSessionRole::OnReceiveGoodbye

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 126 · prototype

```
void FRemoteSessionRole::OnReceiveGoodbye(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319232)

<a id="sym-319283"></a>

## FRemoteSessionRole::SendPing

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 128 · prototype

```
void FRemoteSessionRole::SendPing()
```

[Разбор связанной реализации](symbols-0320.md#sym-319234)

<a id="sym-319284"></a>

## FRemoteSessionRole::OnReceivePing

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 129 · prototype

```
void FRemoteSessionRole::OnReceivePing(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319235)

<a id="sym-319285"></a>

## FRemoteSessionRole::OnReceivePong

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 130 · prototype

```
void FRemoteSessionRole::OnReceivePong(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319236)

<a id="sym-319286"></a>

## FRemoteSessionRole::CreateChannels

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 132 · prototype

```
void FRemoteSessionRole::CreateChannels(const TArray<FRemoteSessionChannelInfo> & Channels)
```

[Разбор связанной реализации](symbols-0320.md#sym-319239)

<a id="sym-319287"></a>

## FRemoteSessionRole::OnReceiveChangeChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 138 · prototype

```
void FRemoteSessionRole::OnReceiveChangeChannel(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319246)

Комментарий исходника

```
Called when the other side wants to open a channel. The connection that is the original requester will receive this message
will receive this message when the other end has created the channel so the successful connection state can be broadcast
```

<a id="sym-319288"></a>

## FRemoteSessionRole::OnReceiveChannelChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 140 · prototype

```
void FRemoteSessionRole::OnReceiveChannelChanged(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0320.md#sym-319237)

<a id="sym-319289"></a>

## FRemoteSessionRole::ClearChannels

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 142 · prototype

```
void FRemoteSessionRole::ClearChannels()
```

[Разбор связанной реализации](symbols-0320.md#sym-319240)

<a id="sym-319290"></a>

## FRemoteSessionRole::AppendExtraInfoToBackChannelPacket

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 145 · function

```
void FRemoteSessionRole::AppendExtraInfoToBackChannelPacket(TBackChannelSharedPtr<IBackChannelPacket> Packet)
```

Границы Ctags · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-319291"></a>

## FRemoteSessionRole::SetPendingState

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 148 · prototype

```
void FRemoteSessionRole::SetPendingState(const ConnectionState InState)
```

[Разбор связанной реализации](symbols-0320.md#sym-319249)

Комментарий исходника

```
Queues the next state to be processed on the next tick. It's an error to call this when there is another state pending
```

<a id="sym-319292"></a>

## FRemoteSessionRole::ProcessStateChange

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 154 · prototype

```
bool FRemoteSessionRole::ProcessStateChange(const ConnectionState NewState,const ConnectionState OldState)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319293"></a>

## FRemoteSessionRole::GetCurrentState

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 157 · function

```
ConnectionState FRemoteSessionRole::GetCurrentState(void) const
```

AST · строки 157–157

```
157 Возвращает CurrentState
```

<a id="sym-319294"></a>

## FRemoteSessionRole::IsStateCurrentOrPending

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 159 · function

```
bool FRemoteSessionRole::IsStateCurrentOrPending(ConnectionState InState) const
```

AST · строки 159–159

```
159 Возвращает CurrentState == InState || PendingState == InState
```

<a id="sym-319295"></a>

## FRemoteSessionRole::RemoveRouteDelegates

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionRole.h, строка 186 · prototype

```
void FRemoteSessionRole::RemoveRouteDelegates()
```

[Разбор связанной реализации](symbols-0320.md#sym-319223)

<a id="sym-319296"></a>

## FRemoteSessionUtils::FindSceneViewport

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionUtils.cpp, строка 13 · function

```
void FRemoteSessionUtils::FindSceneViewport(TWeakPtr<SWindow> & OutInputWindow,TWeakPtr<FSceneViewport> & OutSceneViewport)
```

AST с фрагментами · строки 13–47

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Если (GIsEditor)
18     Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
20       Если (Context.WorldType == EWorldType::PIE)
22         Объявляет — FSlatePlayInEditorInfo* SlatePlayInEditorSession = GEditor->SlatePlayInEditorMap.Find(Context.ContextHandle);
23         Если (SlatePlayInEditorSession)
25           Если (SlatePlayInEditorSession->DestinationSlateViewport.IsValid())
27             Объявляет — TSharedPtr<IAssetViewport> DestinationLevelViewport = SlatePlayInEditorSession->DestinationSlateViewport.Pin();
28             Записывает в OutSceneViewport значение DestinationLevelViewport->GetSharedActiveViewport()
29             Записывает в OutInputWindow значение FSlateApplication::Get().FindWidgetWindow(DestinationLevelViewport->AsWidget())
31           Иначе
31             Если (SlatePlayInEditorSession->SlatePlayInEditorWindowViewport.IsValid())
33               Записывает в OutSceneViewport значение SlatePlayInEditorSession->SlatePlayInEditorWindowViewport
34               Записывает в OutInputWindow значение SlatePlayInEditorSession->SlatePlayInEditorWindow
40   Фрагмент с неоднозначным синтаксисом — else
43 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
44 Записывает в OutSceneViewport значение GameEngine->SceneViewport
45 Записывает в OutInputWindow значение GameEngine->GameViewportWindow
```

<a id="sym-319297"></a>

## FRemoteSessionUtils::FindSceneViewport

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/RemoteSessionUtils.h, строка 13 · prototype

```
void FRemoteSessionUtils::FindSceneViewport(TWeakPtr<SWindow> & OutInputWindow,TWeakPtr<FSceneViewport> & OutSceneViewport)
```

[Разбор связанной реализации](symbols-0320.md#sym-319296)

<a id="sym-319298"></a>

## FRemoteSessionARCameraChannel::FRemoteSessionARCameraChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 27 · prototype

```
UE_API FRemoteSessionARCameraChannel::FRemoteSessionARCameraChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318749)

<a id="sym-319299"></a>

## FRemoteSessionARCameraChannel::~FRemoteSessionARCameraChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 29 · prototype

```
UE_API FRemoteSessionARCameraChannel::~FRemoteSessionARCameraChannel()
```

[Разбор связанной реализации](symbols-0319.md#sym-318750)

<a id="sym-319300"></a>

## FRemoteSessionARCameraChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 31 · prototype

```
UE_API void FRemoteSessionARCameraChannel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318752)

<a id="sym-319301"></a>

## FRemoteSessionARCameraChannel::StaticType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 34 · function

```
const TCHAR * FRemoteSessionARCameraChannel::StaticType()
```

Возвращает результат TEXT с аргументами "FRemoteSessionARCameraChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("FRemoteSessionARCameraChannel")
```

<a id="sym-319302"></a>

## FRemoteSessionARCameraChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 35 · function

```
const TCHAR * FRemoteSessionARCameraChannel::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает StaticType()
```

<a id="sym-319303"></a>

## FRemoteSessionARCameraChannel::GetPostProcessMaterial

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 39 · prototype

```
UE_API UMaterialInterface * FRemoteSessionARCameraChannel::GetPostProcessMaterial() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318756)

Комментарий исходника

```
Returns the post process material to render with. The textures are set on the fly
```

<a id="sym-319304"></a>

## FRemoteSessionARCameraChannel::SendARCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 43 · prototype

```
UE_API void FRemoteSessionARCameraChannel::SendARCameraImage()
```

[Разбор связанной реализации](symbols-0319.md#sym-318754)

Комментарий исходника

```
Sends the most recent compressed AR camera image to the remote
```

<a id="sym-319305"></a>

## FRemoteSessionARCameraChannel::QueueARCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 45 · prototype

```
UE_API void FRemoteSessionARCameraChannel::QueueARCameraImage()
```

[Разбор связанной реализации](symbols-0319.md#sym-318753)

Комментарий исходника

```
Compresses in the background and queues for sending
```

<a id="sym-319306"></a>

## FRemoteSessionARCameraChannel::ReceiveARCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 48 · prototype

```
UE_API void FRemoteSessionARCameraChannel::ReceiveARCameraImage(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318757)

Комментарий исходника

```
Handles data coming from the client
```

<a id="sym-319307"></a>

## FRemoteSessionARCameraChannel::UpdateRenderingTexture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 51 · prototype

```
UE_API void FRemoteSessionARCameraChannel::UpdateRenderingTexture()
```

[Разбор связанной реализации](symbols-0319.md#sym-318759)

Комментарий исходника

```
Updates the next texture to be rendered
```

<a id="sym-319308"></a>

## FRemoteSessionARCameraChannel::AddReferencedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 54 · prototype

```
UE_API void FRemoteSessionARCameraChannel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0319.md#sym-318751)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-319309"></a>

## FRemoteSessionARCameraChannel::GetReferencerName

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 55 · function

```
FString FRemoteSessionARCameraChannel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FRemoteSessionARCameraChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TEXT("FRemoteSessionARCameraChannel")
```

<a id="sym-319310"></a>

## FRemoteSessionARCameraChannel::FCompressionTask::FCompressionTask

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 65 · function

```
FRemoteSessionARCameraChannel::FCompressionTask::FCompressionTask()
```

AST · строки 65–65

```
65 Инициализирует — : Width(0), Height(0)
65 Пустое тело функции.
```

<a id="sym-319311"></a>

## FRemoteSessionARCameraChannel::FDecompressedImage::FDecompressedImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 74 · function

```
FRemoteSessionARCameraChannel::FDecompressedImage::FDecompressedImage()
```

AST · строки 74–74

```
74 Инициализирует — : Width(0), Height(0)
74 Пустое тело функции.
```

<a id="sym-319312"></a>

## FRemoteSessionARCameraChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARCameraChannel.h, строка 111 · prototype

```
UE_API TSharedPtr<IRemoteSessionChannel> FRemoteSessionARCameraChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318761)

<a id="sym-319313"></a>

## FARSystemProxy::FARSystemProxy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 28 · prototype

```
FARSystemProxy::FARSystemProxy()
```

[Разбор связанной реализации](symbols-0319.md#sym-318762)

Комментарий исходника

```
Only the factory method should construct this
```

<a id="sym-319314"></a>

## FARSystemProxy::~FARSystemProxy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 29 · prototype

```
FARSystemProxy::~FARSystemProxy()
```

[Разбор связанной реализации](symbols-0319.md#sym-318763)

<a id="sym-319315"></a>

## FARSystemProxy::Get

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 31 · prototype

```
TSharedPtr<FARSystemProxy,ESPMode::ThreadSafe> FARSystemProxy::Get()
```

[Разбор связанной реализации](symbols-0319.md#sym-318764)

<a id="sym-319316"></a>

## FARSystemProxy::GetARSystemPtr

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 32 · prototype

```
IARSystemSupport * FARSystemProxy::GetARSystemPtr()
```

[Разбор связанной реализации](symbols-0319.md#sym-318765)

<a id="sym-319317"></a>

## FARSystemProxy::Destroy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 33 · prototype

```
void FARSystemProxy::Destroy()
```

[Разбор связанной реализации](symbols-0319.md#sym-318766)

<a id="sym-319318"></a>

## FARSystemProxy::IsARAvailable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 38 · prototype

```
bool FARSystemProxy::IsARAvailable() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318768)

Комментарий исходника

```
Returns true/false based on whether AR features are available
```

<a id="sym-319319"></a>

## FARSystemProxy::OnGetTrackingQuality

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 40 · prototype

```
EARTrackingQuality FARSystemProxy::OnGetTrackingQuality() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318769)

<a id="sym-319320"></a>

## FARSystemProxy::OnGetTrackingQualityReason

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 42 · prototype

```
EARTrackingQualityReason FARSystemProxy::OnGetTrackingQualityReason() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318770)

Комментарий исходника

```
@return the reason of limited tracking quality; if the state is not limited, return EARTrackingQualityReason::None
```

<a id="sym-319321"></a>

## FARSystemProxy::OnGetARSessionStatus

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 43 · prototype

```
FARSessionStatus FARSystemProxy::OnGetARSessionStatus() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318771)

<a id="sym-319322"></a>

## FARSystemProxy::OnGetAllTrackedGeometries

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 44 · prototype

```
TArray<UARTrackedGeometry * > FARSystemProxy::OnGetAllTrackedGeometries() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318772)

<a id="sym-319323"></a>

## FARSystemProxy::OnIsTrackingTypeSupported

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 45 · prototype

```
bool FARSystemProxy::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318773)

<a id="sym-319324"></a>

## FARSystemProxy::OnGetWorldMappingStatus

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 46 · prototype

```
EARWorldMappingState FARSystemProxy::OnGetWorldMappingStatus() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318774)

<a id="sym-319325"></a>

## FARSystemProxy::OnGetSupportedVideoFormats

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 47 · prototype

```
TArray<FARVideoFormat> FARSystemProxy::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318775)

<a id="sym-319326"></a>

## FARSystemProxy::OnGetCurrentLightEstimate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 50 · function

```
UARLightEstimate * FARSystemProxy::OnGetCurrentLightEstimate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-319327"></a>

## FARSystemProxy::OnGetCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 51 · function

```
UARTextureCameraImage * FARSystemProxy::OnGetCameraImage()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–51

```
51 Возвращает nullptr
```

<a id="sym-319328"></a>

## FARSystemProxy::OnGetCameraDepth

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 52 · function

```
UARTextureCameraDepth * FARSystemProxy::OnGetCameraDepth()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-319329"></a>

## FARSystemProxy::OnStartARSession

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 54 · function

```
void FARSystemProxy::OnStartARSession(UARSessionConfig * Config)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-319330"></a>

## FARSystemProxy::OnPauseARSession

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 55 · function

```
void FARSystemProxy::OnPauseARSession()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-319331"></a>

## FARSystemProxy::OnStopARSession

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 56 · function

```
void FARSystemProxy::OnStopARSession()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-319332"></a>

## FARSystemProxy::OnSetAlignmentTransform

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 57 · function

```
void FARSystemProxy::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-319333"></a>

## FARSystemProxy::OnAddManualEnvironmentCaptureProbe

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 58 · function

```
bool FARSystemProxy::OnAddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-319334"></a>

## FARSystemProxy::OnSaveWorld

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 59 · function

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FARSystemProxy::OnSaveWorld() const
```

AST · строки 59–62

```
61 Возвращает MakeShared<FARErrorSaveWorldAsyncTask, ESPMode::ThreadSafe>(TEXT("Not supported on proxy"))
```

<a id="sym-319335"></a>

## FARSystemProxy::OnGetCandidateObject

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 63 · function

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FARSystemProxy::OnGetCandidateObject(FVector Location,FVector Extent) const
```

AST · строки 63–66

```
65 Возвращает MakeShared<FARErrorGetCandidateObjectAsyncTask, ESPMode::ThreadSafe>(TEXT("Not supported on proxy"))
```

<a id="sym-319336"></a>

## FARSystemProxy::OnAddRuntimeCandidateImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 67 · function

```
bool FARSystemProxy::OnAddRuntimeCandidateImage(UARSessionConfig * Config,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-319337"></a>

## FARSystemProxy::OnGetPointCloud

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 68 · function

```
TArray<FVector> FARSystemProxy::OnGetPointCloud() const
```

AST · строки 68–68

```
68 Возвращает TArray<FVector>()
```

<a id="sym-319338"></a>

## FARSystemProxy::OnGetAllPins

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 69 · function

```
TArray<UARPin * > FARSystemProxy::OnGetAllPins() const
```

AST · строки 69–69

```
69 Возвращает TArray<UARPin*>()
```

<a id="sym-319339"></a>

## FARSystemProxy::OnPinComponent

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 70 · function

```
UARPin * FARSystemProxy::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–70

```
70 Возвращает nullptr
```

<a id="sym-319340"></a>

## FARSystemProxy::OnRemovePin

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 71 · function

```
void FARSystemProxy::OnRemovePin(UARPin * PinToRemove)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-319341"></a>

## FARSystemProxy::FindARPinByComponent

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 72 · function

```
UARPin * FARSystemProxy::FindARPinByComponent(const USceneComponent * Component) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-319342"></a>

## FARSystemProxy::OnPinComponentToARPin

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 73 · function

```
bool FARSystemProxy::OnPinComponentToARPin(USceneComponent * ComponentToPin,UARPin * Pin)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-319343"></a>

## FARSystemProxy::OnLineTraceTrackedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 74 · function

```
TArray<FARTraceResult> FARSystemProxy::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

AST · строки 74–74

```
74 Возвращает TArray<FARTraceResult>()
```

<a id="sym-319344"></a>

## FARSystemProxy::OnLineTraceTrackedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 75 · function

```
TArray<FARTraceResult> FARSystemProxy::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

AST · строки 75–75

```
75 Возвращает TArray<FARTraceResult>()
```

<a id="sym-319345"></a>

## FARSystemProxy::GetARSessionRawPointer

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 76 · function

```
void * FARSystemProxy::GetARSessionRawPointer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 76–76

```
76 Возвращает nullptr
```

<a id="sym-319346"></a>

## FARSystemProxy::GetGameThreadARFrameRawPointer

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 77 · function

```
void * FARSystemProxy::GetGameThreadARFrameRawPointer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–77

```
77 Возвращает nullptr
```

<a id="sym-319347"></a>

## FARSystemProxy::AddReferencedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 81 · prototype

```
void FARSystemProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0319.md#sym-318767)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-319348"></a>

## FARSystemProxy::GetReferencerName

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 82 · function

```
FString FARSystemProxy::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FARSystemProxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает TEXT("FARSystemProxy")
```

<a id="sym-319349"></a>

## FARSystemProxy::SetSupportedVideoFormats

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 89 · prototype

```
void FARSystemProxy::SetSupportedVideoFormats(const TArray<FARVideoFormat> & InFormats)
```

[Разбор связанной реализации](symbols-0319.md#sym-318776)

Комментарий исходника

```
Methods called by the message handlers
```

<a id="sym-319350"></a>

## FARSystemProxy::SetSessionConfig

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 90 · prototype

```
void FARSystemProxy::SetSessionConfig(UARSessionConfig * InConfig)
```

[Разбор связанной реализации](symbols-0319.md#sym-318777)

<a id="sym-319351"></a>

## FARSystemProxy::AddTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 91 · prototype

```
void FARSystemProxy::AddTrackable(UARTrackedGeometry * Added)
```

[Разбор связанной реализации](symbols-0319.md#sym-318778)

<a id="sym-319352"></a>

## FARSystemProxy::GetTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 92 · prototype

```
UARTrackedGeometry * FARSystemProxy::GetTrackable(FGuid UniqueId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318779)

<a id="sym-319353"></a>

## FARSystemProxy::NotifyUpdated

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 93 · prototype

```
void FARSystemProxy::NotifyUpdated(UARTrackedGeometry * Updated)
```

[Разбор связанной реализации](symbols-0319.md#sym-318780)

<a id="sym-319354"></a>

## FARSystemProxy::RemoveTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 94 · prototype

```
void FARSystemProxy::RemoveTrackable(FGuid UniqueId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318781)

<a id="sym-319355"></a>

## FRemoteSessionARSystemChannel::FRemoteSessionARSystemChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 118 · prototype

```
UE_API FRemoteSessionARSystemChannel::FRemoteSessionARSystemChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318782)

<a id="sym-319356"></a>

## FRemoteSessionARSystemChannel::~FRemoteSessionARSystemChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 120 · prototype

```
UE_API FRemoteSessionARSystemChannel::~FRemoteSessionARSystemChannel()
```

[Разбор связанной реализации](symbols-0319.md#sym-318783)

<a id="sym-319357"></a>

## FRemoteSessionARSystemChannel::StaticType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 123 · function

```
const TCHAR * FRemoteSessionARSystemChannel::StaticType()
```

Возвращает результат TEXT с аргументами "FRemoteSessionARSystemChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает TEXT("FRemoteSessionARSystemChannel")
```

<a id="sym-319358"></a>

## FRemoteSessionARSystemChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 124 · function

```
const TCHAR * FRemoteSessionARSystemChannel::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает StaticType()
```

<a id="sym-319359"></a>

## FRemoteSessionARSystemChannel::ReceiveARInit

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 128 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveARInit(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318784)

Комментарий исходника

```
Message handlers
```

<a id="sym-319360"></a>

## FRemoteSessionARSystemChannel::ReceiveAddTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 129 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveAddTrackable(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318786)

<a id="sym-319361"></a>

## FRemoteSessionARSystemChannel::ReceiveUpdateTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 130 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveUpdateTrackable(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318788)

<a id="sym-319362"></a>

## FRemoteSessionARSystemChannel::ReceiveRemoveTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 131 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveRemoveTrackable(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318790)

<a id="sym-319363"></a>

## FRemoteSessionARSystemChannel::ReceiveARInit_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 134 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveARInit_GameThread(FString ConfigObjectPathName,TArray<FARVideoFormat> Formats)
```

[Разбор связанной реализации](symbols-0319.md#sym-318785)

Комментарий исходника

```
Game thead message handlers
```

<a id="sym-319364"></a>

## FRemoteSessionARSystemChannel::ReceiveAddTrackable_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 135 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveAddTrackable_GameThread(FString ClassPathName,TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> DataCopy)
```

[Разбор связанной реализации](symbols-0319.md#sym-318787)

<a id="sym-319365"></a>

## FRemoteSessionARSystemChannel::ReceiveUpdateTrackable_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 136 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveUpdateTrackable_GameThread(FGuid UniqueId,TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> DataCopy)
```

[Разбор связанной реализации](symbols-0319.md#sym-318789)

<a id="sym-319366"></a>

## FRemoteSessionARSystemChannel::ReceiveRemoveTrackable_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 137 · prototype

```
UE_API void FRemoteSessionARSystemChannel::ReceiveRemoveTrackable_GameThread(FGuid UniqueId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318791)

<a id="sym-319367"></a>

## FRemoteSessionARSystemChannel::SendAddedMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 140 · prototype

```
UE_API void FRemoteSessionARSystemChannel::SendAddedMessage(UARTrackedGeometry * Added)
```

[Разбор связанной реализации](symbols-0319.md#sym-318793)

Комментарий исходника

```
AR notification handlers that send the data to the listener
```

<a id="sym-319368"></a>

## FRemoteSessionARSystemChannel::SendUpdatedMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 141 · prototype

```
UE_API void FRemoteSessionARSystemChannel::SendUpdatedMessage(UARTrackedGeometry * Updated)
```

[Разбор связанной реализации](symbols-0319.md#sym-318794)

<a id="sym-319369"></a>

## FRemoteSessionARSystemChannel::SendRemovedMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 142 · prototype

```
UE_API void FRemoteSessionARSystemChannel::SendRemovedMessage(UARTrackedGeometry * Removed)
```

[Разбор связанной реализации](symbols-0319.md#sym-318795)

<a id="sym-319370"></a>

## FRemoteSessionARSystemChannel::SendARInitMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 145 · prototype

```
UE_API void FRemoteSessionARSystemChannel::SendARInitMessage()
```

[Разбор связанной реализации](symbols-0319.md#sym-318792)

Комментарий исходника

```
Sends the name of the config object we're using so it can be loaded on the remote. Also passes the video settings and supported session types
```

<a id="sym-319371"></a>

## FRemoteSessionARSystemChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionARSystemChannel.h, строка 166 · prototype

```
UE_API TSharedPtr<IRemoteSessionChannel> FRemoteSessionARSystemChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318796)

<a id="sym-319372"></a>

## IRemoteSessionChannel::IRemoteSessionChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 16 · function

```
IRemoteSessionChannel::IRemoteSessionChannel(ERemoteSessionChannelMode InRole,TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-319373"></a>

## IRemoteSessionChannel::~IRemoteSessionChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 18 · prototype

```
IRemoteSessionChannel::~IRemoteSessionChannel()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319374"></a>

## IRemoteSessionChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 20 · prototype

```
void IRemoteSessionChannel::Tick(const float InDeltaTime)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319375"></a>

## IRemoteSessionChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 22 · prototype

```
const TCHAR * IRemoteSessionChannel::GetType() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319376"></a>

## IRemoteSessionChannelFactoryWorker::~IRemoteSessionChannelFactoryWorker

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 28 · prototype

```
IRemoteSessionChannelFactoryWorker::~IRemoteSessionChannelFactoryWorker()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319377"></a>

## IRemoteSessionChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 29 · prototype

```
TSharedPtr<IRemoteSessionChannel> IRemoteSessionChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TBackChannelSharedPtr<IBackChannelConnection> InConnection) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319378"></a>

## FRemoteSessionChannelRegistry::Get

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 36 · function

```
FRemoteSessionChannelRegistry & FRemoteSessionChannelRegistry::Get()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FRemoteSessionChannelRegistry Instance;
39 Возвращает Instance
```

<a id="sym-319379"></a>

## FRemoteSessionChannelRegistry::RegisterChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 42 · prototype

```
UE_API void FRemoteSessionChannelRegistry::RegisterChannelFactory(const TCHAR * InChannelName,ERemoteSessionChannelMode InHostMode,TWeakPtr<IRemoteSessionChannelFactoryWorker> InFactory)
```

[Разбор связанной реализации](symbols-0319.md#sym-318797)

<a id="sym-319380"></a>

## FRemoteSessionChannelRegistry::RemoveChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 43 · prototype

```
UE_API void FRemoteSessionChannelRegistry::RemoveChannelFactory(TWeakPtr<IRemoteSessionChannelFactoryWorker> InFactory)
```

[Разбор связанной реализации](symbols-0319.md#sym-318798)

<a id="sym-319381"></a>

## FRemoteSessionChannelRegistry::CreateChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 45 · prototype

```
UE_API TSharedPtr<IRemoteSessionChannel> FRemoteSessionChannelRegistry::CreateChannel(const FStringView InChannelName,ERemoteSessionChannelMode InMode,TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318800)

<a id="sym-319382"></a>

## FRemoteSessionChannelRegistry::GetRegisteredFactories

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 46 · prototype

```
UE_API const TArray<FRemoteSessionChannelInfo> & FRemoteSessionChannelRegistry::GetRegisteredFactories() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318801)

<a id="sym-319383"></a>

## FRemoteSessionChannelRegistry::FRemoteSessionChannelRegistry

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionChannel.h, строка 50 · prototype

```
FRemoteSessionChannelRegistry::FRemoteSessionChannelRegistry()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319384"></a>

## IRemoteSessionImageProvider::~IRemoteSessionImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 24 · prototype

```
IRemoteSessionImageProvider::~IRemoteSessionImageProvider()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319385"></a>

## IRemoteSessionImageProvider::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 25 · prototype

```
void IRemoteSessionImageProvider::Tick(const float InDeltaTime)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319386"></a>

## FRemoteSessionImageChannel::FImageSender::FImageSender

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 79 · prototype

```
FRemoteSessionImageChannel::FImageSender::FImageSender(TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318806)

<a id="sym-319387"></a>

## FRemoteSessionImageChannel::FImageSender::SetCompressQuality

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 82 · prototype

```
void FRemoteSessionImageChannel::FImageSender::SetCompressQuality(int32 InQuality)
```

[Разбор связанной реализации](symbols-0319.md#sym-318807)

Комментарий исходника

```
Set the jpg compression quality
```

<a id="sym-319388"></a>

## FRemoteSessionImageChannel::FImageSender::SendRawImageToClients

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 85 · prototype

```
void FRemoteSessionImageChannel::FImageSender::SendRawImageToClients(int32 Width,int32 Height,const TArray<FColor> & ImageData,int32 BytesPerRow=0)
```

[Разбор связанной реализации](symbols-0319.md#sym-318808)

Комментарий исходника

```
Send an image to the connected clients
```

<a id="sym-319389"></a>

## FRemoteSessionImageChannel::FImageSender::SendRawImageToClients

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 88 · prototype

```
void FRemoteSessionImageChannel::FImageSender::SendRawImageToClients(int32 Width,int32 Height,const void * ImageData,int32 AllocatedImageDataSize,int32 BytesPerRow=0)
```

[Разбор связанной реализации](symbols-0319.md#sym-318809)

Комментарий исходника

```
Send an image to the connected clients
```

<a id="sym-319390"></a>

## FRemoteSessionImageChannel::FRemoteSessionImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 103 · prototype

```
UE_API FRemoteSessionImageChannel::FRemoteSessionImageChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318810)

<a id="sym-319391"></a>

## FRemoteSessionImageChannel::~FRemoteSessionImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 105 · prototype

```
UE_API FRemoteSessionImageChannel::~FRemoteSessionImageChannel()
```

[Разбор связанной реализации](symbols-0319.md#sym-318811)

<a id="sym-319392"></a>

## FRemoteSessionImageChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 108 · prototype

```
UE_API void FRemoteSessionImageChannel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318813)

Комментарий исходника

```
Tick this channel
```

<a id="sym-319393"></a>

## FRemoteSessionImageChannel::GetHostScreen

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 111 · prototype

```
UE_API UTexture2D * FRemoteSessionImageChannel::GetHostScreen() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318812)

Комментарий исходника

```
Get the client Texture2D to display
```

<a id="sym-319394"></a>

## FRemoteSessionImageChannel::SetImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 114 · prototype

```
UE_API void FRemoteSessionImageChannel::SetImageProvider(TSharedPtr<IRemoteSessionImageProvider> ImageProvider)
```

[Разбор связанной реализации](symbols-0319.md#sym-318815)

Комментарий исходника

```
Set the ImageProvider that will produce the images that will be sent to the client
```

<a id="sym-319395"></a>

## FRemoteSessionImageChannel::SetFramebufferAsImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 117 · prototype

```
UE_API void FRemoteSessionImageChannel::SetFramebufferAsImageProvider()
```

[Разбор связанной реализации](symbols-0319.md#sym-318816)

Комментарий исходника

```
Sets up an image provider that mirrors the games framebuffer. WIll be the default if no ImageProvider is set.
```

<a id="sym-319396"></a>

## FRemoteSessionImageChannel::SetCompressQuality

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 120 · prototype

```
UE_API void FRemoteSessionImageChannel::SetCompressQuality(int32 InQuality)
```

[Разбор связанной реализации](symbols-0319.md#sym-318817)

Комментарий исходника

```
Set the jpg compression quality
```

<a id="sym-319397"></a>

## FRemoteSessionImageChannel::GetImageSender

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 123 · function

```
TSharedPtr<FRemoteSessionImageChannel::FImageSender,ESPMode::ThreadSafe> FRemoteSessionImageChannel::GetImageSender()
```

AST · строки 123–123

```
123 Возвращает ImageSender
```

<a id="sym-319398"></a>

## FRemoteSessionImageChannel::StaticType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 126 · function

```
const TCHAR * FRemoteSessionImageChannel::StaticType()
```

Возвращает результат TEXT с аргументами "FRemoteSessionImageChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает TEXT("FRemoteSessionImageChannel")
```

<a id="sym-319399"></a>

## FRemoteSessionImageChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 127 · function

```
const TCHAR * FRemoteSessionImageChannel::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает StaticType()
```

<a id="sym-319400"></a>

## FRemoteSessionImageChannel::ReceiveHostImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 142 · prototype

```
UE_API void FRemoteSessionImageChannel::ReceiveHostImage(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318818)

Комментарий исходника

```
Bound to receive incoming images
```

<a id="sym-319401"></a>

## FRemoteSessionImageChannel::CreateTexture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 145 · prototype

```
UE_API void FRemoteSessionImageChannel::CreateTexture(const int32 InSlot,const int32 InWidth,const int32 InHeight)
```

[Разбор связанной реализации](symbols-0319.md#sym-318820)

Комментарий исходника

```
Creates a texture to receive images into
```

<a id="sym-319402"></a>

## FRemoteSessionImageChannel::ProcessIncomingTextures

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 178 · prototype

```
UE_API void FRemoteSessionImageChannel::ProcessIncomingTextures()
```

[Разбор связанной реализации](symbols-0319.md#sym-318819)

Комментарий исходника

```
Decode the incoming images on a dedicated thread
```

<a id="sym-319403"></a>

## FRemoteSessionImageChannel::Run

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 183 · prototype

```
UE_API uint32 FRemoteSessionImageChannel::Run()
```

[Разбор связанной реализации](symbols-0319.md#sym-318823)

Комментарий исходника

```
Background thread for decoding incoming images
```

<a id="sym-319404"></a>

## FRemoteSessionImageChannel::StartBackgroundThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 184 · prototype

```
UE_API void FRemoteSessionImageChannel::StartBackgroundThread()
```

[Разбор связанной реализации](symbols-0319.md#sym-318821)

<a id="sym-319405"></a>

## FRemoteSessionImageChannel::ExitBackgroundThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionImageChannel.h, строка 185 · prototype

```
UE_API void FRemoteSessionImageChannel::ExitBackgroundThread()
```

[Разбор связанной реализации](symbols-0319.md#sym-318822)

<a id="sym-319406"></a>

## FRemoteSessionInputChannel::FRemoteSessionInputChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 21 · prototype

```
UE_API FRemoteSessionInputChannel::FRemoteSessionInputChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318826)

<a id="sym-319407"></a>

## FRemoteSessionInputChannel::~FRemoteSessionInputChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 23 · prototype

```
UE_API FRemoteSessionInputChannel::~FRemoteSessionInputChannel()
```

[Разбор связанной реализации](symbols-0319.md#sym-318827)

<a id="sym-319408"></a>

## FRemoteSessionInputChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 25 · prototype

```
UE_API void FRemoteSessionInputChannel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318832)

<a id="sym-319409"></a>

## FRemoteSessionInputChannel::RecordMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 27 · prototype

```
UE_API void FRemoteSessionInputChannel::RecordMessage(const TCHAR * MsgName,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-0319.md#sym-318833)

<a id="sym-319410"></a>

## FRemoteSessionInputChannel::OnRemoteMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 29 · prototype

```
UE_API void FRemoteSessionInputChannel::OnRemoteMessage(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318834)

<a id="sym-319411"></a>

## FRemoteSessionInputChannel::SetPlaybackWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 31 · prototype

```
UE_API void FRemoteSessionInputChannel::SetPlaybackWindow(TWeakPtr<SWindow> InWindow,TWeakPtr<FSceneViewport> InViewport)
```

[Разбор связанной реализации](symbols-0319.md#sym-318828)

<a id="sym-319412"></a>

## FRemoteSessionInputChannel::SetInputRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 33 · prototype

```
UE_API void FRemoteSessionInputChannel::SetInputRect(const FVector2D & TopLeft,const FVector2D & Extents)
```

[Разбор связанной реализации](symbols-0319.md#sym-318831)

<a id="sym-319413"></a>

## FRemoteSessionInputChannel::TryRouteTouchMessageToWidget

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 35 · prototype

```
UE_API void FRemoteSessionInputChannel::TryRouteTouchMessageToWidget(bool bRouteMessageToWidget)
```

[Разбор связанной реализации](symbols-0319.md#sym-318829)

<a id="sym-319414"></a>

## FRemoteSessionInputChannel::GetOnRouteTouchDownToWidgetFailedDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 42 · prototype

```
UE_API FOnRouteTouchDownToWidgetFailedDelegate * FRemoteSessionInputChannel::GetOnRouteTouchDownToWidgetFailedDelegate()
```

[Разбор связанной реализации](symbols-0319.md#sym-318830)

Комментарий исходника

```
Delegate that fires when routing a touch message to the widget did not work.
@note Only useful during playback.
@return Null when recording, Pointer to delegate during playback.
```

<a id="sym-319415"></a>

## FRemoteSessionInputChannel::StaticType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 44 · function

```
const TCHAR * FRemoteSessionInputChannel::StaticType()
```

Возвращает результат TEXT с аргументами "FRemoteSessionInputChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает TEXT("FRemoteSessionInputChannel")
```

<a id="sym-319416"></a>

## FRemoteSessionInputChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionInputChannel.h, строка 45 · function

```
const TCHAR * FRemoteSessionInputChannel::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает StaticType()
```

<a id="sym-319417"></a>

## FRemoteSessionLiveLinkChannel::FRemoteSessionLiveLinkChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 20 · prototype

```
UE_API FRemoteSessionLiveLinkChannel::FRemoteSessionLiveLinkChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318837)

<a id="sym-319418"></a>

## FRemoteSessionLiveLinkChannel::~FRemoteSessionLiveLinkChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 22 · prototype

```
UE_API FRemoteSessionLiveLinkChannel::~FRemoteSessionLiveLinkChannel()
```

[Разбор связанной реализации](symbols-0319.md#sym-318838)

<a id="sym-319419"></a>

## FRemoteSessionLiveLinkChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 24 · prototype

```
UE_API void FRemoteSessionLiveLinkChannel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318839)

<a id="sym-319420"></a>

## FRemoteSessionLiveLinkChannel::SendLiveLinkHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 27 · prototype

```
UE_API void FRemoteSessionLiveLinkChannel::SendLiveLinkHello(const FStringView InSubjectName)
```

[Разбор связанной реализации](symbols-0319.md#sym-318840)

Комментарий исходника

```
Sends the current location and rotation for the XRTracking system to the remote
```

<a id="sym-319421"></a>

## FRemoteSessionLiveLinkChannel::StaticType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 30 · function

```
const TCHAR * FRemoteSessionLiveLinkChannel::StaticType()
```

Возвращает результат TEXT с аргументами "FRemoteSessionLiveLinkChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FRemoteSessionLiveLinkChannel")
```

<a id="sym-319422"></a>

## FRemoteSessionLiveLinkChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 31 · function

```
const TCHAR * FRemoteSessionLiveLinkChannel::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает StaticType()
```

<a id="sym-319423"></a>

## FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionLiveLinkChannel.h, строка 38 · prototype

```
UE_API void FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318841)

Комментарий исходника

```
Handles data coming from the client
```

<a id="sym-319424"></a>

## FXRTrackingProxy::FXRTrackingProxy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 21 · function

```
FXRTrackingProxy::FXRTrackingProxy(IARSystemSupport * InARSystemSupport)
```

AST · строки 21–23

```
22 Инициализирует — : FXRTrackingSystemBase(InARSystemSupport)
23 Пустое тело функции.
```

<a id="sym-319425"></a>

## FXRTrackingProxy::IsTracking

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 25 · function

```
bool FXRTrackingProxy::IsTracking(int32 DeviceId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-319426"></a>

## FXRTrackingProxy::DoesSupportPositionalTracking

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 26 · function

```
bool FXRTrackingProxy::DoesSupportPositionalTracking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-319427"></a>

## FXRTrackingProxy::IsHeadTrackingAllowed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 27 · function

```
bool FXRTrackingProxy::IsHeadTrackingAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-319428"></a>

## FXRTrackingProxy::ResetOrientationAndPosition

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 28 · function

```
void FXRTrackingProxy::ResetOrientationAndPosition(float Yaw=0.f)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-319429"></a>

## FXRTrackingProxy::GetWorldToMetersScale

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 29 · function

```
float FXRTrackingProxy::GetWorldToMetersScale() const
```

AST · строки 29–29

```
29 Возвращает 100.f
```

<a id="sym-319430"></a>

## FXRTrackingProxy::EnumerateTrackedDevices

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 31 · prototype

```
UE_API bool FXRTrackingProxy::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

[Разбор связанной реализации](symbols-0319.md#sym-318845)

<a id="sym-319431"></a>

## FXRTrackingProxy::GetCurrentPose

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 32 · prototype

```
UE_API bool FXRTrackingProxy::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

[Разбор связанной реализации](symbols-0319.md#sym-318846)

<a id="sym-319432"></a>

## FXRTrackingProxy::GetSystemName

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 33 · prototype

```
UE_API FName FXRTrackingProxy::GetSystemName() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318847)

<a id="sym-319433"></a>

## FXRTrackingProxy::GetXRSystemFlags

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 34 · function

```
int32 FXRTrackingProxy::GetXRSystemFlags() const
```

AST · строки 34–34

```
34 Возвращает 0
```

<a id="sym-319434"></a>

## FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 42 · prototype

```
UE_API FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318848)

<a id="sym-319435"></a>

## FRemoteSessionXRTrackingChannel::~FRemoteSessionXRTrackingChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 44 · prototype

```
UE_API FRemoteSessionXRTrackingChannel::~FRemoteSessionXRTrackingChannel()
```

[Разбор связанной реализации](symbols-0319.md#sym-318850)

<a id="sym-319436"></a>

## FRemoteSessionXRTrackingChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 46 · prototype

```
UE_API void FRemoteSessionXRTrackingChannel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318852)

<a id="sym-319437"></a>

## FRemoteSessionXRTrackingChannel::SendXRTracking

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 49 · prototype

```
UE_API void FRemoteSessionXRTrackingChannel::SendXRTracking()
```

[Разбор связанной реализации](symbols-0319.md#sym-318853)

Комментарий исходника

```
Sends the current location and rotation for the XRTracking system to the remote
```

<a id="sym-319438"></a>

## FRemoteSessionXRTrackingChannel::ReceiveXRTracking

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 52 · prototype

```
UE_API void FRemoteSessionXRTrackingChannel::ReceiveXRTracking(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0319.md#sym-318854)

Комментарий исходника

```
Handles data coming from the client
```

<a id="sym-319439"></a>

## FRemoteSessionXRTrackingChannel::StaticType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 55 · function

```
const TCHAR * FRemoteSessionXRTrackingChannel::StaticType()
```

Возвращает результат TEXT с аргументами "FRemoteSessionXRTrackingChannel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("FRemoteSessionXRTrackingChannel")
```

<a id="sym-319440"></a>

## FRemoteSessionXRTrackingChannel::GetType

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 56 · function

```
const TCHAR * FRemoteSessionXRTrackingChannel::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает StaticType()
```

<a id="sym-319441"></a>

## FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 61 · prototype

```
UE_API FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection,IARSystemSupport * ARSystemSupport)
```

[Разбор связанной реализации](symbols-0319.md#sym-318849)

Комментарий исходника

```
Only to be called by child classes
```

<a id="sym-319442"></a>

## FRemoteSessionXRTrackingChannel::Init

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/Channels/RemoteSessionXRTrackingChannel.h, строка 79 · prototype

```
UE_API void FRemoteSessionXRTrackingChannel::Init()
```

[Разбор связанной реализации](symbols-0319.md#sym-318851)

Комментарий исходника

```
Used to finish construction of the class. Should be called from within the ctors
```

<a id="sym-319443"></a>

## IRemoteSessionRole::~IRemoteSessionRole

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 14 · prototype

```
IRemoteSessionRole::~IRemoteSessionRole()
```

Реализация для этой записи пока не установлена.

<a id="sym-319444"></a>

## IRemoteSessionRole::IsConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 16 · prototype

```
bool IRemoteSessionRole::IsConnected() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319445"></a>

## IRemoteSessionRole::HasError

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 18 · prototype

```
bool IRemoteSessionRole::HasError() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319446"></a>

## IRemoteSessionRole::GetErrorMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 20 · prototype

```
FString IRemoteSessionRole::GetErrorMessage() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319447"></a>

## IRemoteSessionRole::IsLegacyConnection

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 23 · prototype

```
bool IRemoteSessionRole::IsLegacyConnection() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319448"></a>

## IRemoteSessionRole::GetRemoteVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 26 · prototype

```
FString IRemoteSessionRole::GetRemoteVersion() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319449"></a>

## IRemoteSessionRole::IsUsingPixelStreaming

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 29 · prototype

```
bool IRemoteSessionRole::IsUsingPixelStreaming() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319450"></a>

## IRemoteSessionRole::GetRemotePixelStreamingVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 32 · prototype

```
FString IRemoteSessionRole::GetRemotePixelStreamingVersion() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319451"></a>

## IRemoteSessionRole::GetRemoteBuildInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 35 · prototype

```
FString IRemoteSessionRole::GetRemoteBuildInfo() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319452"></a>

## IRemoteSessionRole::RegisterConnectionChangeDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 39 · prototype

```
FDelegateHandle IRemoteSessionRole::RegisterConnectionChangeDelegate(FOnRemoteSessionConnectionChange::FDelegate InDelegate)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319453"></a>

## IRemoteSessionRole::RegisterChannelListDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 42 · prototype

```
FDelegateHandle IRemoteSessionRole::RegisterChannelListDelegate(FOnRemoteSessionReceiveChannelList::FDelegate InDelegate)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319454"></a>

## IRemoteSessionRole::RegisterChannelChangeDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 45 · prototype

```
FDelegateHandle IRemoteSessionRole::RegisterChannelChangeDelegate(FOnRemoteSessionChannelChange::FDelegate InDelegate)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319455"></a>

## IRemoteSessionRole::RegisterHelloRouteMessageDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 47 · prototype

```
void IRemoteSessionRole::RegisterHelloRouteMessageDelegate(FBackChannelRouteDelegate::FDelegate InDelegate)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319456"></a>

## IRemoteSessionRole::RemoveAllDelegates

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 50 · prototype

```
void IRemoteSessionRole::RemoveAllDelegates(FDelegateUserObject UserObject)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319457"></a>

## IRemoteSessionRole::GetChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 52 · prototype

```
TSharedPtr<IRemoteSessionChannel> IRemoteSessionRole::GetChannel(const TCHAR * Type)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319458"></a>

## IRemoteSessionRole::GetChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 55 · function

```
TSharedPtr<T> IRemoteSessionRole::GetChannel()
```

AST · строки 55–65

```
57 Объявляет — TSharedPtr<IRemoteSessionChannel> Channel = GetChannel(T::StaticType());
59 Если (Channel.IsValid())
61   Возвращает StaticCastSharedPtr<T>(Channel)
64 Возвращает TSharedPtr<T>()
```

<a id="sym-319459"></a>

## IRemoteSessionRole::OpenChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 67 · prototype

```
bool IRemoteSessionRole::OpenChannel(const FRemoteSessionChannelInfo & Info)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319460"></a>

## IRemoteSessionUnmanagedRole::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 74 · prototype

```
void IRemoteSessionUnmanagedRole::Tick(float DeltaTime)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319461"></a>

## IRemoteSessionUnmanagedRole::Close

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/IRemoteSessionRole.h, строка 75 · prototype

```
void IRemoteSessionUnmanagedRole::Close(const FString & InReason)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319462"></a>

## FRemoteSessionFrameBufferImageProvider::FRemoteSessionFrameBufferImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 23 · prototype

```
UE_API FRemoteSessionFrameBufferImageProvider::FRemoteSessionFrameBufferImageProvider(TSharedPtr<FRemoteSessionImageChannel::FImageSender,ESPMode::ThreadSafe> ImageSender)
```

[Разбор связанной реализации](symbols-0319.md#sym-318856)

<a id="sym-319463"></a>

## FRemoteSessionFrameBufferImageProvider::~FRemoteSessionFrameBufferImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 24 · prototype

```
UE_API FRemoteSessionFrameBufferImageProvider::~FRemoteSessionFrameBufferImageProvider()
```

[Разбор связанной реализации](symbols-0319.md#sym-318857)

<a id="sym-319464"></a>

## FRemoteSessionFrameBufferImageProvider::SetCaptureViewport

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 27 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::SetCaptureViewport(TSharedRef<FSceneViewport> Viewport)
```

[Разбор связанной реализации](symbols-0319.md#sym-318860)

Комментарий исходника

```
Specifies which viewport to capture
```

<a id="sym-319465"></a>

## FRemoteSessionFrameBufferImageProvider::SetCaptureFrameRate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 30 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::SetCaptureFrameRate(int32 InFramerate)
```

[Разбор связанной реализации](symbols-0319.md#sym-318859)

Комментарий исходника

```
Specifies the framerate at
```

<a id="sym-319466"></a>

## FRemoteSessionFrameBufferImageProvider::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 33 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318863)

Комментарий исходника

```
Tick this channel
```

<a id="sym-319467"></a>

## FRemoteSessionFrameBufferImageProvider::OnViewportResized

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 36 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::OnViewportResized(FVector2D NewSize)
```

[Разбор связанной реализации](symbols-0319.md#sym-318865)

Комментарий исходника

```
Signals that the viewport was resized
```

<a id="sym-319468"></a>

## FRemoteSessionFrameBufferImageProvider::ReleaseFrameGrabber

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 41 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::ReleaseFrameGrabber()
```

[Разбор связанной реализации](symbols-0319.md#sym-318858)

Комментарий исходника

```
Release the FrameGrabber
```

<a id="sym-319469"></a>

## FRemoteSessionFrameBufferImageProvider::OnWindowClosedEvent

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 44 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::OnWindowClosedEvent(const TSharedRef<SWindow> &)
```

[Разбор связанной реализации](symbols-0319.md#sym-318861)

Комментарий исходника

```
When the window is destroyed
```

<a id="sym-319470"></a>

## FRemoteSessionFrameBufferImageProvider::CreateFrameGrabber

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionFrameBufferImageProvider.h, строка 47 · prototype

```
UE_API void FRemoteSessionFrameBufferImageProvider::CreateFrameGrabber(TSharedRef<FSceneViewport> Viewport)
```

[Разбор связанной реализации](symbols-0319.md#sym-318862)

Комментарий исходника

```
Safely create the frame grabber
```

<a id="sym-319471"></a>

## URemoteSessionMediaOutput::GetRequestedSize

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 19 · function

```
FIntPoint URemoteSessionMediaOutput::GetRequestedSize() const
```

AST · строки 19–19

```
19 Возвращает UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-319472"></a>

## URemoteSessionMediaOutput::GetRequestedPixelFormat

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 20 · function

```
EPixelFormat URemoteSessionMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 20–20

```
20 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-319473"></a>

## URemoteSessionMediaOutput::GetConversionOperation

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 21 · function

```
EMediaCaptureConversionOperation URemoteSessionMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 21–21

```
21 Возвращает EMediaCaptureConversionOperation::SET_ALPHA_ONE
```

<a id="sym-319474"></a>

## URemoteSessionMediaOutput::CreateMediaCaptureImpl

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 23 · prototype

```
UE_API UMediaCapture * URemoteSessionMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0319.md#sym-318866)

<a id="sym-319475"></a>

## URemoteSessionMediaOutput::SetImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 28 · prototype

```
UE_API void URemoteSessionMediaOutput::SetImageChannel(TWeakPtr<FRemoteSessionImageChannel> ImageChannel)
```

[Разбор связанной реализации](symbols-0319.md#sym-318867)

<a id="sym-319476"></a>

## URemoteSessionMediaOutput::GetImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 29 · function

```
TWeakPtr<FRemoteSessionImageChannel> URemoteSessionMediaOutput::GetImageChannel() const
```

AST · строки 29–29

```
29 Возвращает ImageChannel
```

<a id="sym-319477"></a>

## URemoteSessionMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 45 · prototype

```
UE_API void URemoteSessionMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int BytesPerRow)
```

Комментарий исходника

```
~ Begin UMediaCapture interface
```

<a id="sym-319478"></a>

## URemoteSessionMediaCapture::InitializeCapture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 46 · prototype

```
UE_API bool URemoteSessionMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0319.md#sym-318869)

<a id="sym-319479"></a>

## URemoteSessionMediaCapture::CacheValues

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/ImageProviders/RemoteSessionMediaOutput.h, строка 51 · prototype

```
UE_API void URemoteSessionMediaCapture::CacheValues()
```

[Разбор связанной реализации](symbols-0319.md#sym-318870)

<a id="sym-319480"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteSession,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-319481"></a>

## IRemoteSessionModule::StartupModule

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 27 · prototype

```
void IRemoteSessionModule::StartupModule()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319482"></a>

## IRemoteSessionModule::ShutdownModule

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 28 · prototype

```
void IRemoteSessionModule::ShutdownModule()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319483"></a>

## IRemoteSessionModule::AddChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 41 · prototype

```
void IRemoteSessionModule::AddChannelFactory(const FStringView InChannelName,ERemoteSessionChannelMode InHostMode,TWeakPtr<IRemoteSessionChannelFactoryWorker> Worker)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319484"></a>

## IRemoteSessionModule::RemoveChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 44 · prototype

```
void IRemoteSessionModule::RemoveChannelFactory(TWeakPtr<IRemoteSessionChannelFactoryWorker> Worker)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319485"></a>

## IRemoteSessionModule::CreateClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 51 · prototype

```
TSharedPtr<IRemoteSessionRole> IRemoteSessionModule::CreateClient(const TCHAR * RemoteAddress)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319486"></a>

## IRemoteSessionModule::StopClient

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 54 · prototype

```
void IRemoteSessionModule::StopClient(TSharedPtr<IRemoteSessionRole> Client,const FString & InReason)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319487"></a>

## IRemoteSessionModule::GetLocalVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 56 · prototype

```
UE_API FString IRemoteSessionModule::GetLocalVersion()
```

[Разбор связанной реализации](symbols-0320.md#sym-319142)

<a id="sym-319488"></a>

## IRemoteSessionModule::GetLastSupportedVersion

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 58 · prototype

```
UE_API FString IRemoteSessionModule::GetLastSupportedVersion()
```

[Разбор связанной реализации](symbols-0320.md#sym-319143)

<a id="sym-319489"></a>

## IRemoteSessionModule::SetClientBuildInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 61 · prototype

```
UE_API void IRemoteSessionModule::SetClientBuildInfo(const FString & BuildInfo)
```

[Разбор связанной реализации](symbols-0320.md#sym-319144)

Комментарий исходника

```
Opaque build identifier sent in the Hello handshake; surfaced to the peer as "BuildInfo".
```

<a id="sym-319490"></a>

## IRemoteSessionModule::GetClientBuildInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 63 · prototype

```
UE_API FString IRemoteSessionModule::GetClientBuildInfo()
```

[Разбор связанной реализации](symbols-0320.md#sym-319145)

<a id="sym-319491"></a>

## IRemoteSessionModule::SetAnalyticsProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 66 · prototype

```
UE_API void IRemoteSessionModule::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> Provider)
```

[Разбор связанной реализации](symbols-0320.md#sym-319146)

Комментарий исходника

```
Analytics provider for RemoteSession events; falls back to FEngineAnalytics when unset.
```

<a id="sym-319492"></a>

## IRemoteSessionModule::InitHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 72 · prototype

```
void IRemoteSessionModule::InitHost(const int16 Port=0)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319493"></a>

## IRemoteSessionModule::IsHostRunning

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 75 · prototype

```
bool IRemoteSessionModule::IsHostRunning() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319494"></a>

## IRemoteSessionModule::IsHostConnected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 78 · prototype

```
bool IRemoteSessionModule::IsHostConnected() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319495"></a>

## IRemoteSessionModule::StopHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 81 · prototype

```
void IRemoteSessionModule::StopHost(const FString & InReason)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319496"></a>

## IRemoteSessionModule::GetHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 84 · prototype

```
TSharedPtr<IRemoteSessionRole> IRemoteSessionModule::GetHost() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319497"></a>

## IRemoteSessionModule::CreateHost

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 87 · prototype

```
TSharedPtr<IRemoteSessionUnmanagedRole> IRemoteSessionModule::CreateHost(TArray<FRemoteSessionChannelInfo> SupportedChannels,int32 Port) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319498"></a>

## IRemoteSessionModule::SetHostAnalyticsEventName

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 90 · prototype

```
void IRemoteSessionModule::SetHostAnalyticsEventName(const FString & EventName)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319499"></a>

## IRemoteSessionModule::SetHostAnalyticsEventMode

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSession.h, строка 93 · prototype

```
void IRemoteSessionModule::SetHostAnalyticsEventMode(EAnalyticsRecordEventMode Mode)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319500"></a>

## FRemoteSessionChannelInfo::FRemoteSessionChannelInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 46 · prototype

```
FRemoteSessionChannelInfo::FRemoteSessionChannelInfo()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319501"></a>

## FRemoteSessionChannelInfo::FRemoteSessionChannelInfo

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 47 · function

```
FRemoteSessionChannelInfo::FRemoteSessionChannelInfo(FString InType,ERemoteSessionChannelMode InMode)
```

AST · строки 47–49

```
48 Инициализирует — : Type(InType), Mode(InMode)
49 Пустое тело функции.
```

<a id="sym-319502"></a>

## LexToString

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 53 · prototype

```
const TCHAR * LexToString(ERemoteSessionChannelMode InMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-319503"></a>

## LexFromString

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 54 · prototype

```
void LexFromString(ERemoteSessionChannelMode & Value,const TCHAR * String)
```

Реализация для этой записи пока не установлена.

<a id="sym-319504"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 56 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRemoteSessionConnectionChange,IRemoteSessionRole *,ERemoteSessionConnectionChange)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteSessionConnectionChange,IRemoteSessionRole *,ERemoteSessionConnectionChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-319505"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 57 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnRemoteSessionChannelChange,IRemoteSessionRole *,TWeakPtr<IRemoteSessionChannel>,ERemoteSessionChannelChange)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteSessionChannelChange,IRemoteSessionRole *,TWeakPtr<IRemoteSessionChannel>,ERemoteSessionChannelChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-319506"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/RemoteSession/Source/RemoteSession/Public/RemoteSessionTypes.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRemoteSessionReceiveChannelList,IRemoteSessionRole *,TArrayView<FRemoteSessionChannelInfo>)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteSessionReceiveChannelList,IRemoteSessionRole *,TArrayView<FRemoteSessionChannelInfo>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-319507"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorModule.cpp, строка 12 · prototype

```
LLM_DEFINE_TAG(RemoteSession_RemoteSessionEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-319508"></a>

## FRemoteSessionEditorModule::StartupModule

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorModule.cpp, строка 18 · function

```
void FRemoteSessionEditorModule::StartupModule()
```

AST · строки 18–34

```
20 Вызывает LLM_SCOPE_BYTAG(RemoteSession_RemoteSessionEditor)
22 Вызывает FRemoteSessionEditorStyle::Register()
25 Объявляет — constexpr bool bSortChildren = true;
26 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
27 Объявляет — TSharedRef<FWorkspaceItem> MenuGroup = MenuStructure.GetLevelEditorVirtualProductionCategory()->AddGroup( LOCTEXT("WorkspaceMenu_VirtualProductionCategory", "VirtualProduction"), FSlateIcon(), bSortChildren);
32 Вызывает SRemoteSessionStream::RegisterNomadTabSpawner(MenuGroup)
```

<a id="sym-319509"></a>

## FRemoteSessionEditorModule::ShutdownModule

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorModule.cpp, строка 36 · function

```
void FRemoteSessionEditorModule::ShutdownModule()
```

AST · строки 36–45

```
38 Вызывает LLM_SCOPE_BYTAG(RemoteSession_RemoteSessionEditor)
40 Если (!IsEngineExitRequested() && UObjectInitialized())
42   Вызывает FRemoteSessionEditorStyle::Unregister()
43   Вызывает SRemoteSessionStream::UnregisterNomadTabSpawner()
```

<a id="sym-319510"></a>

## FRemoteSessionEditorStyle::Register

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.cpp, строка 26 · function

```
void FRemoteSessionEditorStyle::Register()
```

AST · строки 26–40

```
28 Записывает в RemoteSessionStyle::StyleInstance значение MakeUnique<FSlateStyleSet>(RemoteSessionStyle::NAME_StyleName)
29 Вызывает RemoteSessionStyle::StyleInstance->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
30 Вызывает RemoteSessionStyle::StyleInstance->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/RemoteSession/Content/Editor/Icons/"))
33 Вызывает RemoteSessionStyle::StyleInstance->Set("RemoteSessionStream", new IMAGE_BRUSH_SVG("RemoteSessionStream", RemoteSessionStyle::Icon16x16))
34 Вызывает RemoteSessionStyle::StyleInstance->Set("TabIcons.RemoteSession.Small", new IMAGE_BRUSH("RemoteSession_Stream_16x", RemoteSessionStyle::Icon16x16))
35 Вызывает RemoteSessionStyle::StyleInstance->Set("RemoteSessionStream.Stream", new IMAGE_BRUSH("RemoteSession_Stream_40x", RemoteSessionStyle::Icon40x40))
36 Вызывает RemoteSessionStyle::StyleInstance->Set("RemoteSessionStream.Stop", new IMAGE_BRUSH("RemoteSession_Stop_40x", RemoteSessionStyle::Icon40x40))
37 Вызывает RemoteSessionStyle::StyleInstance->Set("RemoteSessionStream.Settings", new IMAGE_BRUSH("RemoteSession_Settings_40x", RemoteSessionStyle::Icon40x40))
39 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*RemoteSessionStyle::StyleInstance.Get())
```

<a id="sym-319511"></a>

## FRemoteSessionEditorStyle::Unregister

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.cpp, строка 42 · function

```
void FRemoteSessionEditorStyle::Unregister()
```

AST · строки 42–46

```
44 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*RemoteSessionStyle::StyleInstance.Get())
45 Вызывает RemoteSessionStyle::StyleInstance.Reset()
```

<a id="sym-319512"></a>

## FRemoteSessionEditorStyle::GetStyleSetName

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.cpp, строка 48 · function

```
FName FRemoteSessionEditorStyle::GetStyleSetName()
```

AST · строки 48–51

```
50 Возвращает RemoteSessionStyle::NAME_StyleName
```

<a id="sym-319513"></a>

## FRemoteSessionEditorStyle::Get

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.cpp, строка 53 · function

```
const ISlateStyle & FRemoteSessionEditorStyle::Get()
```

Границы Ctags · строки 53–57

```
55 Вызывает check(RemoteSessionStyle::StyleInstance.IsValid())
56 Возвращает *RemoteSessionStyle::StyleInstance.Get()
```

<a id="sym-319514"></a>

## FRemoteSessionEditorStyle::Register

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.h, строка 16 · prototype

```
void FRemoteSessionEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0320.md#sym-319510)

<a id="sym-319515"></a>

## FRemoteSessionEditorStyle::Unregister

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.h, строка 17 · prototype

```
void FRemoteSessionEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0320.md#sym-319511)

<a id="sym-319516"></a>

## FRemoteSessionEditorStyle::GetStyleSetName

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.h, строка 19 · prototype

```
FName FRemoteSessionEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0320.md#sym-319512)

<a id="sym-319517"></a>

## FRemoteSessionEditorStyle::Get

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/RemoteSessionEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FRemoteSessionEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0320.md#sym-319513)

<a id="sym-319518"></a>

## RemoteSessionStream::CreateMediaFrameworkCaptureCameraViewportTab

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 47 · function

```
TSharedRef<SDockTab> RemoteSessionStream::CreateMediaFrameworkCaptureCameraViewportTab(const FSpawnTabArgs & Args)
```

AST · строки 47–54

```
49 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SRemoteSessionStream) ]
```

<a id="sym-319519"></a>

## URemoteSessionStreamWidgetUserData::URemoteSessionStreamWidgetUserData

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 58 · function

```
URemoteSessionStreamWidgetUserData::URemoteSessionStreamWidgetUserData()
```

AST · строки 58–62

```
59 Инициализирует — : Size(1280, 720) , Port(IRemoteSessionModule::kDefaultPort)
61 Пустое тело функции.
```

<a id="sym-319520"></a>

## SRemoteSessionStream::RegisterNomadTabSpawner

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 68 · function

```
void SRemoteSessionStream::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 68–92

```
70 Объявляет — auto RegisterTabSpawner = [InWorkspaceItem]() { LLM_SCOPE_BYNAME(TEXT("RemoteSession/RemoteSessionStream")); FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(RemoteSessionStream::LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(RemoteSessionStream::RemoteSessionStreamApp, FOnSpawnTab::CreateStatic(&RemoteSessionStream::CreateMediaFrameworkCaptureCameraViewportTab)) .SetDisplayName(LOCTEXT("TabTitle", "Remote Session Stream")) .SetTooltipText(LOCTEXT("TooltipText", "Stream a particular UMG to a Remote Session app.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FRemoteSessionEditorStyle::GetStyleSetName(), "RemoteSessionStream")); };
83 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
84 Если (LevelEditorModule.GetLevelEditorTabManager())
86   Вызывает RegisterTabSpawner()
88 Иначе
90   Записывает в RemoteSessionStream::LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-319521"></a>

## SRemoteSessionStream::RegisterNomadTabSpawner::__anon4d3e35680102

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 71 · function

```
SRemoteSessionStream::RegisterNomadTabSpawner::__anon4d3e35680102()
```

Лямбда AST · строки 71–81

```
70 Захват лямбды — [InWorkspaceItem]
72 Вызывает LLM_SCOPE_BYNAME(TEXT("RemoteSession/RemoteSessionStream"))
73 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(RemoteSessionStream::LevelEditorModuleName);
74 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
76 Вызывает LevelEditorTabManager->RegisterTabSpawner(RemoteSessionStream::RemoteSessionStreamApp, FOnSpawnTab::CreateStatic(&RemoteSessionStream::CreateMediaFrameworkCaptureCameraViewportTab)) .SetDisplayName(LOCTEXT("TabTitle", "Remote Session Stream")) .SetTooltipText(LOCTEXT("TooltipText", "Stream a particular UMG to a Remote Session app.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FRemoteSessionEditorStyle::GetStyleSetName(), "RemoteSessionStream"))
```

<a id="sym-319522"></a>

## SRemoteSessionStream::UnregisterNomadTabSpawner

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 94 · function

```
void SRemoteSessionStream::UnregisterNomadTabSpawner()
```

AST · строки 94–111

```
96 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded(RemoteSessionStream::LevelEditorModuleName))
98   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(RemoteSessionStream::LevelEditorModuleName);
99   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
100   Если (LevelEditorModule)
102     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
103     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(RemoteSessionStream::LevelEditorTabManagerChangedHandle)
106   Если (LevelEditorTabManager.IsValid())
108     Вызывает LevelEditorTabManager->UnregisterTabSpawner(RemoteSessionStream::LevelEditorModuleName)
```

<a id="sym-319523"></a>

## SRemoteSessionStream::GetPanelInstance

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 113 · function

```
TSharedPtr<SRemoteSessionStream> SRemoteSessionStream::GetPanelInstance()
```

Возвращает результат SRemoteSessionStream::WidgetInstance.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает SRemoteSessionStream::WidgetInstance.Pin()
```

<a id="sym-319524"></a>

## SRemoteSessionStream::~SRemoteSessionStream

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 118 · function

```
SRemoteSessionStream::~SRemoteSessionStream()
```

Передаёт управление EnabledStreaming с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает EnabledStreaming(false)
```

<a id="sym-319525"></a>

## SRemoteSessionStream::AddReferencedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 123 · function

```
void SRemoteSessionStream::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 123–131

```
125 Вызывает Collector.AddReferencedObject(WidgetUserData)
126 Вызывает Collector.AddReferencedObject(RenderTarget2D)
127 Вызывает Collector.AddReferencedObject(UserWidget)
128 Вызывает Collector.AddReferencedObject(WidgetWorld)
129 Вызывает Collector.AddReferencedObject(MediaOutput)
130 Вызывает Collector.AddReferencedObject(MediaCapture)
```

<a id="sym-319526"></a>

## SRemoteSessionStream::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 134 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRemoteSessionStream::Construct(const FArguments & InArgs)
```

AST · строки 134–204

```
136 Вызывает SetCanTick(false)
138 Записывает в WidgetInstance значение StaticCastSharedRef<SRemoteSessionStream>(AsShared())
140 Записывает в bIsStreaming значение false
141 Вызывает ResetUObject()
143 Записывает в WidgetUserData значение NewObject<URemoteSessionStreamWidgetUserData>()
145 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
146 Объявляет — FDetailsViewArgs DetailsViewArgs;
147 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
148 Записывает в DetailsViewArgs.bLockable значение false
149 Записывает в DetailsViewArgs.bAllowSearch значение false
150 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
151 Записывает в DetailsViewArgs.bShowOptions значение false
152 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
153 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
154 Записывает в DetailsViewArgs.ViewIdentifier значение "RemoteSessionStream"
155 Записывает в DetailView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
156 Вызывает DetailView->SetObject(WidgetUserData)
158 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.f)) [ MakeToolBar() ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(FMargin(2.f)) [ SAssignNew(Splitter, SSplitter) .Orientation(GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal) + SSplitter::Slot() [ SNew(SBorder) .Padding(FMargin(3.f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .IsEnabled_Lambda([this]() { return !IsStreaming(); }) [ DetailView.ToSharedRef() ] ] + SSplitter::Slot() [ SNew(SBorder) .Padding(FMargin(3.f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) [ SNew(SScaleBox) .Stretch(this, &SRemoteSessionStream::GetViewportStretch) [ SNew(SBorder) .Padding(FMargin(0.f)) .BorderImage(this, &SRemoteSessionStream::GetImageBorderImage) [ SNew(SImage) .Image(&RenderTargetBrush) ] ] ] ] ] ]
```

<a id="sym-319527"></a>

## SRemoteSessionStream::Construct::__anon4d3e35680202

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 178 · function

```
SRemoteSessionStream::Construct::__anon4d3e35680202()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this]
178 Возвращает !IsStreaming()
```

<a id="sym-319528"></a>

## SRemoteSessionStream::GetImageBorderImage

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 207 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const FSlateBrush * SRemoteSessionStream::GetImageBorderImage() const
```

AST · строки 207–214

```
209 Если (GetDefault<URemoteSessionStreamSettings>()->bShowCheckered)
211   Возвращает FCoreStyle::Get().GetBrush("ColorPicker.AlphaBackground")
213 Возвращает FAppStyle::GetBrush("ToolPanel.GroupBorder")
```

<a id="sym-319529"></a>

## SRemoteSessionStream::GetViewportStretch

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 216 · function

```
EStretch::Type SRemoteSessionStream::GetViewportStretch() const
```

AST · строки 216–223

```
218 Если (GetDefault<URemoteSessionStreamSettings>()->bScaleToFit)
220   Возвращает EStretch::ScaleToFit
222 Возвращает EStretch::ScaleToFill
```

<a id="sym-319530"></a>

## SRemoteSessionStream::MakeToolBar

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 225 · function

```
TSharedRef<class SWidget> SRemoteSessionStream::MakeToolBar()
```

AST · строки 225–278

```
227 Объявляет — FToolBarBuilder ToolBarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
228 Вызывает ToolBarBuilder.BeginSection(TEXT("Stream"))
230 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { EnabledStreaming(true); }), FCanExecuteAction::CreateLambda([this] { return CanStream() && !IsStreaming(); })), NAME_None, LOCTEXT("Stream_Label", "Stream"), LOCTEXT("Stream_ToolTip", "Stream the target to the Remote Session."), FSlateIcon(FRemoteSessionEditorStyle::GetStyleSetName(), "RemoteSessionStream.Stream") )
245 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { EnabledStreaming(false); }), FCanExecuteAction::CreateLambda([this] { return IsStreaming(); }) ), NAME_None, LOCTEXT("Stop_Label", "Stop"), LOCTEXT("Stop_ToolTip", "Stop the streaming to the Remote Session."), FSlateIcon(FRemoteSessionEditorStyle::GetStyleSetName(), "RemoteSessionStream.Stop") )
262 Вызывает ToolBarBuilder.EndSection()
264 Вызывает ToolBarBuilder.BeginSection("Options")
266 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &SRemoteSessionStream::CreateSettingsMenu), LOCTEXT("Settings_Label", "Settings"), LOCTEXT("Settings_ToolTip", "Settings"), FSlateIcon(FRemoteSessionEditorStyle::GetStyleSetName(), "RemoteSessionStream.Settings") )
274 Вызывает ToolBarBuilder.EndSection()
277 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-319531"></a>

## SRemoteSessionStream::MakeToolBar::__anon4d3e35680302

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 233 · function

```
SRemoteSessionStream::MakeToolBar::__anon4d3e35680302
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Вызывает EnabledStreaming(true)
```

<a id="sym-319532"></a>

## SRemoteSessionStream::MakeToolBar::__anon4d3e35680402

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 237 · function

```
SRemoteSessionStream::MakeToolBar::__anon4d3e35680402
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [this]
238 Возвращает CanStream() && !IsStreaming()
```

<a id="sym-319533"></a>

## SRemoteSessionStream::MakeToolBar::__anon4d3e35680502

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 248 · function

```
SRemoteSessionStream::MakeToolBar::__anon4d3e35680502
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [this]
249 Вызывает EnabledStreaming(false)
```

<a id="sym-319534"></a>

## SRemoteSessionStream::MakeToolBar::__anon4d3e35680602

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 252 · function

```
SRemoteSessionStream::MakeToolBar::__anon4d3e35680602
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this]
253 Возвращает IsStreaming()
```

<a id="sym-319535"></a>

## SRemoteSessionStream::CreateSettingsMenu

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 280 · function

```
TSharedRef<SWidget> SRemoteSessionStream::CreateSettingsMenu()
```

AST · строки 280–340

```
282 Объявляет — FMenuBuilder SettingsMenuBuilder(true, nullptr);
284 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("SplitterOrientation_Label", "Vertical Split"), LOCTEXT("SplitterOrientation_Tooltip", "Split the captures vertically or horizontally."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("SplitterOrientation_Transaction", "Capture Splitter Orientation")); GetMutableDefault<URemoteSessionStreamSettings>()->Modify(); GetMutableDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation = !GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation; Splitter->SetOrientation(GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal); GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
307 Вызывает SettingsMenuBuilder.BeginSection("ViewportSection", LOCTEXT("ViewportSectionHeader", "Viewport Options"))
309 Вызывает SettingsMenuBuilder.AddSubMenu( LOCTEXT("Background", "Background"), LOCTEXT("BackgroundTooltip", "Set the viewport's background."), FNewMenuDelegate::CreateSP(this, &SRemoteSessionStream::GenerateBackgroundMenuContent) )
315 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("ScaleToFit_Label", "Scale To Fit"), LOCTEXT("ScaleToFit_Tooltip", "The UMG will be scaled to fit the viewport in the editor."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("ScaleToFit_Transaction", "Scale To Fit")); GetMutableDefault<URemoteSessionStreamSettings>()->Modify(); GetMutableDefault<URemoteSessionStreamSettings>()->bScaleToFit = !GetDefault<URemoteSessionStreamSettings>()->bScaleToFit; GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return GetDefault<URemoteSessionStreamSettings>()->bScaleToFit; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
337 Вызывает SettingsMenuBuilder.EndSection()
339 Возвращает SettingsMenuBuilder.MakeWidget()
```

<a id="sym-319536"></a>

## SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680702

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 290 · function

```
SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680702
```

Лямбда AST · строки 290–296

```
289 Захват лямбды — [this]
291 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SplitterOrientation_Transaction", "Capture Splitter Orientation"));
292 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->Modify()
293 Записывает в GetMutableDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation значение !GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation
294 Вызывает Splitter->SetOrientation(GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal)
295 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig()
```

<a id="sym-319537"></a>

## SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680802

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 299 · function

```
SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680802
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [this]
300 Возвращает GetDefault<URemoteSessionStreamSettings>()->bIsVerticalSplitterOrientation
```

<a id="sym-319538"></a>

## SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680902

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 321 · function

```
SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680902
```

Лямбда AST · строки 321–326

```
320 Захват лямбды — [this]
322 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ScaleToFit_Transaction", "Scale To Fit"));
323 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->Modify()
324 Записывает в GetMutableDefault<URemoteSessionStreamSettings>()->bScaleToFit значение !GetDefault<URemoteSessionStreamSettings>()->bScaleToFit
325 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig()
```

<a id="sym-319539"></a>

## SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680a02

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 329 · function

```
SRemoteSessionStream::CreateSettingsMenu::__anon4d3e35680a02
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [this]
330 Возвращает GetDefault<URemoteSessionStreamSettings>()->bScaleToFit
```

<a id="sym-319540"></a>

## SRemoteSessionStream::GenerateBackgroundMenuContent

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 342 · function

```
void SRemoteSessionStream::GenerateBackgroundMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 342–387

```
344 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Checkered_Label", "Checkered"), LOCTEXT("Checkered_Tooltip", "Checkered background pattern behind the texture."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("Checkered_Transaction", "Checkered")); GetMutableDefault<URemoteSessionStreamSettings>()->Modify(); GetMutableDefault<URemoteSessionStreamSettings>()->bShowCheckered = true; GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return GetDefault<URemoteSessionStreamSettings>()->bShowCheckered; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
366 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SolidBackground_Label", "Solid Color"), LOCTEXT("SolidBackground_Tooltip", "Solid color background."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("SolidBackground_Transaction", "Solid Color")); GetMutableDefault<URemoteSessionStreamSettings>()->Modify(); GetMutableDefault<URemoteSessionStreamSettings>()->bShowCheckered = false; GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return !GetDefault<URemoteSessionStreamSettings>()->bShowCheckered; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-319541"></a>

## SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680b02

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 350 · function

```
SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680b02
```

Лямбда AST · строки 350–355

```
349 Захват лямбды — [this]
351 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Checkered_Transaction", "Checkered"));
352 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->Modify()
353 Записывает в GetMutableDefault<URemoteSessionStreamSettings>()->bShowCheckered значение true
354 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig()
```

<a id="sym-319542"></a>

## SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680c02

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 358 · function

```
SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680c02
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [this]
359 Возвращает GetDefault<URemoteSessionStreamSettings>()->bShowCheckered
```

<a id="sym-319543"></a>

## SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680d02

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 372 · function

```
SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680d02
```

Лямбда AST · строки 372–377

```
371 Захват лямбды — [this]
373 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SolidBackground_Transaction", "Solid Color"));
374 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->Modify()
375 Записывает в GetMutableDefault<URemoteSessionStreamSettings>()->bShowCheckered значение false
376 Вызывает GetMutableDefault<URemoteSessionStreamSettings>()->SaveConfig()
```

<a id="sym-319544"></a>

## SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680e02

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 380 · function

```
SRemoteSessionStream::GenerateBackgroundMenuContent::__anon4d3e35680e02
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [this]
381 Возвращает !GetDefault<URemoteSessionStreamSettings>()->bShowCheckered
```

<a id="sym-319545"></a>

## SRemoteSessionStream::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 389 · function

```
void SRemoteSessionStream::Tick(float InDeltaTime)
```

AST · строки 389–400

```
391 Если (RemoteSessionHost)
393   Вызывает RemoteSessionHost->Tick(InDeltaTime)
396 Если (UserWidget && !UserWidget->IsDesignTime() && WidgetRenderer && RenderTarget2D && VirtualWindow)
398   Вызывает WidgetRenderer->DrawWindow(RenderTarget2D, VirtualWindow->GetHittestGrid(), VirtualWindow.ToSharedRef(), 1.f, WidgetSize, InDeltaTime)
```

<a id="sym-319546"></a>

## SRemoteSessionStream::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 402 · function

```
void SRemoteSessionStream::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 402–406

```
405 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-319547"></a>

## SRemoteSessionStream::GetStatId

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 408 · function

```
TStatId SRemoteSessionStream::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами SRemoteSessionStream, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(SRemoteSessionStream, STATGROUP_Tickables)
```

<a id="sym-319548"></a>

## SRemoteSessionStream::CanStream

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 413 · function

```
bool SRemoteSessionStream::CanStream() const
```

AST · строки 413–416

```
415 Возвращает WidgetUserData && WidgetUserData->WidgetClass.Get() && WidgetUserData->Size.X > 1 && WidgetUserData->Size.Y > 1
```

<a id="sym-319549"></a>

## SRemoteSessionStream::EnabledStreaming

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 418 · function

```
void SRemoteSessionStream::EnabledStreaming(bool bInStreaming)
```

AST · строки 418–531

```
420 Если (bInStreaming != bIsStreaming)
422   Если (bInStreaming && CanStream())
425     Записывает в WidgetSize значение WidgetUserData->Size
429     Записывает в WidgetWorld значение GEditor->GetEditorWorldContext().World()
430     Если (WidgetWorld)
432       Вызывает check(WidgetUserData->WidgetClass)
433       Записывает в UserWidget значение CreateWidget<UUserWidget>(WidgetWorld, WidgetUserData->WidgetClass)
437     Если (UserWidget == nullptr)
439       Вызывает EnabledStreaming(false)
440       Завершает вызов без значения
444     Если (IRemoteSessionModule* RemoteSession = FModuleManager::LoadModulePtr<IRemoteSessionModule>("RemoteSession"))
446       Объявляет — TArray<FRemoteSessionChannelInfo> SupportedChannels;
447       Вызывает SupportedChannels.Emplace(FRemoteSessionInputChannel::StaticType(), ERemoteSessionChannelMode::Read)
448       Вызывает SupportedChannels.Emplace(FRemoteSessionImageChannel::StaticType(), ERemoteSessionChannelMode::Write)
449       Записывает в RemoteSessionHost значение RemoteSession->CreateHost(MoveTemp(SupportedChannels), WidgetUserData->Port)
450       Вызывает RemoteSessionHost->RegisterChannelChangeDelegate(FOnRemoteSessionChannelChange::FDelegate::CreateSP(this, &SRemoteSessionStream::OnRemoteSessionChannelChange))
451       Вызывает RemoteSessionHost->Tick(0.f)
455     Записывает в MediaOutput значение NewObject<URemoteSessionMediaOutput>()
457     Записывает в RenderTarget2D значение WidgetUserData->RenderTarget
458     Если (RenderTarget2D == nullptr)
460       Записывает в RenderTarget2D значение NewObject<UTextureRenderTarget2D>()
462     Записывает в RenderTarget2D->ClearColor значение FLinearColor::Transparent
463     Объявляет — bool bInForceLinearGamma = false;
464     Вызывает RenderTarget2D->InitCustomFormat(WidgetSize.X, WidgetSize.Y, EPixelFormat::PF_B8G8R8A8, bInForceLinearGamma)
467     Записывает в RenderTargetBrush.ImageSize значение WidgetSize
468     Вызывает RenderTargetBrush.SetResourceObject(RenderTarget2D)
471     Записывает в VirtualWindow значение SNew(SVirtualWindow).Size(WidgetSize)
472     Вызывает VirtualWindow->SetContent(UserWidget->TakeWidget())
473     Вызывает VirtualWindow->Resize(WidgetSize)
475     Если (FSlateApplication::IsInitialized())
477       Вызывает FSlateApplication::Get().RegisterVirtualWindow(VirtualWindow.ToSharedRef())
480     Объявляет — bool bApplyGammaCorrection = false;
481     Записывает в WidgetRenderer значение new FWidgetRenderer(bApplyGammaCorrection)
482     Вызывает WidgetRenderer->DrawWindow(RenderTarget2D, VirtualWindow->GetHittestGrid(), VirtualWindow.ToSharedRef(), 1.f, WidgetSize, 0.1f)
485     Вызывает GEditor->OnBlueprintPreCompile().AddSP(this, &SRemoteSessionStream::OnBlueprintPreCompile)
486     Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.AddRaw(this, &SRemoteSessionStream::OnPrepareToCleanseEditorObject)
487     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
488     Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &SRemoteSessionStream::HandleAssetRemoved)
489     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
490     Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &SRemoteSessionStream::OnMapChanged)
491     Вызывает FEditorDelegates::OnAssetsCanDelete.AddRaw(this, &SRemoteSessionStream::CanDeleteAssets)
493   Иначе
495     Записывает в bInStreaming значение false
497     Вызывает FEditorDelegates::OnAssetsCanDelete.RemoveAll(this)
498     Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
500       Вызывает LevelEditorModule->OnMapChanged().RemoveAll(this)
502     Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
504       Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
505       Если (AssetRegistry)
507         Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
510     Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.RemoveAll(this)
511     Вызывает GEditor->OnBlueprintPreCompile().RemoveAll(this)
513     Если (VirtualWindow.IsValid() && FSlateApplication::IsInitialized())
515       Вызывает FSlateApplication::Get().UnregisterVirtualWindow(VirtualWindow.ToSharedRef())
518     Вызывает RenderTargetBrush.SetResourceObject(nullptr)
519     Если (WidgetRenderer)
521       Вызывает BeginCleanup(WidgetRenderer)
522       Записывает в WidgetRenderer значение nullptr
524     Вызывает VirtualWindow.Reset()
525     Вызывает ResetUObject()
526     Вызывает RemoteSessionHost.Reset()
530 Записывает в bIsStreaming значение bInStreaming
```

<a id="sym-319550"></a>

## SRemoteSessionStream::ResetUObject

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 533 · function

```
void SRemoteSessionStream::ResetUObject()
```

AST · строки 533–545

```
536 Записывает в RenderTarget2D значение nullptr
537 Записывает в UserWidget значение nullptr
538 Записывает в WidgetWorld значение nullptr
539 Записывает в MediaOutput значение nullptr
540 Если (MediaCapture)
542   Вызывает MediaCapture->StopCapture(false)
543   Записывает в MediaCapture значение nullptr
```

<a id="sym-319551"></a>

## SRemoteSessionStream::OnRemoteSessionChannelChange

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 547 · function

```
void SRemoteSessionStream::OnRemoteSessionChannelChange(IRemoteSessionRole * Role,TWeakPtr<IRemoteSessionChannel> Channel,ERemoteSessionChannelChange Change)
```

AST · строки 547–562

```
549 Объявляет — TSharedPtr<IRemoteSessionChannel> Pinned = Channel.Pin();
551 Если (Pinned && Change == ERemoteSessionChannelChange::Created)
553   Если (Pinned->GetType() == FRemoteSessionInputChannel::StaticType())
555     Вызывает OnInputChannelCreated(Pinned)
557   Иначе
557     Если (Pinned->GetType() == FRemoteSessionImageChannel::StaticType())
559       Вызывает OnImageChannelCreated(Pinned)
```

<a id="sym-319552"></a>

## SRemoteSessionStream::OnInputChannelCreated

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 564 · function

```
void SRemoteSessionStream::OnInputChannelCreated(TWeakPtr<IRemoteSessionChannel> Channel)
```

AST · строки 564–572

```
566 Объявляет — TSharedPtr<FRemoteSessionInputChannel> InputChannel = StaticCastSharedPtr<FRemoteSessionInputChannel>(Channel.Pin());
567 Если (InputChannel)
569   Вызывает InputChannel->SetPlaybackWindow(VirtualWindow, nullptr)
570   Вызывает InputChannel->TryRouteTouchMessageToWidget(true)
```

<a id="sym-319553"></a>

## SRemoteSessionStream::OnImageChannelCreated

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 574 · function

```
void SRemoteSessionStream::OnImageChannelCreated(TWeakPtr<IRemoteSessionChannel> Channel)
```

AST · строки 574–584

```
576 Объявляет — TSharedPtr<FRemoteSessionImageChannel> ImageChannel = StaticCastSharedPtr<FRemoteSessionImageChannel>(Channel.Pin());
577 Если (ImageChannel)
579   Вызывает ImageChannel->SetImageProvider(nullptr)
580   Вызывает MediaOutput->SetImageChannel(ImageChannel)
581   Записывает в MediaCapture значение Cast<URemoteSessionMediaCapture>(MediaOutput->CreateMediaCapture())
582   Вызывает MediaCapture->CaptureTextureRenderTarget2D(RenderTarget2D, FMediaCaptureOptions())
```

<a id="sym-319554"></a>

## SRemoteSessionStream::OnBlueprintPreCompile

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 586 · function

```
void SRemoteSessionStream::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

AST · строки 586–592

```
588 Если (Blueprint && UserWidget && Blueprint->GeneratedClass == UserWidget->GetClass())
590   Вызывает EnabledStreaming(false)
```

<a id="sym-319555"></a>

## SRemoteSessionStream::OnPrepareToCleanseEditorObject

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 594 · function

```
void SRemoteSessionStream::OnPrepareToCleanseEditorObject(UObject * Object)
```

AST · строки 594–600

```
596 Если (Object == RenderTarget2D || Object == UserWidget || Object == WidgetWorld || (UserWidget && Object == UserWidget->GetClass()) || Object == MediaCapture)
598   Вызывает EnabledStreaming(false)
```

<a id="sym-319556"></a>

## SRemoteSessionStream::HandleAssetRemoved

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 602 · function

```
void SRemoteSessionStream::HandleAssetRemoved(const FAssetData & AssetData)
```

AST · строки 602–608

```
604 Если (FAssetData(RenderTarget2D) == AssetData || (UserWidget && AssetData.GetPackage() == UserWidget->GetClass()->GetOutermost()))
606   Вызывает EnabledStreaming(false)
```

<a id="sym-319557"></a>

## SRemoteSessionStream::OnMapChanged

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 610 · function

```
void SRemoteSessionStream::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

AST · строки 610–616

```
612 Если (World == WidgetWorld && ChangeType == EMapChangeType::TearDownWorld)
614   Вызывает EnabledStreaming(false)
```

<a id="sym-319558"></a>

## SRemoteSessionStream::CanDeleteAssets

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.cpp, строка 618 · function

```
void SRemoteSessionStream::CanDeleteAssets(const TArray<UObject * > & InAssetsToDelete,FCanDeleteAssetResult & CanDeleteResult)
```

AST · строки 618–632

```
620 Если (UserWidget)
622   Перебор — for (UObject* Obj : InAssetsToDelete)
624     Если (UserWidget->GetClass()->GetOutermost() == Obj->GetOutermost())
626       Вызывает UE_LOGF(LogRemoteSession, Warning, "Asset '%ls' can't be deleted because it is currently used by the Remote Session Stream.", *Obj->GetPathName())
627       Вызывает CanDeleteResult.Set(false)
628       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-319559"></a>

## URemoteSessionStreamWidgetUserData::URemoteSessionStreamWidgetUserData

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 67 · prototype

```
URemoteSessionStreamWidgetUserData::URemoteSessionStreamWidgetUserData()
```

[Разбор связанной реализации](symbols-0320.md#sym-319519)

<a id="sym-319560"></a>

## SRemoteSessionStream::RegisterNomadTabSpawner

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 89 · prototype

```
void SRemoteSessionStream::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0320.md#sym-319520)

<a id="sym-319561"></a>

## SRemoteSessionStream::UnregisterNomadTabSpawner

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 90 · prototype

```
void SRemoteSessionStream::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0320.md#sym-319522)

<a id="sym-319562"></a>

## SRemoteSessionStream::GetPanelInstance

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 91 · prototype

```
TSharedPtr<SRemoteSessionStream> SRemoteSessionStream::GetPanelInstance()
```

[Разбор связанной реализации](symbols-0320.md#sym-319523)

<a id="sym-319563"></a>

## SRemoteSessionStream::SLATE_BEGIN_ARGS

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 97 · function

```
SRemoteSessionStream::SLATE_BEGIN_ARGS(SRemoteSessionStream)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-319564"></a>

## SRemoteSessionStream::~SRemoteSessionStream

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 100 · prototype

```
SLATE_END_ARGS () SRemoteSessionStream::~SRemoteSessionStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-319565"></a>

## SRemoteSessionStream::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 101 · prototype

```
void SRemoteSessionStream::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-319566"></a>

## SRemoteSessionStream::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 102 · prototype

```
void SRemoteSessionStream::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319546)

<a id="sym-319567"></a>

## SRemoteSessionStream::AddReferencedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 105 · prototype

```
void SRemoteSessionStream::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0320.md#sym-319525)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-319568"></a>

## SRemoteSessionStream::GetReferencerName

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 106 · function

```
FString SRemoteSessionStream::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SRemoteSessionStream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает TEXT("SRemoteSessionStream")
```

<a id="sym-319569"></a>

## SRemoteSessionStream::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 113 · prototype

```
void SRemoteSessionStream::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319545)

Комментарий исходника

```
~ Begin FTickableEditorObject interface
```

<a id="sym-319570"></a>

## SRemoteSessionStream::GetTickableTickType

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 114 · function

```
ETickableTickType SRemoteSessionStream::GetTickableTickType() const
```

AST · строки 114–114

```
114 Возвращает ETickableTickType::Conditional
```

<a id="sym-319571"></a>

## SRemoteSessionStream::IsTickable

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 115 · function

```
bool SRemoteSessionStream::IsTickable() const
```

Возвращает результат IsStreaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает IsStreaming()
```

<a id="sym-319572"></a>

## SRemoteSessionStream::GetStatId

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 116 · prototype

```
TStatId SRemoteSessionStream::GetStatId() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319547)

<a id="sym-319573"></a>

## SRemoteSessionStream::IsStreaming

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 119 · function

```
bool SRemoteSessionStream::IsStreaming() const
```

AST · строки 119–119

```
119 Возвращает bIsStreaming
```

<a id="sym-319574"></a>

## SRemoteSessionStream::CanStream

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 120 · prototype

```
bool SRemoteSessionStream::CanStream() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319548)

<a id="sym-319575"></a>

## SRemoteSessionStream::EnabledStreaming

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 121 · prototype

```
void SRemoteSessionStream::EnabledStreaming(bool bStreaming)
```

[Разбор связанной реализации](symbols-0320.md#sym-319549)

<a id="sym-319576"></a>

## SRemoteSessionStream::MakeToolBar

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 124 · prototype

```
TSharedRef<class SWidget> SRemoteSessionStream::MakeToolBar()
```

[Разбор связанной реализации](symbols-0320.md#sym-319530)

<a id="sym-319577"></a>

## SRemoteSessionStream::CreateSettingsMenu

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 125 · prototype

```
TSharedRef<SWidget> SRemoteSessionStream::CreateSettingsMenu()
```

[Разбор связанной реализации](symbols-0320.md#sym-319535)

<a id="sym-319578"></a>

## SRemoteSessionStream::GenerateBackgroundMenuContent

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 126 · prototype

```
void SRemoteSessionStream::GenerateBackgroundMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0320.md#sym-319540)

<a id="sym-319579"></a>

## SRemoteSessionStream::GetImageBorderImage

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 127 · prototype

```
const FSlateBrush * SRemoteSessionStream::GetImageBorderImage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-319580"></a>

## SRemoteSessionStream::GetViewportStretch

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 128 · prototype

```
EStretch::Type SRemoteSessionStream::GetViewportStretch() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319529)

<a id="sym-319581"></a>

## SRemoteSessionStream::ResetUObject

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 130 · prototype

```
void SRemoteSessionStream::ResetUObject()
```

[Разбор связанной реализации](symbols-0320.md#sym-319550)

<a id="sym-319582"></a>

## SRemoteSessionStream::OnRemoteSessionChannelChange

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 132 · prototype

```
void SRemoteSessionStream::OnRemoteSessionChannelChange(IRemoteSessionRole * Role,TWeakPtr<IRemoteSessionChannel> Channel,ERemoteSessionChannelChange Change)
```

[Разбор связанной реализации](symbols-0320.md#sym-319551)

<a id="sym-319583"></a>

## SRemoteSessionStream::OnImageChannelCreated

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 133 · prototype

```
void SRemoteSessionStream::OnImageChannelCreated(TWeakPtr<IRemoteSessionChannel> Instance)
```

[Разбор связанной реализации](symbols-0320.md#sym-319553)

<a id="sym-319584"></a>

## SRemoteSessionStream::OnInputChannelCreated

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 134 · prototype

```
void SRemoteSessionStream::OnInputChannelCreated(TWeakPtr<IRemoteSessionChannel> Instance)
```

[Разбор связанной реализации](symbols-0320.md#sym-319552)

<a id="sym-319585"></a>

## SRemoteSessionStream::OnBlueprintPreCompile

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 136 · prototype

```
void SRemoteSessionStream::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0320.md#sym-319554)

<a id="sym-319586"></a>

## SRemoteSessionStream::OnPrepareToCleanseEditorObject

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 137 · prototype

```
void SRemoteSessionStream::OnPrepareToCleanseEditorObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0320.md#sym-319555)

<a id="sym-319587"></a>

## SRemoteSessionStream::HandleAssetRemoved

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 138 · prototype

```
void SRemoteSessionStream::HandleAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0320.md#sym-319556)

<a id="sym-319588"></a>

## SRemoteSessionStream::OnMapChanged

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 139 · prototype

```
void SRemoteSessionStream::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0320.md#sym-319557)

<a id="sym-319589"></a>

## SRemoteSessionStream::CanDeleteAssets

Plugins/Experimental/RemoteSession/Source/RemoteSessionEditor/Private/Widgets/SRemoteSessionStream.h, строка 140 · prototype

```
void SRemoteSessionStream::CanDeleteAssets(const TArray<UObject * > & InAssetsToDelete,FCanDeleteAssetResult & CanDeleteResult)
```

[Разбор связанной реализации](symbols-0320.md#sym-319558)

<a id="sym-319590"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceFactoryLocal::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Factories/RenderGridPropsSourceFactoryLocal.cpp, строка 7 · function

```
URenderGridPropsSourceBase * UE::RenderGrid::Private::FRenderGridPropsSourceFactoryLocal::CreateInstance(UObject * PropsSourceOrigin)
```

Границы Ctags · строки 7–12

```
9 Объявляет — URenderGridPropsSourceLocal* PropsSource = NewObject<URenderGridPropsSourceLocal>();
10 Вызывает PropsSource->SetSourceOrigin(PropsSourceOrigin)
11 Возвращает PropsSource
```

<a id="sym-319591"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceFactoryLocal::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Factories/RenderGridPropsSourceFactoryLocal.h, строка 17 · prototype

```
URenderGridPropsSourceBase * UE::RenderGrid::Private::FRenderGridPropsSourceFactoryLocal::CreateInstance(UObject * PropsSourceOrigin)
```

[Разбор связанной реализации](symbols-0320.md#sym-319590)

<a id="sym-319592"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceFactoryRemoteControl::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Factories/RenderGridPropsSourceFactoryRemoteControl.cpp, строка 7 · function

```
URenderGridPropsSourceBase * UE::RenderGrid::Private::FRenderGridPropsSourceFactoryRemoteControl::CreateInstance(UObject * PropsSourceOrigin)
```

Границы Ctags · строки 7–12

```
9 Объявляет — URenderGridPropsSourceRemoteControl* PropsSource = NewObject<URenderGridPropsSourceRemoteControl>();
10 Вызывает PropsSource->SetSourceOrigin(PropsSourceOrigin)
11 Возвращает PropsSource
```

<a id="sym-319593"></a>

## UE::RenderGrid::Private::FRenderGridPropsSourceFactoryRemoteControl::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Factories/RenderGridPropsSourceFactoryRemoteControl.h, строка 17 · prototype

```
URenderGridPropsSourceBase * UE::RenderGrid::Private::FRenderGridPropsSourceFactoryRemoteControl::CreateInstance(UObject * PropsSourceOrigin)
```

[Разбор связанной реализации](symbols-0320.md#sym-319592)

<a id="sym-319594"></a>

## URenderGridSettings::URenderGridSettings

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 18 · function

```
URenderGridSettings::URenderGridSettings()
```

AST · строки 18–26

```
19 Инициализирует — : PropsSourceType(ERenderGridPropsSourceType::RemoteControl) , PropsSourceOrigin_RemoteControl(nullptr) , CachedPropsSource(nullptr) , CachedPropsSourceType(ERenderGridPropsSourceType::Local) , CachedPropsSourceOriginWeakPtr(nullptr)
25 Вызывает SetFlags(RF_Public | RF_Transactional)
```

<a id="sym-319595"></a>

## URenderGridDefaults::URenderGridDefaults

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 29 · function

```
URenderGridDefaults::URenderGridDefaults()
```

AST · строки 29–35

```
30 Инициализирует — : LevelSequence(nullptr) , RenderPreset(nullptr) , OutputDirectory(UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory(FPaths::ProjectDir() / TEXT("Saved/MovieRenders/")))
34 Вызывает SetFlags(RF_Public | RF_Transactional)
```

<a id="sym-319596"></a>

## URenderGridJob::URenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 38 · function

```
URenderGridJob::URenderGridJob()
```

AST · строки 38–52

```
39 Инициализирует — : Guid(FGuid::NewGuid()) , WaitFramesBeforeRendering(0) , LevelSequence(nullptr) , bOverrideStartFrame(false) , CustomStartFrame(0) , bOverrideEndFrame(false) , CustomEndFrame(0) , bOverrideResolution(false) , CustomResolution(FIntPoint(3840, 2160)) , bIsEnabled(true) , RenderPreset(nullptr)
51 Вызывает SetFlags(RF_Public | RF_Transactional)
```

<a id="sym-319597"></a>

## URenderGridJob::ToDebugString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 54 · function

```
FString URenderGridJob::ToDebugString() const
```

AST · строки 54–57

```
56 Возвращает UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(ToDebugJson(), true)
```

<a id="sym-319598"></a>

## URenderGridJob::ToDebugJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 59 · function

```
TSharedPtr<FJsonValue> URenderGridJob::ToDebugJson() const
```

AST · строки 59–121

```
61 Объявляет — TSharedPtr<FJsonObject> Root = MakeShareable(new FJsonObject());
63 Вызывает Root->SetStringField(TEXT("Class"), GetParentNativeClass(GetClass())->GetName())
64 Вызывает Root->SetStringField(TEXT("Object"), GetName())
65 Вызывает Root->SetStringField(TEXT("Guid"), GetGuid().ToString())
66 Вызывает Root->SetStringField(TEXT("JobId"), GetJobId())
67 Вызывает Root->SetStringField(TEXT("JobName"), GetJobName())
68 Вызывает Root->SetBoolField(TEXT("IsEnabled"), GetIsEnabled())
69 Вызывает Root->SetStringField(TEXT("RenderPreset"), GetPathNameSafe(GetRenderPreset()))
70 Вызывает Root->SetStringField(TEXT("OutputDirectory"), GetOutputDirectory())
73 Объявляет — const FIntPoint Value = GetOutputResolution();
74 Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject());
75 Вызывает Object->SetNumberField(TEXT("X"), Value.X)
76 Вызывает Object->SetNumberField(TEXT("Y"), Value.Y)
77 Вызывает Root->SetObjectField(TEXT("OutputResolution"), Object)
80 Если (const TOptional<int32> Value = GetStartFrame(); Value.IsSet())
82   Вызывает Root->SetNumberField(TEXT("StartFrame"), Value.Get(0))
84 Если (const TOptional<int32> Value = GetEndFrame(); Value.IsSet())
86   Вызывает Root->SetNumberField(TEXT("EndFrame"), Value.Get(0))
88 Если (const TOptional<double> Value = GetStartTime(); Value.IsSet())
90   Вызывает Root->SetNumberField(TEXT("StartTime"), Value.Get(0))
92 Если (const TOptional<double> Value = GetEndTime(); Value.IsSet())
94   Вызывает Root->SetNumberField(TEXT("EndTime"), Value.Get(0))
96 Если (const TOptional<double> Value = GetDuration(); Value.IsSet())
98   Вызывает Root->SetNumberField(TEXT("Duration"), Value.Get(0))
101 Вызывает Root->SetNumberField(TEXT("WaitFramesBeforeRendering"), GetWaitFramesBeforeRendering())
102 Вызывает Root->SetStringField(TEXT("LevelSequence"), GetPathNameSafe(GetLevelSequence()))
105 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
106 Перебор — for (const TTuple<FGuid, FString>& Entry : GetRemoteControlValues())
108   Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject());
109   Вызывает Object->SetStringField(TEXT("Guid"), Entry.Key.ToString())
110   Если (FString Label; GetRemoteControlLabelFromFieldId(Entry.Key, Label))
112     Вызывает Object->SetStringField(TEXT("Label"), Label)
114   Вызывает Object->SetField(TEXT("Value"), UE::RenderGrid::Private::FRenderGridUtils::ParseJson(Entry.Value))
115   Вызывает Array.Add(MakeShareable(new FJsonValueObject(Object)))
117 Вызывает Root->SetArrayField(TEXT("RemoteControlValues"), Array)
120 Возвращает MakeShareable(new FJsonValueObject(Root))
```

<a id="sym-319599"></a>

## URenderGridJob::GetSequenceStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 123 · function

```
TOptional<int32> URenderGridJob::GetSequenceStartFrame() const
```

AST · строки 123–147

```
125 Если (!IsValid(LevelSequence))
127   Возвращает TOptional<int32>()
130 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
131 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
132 Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
133 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
135 Если (bOverrideStartFrame || (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomPlaybackRange))
137   Объявляет — int32 Frame = (bOverrideStartFrame ? CustomStartFrame : MovieOutputSettings->CustomStartFrame);
138   Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
140     Возвращает FMath::FloorToInt(Frame / (MovieOutputSettings->OutputFrameRate / DisplayRate).AsDecimal())
142   Возвращает Frame
145 Объявляет — const int32 StartFrameNumber = MovieScene->GetPlaybackRange().GetLowerBoundValue().Value;
146 Возвращает FMath::FloorToInt(StartFrameNumber / (TickResolution / DisplayRate).AsDecimal())
```

<a id="sym-319600"></a>

## URenderGridJob::GetSequenceEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 149 · function

```
TOptional<int32> URenderGridJob::GetSequenceEndFrame() const
```

AST · строки 149–173

```
151 Если (!IsValid(LevelSequence))
153   Возвращает TOptional<int32>()
156 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
157 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
158 Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
159 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
161 Если (bOverrideEndFrame || (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomPlaybackRange))
163   Объявляет — int32 Frame = (bOverrideEndFrame ? CustomEndFrame : MovieOutputSettings->CustomEndFrame);
164   Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
166     Возвращает FMath::FloorToInt(Frame / (MovieOutputSettings->OutputFrameRate / DisplayRate).AsDecimal())
168   Возвращает Frame
171 Объявляет — const int32 EndFrameNumber = MovieScene->GetPlaybackRange().GetUpperBoundValue().Value;
172 Возвращает FMath::FloorToInt(EndFrameNumber / (TickResolution / DisplayRate).AsDecimal())
```

<a id="sym-319601"></a>

## URenderGridJob::SetSequenceStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 175 · function

```
bool URenderGridJob::SetSequenceStartFrame(const int32 NewCustomStartFrame)
```

AST · строки 175–203

```
177 Объявляет — int32 StartFrame = GetStartFrame().Get(0);
178 Вызывает SetIsUsingCustomStartFrame(true)
179 Вызывает SetCustomStartFrame(StartFrame)
181 Объявляет — TOptional<int32> SequenceStartFrame = GetSequenceStartFrame();
182 Цикл с условием — while (SequenceStartFrame.IsSet() && (SequenceStartFrame.Get(0) > NewCustomStartFrame))
184   Операция — StartFrame--
185   Если (StartFrame <= INT32_MIN)
187     Возвращает false
189   Вызывает SetCustomStartFrame(StartFrame)
190   Записывает в SequenceStartFrame значение GetSequenceStartFrame()
192 Цикл с условием — while (SequenceStartFrame.IsSet() && (SequenceStartFrame.Get(0) < NewCustomStartFrame))
194   Операция — StartFrame++
195   Если (StartFrame >= INT32_MAX)
197     Возвращает false
199   Вызывает SetCustomStartFrame(StartFrame)
200   Записывает в SequenceStartFrame значение GetSequenceStartFrame()
202 Возвращает (SequenceStartFrame.IsSet() && (SequenceStartFrame.Get(0) == NewCustomStartFrame))
```

<a id="sym-319602"></a>

## URenderGridJob::SetSequenceEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 205 · function

```
bool URenderGridJob::SetSequenceEndFrame(const int32 NewCustomStartFrame)
```

AST · строки 205–233

```
207 Объявляет — int32 EndFrame = GetEndFrame().Get(0);
208 Вызывает SetIsUsingCustomEndFrame(true)
209 Вызывает SetCustomEndFrame(EndFrame)
211 Объявляет — TOptional<int32> SequenceEndFrame = GetSequenceEndFrame();
212 Цикл с условием — while (SequenceEndFrame.IsSet() && (SequenceEndFrame.Get(0) > NewCustomStartFrame))
214   Операция — EndFrame--
215   Если (EndFrame <= INT32_MIN)
217     Возвращает false
219   Вызывает SetCustomEndFrame(EndFrame)
220   Записывает в SequenceEndFrame значение GetSequenceEndFrame()
222 Цикл с условием — while (SequenceEndFrame.IsSet() && (SequenceEndFrame.Get(0) < NewCustomStartFrame))
224   Операция — EndFrame++
225   Если (EndFrame >= INT32_MAX)
227     Возвращает false
229   Вызывает SetCustomEndFrame(EndFrame)
230   Записывает в SequenceEndFrame значение GetSequenceEndFrame()
232 Возвращает (SequenceEndFrame.IsSet() && (SequenceEndFrame.Get(0) == NewCustomStartFrame))
```

<a id="sym-319603"></a>

## URenderGridJob::GetStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 235 · function

```
TOptional<int32> URenderGridJob::GetStartFrame() const
```

AST · строки 235–262

```
237 Если (bOverrideStartFrame)
239   Возвращает CustomStartFrame
242 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
243 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomPlaybackRange)
245   Возвращает MovieOutputSettings->CustomStartFrame
248 Если (!IsValid(LevelSequence))
250   Возвращает TOptional<int32>()
253 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
254 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
255 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
256 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
258   Записывает в DisplayRate значение MovieOutputSettings->OutputFrameRate
260 Объявляет — const int32 StartFrameNumber = MovieScene->GetPlaybackRange().GetLowerBoundValue().Value;
261 Возвращает FMath::FloorToInt(StartFrameNumber / (TickResolution / DisplayRate).AsDecimal())
```

<a id="sym-319604"></a>

## URenderGridJob::GetEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 264 · function

```
TOptional<int32> URenderGridJob::GetEndFrame() const
```

AST · строки 264–291

```
266 Если (bOverrideEndFrame)
268   Возвращает CustomEndFrame
271 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
272 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomPlaybackRange)
274   Возвращает MovieOutputSettings->CustomEndFrame
277 Если (!IsValid(LevelSequence))
279   Возвращает TOptional<int32>()
282 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
283 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
284 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
285 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
287   Записывает в DisplayRate значение MovieOutputSettings->OutputFrameRate
289 Объявляет — const int32 EndFrameNumber = MovieScene->GetPlaybackRange().GetUpperBoundValue().Value;
290 Возвращает FMath::FloorToInt(EndFrameNumber / (TickResolution / DisplayRate).AsDecimal())
```

<a id="sym-319605"></a>

## URenderGridJob::GetStartTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 293 · function

```
TOptional<double> URenderGridJob::GetStartTime() const
```

AST · строки 293–315

```
295 Если (!IsValid(LevelSequence))
297   Возвращает TOptional<double>()
300 Объявляет — const TOptional<int32> StartFrame = GetStartFrame();
301 Если (!StartFrame.IsSet())
303   Возвращает TOptional<double>()
306 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
308 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
309 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
310 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
312   Записывает в DisplayRate значение MovieOutputSettings->OutputFrameRate
314 Возвращает StartFrame.Get(0) / DisplayRate.AsDecimal()
```

<a id="sym-319606"></a>

## URenderGridJob::GetEndTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 317 · function

```
TOptional<double> URenderGridJob::GetEndTime() const
```

AST · строки 317–339

```
319 Если (!IsValid(LevelSequence))
321   Возвращает TOptional<double>()
324 Объявляет — const TOptional<int32> EndFrame = GetEndFrame();
325 Если (!EndFrame.IsSet())
327   Возвращает TOptional<double>()
330 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
332 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
333 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
334 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
336   Записывает в DisplayRate значение MovieOutputSettings->OutputFrameRate
338 Возвращает EndFrame.Get(0) / DisplayRate.AsDecimal()
```

<a id="sym-319607"></a>

## URenderGridJob::GetDuration

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 341 · function

```
TOptional<double> URenderGridJob::GetDuration() const
```

AST · строки 341–364

```
343 Если (!IsValid(LevelSequence))
345   Возвращает TOptional<double>()
348 Объявляет — const TOptional<int32> StartFrame = GetStartFrame();
349 Объявляет — const TOptional<int32> EndFrame = GetEndFrame();
350 Если (!StartFrame.IsSet() || !EndFrame.IsSet() || (StartFrame.Get(0) > EndFrame.Get(0)))
352   Возвращает TOptional<double>()
355 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
357 Объявляет — const UMovieScene* MovieScene = LevelSequence->MovieScene;
358 Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
359 Если (IsValid(MovieOutputSettings) && MovieOutputSettings->bUseCustomFrameRate)
361   Записывает в DisplayRate значение MovieOutputSettings->OutputFrameRate
363 Возвращает (EndFrame.Get(0) - StartFrame.Get(0)) / DisplayRate.AsDecimal()
```

<a id="sym-319608"></a>

## URenderGridJob::GetStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 366 · function

```
void URenderGridJob::GetStartFrame(bool & bSuccess,int32 & StartFrame) const
```

AST · строки 366–371

```
368 Объявляет — TOptional<int32> Result = GetStartFrame();
369 Записывает в bSuccess значение Result.IsSet()
370 Записывает в StartFrame значение Result.Get(0)
```

<a id="sym-319609"></a>

## URenderGridJob::GetEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 373 · function

```
void URenderGridJob::GetEndFrame(bool & bSuccess,int32 & EndFrame) const
```

AST · строки 373–378

```
375 Объявляет — TOptional<int32> Result = GetEndFrame();
376 Записывает в bSuccess значение Result.IsSet()
377 Записывает в EndFrame значение Result.Get(0)
```

<a id="sym-319610"></a>

## URenderGridJob::GetStartTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 380 · function

```
void URenderGridJob::GetStartTime(bool & bSuccess,double & StartTime) const
```

AST · строки 380–385

```
382 Объявляет — TOptional<double> Result = GetStartTime();
383 Записывает в bSuccess значение Result.IsSet()
384 Записывает в StartTime значение Result.Get(0)
```

<a id="sym-319611"></a>

## URenderGridJob::GetEndTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 387 · function

```
void URenderGridJob::GetEndTime(bool & bSuccess,double & EndTime) const
```

AST · строки 387–392

```
389 Объявляет — TOptional<double> Result = GetEndTime();
390 Записывает в bSuccess значение Result.IsSet()
391 Записывает в EndTime значение Result.Get(0)
```

<a id="sym-319612"></a>

## URenderGridJob::GetDuration

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 394 · function

```
void URenderGridJob::GetDuration(bool & bSuccess,double & Duration) const
```

AST · строки 394–399

```
396 Объявляет — TOptional<double> Result = GetDuration();
397 Записывает в bSuccess значение Result.IsSet()
398 Записывает в Duration значение Result.Get(0)
```

<a id="sym-319613"></a>

## URenderGridJob::GetOutputResolution

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 401 · function

```
FIntPoint URenderGridJob::GetOutputResolution() const
```

AST · строки 401–412

```
403 Если (bOverrideResolution)
405   Возвращает CustomResolution
407 Если (UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings())
409   Возвращает MovieOutputSettings->OutputResolution
411 Возвращает GetDefault<UMoviePipelineOutputSetting>()->OutputResolution
```

<a id="sym-319614"></a>

## URenderGridJob::GetOutputAspectRatio

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 414 · function

```
double URenderGridJob::GetOutputAspectRatio() const
```

AST · строки 414–424

```
416 Объявляет — const UMoviePipelineOutputSetting* MovieOutputSettings = GetRenderPresetOutputSettings();
417 Если (IsValid(MovieOutputSettings))
419   Возвращает static_cast<double>(MovieOutputSettings->OutputResolution.X) / static_cast<double>(MovieOutputSettings->OutputResolution.Y)
422 Объявляет — const UMoviePipelineOutputSetting* DefaultSettings = GetDefault<UMoviePipelineOutputSetting>();
423 Возвращает static_cast<double>(DefaultSettings->OutputResolution.X) / static_cast<double>(DefaultSettings->OutputResolution.Y)
```

<a id="sym-319615"></a>

## URenderGridJob::MatchesSearchTerm

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 426 · function

```
bool URenderGridJob::MatchesSearchTerm(const FString & SearchTerm) const
```

AST · строки 426–452

```
428 Если (SearchTerm.TrimStartAndEnd().Len() <= 0)
430   Возвращает true
432 Объявляет — TArray<FString> Parts;
433 Вызывает SearchTerm.ParseIntoArray(Parts, TEXT(" "), true)
434 Перебор — for (const FString& Part : Parts)
436   Объявляет — FString TrimmedPart = Part.TrimStartAndEnd();
437   Если (TrimmedPart.Len() <= 0)
439     Переходит к следующей итерации — continue;
441   Если ((JobId.Find(TrimmedPart) != INDEX_NONE) || (JobName.Find(TrimmedPart) != INDEX_NONE) || (OutputDirectory.Find(TrimmedPart) != INDEX_NONE))
443     Переходит к следующей итерации — continue;
445   Если (IsValid(RenderPreset) && (RenderPreset.GetPath().Find(TrimmedPart) != INDEX_NONE))
447     Переходит к следующей итерации — continue;
449   Возвращает false
451 Возвращает true
```

<a id="sym-319616"></a>

## URenderGridJob::SetJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 454 · function

```
void URenderGridJob::SetJobId(const FString & NewJobId)
```

AST · строки 454–457

```
456 Записывает в JobId значение UE::RenderGrid::Private::FRenderGridUtils::PurgeJobId(NewJobId)
```

<a id="sym-319617"></a>

## URenderGridJob::GetOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 459 · function

```
FString URenderGridJob::GetOutputDirectory() const
```

Возвращает результат UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory с аргументами OutputDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory(OutputDirectory)
```

<a id="sym-319618"></a>

## URenderGridJob::SetOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 464 · function

```
void URenderGridJob::SetOutputDirectory(const FString & NewOutputDirectory)
```

AST · строки 464–467

```
466 Записывает в OutputDirectory значение UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory(NewOutputDirectory)
```

<a id="sym-319619"></a>

## URenderGridJob::GetRenderPresetOutputSettings

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 469 · function

```
UMoviePipelineOutputSetting * URenderGridJob::GetRenderPresetOutputSettings() const
```

AST · строки 469–491

```
471 Если (!IsValid(RenderPreset))
473   Возвращает nullptr
475 Перебор — for (UMoviePipelineSetting* MovieSettings : RenderPreset->FindSettingsByClass(UMoviePipelineOutputSetting::StaticClass(), false))
477   Если (!IsValid(MovieSettings))
479     Переходит к следующей итерации — continue;
481   Если (UMoviePipelineOutputSetting* MovieOutputSettings = Cast<UMoviePipelineOutputSetting>(MovieSettings))
483     Если (!MovieOutputSettings->IsEnabled())
485       Переходит к следующей итерации — continue;
487     Возвращает MovieOutputSettings
490 Возвращает nullptr
```

<a id="sym-319620"></a>

## URenderGridJob::GetRemoteControlPresets

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 493 · function

```
TArray<URemoteControlPreset * > URenderGridJob::GetRemoteControlPresets() const
```

AST · строки 493–519

```
495 Объявляет — TArray<URemoteControlPreset*> Presets;
496 Если (URenderGrid* Grid = GetTypedOuter<URenderGrid>(); IsValid(Grid))
498   Если (URenderGridPropsSourceRemoteControl* PropsSource = Grid->GetPropsSource<URenderGridPropsSourceRemoteControl>(); IsValid(PropsSource))
500     Если (URemoteControlPreset* Preset = PropsSource->GetRemoteControlPreset(); IsValid(Preset))
502       Вызывает Presets.Add(Preset)
518 Возвращает Presets
```

<a id="sym-319621"></a>

## URenderGridJob::HasStoredRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 521 · function

```
bool URenderGridJob::HasStoredRemoteControlValueBytes(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity) const
```

AST · строки 521–529

```
523 Если (!RemoteControlEntity.IsValid())
525   Возвращает false
528 Возвращает HasStoredRemoteControlValueBytes(RemoteControlEntity->GetId())
```

<a id="sym-319622"></a>

## URenderGridJob::GetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 531 · function

```
bool URenderGridJob::GetRemoteControlValueBytes(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,TArray<uint8> & OutBytes) const
```

AST · строки 531–551

```
533 Вызывает OutBytes.Empty()
534 Если (!RemoteControlEntity.IsValid())
536   Возвращает false
539 Если (FRenderGridRemoteControlPropertyData* DataPtr = RemoteControlValues.Find(RemoteControlEntity->GetId()))
541   Вызывает OutBytes.Append((*DataPtr).Bytes)
542   Возвращает true
545 Если (!URenderGridPropRemoteControl::GetValueOfEntity(RemoteControlEntity, OutBytes))
547   Возвращает false
549 Вызывает RemoteControlValues.Add(RemoteControlEntity->GetId(), FRenderGridRemoteControlPropertyData(TArray(OutBytes)))
550 Возвращает true
```

<a id="sym-319623"></a>

## URenderGridJob::SetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 553 · function

```
bool URenderGridJob::SetRemoteControlValueBytes(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

AST · строки 553–561

```
555 Если (!RemoteControlEntity.IsValid())
557   Возвращает false
560 Возвращает SetRemoteControlValueBytes(RemoteControlEntity->GetId(), Bytes)
```

<a id="sym-319624"></a>

## URenderGridJob::HasStoredRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 563 · function

```
bool URenderGridJob::HasStoredRemoteControlValueBytes(const FGuid & FieldId) const
```

AST · строки 563–571

```
565 Если (!FieldId.IsValid())
567   Возвращает false
570 Возвращает !!RemoteControlValues.Find(FieldId)
```

<a id="sym-319625"></a>

## URenderGridJob::GetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 573 · function

```
bool URenderGridJob::GetRemoteControlValueBytes(const FGuid & FieldId,TArray<uint8> & OutBytes) const
```

AST · строки 573–609

```
575 Вызывает OutBytes.Empty()
576 Если (!FieldId.IsValid())
578   Возвращает false
581 Если (FRenderGridRemoteControlPropertyData* DataPtr = RemoteControlValues.Find(FieldId))
583   Вызывает OutBytes.Append((*DataPtr).Bytes)
584   Возвращает true
587 Объявляет — TSharedPtr<FRemoteControlEntity> RemoteControlEntity;
588 Перебор — for (URemoteControlPreset* RemoteControlPreset : GetRemoteControlPresets())
590   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
592     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
594       Если (Prop->GetId() == FieldId)
596         Записывает в RemoteControlEntity значение Prop
597         Выходит из ближайшего цикла или switch — break;
603 Если (!RemoteControlEntity.IsValid() || !URenderGridPropRemoteControl::GetValueOfEntity(RemoteControlEntity, OutBytes))
605   Возвращает false
607 Вызывает RemoteControlValues.Add(FieldId, FRenderGridRemoteControlPropertyData(TArray(OutBytes)))
608 Возвращает true
```

<a id="sym-319626"></a>

## URenderGridJob::SetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 611 · function

```
bool URenderGridJob::SetRemoteControlValueBytes(const FGuid & FieldId,const TArray<uint8> & Bytes)
```

AST · строки 611–620

```
613 Если (!FieldId.IsValid())
615   Возвращает false
618 Вызывает RemoteControlValues.Add(FieldId, FRenderGridRemoteControlPropertyData(TArray(Bytes)))
619 Возвращает true
```

<a id="sym-319627"></a>

## URenderGridJob::GetRemoteControlValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 622 · function

```
bool URenderGridJob::GetRemoteControlValue(const FGuid & FieldId,FString & Json) const
```

AST · строки 622–632

```
624 Вызывает Json.Empty()
625 Объявляет — TArray<uint8> Bytes;
626 Если (!GetRemoteControlValueBytes(FieldId, Bytes))
628   Возвращает false
630 Вызывает Json.Append(UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueJsonFromBytes(Bytes))
631 Возвращает true
```

<a id="sym-319628"></a>

## URenderGridJob::SetRemoteControlValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 634 · function

```
bool URenderGridJob::SetRemoteControlValue(const FGuid & FieldId,const FString & Json)
```

AST · строки 634–642

```
636 Объявляет — TArray<uint8> Bytes;
637 Если (!GetRemoteControlValueBytes(FieldId, Bytes))
639   Возвращает false
641 Возвращает SetRemoteControlValueBytes(FieldId, UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueBytesFromJson(Bytes, Json))
```

<a id="sym-319629"></a>

## URenderGridJob::GetRemoteControlFieldIdFromLabel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 644 · function

```
bool URenderGridJob::GetRemoteControlFieldIdFromLabel(const FString & Label,FGuid & FieldId) const
```

AST · строки 644–657

```
646 Вызывает FieldId.Invalidate()
647 Объявляет — const FName LabelName = FName(Label);
648 Перебор — for (URemoteControlPreset* RemoteControlPreset : GetRemoteControlPresets())
650   Если (const FGuid RemoteControlFieldId = RemoteControlPreset->GetExposedEntityId(LabelName); RemoteControlFieldId.IsValid())
652     Записывает в FieldId значение RemoteControlFieldId
653     Возвращает true
656 Возвращает false
```

<a id="sym-319630"></a>

## URenderGridJob::GetRemoteControlLabelFromFieldId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 659 · function

```
bool URenderGridJob::GetRemoteControlLabelFromFieldId(const FGuid & FieldId,FString & Label) const
```

AST · строки 659–677

```
661 Вызывает Label.Empty()
662 Перебор — for (URemoteControlPreset* RemoteControlPreset : GetRemoteControlPresets())
664   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
666     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
668       Если (Prop->GetId() == FieldId)
670         Записывает в Label значение Prop->GetLabel().ToString()
671         Возвращает true
676 Возвращает false
```

<a id="sym-319631"></a>

## URenderGridJob::GetRemoteControlValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 679 · function

```
TMap<FGuid,FString> URenderGridJob::GetRemoteControlValues() const
```

AST · строки 679–696

```
681 Объявляет — TMap<FGuid, FString> Result;
682 Перебор — for (URemoteControlPreset* RemoteControlPreset : GetRemoteControlPresets())
684   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
686     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
688       Если (FString Json; GetRemoteControlValue(Prop->GetId(), Json))
690         Вызывает Result.Add(Prop->GetId(), Json)
695 Возвращает Result
```

<a id="sym-319632"></a>

## URenderGrid::URenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 699 · function

```
URenderGrid::URenderGrid()
```

AST · строки 699–710

```
700 Инициализирует — : Guid(FGuid::NewGuid()) , Settings(CreateDefaultSubobject<URenderGridSettings>(TEXT("RenderGridSettings"))) , Defaults(CreateDefaultSubobject<URenderGridDefaults>(TEXT("RenderGridDefaults"))) , bExecutingBlueprintEvent(false)
705 Вызывает SetFlags(RF_Public)
706 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_DefaultSubObject))
708   Вызывает ClearFlags(RF_Transactional)
```

<a id="sym-319633"></a>

## URenderGrid::ToDebugString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 712 · function

```
FString URenderGrid::ToDebugString() const
```

AST · строки 712–715

```
714 Возвращает UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(ToDebugJson(), true)
```

<a id="sym-319634"></a>

## URenderGrid::ToDebugJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 717 · function

```
TSharedPtr<FJsonValue> URenderGrid::ToDebugJson() const
```

AST · строки 717–766

```
719 Объявляет — TSharedPtr<FJsonObject> Root = MakeShareable(new FJsonObject());
721 Вызывает Root->SetStringField(TEXT("Class"), GetParentNativeClass(GetClass())->GetName())
722 Вызывает Root->SetStringField(TEXT("Object"), GetName())
725 Объявляет — FString Path = GetPathNameSafe(HasAnyFlags(RF_ClassDefaultObject) ? this : GetClass()->GetDefaultObject(true));
726 Если (FString PathLeft, PathRight; Path.Split(TEXT("."), &PathLeft, &PathRight, ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromEnd))
728   Объявляет — FString Name = PathLeft;
729   Если (FString NameLeft, NameRight; Name.Split(TEXT("/"), &NameLeft, &NameRight, ESearchCase::Type::IgnoreCase, ESearchDir::Type::FromEnd))
731     Записывает в Name значение NameRight
733   Записывает в Path значение PathLeft + TEXT(".") + Name
735 Вызывает Root->SetStringField(TEXT("Path"), Path)
738 Вызывает Root->SetStringField(TEXT("Guid"), GetGuid().ToString())
741 Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject());
742 Вызывает Object->SetStringField(TEXT("PropsSourceType"), UEnum::GetDisplayValueAsText(GetPropsSourceType()).ToString())
743 Вызывает Object->SetStringField(TEXT("PropsSourceOrigin"), GetPathNameSafe(GetPropsSourceOrigin()))
744 Вызывает Root->SetObjectField(TEXT("Settings"), Object)
748 Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject());
749 Вызывает Object->SetStringField(TEXT("LevelSequence"), GetPathNameSafe(GetDefaultLevelSequence()))
750 Вызывает Object->SetStringField(TEXT("RenderPreset"), GetPathNameSafe(GetDefaultRenderPreset()))
751 Вызывает Object->SetStringField(TEXT("OutputDirectory"), GetDefaultOutputDirectory())
752 Вызывает Object->SetStringField(TEXT("OutputDirectory"), GetDefaultOutputDirectory())
753 Вызывает Root->SetObjectField(TEXT("Defaults"), Object)
757 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
758 Перебор — for (URenderGridJob* Job : GetRenderGridJobs())
760   Вызывает Array.Add(Job->ToDebugJson())
762 Вызывает Root->SetArrayField(TEXT("Jobs"), Array)
765 Возвращает MakeShareable(new FJsonValueObject(Root))
```

<a id="sym-319635"></a>

## URenderGrid::GetWorld

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 768 · function

```
UWorld * URenderGrid::GetWorld() const
```

AST · строки 768–803

```
770 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
772   Если (Context.WorldType == EWorldType::PIE)
774     Возвращает Context.World()
778 Если (IsValid(GWorld))
780   Возвращает GWorld
783 Если (UWorld* CachedWorld = CachedWorldWeakPtr.Get(); IsValid(CachedWorld))
785   Возвращает CachedWorld
787 Объявляет — UObject* Outer = GetOuter();
788 Цикл с условием — while (IsValid(Outer))
790   Если (UWorld* World = Cast<UWorld>(Outer); IsValid(World))
792     Записывает в CachedWorldWeakPtr значение World
793     Возвращает World
795   Если (UWorld* World = Outer->GetWorld(); IsValid(World))
797     Записывает в CachedWorldWeakPtr значение World
798     Возвращает World
800   Записывает в Outer значение Outer->GetOuter()
802 Возвращает nullptr
```

<a id="sym-319636"></a>

## URenderGrid::PreSave

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 805 · function

```
void URenderGrid::PreSave(FObjectPreSaveContext SaveContext)
```

Передаёт управление Super::PreSave с аргументами SaveContext. Сам вызов записан как отдельная инструкция.

AST · строки 805–808

```
807 Вызывает Super::PreSave(SaveContext)
```

<a id="sym-319637"></a>

## URenderGrid::PostLoad

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 810 · function

```
void URenderGrid::PostLoad()
```

AST · строки 810–843

```
812 Вызывает Super::PostLoad()
814 Вызывает SetFlags(RF_Public)
816 Если (!IsValid(Settings))
818   Записывает в Settings значение NewObject<URenderGridSettings>(this, TEXT("RenderGridSettings"))
820 Вызывает Settings->SetFlags(RF_Public | RF_Transactional)
821 Если (Settings->PropsSourceType == ERenderGridPropsSourceType::Local)
823   Записывает в Settings->PropsSourceType значение ERenderGridPropsSourceType::RemoteControl
826 Если (!IsValid(Defaults))
828   Записывает в Defaults значение NewObject<URenderGridDefaults>(this, TEXT("RenderGridDefaults"))
830 Вызывает Defaults->SetFlags(RF_Public | RF_Transactional)
832 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_DefaultSubObject))
834   Вызывает ClearFlags(RF_Transactional)
836 Перебор — for (const TObjectPtr<URenderGridJob>& Job : RenderGridJobs)
838   Если (IsValid(Job))
840     Вызывает Job->SetFlags(RF_Public | RF_Transactional)
```

<a id="sym-319638"></a>

## URenderGrid::CopyJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 845 · function

```
void URenderGrid::CopyJobs(URenderGrid * From)
```

AST · строки 845–852

```
847 Если (!IsValid(From))
849   Завершает вызов без значения
851 Вызывает SetRenderGridJobs(From->GetRenderGridJobs())
```

<a id="sym-319639"></a>

## URenderGrid::CopyAllPropertiesExceptJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 854 · function

```
void URenderGrid::CopyAllPropertiesExceptJobs(URenderGrid * From)
```

AST · строки 854–869

```
856 Если (!IsValid(From))
858   Завершает вызов без значения
860 Цикл — for (FProperty* Property = StaticClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
862   Если (!Property->HasAnyPropertyFlags(CPF_Transient | CPF_DuplicateTransient) && !Property->GetName().Equals("RenderGridJobs") && !Property->GetName().Equals("Defaults") && !Property->GetName().Equals("Settings"))
864     Вызывает Property->CopyCompleteValue(Property->ContainerPtrToValuePtr<void>(this), Property->ContainerPtrToValuePtr<void>(From))
867 Вызывает Defaults->CopyValuesFrom(From->GetDefaultsObject())
868 Вызывает Settings->CopyValuesFrom(From->GetSettingsObject())
```

<a id="sym-319640"></a>

## URenderGrid::CopyAllProperties

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 871 · function

```
void URenderGrid::CopyAllProperties(URenderGrid * From)
```

AST · строки 871–879

```
873 Если (!IsValid(From))
875   Завершает вызов без значения
877 Вызывает CopyJobs(From)
878 Вызывает CopyAllPropertiesExceptJobs(From)
```

<a id="sym-319641"></a>

## URenderGrid::CopyAllUserVariables

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 881 · function

```
void URenderGrid::CopyAllUserVariables(URenderGrid * From)
```

AST · строки 881–897

```
883 Если (!IsValid(From))
885   Завершает вызов без значения
887 Если (From->GetClass()->IsChildOf(GetClass()))
889   Цикл — for (FProperty* Property = GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
891     Если (!StaticClass()->HasProperty(Property))
893       Вызывает Property->CopyCompleteValue(Property->ContainerPtrToValuePtr<void>(this), Property->ContainerPtrToValuePtr<void>(From))
```

<a id="sym-319642"></a>

## URenderGrid::BeginEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 899 · function

```
void URenderGrid::BeginEditor()
```

AST · строки 899–904

```
901 Записывает в bExecutingBlueprintEvent значение true
902 Вызывает ReceiveBeginEditor()
903 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319643"></a>

## URenderGrid::EndEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 906 · function

```
void URenderGrid::EndEditor()
```

AST · строки 906–911

```
908 Записывает в bExecutingBlueprintEvent значение true
909 Вызывает ReceiveEndEditor()
910 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319644"></a>

## URenderGrid::Tick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 913 · function

```
void URenderGrid::Tick(float DeltaTime)
```

AST · строки 913–918

```
915 Записывает в bExecutingBlueprintEvent значение true
916 Вызывает ReceiveTick(DeltaTime)
917 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319645"></a>

## URenderGrid::BeginBatchRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 920 · function

```
void URenderGrid::BeginBatchRender(URenderGridQueue * Queue)
```

AST · строки 920–925

```
922 Записывает в bExecutingBlueprintEvent значение true
923 Вызывает ReceiveBeginBatchRender(Queue)
924 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319646"></a>

## URenderGrid::EndBatchRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 927 · function

```
void URenderGrid::EndBatchRender(URenderGridQueue * Queue)
```

AST · строки 927–932

```
929 Записывает в bExecutingBlueprintEvent значение true
930 Вызывает ReceiveEndBatchRender(Queue)
931 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319647"></a>

## URenderGrid::BeginJobRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 934 · function

```
void URenderGrid::BeginJobRender(URenderGridQueue * Queue,URenderGridJob * Job)
```

AST · строки 934–939

```
936 Записывает в bExecutingBlueprintEvent значение true
937 Вызывает ReceiveBeginJobRender(Queue, Job)
938 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319648"></a>

## URenderGrid::EndJobRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 941 · function

```
void URenderGrid::EndJobRender(URenderGridQueue * Queue,URenderGridJob * Job)
```

AST · строки 941–946

```
943 Записывает в bExecutingBlueprintEvent значение true
944 Вызывает ReceiveEndJobRender(Queue, Job)
945 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319649"></a>

## URenderGrid::BeginViewportRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 948 · function

```
void URenderGrid::BeginViewportRender(URenderGridJob * Job)
```

AST · строки 948–953

```
950 Записывает в bExecutingBlueprintEvent значение true
951 Вызывает ReceiveBeginViewportRender(Job)
952 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319650"></a>

## URenderGrid::EndViewportRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 955 · function

```
void URenderGrid::EndViewportRender(URenderGridJob * Job)
```

AST · строки 955–960

```
957 Записывает в bExecutingBlueprintEvent значение true
958 Вызывает ReceiveEndViewportRender(Job)
959 Записывает в bExecutingBlueprintEvent значение false
```

<a id="sym-319651"></a>

## URenderGrid::RunRenderJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 962 · function

```
URenderGridQueue * URenderGrid::RunRenderJobs(const TArray<URenderGridJob * > & Jobs,const FRenderGridRunRenderJobsDefaultObjectCallback & DefaultObjectCallback,const FRenderGridRunRenderJobsCallback & Callback)
```

AST · строки 962–995

```
964 Если (!HasAnyFlags(RF_ClassDefaultObject))
966   Если (URenderGrid* DefaultObject = Cast<URenderGrid>(GetClass()->GetDefaultObject(true)); IsValid(DefaultObject))
968     Вызывает CopyAllProperties(DefaultObject)
969     Вызывает CopyAllUserVariables(DefaultObject)
970     Если (DefaultObjectCallback.IsBound())
972       Возвращает DefaultObjectCallback.Execute(DefaultObject, Jobs)
975   Возвращает nullptr
978 Объявляет — TArray<URenderGridJob*> JobsToRender;
979 Перебор — for (URenderGridJob* Job : Jobs)
981   Если (IsValid(Job) && HasRenderGridJob(Job))
983     Вызывает JobsToRender.Add(Job)
986 Если (Callback.IsBound())
988   Если (URenderGridQueue* RenderQueue = Callback.Execute(this, Jobs); IsValid(RenderQueue))
990     Вызывает RenderQueue->Execute()
991     Возвращает RenderQueue
994 Возвращает nullptr
```

<a id="sym-319652"></a>

## URenderGrid::Render

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 997 · function

```
URenderGridQueue * URenderGrid::Render()
```

AST · строки 997–1000

```
999 Возвращает RenderJobs(GetEnabledRenderGridJobs())
```

<a id="sym-319653"></a>

## URenderGrid::RenderJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1002 · function

```
URenderGridQueue * URenderGrid::RenderJob(URenderGridJob * Job)
```

Возвращает результат RenderJobs с аргументами {Job}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1002–1005

```
1004 Возвращает RenderJobs({Job})
```

<a id="sym-319654"></a>

## URenderGrid::RenderJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1007 · function

```
URenderGridQueue * URenderGrid::RenderJobs(const TArray<URenderGridJob * > & Jobs)
```

AST · строки 1007–1018

```
1009 Возвращает RunRenderJobs( Jobs, FRenderGridRunRenderJobsDefaultObjectCallback::CreateLambda([](URenderGrid* InDefaultObject, const TArray<URenderGridJob*>& InJobs) -> URenderGridQueue* { return InDefaultObject->RenderJobs(InJobs); }), FRenderGridRunRenderJobsCallback::CreateLambda([](URenderGrid* InThis, const TArray<URenderGridJob*>& InJobs) -> URenderGridQueue* { return UE::RenderGrid::IRenderGridModule::Get().GetManager().CreateBatchRenderQueue(InThis, InJobs); }) )
```

<a id="sym-319655"></a>

## URenderGrid::RenderJobs::__anon5d7e40130102

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1011 · function

```
URenderGridQueue * URenderGrid::RenderJobs::__anon5d7e40130102(URenderGrid* InDefaultObject, const TArray<URenderGridJob*>& InJobs)
```

Лямбда AST · строки 1011–1013

```
1011 Захват лямбды — []
1012 Возвращает InDefaultObject->RenderJobs(InJobs)
```

<a id="sym-319656"></a>

## URenderGrid::RenderJobs::__anon5d7e40130202

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1014 · function

```
URenderGridQueue * URenderGrid::RenderJobs::__anon5d7e40130202(URenderGrid* InThis, const TArray<URenderGridJob*>& InJobs)
```

Лямбда AST · строки 1014–1016

```
1014 Захват лямбды — []
1015 Возвращает UE::RenderGrid::IRenderGridModule::Get().GetManager().CreateBatchRenderQueue(InThis, InJobs)
```

<a id="sym-319657"></a>

## URenderGrid::RenderSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1020 · function

```
URenderGridQueue * URenderGrid::RenderSingleFrame(const int32 Frame)
```

AST · строки 1020–1023

```
1022 Возвращает RenderJobsSingleFrame(GetEnabledRenderGridJobs(), Frame)
```

<a id="sym-319658"></a>

## URenderGrid::RenderJobSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1025 · function

```
URenderGridQueue * URenderGrid::RenderJobSingleFrame(URenderGridJob * Job,const int32 Frame)
```

Возвращает результат RenderJobsSingleFrame с аргументами {Job}, Frame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1025–1028

```
1027 Возвращает RenderJobsSingleFrame({Job}, Frame)
```

<a id="sym-319659"></a>

## URenderGrid::RenderJobsSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1030 · function

```
URenderGridQueue * URenderGrid::RenderJobsSingleFrame(const TArray<URenderGridJob * > & Jobs,const int32 Frame)
```

AST · строки 1030–1041

```
1032 Возвращает RunRenderJobs( Jobs, FRenderGridRunRenderJobsDefaultObjectCallback::CreateLambda([Frame](URenderGrid* InDefaultObject, const TArray<URenderGridJob*>& InJobs) -> URenderGridQueue* { return InDefaultObject->RenderJobsSingleFrame(InJobs, Frame); }), FRenderGridRunRenderJobsCallback::CreateLambda([Frame](URenderGrid* InThis, const TArray<URenderGridJob*>& InJobs) -> URenderGridQueue* { return UE::RenderGrid::IRenderGridModule::Get().GetManager().CreateBatchRenderQueueSingleFrame(InThis, InJobs, Frame); }) )
```

<a id="sym-319660"></a>

## URenderGrid::RenderJobsSingleFrame::__anon5d7e40130302

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1034 · function

```
URenderGridQueue * URenderGrid::RenderJobsSingleFrame::__anon5d7e40130302(URenderGrid* InDefaultObject, const TArray<URenderGridJob*>& InJobs)
```

Лямбда AST · строки 1034–1036

```
1034 Захват лямбды — [Frame]
1035 Возвращает InDefaultObject->RenderJobsSingleFrame(InJobs, Frame)
```

<a id="sym-319661"></a>

## URenderGrid::RenderJobsSingleFrame::__anon5d7e40130402

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1037 · function

```
URenderGridQueue * URenderGrid::RenderJobsSingleFrame::__anon5d7e40130402(URenderGrid* InThis, const TArray<URenderGridJob*>& InJobs)
```

Лямбда AST · строки 1037–1039

```
1037 Захват лямбды — [Frame]
1038 Возвращает UE::RenderGrid::IRenderGridModule::Get().GetManager().CreateBatchRenderQueueSingleFrame(InThis, InJobs, Frame)
```

<a id="sym-319662"></a>

## URenderGrid::RenderSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1043 · function

```
URenderGridQueue * URenderGrid::RenderSingleFramePosition(const double FramePosition)
```

AST · строки 1043–1046

```
1045 Возвращает RenderJobsSingleFramePosition(GetEnabledRenderGridJobs(), FramePosition)
```

<a id="sym-319663"></a>

## URenderGrid::RenderJobSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1048 · function

```
URenderGridQueue * URenderGrid::RenderJobSingleFramePosition(URenderGridJob * Job,const double FramePosition)
```

Возвращает результат RenderJobsSingleFramePosition с аргументами {Job}, FramePosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1048–1051

```
1050 Возвращает RenderJobsSingleFramePosition({Job}, FramePosition)
```

<a id="sym-319664"></a>

## URenderGrid::RenderJobsSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1053 · function

```
URenderGridQueue * URenderGrid::RenderJobsSingleFramePosition(const TArray<URenderGridJob * > & Jobs,const double FramePosition)
```

AST · строки 1053–1064

```
1055 Возвращает RunRenderJobs( Jobs, FRenderGridRunRenderJobsDefaultObjectCallback::CreateLambda([FramePosition](URenderGrid* InDefaultObject, const TArray<URenderGridJob*>& InJobs) -> URenderGridQueue* { return InDefaultObject->RenderJobsSingleFramePosition(InJobs, FramePosition); }), FRenderGridRunRenderJobsCallback::CreateLambda([FramePosition](URenderGrid* InThis, const TArray<URenderGridJob*>& InJobs) -> URenderGridQueue* { return UE::RenderGrid::IRenderGridModule::Get().GetManager().CreateBatchRenderQueueSingleFramePosition(InThis, InJobs, FramePosition); }) )
```

<a id="sym-319665"></a>

## URenderGrid::RenderJobsSingleFramePosition::__anon5d7e40130502

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1057 · function

```
URenderGridQueue * URenderGrid::RenderJobsSingleFramePosition::__anon5d7e40130502(URenderGrid* InDefaultObject, const TArray<URenderGridJob*>& InJobs)
```

Лямбда AST · строки 1057–1059

```
1057 Захват лямбды — [FramePosition]
1058 Возвращает InDefaultObject->RenderJobsSingleFramePosition(InJobs, FramePosition)
```

<a id="sym-319666"></a>

## URenderGrid::RenderJobsSingleFramePosition::__anon5d7e40130602

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1060 · function

```
URenderGridQueue * URenderGrid::RenderJobsSingleFramePosition::__anon5d7e40130602(URenderGrid* InThis, const TArray<URenderGridJob*>& InJobs)
```

Лямбда AST · строки 1060–1062

```
1060 Захват лямбды — [FramePosition]
1061 Возвращает UE::RenderGrid::IRenderGridModule::Get().GetManager().CreateBatchRenderQueueSingleFramePosition(InThis, InJobs, FramePosition)
```

<a id="sym-319667"></a>

## URenderGrid::GetLevel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1066 · function

```
TSoftObjectPtr<UWorld> URenderGrid::GetLevel() const
```

AST · строки 1066–1069

```
1068 Возвращает Settings->Level
```

<a id="sym-319668"></a>

## URenderGrid::SetPropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1071 · function

```
void URenderGrid::SetPropsSource(ERenderGridPropsSourceType InPropsSourceType,UObject * InPropsSourceOrigin)
```

AST · строки 1071–1081

```
1073 Если (InPropsSourceType == ERenderGridPropsSourceType::RemoteControl)
1075   Записывает в Settings->PropsSourceType значение InPropsSourceType
1076   Записывает в Settings->PropsSourceOrigin_RemoteControl значение Cast<URemoteControlPreset>(InPropsSourceOrigin)
1077   Завершает вызов без значения
1079 Записывает в Settings->PropsSourceType значение ERenderGridPropsSourceType::RemoteControl
1080 Записывает в Settings->PropsSourceOrigin_RemoteControl значение nullptr
```

<a id="sym-319669"></a>

## URenderGrid::GetPropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1083 · function

```
URenderGridPropsSourceBase * URenderGrid::GetPropsSource() const
```

AST · строки 1083–1093

```
1085 Объявляет — UObject* PropsSourceOrigin = GetPropsSourceOrigin();
1086 Если (!IsValid(Settings->CachedPropsSource) || (Settings->CachedPropsSourceType != Settings->PropsSourceType) || (Settings->CachedPropsSourceOriginWeakPtr.Get() != PropsSourceOrigin))
1088   Записывает в Settings->CachedPropsSourceType значение Settings->PropsSourceType
1089   Записывает в Settings->CachedPropsSourceOriginWeakPtr значение PropsSourceOrigin
1090   Записывает в Settings->CachedPropsSource значение UE::RenderGrid::IRenderGridModule::Get().CreatePropsSource(Settings->PropsSourceType, PropsSourceOrigin)
1092 Возвращает Settings->CachedPropsSource
```

<a id="sym-319670"></a>

## URenderGrid::GetPropsSourceOrigin

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1095 · function

```
UObject * URenderGrid::GetPropsSourceOrigin() const
```

AST · строки 1095–1102

```
1097 Если (Settings->PropsSourceType == ERenderGridPropsSourceType::RemoteControl)
1099   Возвращает Settings->PropsSourceOrigin_RemoteControl
1101 Возвращает nullptr
```

<a id="sym-319671"></a>

## URenderGrid::GetDefaultRenderPresetOutputSettings

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1104 · function

```
UMoviePipelineOutputSetting * URenderGrid::GetDefaultRenderPresetOutputSettings() const
```

AST · строки 1104–1126

```
1106 Если (!IsValid(Defaults->RenderPreset))
1108   Возвращает nullptr
1110 Перебор — for (UMoviePipelineSetting* MovieSettings : Defaults->RenderPreset->FindSettingsByClass(UMoviePipelineOutputSetting::StaticClass(), false))
1112   Если (!IsValid(MovieSettings))
1114     Переходит к следующей итерации — continue;
1116   Если (UMoviePipelineOutputSetting* MovieOutputSettings = Cast<UMoviePipelineOutputSetting>(MovieSettings))
1118     Если (!MovieOutputSettings->IsEnabled())
1120       Переходит к следующей итерации — continue;
1122     Возвращает MovieOutputSettings
1125 Возвращает nullptr
```

<a id="sym-319672"></a>

## URenderGrid::GetDefaultOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1128 · function

```
FString URenderGrid::GetDefaultOutputDirectory() const
```

Возвращает результат UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory с аргументами Defaults->OutputDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1131

```
1130 Возвращает UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory(Defaults->OutputDirectory)
```

<a id="sym-319673"></a>

## URenderGrid::SetDefaultOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1133 · function

```
void URenderGrid::SetDefaultOutputDirectory(const FString & NewOutputDirectory)
```

AST · строки 1133–1136

```
1135 Записывает в Defaults->OutputDirectory значение UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory(NewOutputDirectory)
```

<a id="sym-319674"></a>

## URenderGrid::ClearRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1138 · function

```
void URenderGrid::ClearRenderGridJobs()
```

Передаёт управление RenderGridJobs.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает RenderGridJobs.Empty()
```

<a id="sym-319675"></a>

## URenderGrid::SetRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1143 · function

```
void URenderGrid::SetRenderGridJobs(const TArray<URenderGridJob * > & Jobs)
```

AST · строки 1143–1150

```
1145 Вызывает RenderGridJobs.Empty()
1146 Перебор — for (URenderGridJob* Job : Jobs)
1148   Вызывает AddRenderGridJob(Job)
```

<a id="sym-319676"></a>

## URenderGrid::AddRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1152 · function

```
void URenderGrid::AddRenderGridJob(URenderGridJob * Job)
```

AST · строки 1152–1158

```
1154 Если (IsValid(Job))
1156   Вызывает RenderGridJobs.Add(Job)
```

<a id="sym-319677"></a>

## URenderGrid::RemoveRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1160 · function

```
void URenderGrid::RemoveRenderGridJob(URenderGridJob * Job)
```

Передаёт управление RenderGridJobs.Remove с аргументами Job. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1163

```
1162 Вызывает RenderGridJobs.Remove(Job)
```

<a id="sym-319678"></a>

## URenderGrid::InsertRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1165 · function

```
void URenderGrid::InsertRenderGridJob(URenderGridJob * Job,int32 Index)
```

AST · строки 1165–1171

```
1167 Если (IsValid(Job))
1169   Вызывает RenderGridJobs.Insert(Job, Index)
```

<a id="sym-319679"></a>

## URenderGrid::HasRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1173 · function

```
bool URenderGrid::HasRenderGridJob(URenderGridJob * Job) const
```

AST · строки 1173–1176

```
1175 Возвращает (RenderGridJobs.Find(Job) != INDEX_NONE)
```

<a id="sym-319680"></a>

## URenderGrid::GetIndexOfRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1178 · function

```
int32 URenderGrid::GetIndexOfRenderGridJob(URenderGridJob * Job) const
```

Возвращает результат RenderGridJobs.Find с аргументами Job. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1181

```
1180 Возвращает RenderGridJobs.Find(Job)
```

<a id="sym-319681"></a>

## URenderGrid::GetRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1183 · function

```
TArray<URenderGridJob * > URenderGrid::GetRenderGridJobs() const
```

AST · строки 1183–1195

```
1185 Объявляет — TArray<URenderGridJob*> Result;
1186 Перебор — for (URenderGridJob* Job : RenderGridJobs)
1188   Если (!IsValid(Job))
1190     Переходит к следующей итерации — continue;
1192   Вызывает Result.Add(Job)
1194 Возвращает Result
```

<a id="sym-319682"></a>

## URenderGrid::GetEnabledRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1197 · function

```
TArray<URenderGridJob * > URenderGrid::GetEnabledRenderGridJobs() const
```

AST · строки 1197–1212

```
1199 Объявляет — TArray<URenderGridJob*> Result;
1200 Перебор — for (URenderGridJob* Job : RenderGridJobs)
1202   Если (!IsValid(Job))
1204     Переходит к следующей итерации — continue;
1206   Если (Job->GetIsEnabled())
1208     Вызывает Result.Add(Job)
1211 Возвращает Result
```

<a id="sym-319683"></a>

## URenderGrid::GetDisabledRenderGridJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1214 · function

```
TArray<URenderGridJob * > URenderGrid::GetDisabledRenderGridJobs() const
```

AST · строки 1214–1229

```
1216 Объявляет — TArray<URenderGridJob*> Result;
1217 Перебор — for (URenderGridJob* Job : RenderGridJobs)
1219   Если (!IsValid(Job))
1221     Переходит к следующей итерации — continue;
1223   Если (!Job->GetIsEnabled())
1225     Вызывает Result.Add(Job)
1228 Возвращает Result
```

<a id="sym-319684"></a>

## URenderGrid::InsertRenderGridJobBefore

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1231 · function

```
void URenderGrid::InsertRenderGridJobBefore(URenderGridJob * Job,URenderGridJob * BeforeJob)
```

AST · строки 1231–1245

```
1233 Если (IsValid(Job))
1235   Объявляет — const TArray<TObjectPtr<URenderGridJob>>::SizeType Index = RenderGridJobs.Find(BeforeJob);
1236   Если (Index == INDEX_NONE)
1238     Вызывает RenderGridJobs.Add(Job)
1240   Иначе
1242     Вызывает RenderGridJobs.Insert(Job, Index)
```

<a id="sym-319685"></a>

## URenderGrid::InsertRenderGridJobAfter

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1247 · function

```
void URenderGrid::InsertRenderGridJobAfter(URenderGridJob * Job,URenderGridJob * AfterJob)
```

AST · строки 1247–1261

```
1249 Если (IsValid(Job))
1251   Объявляет — const TArray<TObjectPtr<URenderGridJob>>::SizeType Index = RenderGridJobs.Find(AfterJob);
1252   Если (Index == INDEX_NONE)
1254     Вызывает RenderGridJobs.Add(Job)
1256   Иначе
1258     Вызывает RenderGridJobs.Insert(Job, Index + 1)
```

<a id="sym-319686"></a>

## URenderGrid::GenerateUniqueRandomJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1263 · function

```
FString URenderGrid::GenerateUniqueRandomJobId()
```

AST · строки 1263–1293

```
1265 Объявляет — TArray<uint8> ByteArray;
1268 Объявляет — const int64 Value = FDateTime::UtcNow().GetTicks();
1269 Объявляет — bool Add = false;
1270 Цикл — for (int32 i = 56; i >= 0; i -= 8)
1272   Если (!Add)
1274     Если ((Value >> i) <= 0)
1277       Переходит к следующей итерации — continue;
1279     Записывает в Add значение true
1281   Вызывает ByteArray.Add(Value >> i)
1286 Цикл — for (int32 i = 1; i <= 16; i++)
1288   Вызывает ByteArray.Add(FMath::Rand() & 0xff)
1292 Возвращает FBase64::Encode(ByteArray).Replace(TEXT("="), TEXT("")).Replace(TEXT("/"), TEXT("_")).Replace(TEXT("+"), TEXT("-"))
```

<a id="sym-319687"></a>

## URenderGrid::GenerateNextJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1295 · function

```
FString URenderGrid::GenerateNextJobId()
```

AST · строки 1295–1316

```
1297 Объявляет — int32 Max = 0;
1298 Перебор — for (URenderGridJob* Job : RenderGridJobs)
1300   Если (!IsValid(Job))
1302     Переходит к следующей итерации — continue;
1304   Объявляет — int32 Value = FCString::Atoi(*Job->GetJobId());
1305   Если (Value > Max)
1307     Записывает в Max значение Value
1310 Объявляет — FString Result = FString::FromInt(Max + 1);
1311 Цикл с условием — while (Result.Len() < UE::RenderGrid::FRenderGridManager::GeneratedIdCharacterLength)
1313   Записывает в Result значение TEXT("0") + Result
1315 Возвращает Result
```

<a id="sym-319688"></a>

## URenderGrid::DoesJobIdExist

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1318 · function

```
bool URenderGrid::DoesJobIdExist(const FString & JobId)
```

AST · строки 1318–1333

```
1320 Объявляет — const FString JobIdToLower = JobId.ToLower();
1321 Перебор — for (URenderGridJob* Job : RenderGridJobs)
1323   Если (!IsValid(Job))
1325     Переходит к следующей итерации — continue;
1327   Если (JobIdToLower == Job->GetJobId().ToLower())
1329     Возвращает true
1332 Возвращает false
```

<a id="sym-319689"></a>

## URenderGrid::CreateTempRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1335 · function

```
URenderGridJob * URenderGrid::CreateTempRenderGridJob()
```

AST · строки 1335–1359

```
1337 Объявляет — URenderGridJob* Job = NewObject<URenderGridJob>(this);
1338 Вызывает Job->SetJobId(GenerateUniqueRandomJobId())
1339 Вызывает Job->SetJobName(TEXT("New"))
1340 Вызывает Job->SetLevelSequence(Defaults->LevelSequence)
1341 Вызывает Job->SetRenderPreset(Defaults->RenderPreset)
1342 Вызывает Job->SetOutputDirectoryRaw(Defaults->OutputDirectory)
1344 Если (URenderGridPropsSourceRemoteControl* PropsSource = GetPropsSource<URenderGridPropsSourceRemoteControl>())
1346   Объявляет — TArray<uint8> Bytes;
1347   Перебор — for (URenderGridPropRemoteControl* Field : PropsSource->GetProps()->GetAllCasted())
1349     Если (Field->GetValue(Bytes))
1351       Если (const TSharedPtr<FRemoteControlEntity> FieldEntity = Field->GetRemoteControlEntity(); FieldEntity.IsValid())
1353         Вызывает Job->SetRemoteControlValueBytes(FieldEntity, Bytes)
1358 Возвращает Job
```

<a id="sym-319690"></a>

## URenderGrid::CreateAndAddNewRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1361 · function

```
URenderGridJob * URenderGrid::CreateAndAddNewRenderGridJob()
```

AST · строки 1361–1367

```
1363 Объявляет — URenderGridJob* Job = CreateTempRenderGridJob();
1364 Вызывает Job->SetJobId(GenerateNextJobId())
1365 Вызывает AddRenderGridJob(Job)
1366 Возвращает Job
```

<a id="sym-319691"></a>

## URenderGrid::DuplicateAndAddRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1369 · function

```
URenderGridJob * URenderGrid::DuplicateAndAddRenderGridJob(URenderGridJob * Job)
```

AST · строки 1369–1384

```
1371 Если (!IsValid(Job))
1373   Возвращает nullptr
1376 Если (URenderGridJob* DuplicateRenderGridJob = DuplicateObject(Job, this); IsValid(DuplicateRenderGridJob))
1378   Вызывает DuplicateRenderGridJob->GenerateNewGuid()
1379   Вызывает DuplicateRenderGridJob->SetJobId(GenerateNextJobId())
1380   Вызывает InsertRenderGridJobAfter(DuplicateRenderGridJob, Job)
1381   Возвращает DuplicateRenderGridJob
1383 Возвращает nullptr
```

<a id="sym-319692"></a>

## URenderGrid::ReorderRenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGrid.cpp, строка 1386 · function

```
bool URenderGrid::ReorderRenderGridJob(URenderGridJob * Job,URenderGridJob * DroppedOnJob,const bool bAfter)
```

AST · строки 1386–1403

```
1388 Если (!IsValid(Job) || !IsValid(DroppedOnJob) || !HasRenderGridJob(Job) || !HasRenderGridJob(DroppedOnJob))
1390   Возвращает false
1393 Вызывает RemoveRenderGridJob(Job)
1394 Если (bAfter)
1396   Вызывает InsertRenderGridJobAfter(Job, DroppedOnJob)
1398 Иначе
1400   Вызывает InsertRenderGridJobBefore(Job, DroppedOnJob)
1402 Возвращает true
```

<a id="sym-319693"></a>

## URenderGridBlueprintGeneratedClass::GetPersistentUberGraphFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridBlueprintGeneratedClass.cpp, строка 9 · function

```
uint8 * URenderGridBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

AST · строки 9–17

```
11 Если (!IsInGameThread())
14   Возвращает nullptr
16 Возвращает Super::GetPersistentUberGraphFrame(Obj, FuncToCheck)
```

<a id="sym-319694"></a>

## UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 9 · function

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueue(URenderGrid * Grid,const TArray<URenderGridJob * > & Jobs)
```

Границы Ctags · строки 9–21

```
11 Объявляет — FRenderGridQueueCreateArgs JobArgs;
12 Записывает в JobArgs.RenderGrid значение TStrongObjectPtr(Grid)
13 Вызывает JobArgs.RenderGridJobs.Append(Jobs)
14 Записывает в JobArgs.bIsBatchRender значение true
15 Объявляет — URenderGridQueue* NewRenderQueue = URenderGridQueue::Create(JobArgs);
16 Если (!IsValid(NewRenderQueue))
18   Возвращает nullptr
20 Возвращает NewRenderQueue
```

<a id="sym-319695"></a>

## UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 23 · function

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFrame(URenderGrid * Grid,const TArray<URenderGridJob * > & Jobs,const int32 Frame)
```

Границы Ctags · строки 23–37

```
25 Объявляет — FRenderGridQueueCreateArgs JobArgs;
26 Записывает в JobArgs.RenderGrid значение TStrongObjectPtr(Grid)
27 Вызывает JobArgs.RenderGridJobs.Append(Jobs)
28 Записывает в JobArgs.bIsBatchRender значение true
29 Записывает в JobArgs.bForceUseSequenceFrameRate значение true
30 Записывает в JobArgs.Frame значение Frame
31 Объявляет — URenderGridQueue* NewRenderQueue = URenderGridQueue::Create(JobArgs);
32 Если (!IsValid(NewRenderQueue))
34   Возвращает nullptr
36 Возвращает NewRenderQueue
```

<a id="sym-319696"></a>

## UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 39 · function

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::CreateBatchRenderQueueSingleFramePosition(URenderGrid * Grid,const TArray<URenderGridJob * > & Jobs,const double FramePosition)
```

Границы Ctags · строки 39–53

```
41 Объявляет — FRenderGridQueueCreateArgs JobArgs;
42 Записывает в JobArgs.RenderGrid значение TStrongObjectPtr(Grid)
43 Вызывает JobArgs.RenderGridJobs.Append(Jobs)
44 Записывает в JobArgs.bIsBatchRender значение true
45 Записывает в JobArgs.bForceUseSequenceFrameRate значение true
46 Записывает в JobArgs.FramePosition значение FramePosition
47 Объявляет — URenderGridQueue* NewRenderQueue = URenderGridQueue::Create(JobArgs);
48 Если (!IsValid(NewRenderQueue))
50   Возвращает nullptr
52 Возвращает NewRenderQueue
```

<a id="sym-319697"></a>

## UE::RenderGrid::FRenderGridManager::RenderPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 56 · function

```
URenderGridQueue * UE::RenderGrid::FRenderGridManager::RenderPreviewFrame(const FRenderGridManagerRenderPreviewFrameArgs & Args)
```

Границы Ctags · строки 56–137

```
58 Объявляет — const FRenderGridManagerRenderPreviewFrameArgsCallback Callback = Args.Callback;
60 Объявляет — URenderGrid* RenderGrid = Args.RenderGrid.Get();
61 Если (!IsValid(RenderGrid) || RenderGrid->GetLevel().IsNull() || !RenderGrid->GetLevel().IsValid())
63   Вызывает Callback.ExecuteIfBound(false)
64   Возвращает nullptr
67 Объявляет — URenderGridJob* RenderGridJob = Args.RenderGridJob.Get();
68 Если (!IsValid(RenderGridJob))
70   Вызывает Callback.ExecuteIfBound(false)
71   Возвращает nullptr
74 Объявляет — URenderGridJob* JobCopy = DuplicateObject(RenderGridJob, RenderGridJob->GetOuter());
75 Если (!IsValid(JobCopy))
77   Вызывает Callback.ExecuteIfBound(false)
78   Возвращает nullptr
81 Вызывает JobCopy->SetJobId(JobCopy->GetGuid().ToString(EGuidFormats::Base36Encoded))
83 Если (Args.Frame.IsSet())
85   Объявляет — constexpr int32 RenderFramesCount = 1;
87   Вызывает JobCopy->SetIsUsingCustomStartFrame(true)
88   Вызывает JobCopy->SetCustomStartFrame(Args.Frame.Get(0))
90   Вызывает JobCopy->SetIsUsingCustomEndFrame(true)
91   Вызывает JobCopy->SetCustomEndFrame(Args.Frame.Get(0))
93   Если (!JobCopy->SetSequenceEndFrame(JobCopy->GetSequenceStartFrame().Get(0) + 1) || !JobCopy->SetSequenceStartFrame(JobCopy->GetSequenceEndFrame().Get(0) - RenderFramesCount))
96     Вызывает Callback.ExecuteIfBound(false)
97     Возвращает nullptr
101 Вызывает JobCopy->SetIsUsingCustomResolution(true)
102 Вызывает JobCopy->SetCustomResolution(Args.Resolution)
104 Вызывает JobCopy->SetOutputDirectory(TmpRenderedFramesPath / (Args.Frame.IsSet() ? TEXT("PreviewFrame") : TEXT("PreviewFrames")))
106 Объявляет — FRenderGridQueueCreateArgs JobArgs;
107 Записывает в JobArgs.RenderGrid значение TStrongObjectPtr(RenderGrid)
108 Вызывает JobArgs.RenderGridJobs.Add(TStrongObjectPtr(JobCopy))
109 Записывает в JobArgs.bHeadless значение Args.bHeadless
110 Записывает в JobArgs.bForceOutputImage значение true
111 Записывает в JobArgs.bForceOnlySingleOutput значение true
112 Записывает в JobArgs.bForceUseSequenceFrameRate значение Args.Frame.IsSet()
113 Записывает в JobArgs.bEnsureSequentialFilenames значение true
114 Вызывает JobArgs.DisablePipelineSettingsClasses.Add(UMoviePipelineAntiAliasingSetting::StaticClass())
115 Вызывает JobArgs.DisablePipelineSettingsClasses.Add(UMoviePipelineHighResSetting::StaticClass())
117 Объявляет — URenderGridQueue* NewRenderQueue = URenderGridQueue::Create(JobArgs);
118 Если (!NewRenderQueue)
120   Вызывает Callback.ExecuteIfBound(false)
121   Возвращает nullptr
124 Объявляет — const FGuid JobId = JobCopy->GetGuid();
125 Объявляет — const TOptional<int32> StartFrameOfRender = (Args.Frame.IsSet() ? TOptional<int32>() : JobCopy->GetStartFrame());
126 Вызывает NewRenderQueue->OnExecuteFinished().AddLambda([this, Callback, JobId, StartFrameOfRender](URenderGridQueue* Queue, const bool bSuccess) { if (StartFrameOfRender.IsSet()) { StartFrameOfRenders.Add(JobId, StartFrameOfRender.Get(0)); } Callback.ExecuteIfBound(bSuccess); })
135 Вызывает NewRenderQueue->Execute()
136 Возвращает NewRenderQueue
```

<a id="sym-319698"></a>

## UE::RenderGrid::FRenderGridManager::RenderPreviewFrame::__anoncb9ad22e0102

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 127 · function

```
UE::RenderGrid::FRenderGridManager::RenderPreviewFrame::__anoncb9ad22e0102(URenderGridQueue* Queue, const bool bSuccess)
```

Лямбда AST · строки 127–133

```
126 Захват лямбды — [this, Callback, JobId, StartFrameOfRender]
128 Если (StartFrameOfRender.IsSet())
130   Вызывает StartFrameOfRenders.Add(JobId, StartFrameOfRender.Get(0))
132 Вызывает Callback.ExecuteIfBound(bSuccess)
```

<a id="sym-319699"></a>

## UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 139 · function

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame(URenderGridJob * Job,UTexture2D * ReusingTexture2D,bool & bOutReusedGivenTexture2D)
```

Границы Ctags · строки 139–161

```
141 Объявляет — static const FString PreviewFramesDir = TmpRenderedFramesPath / TEXT("PreviewFrame");
142 Если (!IsValid(Job))
144   Записывает в bOutReusedGivenTexture2D значение (ReusingTexture2D == nullptr)
145   Возвращает nullptr
147 Объявляет — const FString PreviewFramesSubDir = Job->GetGuid().ToString(EGuidFormats::Base36Encoded);
149 Объявляет — TArray<FString> ImagePaths = Private::FRenderGridUtils::GetFiles(PreviewFramesDir / PreviewFramesSubDir, true);
150 Вызывает ImagePaths.Sort()
151 Вызывает Algo::Reverse(ImagePaths)
152 Перебор — for (const FString& ImagePath : ImagePaths)
154   Если (UTexture2D* Texture = Private::FRenderGridUtils::GetImage(ImagePath, ReusingTexture2D, bOutReusedGivenTexture2D))
156     Возвращает Texture
159 Записывает в bOutReusedGivenTexture2D значение (ReusingTexture2D == nullptr)
160 Возвращает nullptr
```

<a id="sym-319700"></a>

## UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 163 · function

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetSingleRenderedPreviewFrame(URenderGridJob * Job)
```

Границы Ctags · строки 163–167

```
165 Объявляет — bool bOutReusedGivenTexture2D;
166 Возвращает GetSingleRenderedPreviewFrame(Job, nullptr, bOutReusedGivenTexture2D)
```

<a id="sym-319701"></a>

## UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 169 · function

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame(URenderGridJob * Job,const int32 Frame,UTexture2D * ReusingTexture2D,bool & bOutReusedGivenTexture2D)
```

Границы Ctags · строки 169–201

```
171 Объявляет — static const FString PreviewFramesDir = TmpRenderedFramesPath / TEXT("PreviewFrames");
172 Если (!IsValid(Job))
174   Записывает в bOutReusedGivenTexture2D значение (ReusingTexture2D == nullptr)
175   Возвращает nullptr
177 Объявляет — const FString PreviewFramesSubDir = Job->GetGuid().ToString(EGuidFormats::Base36Encoded);
179 Объявляет — int32 CurrentFrame = 0;
180 Если (int32* StartFrameOfRenderPtr = StartFrameOfRenders.Find(Job->GetGuid()))
182   Записывает в CurrentFrame значение *StartFrameOfRenderPtr
185 Объявляет — TArray<FString> ImagePaths = Private::FRenderGridUtils::GetFiles(PreviewFramesDir / PreviewFramesSubDir, true);
186 Перебор — for (const FString& ImagePath : ImagePaths)
188   Если (!Private::FRenderGridUtils::IsImage(ImagePath))
190     Переходит к следующей итерации — continue;
192   Если (CurrentFrame == Frame)
194     Возвращает Private::FRenderGridUtils::GetImage(ImagePath, ReusingTexture2D, bOutReusedGivenTexture2D)
196   Операция — CurrentFrame++
199 Записывает в bOutReusedGivenTexture2D значение (ReusingTexture2D == nullptr)
200 Возвращает nullptr
```

<a id="sym-319702"></a>

## UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 203 · function

```
UTexture2D * UE::RenderGrid::FRenderGridManager::GetRenderedPreviewFrame(URenderGridJob * Job,const int32 Frame)
```

Границы Ctags · строки 203–207

```
205 Объявляет — bool bOutReusedGivenTexture2D;
206 Возвращает GetRenderedPreviewFrame(Job, Frame, nullptr, bOutReusedGivenTexture2D)
```

<a id="sym-319703"></a>

## UE::RenderGrid::FRenderGridManager::UpdateStoredRenderGridJobsPropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 210 · function

```
void UE::RenderGrid::FRenderGridManager::UpdateStoredRenderGridJobsPropValues(URenderGrid * Grid)
```

Границы Ctags · строки 210–242

```
212 Если (!IsValid(Grid))
214   Завершает вызов без значения
217 Объявляет — URenderGridPropsSourceRemoteControl* PropsSource = Grid->GetPropsSource<URenderGridPropsSourceRemoteControl>();
218 Если (!IsValid(PropsSource))
220   Завершает вызов без значения
223 Объявляет — TArray<URenderGridJob*> Jobs = Grid->GetRenderGridJobs();
224 Объявляет — TArray<uint8> Bytes;
225 Перебор — for (URenderGridPropRemoteControl* Field : PropsSource->GetProps()->GetAllCasted())
227   Если (!Field->GetValue(Bytes))
229     Переходит к следующей итерации — continue;
231   Если (const TSharedPtr<FRemoteControlEntity> Entity = Field->GetRemoteControlEntity(); Entity.IsValid())
233     Перебор — for (URenderGridJob* Job : Jobs)
235       Если (!Job->HasStoredRemoteControlValueBytes(Entity))
237         Вызывает Job->SetRemoteControlValueBytes(Entity, Bytes)
```

<a id="sym-319704"></a>

## UE::RenderGrid::FRenderGridManager::ApplyJobPropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 244 · function

```
FRenderGridManagerPreviousPropValues UE::RenderGrid::FRenderGridManager::ApplyJobPropValues(const URenderGrid * Grid,const URenderGridJob * Job)
```

Границы Ctags · строки 244–276

```
246 Объявляет — FRenderGridManagerPreviousPropValues PreviousPropValues;
248 Если (!IsValid(Grid) || !IsValid(Job))
250   Возвращает PreviousPropValues
253 Объявляет — URenderGridPropsSourceBase* PropsSource = Grid->GetPropsSource();
254 Если (URenderGridPropsSourceRemoteControl* PropsSourceRC = Cast<URenderGridPropsSourceRemoteControl>(PropsSource))
256   Перебор — for (URenderGridPropRemoteControl* Prop : PropsSourceRC->GetProps()->GetAllCasted())
258     Объявляет — TArray<uint8> PreviousPropData;
259     Если (!Prop->GetValue(PreviousPropData))
261       Переходит к следующей итерации — continue;
264     Объявляет — TArray<uint8> PropData;
265     Если (!Job->GetRemoteControlValueBytes(Prop->GetRemoteControlEntity(), PropData))
267       Переходит к следующей итерации — continue;
270     Вызывает PreviousPropValues.RemoteControlData.Add(Prop, PreviousPropData)
271     Вызывает Prop->SetValue(PropData)
273   Возвращает PreviousPropValues
275 Возвращает PreviousPropValues
```

<a id="sym-319705"></a>

## UE::RenderGrid::FRenderGridManager::RestorePropValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridManager.cpp, строка 278 · function

```
void UE::RenderGrid::FRenderGridManager::RestorePropValues(const FRenderGridManagerPreviousPropValues & PreviousPropValues)
```

Границы Ctags · строки 278–287

```
280 Перебор — for (const auto& PropValuePair : PreviousPropValues.RemoteControlData)
282   Если (IsValid(PropValuePair.Key))
284     Вызывает PropValuePair.Key->SetValue(PropValuePair.Value.Bytes)
```

<a id="sym-319706"></a>

## GetObjectRef

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 11 · function

```
bool GetObjectRef(const TSharedPtr<FRemoteControlProperty> & Field,const ERCAccess Access,FRCObjectReference & OutObjectRef)
```

AST · строки 11–39

```
13 Если (!Field.IsValid())
15   Возвращает false
18 Если (const UScriptStruct* PropertyStruct = Field->GetStruct())
20   Если (PropertyStruct->IsChildOf(FRemoteControlProperty::StaticStruct()))
22     Если (UObject* FieldBoundObject = Field->GetBoundObject(); IsValid(FieldBoundObject))
24       Объявляет — FRCObjectReference ObjectRef;
25       Объявляет — FString* ErrorText = nullptr;
27       Если (IRemoteControlModule::Get().ResolveObjectProperty(Access, FieldBoundObject, Field->FieldPathInfo, ObjectRef, ErrorText))
29         Записывает в OutObjectRef значение ObjectRef
30         Возвращает true
33       Вызывает UE_LOGF(LogRenderGrid, Warning, "Couldn\'t resolve object property \"%ls\" in object \"%ls\": %ls", *Field->FieldName.ToString(), *FieldBoundObject->GetPathName(), (ErrorText ? **ErrorText : TEXT("unknown")))
38 Возвращает false
```

<a id="sym-319707"></a>

## URenderGridPropRemoteControl::GetValueOfEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 41 · function

```
bool URenderGridPropRemoteControl::GetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,TArray<uint8> & OutBytes)
```

AST · строки 41–59

```
43 Вызывает OutBytes.Empty()
45 Объявляет — TSharedPtr<FRemoteControlProperty> Field = StaticCastSharedPtr<FRemoteControlProperty>(RemoteControlEntity);
46 Если (!Field.IsValid())
48   Возвращает false
51 Объявляет — FRCObjectReference ObjectRef;
52 Если (!GetObjectRef(Field, ERCAccess::READ_ACCESS, ObjectRef))
54   Возвращает false
56 Объявляет — FMemoryWriter Writer = FMemoryWriter(OutBytes);
57 Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
58 Возвращает IRemoteControlModule::Get().GetObjectProperties(ObjectRef, WriterBackend)
```

<a id="sym-319708"></a>

## URenderGridPropRemoteControl::SetValueOfEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 61 · function

```
bool URenderGridPropRemoteControl::SetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

AST · строки 61–121

```
63 Объявляет — TSharedPtr<FRemoteControlProperty> Field = StaticCastSharedPtr<FRemoteControlProperty>(RemoteControlEntity);
64 Если (!Field.IsValid())
66   Возвращает false
69 Объявляет — FRCObjectReference ObjectRefRead;
70 Если (GetObjectRef(Field, ERCAccess::READ_ACCESS, ObjectRefRead))
72   Объявляет — TArray<uint8> CurrentBytes;
73   Объявляет — FMemoryWriter Writer = FMemoryWriter(CurrentBytes);
74   Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
75   Если (IRemoteControlModule::Get().GetObjectProperties(ObjectRefRead, WriterBackend))
77     Если (CurrentBytes == Bytes)
80       Возвращает true
85 Объявляет — FRCObjectReference ObjectRefWrite;
86 Если (!GetObjectRef(Field, ERCAccess::WRITE_ACCESS, ObjectRefWrite))
88   Возвращает false
90 Объявляет — FMemoryReader Reader = FMemoryReader(Bytes);
91 Объявляет — FJsonStructDeserializerBackend ReaderBackend = FJsonStructDeserializerBackend(Reader);
92 Если (!IRemoteControlModule::Get().SetObjectProperties(ObjectRefWrite, ReaderBackend, ERCPayloadType::Json))
94   Возвращает false
108 Если (UObject* Object = ObjectRefWrite.Object.Get(); IsValid(Object))
110   Объявляет — FEditPropertyChain PreEditChain;
111   Вызывает ObjectRefWrite.PropertyPathInfo.ToEditPropertyChain(PreEditChain)
112   Вызывает Object->PreEditChange(PreEditChain)
114   Объявляет — FPropertyChangedEvent PropertyEvent = ObjectRefWrite.PropertyPathInfo.ToPropertyChangedEvent();
115   Записывает в PropertyEvent.ChangeType значение EPropertyChangeType::ValueSet
116   Вызывает Object->PostEditChangeProperty(PropertyEvent)
120 Возвращает true
```

<a id="sym-319709"></a>

## URenderGridPropRemoteControl::CanSetValueOfEntity

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 123 · function

```
bool URenderGridPropRemoteControl::CanSetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

AST · строки 123–153

```
125 Объявляет — TSharedPtr<FRemoteControlProperty> Field = StaticCastSharedPtr<FRemoteControlProperty>(RemoteControlEntity);
126 Если (!Field.IsValid())
128   Возвращает false
131 Объявляет — FRCObjectReference ObjectRefRead;
132 Если (GetObjectRef(Field, ERCAccess::READ_ACCESS, ObjectRefRead))
134   Объявляет — TArray<uint8> CurrentBytes;
135   Объявляет — FMemoryWriter Writer = FMemoryWriter(CurrentBytes);
136   Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
137   Если (IRemoteControlModule::Get().GetObjectProperties(ObjectRefRead, WriterBackend))
139     Если (CurrentBytes == Bytes)
142       Возвращает true
147 Объявляет — FRCObjectReference ObjectRefWrite;
148 Если (!GetObjectRef(Field, ERCAccess::WRITE_ACCESS, ObjectRefWrite))
150   Возвращает false
152 Возвращает true
```

<a id="sym-319710"></a>

## URenderGridPropRemoteControl::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 155 · function

```
void URenderGridPropRemoteControl::Initialize(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity)
```

Выполняет присваивание RemoteControlEntity из InRemoteControlEntity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в RemoteControlEntity значение InRemoteControlEntity
```

<a id="sym-319711"></a>

## URenderGridPropsRemoteControl::Initialize

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 161 · function

```
void URenderGridPropsRemoteControl::Initialize(URemoteControlPreset * InRemoteControlPreset)
```

Выполняет присваивание RemoteControlPreset из InRemoteControlPreset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в RemoteControlPreset значение InRemoteControlPreset
```

<a id="sym-319712"></a>

## URenderGridPropsRemoteControl::GetAll

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 166 · function

```
TArray<URenderGridPropBase * > URenderGridPropsRemoteControl::GetAll() const
```

AST · строки 166–182

```
168 Объявляет — TArray<URenderGridPropBase*> Result;
169 Если (IsValid(RemoteControlPreset))
171   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
173     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
175       Объявляет — URenderGridPropRemoteControl* PropObj = NewObject<URenderGridPropRemoteControl>(const_cast<URenderGridPropsRemoteControl*>(this));
176       Вызывает PropObj->Initialize(Prop)
177       Вызывает Result.Add(PropObj)
181 Возвращает Result
```

<a id="sym-319713"></a>

## URenderGridPropsRemoteControl::GetAllCasted

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 184 · function

```
TArray<URenderGridPropRemoteControl * > URenderGridPropsRemoteControl::GetAllCasted() const
```

AST · строки 184–200

```
186 Объявляет — TArray<URenderGridPropRemoteControl*> Result;
187 Если (IsValid(RemoteControlPreset))
189   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
191     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
193       Объявляет — URenderGridPropRemoteControl* PropObj = NewObject<URenderGridPropRemoteControl>(const_cast<URenderGridPropsRemoteControl*>(this));
194       Вызывает PropObj->Initialize(Prop)
195       Вызывает Result.Add(PropObj)
199 Возвращает Result
```

<a id="sym-319714"></a>

## URenderGridPropsRemoteControl::GetById

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 202 · function

```
URenderGridPropRemoteControl * URenderGridPropsRemoteControl::GetById(const FGuid & Id) const
```

AST · строки 202–220

```
204 Если (IsValid(RemoteControlPreset))
206   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
208     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
210       Если (Prop->GetId() == Id)
212         Объявляет — URenderGridPropRemoteControl* PropObj = NewObject<URenderGridPropRemoteControl>(const_cast<URenderGridPropsRemoteControl*>(this));
213         Вызывает PropObj->Initialize(Prop)
214         Возвращает PropObj
219 Возвращает nullptr
```

<a id="sym-319715"></a>

## URenderGridPropsRemoteControl::GetByLabel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 222 · function

```
URenderGridPropRemoteControl * URenderGridPropsRemoteControl::GetByLabel(const FString & Label) const
```

AST · строки 222–240

```
224 Если (IsValid(RemoteControlPreset))
226   Перебор — for (const TWeakPtr<FRemoteControlEntity>& PropWeakPtr : RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
228     Если (const TSharedPtr<FRemoteControlEntity> Prop = PropWeakPtr.Pin())
230       Если (Prop->GetLabel().ToString().TrimStartAndEnd().Equals(Label.TrimStartAndEnd(), ESearchCase::CaseSensitive))
232         Объявляет — URenderGridPropRemoteControl* PropObj = NewObject<URenderGridPropRemoteControl>(const_cast<URenderGridPropsRemoteControl*>(this));
233         Вызывает PropObj->Initialize(Prop)
234         Возвращает PropObj
239 Возвращает nullptr
```

<a id="sym-319716"></a>

## URenderGridPropsSourceRemoteControl::SetSourceOrigin

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 243 · function

```
void URenderGridPropsSourceRemoteControl::SetSourceOrigin(UObject * SourceOrigin)
```

AST · строки 243–256

```
245 Если (!IsValid(SourceOrigin))
247   Записывает в RemoteControlPreset значение nullptr
248   Завершает вызов без значения
251 Записывает в RemoteControlPreset значение Cast<URemoteControlPreset>(SourceOrigin)
252 Если (IsValid(RemoteControlPreset))
254   Записывает в ActivePresetGroup значение RemoteControlPreset->Layout.GetDefaultGroup().Name
```

<a id="sym-319717"></a>

## URenderGridPropsSourceRemoteControl::GetProps

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 258 · function

```
URenderGridPropsRemoteControl * URenderGridPropsSourceRemoteControl::GetProps() const
```

AST · строки 258–263

```
260 Объявляет — URenderGridPropsRemoteControl* PropsObj = NewObject<URenderGridPropsRemoteControl>(const_cast<URenderGridPropsSourceRemoteControl*>(this));
261 Вызывает PropsObj->Initialize(IsValid(RemoteControlPreset) ? RemoteControlPreset : nullptr)
262 Возвращает PropsObj
```

<a id="sym-319718"></a>

## URenderGridPropsSourceRemoteControl::GetAvailablePresetGroups

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridPropsSource.cpp, строка 265 · function

```
void URenderGridPropsSourceRemoteControl::GetAvailablePresetGroups(TArray<FName> & OutPresetGroups) const
```

AST · строки 265–277

```
267 Вызывает OutPresetGroups.Reset()
269 Если (IsValid(RemoteControlPreset))
271   Объявляет — TArray<FRemoteControlPresetGroup> PresetGroups = RemoteControlPreset->Layout.GetGroups();
272   Перебор — for (const FRemoteControlPresetGroup& PresetGroup : PresetGroups)
274     Вызывает OutPresetGroups.Add(PresetGroup.Name)
```

<a id="sym-319719"></a>

## URenderGridMoviePipelineRenderJob::Create

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 27 · function

```
URenderGridMoviePipelineRenderJob * URenderGridMoviePipelineRenderJob::Create(URenderGridQueue * Queue,URenderGridJob * Job,const UE::RenderGrid::FRenderGridQueueCreateArgs & Args)
```

AST · строки 27–224

```
29 Если (!IsValid(Queue) || !IsValid(Job))
31   Возвращает nullptr
34 Объявляет — URenderGrid* RenderGrid = Args.RenderGrid.Get();
35 Если (!IsValid(RenderGrid))
37   Возвращает nullptr
40 Объявляет — const UClass* PipelineExecutor = (IsValid(*Args.PipelineExecutorClass) ? *Args.PipelineExecutorClass : UMoviePipelinePIEExecutor::StaticClass());
41 Если (!PipelineExecutor)
43   Возвращает nullptr
46 Объявляет — URenderGridMoviePipelineRenderJob* RenderJob = NewObject<URenderGridMoviePipelineRenderJob>(Queue);
47 Записывает в RenderJob->RenderGridJob значение Job
48 Записывает в RenderJob->RenderGrid значение RenderGrid
49 Записывает в RenderJob->PipelineQueue значение NewObject<UMoviePipelineQueue>(RenderJob)
50 Записывает в RenderJob->PipelineExecutor значение NewObject<UMoviePipelineExecutorBase>(RenderJob, PipelineExecutor)
51 Записывает в RenderJob->PipelineExecutorJob значение nullptr
52 Записывает в RenderJob->Status значение TEXT("Skipped")
53 Записывает в RenderJob->bCanExecute значение false
54 Записывает в RenderJob->bCanceled значение false
55 Записывает в RenderJob->bFinished значение false
56 Записывает в RenderJob->Promise значение MakeShared<TPromise<void>>()
57 Вызывает RenderJob->Promise->SetValue()
58 Записывает в RenderJob->PromiseFuture значение RenderJob->Promise->GetFuture().Share()
59 Вызывает RenderJob->Promise.Reset()
61 Если (Args.bHeadless)
63   Если (UMoviePipelinePIEExecutor* ActiveExecutorPIE = Cast<UMoviePipelinePIEExecutor>(RenderJob->PipelineExecutor))
65     Вызывает ActiveExecutorPIE->SetIsRenderingOffscreen(true)
70 Объявляет — ULevelSequence* JobSequence = Job->GetLevelSequence();
71 Если (!IsValid(JobSequence) || !Job->GetSequenceStartFrame().IsSet() || !Job->GetSequenceEndFrame().IsSet() || (Job->GetSequenceStartFrame().Get(0) >= Job->GetSequenceEndFrame().Get(0)))
73   Возвращает RenderJob
76 Объявляет — UMoviePipelineExecutorJob* NewJob = UMoviePipelineEditorBlueprintLibrary::CreateJobFromSequence(RenderJob->PipelineQueue, JobSequence);
77 Записывает в RenderJob->PipelineExecutorJob значение NewJob
79 Объявляет — FSoftObjectPath Level = RenderGrid->GetLevel().ToSoftObjectPath();
80 Если (Level.IsValid())
82   Записывает в NewJob->Map значение Level
85 Объявляет — UMoviePipelinePrimaryConfig* JobRenderPreset = Job->GetRenderPreset();
86 Если (IsValid(JobRenderPreset))
88   Вызывает NewJob->SetConfiguration(JobRenderPreset)
90 Иначе
92   Вызывает UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(NewJob)
95 Если (Args.DisablePipelineSettingsClasses.Num() > 0)
97   Перебор — for (UMoviePipelineSetting* Setting : NewJob->GetConfiguration()->FindSettings<UMoviePipelineSetting>())
99     Если (!IsValid(Setting))
101       Переходит к следующей итерации — continue;
103     Перебор — for (TSubclassOf<UMoviePipelineSetting> DisableSettingsClass : Args.DisablePipelineSettingsClasses)
105       Если (Setting->IsA(DisableSettingsClass))
107         Вызывает Setting->SetIsEnabled(false)
108         Выходит из ближайшего цикла или switch — break;
114 Если (Args.bForceOutputImage || Args.bForceOnlySingleOutput)
116   Объявляет — bool bFound = false;
117   Объявляет — const bool bContainsPreferredType = IsValid(NewJob->GetConfiguration()->FindSetting<UMoviePipelineImageSequenceOutput_PNG>());
118   Перебор — for (UMoviePipelineOutputBase* Setting : NewJob->GetConfiguration()->FindSettings<UMoviePipelineOutputBase>())
120     Если (!IsValid(Setting))
122       Переходит к следующей итерации — continue;
124     Если (Cast<UMoviePipelineImageSequenceOutput_PNG>(Setting) || Cast<UMoviePipelineImageSequenceOutput_JPG>(Setting) || Cast<UMoviePipelineImageSequenceOutput_BMP>(Setting))
126       Если (!Args.bForceOnlySingleOutput || (!bFound && (!bContainsPreferredType || Cast<UMoviePipelineImageSequenceOutput_PNG>(Setting))))
128         Записывает в bFound значение true
129         Переходит к следующей итерации — continue;
132     Вызывает Setting->SetIsEnabled(false)
134   Если (Args.bForceOutputImage && !bFound)
136     Если (UMoviePipelineImageSequenceOutput_PNG* NewSetting = Cast<UMoviePipelineImageSequenceOutput_PNG>(NewJob->GetConfiguration()->FindOrAddSettingByClass(UMoviePipelineImageSequenceOutput_PNG::StaticClass())))
138       Записывает в NewSetting->bWriteAlpha значение false
143 Если (UMoviePipelineAntiAliasingSetting* ExistingAntiAliasingSettings = NewJob->GetConfiguration()->FindSetting<UMoviePipelineAntiAliasingSetting>())
146   Если ((UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(ExistingAntiAliasingSettings) == AAM_FXAA) && (ExistingAntiAliasingSettings->SpatialSampleCount <= 1) && (ExistingAntiAliasingSettings->TemporalSampleCount <= 1))
148     Записывает в ExistingAntiAliasingSettings->TemporalSampleCount значение 2
151 Иначе
151   Если (UMoviePipelineAntiAliasingSetting* AntiAliasingSettings = Cast<UMoviePipelineAntiAliasingSetting>(NewJob->GetConfiguration()->FindOrAddSettingByClass(UMoviePipelineAntiAliasingSetting::StaticClass())))
154     Записывает в AntiAliasingSettings->EngineWarmUpCount значение 0
155     Записывает в AntiAliasingSettings->RenderWarmUpCount значение 0
156     Записывает в AntiAliasingSettings->SpatialSampleCount значение 1
157     Записывает в AntiAliasingSettings->TemporalSampleCount значение 2
158     Записывает в AntiAliasingSettings->bOverrideAntiAliasing значение true
159     Записывает в AntiAliasingSettings->AntiAliasingMethod значение AAM_FXAA
162 Объявляет — bool bHasShot = false;
163 Перебор — for (const UMoviePipelineExecutorShot* Shot : NewJob->ShotInfo)
165   Если (!Shot)
167     Переходит к следующей итерации — continue;
169   Записывает в bHasShot значение true
171   Объявляет — UMoviePipelineOutputSetting* Setting = Cast<UMoviePipelineOutputSetting>(UMoviePipelineBlueprintLibrary::FindOrGetDefaultSettingForShot(UMoviePipelineOutputSetting::StaticClass(), NewJob->GetConfiguration(), Shot));
173   Записывает в Setting->bUseCustomPlaybackRange значение true
174   Записывает в Setting->CustomStartFrame значение Job->GetSequenceStartFrame().Get(0)
175   Записывает в Setting->CustomEndFrame значение Job->GetSequenceEndFrame().Get(0)
177   Если (Args.Frame.IsSet())
179     Записывает в Setting->CustomStartFrame значение Args.Frame.Get(0)
180     Записывает в Setting->CustomEndFrame значение Setting->CustomStartFrame + 1
182   Иначе
182     Если (Args.FramePosition.IsSet())
184       Объявляет — double FramePosition = FMath::Clamp<double>(Args.FramePosition.Get(0.0), 0.0, 1.0);
185       Объявляет — int32 Frame = FMath::Lerp<int32, double>(Setting->CustomStartFrame, Setting->CustomEndFrame - 1, FramePosition);
186       Записывает в Setting->CustomStartFrame значение Frame
187       Записывает в Setting->CustomEndFrame значение Frame + 1
190   Если (Args.bForceUseSequenceFrameRate)
192     Записывает в Setting->bUseCustomFrameRate значение false
195   Если (Job->GetIsUsingCustomResolution())
197     Записывает в Setting->OutputResolution значение Job->GetCustomResolution()
200   Объявляет — const FString JobOutputRootDirectory = Job->GetOutputDirectory();
201   Объявляет — const FString JobId = Job->GetJobId();
202   Если (!JobOutputRootDirectory.IsEmpty() && !JobId.IsEmpty())
204     Объявляет — const FString JobOutputDirectory = JobOutputRootDirectory / JobId;
205     Вызывает UE::RenderGrid::Private::FRenderGridUtils::DeleteDirectory(JobOutputDirectory)
206     Записывает в Setting->OutputDirectory.Path значение JobOutputDirectory
209   Если (Args.bEnsureSequentialFilenames || !IsValid(JobRenderPreset))
211     Записывает в Setting->FileNameFormat значение TEXT("{frame_number}")
212     Записывает в Setting->ZeroPadFrameNumbers значение 10
213     Записывает в Setting->FrameNumberOffset значение 1000000000
216 Если (!bHasShot)
218   Возвращает RenderJob
221 Записывает в RenderJob->Status значение TEXT("Waiting")
222 Записывает в RenderJob->bCanExecute значение true
223 Возвращает RenderJob
```

<a id="sym-319720"></a>

## URenderGridMoviePipelineRenderJob::BeginDestroy

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 226 · function

```
void URenderGridMoviePipelineRenderJob::BeginDestroy()
```

AST · строки 226–234

```
228 Если (Promise.IsValid())
230   Вызывает Promise->SetValue()
231   Вызывает Promise.Reset()
233 Вызывает Super::BeginDestroy()
```

<a id="sym-319721"></a>

## URenderGridMoviePipelineRenderJob::Execute

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 236 · function

```
TSharedFuture<void> URenderGridMoviePipelineRenderJob::Execute()
```

AST · строки 236–270

```
238 Если (PipelineExecutor->IsRendering())
240   Возвращает PromiseFuture
243 Записывает в Promise значение MakeShared<TPromise<void>>()
244 Записывает в PromiseFuture значение Promise->GetFuture().Share()
246 Если (!bCanExecute)
248   Записывает в Status значение TEXT("Skipped")
249   Вызывает Promise->SetValue()
250   Вызывает Promise.Reset()
251   Возвращает PromiseFuture
253 Если (bCanceled)
255   Записывает в Status значение TEXT("Canceled")
256   Вызывает Promise->SetValue()
257   Вызывает Promise.Reset()
258   Возвращает PromiseFuture
261 Вызывает AddToRoot()
262 Если (ILevelSequenceEditorModule* LevelSequenceEditorModule = FModuleManager::GetModulePtr<ILevelSequenceEditorModule>("LevelSequenceEditor"); LevelSequenceEditorModule)
264   Вызывает LevelSequenceEditorModule->OnComputePlaybackContext().AddUObject(this, &URenderGridMoviePipelineRenderJob::ComputePlaybackContext)
266 Записывает в Status значение TEXT("Rendering...")
267 Вызывает PipelineExecutor->OnExecutorFinished().AddUObject(this, &URenderGridMoviePipelineRenderJob::ExecuteFinished)
268 Вызывает PipelineExecutor->Execute(PipelineQueue)
269 Возвращает PromiseFuture
```

<a id="sym-319722"></a>

## URenderGridMoviePipelineRenderJob::Cancel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 272 · function

```
void URenderGridMoviePipelineRenderJob::Cancel()
```

AST · строки 272–280

```
274 Записывает в bCanceled значение true
275 Записывает в bFinished значение true
276 Если (PipelineExecutor->IsRendering())
278   Вызывает PipelineExecutor->CancelAllJobs()
```

<a id="sym-319723"></a>

## URenderGridMoviePipelineRenderJob::GetStatus

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 282 · function

```
FString URenderGridMoviePipelineRenderJob::GetStatus() const
```

AST · строки 282–292

```
284 Если (UMoviePipelineExecutorJob* RenderExecutorJob = PipelineExecutorJob.Get(); IsValid(RenderExecutorJob))
286   Если (FString JobStatus = RenderExecutorJob->GetStatusMessage().TrimStartAndEnd(); !JobStatus.IsEmpty())
288     Возвращает JobStatus
291 Возвращает Status
```

<a id="sym-319724"></a>

## URenderGridMoviePipelineRenderJob::GetStatusPercentage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 294 · function

```
float URenderGridMoviePipelineRenderJob::GetStatusPercentage() const
```

AST · строки 294–306

```
296 Если (bCanceled || bFinished || !bCanExecute)
298   Возвращает 100
301 Если (UMoviePipelineExecutorJob* RenderExecutorJob = PipelineExecutorJob.Get(); IsValid(RenderExecutorJob))
303   Возвращает FMath::Clamp(RenderExecutorJob->GetStatusProgress() * 100, 0, 100)
305 Возвращает 0
```

<a id="sym-319725"></a>

## URenderGridMoviePipelineRenderJob::GetEngineWarmUpCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 308 · function

```
int32 URenderGridMoviePipelineRenderJob::GetEngineWarmUpCount() const
```

AST · строки 308–318

```
310 Если (UMoviePipelineExecutorJob* RenderExecutorJob = PipelineExecutorJob.Get(); IsValid(RenderExecutorJob))
312   Если (UMoviePipelineAntiAliasingSetting* AntiAliasingSettings = Cast<UMoviePipelineAntiAliasingSetting>(RenderExecutorJob->GetConfiguration()->FindOrAddSettingByClass(UMoviePipelineAntiAliasingSetting::StaticClass())))
314     Возвращает FMath::Max<int32>(0, AntiAliasingSettings->EngineWarmUpCount)
317 Возвращает 0
```

<a id="sym-319726"></a>

## URenderGridMoviePipelineRenderJob::OnWaitForEngineWarmUpCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 320 · function

```
void URenderGridMoviePipelineRenderJob::OnWaitForEngineWarmUpCount()
```

AST · строки 320–326

```
322 Если (!bCanceled && !bFinished)
324   Записывает в Status значение TEXT("Warming up...")
```

<a id="sym-319727"></a>

## URenderGridMoviePipelineRenderJob::OnPreRenderEvent

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 328 · function

```
void URenderGridMoviePipelineRenderJob::OnPreRenderEvent()
```

AST · строки 328–334

```
330 Если (!bCanceled && !bFinished)
332   Записывает в Status значение TEXT("Starting...")
```

<a id="sym-319728"></a>

## URenderGridMoviePipelineRenderJob::OnPostRenderEvent

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 336 · function

```
void URenderGridMoviePipelineRenderJob::OnPostRenderEvent()
```

AST · строки 336–339

```
337 Пустое тело функции.
```

<a id="sym-319729"></a>

## URenderGridMoviePipelineRenderJob::ComputePlaybackContext

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 341 · function

```
void URenderGridMoviePipelineRenderJob::ComputePlaybackContext(bool & bOutAllowBinding)
```

Выполняет присваивание bOutAllowBinding из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в bOutAllowBinding значение false
```

<a id="sym-319730"></a>

## URenderGridMoviePipelineRenderJob::ExecuteFinished

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 346 · function

```
void URenderGridMoviePipelineRenderJob::ExecuteFinished(UMoviePipelineExecutorBase * InPipelineExecutor,const bool bSuccess)
```

AST · строки 346–361

```
348 Если (ILevelSequenceEditorModule* LevelSequenceEditorModule = FModuleManager::GetModulePtr<ILevelSequenceEditorModule>("LevelSequenceEditorModule"))
350   Вызывает LevelSequenceEditorModule->OnComputePlaybackContext().RemoveAll(this)
352 Записывает в bCanceled значение (bCanceled || !bSuccess)
353 Записывает в bFinished значение true
354 Записывает в Status значение (bCanceled ? TEXT("Canceled") : TEXT("Done"))
355 Если (Promise.IsValid())
357   Вызывает Promise->SetValue()
358   Вызывает Promise.Reset()
360 Вызывает RemoveFromRoot()
```

<a id="sym-319731"></a>

## URenderGridQueue::CloseEditorOnCompletion

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 368 · function

```
void URenderGridQueue::CloseEditorOnCompletion()
```

AST · строки 368–372

```
370 Записывает в bExitOnCompletion значение true
371 Вызывает RequestAppExitIfSetToExitOnCompletion()
```

<a id="sym-319732"></a>

## URenderGridQueue::RequestAppExitIfSetToExitOnCompletion

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 374 · function

```
void URenderGridQueue::RequestAppExitIfSetToExitOnCompletion()
```

AST · строки 374–380

```
376 Если (bExitOnCompletion && !IsRenderingAny())
378   Вызывает FPlatformMisc::RequestExit(false)
```

<a id="sym-319733"></a>

## URenderGridQueue::IsRenderingAny

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 382 · function

```
bool URenderGridQueue::IsRenderingAny()
```

AST · строки 382–385

```
384 Возвращает (GetCurrentlyRenderingQueue() != nullptr)
```

<a id="sym-319734"></a>

## URenderGridQueue::GetCurrentlyRenderingQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 387 · function

```
URenderGridQueue * URenderGridQueue::GetCurrentlyRenderingQueue()
```

AST · строки 387–410

```
389 Объявляет — bool bRemovedAny = false;
390 Цикл с условием — while (!RenderingQueues.IsEmpty())
392   Объявляет — URenderGridQueue* Queue = RenderingQueues[0];
393   Если (!IsValid(Queue))
395     Вызывает RenderingQueues.RemoveAt(0)
396     Записывает в bRemovedAny значение true
397     Переходит к следующей итерации — continue;
399   Если (bRemovedAny)
401     Если (!Queue->bPaused)
403       Вызывает Queue->Queue->Start()
405     Вызывает OnRenderingQueueChanged().Broadcast()
407   Возвращает Queue
409 Возвращает nullptr
```

<a id="sym-319735"></a>

## URenderGridQueue::GetRemainingRenderingQueuesCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 412 · function

```
int32 URenderGridQueue::GetRemainingRenderingQueuesCount()
```

Возвращает результат RenderingQueues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает RenderingQueues.Num()
```

<a id="sym-319736"></a>

## URenderGridQueue::AddRenderingQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 417 · function

```
void URenderGridQueue::AddRenderingQueue(URenderGridQueue * Queue)
```

AST · строки 417–429

```
419 Если (!IsValid(Queue))
421   Завершает вызов без значения
423 Вызывает RenderingQueues.Add(Queue)
424 Если ((GetCurrentlyRenderingQueue() == Queue) && !Queue->bPaused)
426   Вызывает Queue->Queue->Start()
428 Вызывает OnRenderingQueueChanged().Broadcast()
```

<a id="sym-319737"></a>

## URenderGridQueue::DoNextRenderingQueue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 431 · function

```
void URenderGridQueue::DoNextRenderingQueue()
```

AST · строки 431–451

```
433 Если (RenderingQueues.IsEmpty())
435   Завершает вызов без значения
437 Вызывает RenderingQueues.RemoveAt(0)
438 Если (URenderGridQueue* Queue = GetCurrentlyRenderingQueue())
440   Если (!Queue->bPaused)
442     Вызывает Queue->Queue->Start()
444   Вызывает OnRenderingQueueChanged().Broadcast()
446 Иначе
448   Вызывает OnRenderingQueueChanged().Broadcast()
449   Вызывает RequestAppExitIfSetToExitOnCompletion()
```

<a id="sym-319738"></a>

## URenderGridQueue::Tick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 454 · function

```
void URenderGridQueue::Tick(float DeltaTime)
```

AST · строки 454–464

```
456 Если (bStarted && bFinished)
458   Если (OnExecuteFinishedDelegate.IsBound())
460     Вызывает OnExecuteFinishedDelegate.Broadcast(this, !bCanceled)
461     Вызывает OnExecuteFinishedDelegate.Clear()
```

<a id="sym-319739"></a>

## URenderGridQueue::Create

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 466 · function

```
URenderGridQueue * URenderGridQueue::Create(const UE::RenderGrid::FRenderGridQueueCreateArgs & Args)
```

AST · строки 466–491

```
468 Объявляет — URenderGrid* RenderGrid = Args.RenderGrid.Get();
469 Если (!IsValid(RenderGrid) || RenderGrid->GetLevel().IsNull())
471   Возвращает nullptr
474 Объявляет — URenderGridQueue* RenderQueue = NewObject<URenderGridQueue>(GetTransientPackage());
475 Записывает в RenderQueue->Guid значение FGuid::NewGuid()
476 Записывает в RenderQueue->Args значение Args
477 Записывает в RenderQueue->Queue значение MakeShareable(new UE::RenderGrid::Private::FRenderGridGenericExecutionQueue)
478 Записывает в RenderQueue->RenderGrid значение RenderGrid
479 Записывает в RenderQueue->bStarted значение false
480 Записывает в RenderQueue->bCanceled значение false
481 Записывает в RenderQueue->bFinished значение false
483 Перебор — for (const TStrongObjectPtr<URenderGridJob>& JobPtr : Args.RenderGridJobs)
485   Если (URenderGridJob* Job = JobPtr.Get(); IsValid(Job))
487     Вызывает RenderQueue->AddJob(Job)
490 Возвращает RenderQueue
```

<a id="sym-319740"></a>

## URenderGridQueue::ToDebugString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 493 · function

```
FString URenderGridQueue::ToDebugString() const
```

AST · строки 493–496

```
495 Возвращает UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(ToDebugJson(), true)
```

<a id="sym-319741"></a>

## URenderGridQueue::ToDebugJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 498 · function

```
TSharedPtr<FJsonValue> URenderGridQueue::ToDebugJson() const
```

AST · строки 498–527

```
500 Объявляет — TSharedPtr<FJsonObject> Root = MakeShareable(new FJsonObject());
502 Вызывает Root->SetStringField(TEXT("Class"), GetParentNativeClass(GetClass())->GetName())
503 Вызывает Root->SetStringField(TEXT("Object"), GetName())
504 Вызывает Root->SetStringField(TEXT("Guid"), GetGuid().ToString())
505 Вызывает Root->SetBoolField(TEXT("IsStarted"), IsStarted())
506 Вызывает Root->SetBoolField(TEXT("IsPaused"), IsPaused())
507 Вызывает Root->SetBoolField(TEXT("IsCanceled"), IsCanceled())
508 Вызывает Root->SetBoolField(TEXT("IsFinished"), IsFinished())
509 Вызывает Root->SetBoolField(TEXT("IsCurrentlyRendering"), IsCurrentlyRendering())
510 Вызывает Root->SetStringField(TEXT("Status"), GetStatus())
511 Вызывает Root->SetNumberField(TEXT("StatusPercentage"), GetStatusPercentage())
514 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
515 Перебор — for (URenderGridJob* Job : GetJobs())
517   Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject());
518   Вызывает Object->SetStringField(TEXT("Status"), GetJobStatus(Job))
519   Вызывает Object->SetNumberField(TEXT("StatusPercentage"), GetJobStatusPercentage(Job))
520   Вызывает Object->SetField(TEXT("Job"), Job->ToDebugJson())
521   Вызывает Array.Add(MakeShareable(new FJsonValueObject(Object)))
523 Вызывает Root->SetArrayField(TEXT("Jobs"), Array)
526 Возвращает MakeShareable(new FJsonValueObject(Root))
```

<a id="sym-319742"></a>

## URenderGridQueue::Execute

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 529 · function

```
void URenderGridQueue::Execute()
```

Передаёт управление OnStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает OnStart()
```

<a id="sym-319743"></a>

## URenderGridQueue::AddJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 535 · function

```
void URenderGridQueue::AddJob(URenderGridJob * Job)
```

AST · строки 535–547

```
537 Если (!IsValid(Job) || bCanceled || bFinished)
539   Завершает вызов без значения
542 Если (URenderGridMoviePipelineRenderJob* Entry = URenderGridMoviePipelineRenderJob::Create(this, Job, Args); IsValid(Entry))
544   Вызывает RemainingJobs.Add(Job)
545   Вызывает Entries.Add(Job, Entry)
```

<a id="sym-319744"></a>

## URenderGridQueue::Pause

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 549 · function

```
void URenderGridQueue::Pause()
```

AST · строки 549–556

```
551 Записывает в bPaused значение true
552 Если (bStarted && !bCanceled && !bFinished)
554   Вызывает Queue->Stop()
```

<a id="sym-319745"></a>

## URenderGridQueue::Resume

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 558 · function

```
void URenderGridQueue::Resume()
```

AST · строки 558–565

```
560 Записывает в bPaused значение false
561 Если (bStarted && !bCanceled && !bFinished)
563   Вызывает Queue->Start()
```

<a id="sym-319746"></a>

## URenderGridQueue::Cancel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 567 · function

```
void URenderGridQueue::Cancel()
```

AST · строки 567–584

```
569 Если (bCanceled || bFinished)
571   Завершает вызов без значения
573 Записывает в bCanceled значение true
575 Объявляет — TArray<TObjectPtr<URenderGridMoviePipelineRenderJob>> EntryValues;
576 Вызывает Entries.GenerateValueArray(EntryValues)
577 Цикл — for (int64 i = EntryValues.Num() - 1; i >= 0; i--)
579   Если (IsValid(EntryValues[i]))
581     Вызывает EntryValues[i]->Cancel()
```

<a id="sym-319747"></a>

## URenderGridQueue::GetCurrentlyRenderingJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 586 · function

```
URenderGridJob * URenderGridQueue::GetCurrentlyRenderingJob() const
```

AST · строки 586–589

```
588 Возвращает CurrentJob
```

<a id="sym-319748"></a>

## URenderGridQueue::GetJobStatus

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 591 · function

```
FString URenderGridQueue::GetJobStatus(URenderGridJob * Job) const
```

AST · строки 591–606

```
593 Если (!IsValid(Job))
595   Возвращает TEXT("")
598 Если (const TObjectPtr<URenderGridMoviePipelineRenderJob>* EntryPtr = Entries.Find(Job))
600   Если (TObjectPtr<URenderGridMoviePipelineRenderJob> Entry = *EntryPtr; IsValid(Entry))
602     Возвращает Entry->GetStatus()
605 Возвращает TEXT("")
```

<a id="sym-319749"></a>

## URenderGridQueue::GetJobStatusPercentage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 608 · function

```
float URenderGridQueue::GetJobStatusPercentage(URenderGridJob * Job) const
```

AST · строки 608–623

```
610 Если (!IsValid(Job))
612   Возвращает 0
615 Если (const TObjectPtr<URenderGridMoviePipelineRenderJob>* EntryPtr = Entries.Find(Job))
617   Если (TObjectPtr<URenderGridMoviePipelineRenderJob> Entry = *EntryPtr; IsValid(Entry))
619     Возвращает Entry->GetStatusPercentage()
622 Возвращает 0
```

<a id="sym-319750"></a>

## URenderGridQueue::GetJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 625 · function

```
TArray<URenderGridJob * > URenderGridQueue::GetJobs() const
```

AST · строки 625–643

```
627 Объявляет — TArray<URenderGridJob*> Jobs;
628 Вызывает Jobs.Reserve(Entries.Num())
629 Перебор — for (const TTuple<TObjectPtr<URenderGridJob>, TObjectPtr<URenderGridMoviePipelineRenderJob>>& EntryEntry : Entries)
631   Если (const TObjectPtr<URenderGridJob> Job = EntryEntry.Key; IsValid(Job))
633     Если (const TObjectPtr<URenderGridMoviePipelineRenderJob> Entry = EntryEntry.Value; IsValid(Entry))
635       Если (Entry->CanExecute())
637         Вызывает Jobs.Add(Job)
642 Возвращает Jobs
```

<a id="sym-319751"></a>

## URenderGridQueue::GetJobsCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 645 · function

```
int32 URenderGridQueue::GetJobsCount() const
```

AST · строки 645–662

```
647 Объявляет — int32 JobsCount = 0;
648 Перебор — for (const TTuple<TObjectPtr<URenderGridJob>, TObjectPtr<URenderGridMoviePipelineRenderJob>>& EntryEntry : Entries)
650   Если (const TObjectPtr<URenderGridJob> Job = EntryEntry.Key; IsValid(Job))
652     Если (const TObjectPtr<URenderGridMoviePipelineRenderJob> Entry = EntryEntry.Value; IsValid(Entry))
654       Если (Entry->CanExecute())
656         Операция — JobsCount++
661 Возвращает JobsCount
```

<a id="sym-319752"></a>

## URenderGridQueue::GetJobsRemainingCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 664 · function

```
int32 URenderGridQueue::GetJobsRemainingCount() const
```

AST · строки 664–686

```
666 Если (bCanceled || bFinished)
668   Возвращает 0
671 Объявляет — int32 JobsCount = 0;
672 Перебор — for (const TObjectPtr<URenderGridJob>& Job : RemainingJobs)
674   Если (const TObjectPtr<URenderGridMoviePipelineRenderJob>* EntryPtr = Entries.Find(Job))
676     Если (const TObjectPtr<URenderGridMoviePipelineRenderJob> Entry = *EntryPtr; IsValid(Entry))
678       Если (Entry->CanExecute())
680         Операция — JobsCount++
685 Возвращает FMath::Min<int32>(GetJobsCount(), JobsCount + 1)
```

<a id="sym-319753"></a>

## URenderGridQueue::GetJobsCompletedCount

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 688 · function

```
int32 URenderGridQueue::GetJobsCompletedCount() const
```

AST · строки 688–691

```
690 Возвращает FMath::Max<int32>(0, GetJobsCount() - GetJobsRemainingCount())
```

<a id="sym-319754"></a>

## URenderGridQueue::GetStatus

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 693 · function

```
FString URenderGridQueue::GetStatus() const
```

AST · строки 693–712

```
695 Если (bCanceled || bFinished)
697   Возвращает TEXT("Done")
699 Если (!bStarted)
701   Возвращает TEXT("Waiting to be executed")
703 Если (!IsCurrentlyRendering())
705   Возвращает TEXT("Waiting in queue")
707 Если (bPaused)
709   Возвращает TEXT("Paused")
711 Возвращает TEXT("Rendering...")
```

<a id="sym-319755"></a>

## URenderGridQueue::GetStatusPercentage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 714 · function

```
float URenderGridQueue::GetStatusPercentage() const
```

AST · строки 714–732

```
716 Если (bCanceled || bFinished)
718   Возвращает 100.0
721 Объявляет — double JobsCount = GetJobsCount();
722 Если (JobsCount <= 0)
724   Возвращает 0.0
726 Объявляет — double RemainingCount = GetJobsRemainingCount();
727 Если (IsValid(CurrentEntry))
729   Обновляет RemainingCount операцией -= с (CurrentEntry->GetStatusPercentage() / 100)
731 Возвращает FMath::Clamp(100.0 - ((RemainingCount / JobsCount) * 100), 0.0, 100.0)
```

<a id="sym-319756"></a>

## URenderGridQueue::OnStart

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 735 · function

```
void URenderGridQueue::OnStart()
```

AST · строки 735–777

```
737 Если (bStarted || bCanceled || bFinished)
739   Завершает вызов без значения
741 Записывает в bStarted значение true
743 Вызывает OnExecuteStartedDelegate.Broadcast(this)
744 Вызывает OnExecuteStartedDelegate.Clear()
745 Вызывает AddToRoot()
747 Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this]() { if (!RenderGrid->GetLevel().IsValid()) { FEditorFileUtils::LoadMap(RenderGrid->GetLevel().ToString(), false, true); } }))
754 Вызывает Queue->DelayFrames(1)
756 Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this]() { PreviousFrameLimitSettings = UE::RenderGrid::Private::FRenderGridUtils::DisableFpsLimit(); }))
760 Вызывает Queue->DelayFrames(1)
762 Если (Args.bIsBatchRender)
764   Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this]() { if (IsValid(RenderGrid)) { RenderGrid->BeginBatchRender(this); } }))
771   Вызывает Queue->DelayFrames(2)
774 Вызывает OnProcessJob(nullptr)
776 Вызывает AddRenderingQueue(this)
```

<a id="sym-319757"></a>

## URenderGridQueue::OnStart::__anon408476180102

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 748 · function

```
URenderGridQueue::OnStart::__anon408476180102()
```

Лямбда AST · строки 748–753

```
747 Захват лямбды — [this]
749 Если (!RenderGrid->GetLevel().IsValid())
751   Вызывает FEditorFileUtils::LoadMap(RenderGrid->GetLevel().ToString(), false, true)
```

<a id="sym-319758"></a>

## URenderGridQueue::OnStart::__anon408476180202

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 757 · function

```
URenderGridQueue::OnStart::__anon408476180202()
```

Лямбда AST · строки 757–759

```
756 Захват лямбды — [this]
758 Записывает в PreviousFrameLimitSettings значение UE::RenderGrid::Private::FRenderGridUtils::DisableFpsLimit()
```

<a id="sym-319759"></a>

## URenderGridQueue::OnStart::__anon408476180302

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 765 · function

```
URenderGridQueue::OnStart::__anon408476180302()
```

Лямбда AST · строки 765–770

```
764 Захват лямбды — [this]
766 Если (IsValid(RenderGrid))
768   Вызывает RenderGrid->BeginBatchRender(this)
```

<a id="sym-319760"></a>

## URenderGridQueue::OnProcessJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 779 · function

```
void URenderGridQueue::OnProcessJob(URenderGridJob * Job)
```

AST · строки 779–861

```
781 Если (IsValid(Job) && !bCanceled && !bFinished)
783   Если (TObjectPtr<URenderGridMoviePipelineRenderJob>* EntryPtr = Entries.Find(Job))
785     Если (URenderGridMoviePipelineRenderJob* Entry = *EntryPtr; IsValid(Entry))
787       Записывает в CurrentJob значение Job
788       Записывает в CurrentEntry значение Entry
790       Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueActionReturningDelay::CreateLambda([this, Job, Entry]() -> UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay { Entry->OnWaitForEngineWarmUpCount(); if (IsValid(RenderGrid)) { PreviousProps = UE::RenderGrid::IRenderGridModule::Get().GetManager().ApplyJobPropValues(RenderGrid, Job); } return UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Frames(2 + (IsValid(RenderGrid) ? Job->GetWaitFramesBeforeRendering() : 0)); }))
800       Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this, Job, Entry]() { Entry->OnPreRenderEvent(); if (IsValid(RenderGrid) && IsValid(Job)) { RenderGrid->BeginJobRender(this, Job); } }))
809       Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueActionReturningDelayFuture::CreateLambda([Entry]() -> TSharedFuture<void> { return Entry->Execute(); }))
814       Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this, Job, Entry]() { Entry->OnPostRenderEvent(); if (IsValid(RenderGrid) && IsValid(Job)) { RenderGrid->EndJobRender(this, Job); } }))
823       Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueActionReturningDelay::CreateLambda([this]() -> UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay { UE::RenderGrid::IRenderGridModule::Get().GetManager().RestorePropValues(PreviousProps); PreviousProps = FRenderGridManagerPreviousPropValues(); return UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Frames(2); }))
830       Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this, Entry]() { if (Entry->IsCanceled()) { Cancel(); } }))
841 Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this]() { while (!RemainingJobs.IsEmpty() && !bCanceled && !bFinished) { TObjectPtr<URenderGridJob> NextJob = RemainingJobs[0]; RemainingJobs.RemoveAt(0, EAllowShrinking::No); if (IsValid(NextJob)) { OnProcessJob(NextJob); return; } } Queue->DelayFrames(2); Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this]() { OnFinish(); })); }))
```

<a id="sym-319761"></a>

## URenderGridQueue::OnProcessJob::__anon408476180402

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 791 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay URenderGridQueue::OnProcessJob::__anon408476180402()
```

Лямбда AST · строки 791–798

```
790 Захват лямбды — [this, Job, Entry]
792 Вызывает Entry->OnWaitForEngineWarmUpCount()
793 Если (IsValid(RenderGrid))
795   Записывает в PreviousProps значение UE::RenderGrid::IRenderGridModule::Get().GetManager().ApplyJobPropValues(RenderGrid, Job)
797 Возвращает UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Frames(2 + (IsValid(RenderGrid) ? Job->GetWaitFramesBeforeRendering() : 0))
```

<a id="sym-319762"></a>

## URenderGridQueue::OnProcessJob::__anon408476180502

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 801 · function

```
URenderGridQueue::OnProcessJob::__anon408476180502()
```

Лямбда AST · строки 801–807

```
800 Захват лямбды — [this, Job, Entry]
802 Вызывает Entry->OnPreRenderEvent()
803 Если (IsValid(RenderGrid) && IsValid(Job))
805   Вызывает RenderGrid->BeginJobRender(this, Job)
```

<a id="sym-319763"></a>

## URenderGridQueue::OnProcessJob::__anon408476180602

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 810 · function

```
TSharedFuture<void> URenderGridQueue::OnProcessJob::__anon408476180602()
```

Лямбда AST · строки 810–812

```
809 Захват лямбды — [Entry]
811 Возвращает Entry->Execute()
```

<a id="sym-319764"></a>

## URenderGridQueue::OnProcessJob::__anon408476180702

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 815 · function

```
URenderGridQueue::OnProcessJob::__anon408476180702()
```

Лямбда AST · строки 815–821

```
814 Захват лямбды — [this, Job, Entry]
816 Вызывает Entry->OnPostRenderEvent()
817 Если (IsValid(RenderGrid) && IsValid(Job))
819   Вызывает RenderGrid->EndJobRender(this, Job)
```

<a id="sym-319765"></a>

## URenderGridQueue::OnProcessJob::__anon408476180802

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 824 · function

```
UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay URenderGridQueue::OnProcessJob::__anon408476180802()
```

Лямбда AST · строки 824–828

```
823 Захват лямбды — [this]
825 Вызывает UE::RenderGrid::IRenderGridModule::Get().GetManager().RestorePropValues(PreviousProps)
826 Записывает в PreviousProps значение FRenderGridManagerPreviousPropValues()
827 Возвращает UE::RenderGrid::Private::FRenderGridGenericExecutionQueueDelay::Frames(2)
```

<a id="sym-319766"></a>

## URenderGridQueue::OnProcessJob::__anon408476180902

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 831 · function

```
URenderGridQueue::OnProcessJob::__anon408476180902()
```

Лямбда AST · строки 831–836

```
830 Захват лямбды — [this, Entry]
832 Если (Entry->IsCanceled())
834   Вызывает Cancel()
```

<a id="sym-319767"></a>

## URenderGridQueue::OnProcessJob::__anon408476180a02

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 842 · function

```
URenderGridQueue::OnProcessJob::__anon408476180a02()
```

Лямбда AST · строки 842–860

```
841 Захват лямбды — [this]
843 Цикл с условием — while (!RemainingJobs.IsEmpty() && !bCanceled && !bFinished)
845   Объявляет — TObjectPtr<URenderGridJob> NextJob = RemainingJobs[0];
846   Вызывает RemainingJobs.RemoveAt(0, EAllowShrinking::No)
848   Если (IsValid(NextJob))
850     Вызывает OnProcessJob(NextJob)
851     Завершает вызов без значения
855 Вызывает Queue->DelayFrames(2)
856 Вызывает Queue->Add(UE::RenderGrid::Private::FRenderGridGenericExecutionQueueAction::CreateLambda([this]() { OnFinish(); }))
```

<a id="sym-319768"></a>

## URenderGridQueue::OnProcessJob::__anon408476180a02::__anon408476180b02

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 857 · function

```
URenderGridQueue::OnProcessJob::__anon408476180a02::__anon408476180b02()
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — [this]
858 Вызывает OnFinish()
```

<a id="sym-319769"></a>

## URenderGridQueue::OnFinish

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGrid/RenderGridQueue.cpp, строка 863 · function

```
void URenderGridQueue::OnFinish()
```

AST · строки 863–895

```
865 Если (bFinished)
867   Завершает вызов без значения
869 Записывает в bFinished значение true
871 Если (!bStarted)
873   Завершает вызов без значения
876 Если (GetCurrentlyRenderingQueue() == this)
878   Вызывает DoNextRenderingQueue()
881 Вызывает Queue->Stop()
883 Если (Args.bIsBatchRender && IsValid(RenderGrid))
885   Вызывает RenderGrid->EndBatchRender(this)
888 Вызывает UE::RenderGrid::Private::FRenderGridUtils::RestoreFpsLimit(PreviousFrameLimitSettings)
889 Записывает в PreviousFrameLimitSettings значение FRenderGridPreviousEngineFpsSettings()
891 Вызывает RemoveFromRoot()
893 Вызывает OnExecuteFinishedDelegate.Broadcast(this, !bCanceled)
894 Вызывает OnExecuteFinishedDelegate.Clear()
```

<a id="sym-319770"></a>

## UE::RenderGrid::Private::FRenderGridModule::StartupModule

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 14 · function

```
void UE::RenderGrid::Private::FRenderGridModule::StartupModule()
```

Границы Ctags · строки 14–19

```
16 Вызывает IFileManager::Get().DeleteDirectory(*FRenderGridManager::TmpRenderedFramesPath, false, true)
17 Вызывает RegisterPropsSourceFactories()
18 Вызывает CreateManager()
```

<a id="sym-319771"></a>

## UE::RenderGrid::Private::FRenderGridModule::ShutdownModule

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 21 · function

```
void UE::RenderGrid::Private::FRenderGridModule::ShutdownModule()
```

Границы Ctags · строки 21–25

```
23 Вызывает RemoveManager()
24 Вызывает UnregisterPropsSourceFactories()
```

<a id="sym-319772"></a>

## UE::RenderGrid::Private::FRenderGridModule::CreateManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 28 · function

```
void UE::RenderGrid::Private::FRenderGridModule::CreateManager()
```

Границы Ctags · строки 28–31

```
30 Записывает в Manager значение MakeUnique<FRenderGridManager>()
```

<a id="sym-319773"></a>

## UE::RenderGrid::Private::FRenderGridModule::RemoveManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 33 · function

```
void UE::RenderGrid::Private::FRenderGridModule::RemoveManager()
```

Передаёт управление Manager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 33–36

```
35 Вызывает Manager.Reset()
```

<a id="sym-319774"></a>

## UE::RenderGrid::Private::FRenderGridModule::GetManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 38 · function

```
UE::RenderGrid::FRenderGridManager & UE::RenderGrid::Private::FRenderGridModule::GetManager() const
```

Границы Ctags · строки 38–42

```
40 Вызывает check(Manager.IsValid())
41 Возвращает *Manager
```

<a id="sym-319775"></a>

## UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactories

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 45 · function

```
void UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactories()
```

Границы Ctags · строки 45–49

```
47 Вызывает RegisterPropsSourceFactory(ERenderGridPropsSourceType::Local, MakeShared<FRenderGridPropsSourceFactoryLocal>())
48 Вызывает RegisterPropsSourceFactory(ERenderGridPropsSourceType::RemoteControl, MakeShared<FRenderGridPropsSourceFactoryRemoteControl>())
```

<a id="sym-319776"></a>

## UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactories

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 51 · function

```
void UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactories()
```

Границы Ctags · строки 51–55

```
53 Вызывает UnregisterPropsSourceFactory(ERenderGridPropsSourceType::Local)
54 Вызывает UnregisterPropsSourceFactory(ERenderGridPropsSourceType::RemoteControl)
```

<a id="sym-319777"></a>

## UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 57 · function

```
void UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactory(const ERenderGridPropsSourceType PropsSourceType,const TSharedPtr<IRenderGridPropsSourceFactory> & InFactory)
```

Передаёт управление PropsSourceFactories.Add с аргументами PropsSourceType, InFactory. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 57–60

```
59 Вызывает PropsSourceFactories.Add(PropsSourceType, InFactory)
```

<a id="sym-319778"></a>

## UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 62 · function

```
void UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactory(const ERenderGridPropsSourceType PropsSourceType)
```

Передаёт управление PropsSourceFactories.Remove с аргументами PropsSourceType. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 62–65

```
64 Вызывает PropsSourceFactories.Remove(PropsSourceType)
```

<a id="sym-319779"></a>

## UE::RenderGrid::Private::FRenderGridModule::CreatePropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.cpp, строка 67 · function

```
URenderGridPropsSourceBase * UE::RenderGrid::Private::FRenderGridModule::CreatePropsSource(ERenderGridPropsSourceType PropsSourceType,UObject * PropsSourceOrigin)
```

Границы Ctags · строки 67–82

```
69 Объявляет — TSharedPtr<IRenderGridPropsSourceFactory>* FactoryPtr = PropsSourceFactories.Find(PropsSourceType);
70 Если (!FactoryPtr)
72   Возвращает nullptr
75 Объявляет — TSharedPtr<IRenderGridPropsSourceFactory> Factory = *FactoryPtr;
76 Если (!Factory)
78   Возвращает nullptr
81 Возвращает Factory->CreateInstance(PropsSourceOrigin)
```

<a id="sym-319780"></a>

## UE::RenderGrid::Private::FRenderGridModule::StartupModule

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 19 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::StartupModule()
```

[Разбор связанной реализации](symbols-0320.md#sym-319770)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-319781"></a>

## UE::RenderGrid::Private::FRenderGridModule::ShutdownModule

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 20 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0320.md#sym-319771)

<a id="sym-319782"></a>

## UE::RenderGrid::Private::FRenderGridModule::GetManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 24 · prototype

```
FRenderGridManager & UE::RenderGrid::Private::FRenderGridModule::GetManager() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319774)

Комментарий исходника

```
~ Begin IRenderGridModule interface
```

<a id="sym-319783"></a>

## UE::RenderGrid::Private::FRenderGridModule::CreatePropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 26 · prototype

```
URenderGridPropsSourceBase * UE::RenderGrid::Private::FRenderGridModule::CreatePropsSource(ERenderGridPropsSourceType PropsSourceType,UObject * PropsSourceOrigin)
```

[Разбор связанной реализации](symbols-0320.md#sym-319779)

<a id="sym-319784"></a>

## UE::RenderGrid::Private::FRenderGridModule::GetPropsSourceFactories

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 27 · function

```
const TMap<ERenderGridPropsSourceType,TSharedPtr<IRenderGridPropsSourceFactory>> & UE::RenderGrid::Private::FRenderGridModule::GetPropsSourceFactories() const
```

Границы Ctags · строки 27–27

```
27 Возвращает PropsSourceFactories
```

<a id="sym-319785"></a>

## UE::RenderGrid::Private::FRenderGridModule::CreateManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 31 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::CreateManager()
```

[Разбор связанной реализации](symbols-0320.md#sym-319772)

<a id="sym-319786"></a>

## UE::RenderGrid::Private::FRenderGridModule::RemoveManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 32 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::RemoveManager()
```

[Разбор связанной реализации](symbols-0320.md#sym-319773)

<a id="sym-319787"></a>

## UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactories

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 34 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactories()
```

[Разбор связанной реализации](symbols-0320.md#sym-319775)

<a id="sym-319788"></a>

## UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactories

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 35 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactories()
```

[Разбор связанной реализации](symbols-0320.md#sym-319776)

<a id="sym-319789"></a>

## UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 36 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::RegisterPropsSourceFactory(const ERenderGridPropsSourceType PropsSourceType,const TSharedPtr<IRenderGridPropsSourceFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319777)

<a id="sym-319790"></a>

## UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/RenderGridModule.h, строка 37 · prototype

```
void UE::RenderGrid::Private::FRenderGridModule::UnregisterPropsSourceFactory(const ERenderGridPropsSourceType PropsSourceType)
```

[Разбор связанной реализации](symbols-0320.md#sym-319778)

<a id="sym-319791"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Tick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridGenericExecutionQueue.cpp, строка 6 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Tick(float DeltaTime)
```

Границы Ctags · строки 6–39

```
8 Если (DelayRemainingFrames > 0)
10   Операция — DelayRemainingFrames--
12 Если (DelayRemainingSeconds > 0)
14   Обновляет DelayRemainingSeconds операцией -= с DeltaTime
17 Если (DelayRemainingFuture.IsValid())
19   Если (!DelayRemainingFuture.IsReady())
21     Завершает вызов без значения
23   Записывает в DelayRemainingFuture значение TFuture<void>()
25 Если (DelayRemainingFutureReturningDelay.IsValid())
27   Если (!DelayRemainingFutureReturningDelay.IsReady())
29     Завершает вызов без значения
31   Вызывает QueueDelay(DelayRemainingFutureReturningDelay.Get())
32   Записывает в DelayRemainingFutureReturningDelay значение TFuture<FRenderGridGenericExecutionQueueDelay>()
35 Если (!bExecuting || ((DelayRemainingFrames <= 0) && (DelayRemainingSeconds <= 0)))
37   Вызывает ExecuteNext()
```

<a id="sym-319792"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Start

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridGenericExecutionQueue.cpp, строка 41 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Start()
```

Выполняет присваивание bRunning из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 41–44

```
43 Записывает в bRunning значение true
```

<a id="sym-319793"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Stop

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridGenericExecutionQueue.cpp, строка 46 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::Stop()
```

Выполняет присваивание bRunning из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 46–49

```
48 Записывает в bRunning значение false
```

<a id="sym-319794"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNext

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridGenericExecutionQueue.cpp, строка 51 · function

```
void UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNext()
```

Границы Ctags · строки 51–75

```
53 Записывает в bExecuting значение true
54 Цикл с условием — while (true)
56   Если (DelayRemainingFuture.IsValid() || DelayRemainingFutureReturningDelay.IsValid())
59     Завершает вызов без значения
61   Если (ExecuteNextDelay())
64     Завершает вызов без значения
66   Если (bRunning && ExecuteNextEntry())
69     Переходит к следующей итерации — continue;
71   Выходит из ближайшего цикла или switch — break;
74 Записывает в bExecuting значение false
```

<a id="sym-319795"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextDelay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridGenericExecutionQueue.cpp, строка 77 · function

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextDelay()
```

Границы Ctags · строки 77–105

```
79 Цикл с условием — while (true)
81   Если (TDoubleLinkedList<FRenderGridGenericExecutionQueueDelay>::TDoubleLinkedListNode* DelayNode = QueuedDelays.GetHead())
84     Объявляет — const FRenderGridGenericExecutionQueueDelay& Delay = DelayNode->GetValue();
85     Если (Delay.MinimumFrames > 0)
87       Записывает в DelayRemainingFrames значение Delay.MinimumFrames
89     Если (Delay.MinimumSeconds > 0)
91       Записывает в DelayRemainingSeconds значение Delay.MinimumSeconds
95     Вызывает QueuedDelays.RemoveNode(DelayNode)
97     Если ((DelayRemainingFrames <= 0) && (DelayRemainingSeconds <= 0))
99       Переходит к следующей итерации — continue;
101     Возвращает true
103   Возвращает false
```

<a id="sym-319796"></a>

## UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextEntry

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridGenericExecutionQueue.cpp, строка 107 · function

```
bool UE::RenderGrid::Private::FRenderGridGenericExecutionQueue::ExecuteNextEntry()
```

Границы Ctags · строки 107–136

```
109 Если (TDoubleLinkedList<FRenderGridGenericExecutionQueueEntry>::TDoubleLinkedListNode* EntryNode = QueuedEntries.GetHead())
112   Объявляет — const FRenderGridGenericExecutionQueueEntry& Entry = EntryNode->GetValue();
114   Вызывает Entry.ActionRegular.ExecuteIfBound()
116   Если (Entry.ActionReturningDelay.IsBound())
118     Вызывает QueueDelay(Entry.ActionReturningDelay.Execute())
121   Если (Entry.ActionReturningDelayFuture.IsBound())
123     Записывает в DelayRemainingFuture значение Entry.ActionReturningDelayFuture.Execute()
126   Если (Entry.ActionReturningDelayFutureReturningDelay.IsBound())
128     Записывает в DelayRemainingFutureReturningDelay значение Entry.ActionReturningDelayFutureReturningDelay.Execute()
132   Вызывает QueuedEntries.RemoveNode(EntryNode)
133   Возвращает true
135 Возвращает false
```

<a id="sym-319797"></a>

## URenderGridRemoteControlUtils::URenderGridRemoteControlUtils

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 16 · function

```
URenderGridRemoteControlUtils::URenderGridRemoteControlUtils(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–16

```
16 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-319798"></a>

## CastDoubleToNumericType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 20 · function

```
NumericType CastDoubleToNumericType(const double Value)
```

AST · строки 20–38

```
22 Если (std::is_same_v<NumericType, double>)
24   Возвращает Value
26 Иначе
28   Если (Value < TNumericLimits<NumericType>::Lowest())
30     Возвращает TNumericLimits<NumericType>::Lowest()
32   Если (Value > TNumericLimits<NumericType>::Max())
34     Возвращает TNumericLimits<NumericType>::Max()
36   Возвращает static_cast<NumericType>(Value)
```

<a id="sym-319799"></a>

## ParseJsonAsNumericType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 42 · function

```
void ParseJsonAsNumericType(const FString & Json,const NumericType DefaultValue,NumericType & Value,bool & bSuccess)
```

AST · строки 42–53

```
44 Объявляет — TSharedPtr<FJsonValue> JsonValue = UE::RenderGrid::Private::FRenderGridUtils::ParseJson(Json);
45 Если (!JsonValue.IsValid())
47   Записывает в bSuccess значение false
48   Записывает в Value значение DefaultValue
49   Завершает вызов без значения
51 Записывает в bSuccess значение true
52 Записывает в Value значение CastDoubleToNumericType<NumericType>(JsonValue->AsNumber())
```

<a id="sym-319800"></a>

## ParseJsonAsStructType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 55 · function

```
void ParseJsonAsStructType(const FString & Json,void * Value,UStruct & ValueTypeInfo,bool & bSuccess)
```

AST · строки 55–65

```
57 Объявляет — FTCHARToUTF16 UTF16String(*Json, Json.Len());
58 Объявляет — TArray<uint8> Bytes = TArray(reinterpret_cast<const uint8*>(UTF16String.Get()), UTF16String.Length() * sizeof(UTF16CHAR));
60 Объявляет — FMemoryReader Reader = FMemoryReader(Bytes);
61 Объявляет — FJsonStructDeserializerBackend ReaderBackend = FJsonStructDeserializerBackend(Reader);
63 Записывает в bSuccess значение FStructDeserializer::Deserialize(Value, ValueTypeInfo, ReaderBackend)
64 Вызывает Reader.Close()
```

<a id="sym-319801"></a>

## ParseJsonAsStructType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 67 · function

```
void ParseJsonAsStructType(const FString & Json,const FInstancedStruct & DefaultValue,FInstancedStruct & Value,bool & bSuccess)
```

AST · строки 67–85

```
69 Если (!DefaultValue.IsValid())
71   Записывает в bSuccess значение false
72   Записывает в Value значение DefaultValue
73   Завершает вызов без значения
75 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShareable(new FStructOnScope(DefaultValue.GetScriptStruct()));
76 Объявляет — UStruct* ValueTypeInfo = const_cast<UStruct*>(StructOnScope->GetStruct());
77 Вызывает ParseJsonAsStructType(Json, StructOnScope->GetStructMemory(), *ValueTypeInfo, bSuccess)
78 Если (!bSuccess)
80   Записывает в Value значение DefaultValue
81   Завершает вызов без значения
83 Записывает в Value значение FInstancedStruct()
84 Вызывает Value.InitializeAs(DefaultValue.GetScriptStruct(), StructOnScope->GetStructMemory())
```

<a id="sym-319802"></a>

## ParseJsonAsStructType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 88 · function

```
void ParseJsonAsStructType(const FString & Json,const StructType & DefaultValue,StructType & Value,bool & bSuccess)
```

AST · строки 88–93

```
90 Объявляет — FInstancedStruct ValueWrapped = FInstancedStruct::Make<StructType>(Value);
91 Вызывает ParseJsonAsStructType(Json, FInstancedStruct::Make<StructType>(DefaultValue), ValueWrapped, bSuccess)
92 Записывает в Value значение ValueWrapped.Get<StructType>()
```

<a id="sym-319803"></a>

## URenderGridRemoteControlUtils::ParseJsonAsByte

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 95 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsByte(const FString & Json,const uint8 DefaultValue,bool & bSuccess,uint8 & Value)
```

AST · строки 95–98

```
97 Вызывает ParseJsonAsNumericType<uint8>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319804"></a>

## URenderGridRemoteControlUtils::ParseJsonAsInt32

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 100 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsInt32(const FString & Json,const int32 DefaultValue,bool & bSuccess,int32 & Value)
```

AST · строки 100–103

```
102 Вызывает ParseJsonAsNumericType<int32>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319805"></a>

## URenderGridRemoteControlUtils::ParseJsonAsInt64

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 105 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsInt64(const FString & Json,const int64 DefaultValue,bool & bSuccess,int64 & Value)
```

AST · строки 105–108

```
107 Вызывает ParseJsonAsNumericType<int64>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319806"></a>

## URenderGridRemoteControlUtils::ParseJsonAsFloat

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 110 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsFloat(const FString & Json,const double DefaultValue,bool & bSuccess,double & Value)
```

AST · строки 110–113

```
112 Вызывает ParseJsonAsNumericType<double>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319807"></a>

## URenderGridRemoteControlUtils::ParseJsonAsBoolean

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 115 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsBoolean(const FString & Json,const bool DefaultValue,bool & bSuccess,bool & Value)
```

AST · строки 115–126

```
117 Объявляет — TSharedPtr<FJsonValue> JsonValue = UE::RenderGrid::Private::FRenderGridUtils::ParseJson(Json);
118 Если (!JsonValue.IsValid())
120   Записывает в bSuccess значение false
121   Записывает в Value значение DefaultValue
122   Завершает вызов без значения
124 Записывает в bSuccess значение true
125 Записывает в Value значение JsonValue->AsBool()
```

<a id="sym-319808"></a>

## URenderGridRemoteControlUtils::ParseJsonAsString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 128 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsString(const FString & Json,const FString & DefaultValue,bool & bSuccess,FString & Value)
```

AST · строки 128–139

```
130 Объявляет — TSharedPtr<FJsonValue> JsonValue = UE::RenderGrid::Private::FRenderGridUtils::ParseJson(Json);
131 Если (!JsonValue.IsValid())
133   Записывает в bSuccess значение false
134   Записывает в Value значение DefaultValue
135   Завершает вызов без значения
137 Записывает в bSuccess значение true
138 Записывает в Value значение JsonValue->AsString()
```

<a id="sym-319809"></a>

## URenderGridRemoteControlUtils::ParseJsonAsName

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 141 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsName(const FString & Json,const FName & DefaultValue,bool & bSuccess,FName & Value)
```

AST · строки 141–146

```
143 Объявляет — FString ValueString;
144 Вызывает ParseJsonAsString(Json, DefaultValue.ToString(), bSuccess, ValueString)
145 Записывает в Value значение FName(ValueString)
```

<a id="sym-319810"></a>

## URenderGridRemoteControlUtils::ParseJsonAsText

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 148 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsText(const FString & Json,const FText & DefaultValue,bool & bSuccess,FText & Value)
```

AST · строки 148–166

```
150 Объявляет — TSharedPtr<FJsonValue> JsonValue = UE::RenderGrid::Private::FRenderGridUtils::ParseJson(Json);
151 Если (!JsonValue.IsValid())
153   Записывает в bSuccess значение false
154   Записывает в Value значение DefaultValue
155   Завершает вызов без значения
157 Объявляет — FText TextValue;
158 Если (!FTextStringHelper::ReadFromBuffer(*JsonValue->AsString(), TextValue))
160   Записывает в bSuccess значение false
161   Записывает в Value значение DefaultValue
162   Завершает вызов без значения
164 Записывает в bSuccess значение true
165 Записывает в Value значение TextValue
```

<a id="sym-319811"></a>

## URenderGridRemoteControlUtils::ParseJsonAsObjectReference

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 168 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsObjectReference(const FString & Json,UObject * DefaultValue,bool & bSuccess,UObject * & Value)
```

AST · строки 168–193

```
170 Объявляет — FString ObjectPath;
171 Вызывает ParseJsonAsString(Json, TEXT(""), bSuccess, ObjectPath)
172 Если (!bSuccess || ObjectPath.IsEmpty())
174   Записывает в bSuccess значение false
175   Записывает в Value значение DefaultValue
176   Завершает вызов без значения
178 Объявляет — FSoftObjectPath SoftObjectPath = FSoftObjectPath(ObjectPath);
179 Если (!SoftObjectPath.IsValid())
181   Записывает в bSuccess значение false
182   Записывает в Value значение DefaultValue
183   Завершает вызов без значения
185 Записывает в Value значение TSoftObjectPtr(SoftObjectPath).LoadSynchronous()
186 Если (!IsValid(Value))
188   Записывает в bSuccess значение false
189   Записывает в Value значение DefaultValue
190   Завершает вызов без значения
192 Записывает в bSuccess значение true
```

<a id="sym-319812"></a>

## URenderGridRemoteControlUtils::ParseJsonAsClassReference

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 195 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsClassReference(const FString & Json,UClass * DefaultValue,bool & bSuccess,UClass * & Value)
```

AST · строки 195–220

```
197 Объявляет — FString ClassPath;
198 Вызывает ParseJsonAsString(Json, TEXT(""), bSuccess, ClassPath)
199 Если (!bSuccess || ClassPath.IsEmpty())
201   Записывает в bSuccess значение false
202   Записывает в Value значение DefaultValue
203   Завершает вызов без значения
205 Объявляет — FSoftClassPath SoftClassPath = FSoftClassPath(ClassPath);
206 Если (!SoftClassPath.IsValid())
208   Записывает в bSuccess значение false
209   Записывает в Value значение DefaultValue
210   Завершает вызов без значения
212 Записывает в Value значение TSoftClassPtr(SoftClassPath).LoadSynchronous()
213 Если (!IsValid(Value))
215   Записывает в bSuccess значение false
216   Записывает в Value значение DefaultValue
217   Завершает вызов без значения
219 Записывает в bSuccess значение true
```

<a id="sym-319813"></a>

## URenderGridRemoteControlUtils::ParseJsonAsStruct

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 222 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsStruct(const FString & Json,const FInstancedStruct & DefaultValue,bool & bSuccess,FInstancedStruct & Value)
```

Передаёт управление ParseJsonAsStructType с аргументами Json, DefaultValue, Value, bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает ParseJsonAsStructType(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319814"></a>

## URenderGridRemoteControlUtils::ParseJsonAsVector

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 227 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsVector(const FString & Json,const FVector & DefaultValue,bool & bSuccess,FVector & Value)
```

AST · строки 227–230

```
229 Вызывает ParseJsonAsStructType<FVector>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319815"></a>

## URenderGridRemoteControlUtils::ParseJsonAsRotator

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 232 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsRotator(const FString & Json,const FRotator & DefaultValue,bool & bSuccess,FRotator & Value)
```

AST · строки 232–235

```
234 Вызывает ParseJsonAsStructType<FRotator>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319816"></a>

## URenderGridRemoteControlUtils::ParseJsonAsTransform

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 237 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsTransform(const FString & Json,const FTransform & DefaultValue,bool & bSuccess,FTransform & Value)
```

AST · строки 237–240

```
239 Вызывает ParseJsonAsStructType<FTransform>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319817"></a>

## URenderGridRemoteControlUtils::ParseJsonAsColor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 242 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsColor(const FString & Json,const FColor & DefaultValue,bool & bSuccess,FColor & Value)
```

AST · строки 242–245

```
244 Вызывает ParseJsonAsStructType<FColor>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319818"></a>

## URenderGridRemoteControlUtils::ParseJsonAsLinearColor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 247 · function

```
void URenderGridRemoteControlUtils::ParseJsonAsLinearColor(const FString & Json,const FLinearColor & DefaultValue,bool & bSuccess,FLinearColor & Value)
```

AST · строки 247–250

```
249 Вызывает ParseJsonAsStructType<FLinearColor>(Json, DefaultValue, Value, bSuccess)
```

<a id="sym-319819"></a>

## StructTypeToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 253 · function

```
void StructTypeToJson(const void * Value,UStruct & ValueTypeInfo,FString & Json)
```

AST · строки 253–264

```
255 Объявляет — TArray<uint8> Bytes;
256 Объявляет — FMemoryWriter Writer = FMemoryWriter(Bytes);
257 Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
259 Вызывает FStructSerializer::Serialize(Value, ValueTypeInfo, WriterBackend)
260 Вызывает Writer.Close()
262 Объявляет — const FUTF16ToTCHAR ConvertedString(reinterpret_cast<UTF16CHAR*>(Bytes.GetData()), Bytes.Num() / sizeof(UTF16CHAR));
263 Записывает в Json значение FString::ConstructFromPtrSize(ConvertedString.Get(), ConvertedString.Length()).TrimStartAndEnd()
```

<a id="sym-319820"></a>

## StructTypeToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 266 · function

```
void StructTypeToJson(const FInstancedStruct & Value,FString & Json)
```

AST · строки 266–275

```
268 Если (!Value.IsValid())
270   Записывает в Json значение TEXT("")
271   Завершает вызов без значения
273 Объявляет — UStruct* ValueTypeInfo = const_cast<UScriptStruct*>(Value.GetScriptStruct());
274 Вызывает StructTypeToJson(Value.GetMemory(), *ValueTypeInfo, Json)
```

<a id="sym-319821"></a>

## StructTypeToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 278 · function

```
void StructTypeToJson(const StructType & Value,FString & Json)
```

AST · строки 278–281

```
280 Вызывает StructTypeToJson(FInstancedStruct::Make<StructType>(Value), Json)
```

<a id="sym-319822"></a>

## URenderGridRemoteControlUtils::ByteToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 283 · function

```
void URenderGridRemoteControlUtils::ByteToJson(const uint8 Value,FString & Json)
```

AST · строки 283–286

```
285 Записывает в Json значение UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(MakeShareable(new FJsonValueNumber(Value)))
```

<a id="sym-319823"></a>

## URenderGridRemoteControlUtils::Int32ToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 288 · function

```
void URenderGridRemoteControlUtils::Int32ToJson(const int32 Value,FString & Json)
```

AST · строки 288–291

```
290 Записывает в Json значение UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(MakeShareable(new FJsonValueNumber(Value)))
```

<a id="sym-319824"></a>

## URenderGridRemoteControlUtils::Int64ToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 293 · function

```
void URenderGridRemoteControlUtils::Int64ToJson(const int64 Value,FString & Json)
```

AST · строки 293–296

```
295 Записывает в Json значение UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(MakeShareable(new FJsonValueNumber(Value)))
```

<a id="sym-319825"></a>

## URenderGridRemoteControlUtils::FloatToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 298 · function

```
void URenderGridRemoteControlUtils::FloatToJson(const double Value,FString & Json)
```

AST · строки 298–301

```
300 Записывает в Json значение UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(MakeShareable(new FJsonValueNumber(Value)))
```

<a id="sym-319826"></a>

## URenderGridRemoteControlUtils::BooleanToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 303 · function

```
void URenderGridRemoteControlUtils::BooleanToJson(const bool Value,FString & Json)
```

AST · строки 303–306

```
305 Записывает в Json значение UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(MakeShareable(new FJsonValueBoolean(Value)))
```

<a id="sym-319827"></a>

## URenderGridRemoteControlUtils::StringToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 308 · function

```
void URenderGridRemoteControlUtils::StringToJson(const FString & Value,FString & Json)
```

AST · строки 308–311

```
310 Записывает в Json значение UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(MakeShareable(new FJsonValueString(Value)))
```

<a id="sym-319828"></a>

## URenderGridRemoteControlUtils::NameToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 313 · function

```
void URenderGridRemoteControlUtils::NameToJson(const FName & Value,FString & Json)
```

AST · строки 313–316

```
315 Вызывает StringToJson(Value.ToString(), Json)
```

<a id="sym-319829"></a>

## URenderGridRemoteControlUtils::TextToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 318 · function

```
void URenderGridRemoteControlUtils::TextToJson(const FText & Value,FString & Json)
```

AST · строки 318–323

```
320 Объявляет — FString ValueAsString;
321 Вызывает FTextStringHelper::WriteToBuffer(ValueAsString, Value)
322 Вызывает StringToJson(ValueAsString, Json)
```

<a id="sym-319830"></a>

## URenderGridRemoteControlUtils::ObjectReferenceToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 325 · function

```
void URenderGridRemoteControlUtils::ObjectReferenceToJson(UObject * Value,FString & Json)
```

AST · строки 325–328

```
327 Вызывает StringToJson(GetPathNameSafe(Value), Json)
```

<a id="sym-319831"></a>

## URenderGridRemoteControlUtils::ClassReferenceToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 330 · function

```
void URenderGridRemoteControlUtils::ClassReferenceToJson(UClass * Value,FString & Json)
```

AST · строки 330–333

```
332 Вызывает StringToJson(GetPathNameSafe(Value), Json)
```

<a id="sym-319832"></a>

## URenderGridRemoteControlUtils::StructToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 335 · function

```
void URenderGridRemoteControlUtils::StructToJson(const FInstancedStruct & Value,FString & Json)
```

Передаёт управление StructTypeToJson с аргументами Value, Json. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает StructTypeToJson(Value, Json)
```

<a id="sym-319833"></a>

## URenderGridRemoteControlUtils::VectorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 340 · function

```
void URenderGridRemoteControlUtils::VectorToJson(const FVector & Value,FString & Json)
```

AST · строки 340–343

```
342 Вызывает StructTypeToJson<FVector>(Value, Json)
```

<a id="sym-319834"></a>

## URenderGridRemoteControlUtils::RotatorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 345 · function

```
void URenderGridRemoteControlUtils::RotatorToJson(const FRotator & Value,FString & Json)
```

AST · строки 345–348

```
347 Вызывает StructTypeToJson<FRotator>(Value, Json)
```

<a id="sym-319835"></a>

## URenderGridRemoteControlUtils::TransformToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 350 · function

```
void URenderGridRemoteControlUtils::TransformToJson(const FTransform & Value,FString & Json)
```

AST · строки 350–353

```
352 Вызывает StructTypeToJson<FTransform>(Value, Json)
```

<a id="sym-319836"></a>

## URenderGridRemoteControlUtils::ColorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 355 · function

```
void URenderGridRemoteControlUtils::ColorToJson(const FColor & Value,FString & Json)
```

AST · строки 355–358

```
357 Вызывает StructTypeToJson<FColor>(Value, Json)
```

<a id="sym-319837"></a>

## URenderGridRemoteControlUtils::LinearColorToJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridRemoteControlUtils.cpp, строка 360 · function

```
void URenderGridRemoteControlUtils::LinearColorToJson(const FLinearColor & Value,FString & Json)
```

AST · строки 360–363

```
362 Вызывает StructTypeToJson<FLinearColor>(Value, Json)
```

<a id="sym-319838"></a>

## UE::RenderGrid::Private::FRenderGridUtils::IsImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 21 · function

```
bool UE::RenderGrid::Private::FRenderGridUtils::IsImage(const FString & ImagePath)
```

Границы Ctags · строки 21–36

```
23 Объявляет — static IImageWrapperModule* ImageWrapperModule = FModuleManager::LoadModulePtr<IImageWrapperModule>("ImageWrapper");
24 Если (ImageWrapperModule == nullptr)
26   Возвращает false
29 Объявляет — EImageFormat ImageFormat = ImageWrapperModule->GetImageFormatFromExtension(*ImagePath);
30 Если (ImageFormat == EImageFormat::Invalid)
32   Возвращает false
35 Возвращает true
```

<a id="sym-319839"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 38 · function

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::GetImage(const FString & ImagePath,UTexture2D * Texture2D,bool & bOutReusedGivenTexture2D)
```

Границы Ctags · строки 38–62

```
40 Объявляет — static IImageWrapperModule* ImageWrapperModule = FModuleManager::LoadModulePtr<IImageWrapperModule>("ImageWrapper");
41 Если (ImageWrapperModule == nullptr)
43   Записывает в bOutReusedGivenTexture2D значение (Texture2D == nullptr)
44   Возвращает nullptr
47 Объявляет — EImageFormat ImageFormat = ImageWrapperModule->GetImageFormatFromExtension(*ImagePath);
48 Если (ImageFormat == EImageFormat::Invalid)
50   Записывает в bOutReusedGivenTexture2D значение (Texture2D == nullptr)
51   Возвращает nullptr
54 Объявляет — TArray<uint8> ImageBytes = GetFileData(ImagePath);
55 Если (ImageBytes.Num() <= 0)
57   Записывает в bOutReusedGivenTexture2D значение (Texture2D == nullptr)
58   Возвращает nullptr
61 Возвращает BytesToExistingImage(ImageBytes, ImageFormat, Texture2D, bOutReusedGivenTexture2D)
```

<a id="sym-319840"></a>

## UE::RenderGrid::Private::FRenderGridUtils::BytesToImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 65 · function

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::BytesToImage(const TArray<uint8> & ByteArray,const EImageFormat ImageFormat)
```

Границы Ctags · строки 65–86

```
67 Объявляет — static IImageWrapperModule* ImageWrapperModule = FModuleManager::LoadModulePtr<IImageWrapperModule>("ImageWrapper");
68 Если (ImageWrapperModule == nullptr)
70   Возвращает nullptr
73 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule->CreateImageWrapper(ImageFormat);
74 Если (!ImageWrapper.IsValid() || !ImageWrapper->SetCompressed(ByteArray.GetData(), ByteArray.Num()))
76   Возвращает nullptr
79 Объявляет — TArray<uint8> Uncompressed;
80 Если (!ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, Uncompressed))
82   Возвращает nullptr
85 Возвращает DataToTexture2D(ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), Uncompressed.GetData(), Uncompressed.Num())
```

<a id="sym-319841"></a>

## UE::RenderGrid::Private::FRenderGridUtils::BytesToExistingImage

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 88 · function

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::BytesToExistingImage(const TArray<uint8> & ByteArray,const EImageFormat ImageFormat,UTexture2D * Texture2D,bool & bOutReusedGivenTexture2D)
```

Границы Ctags · строки 88–114

```
90 Объявляет — static IImageWrapperModule* ImageWrapperModule = FModuleManager::LoadModulePtr<IImageWrapperModule>("ImageWrapper");
91 Если (ImageWrapperModule == nullptr)
93   Записывает в bOutReusedGivenTexture2D значение (Texture2D == nullptr)
94   Возвращает nullptr
97 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule->CreateImageWrapper(ImageFormat);
98 Если (!ImageWrapper.IsValid() || !ImageWrapper->SetCompressed(ByteArray.GetData(), ByteArray.Num()))
100   Записывает в bOutReusedGivenTexture2D значение (Texture2D == nullptr)
101   Возвращает nullptr
104 Объявляет — TArray<uint8> Uncompressed;
105 Если (!ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, Uncompressed))
107   Записывает в bOutReusedGivenTexture2D значение (Texture2D == nullptr)
108   Возвращает nullptr
111 Объявляет — UTexture2D* NewTexture2D = DataToExistingTexture2D(ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), Uncompressed.GetData(), Uncompressed.Num(), Texture2D, bOutReusedGivenTexture2D);
112 Записывает в bOutReusedGivenTexture2D значение (Texture2D == NewTexture2D)
113 Возвращает NewTexture2D
```

<a id="sym-319842"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DataToTexture2D

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 117 · function

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::DataToTexture2D(int32 Width,int32 Height,const void * Src,SIZE_T Count)
```

Границы Ctags · строки 117–136

```
119 Объявляет — UTexture2D* Texture2D = UTexture2D::CreateTransient(Width, Height, PF_B8G8R8A8);
120 Если (Texture2D == nullptr)
122   Возвращает nullptr
124 Записывает в Texture2D->bNoTiling значение true
126 Ветка препроцессора — #if WITH_EDITORONLY_DATA
127   Записывает в Texture2D->MipGenSettings значение TMGS_NoMipmaps
130 Объявляет — void* TextureData = Texture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
131 Вызывает FMemory::Memcpy(TextureData, Src, Count)
132 Вызывает Texture2D->GetPlatformData()->Mips[0].BulkData.Unlock()
134 Вызывает Texture2D->UpdateResource()
135 Возвращает Texture2D
```

<a id="sym-319843"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DataToExistingTexture2D

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 138 · function

```
UTexture2D * UE::RenderGrid::Private::FRenderGridUtils::DataToExistingTexture2D(int32 Width,int32 Height,const void * Src,SIZE_T Count,UTexture2D * Texture2D,bool & bOutReusedGivenTexture2D)
```

Границы Ctags · строки 138–165

```
140 Объявляет — UTexture2D* OriginalTexture2D = Texture2D;
142 Записывает в bOutReusedGivenTexture2D значение true
143 Если ((Texture2D == nullptr) || (Texture2D->GetSizeX() != Width) || (Texture2D->GetSizeY() != Height) || (Texture2D->GetPixelFormat() != PF_B8G8R8A8))
145   Записывает в bOutReusedGivenTexture2D значение false
146   Записывает в Texture2D значение UTexture2D::CreateTransient(Width, Height, PF_B8G8R8A8)
148 Если (Texture2D == nullptr)
150   Записывает в bOutReusedGivenTexture2D значение (OriginalTexture2D == nullptr)
151   Возвращает nullptr
153 Записывает в Texture2D->bNoTiling значение true
155 Ветка препроцессора — #if WITH_EDITORONLY_DATA
156   Записывает в Texture2D->MipGenSettings значение TMGS_NoMipmaps
159 Объявляет — void* TextureData = Texture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
160 Вызывает FMemory::Memcpy(TextureData, Src, Count)
161 Вызывает Texture2D->GetPlatformData()->Mips[0].BulkData.Unlock()
163 Вызывает Texture2D->UpdateResource()
164 Возвращает Texture2D
```

<a id="sym-319844"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetFiles

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 168 · function

```
TArray<FString> UE::RenderGrid::Private::FRenderGridUtils::GetFiles(const FString & Directory,const bool bRecursive)
```

Границы Ctags · строки 168–193

```
170 Операция — class FRenderGridUtilsGetFilesVisitor : public IPlatformFile::FDirectoryVisitor { public: TArray<FString> Files; virtual bool Visit(const TCHAR* FileName, const bool bIsDirectory) override { if (!bIsDirectory) { Files.Add(FileName); } return true; } }
183 Объявляет — FRenderGridUtilsGetFilesVisitor GetFilesVisitor;
184 Если (bRecursive)
186   Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectoryRecursively(*Directory, GetFilesVisitor)
188 Иначе
190   Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectory(*Directory, GetFilesVisitor)
192 Возвращает GetFilesVisitor.Files
```

<a id="sym-319845"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetFiles::FRenderGridUtilsGetFilesVisitor::Visit

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 174 · function

```
bool UE::RenderGrid::Private::FRenderGridUtils::GetFiles::FRenderGridUtilsGetFilesVisitor::Visit(const TCHAR * FileName,const bool bIsDirectory)
```

AST · строки 174–181

```
176 Если (!bIsDirectory)
178   Вызывает Files.Add(FileName)
180 Возвращает true
```

<a id="sym-319846"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetFileData

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 195 · function

```
TArray<uint8> UE::RenderGrid::Private::FRenderGridUtils::GetFileData(const FString & File)
```

Границы Ctags · строки 195–214

```
197 Объявляет — TArray<uint8> Data;
198 Объявляет — IFileHandle* FileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenRead(*File);
199 Если (FileHandle != nullptr)
201   Объявляет — int64 FileSize = FileHandle->Size();
202   Если (FileSize > 0x7fffffff)
204     Записывает в FileSize значение 0
206   Если (FileSize > 0)
208     Вызывает Data.SetNum(FileSize)
209     Вызывает FileHandle->Read(Data.GetData(), FileSize)
211   Операция — delete FileHandle
213 Возвращает Data
```

<a id="sym-319847"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DeleteDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 217 · function

```
void UE::RenderGrid::Private::FRenderGridUtils::DeleteDirectory(const FString & Directory)
```

Границы Ctags · строки 217–220

```
219 Вызывает IFileManager::Get().DeleteDirectory(*Directory, false, true)
```

<a id="sym-319848"></a>

## UE::RenderGrid::Private::FRenderGridUtils::EmptyDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 222 · function

```
void UE::RenderGrid::Private::FRenderGridUtils::EmptyDirectory(const FString & Directory)
```

Границы Ctags · строки 222–242

```
224 Операция — class FRenderGridUtilsEmptyDirectoryVisitor : public IPlatformFile::FDirectoryVisitor { public: virtual bool Visit(const TCHAR* FileName, const bool bIsDirectory) override { if (bIsDirectory) { IFileManager::Get().DeleteDirectory(FileName, false, false); } else { IFileManager::Get().Delete(FileName, false, true, true); } return true; } }
240 Объявляет — FRenderGridUtilsEmptyDirectoryVisitor GetFilesVisitor;
241 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectoryRecursively(*Directory, GetFilesVisitor)
```

<a id="sym-319849"></a>

## UE::RenderGrid::Private::FRenderGridUtils::EmptyDirectory::FRenderGridUtilsEmptyDirectoryVisitor::Visit

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 227 · function

```
bool UE::RenderGrid::Private::FRenderGridUtils::EmptyDirectory::FRenderGridUtilsEmptyDirectoryVisitor::Visit(const TCHAR * FileName,const bool bIsDirectory)
```

AST · строки 227–238

```
229 Если (bIsDirectory)
231   Вызывает IFileManager::Get().DeleteDirectory(FileName, false, false)
233 Иначе
235   Вызывает IFileManager::Get().Delete(FileName, false, true, true)
237 Возвращает true
```

<a id="sym-319850"></a>

## UE::RenderGrid::Private::FRenderGridUtils::NormalizeOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 245 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::NormalizeOutputDirectory(const FString & OutputDirectory)
```

Границы Ctags · строки 245–257

```
247 Объявляет — FString NewOutputDirectory = OutputDirectory;
248 Вызывает FPaths::NormalizeDirectoryName(NewOutputDirectory)
249 Вызывает FPaths::RemoveDuplicateSlashes(NewOutputDirectory)
250 Вызывает FPaths::CollapseRelativeDirectories(NewOutputDirectory)
251 Вызывает FPaths::RemoveDuplicateSlashes(NewOutputDirectory)
252 Если (!NewOutputDirectory.EndsWith(TEXT("/"), ESearchCase::CaseSensitive))
254   Обновляет NewOutputDirectory операцией += с TEXT("/")
256 Возвращает NewOutputDirectory
```

<a id="sym-319851"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrReturnEmptyString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 260 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrReturnEmptyString(const FString & JobId)
```

Границы Ctags · строки 260–274

```
262 Объявляет — static FString ValidCharacters = TEXT("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_");
264 Объявляет — FString Result;
265 Перебор — for (TCHAR JobIdChar : JobId)
267   Объявляет — int32 Index;
268   Если (ValidCharacters.FindChar(JobIdChar, Index))
270     Обновляет Result операцией += с JobIdChar
273 Возвращает Result
```

<a id="sym-319852"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 276 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobId(const FString & JobId)
```

Границы Ctags · строки 276–284

```
278 Объявляет — FString Result = PurgeJobIdOrReturnEmptyString(JobId);
279 Если (Result.IsEmpty())
281   Возвращает TEXT("0")
283 Возвращает Result
```

<a id="sym-319853"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrGenerateUniqueId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 286 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobIdOrGenerateUniqueId(URenderGrid * Grid,const FString & JobId)
```

Границы Ctags · строки 286–294

```
288 Объявляет — FString Result = PurgeJobIdOrReturnEmptyString(JobId);
289 Если (Result.IsEmpty())
291   Возвращает Grid->GenerateNextJobId()
293 Возвращает Result
```

<a id="sym-319854"></a>

## UE::RenderGrid::Private::FRenderGridUtils::PurgeJobName

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 296 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::PurgeJobName(const FString & JobName)
```

Возвращает результат JobName.TrimStartAndEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 296–299

```
298 Возвращает JobName.TrimStartAndEnd()
```

<a id="sym-319855"></a>

## UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 301 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::NormalizeJobOutputDirectory(const FString & OutputDirectory)
```

Границы Ctags · строки 301–305

```
303 Возвращает NormalizeOutputDirectory(FPaths::ConvertRelativePathToFull(OutputDirectory)) .Replace(*NormalizeOutputDirectory(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())), TEXT("{project_dir}/"))
```

<a id="sym-319856"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 307 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::DenormalizeJobOutputDirectory(const FString & NormalizedOutputDirectory)
```

Границы Ctags · строки 307–312

```
309 Возвращает NormalizeOutputDirectory(FPaths::ConvertRelativePathToFull( NormalizedOutputDirectory.Replace(TEXT("{project_dir}"), *FPaths::ProjectDir()) ))
```

<a id="sym-319857"></a>

## UE::RenderGrid::Private::FRenderGridUtils::ToJsonString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 315 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::ToJsonString(const TSharedPtr<FJsonValue> & Value,const bool PrettyPrint)
```

Границы Ctags · строки 315–340

```
317 Если (!Value.IsValid())
319   Возвращает TEXT("NULL")
322 Объявляет — FString JsonString;
323 Если (PrettyPrint)
325   Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonString);
326   Вызывает FJsonSerializer::Serialize({Value}, JsonWriter)
327   Вызывает JsonWriter->Close()
329 Иначе
331   Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonString);
332   Вызывает FJsonSerializer::Serialize({Value}, JsonWriter)
333   Вызывает JsonWriter->Close()
336 Вызывает JsonString.TrimStartAndEndInline()
337 Вызывает JsonString.MidInline(1, JsonString.Len() - 2)
338 Вызывает JsonString.TrimStartAndEndInline()
339 Возвращает JsonString
```

<a id="sym-319858"></a>

## UE::RenderGrid::Private::FRenderGridUtils::ParseJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 342 · function

```
TSharedPtr<FJsonValue> UE::RenderGrid::Private::FRenderGridUtils::ParseJson(const FString & Json)
```

Границы Ctags · строки 342–352

```
344 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(TEXT("{\"value\":") + Json + TEXT("}"));
345 Объявляет — TSharedPtr<FJsonObject> JsonObjectData;
346 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObjectData))
349   Возвращает TSharedPtr<FJsonValue>()
351 Возвращает JsonObjectData->TryGetField(TEXT("value"))
```

<a id="sym-319859"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueJsonFromBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 355 · function

```
FString UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueJsonFromBytes(const TArray<uint8> & ValueBytes,const bool PrettyPrint)
```

Границы Ctags · строки 355–382

```
357 Объявляет — TSharedPtr<FJsonValue> Value;
359 Объявляет — const FUTF16ToTCHAR ConvertedString(reinterpret_cast<UTF16CHAR*>(const_cast<uint8*>(ValueBytes.GetData())), ValueBytes.Num() / sizeof(UTF16CHAR));
360 Объявляет — const FString Json = FString::ConstructFromPtrSize(ConvertedString.Get(), ConvertedString.Length()).TrimStartAndEnd();
362 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Json);
363 Объявляет — TSharedPtr<FJsonObject> JsonObjectData;
364 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObjectData))
367   Возвращает TEXT("NULL")
370 Объявляет — TArray<TSharedPtr<FJsonValue>> Values;
371 Вызывает JsonObjectData->Values.GenerateValueArray(Values)
372 Если (Values.Num() != 1)
375   Возвращает TEXT("NULL")
378 Записывает в Value значение Values[0]
381 Возвращает ToJsonString(Value, PrettyPrint)
```

<a id="sym-319860"></a>

## UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueBytesFromJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 384 · function

```
TArray<uint8> UE::RenderGrid::Private::FRenderGridUtils::GetRemoteControlValueBytesFromJson(const TArray<uint8> & OldValueBytes,const FString & NewValueJson)
```

Границы Ctags · строки 384–429

```
386 Объявляет — UE::FSharedString OldValueKey;
388 Объявляет — const FUTF16ToTCHAR ConvertedString(reinterpret_cast<UTF16CHAR*>(const_cast<uint8*>(OldValueBytes.GetData())), OldValueBytes.Num() / sizeof(UTF16CHAR));
389 Объявляет — const FString Json = FString::ConstructFromPtrSize(ConvertedString.Get(), ConvertedString.Length());
391 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Json);
392 Объявляет — TSharedPtr<FJsonObject> JsonObjectData;
393 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObjectData))
396   Возвращает TArray<uint8>()
399 Объявляет — TArray<FJsonObject::FStringType> Keys;
400 Вызывает JsonObjectData->Values.GenerateKeyArray(Keys)
401 Если (Keys.Num() != 1)
404   Возвращает TArray<uint8>()
407 Записывает в OldValueKey значение Keys[0]
410 Объявляет — TSharedPtr<FJsonValue> Value = ParseJson(NewValueJson);
411 Если (!Value.IsValid())
413   Вызывает UE_LOGF(LogRenderGrid, Warning, "Unable to retrieve remote control value from provided json. The json is invalid: '%ls'", *NewValueJson)
414   Возвращает TArray<uint8>()
417 Объявляет — FString JsonString;
419 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
420 Вызывает JsonObject->SetField(OldValueKey, Value)
422 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonString);
423 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
424 Вызывает JsonWriter->Close()
427 Объявляет — FTCHARToUTF16 UTF16String(*JsonString, JsonString.Len());
428 Возвращает TArray(reinterpret_cast<const uint8*>(UTF16String.Get()), UTF16String.Length() * sizeof(UTF16CHAR))
```

<a id="sym-319861"></a>

## UE::RenderGrid::Private::FRenderGridUtils::DisableFpsLimit

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 432 · function

```
FRenderGridPreviousEngineFpsSettings UE::RenderGrid::Private::FRenderGridUtils::DisableFpsLimit()
```

Границы Ctags · строки 432–458

```
434 Объявляет — FRenderGridPreviousEngineFpsSettings Settings;
435 Если (GEngine)
437   Объявляет — static IConsoleVariable* VSync = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
438   Объявляет — static IConsoleVariable* VSyncEditor = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSyncEditor"));
439   Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
441   Записывает в Settings.bHasBeenSet значение true
442   Записывает в Settings.bUseFixedFrameRate значение GEngine->bUseFixedFrameRate
443   Записывает в Settings.bForceDisableFrameRateSmoothing значение GEngine->bForceDisableFrameRateSmoothing
444   Записывает в Settings.MaxFps значение GEngine->GetMaxFPS()
445   Записывает в Settings.bVSync значение VSync->GetBool()
446   Записывает в Settings.bVSyncEditor значение VSyncEditor->GetBool()
447   Записывает в Settings.bThrottleCPUWhenNotForeground значение EditorPerformanceSettings->bThrottleCPUWhenNotForeground
449   Записывает в GEngine->bUseFixedFrameRate значение false
450   Записывает в GEngine->bForceDisableFrameRateSmoothing значение true
451   Вызывает GEngine->SetMaxFPS(10000)
452   Вызывает VSync->Set(false)
453   Вызывает VSyncEditor->Set(false)
454   Записывает в EditorPerformanceSettings->bThrottleCPUWhenNotForeground значение false
455   Вызывает EditorPerformanceSettings->PostEditChange()
457 Возвращает Settings
```

<a id="sym-319862"></a>

## UE::RenderGrid::Private::FRenderGridUtils::RestoreFpsLimit

Plugins/Experimental/RenderGrid/Source/RenderGrid/Private/Utils/RenderGridUtils.cpp, строка 460 · function

```
void UE::RenderGrid::Private::FRenderGridUtils::RestoreFpsLimit(const FRenderGridPreviousEngineFpsSettings & Settings)
```

Границы Ctags · строки 460–476

```
462 Если (GEngine && Settings.bHasBeenSet)
464   Объявляет — static IConsoleVariable* VSync = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
465   Объявляет — static IConsoleVariable* VSyncEditor = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSyncEditor"));
466   Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
468   Записывает в GEngine->bUseFixedFrameRate значение Settings.bUseFixedFrameRate
469   Записывает в GEngine->bForceDisableFrameRateSmoothing значение Settings.bForceDisableFrameRateSmoothing
470   Вызывает GEngine->SetMaxFPS(Settings.MaxFps)
471   Вызывает VSync->Set(Settings.bVSync)
472   Вызывает VSyncEditor->Set(Settings.bVSyncEditor)
473   Записывает в EditorPerformanceSettings->bThrottleCPUWhenNotForeground значение Settings.bThrottleCPUWhenNotForeground
474   Вызывает EditorPerformanceSettings->PostEditChange()
```

<a id="sym-319863"></a>

## UE::RenderGrid::IRenderGridPropsSourceFactory::~IRenderGridPropsSourceFactory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Factories/IRenderGridPropsSourceFactory.h, строка 19 · prototype

```
UE::RenderGrid::IRenderGridPropsSourceFactory::~IRenderGridPropsSourceFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319864"></a>

## UE::RenderGrid::IRenderGridPropsSourceFactory::CreateInstance

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/Factories/IRenderGridPropsSourceFactory.h, строка 20 · function

```
URenderGridPropsSourceBase * UE::RenderGrid::IRenderGridPropsSourceFactory::CreateInstance(UObject * PropsSourceOrigin)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-319865"></a>

## UE::RenderGrid::IRenderGridModule::Get

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/IRenderGridModule.h, строка 32 · function

```
IRenderGridModule & UE::RenderGrid::IRenderGridModule::Get()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static const FName ModuleName = "RenderGrid";
35 Возвращает FModuleManager::LoadModuleChecked<IRenderGridModule>(ModuleName)
```

<a id="sym-319866"></a>

## UE::RenderGrid::IRenderGridModule::GetManager

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/IRenderGridModule.h, строка 43 · prototype

```
FRenderGridManager & UE::RenderGrid::IRenderGridModule::GetManager() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319867"></a>

## UE::RenderGrid::IRenderGridModule::CreatePropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/IRenderGridModule.h, строка 46 · prototype

```
URenderGridPropsSourceBase * UE::RenderGrid::IRenderGridModule::CreatePropsSource(ERenderGridPropsSourceType PropsSourceType,UObject * PropsSourceOrigin)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319868"></a>

## UE::RenderGrid::IRenderGridModule::GetPropsSourceFactories

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/IRenderGridModule.h, строка 49 · prototype

```
const TMap<ERenderGridPropsSourceType,TSharedPtr<IRenderGridPropsSourceFactory>> & UE::RenderGrid::IRenderGridModule::GetPropsSourceFactories() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-319869"></a>

## FRenderGridRemoteControlPropertyData::FRenderGridRemoteControlPropertyData

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 30 · prototype

```
FRenderGridRemoteControlPropertyData::FRenderGridRemoteControlPropertyData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-319870"></a>

## FRenderGridRemoteControlPropertyData::FRenderGridRemoteControlPropertyData

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 31 · function

```
FRenderGridRemoteControlPropertyData::FRenderGridRemoteControlPropertyData(const TArray<uint8> & InBytes)
```

AST · строки 31–33

```
32 Инициализирует — : Bytes(InBytes)
33 Пустое тело функции.
```

<a id="sym-319871"></a>

## URenderGridSettings::URenderGridSettings

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 53 · prototype

```
URenderGridSettings::URenderGridSettings()
```

[Разбор связанной реализации](symbols-0320.md#sym-319594)

<a id="sym-319872"></a>

## URenderGridSettings::CopyValuesFrom

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 55 · function

```
void URenderGridSettings::CopyValuesFrom(URenderGridSettings * From)
```

AST · строки 55–60

```
57 Записывает в Level значение From->Level
58 Записывает в PropsSourceType значение From->PropsSourceType
59 Записывает в PropsSourceOrigin_RemoteControl значение From->PropsSourceOrigin_RemoteControl
```

<a id="sym-319873"></a>

## URenderGridDefaults::URenderGridDefaults

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 100 · prototype

```
URenderGridDefaults::URenderGridDefaults()
```

[Разбор связанной реализации](symbols-0320.md#sym-319595)

<a id="sym-319874"></a>

## URenderGridDefaults::CopyValuesFrom

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 102 · function

```
void URenderGridDefaults::CopyValuesFrom(URenderGridDefaults * From)
```

AST · строки 102–107

```
104 Записывает в LevelSequence значение From->LevelSequence
105 Записывает в RenderPreset значение From->RenderPreset
106 Записывает в OutputDirectory значение From->OutputDirectory
```

<a id="sym-319875"></a>

## URenderGridJob::URenderGridJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 136 · prototype

```
URenderGridJob::URenderGridJob()
```

[Разбор связанной реализации](symbols-0320.md#sym-319596)

<a id="sym-319876"></a>

## URenderGridJob::ToDebugString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 140 · prototype

```
FString URenderGridJob::ToDebugString() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319597)

Комментарий исходника

```
Obtains a string representation of this object. Shouldn't be used for anything other than logging/debugging.
```

<a id="sym-319877"></a>

## URenderGridJob::ToDebugJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 143 · prototype

```
TSharedPtr<FJsonValue> URenderGridJob::ToDebugJson() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319598)

Комментарий исходника

```
Obtains a JSON representation of this object. Shouldn't be used for anything other than logging/debugging.
```

<a id="sym-319878"></a>

## URenderGridJob::GetSequenceStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 147 · prototype

```
TOptional<int32> URenderGridJob::GetSequenceStartFrame() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319599)

Комментарий исходника

```
Gets the calculated start frame, not taking the framerate of the render preset into account.
```

<a id="sym-319879"></a>

## URenderGridJob::GetSequenceEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 150 · prototype

```
TOptional<int32> URenderGridJob::GetSequenceEndFrame() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319600)

Комментарий исходника

```
Gets the calculated end frame, not taking the framerate of the render preset into account.
```

<a id="sym-319880"></a>

## URenderGridJob::SetSequenceStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 153 · prototype

```
bool URenderGridJob::SetSequenceStartFrame(const int32 NewCustomStartFrame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319601)

Комментарий исходника

```
Sets the custom start frame to match the given sequence start frame.
```

<a id="sym-319881"></a>

## URenderGridJob::SetSequenceEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 156 · prototype

```
bool URenderGridJob::SetSequenceEndFrame(const int32 NewCustomEndFrame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319602)

Комментарий исходника

```
Sets the custom end frame to match the given sequence end frame.
```

<a id="sym-319882"></a>

## URenderGridJob::GetStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 160 · prototype

```
TOptional<int32> URenderGridJob::GetStartFrame() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319603)

Комментарий исходника

```
Gets the calculated start frame, if possible.
```

<a id="sym-319883"></a>

## URenderGridJob::GetEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 163 · prototype

```
TOptional<int32> URenderGridJob::GetEndFrame() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319604)

Комментарий исходника

```
Gets the calculated end frame, if possible.
```

<a id="sym-319884"></a>

## URenderGridJob::GetStartTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 166 · prototype

```
TOptional<double> URenderGridJob::GetStartTime() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319605)

Комментарий исходника

```
Gets the calculated start time (in seconds), if possible.
```

<a id="sym-319885"></a>

## URenderGridJob::GetEndTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 169 · prototype

```
TOptional<double> URenderGridJob::GetEndTime() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319606)

Комментарий исходника

```
Gets the calculated end time (in seconds), if possible.
```

<a id="sym-319886"></a>

## URenderGridJob::GetDuration

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 172 · prototype

```
TOptional<double> URenderGridJob::GetDuration() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319607)

Комментарий исходника

```
Gets the calculated duration (in seconds), if possible.
```

<a id="sym-319887"></a>

## URenderGridJob::GetStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 177 · prototype

```
void URenderGridJob::GetStartFrame(bool & bSuccess,int32 & StartFrame) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319608)

Комментарий исходника

```
Gets the calculated start frame, if possible.
```

<a id="sym-319888"></a>

## URenderGridJob::GetEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 181 · prototype

```
void URenderGridJob::GetEndFrame(bool & bSuccess,int32 & EndFrame) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319609)

Комментарий исходника

```
Gets the calculated end frame, if possible.
```

<a id="sym-319889"></a>

## URenderGridJob::GetStartTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 185 · prototype

```
void URenderGridJob::GetStartTime(bool & bSuccess,double & StartTime) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319610)

Комментарий исходника

```
Gets the calculated start time, if possible.
```

<a id="sym-319890"></a>

## URenderGridJob::GetEndTime

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 189 · prototype

```
void URenderGridJob::GetEndTime(bool & bSuccess,double & EndTime) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319611)

Комментарий исходника

```
Gets the calculated end time, if possible.
```

<a id="sym-319891"></a>

## URenderGridJob::GetDuration

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 193 · prototype

```
void URenderGridJob::GetDuration(bool & bSuccess,double & Duration) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319612)

Комментарий исходника

```
Gets the calculated duration in seconds, if possible.
```

<a id="sym-319892"></a>

## URenderGridJob::GetOutputResolution

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 198 · prototype

```
FIntPoint URenderGridJob::GetOutputResolution() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319613)

Комментарий исходника

```
Gets the resolution that this job will be rendered in.
```

<a id="sym-319893"></a>

## URenderGridJob::GetOutputAspectRatio

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 202 · prototype

```
double URenderGridJob::GetOutputAspectRatio() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319614)

Комментарий исходника

```
Gets the aspect ratio that this job will be rendered in.
```

<a id="sym-319894"></a>

## URenderGridJob::MatchesSearchTerm

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 206 · prototype

```
bool URenderGridJob::MatchesSearchTerm(const FString & SearchTerm) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319615)

Комментарий исходника

```
Checks whether the job contains data that matches the search terms.
```

<a id="sym-319895"></a>

## URenderGridJob::GetGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 211 · function

```
FGuid URenderGridJob::GetGuid() const
```

AST · строки 211–211

```
211 Возвращает Guid
```

<a id="sym-319896"></a>

## URenderGridJob::GenerateNewGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 215 · function

```
void URenderGridJob::GenerateNewGuid()
```

AST · строки 215–215

```
215 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-319897"></a>

## URenderGridJob::GetWaitFramesBeforeRendering

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 219 · function

```
int32 URenderGridJob::GetWaitFramesBeforeRendering() const
```

AST · строки 219–219

```
219 Возвращает WaitFramesBeforeRendering
```

<a id="sym-319898"></a>

## URenderGridJob::SetWaitFramesBeforeRendering

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 222 · function

```
void URenderGridJob::SetWaitFramesBeforeRendering(const int32 NewWaitFramesBeforeRendering)
```

AST · строки 222–222

```
222 Записывает в WaitFramesBeforeRendering значение FMath::Max<int32>(0, NewWaitFramesBeforeRendering)
```

<a id="sym-319899"></a>

## URenderGridJob::GetLevelSequence

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 226 · function

```
ULevelSequence * URenderGridJob::GetLevelSequence() const
```

AST · строки 226–226

```
226 Возвращает LevelSequence
```

<a id="sym-319900"></a>

## URenderGridJob::SetLevelSequence

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 229 · function

```
void URenderGridJob::SetLevelSequence(ULevelSequence * NewSequence)
```

Выполняет присваивание LevelSequence из NewSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в LevelSequence значение NewSequence
```

<a id="sym-319901"></a>

## URenderGridJob::GetIsUsingCustomStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 233 · function

```
bool URenderGridJob::GetIsUsingCustomStartFrame() const
```

AST · строки 233–233

```
233 Возвращает bOverrideStartFrame
```

<a id="sym-319902"></a>

## URenderGridJob::SetIsUsingCustomStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 236 · function

```
void URenderGridJob::SetIsUsingCustomStartFrame(const bool bNewOverrideStartFrame)
```

Выполняет присваивание bOverrideStartFrame из bNewOverrideStartFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–236

```
236 Записывает в bOverrideStartFrame значение bNewOverrideStartFrame
```

<a id="sym-319903"></a>

## URenderGridJob::GetCustomStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 239 · function

```
int32 URenderGridJob::GetCustomStartFrame() const
```

AST · строки 239–239

```
239 Возвращает CustomStartFrame
```

<a id="sym-319904"></a>

## URenderGridJob::SetCustomStartFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 242 · function

```
void URenderGridJob::SetCustomStartFrame(const int32 NewCustomStartFrame)
```

Выполняет присваивание CustomStartFrame из NewCustomStartFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в CustomStartFrame значение NewCustomStartFrame
```

<a id="sym-319905"></a>

## URenderGridJob::GetIsUsingCustomEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 246 · function

```
bool URenderGridJob::GetIsUsingCustomEndFrame() const
```

AST · строки 246–246

```
246 Возвращает bOverrideEndFrame
```

<a id="sym-319906"></a>

## URenderGridJob::SetIsUsingCustomEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 249 · function

```
void URenderGridJob::SetIsUsingCustomEndFrame(const bool bNewOverrideEndFrame)
```

Выполняет присваивание bOverrideEndFrame из bNewOverrideEndFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в bOverrideEndFrame значение bNewOverrideEndFrame
```

<a id="sym-319907"></a>

## URenderGridJob::GetCustomEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 252 · function

```
int32 URenderGridJob::GetCustomEndFrame() const
```

AST · строки 252–252

```
252 Возвращает CustomEndFrame
```

<a id="sym-319908"></a>

## URenderGridJob::SetCustomEndFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 255 · function

```
void URenderGridJob::SetCustomEndFrame(const int32 NewCustomEndFrame)
```

Выполняет присваивание CustomEndFrame из NewCustomEndFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–255

```
255 Записывает в CustomEndFrame значение NewCustomEndFrame
```

<a id="sym-319909"></a>

## URenderGridJob::GetIsUsingCustomResolution

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 259 · function

```
bool URenderGridJob::GetIsUsingCustomResolution() const
```

AST · строки 259–259

```
259 Возвращает bOverrideResolution
```

<a id="sym-319910"></a>

## URenderGridJob::SetIsUsingCustomResolution

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 262 · function

```
void URenderGridJob::SetIsUsingCustomResolution(const bool bNewOverrideResolution)
```

Выполняет присваивание bOverrideResolution из bNewOverrideResolution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–262

```
262 Записывает в bOverrideResolution значение bNewOverrideResolution
```

<a id="sym-319911"></a>

## URenderGridJob::GetCustomResolution

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 265 · function

```
FIntPoint URenderGridJob::GetCustomResolution() const
```

AST · строки 265–265

```
265 Возвращает CustomResolution
```

<a id="sym-319912"></a>

## URenderGridJob::SetCustomResolution

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 268 · function

```
void URenderGridJob::SetCustomResolution(const FIntPoint NewCustomResolution)
```

Выполняет присваивание CustomResolution из NewCustomResolution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–268

```
268 Записывает в CustomResolution значение NewCustomResolution
```

<a id="sym-319913"></a>

## URenderGridJob::GetJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 272 · function

```
FString URenderGridJob::GetJobId() const
```

AST · строки 272–272

```
272 Возвращает JobId
```

<a id="sym-319914"></a>

## URenderGridJob::SetJobId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 275 · prototype

```
void URenderGridJob::SetJobId(const FString & NewJobId)
```

[Разбор связанной реализации](symbols-0320.md#sym-319616)

<a id="sym-319915"></a>

## URenderGridJob::SetJobIdRaw

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 276 · function

```
void URenderGridJob::SetJobIdRaw(const FString & NewJobId)
```

Выполняет присваивание JobId из NewJobId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в JobId значение NewJobId
```

<a id="sym-319916"></a>

## URenderGridJob::GetJobName

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 280 · function

```
FString URenderGridJob::GetJobName() const
```

AST · строки 280–280

```
280 Возвращает JobName
```

<a id="sym-319917"></a>

## URenderGridJob::SetJobName

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 283 · function

```
void URenderGridJob::SetJobName(const FString & NewJobName)
```

Выполняет присваивание JobName из NewJobName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–283

```
283 Записывает в JobName значение NewJobName
```

<a id="sym-319918"></a>

## URenderGridJob::SetJobNameRaw

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 284 · function

```
void URenderGridJob::SetJobNameRaw(const FString & NewJobName)
```

Выполняет присваивание JobName из NewJobName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–284

```
284 Записывает в JobName значение NewJobName
```

<a id="sym-319919"></a>

## URenderGridJob::GetIsEnabled

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 288 · function

```
bool URenderGridJob::GetIsEnabled() const
```

AST · строки 288–288

```
288 Возвращает bIsEnabled
```

<a id="sym-319920"></a>

## URenderGridJob::SetIsEnabled

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 291 · function

```
void URenderGridJob::SetIsEnabled(const bool bEnabled)
```

Выполняет присваивание bIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–291

```
291 Записывает в bIsEnabled значение bEnabled
```

<a id="sym-319921"></a>

## URenderGridJob::GetOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 295 · prototype

```
FString URenderGridJob::GetOutputDirectory() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319617)

<a id="sym-319922"></a>

## URenderGridJob::GetOutputDirectoryRaw

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 296 · function

```
FString URenderGridJob::GetOutputDirectoryRaw() const
```

AST · строки 296–296

```
296 Возвращает OutputDirectory
```

<a id="sym-319923"></a>

## URenderGridJob::GetOutputDirectoryForDisplay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 299 · function

```
FString URenderGridJob::GetOutputDirectoryForDisplay() const
```

AST · строки 299–299

```
299 Возвращает OutputDirectory
```

<a id="sym-319924"></a>

## URenderGridJob::SetOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 302 · prototype

```
void URenderGridJob::SetOutputDirectory(const FString & NewOutputDirectory)
```

[Разбор связанной реализации](symbols-0320.md#sym-319618)

<a id="sym-319925"></a>

## URenderGridJob::SetOutputDirectoryRaw

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 303 · function

```
void URenderGridJob::SetOutputDirectoryRaw(const FString & NewOutputDirectory)
```

Выполняет присваивание OutputDirectory из NewOutputDirectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–303

```
303 Записывает в OutputDirectory значение NewOutputDirectory
```

<a id="sym-319926"></a>

## URenderGridJob::GetRenderPreset

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 307 · function

```
UMoviePipelinePrimaryConfig * URenderGridJob::GetRenderPreset() const
```

AST · строки 307–307

```
307 Возвращает RenderPreset
```

<a id="sym-319927"></a>

## URenderGridJob::GetRenderPresetOutputSettings

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 310 · prototype

```
UMoviePipelineOutputSetting * URenderGridJob::GetRenderPresetOutputSettings() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319619)

<a id="sym-319928"></a>

## URenderGridJob::SetRenderPreset

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 313 · function

```
void URenderGridJob::SetRenderPreset(UMoviePipelinePrimaryConfig * NewRenderPreset)
```

Выполняет присваивание RenderPreset из NewRenderPreset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–313

```
313 Записывает в RenderPreset значение NewRenderPreset
```

<a id="sym-319929"></a>

## URenderGridJob::GetRemoteControlPresets

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 316 · prototype

```
TArray<URemoteControlPreset * > URenderGridJob::GetRemoteControlPresets() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319620)

<a id="sym-319930"></a>

## URenderGridJob::HasStoredRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 318 · prototype

```
bool URenderGridJob::HasStoredRemoteControlValueBytes(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319621)

<a id="sym-319931"></a>

## URenderGridJob::GetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 319 · prototype

```
bool URenderGridJob::GetRemoteControlValueBytes(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,TArray<uint8> & OutBytes) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319622)

<a id="sym-319932"></a>

## URenderGridJob::SetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 320 · prototype

```
bool URenderGridJob::SetRemoteControlValueBytes(const TSharedPtr<FRemoteControlEntity> & RemoteControlEntity,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0320.md#sym-319623)

<a id="sym-319933"></a>

## URenderGridJob::HasStoredRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 322 · prototype

```
bool URenderGridJob::HasStoredRemoteControlValueBytes(const FGuid & FieldId) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319624)

<a id="sym-319934"></a>

## URenderGridJob::GetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 323 · prototype

```
bool URenderGridJob::GetRemoteControlValueBytes(const FGuid & FieldId,TArray<uint8> & OutBytes) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319625)

<a id="sym-319935"></a>

## URenderGridJob::SetRemoteControlValueBytes

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 324 · prototype

```
bool URenderGridJob::SetRemoteControlValueBytes(const FGuid & FieldId,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0320.md#sym-319626)

<a id="sym-319936"></a>

## URenderGridJob::GetRemoteControlValuesBytesRef

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 326 · function

```
TMap<FGuid,FRenderGridRemoteControlPropertyData> & URenderGridJob::GetRemoteControlValuesBytesRef()
```

Границы Ctags · строки 326–326

```
326 Возвращает RemoteControlValues
```

<a id="sym-319937"></a>

## URenderGridJob::GetRemoteControlValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 330 · prototype

```
bool URenderGridJob::GetRemoteControlValue(const FGuid & FieldId,FString & Json) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319627)

<a id="sym-319938"></a>

## URenderGridJob::SetRemoteControlValue

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 333 · prototype

```
bool URenderGridJob::SetRemoteControlValue(const FGuid & FieldId,const FString & Json)
```

[Разбор связанной реализации](symbols-0320.md#sym-319628)

<a id="sym-319939"></a>

## URenderGridJob::GetRemoteControlFieldIdFromLabel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 336 · prototype

```
bool URenderGridJob::GetRemoteControlFieldIdFromLabel(const FString & Label,FGuid & FieldId) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319629)

<a id="sym-319940"></a>

## URenderGridJob::GetRemoteControlLabelFromFieldId

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 339 · prototype

```
bool URenderGridJob::GetRemoteControlLabelFromFieldId(const FGuid & FieldId,FString & Label) const
```

[Разбор связанной реализации](symbols-0320.md#sym-319630)

<a id="sym-319941"></a>

## URenderGridJob::GetRemoteControlValues

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 342 · prototype

```
TMap<FGuid,FString> URenderGridJob::GetRemoteControlValues() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319631)

<a id="sym-319942"></a>

## URenderGrid::URenderGrid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 417 · prototype

```
URenderGrid::URenderGrid()
```

[Разбор связанной реализации](symbols-0320.md#sym-319632)

<a id="sym-319943"></a>

## URenderGrid::ToDebugString

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 421 · prototype

```
FString URenderGrid::ToDebugString() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319633)

Комментарий исходника

```
Obtains a string representation of this object. Shouldn't be used for anything other than logging/debugging.
```

<a id="sym-319944"></a>

## URenderGrid::ToDebugJson

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 424 · prototype

```
TSharedPtr<FJsonValue> URenderGrid::ToDebugJson() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319634)

Комментарий исходника

```
Obtains a JSON representation of this object. Shouldn't be used for anything other than logging/debugging.
```

<a id="sym-319945"></a>

## URenderGrid::GetWorld

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 428 · prototype

```
UWorld * URenderGrid::GetWorld() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319635)

Комментарий исходника

```
UObject interface
```

<a id="sym-319946"></a>

## URenderGrid::PreSave

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 429 · prototype

```
void URenderGrid::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0320.md#sym-319636)

<a id="sym-319947"></a>

## URenderGrid::PostLoad

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 430 · prototype

```
void URenderGrid::PostLoad()
```

[Разбор связанной реализации](symbols-0320.md#sym-319637)

<a id="sym-319948"></a>

## URenderGrid::CopyJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 434 · prototype

```
void URenderGrid::CopyJobs(URenderGrid * From)
```

[Разбор связанной реализации](symbols-0320.md#sym-319638)

Комментарий исходника

```
Copy jobs from the given RenderGrid to self.
```

<a id="sym-319949"></a>

## URenderGrid::CopyAllPropertiesExceptJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 437 · prototype

```
void URenderGrid::CopyAllPropertiesExceptJobs(URenderGrid * From)
```

[Разбор связанной реализации](symbols-0320.md#sym-319639)

Комментарий исходника

```
Copy all properties except jobs from the given RenderGrid to self.
```

<a id="sym-319950"></a>

## URenderGrid::CopyAllProperties

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 440 · prototype

```
void URenderGrid::CopyAllProperties(URenderGrid * From)
```

[Разбор связанной реализации](symbols-0320.md#sym-319640)

Комментарий исходника

```
Copy all properties from the given RenderGrid to self.
```

<a id="sym-319951"></a>

## URenderGrid::CopyAllUserVariables

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 443 · prototype

```
void URenderGrid::CopyAllUserVariables(URenderGrid * From)
```

[Разбор связанной реализации](symbols-0320.md#sym-319641)

Комментарий исходника

```
Copy all user variables (configured in the blueprint graph) from the given RenderGrid to self.
```

<a id="sym-319952"></a>

## URenderGrid::GetBlueprintImplementableEvents

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 446 · function

```
TArray<FString> URenderGrid::GetBlueprintImplementableEvents()
```

AST · строки 446–459

```
448 Возвращает { TEXT("ReceiveBeginEditor"), TEXT("ReceiveEndEditor"), TEXT("ReceiveTick"), TEXT("ReceiveBeginBatchRender"), TEXT("ReceiveEndBatchRender"), TEXT("ReceiveBeginJobRender"), TEXT("ReceiveEndJobRender"), TEXT("ReceiveBeginViewportRender"), TEXT("ReceiveEndViewportRender"), }
```

<a id="sym-319953"></a>

## URenderGrid::ReceiveBeginEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 468 · prototype

```
void URenderGrid::ReceiveBeginEditor()
```

Явное объявление · строки 468–468

```
468 Объявляет событие URenderGrid::ReceiveBeginEditor для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319954"></a>

## URenderGrid::ReceiveEndEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 476 · prototype

```
void URenderGrid::ReceiveEndEditor()
```

Явное объявление · строки 476–476

```
476 Объявляет событие URenderGrid::ReceiveEndEditor для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319955"></a>

## URenderGrid::ReceiveTick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 482 · prototype

```
void URenderGrid::ReceiveTick(float DeltaTime)
```

Явное объявление · строки 482–482

```
482 Объявляет событие URenderGrid::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319956"></a>

## URenderGrid::ReceiveBeginBatchRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 490 · prototype

```
void URenderGrid::ReceiveBeginBatchRender(URenderGridQueue * Queue)
```

Явное объявление · строки 490–490

```
490 Объявляет событие URenderGrid::ReceiveBeginBatchRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319957"></a>

## URenderGrid::ReceiveEndBatchRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 498 · prototype

```
void URenderGrid::ReceiveEndBatchRender(URenderGridQueue * Queue)
```

Явное объявление · строки 498–498

```
498 Объявляет событие URenderGrid::ReceiveEndBatchRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319958"></a>

## URenderGrid::ReceiveBeginJobRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 506 · prototype

```
void URenderGrid::ReceiveBeginJobRender(URenderGridQueue * Queue,URenderGridJob * Job)
```

Явное объявление · строки 506–506

```
506 Объявляет событие URenderGrid::ReceiveBeginJobRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319959"></a>

## URenderGrid::ReceiveEndJobRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 515 · prototype

```
void URenderGrid::ReceiveEndJobRender(URenderGridQueue * Queue,URenderGridJob * Job)
```

Явное объявление · строки 515–515

```
515 Объявляет событие URenderGrid::ReceiveEndJobRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319960"></a>

## URenderGrid::ReceiveBeginViewportRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 525 · prototype

```
void URenderGrid::ReceiveBeginViewportRender(URenderGridJob * Job)
```

Явное объявление · строки 525–525

```
525 Объявляет событие URenderGrid::ReceiveBeginViewportRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319961"></a>

## URenderGrid::ReceiveEndViewportRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 536 · prototype

```
void URenderGrid::ReceiveEndViewportRender(URenderGridJob * Job)
```

Явное объявление · строки 536–536

```
536 Объявляет событие URenderGrid::ReceiveEndViewportRender для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-319962"></a>

## URenderGrid::BeginEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 540 · prototype

```
void URenderGrid::BeginEditor()
```

[Разбор связанной реализации](symbols-0320.md#sym-319642)

Комментарий исходника

```
Overridable native event for when this asset is opened in the editor. The asset will also be closed and reopened during a blueprint compile.
```

<a id="sym-319963"></a>

## URenderGrid::EndEditor

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 543 · prototype

```
void URenderGrid::EndEditor()
```

[Разбор связанной реализации](symbols-0320.md#sym-319643)

Комментарий исходника

```
Overridable native event for when this asset is closed in the editor. The asset will also be closed and reopened during a blueprint compile.
```

<a id="sym-319964"></a>

## URenderGrid::Tick

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 546 · prototype

```
void URenderGrid::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0320.md#sym-319644)

Комментарий исходника

```
Overridable native event for when this asset is ticked by the editor.
```

<a id="sym-319965"></a>

## URenderGrid::BeginBatchRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 549 · prototype

```
void URenderGrid::BeginBatchRender(URenderGridQueue * Queue)
```

[Разбор связанной реализации](symbols-0320.md#sym-319645)

Комментарий исходника

```
Overridable native event for when batch rendering begins.
```

<a id="sym-319966"></a>

## URenderGrid::EndBatchRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 552 · prototype

```
void URenderGrid::EndBatchRender(URenderGridQueue * Queue)
```

[Разбор связанной реализации](symbols-0320.md#sym-319646)

Комментарий исходника

```
Overridable native event for when batch rendering ends.
```

<a id="sym-319967"></a>

## URenderGrid::BeginJobRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 555 · prototype

```
void URenderGrid::BeginJobRender(URenderGridQueue * Queue,URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319647)

Комментарий исходника

```
Overridable native event for when job rendering begins.
```

<a id="sym-319968"></a>

## URenderGrid::EndJobRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 558 · prototype

```
void URenderGrid::EndJobRender(URenderGridQueue * Queue,URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319648)

Комментарий исходника

```
Overridable native event for when job rendering ends.
```

<a id="sym-319969"></a>

## URenderGrid::BeginViewportRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 561 · prototype

```
void URenderGrid::BeginViewportRender(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319649)

Комментарий исходника

```
Overridable native event for when job rendering for the viewport viewer-mode begins.
```

<a id="sym-319970"></a>

## URenderGrid::EndViewportRender

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 564 · prototype

```
void URenderGrid::EndViewportRender(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319650)

Комментарий исходника

```
Overridable native event for when job rendering for the viewport viewer-mode ends.
```

<a id="sym-319971"></a>

## URenderGrid::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 567 · prototype

```
URenderGrid::DECLARE_DELEGATE_RetVal_TwoParams(URenderGridQueue *,FRenderGridRunRenderJobsDefaultObjectCallback,URenderGrid *,TArray<URenderGridJob * >)
```

Явное объявление · строки 567–567

```
Объявляет одноадресный делегат. Аргументы объявления — (URenderGridQueue *,FRenderGridRunRenderJobsDefaultObjectCallback,URenderGrid *,TArray<URenderGridJob * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-319972"></a>

## URenderGrid::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 568 · prototype

```
URenderGrid::DECLARE_DELEGATE_RetVal_TwoParams(URenderGridQueue *,FRenderGridRunRenderJobsCallback,URenderGrid *,TArray<URenderGridJob * >)
```

Явное объявление · строки 568–568

```
Объявляет одноадресный делегат. Аргументы объявления — (URenderGridQueue *,FRenderGridRunRenderJobsCallback,URenderGrid *,TArray<URenderGridJob * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-319973"></a>

## URenderGrid::RunRenderJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 569 · prototype

```
URenderGridQueue * URenderGrid::RunRenderJobs(const TArray<URenderGridJob * > & Jobs,const FRenderGridRunRenderJobsDefaultObjectCallback & DefaultObjectCallback,const FRenderGridRunRenderJobsCallback & Callback)
```

[Разбор связанной реализации](symbols-0320.md#sym-319651)

<a id="sym-319974"></a>

## URenderGrid::Render

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 574 · prototype

```
URenderGridQueue * URenderGrid::Render()
```

[Разбор связанной реализации](symbols-0320.md#sym-319652)

Комментарий исходника

```
Renders all the enabled jobs of this render grid.
```

<a id="sym-319975"></a>

## URenderGrid::RenderJob

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 578 · prototype

```
URenderGridQueue * URenderGrid::RenderJob(URenderGridJob * Job)
```

[Разбор связанной реализации](symbols-0320.md#sym-319653)

Комментарий исходника

```
Renders the given job of this render grid.
```

<a id="sym-319976"></a>

## URenderGrid::RenderJobs

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 582 · prototype

```
URenderGridQueue * URenderGrid::RenderJobs(const TArray<URenderGridJob * > & Jobs)
```

[Разбор связанной реализации](symbols-0320.md#sym-319654)

Комментарий исходника

```
Renders all the given jobs of this render grid.
```

<a id="sym-319977"></a>

## URenderGrid::RenderSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 587 · prototype

```
URenderGridQueue * URenderGrid::RenderSingleFrame(const int32 Frame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319657)

Комментарий исходника

```
Renders all the enabled jobs of this render grid. Only renders a single frame of each job.
```

<a id="sym-319978"></a>

## URenderGrid::RenderJobSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 591 · prototype

```
URenderGridQueue * URenderGrid::RenderJobSingleFrame(URenderGridJob * Job,const int32 Frame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319658)

Комментарий исходника

```
Renders the given job of this render grid. Only renders a single frame.
```

<a id="sym-319979"></a>

## URenderGrid::RenderJobsSingleFrame

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 595 · prototype

```
URenderGridQueue * URenderGrid::RenderJobsSingleFrame(const TArray<URenderGridJob * > & Jobs,const int32 Frame)
```

[Разбор связанной реализации](symbols-0320.md#sym-319659)

Комментарий исходника

```
Renders all the given jobs of this render grid. Only renders a single frame of each job.
```

<a id="sym-319980"></a>

## URenderGrid::RenderSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 600 · prototype

```
URenderGridQueue * URenderGrid::RenderSingleFramePosition(const double FramePosition)
```

[Разбор связанной реализации](symbols-0320.md#sym-319662)

Комментарий исходника

```
Renders all the enabled jobs of this render grid. Only renders a single frame of each job. The frame number it renders is based on the given FramePosition (0.0 is the first frame, 1.0 is the last frame, 0.5 is the frame in the middle, etc).
```

<a id="sym-319981"></a>

## URenderGrid::RenderJobSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 604 · prototype

```
URenderGridQueue * URenderGrid::RenderJobSingleFramePosition(URenderGridJob * Job,const double FramePosition)
```

[Разбор связанной реализации](symbols-0320.md#sym-319663)

Комментарий исходника

```
Renders the given job of this render grid. Only renders a single frame. The frame number it renders is based on the given FramePosition (0.0 is the first frame, 1.0 is the last frame, 0.5 is the frame in the middle, etc).
```

<a id="sym-319982"></a>

## URenderGrid::RenderJobsSingleFramePosition

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 608 · prototype

```
URenderGridQueue * URenderGrid::RenderJobsSingleFramePosition(const TArray<URenderGridJob * > & Jobs,const double FramePosition)
```

[Разбор связанной реализации](symbols-0320.md#sym-319664)

Комментарий исходника

```
Renders all the given jobs of this render grid. Only renders a single frame of each job. The frame number it renders is based on the given FramePosition (0.0 is the first frame, 1.0 is the last frame, 0.5 is the frame in the middle, etc).
```

<a id="sym-319983"></a>

## URenderGrid::GetGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 613 · function

```
FGuid URenderGrid::GetGuid() const
```

AST · строки 613–613

```
613 Возвращает Guid
```

<a id="sym-319984"></a>

## URenderGrid::GenerateNewGuid

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 617 · function

```
void URenderGrid::GenerateNewGuid()
```

AST · строки 617–617

```
617 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-319985"></a>

## URenderGrid::GetSettingsObject

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 620 · function

```
URenderGridSettings * URenderGrid::GetSettingsObject()
```

AST · строки 620–620

```
620 Возвращает Settings
```

<a id="sym-319986"></a>

## URenderGrid::GetLevel

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 623 · prototype

```
TSoftObjectPtr<UWorld> URenderGrid::GetLevel() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319667)

<a id="sym-319987"></a>

## URenderGrid::SetPropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 626 · prototype

```
void URenderGrid::SetPropsSource(ERenderGridPropsSourceType InPropsSourceType,UObject * InPropsSourceOrigin=nullptr)
```

[Разбор связанной реализации](symbols-0320.md#sym-319668)

<a id="sym-319988"></a>

## URenderGrid::GetPropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 629 · prototype

```
URenderGridPropsSourceBase * URenderGrid::GetPropsSource() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319669)

<a id="sym-319989"></a>

## URenderGrid::GetPropsSource

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 632 · function

```
Type * URenderGrid::GetPropsSource() const
```

AST · строки 632–636

```
634 Операция — static_assert(TIsDerivedFrom<Type, URenderGridPropsSourceBase>::IsDerived, "Type needs to derive from URenderGridPropsSourceBase.");
635 Возвращает Cast<Type>(GetPropsSource())
```

<a id="sym-319990"></a>

## URenderGrid::GetPropsSourceType

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 639 · function

```
ERenderGridPropsSourceType URenderGrid::GetPropsSourceType() const
```

AST · строки 639–639

```
639 Возвращает Settings->PropsSourceType
```

<a id="sym-319991"></a>

## URenderGrid::GetPropsSourceOrigin

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 642 · prototype

```
UObject * URenderGrid::GetPropsSourceOrigin() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319670)

<a id="sym-319992"></a>

## URenderGrid::GetDefaultsObject

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 645 · function

```
URenderGridDefaults * URenderGrid::GetDefaultsObject()
```

AST · строки 645–645

```
645 Возвращает Defaults
```

<a id="sym-319993"></a>

## URenderGrid::GetDefaultLevelSequence

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 648 · function

```
ULevelSequence * URenderGrid::GetDefaultLevelSequence() const
```

AST · строки 648–648

```
648 Возвращает Defaults->LevelSequence
```

<a id="sym-319994"></a>

## URenderGrid::SetDefaultLevelSequence

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 651 · function

```
void URenderGrid::SetDefaultLevelSequence(ULevelSequence * NewSequence)
```

Выполняет присваивание Defaults->LevelSequence из NewSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 651–651

```
651 Записывает в Defaults->LevelSequence значение NewSequence
```

<a id="sym-319995"></a>

## URenderGrid::GetDefaultRenderPreset

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 654 · function

```
UMoviePipelinePrimaryConfig * URenderGrid::GetDefaultRenderPreset() const
```

AST · строки 654–654

```
654 Возвращает Defaults->RenderPreset
```

<a id="sym-319996"></a>

## URenderGrid::GetDefaultRenderPresetOutputSettings

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 657 · prototype

```
UMoviePipelineOutputSetting * URenderGrid::GetDefaultRenderPresetOutputSettings() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319671)

<a id="sym-319997"></a>

## URenderGrid::SetDefaultRenderPreset

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 660 · function

```
void URenderGrid::SetDefaultRenderPreset(UMoviePipelinePrimaryConfig * NewRenderPreset)
```

Выполняет присваивание Defaults->RenderPreset из NewRenderPreset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–660

```
660 Записывает в Defaults->RenderPreset значение NewRenderPreset
```

<a id="sym-319998"></a>

## URenderGrid::GetDefaultOutputDirectory

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 663 · prototype

```
FString URenderGrid::GetDefaultOutputDirectory() const
```

[Разбор связанной реализации](symbols-0320.md#sym-319672)

<a id="sym-319999"></a>

## URenderGrid::GetDefaultOutputDirectoryRaw

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 664 · function

```
FString URenderGrid::GetDefaultOutputDirectoryRaw() const
```

AST · строки 664–664

```
664 Возвращает Defaults->OutputDirectory
```

<a id="sym-320000"></a>

## URenderGrid::GetDefaultOutputDirectoryForDisplay

Plugins/Experimental/RenderGrid/Source/RenderGrid/Public/RenderGrid/RenderGrid.h, строка 667 · function

```
FString URenderGrid::GetDefaultOutputDirectoryForDisplay() const
```

AST · строки 667–667

```
667 Возвращает Defaults->OutputDirectory
```

