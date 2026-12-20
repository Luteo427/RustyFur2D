# Записи 1560001–1561000

[По модулям](README.md) · [Предыдущий том](symbols-1560.md) · [Следующий том](symbols-1562.md)

<a id="sym-1560001"></a>

## FSlateApplication::OnConvertibleLaptopModeChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1739 · prototype

```
bool FSlateApplication::OnConvertibleLaptopModeChanged()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554675)

<a id="sym-1560002"></a>

## FSlateApplication::GetWindowZoneForPoint

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1740 · prototype

```
EWindowZone::Type FSlateApplication::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & PlatformWindow,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554676)

<a id="sym-1560003"></a>

## FSlateApplication::OnWindowClose

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1741 · prototype

```
void FSlateApplication::OnWindowClose(const TSharedRef<FGenericWindow> & PlatformWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554678)

<a id="sym-1560004"></a>

## FSlateApplication::OnDragEnterText

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1742 · prototype

```
EDropEffect::Type FSlateApplication::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554679)

<a id="sym-1560005"></a>

## FSlateApplication::OnDragEnterFiles

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1743 · prototype

```
EDropEffect::Type FSlateApplication::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554680)

<a id="sym-1560006"></a>

## FSlateApplication::OnDragEnterExternal

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1744 · prototype

```
EDropEffect::Type FSlateApplication::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554681)

<a id="sym-1560007"></a>

## FSlateApplication::OnDragEnter

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1746 · prototype

```
EDropEffect::Type FSlateApplication::OnDragEnter(const TSharedRef<SWindow> & Window,const TSharedRef<FExternalDragOperation> & DragDropOperation)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554682)

<a id="sym-1560008"></a>

## FSlateApplication::OnDragOver

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1748 · prototype

```
EDropEffect::Type FSlateApplication::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554684)

<a id="sym-1560009"></a>

## FSlateApplication::OnDragLeave

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1749 · prototype

```
void FSlateApplication::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554685)

<a id="sym-1560010"></a>

## FSlateApplication::OnDragDrop

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1750 · prototype

```
EDropEffect::Type FSlateApplication::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554686)

<a id="sym-1560011"></a>

## FSlateApplication::OnWindowAction

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1751 · prototype

```
bool FSlateApplication::OnWindowAction(const TSharedRef<FGenericWindow> & PlatformWindow,const EWindowAction::Type InActionType)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554687)

<a id="sym-1560012"></a>

## FSlateApplication::RoutePointerDownEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1763 · prototype

```
FReply FSlateApplication::RoutePointerDownEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554598)

Комментарий исходника

```
Directly routes a pointer down event to the widgets in the specified widget path

@param WidgetsUnderPointer	The path of widgets the event is routed to.
@param PointerEvent		The event data that is is routed to the widget path

@return The reply returned by the widget that handled the event
```

<a id="sym-1560013"></a>

## FSlateApplication::RoutePointerUpEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1773 · prototype

```
FReply FSlateApplication::RoutePointerUpEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554603)

Комментарий исходника

```
Directly routes a pointer up event to the widgets in the specified widget path

@param WidgetsUnderPointer	The path of widgets the event is routed to.
@param PointerEvent		The event data that is is routed to the widget path

@return The reply from the event
```

<a id="sym-1560014"></a>

## FSlateApplication::RoutePointerMoveEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1782 · prototype

```
bool FSlateApplication::RoutePointerMoveEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent,bool bIsSynthetic)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554606)

Комментарий исходника

```
Directly routes a pointer move event to the widgets in the specified widget path

@param WidgetsUnderPointer	The path of widgets the event is routed to.
@param PointerEvent		The event data that is is routed to the widget path
@param bIsSynthetic		Whether or not the move event is synthetic.  Synthetic pointer moves used simulate an event without the pointer actually moving
```

<a id="sym-1560015"></a>

## FSlateApplication::RoutePointerDoubleClickEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1790 · prototype

```
FReply FSlateApplication::RoutePointerDoubleClickEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554616)

Комментарий исходника

```
Directly routes a pointer double click event to the widgets in the specified widget path

@param WidgetsUnderPointer	The path of widgets the event is routed to.
@param PointerEvent		The event data that is is routed to the widget path
```

<a id="sym-1560016"></a>

## FSlateApplication::RouteMouseWheelOrGestureEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1799 · prototype

```
FReply FSlateApplication::RouteMouseWheelOrGestureEvent(const FWidgetPath & WidgetsUnderPointer,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554624)

Комментарий исходника

```
Directly routes a pointer mouse wheel or gesture event to the widgets in the specified widget path.

@param WidgetsUnderPointer	The path of widgets the event is routed to.
@param InWheelEvent			The event data that is is routed to the widget path
@param InGestureEvent		The event data that is is routed to the widget path
```

<a id="sym-1560017"></a>

## FSlateApplication::GetUserIndexForMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1804 · prototype

```
int32 FSlateApplication::GetUserIndexForMouse() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554418)

Комментарий исходника

```
@return int user index that the mouse is mapped to.
```

<a id="sym-1560018"></a>

## FSlateApplication::GetUserIndexForKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1809 · prototype

```
int32 FSlateApplication::GetUserIndexForKeyboard() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554419)

Комментарий исходника

```
@return int user index that the keyboard is mapped to.
```

<a id="sym-1560019"></a>

## FSlateApplication::GetInputDeviceIdForMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1814 · prototype

```
FInputDeviceId FSlateApplication::GetInputDeviceIdForMouse() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554420)

Комментарий исходника

```
@return InputDeviceId that the mouse is mapped to
```

<a id="sym-1560020"></a>

## FSlateApplication::GetInputDeviceIdForKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1819 · prototype

```
FInputDeviceId FSlateApplication::GetInputDeviceIdForKeyboard() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554421)

Комментарий исходника

```
@return InputDeviceId that the keyboard is mapped to
```

<a id="sym-1560021"></a>

## FSlateApplication::GetUserIndexForController

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1822 · prototype

```
int32 FSlateApplication::GetUserIndexForController(int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554423)

Комментарий исходника

```
@return int user index that this controller is mapped to.
```

<a id="sym-1560022"></a>

## FSlateApplication::GetUserIndexForInputDevice

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1825 · prototype

```
TOptional<int32> FSlateApplication::GetUserIndexForInputDevice(FInputDeviceId InputDeviceId) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554424)

Комментарий исходника

```
@return Gets the slate user index that this input device is mapped to
```

<a id="sym-1560023"></a>

## FSlateApplication::GetUserIndexForPlatformUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1827 · prototype

```
TOptional<int32> FSlateApplication::GetUserIndexForPlatformUser(FPlatformUserId PlatformUser) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554425)

Комментарий исходника

```
@return Gets the slate user index that this platform user id mapped to
```

<a id="sym-1560024"></a>

## FSlateApplication::GetUserIndexForController

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1829 · prototype

```
TOptional<int32> FSlateApplication::GetUserIndexForController(int32 ControllerId,FKey InKey) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554422)

<a id="sym-1560025"></a>

## FSlateApplication::SetInputManager

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1832 · prototype

```
void FSlateApplication::SetInputManager(TSharedRef<ISlateInputManager> InputManager)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554426)

Комментарий исходника

```
Establishes the input mapping object used to map input sources to SlateUser indices
```

<a id="sym-1560026"></a>

## FSlateApplication::RegisterOnWindowActionNotification

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1841 · prototype

```
FDelegateHandle FSlateApplication::RegisterOnWindowActionNotification(const FOnWindowAction & Notification)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554451)

Комментарий исходника

```
Register for a notification when the window action occurs.

@param Notification          The notification to invoke.

@return Handle to the registered delegate.
```

<a id="sym-1560027"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1844 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FOnModalLoopTickEvent,float)
```

Явное объявление · строки 1844–1844

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnModalLoopTickEvent,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1560028"></a>

## FSlateApplication::GetOnModalLoopTickEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1851 · function

```
FOnModalLoopTickEvent & FSlateApplication::GetOnModalLoopTickEvent()
```

Границы Ctags · строки 1851–1851

```
1851 Возвращает ModalLoopTickEvent
```

<a id="sym-1560029"></a>

## FSlateApplication::UnregisterOnWindowActionNotification

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1858 · prototype

```
void FSlateApplication::UnregisterOnWindowActionNotification(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554452)

Комментарий исходника

```
Unregister the notification because it is no longer desired.

@param Handle Handle to the delegate to unregister.
```

<a id="sym-1560030"></a>

## FSlateApplication::NavigateToWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1868 · prototype

```
void FSlateApplication::NavigateToWidget(const uint32 UserIndex,const TSharedPtr<SWidget> & NavigationDestination,ENavigationSource NavigationSource=ENavigationSource::FocusedWidget,EUINavigation NavigationType=EUINavigation::Invalid)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554630)

Комментарий исходника

```
Attempts to navigate directly to the given widget

@param InUserIndex The user that is doing the navigation
@param NavigationDestination The navigation destination widget
@param NavigationSource The source type of the navigation
@param NavigationType The type of the navigation transition.
```

<a id="sym-1560031"></a>

## FSlateApplication::NavigateFromWidgetUnderCursor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1877 · prototype

```
void FSlateApplication::NavigateFromWidgetUnderCursor(const uint32 InUserIndex,EUINavigation InNavigationType,TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554697)

Комментарий исходника

```
Attempts to navigate directly to the widget currently under the given user's cursor

@param InUserIndex The user that is doing the navigation
@param InNavigationType The navigation type / direction
@param InWindow The window to do the navigation within
```

<a id="sym-1560032"></a>

## FSlateApplication::NavigateFromWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1888 · prototype

```
EUINavigation FSlateApplication::NavigateFromWidget(const uint32 InUserIndex,TSharedPtr<SWidget> InNavigationSource,const TArray<EUINavigation> & InNavigationTypes)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554631)

Комментарий исходника

```
Attempts to navigate to a neighboring widget by searching the given directions

@param InUserIndex The user that is doing the navigation
@param InNavigationSource The source widget to navigate from. If null, will use current user focus
@param InNavigationTypes The navigation requests to attempt, in order

@return If succesful, returns the direction navigated. Otherwise return EUINavigation::Invalid
```

<a id="sym-1560033"></a>

## FSlateApplication::FindBestParentWindowForDialogs

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1894 · prototype

```
TSharedPtr<SWindow> FSlateApplication::FindBestParentWindowForDialogs(const TSharedPtr<SWidget> & InWidget,const ESlateParentWindowSearchMethod InParentWindowSearchMethod=ESlateParentWindowSearchMethod::ActiveWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554453)

Комментарий исходника

```
Given an optional widget, try and get the most suitable parent window to use with dialogs (such as file and directory pickers).
This will first try and get the window that owns the widget (if provided), before falling back to using the MainFrame window.
```

<a id="sym-1560034"></a>

## FSlateApplication::FindBestParentWindowHandleForDialogs

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1900 · prototype

```
const void * FSlateApplication::FindBestParentWindowHandleForDialogs(const TSharedPtr<SWidget> & InWidget,const ESlateParentWindowSearchMethod InParentWindowSearchMethod=ESlateParentWindowSearchMethod::ActiveWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554454)

Комментарий исходника

```
Given an optional widget, try and get the most suitable parent window handle to use with dialogs (such as file and directory pickers).
This will first try and get the window that owns the widget (if provided), before falling back to using the MainFrame window.
```

<a id="sym-1560035"></a>

## FSlateApplication::GetCurrentDrawId

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1905 · prototype

```
uint32 FSlateApplication::GetCurrentDrawId() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554455)

Комментарий исходника

```
@return Returns the current Id of the application drawing phase. The value returned can be used for == and != operations only.
```

<a id="sym-1560036"></a>

## FSlateApplication::GetPressedMouseButtons

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1912 · prototype

```
const TSet<FKey> & FSlateApplication::GetPressedMouseButtons() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554456)

<a id="sym-1560037"></a>

## FSlateApplication::MakeWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1916 · prototype

```
TSharedRef<FGenericWindow> FSlateApplication::MakeWindow(TSharedRef<SWindow> InSlateWindow,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554379)

<a id="sym-1560038"></a>

## FSlateApplication::PrivateDestroyWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1923 · prototype

```
void FSlateApplication::PrivateDestroyWindow(const TSharedRef<SWindow> & DestroyedWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554677)

Комментарий исходника

```
Destroys an SWindow, removing it and all its children from the Slate window list.  Notifies the native window to destroy itself and releases rendering resources

@param DestroyedWindow The window to destroy
```

<a id="sym-1560039"></a>

## FSlateApplication::AttemptNavigation

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1930 · prototype

```
bool FSlateApplication::AttemptNavigation(const FWidgetPath & NavigationSource,const FNavigationEvent & NavigationEvent,const FNavigationReply & NavigationReply,const FArrangedWidget & BoundaryWidget)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554633)

Комментарий исходника

```
Attempts to navigate to the next widget in the direction specified

@return if a new widget was navigated too
```

<a id="sym-1560040"></a>

## FSlateApplication::ExecuteNavigation

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1937 · prototype

```
bool FSlateApplication::ExecuteNavigation(const FWidgetPath & NavigationSource,TSharedPtr<SWidget> DestinationWidget,const uint32 UserIndex,bool bAlwaysHandleNavigationAttempt)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554634)

Комментарий исходника

```
Executes a navigate to the specified widget if possible

@return if the widget was navigated too
```

<a id="sym-1560041"></a>

## FSlateApplication::OnMenuDestroyed

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1941 · prototype

```
void FSlateApplication::OnMenuDestroyed(const TSharedRef<IMenu> & Menu)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554635)

Комментарий исходника

```
Event receiver for when a menu in the menu stack is destroyed
```

<a id="sym-1560042"></a>

## FSlateApplication::CalculateDestinationWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1953 · prototype

```
FNavigationResult FSlateApplication::CalculateDestinationWidget(const FWidgetPath & NavigationSource,const FNavigationReply & NavigationReply,EUINavigation NavigationType,uint32 UserIndex,const FArrangedWidget & BoundaryWidget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554632)

<a id="sym-1560043"></a>

## FSlateApplication::FSlateApplication

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1956 · prototype

```
FSlateApplication::FSlateApplication()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554330)

<a id="sym-1560044"></a>

## FSlateApplication::SetLastUserInteractionTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1957 · prototype

```
void FSlateApplication::SetLastUserInteractionTime(const double InCurrentTime)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554482)

<a id="sym-1560045"></a>

## FSlateApplication::SetUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1958 · prototype

```
bool FSlateApplication::SetUserFocus(FSlateUser & User,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554463)

<a id="sym-1560046"></a>

## FSlateApplication::OnVirtualDesktopSizeChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1965 · prototype

```
void FSlateApplication::OnVirtualDesktopSizeChanged(const FDisplayMetrics & NewDisplayMetric)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554688)

Комментарий исходника

```
Will be invoked when the size of the geometry of the virtual
desktop changes (e.g. resolution change or monitors re-arranged)
```

<a id="sym-1560047"></a>

## FSlateApplication::HandleTouchGesture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1967 · prototype

```
bool FSlateApplication::HandleTouchGesture(FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & Delta,const float Value,bool bIsDirectionInvertedFromDevice)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554639)

<a id="sym-1560048"></a>

## FSlateApplication::InputPreProcessorsHelper::Tick

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2266 · prototype

```
void FSlateApplication::InputPreProcessorsHelper::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554698)

Комментарий исходника

```
Wrapper functions that call the corresponding function of IInputProcessor for each InputProcessor in the list.
```

<a id="sym-1560049"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleKeyDownEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2267 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554699)

<a id="sym-1560050"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleKeyUpEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2268 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554701)

<a id="sym-1560051"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleAnalogInputEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2269 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554703)

<a id="sym-1560052"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseMoveEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2270 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554705)

<a id="sym-1560053"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDownEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2271 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554707)

<a id="sym-1560054"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonUpEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2272 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554709)

<a id="sym-1560055"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDoubleClickEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2273 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554711)

<a id="sym-1560056"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMouseWheelOrGestureEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2274 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & WheelEvent,const FPointerEvent * GestureEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554713)

<a id="sym-1560057"></a>

## FSlateApplication::InputPreProcessorsHelper::HandleMotionDetectedEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2275 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::HandleMotionDetectedEvent(FSlateApplication & SlateApp,const FMotionEvent & MotionEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554715)

<a id="sym-1560058"></a>

## FSlateApplication::InputPreProcessorsHelper::Add

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2281 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::Add(const FInputPreprocessorRegistration & Registration)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554717)

Комментарий исходника

```
Adds or inserts an unique input pre-processor. 
@param Registration	Information needed for the processor registration, including the processor itself, its type, priority and (in legacy mode) index.
```

<a id="sym-1560059"></a>

## FSlateApplication::InputPreProcessorsHelper::Remove

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2287 · prototype

```
void FSlateApplication::InputPreProcessorsHelper::Remove(TSharedPtr<IInputProcessor> InputProcessor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554719)

Комментарий исходника

```
Remove an input pre-processor. 
@param InputProcessor	The InputProcessor to remove.
```

<a id="sym-1560060"></a>

## FSlateApplication::InputPreProcessorsHelper::RemoveAll

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2292 · prototype

```
void FSlateApplication::InputPreProcessorsHelper::RemoveAll()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554721)

Комментарий исходника

```
Remove all registered input pre-processors.
```

<a id="sym-1560061"></a>

## FSlateApplication::InputPreProcessorsHelper::Find

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2300 · prototype

```
int32 FSlateApplication::InputPreProcessorsHelper::Find(TSharedPtr<IInputProcessor> InputProcessor,const EInputPreProcessorType & Type) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554722)

Комментарий исходника

```
Get the index of an input pre-processor.
@param InputProcessor	The InputProcessor to find.
@param Type				The priority bucket in which the InputProcessor was registered
@return The index of the pre-processor, or INDEX_NONE if not registered.
```

<a id="sym-1560062"></a>

## FSlateApplication::InputPreProcessorsHelper::PreProcessInput

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2303 · prototype

```
bool FSlateApplication::InputPreProcessorsHelper::PreProcessInput(ESlateDebuggingInputEvent InputEvent,TFunctionRef<bool (IInputProcessor &)> InputProcessFunc)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554723)

<a id="sym-1560063"></a>

## FSlateApplication::InputPreProcessorsHelper::AddInternal

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 2305 · prototype

```
void FSlateApplication::InputPreProcessorsHelper::AddInternal(const FInputPreprocessorRegistration & Registration)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554718)

<a id="sym-1560064"></a>

## FSlateVirtualUserHandle::~FSlateVirtualUserHandle

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 20 · prototype

```
FSlateVirtualUserHandle::~FSlateVirtualUserHandle()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554732)

<a id="sym-1560065"></a>

## FSlateVirtualUserHandle::GetUserIndex

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 22 · function

```
int32 FSlateVirtualUserHandle::GetUserIndex() const
```

AST · строки 22–22

```
22 Возвращает UserIndex
```

<a id="sym-1560066"></a>

## FSlateVirtualUserHandle::GetVirtualUserIndex

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 23 · function

```
int32 FSlateVirtualUserHandle::GetVirtualUserIndex() const
```

AST · строки 23–23

```
23 Возвращает VirtualUserIndex
```

<a id="sym-1560067"></a>

## FSlateUser::~FSlateUser

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 43 · prototype

```
FSlateUser::~FSlateUser()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554738)

<a id="sym-1560068"></a>

## FSlateUser::GetUserIndex

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 45 · function

```
int32 FSlateUser::GetUserIndex() const
```

AST · строки 45–45

```
45 Возвращает UserIndex
```

<a id="sym-1560069"></a>

## FSlateUser::GetPlatformUserId

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 46 · function

```
FPlatformUserId FSlateUser::GetPlatformUserId() const
```

AST · строки 46–46

```
46 Возвращает PlatformUser
```

<a id="sym-1560070"></a>

## FSlateUser::IsVirtualUser

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 47 · function

```
bool FSlateUser::IsVirtualUser() const
```

AST · строки 47–47

```
47 Возвращает !Cursor.IsValid()
```

<a id="sym-1560071"></a>

## FSlateUser::GetFocusedWidget

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 49 · prototype

```
TSharedPtr<SWidget> FSlateUser::GetFocusedWidget() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554739)

<a id="sym-1560072"></a>

## FSlateUser::ShouldShowFocus

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 50 · prototype

```
bool FSlateUser::ShouldShowFocus(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554741)

<a id="sym-1560073"></a>

## FSlateUser::SetFocus

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 51 · prototype

```
bool FSlateUser::SetFocus(const TSharedRef<SWidget> & WidgetToFocus,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554744)

<a id="sym-1560074"></a>

## FSlateUser::ClearFocus

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 52 · prototype

```
void FSlateUser::ClearFocus(EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554745)

<a id="sym-1560075"></a>

## FSlateUser::HasFocus

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 55 · prototype

```
TOptional<EFocusCause> FSlateUser::HasFocus(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554740)

Комментарий исходника

```
Returns the cause for which the provided widget was focused, or nothing if the given widget is not the current focus target.
```

<a id="sym-1560076"></a>

## FSlateUser::HasFocusedDescendants

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 58 · prototype

```
bool FSlateUser::HasFocusedDescendants(TSharedRef<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554742)

Комментарий исходника

```
Returns true if the given widget is in the focus path, but is not the focused widget itself.
```

<a id="sym-1560077"></a>

## FSlateUser::IsWidgetInFocusPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 61 · prototype

```
bool FSlateUser::IsWidgetInFocusPath(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554743)

Комментарий исходника

```
Returns true if the given widget is anywhere in the focus path, including the focused widget itself.
```

<a id="sym-1560078"></a>

## FSlateUser::HasAnyCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 63 · prototype

```
bool FSlateUser::HasAnyCapture() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554746)

<a id="sym-1560079"></a>

## FSlateUser::HasCursorCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 64 · prototype

```
bool FSlateUser::HasCursorCapture() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554747)

<a id="sym-1560080"></a>

## FSlateUser::HasCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 65 · prototype

```
bool FSlateUser::HasCapture(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554748)

<a id="sym-1560081"></a>

## FSlateUser::DoesWidgetHaveAnyCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 67 · prototype

```
bool FSlateUser::DoesWidgetHaveAnyCapture(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554749)

<a id="sym-1560082"></a>

## FSlateUser::DoesWidgetHaveCursorCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 68 · prototype

```
bool FSlateUser::DoesWidgetHaveCursorCapture(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554750)

<a id="sym-1560083"></a>

## FSlateUser::DoesWidgetHaveCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 69 · prototype

```
bool FSlateUser::DoesWidgetHaveCapture(TSharedPtr<const SWidget> Widget,uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554751)

<a id="sym-1560084"></a>

## FSlateUser::SetCursorCaptor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 71 · prototype

```
bool FSlateUser::SetCursorCaptor(TSharedRef<const SWidget> Widget,const FWidgetPath & EventPath)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554752)

<a id="sym-1560085"></a>

## FSlateUser::SetPointerCaptor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 72 · prototype

```
bool FSlateUser::SetPointerCaptor(uint32 PointerIndex,TSharedRef<const SWidget> Widget,const FWidgetPath & EventPath)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554753)

<a id="sym-1560086"></a>

## FSlateUser::ReleaseAllCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 74 · prototype

```
void FSlateUser::ReleaseAllCapture()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554754)

<a id="sym-1560087"></a>

## FSlateUser::ReleaseCursorCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 75 · prototype

```
void FSlateUser::ReleaseCursorCapture()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554755)

<a id="sym-1560088"></a>

## FSlateUser::ReleaseCapture

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 76 · prototype

```
void FSlateUser::ReleaseCapture(uint32 PointerIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554756)

<a id="sym-1560089"></a>

## FSlateUser::GetCaptorPaths

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 78 · prototype

```
TArray<FWidgetPath> FSlateUser::GetCaptorPaths()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554757)

<a id="sym-1560090"></a>

## FSlateUser::GetCursorCaptorPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 79 · prototype

```
FWidgetPath FSlateUser::GetCursorCaptorPath(FWeakWidgetPath::EInterruptedPathHandling::Type InterruptedPathHandling=FWeakWidgetPath::EInterruptedPathHandling::Truncate,const FPointerEvent * PointerEvent=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554758)

<a id="sym-1560091"></a>

## FSlateUser::GetCaptorPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 80 · prototype

```
FWidgetPath FSlateUser::GetCaptorPath(uint32 PointerIndex,FWeakWidgetPath::EInterruptedPathHandling::Type InterruptedPathHandling=FWeakWidgetPath::EInterruptedPathHandling::Truncate,const FPointerEvent * PointerEvent=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554759)

<a id="sym-1560092"></a>

## FSlateUser::GetWeakCursorCapturePath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 82 · prototype

```
FWeakWidgetPath FSlateUser::GetWeakCursorCapturePath() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554760)

<a id="sym-1560093"></a>

## FSlateUser::GetWeakCapturePath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 83 · prototype

```
FWeakWidgetPath FSlateUser::GetWeakCapturePath(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554761)

<a id="sym-1560094"></a>

## FSlateUser::GetCaptorWidgets

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 85 · prototype

```
TArray<TSharedRef<SWidget>> FSlateUser::GetCaptorWidgets() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554762)

<a id="sym-1560095"></a>

## FSlateUser::GetCursorCaptor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 86 · prototype

```
TSharedPtr<SWidget> FSlateUser::GetCursorCaptor() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554763)

<a id="sym-1560096"></a>

## FSlateUser::GetPointerCaptor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 87 · prototype

```
TSharedPtr<SWidget> FSlateUser::GetPointerCaptor(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554764)

<a id="sym-1560097"></a>

## FSlateUser::SetCursorVisibility

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 89 · prototype

```
void FSlateUser::SetCursorVisibility(bool bDrawCursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554765)

<a id="sym-1560098"></a>

## FSlateUser::IsCursorVisible

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 90 · prototype

```
bool FSlateUser::IsCursorVisible() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554766)

<a id="sym-1560099"></a>

## FSlateUser::SetCursorPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 92 · prototype

```
void FSlateUser::SetCursorPosition(int32 PosX,int32 PosY)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554767)

<a id="sym-1560100"></a>

## FSlateUser::SetCursorPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 93 · prototype

```
void FSlateUser::SetCursorPosition(const UE::Slate::FDeprecateVector2DParameter & NewCursorPos)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554768)

<a id="sym-1560101"></a>

## FSlateUser::SetPointerPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 94 · prototype

```
void FSlateUser::SetPointerPosition(uint32 PointerIndex,int32 PosX,int32 PosY)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554769)

<a id="sym-1560102"></a>

## FSlateUser::SetPointerPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 95 · prototype

```
void FSlateUser::SetPointerPosition(uint32 PointerIndex,const UE::Slate::FDeprecateVector2DParameter & NewPointerPos)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554770)

<a id="sym-1560103"></a>

## FSlateUser::GetCursorPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 97 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetCursorPosition() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554771)

<a id="sym-1560104"></a>

## FSlateUser::GetPreviousCursorPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 98 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetPreviousCursorPosition() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554772)

<a id="sym-1560105"></a>

## FSlateUser::GetPointerPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 100 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetPointerPosition(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554773)

<a id="sym-1560106"></a>

## FSlateUser::GetPreviousPointerPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 101 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateUser::GetPreviousPointerPosition(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554774)

<a id="sym-1560107"></a>

## FSlateUser::IsWidgetUnderCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 103 · prototype

```
bool FSlateUser::IsWidgetUnderCursor(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554775)

<a id="sym-1560108"></a>

## FSlateUser::IsWidgetUnderPointer

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 104 · prototype

```
bool FSlateUser::IsWidgetUnderPointer(TSharedPtr<const SWidget> Widget,uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554776)

<a id="sym-1560109"></a>

## FSlateUser::IsWidgetUnderAnyPointer

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 105 · prototype

```
bool FSlateUser::IsWidgetUnderAnyPointer(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554777)

<a id="sym-1560110"></a>

## FSlateUser::IsWidgetDirectlyUnderCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 107 · prototype

```
bool FSlateUser::IsWidgetDirectlyUnderCursor(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554778)

<a id="sym-1560111"></a>

## FSlateUser::IsWidgetDirectlyUnderPointer

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 108 · prototype

```
bool FSlateUser::IsWidgetDirectlyUnderPointer(TSharedPtr<const SWidget> Widget,uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554779)

<a id="sym-1560112"></a>

## FSlateUser::IsWidgetDirectlyUnderAnyPointer

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 109 · prototype

```
bool FSlateUser::IsWidgetDirectlyUnderAnyPointer(TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554780)

<a id="sym-1560113"></a>

## FSlateUser::GetLastWidgetsUnderCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 111 · prototype

```
FWeakWidgetPath FSlateUser::GetLastWidgetsUnderCursor() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554781)

<a id="sym-1560114"></a>

## FSlateUser::GetLastWidgetsUnderPointer

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 112 · prototype

```
FWeakWidgetPath FSlateUser::GetLastWidgetsUnderPointer(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554782)

<a id="sym-1560115"></a>

## FSlateUser::GetWidgetsUnderPointerLastEventByIndex

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 113 · function

```
const TMap<uint32,FWeakWidgetPath> & FSlateUser::GetWidgetsUnderPointerLastEventByIndex() const
```

Границы Ctags · строки 113–113

```
113 Возвращает WidgetsUnderPointerLastEventByIndex
```

<a id="sym-1560116"></a>

## FSlateUser::GetDragDropContent

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 115 · function

```
TSharedPtr<FDragDropOperation> FSlateUser::GetDragDropContent() const
```

AST · строки 115–115

```
115 Возвращает DragDropContent
```

<a id="sym-1560117"></a>

## FSlateUser::IsDragDropping

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 116 · prototype

```
bool FSlateUser::IsDragDropping() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554783)

<a id="sym-1560118"></a>

## FSlateUser::IsDragDroppingAffected

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 117 · prototype

```
bool FSlateUser::IsDragDroppingAffected(const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554784)

<a id="sym-1560119"></a>

## FSlateUser::CancelDragDrop

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 118 · prototype

```
void FSlateUser::CancelDragDrop()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554785)

<a id="sym-1560120"></a>

## FSlateUser::ShowTooltip

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 120 · prototype

```
void FSlateUser::ShowTooltip(const TSharedRef<IToolTip> & InTooltip,const UE::Slate::FDeprecateVector2DParameter & InSpawnLocation,TSharedPtr<SWindow> OwnerWindow=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554786)

<a id="sym-1560121"></a>

## FSlateUser::CloseTooltip

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 121 · prototype

```
void FSlateUser::CloseTooltip()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554787)

<a id="sym-1560122"></a>

## FSlateUser::GetTooltipPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 122 · prototype

```
FVector2f FSlateUser::GetTooltipPosition() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554788)

<a id="sym-1560123"></a>

## FSlateUser::GetGestureDetector

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 124 · function

```
const FGestureDetector & FSlateUser::GetGestureDetector() const
```

Границы Ctags · строки 124–124

```
124 Возвращает GestureDetector
```

<a id="sym-1560124"></a>

## FSlateUser::SetUserNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 126 · prototype

```
void FSlateUser::SetUserNavigationConfig(TSharedPtr<FNavigationConfig> InNavigationConfig)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554789)

<a id="sym-1560125"></a>

## FSlateUser::GetUserNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 127 · function

```
TSharedPtr<FNavigationConfig> FSlateUser::GetUserNavigationConfig() const
```

AST · строки 127–127

```
127 Возвращает UserNavigationConfig
```

<a id="sym-1560126"></a>

## FSlateUser::HasValidFocusPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 129 · prototype

```
bool FSlateUser::HasValidFocusPath() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554790)

<a id="sym-1560127"></a>

## FSlateUser::GetWeakFocusPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 130 · prototype

```
const FWeakWidgetPath & FSlateUser::GetWeakFocusPath() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554791)

<a id="sym-1560128"></a>

## FSlateUser::Create

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 134 · prototype

```
TSharedRef<FSlateUser> FSlateUser::Create(FPlatformUserId InPlatformUserId,TSharedPtr<ICursor> InCursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554735)

<a id="sym-1560129"></a>

## FSlateUser::GetFocusPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 136 · function

```
TSharedRef<FWidgetPath> FSlateUser::GetFocusPath() const
```

AST · строки 136–143

```
138 Если (!StrongFocusPath.IsValid())
140   Записывает в StrongFocusPath значение WeakFocusPath.ToWidgetPathRef()
142 Возвращает StrongFocusPath.ToSharedRef()
```

<a id="sym-1560130"></a>

## FSlateUser::DrawWindowlessDragDropContent

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 145 · prototype

```
void FSlateUser::DrawWindowlessDragDropContent(const TSharedRef<SWindow> & WindowToDraw,FSlateWindowElementList & WindowElementList,int32 & MaxLayerId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554793)

<a id="sym-1560131"></a>

## FSlateUser::DrawCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 146 · prototype

```
void FSlateUser::DrawCursor(const TSharedRef<SWindow> & WindowToDraw,FSlateWindowElementList & WindowElementList,int32 & MaxLayerId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554794)

<a id="sym-1560132"></a>

## FSlateUser::QueueSyntheticCursorMove

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 148 · prototype

```
void FSlateUser::QueueSyntheticCursorMove()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554795)

<a id="sym-1560133"></a>

## FSlateUser::SynthesizeCursorMoveIfNeeded

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 149 · prototype

```
bool FSlateUser::SynthesizeCursorMoveIfNeeded()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554796)

<a id="sym-1560134"></a>

## FSlateUser::GetCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 151 · function

```
TSharedPtr<ICursor> FSlateUser::GetCursor() const
```

AST · строки 151–151

```
151 Возвращает Cursor
```

<a id="sym-1560135"></a>

## FSlateUser::LockCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 152 · prototype

```
void FSlateUser::LockCursor(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554801)

<a id="sym-1560136"></a>

## FSlateUser::UnlockCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 153 · prototype

```
void FSlateUser::UnlockCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554802)

<a id="sym-1560137"></a>

## FSlateUser::UpdateCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 154 · prototype

```
void FSlateUser::UpdateCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554803)

<a id="sym-1560138"></a>

## FSlateUser::ProcessCursorReply

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 155 · prototype

```
void FSlateUser::ProcessCursorReply(const FCursorReply & CursorReply)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554804)

<a id="sym-1560139"></a>

## FSlateUser::RequestCursorQuery

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 156 · function

```
void FSlateUser::RequestCursorQuery()
```

Выполняет присваивание bQueryCursorRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в bQueryCursorRequested значение true
```

<a id="sym-1560140"></a>

## FSlateUser::QueryCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 157 · prototype

```
void FSlateUser::QueryCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554800)

<a id="sym-1560141"></a>

## FSlateUser::OverrideCursor

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 158 · function

```
void FSlateUser::OverrideCursor(const TSharedPtr<ICursor> InCursor)
```

Выполняет присваивание Cursor из InCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в Cursor значение InCursor
```

<a id="sym-1560142"></a>

## FSlateUser::SetFocusPath

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 160 · prototype

```
void FSlateUser::SetFocusPath(const FWidgetPath & NewFocusPath,EFocusCause InFocusCause,bool bInShowFocus)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554797)

<a id="sym-1560143"></a>

## FSlateUser::FinishFrame

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 162 · prototype

```
void FSlateUser::FinishFrame()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554798)

<a id="sym-1560144"></a>

## FSlateUser::NotifyWindowDestroyed

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 163 · prototype

```
void FSlateUser::NotifyWindowDestroyed(TSharedRef<SWindow> DestroyedWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554799)

<a id="sym-1560145"></a>

## FSlateUser::IsTouchPointerActive

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 165 · prototype

```
bool FSlateUser::IsTouchPointerActive(int32 TouchPointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554792)

<a id="sym-1560146"></a>

## FSlateUser::NotifyTouchStarted

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 167 · prototype

```
void FSlateUser::NotifyTouchStarted(const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554809)

<a id="sym-1560147"></a>

## FSlateUser::NotifyPointerMoveBegin

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 168 · prototype

```
void FSlateUser::NotifyPointerMoveBegin(const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554810)

<a id="sym-1560148"></a>

## FSlateUser::NotifyPointerMoveComplete

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 169 · prototype

```
void FSlateUser::NotifyPointerMoveComplete(const FPointerEvent & PointerEvent,const FWidgetPath & WidgetsUnderPointer)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554811)

<a id="sym-1560149"></a>

## FSlateUser::NotifyPointerReleased

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 170 · prototype

```
void FSlateUser::NotifyPointerReleased(const FPointerEvent & PointerEvent,const FWidgetPath & WidgetsUnderCursor,TSharedPtr<FDragDropOperation> DroppedContent,bool bWasHandled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554817)

<a id="sym-1560150"></a>

## FSlateUser::UpdatePointerPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 171 · prototype

```
void FSlateUser::UpdatePointerPosition(const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554812)

<a id="sym-1560151"></a>

## FSlateUser::StartDragDetection

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 173 · prototype

```
void FSlateUser::StartDragDetection(const FWidgetPath & PathToWidget,int32 PointerIndex,FKey DragButton,UE::Slate::FDeprecateVector2DParameter StartLocation)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554814)

<a id="sym-1560152"></a>

## FSlateUser::DetectDrag

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 174 · prototype

```
FWidgetPath FSlateUser::DetectDrag(const FPointerEvent & PointerEvent,float DragTriggerDistance)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554815)

<a id="sym-1560153"></a>

## FSlateUser::IsDetectingDrag

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 175 · prototype

```
bool FSlateUser::IsDetectingDrag(uint32 PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554816)

<a id="sym-1560154"></a>

## FSlateUser::ResetDragDetection

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 176 · prototype

```
void FSlateUser::ResetDragDetection()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554818)

<a id="sym-1560155"></a>

## FSlateUser::SetDragDropContent

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 178 · prototype

```
void FSlateUser::SetDragDropContent(TSharedRef<FDragDropOperation> InDragDropContent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554819)

<a id="sym-1560156"></a>

## FSlateUser::ResetDragDropContent

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 179 · prototype

```
void FSlateUser::ResetDragDropContent()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554820)

<a id="sym-1560157"></a>

## FSlateUser::GetFocusVersion

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 181 · function

```
int32 FSlateUser::GetFocusVersion() const
```

AST · строки 181–181

```
181 Возвращает FocusVersion
```

<a id="sym-1560158"></a>

## FSlateUser::IncrementFocusVersion

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 182 · function

```
void FSlateUser::IncrementFocusVersion()
```

AST · строки 182–182

```
182 Операция — FocusVersion++
```

<a id="sym-1560159"></a>

## FSlateUser::UpdateTooltip

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 184 · prototype

```
void FSlateUser::UpdateTooltip(const FMenuStack & MenuStack,bool bCanSpawnNewTooltip)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554821)

<a id="sym-1560160"></a>

## FSlateUser::ResetTooltipWindow

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 185 · prototype

```
void FSlateUser::ResetTooltipWindow()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554822)

<a id="sym-1560161"></a>

## FSlateUser::IsWindowHousingInteractiveTooltip

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 186 · prototype

```
bool FSlateUser::IsWindowHousingInteractiveTooltip(const TSharedRef<const SWindow> & WindowToTest) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554823)

<a id="sym-1560162"></a>

## FSlateUser::GetGestureDetector

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 188 · function

```
FGestureDetector & FSlateUser::GetGestureDetector()
```

Границы Ctags · строки 188–188

```
188 Возвращает GestureDetector
```

<a id="sym-1560163"></a>

## FSlateUser::GetCaptorPathsByIndex

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 192 · function

```
const TMap<uint32,FWeakWidgetPath> FSlateUser::GetCaptorPathsByIndex() const
```

AST · строки 192–192

```
192 Возвращает PointerCaptorPathsByIndex
```

<a id="sym-1560164"></a>

## FSlateUser::RestoreCaptorPathsByIndex

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 193 · function

```
void FSlateUser::RestoreCaptorPathsByIndex(const TMap<uint32,FWeakWidgetPath> & InPointerCaptorPathsByIndex)
```

Выполняет присваивание PointerCaptorPathsByIndex из InPointerCaptorPathsByIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в PointerCaptorPathsByIndex значение InPointerCaptorPathsByIndex
```

<a id="sym-1560165"></a>

## FSlateUser::FSlateUser

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 197 · prototype

```
FSlateUser::FSlateUser(int32 InUserIndex,TSharedPtr<ICursor> InCursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554736)

<a id="sym-1560166"></a>

## FSlateUser::FSlateUser

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 199 · prototype

```
FSlateUser::FSlateUser(FPlatformUserId InPlatformUser,TSharedPtr<ICursor> InCursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554737)

<a id="sym-1560167"></a>

## FSlateUser::UpdatePointerPosition

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 200 · prototype

```
void FSlateUser::UpdatePointerPosition(uint32 PointerIndex,const FVector2f & Position)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554813)

<a id="sym-1560168"></a>

## FSlateUser::LockCursorInternal

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 201 · prototype

```
void FSlateUser::LockCursorInternal(const FWidgetPath & WidgetPath)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554805)

<a id="sym-1560169"></a>

## FSlateUser::GetOrCreateTooltipWindow

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 202 · prototype

```
TSharedRef<SWindow> FSlateUser::GetOrCreateTooltipWindow(TSharedPtr<SWindow> OwnerWindow=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554806)

<a id="sym-1560170"></a>

## FSlateUser::ClearForceFieldDebug

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 205 · prototype

```
void FSlateUser::ClearForceFieldDebug()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554807)

<a id="sym-1560171"></a>

## FSlateUser::HandlePaint

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 206 · prototype

```
void FSlateUser::HandlePaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554808)

<a id="sym-1560172"></a>

## FSlateUser::FDragDetectionState::FDragDetectionState

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 272 · function

```
FSlateUser::FDragDetectionState::FDragDetectionState(const FWidgetPath & PathToWidget,int32 PointerIndex,FKey DragButton,const FVector2f & StartLocation)
```

AST · строки 272–278

```
273 Инициализирует — : DetectDragForWidget(PathToWidget) , DragStartLocation(StartLocation) , TriggerButton(DragButton) , PointerIndex(PointerIndex)
277 Пустое тело функции.
```

<a id="sym-1560173"></a>

## FSlateUser::FActiveTooltipInfo::Reset

Source/Runtime/Slate/Public/Framework/Application/SlateUser.h, строка 320 · prototype

```
void FSlateUser::FActiveTooltipInfo::Reset()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554733)

<a id="sym-1560174"></a>

## MakeUICommand_InternalUseOnly

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 16 · prototype

```
void MakeUICommand_InternalUseOnly(FBindingContext * This,TSharedPtr<FUICommandInfo> & OutCommand,const TCHAR * InSubNamespace,const TCHAR * InCommandName,const TCHAR * InCommandNameUnderscoreTooltip,const ANSICHAR * DotCommandName,const TCHAR * FriendlyName,const TCHAR * InDescription,const EUserInterfaceActionType CommandType,const FInputChord & InDefaultChord,const FInputChord & InAlternateDefaultChord=FInputChord ())
```

[Разбор связанной реализации](symbols-1555.md#sym-1554824)

Комментарий исходника

```
Internal function used by the UI_COMMAND macros to build the command. Do not call this directly as only the macros are gathered for localization; instead use FUICommandInfo::MakeCommandInfo for dynamic content
```

<a id="sym-1560175"></a>

## TCommands::Register

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 38 · function

```
void TCommands::Register()
```

AST · строки 38–65

```
40 Объявляет — TWeakPtr<CommandContextType>& Instance = GetInstance();
41 Если ( !Instance.IsValid() )
45   Объявляет — TSharedRef<CommandContextType> NewInstance = MakeShareable( new CommandContextType() );
47   Объявляет — TSharedPtr<FBindingContext> ExistingBindingContext = FInputBindingManager::Get().GetContextByName( NewInstance->GetContextName() );
48   Если (ExistingBindingContext.IsValid())
51     Записывает в Instance значение StaticCastSharedPtr<CommandContextType>(ExistingBindingContext)
53   Иначе
56     Записывает в Instance значение NewInstance
59     Вызывает NewInstance->RegisterCommands()
62     Вызывает CommandsChanged.Broadcast(*NewInstance)
```

<a id="sym-1560176"></a>

## TCommands::IsRegistered

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 67 · function

```
bool TCommands::IsRegistered()
```

AST · строки 67–70

```
69 Возвращает GetInstance().IsValid()
```

<a id="sym-1560177"></a>

## TCommands::Get

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 73 · function

```
CommandContextType & TCommands::Get()
```

Границы Ctags · строки 73–79

```
78 Возвращает *( GetInstance().Pin() )
```

<a id="sym-1560178"></a>

## TCommands::Unregister

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 82 · function

```
void TCommands::Unregister()
```

AST · строки 82–97

```
84 Объявляет — TWeakPtr<CommandContextType>& Instance = GetInstance();
86 Если ( Instance.IsValid() )
88   Объявляет — auto InstancePtr = Instance.Pin();
89   Вызывает FInputBindingManager::Get().RemoveContextByName(InstancePtr->GetContextName())
92   Вызывает CommandsChanged.Broadcast(*InstancePtr)
94   Вызывает check(InstancePtr.IsUnique())
95   Вызывает InstancePtr.Reset()
```

<a id="sym-1560179"></a>

## TCommands::GetContext

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 100 · function

```
const FBindingContext & TCommands::GetContext()
```

Границы Ctags · строки 100–105

```
102 Объявляет — TWeakPtr<CommandContextType>& Instance = GetInstance();
103 Вызывает check( Instance.IsValid() )
104 Возвращает *(Instance.Pin())
```

<a id="sym-1560180"></a>

## TCommands::TCommands

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 110 · function

```
TCommands::TCommands(const FName InContextName,const FText & InContextDesc,const FName InContextParent,const FName InStyleSetName)
```

AST · строки 110–113

```
111 Инициализирует — : FBindingContext( InContextName, InContextDesc, InContextParent, InStyleSetName )
112 Пустое тело функции.
```

<a id="sym-1560181"></a>

## TCommands::~TCommands

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 114 · prototype

```
TCommands::~TCommands()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560182"></a>

## TCommands::GetInstance

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 118 · function

```
TWeakPtr<CommandContextType> & TCommands::GetInstance()
```

Границы Ctags · строки 118–122

```
120 Объявляет — static TWeakPtr<CommandContextType> Inst;
121 Возвращает Inst
```

<a id="sym-1560183"></a>

## TCommands::GetInstance

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 124 · function

```
TWeakPtr<CommandContextType> & TCommands::GetInstance()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static TWeakPtr<CommandContextType> Inst;
127 Возвращает Inst
```

<a id="sym-1560184"></a>

## TCommands::RegisterCommands

Source/Runtime/Slate/Public/Framework/Commands/Commands.h, строка 132 · prototype

```
void TCommands::RegisterCommands()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560185"></a>

## FUIContentContext::~FUIContentContext

Source/Runtime/Slate/Public/Framework/Commands/Contexts/UIContentContext.h, строка 16 · prototype

```
FUIContentContext::~FUIContentContext()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560186"></a>

## FUIContentContext::GetContextName

Source/Runtime/Slate/Public/Framework/Commands/Contexts/UIContentContext.h, строка 22 · function

```
FName FUIContentContext::GetContextName() const
```

AST · строки 22–25

```
24 Возвращает ContextName
```

<a id="sym-1560187"></a>

## FUIIdentifierContext::~FUIIdentifierContext

Source/Runtime/Slate/Public/Framework/Commands/Contexts/UIIdentifierContext.h, строка 23 · prototype

```
FUIIdentifierContext::~FUIIdentifierContext()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560188"></a>

## FUIIdentifierContext::GetContextName

Source/Runtime/Slate/Public/Framework/Commands/Contexts/UIIdentifierContext.h, строка 35 · function

```
FName FUIIdentifierContext::GetContextName() const
```

AST · строки 35–38

```
37 Возвращает ContextName
```

<a id="sym-1560189"></a>

## FGenericCommands::FGenericCommands

Source/Runtime/Slate/Public/Framework/Commands/GenericCommands.h, строка 15 · function

```
FGenericCommands::FGenericCommands()
```

AST · строки 15–18

```
16 Инициализирует — : TCommands<FGenericCommands>( TEXT("GenericCommands"), NSLOCTEXT("GenericCommands", "Generic Commands", "Common Commands"), NAME_None, FCoreStyle::Get().GetStyleSetName() )
17 Пустое тело функции.
```

<a id="sym-1560190"></a>

## FGenericCommands::~FGenericCommands

Source/Runtime/Slate/Public/Framework/Commands/GenericCommands.h, строка 20 · prototype

```
FGenericCommands::~FGenericCommands()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560191"></a>

## FGenericCommands::RegisterCommands

Source/Runtime/Slate/Public/Framework/Commands/GenericCommands.h, строка 22 · prototype

```
void FGenericCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1560192"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnUserDefinedChordChanged,const FUICommandInfo &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserDefinedChordChanged,const FUICommandInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560193"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRegisterCommandList,const FName,TSharedRef<FUICommandList>)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterCommandList,const FName,TSharedRef<FUICommandList>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1560194"></a>

## FInputBindingManager::Get

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 32 · prototype

```
FInputBindingManager & FInputBindingManager::Get()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554847)

Комментарий исходника

```
@return The instance of this manager
```

<a id="sym-1560195"></a>

## FInputBindingManager::~FInputBindingManager

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 37 · prototype

```
FInputBindingManager::~FInputBindingManager()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560196"></a>

## FInputBindingManager::GetKnownInputContexts

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 45 · prototype

```
void FInputBindingManager::GetKnownInputContexts(TArray<TSharedPtr<FBindingContext>> & OutInputContexts) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554866)

Комментарий исходника

```
Returns a list of all known input contexts

@param OutInputContexts	The generated list of contexts
@return A list of all known input contexts
```

<a id="sym-1560197"></a>

## FInputBindingManager::GetContextByName

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 50 · prototype

```
TSharedPtr<FBindingContext> FInputBindingManager::GetContextByName(const FName & InContextName)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554867)

Комментарий исходника

```
Look up a binding context by name.
```

<a id="sym-1560198"></a>

## FInputBindingManager::RemoveContextByName

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 55 · prototype

```
void FInputBindingManager::RemoveContextByName(const FName & InContextName)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554868)

Комментарий исходника

```
Remove the context with this name
```

<a id="sym-1560199"></a>

## FInputBindingManager::CreateInputCommand

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 65 · prototype

```
void FInputBindingManager::CreateInputCommand(const TSharedRef<FBindingContext> & InBindingContext,TSharedRef<FUICommandInfo> InUICommandInfo)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554854)

Комментарий исходника

```
Creates an input command from the specified user interface action

@param InBindingContext		The context where the command is valid
@param InUICommandInfo		The user interface action to create the input command from
							Will automatically bind the user interface action to the command specified 
							by the action so when the command's chord is pressed, the action is executed
```

<a id="sym-1560200"></a>

## FInputBindingManager::RemoveInputCommand

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 73 · prototype

```
void FInputBindingManager::RemoveInputCommand(const TSharedRef<FBindingContext> & InBindingContext,TSharedRef<FUICommandInfo> InUICommandInfo)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554855)

Комментарий исходника

```
Removes an input command, allowing a new one to take its place

@param InBindingContext		The context where the command is valid
@param InUICommandInfo		The user interface action to remove
```

<a id="sym-1560201"></a>

## FInputBindingManager::GetCommandInfoFromInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 83 · prototype

```
const TSharedPtr<FUICommandInfo> FInputBindingManager::GetCommandInfoFromInputChord(const FName InBindingContext,const FInputChord & InChord,bool bCheckDefault) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554865)

Комментарий исходника

```
Returns a command info that is has the same active chord as the provided chord and is in the same binding context or parent context

@param	InBindingContext		The context in which the command is valid
@param	InChord					The chord to match against commands
@param	bCheckDefault			Whether or not to check the default chord.  Will check the active chord if false
@return	A pointer to the command info which has the InChord as its active chord or null if one cannot be found
```

<a id="sym-1560202"></a>

## FInputBindingManager::FindCommandInContext

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 93 · prototype

```
const TSharedPtr<FUICommandInfo> FInputBindingManager::FindCommandInContext(const FName InBindingContext,const FInputChord & InChord,bool bCheckDefault) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554862)

Комментарий исходника

```
Finds the command in the provided context which uses the provided input chord

@param InBindingContext	The binding context name
@param InChord			The chord to check against when looking for commands
@param bCheckDefault		Whether or not to check the default chord of commands instead of active chords
@param OutActiveChordIndex	The index into the commands active chord array where the passed in chord was matched.  INDEX_NONE if bCheckDefault is true or nothing was found.
```

<a id="sym-1560203"></a>

## FInputBindingManager::FindCommandInContext

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 101 · prototype

```
const TSharedPtr<FUICommandInfo> FInputBindingManager::FindCommandInContext(const FName InBindingContext,const FName CommandName) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554863)

Комментарий исходника

```
Finds the command in the provided context which has the provided name 

@param InBindingContext	The binding context name
@param CommandName		The name of the command to find
```

<a id="sym-1560204"></a>

## FInputBindingManager::NotifyActiveChordChanged

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 108 · prototype

```
void FInputBindingManager::NotifyActiveChordChanged(const FUICommandInfo & CommandInfo,const EMultipleKeyBindingIndex InChordIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554850)

Комментарий исходника

```
Called when the active chord is changed on a command

@param CommandInfo	The command that had the active chord changed.
```

<a id="sym-1560205"></a>

## FInputBindingManager::SaveInputBindings

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 113 · prototype

```
void FInputBindingManager::SaveInputBindings()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554851)

Комментарий исходника

```
Saves the user defined chords to a json file
```

<a id="sym-1560206"></a>

## FInputBindingManager::RemoveUserDefinedChords

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 118 · prototype

```
void FInputBindingManager::RemoveUserDefinedChords()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554852)

Комментарий исходника

```
Removes any user defined chords
```

<a id="sym-1560207"></a>

## FInputBindingManager::GetCommandInfosFromContext

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 126 · prototype

```
void FInputBindingManager::GetCommandInfosFromContext(const FName InBindingContext,TArray<TSharedPtr<FUICommandInfo>> & OutCommandInfos) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554853)

Комментарий исходника

```
Returns all known command infos for a given binding context

@param InBindingContext	The binding context to get command infos from
@param OutCommandInfos	The list of command infos for the binding context
```

<a id="sym-1560208"></a>

## FInputBindingManager::RegisterUserDefinedChordChanged

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 129 · function

```
FDelegateHandle FInputBindingManager::RegisterUserDefinedChordChanged(const FOnUserDefinedChordChanged::FDelegate & Delegate)
```

Возвращает результат OnUserDefinedChordChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает OnUserDefinedChordChanged.Add(Delegate)
```

<a id="sym-1560209"></a>

## FInputBindingManager::UnregisterUserDefinedChordChanged

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 135 · function

```
void FInputBindingManager::UnregisterUserDefinedChordChanged(FDelegateHandle DelegateHandle)
```

Передаёт управление OnUserDefinedChordChanged.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает OnUserDefinedChordChanged.Remove(DelegateHandle)
```

<a id="sym-1560210"></a>

## FInputBindingManager::GetUserDefinedChord

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 147 · prototype

```
bool FInputBindingManager::GetUserDefinedChord(const FName InBindingContext,const FName InCommandName,const EMultipleKeyBindingIndex InChordIndex,FInputChord & OutUserDefinedChord)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554848)

Комментарий исходника

```
Gets the user defined chord (if any) from the provided command name

@param InBindingContext	The context in which the command is active
@param InCommandName		The name of the command to get the chord from
@param ChordIndex		The index of the key binding (in the multiple key bindings array)
```

<a id="sym-1560211"></a>

## FInputBindingManager::GetProjectDefinedChord

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 156 · prototype

```
bool FInputBindingManager::GetProjectDefinedChord(const FName InBindingContext,const FName InCommandName,const EMultipleKeyBindingIndex InChordIndex,FInputChord & OutUserDefinedChord)
```

Комментарий исходника

```
Gets the project defined chord (if any) from the provided command name

@param InBindingContext	The context in which the command is active
@param InCommandName		The name of the command to get the chord from
@param ChordIndex		The index of the key binding (in the multiple key bindings array)
```

<a id="sym-1560212"></a>

## FInputBindingManager::AddCommandFilter

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 175 · prototype

```
void FInputBindingManager::AddCommandFilter(const FName InOwnerName,const FName InBindingContext,const FName InCommandName,const ECommandFilterType FilterType)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554860)

Комментарий исходника

```
Filters a command by name

@param InOwnerName		The name of the owner adding filter so it can be unregistered later
@param InBindingContext	The context in which the command is active
@param InCommandName		The name of the command
@param FilterType			Type of filter to apply
```

<a id="sym-1560213"></a>

## FInputBindingManager::UnregisterCommandFilterOwner

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 178 · prototype

```
void FInputBindingManager::UnregisterCommandFilterOwner(const FName InOwnerName)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554861)

Комментарий исходника

```
Removes all filters associated with an owner
```

<a id="sym-1560214"></a>

## FInputBindingManager::CommandPassesFilter

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 186 · prototype

```
bool FInputBindingManager::CommandPassesFilter(const FName InBindingContext,const FName InCommandName) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554856)

Комментарий исходника

```
Command passes allow/deny list filters

@param InBindingContext	The context in which the command is active
@param InCommandName		The name of the command
```

<a id="sym-1560215"></a>

## FInputBindingManager::RegisterCommandList

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 194 · prototype

```
bool FInputBindingManager::RegisterCommandList(const::FName InBindingContext,TSharedRef<FUICommandList> CommandList) const
```

Комментарий исходника

```
Exposes the given command list and its context to all OnRegisterCommandList subscribers

@param InBindingContext	The context in which the command list is active
@param CommandList		The command list to expose to subscribers
```

<a id="sym-1560216"></a>

## FInputBindingManager::RegisterNewCommandList

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 202 · prototype

```
TSharedPtr<FUICommandList> FInputBindingManager::RegisterNewCommandList(const FName InBindingContext) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554858)

Комментарий исходника

```
Exposes a new given command list from the given context to all OnRegisterCommandList subscribers

@param InBindingContext	The context in which the command list is active
@return	The new command list exposed to subscribers
```

<a id="sym-1560217"></a>

## FInputBindingManager::UnregisterCommandList

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 210 · prototype

```
bool FInputBindingManager::UnregisterCommandList(const::FName InBindingContext,TSharedRef<FUICommandList> CommandList) const
```

Комментарий исходника

```
Exposes the given command list and its context to all OnUnregisterCommandList subscribers

@param InBindingContext	The context in which the command list is active
@param CommandList		The command list to expose to subscribers
```

<a id="sym-1560218"></a>

## FInputBindingManager::FInputBindingManager

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 223 · prototype

```
FInputBindingManager::FInputBindingManager()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554871)

Комментарий исходника

```
Hidden default constructor.
```

<a id="sym-1560219"></a>

## FInputBindingManager::CheckForDuplicateDefaultChords

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 228 · prototype

```
void FInputBindingManager::CheckForDuplicateDefaultChords(const FBindingContext & InBindingContext,TSharedPtr<FUICommandInfo> InCommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554849)

Комментарий исходника

```
Checks a binding context for duplicate chords
```

<a id="sym-1560220"></a>

## FInputBindingManager::GetAllChildContexts

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 236 · prototype

```
void FInputBindingManager::GetAllChildContexts(const FName InBindingContext,TArray<FName> & AllChildren) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554864)

Комментарий исходника

```
Recursively finds all child contexts of the provided binding context.  

@param InBindingContext	The binding context to search
@param AllChildren		All the children of InBindingContext. InBindingContext is the first element in AllChildren
```

<a id="sym-1560221"></a>

## FInputBindingManager::PrintAllInputCommands

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 241 · prototype

```
void FInputBindingManager::PrintAllInputCommands(bool bBoundOnly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554869)

Комментарий исходника

```
Displays list of commands.
```

<a id="sym-1560222"></a>

## FInputBindingManager::FContextEntry::FContextEntry

Source/Runtime/Slate/Public/Framework/Commands/InputBindingManager.h, строка 247 · function

```
FInputBindingManager::FContextEntry::FContextEntry()
```

AST · строки 247–250

```
249 Вызывает ChordToCommandInfoMaps.Init(FChordMap(), static_cast<uint8>(EMultipleKeyBindingIndex::NumChords))
```

<a id="sym-1560223"></a>

## FInputChord::GENERATED_USTRUCT_BODY

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 25 · prototype

```
FInputChord::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1560224"></a>

## FInputChord::GetRelationship

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 60 · prototype

```
ERelationshipType FInputChord::GetRelationship(const FInputChord & OtherChord) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554879)

Комментарий исходника

```
Returns the relationship between this chord and another.
```

<a id="sym-1560225"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 62 · prototype

```
FInputChord::FInputChord()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554874)

<a id="sym-1560226"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 64 · function

```
FInputChord::FInputChord(const FKey InKey)
```

AST · строки 64–71

```
65 Инициализирует — : Key(InKey) , bShift(false) , bCtrl(false) , bAlt(false) , bCmd(false)
70 Пустое тело функции.
```

<a id="sym-1560227"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 73 · function

```
FInputChord::FInputChord(const FKey InKey,const bool bInShift,const bool bInCtrl,const bool bInAlt,const bool bInCmd)
```

AST · строки 73–80

```
74 Инициализирует — : Key(InKey) , bShift(bInShift) , bCtrl(bInCtrl) , bAlt(bInAlt) , bCmd(bInCmd)
79 Пустое тело функции.
```

<a id="sym-1560228"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 88 · function

```
FInputChord::FInputChord(const EModifierKey::Type InModifierKeys,const FKey InKey)
```

AST · строки 88–95

```
89 Инициализирует — : Key(InKey) , bShift((InModifierKeys & EModifierKey::Shift) !=0) , bCtrl((InModifierKeys & EModifierKey::Control) != 0) , bAlt((InModifierKeys & EModifierKey::Alt) != 0) , bCmd((InModifierKeys & EModifierKey::Command) != 0)
94 Пустое тело функции.
```

<a id="sym-1560229"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 103 · function

```
FInputChord::FInputChord(const FKey InKey,const EModifierKey::Type InModifierKeys)
```

AST · строки 103–110

```
104 Инициализирует — : Key(InKey) , bShift((InModifierKeys & EModifierKey::Shift) !=0) , bCtrl((InModifierKeys & EModifierKey::Control) != 0) , bAlt((InModifierKeys & EModifierKey::Alt) != 0) , bCmd((InModifierKeys & EModifierKey::Command) != 0)
109 Пустое тело функции.
```

<a id="sym-1560230"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 117 · prototype

```
FInputChord::FInputChord(const FInputChord & Other)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560231"></a>

## FInputChord::FInputChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 124 · prototype

```
FInputChord::FInputChord(FInputChord && Other)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560232"></a>

## FInputChord::operator =

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 131 · prototype

```
FInputChord & FInputChord::operator =(const FInputChord & Other)
```

Явное объявление · строки 131–131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1560233"></a>

## FInputChord::operator =

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 138 · prototype

```
FInputChord & FInputChord::operator =(FInputChord && Other)
```

Явное объявление · строки 138–138

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1560234"></a>

## FInputChord::operator ==

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 146 · function

```
bool FInputChord::operator ==(const FInputChord & Other) const
```

AST · строки 146–153

```
148 Возвращает ( Key == Other.Key && bShift == Other.bShift && bCtrl == Other.bCtrl && bAlt == Other.bAlt && bCmd == Other.bCmd)
```

<a id="sym-1560235"></a>

## FInputChord::operator !=

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 161 · function

```
bool FInputChord::operator !=(const FInputChord & Other) const
```

AST · строки 161–164

```
163 Возвращает !(*this == Other)
```

<a id="sym-1560236"></a>

## FInputChord::NeedsControl

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 167 · function

```
bool FInputChord::NeedsControl() const
```

AST · строки 167–167

```
167 Возвращает bCmd
```

<a id="sym-1560237"></a>

## FInputChord::NeedsCommand

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 168 · function

```
bool FInputChord::NeedsCommand() const
```

AST · строки 168–168

```
168 Возвращает bCtrl
```

<a id="sym-1560238"></a>

## FInputChord::NeedsControl

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 170 · function

```
bool FInputChord::NeedsControl() const
```

AST · строки 170–170

```
170 Возвращает bCtrl
```

<a id="sym-1560239"></a>

## FInputChord::NeedsCommand

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 171 · function

```
bool FInputChord::NeedsCommand() const
```

AST · строки 171–171

```
171 Возвращает bCmd
```

<a id="sym-1560240"></a>

## FInputChord::NeedsAlt

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 173 · function

```
bool FInputChord::NeedsAlt() const
```

AST · строки 173–173

```
173 Возвращает bAlt
```

<a id="sym-1560241"></a>

## FInputChord::NeedsShift

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 174 · function

```
bool FInputChord::NeedsShift() const
```

AST · строки 174–174

```
174 Возвращает bShift
```

<a id="sym-1560242"></a>

## FInputChord::GetModifierKey

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 180 · prototype

```
EModifierKey::Type FInputChord::GetModifierKey() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554875)

Комментарий исходника

```
Gets the corresponding EModifierKey::Type
```

<a id="sym-1560243"></a>

## FInputChord::GetInputText

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 187 · prototype

```
FText FInputChord::GetInputText(const bool bLongDisplayName=true) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554876)

Комментарий исходника

```
Gets a localized string that represents the chord.

@return A localized string.
```

<a id="sym-1560244"></a>

## FInputChord::GetKeyText

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 194 · prototype

```
FText FInputChord::GetKeyText(const bool bLongDisplayName=true) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554877)

Комментарий исходника

```
Gets the key represented as a localized string.

@return A localized string.
```

<a id="sym-1560245"></a>

## FInputChord::GetModifierText

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 201 · prototype

```
FText FInputChord::GetModifierText(TOptional<FText> ModifierAppender=TOptional<FText> ()) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554878)

Комментарий исходника

```
Gets the localized string for the modifier portion of the coord. 

@param ModifierAppender. Text to append between each modifier and the key. If this is not specified a '+' character will be used
```

<a id="sym-1560246"></a>

## FInputChord::HasAnyModifierKeys

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 208 · function

```
bool FInputChord::HasAnyModifierKeys() const
```

AST · строки 208–211

```
210 Возвращает (bAlt || bCtrl || bCmd || bShift)
```

<a id="sym-1560247"></a>

## FInputChord::IsValidChord

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 219 · function

```
bool FInputChord::IsValidChord() const
```

AST · строки 219–222

```
221 Возвращает (Key.IsValid() && !Key.IsModifierKey())
```

<a id="sym-1560248"></a>

## FInputChord::Set

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 228 · function

```
void FInputChord::Set(const FInputChord & InTemplate)
```

AST · строки 228–231

```
230 Записывает в *this значение InTemplate
```

<a id="sym-1560249"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Commands/InputChord.h, строка 241 · function

```
uint32 GetTypeHash(const FInputChord & Chord)
```

AST · строки 241–244

```
243 Возвращает GetTypeHash(Chord.Key) ^ (Chord.bShift | Chord.bCtrl << 1 | Chord.bAlt << 2 | Chord.bCmd << 3)
```

<a id="sym-1560250"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 10 · prototype

```
DECLARE_DELEGATE(FExecuteAction)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FExecuteAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1560251"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanExecuteAction)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanExecuteAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1560252"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FIsActionChecked)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsActionChecked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1560253"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal(ECheckBoxState,FGetActionCheckState)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FGetActionCheckState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1560254"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FIsActionButtonVisible)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsActionButtonVisible). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1560255"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 56 · prototype

```
FUIAction::FUIAction()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554880)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1560256"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 64 · prototype

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,EUIActionRepeatMode InitRepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554881)

Комментарий исходника

```
Constructor that takes delegates to initialize the action with

@param	ExecuteAction		The delegate to call when the action should be executed
@param	RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560257"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 73 · prototype

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,EUIActionRepeatMode InitRepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554883)

Комментарий исходника

```
Constructor that takes delegates to initialize the action with

@param	ExecuteAction		The delegate to call when the action should be executed
@param	CanExecuteAction	The delegate to call to see if the action can be executed
@param	RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560258"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 83 · prototype

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FIsActionChecked InitIsCheckedDelegate,EUIActionRepeatMode InitRepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554884)

Комментарий исходника

```
Constructor that takes delegates to initialize the action with

@param	ExecuteAction		The delegate to call when the action should be executed
@param	CanExecuteAction	The delegate to call to see if the action can be executed
@param	IsCheckedDelegate	The delegate to call to see if the action should appear checked when visualized
@param	RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560259"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 93 · prototype

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FGetActionCheckState InitGetActionCheckStateDelegate,EUIActionRepeatMode InitRepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554885)

Комментарий исходника

```
Constructor that takes delegates to initialize the action with

@param	ExecuteAction		The delegate to call when the action should be executed
@param	CanExecuteAction	The delegate to call to see if the action can be executed
@param	GetActionCheckState	The delegate to call to see what the check state of the action should be
@param	RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560260"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 104 · prototype

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FIsActionChecked InitIsCheckedDelegate,FIsActionButtonVisible InitIsActionVisibleDelegate,EUIActionRepeatMode InitRepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554886)

Комментарий исходника

```
Constructor that takes delegates to initialize the action with

@param	ExecuteAction		The delegate to call when the action should be executed
@param	CanExecuteAction	The delegate to call to see if the action can be executed
@param	IsCheckedDelegate	The delegate to call to see if the action should appear checked when visualized
@param	IsActionVisible		The delegate to call to see if the action should be visible
@param	RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560261"></a>

## FUIAction::FUIAction

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 115 · prototype

```
FUIAction::FUIAction(FExecuteAction InitExecuteAction,FCanExecuteAction InitCanExecuteAction,FGetActionCheckState InitGetActionCheckStateDelegate,FIsActionButtonVisible InitIsActionVisibleDelegate,EUIActionRepeatMode InitRepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554887)

Комментарий исходника

```
Constructor that takes delegates to initialize the action with

@param	ExecuteAction		The delegate to call when the action should be executed
@param	CanExecuteAction	The delegate to call to see if the action can be executed
@param	GetActionCheckState	The delegate to call to see what the check state of the action should be
@param	IsActionVisible		The delegate to call to see if the action should be visible
@param	RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560262"></a>

## FUIAction::CanExecute

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 124 · function

```
bool FUIAction::CanExecute() const
```

AST · строки 124–128

```
127 Возвращает CanExecuteAction.IsBound() ? CanExecuteAction.Execute() : true
```

<a id="sym-1560263"></a>

## FUIAction::Execute

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 133 · function

```
bool FUIAction::Execute() const
```

AST · строки 133–143

```
137 Если ( CanExecute() )
139   Возвращает ExecuteAction.ExecuteIfBound()
142 Возвращает false
```

<a id="sym-1560264"></a>

## FUIAction::GetCheckState

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 150 · function

```
ECheckBoxState FUIAction::GetCheckState() const
```

AST · строки 150–158

```
152 Если (GetActionCheckState.IsBound())
154   Возвращает GetActionCheckState.Execute()
157 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1560265"></a>

## FUIAction::IsBound

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 165 · function

```
bool FUIAction::IsBound() const
```

Возвращает результат ExecuteAction.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает ExecuteAction.IsBound()
```

<a id="sym-1560266"></a>

## FUIAction::IsVisible

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 175 · function

```
EVisibility FUIAction::IsVisible() const
```

AST · строки 175–184

```
177 Если (IsActionVisibleDelegate.IsBound())
179   Объявляет — const bool bIsVisible = IsActionVisibleDelegate.Execute();
180   Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
183 Возвращает EVisibility::Visible
```

<a id="sym-1560267"></a>

## FUIAction::CanRepeat

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 191 · function

```
bool FUIAction::CanRepeat() const
```

Результат определяет оператор == для левого операнда RepeatMode и правого операнда EUIActionRepeatMode::RepeatEnabled.

AST · строки 191–194

```
193 Возвращает RepeatMode == EUIActionRepeatMode::RepeatEnabled
```

<a id="sym-1560268"></a>

## FUIAction::IsActionCheckedPassthrough

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 199 · function

```
ECheckBoxState FUIAction::IsActionCheckedPassthrough(FIsActionChecked InDelegate)
```

AST · строки 199–208

```
201 Если (InDelegate.IsBound())
203   Объявляет — const bool bIsChecked = InDelegate.Execute();
204   Возвращает bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
207 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1560269"></a>

## IUIActionContextBase::GetContextName

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 220 · prototype

```
FName IUIActionContextBase::GetContextName() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560270"></a>

## FUIActionContext::FindContext

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 233 · prototype

```
TSharedPtr<IUIActionContextBase> FUIActionContext::FindContext(const FName InName) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554888)

<a id="sym-1560271"></a>

## FUIActionContext::AddContext

Source/Runtime/Slate/Public/Framework/Commands/UIAction.h, строка 235 · prototype

```
void FUIActionContext::AddContext(const TSharedPtr<IUIActionContextBase> & InContext)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554889)

<a id="sym-1560272"></a>

## FUICommandDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/Slate/Public/Framework/Commands/UICommandDragDropOp.h, строка 20 · prototype

```
FUICommandDragDropOp::DRAG_DROP_OPERATOR_TYPE(FUICommandDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1560273"></a>

## FUICommandDragDropOp::FUICommandDragDropOp

Source/Runtime/Slate/Public/Framework/Commands/UICommandDragDropOp.h, строка 24 · function

```
FUICommandDragDropOp::FUICommandDragDropOp(FName InItemName,EMultiBlockType InBlockType,bool bInIsDraggingSection,FName InOriginMultiBox,TSharedPtr<SWidget> InCustomDecorator,FVector2D DecoratorOffset)
```

AST · строки 24–31

```
25 Инициализирует — : ItemName( InItemName ) , BlockType( InBlockType ) , bIsDraggingSection(bInIsDraggingSection) , OriginMultiBox( InOriginMultiBox ) , CustomDecorator( InCustomDecorator ) , Offset( DecoratorOffset )
31 Пустое тело функции.
```

<a id="sym-1560274"></a>

## FUICommandDragDropOp::SetOnDropNotification

Source/Runtime/Slate/Public/Framework/Commands/UICommandDragDropOp.h, строка 36 · function

```
void FUICommandDragDropOp::SetOnDropNotification(FSimpleDelegate InOnDropNotification)
```

Выполняет присваивание OnDropNotification из InOnDropNotification. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в OnDropNotification значение InOnDropNotification
```

<a id="sym-1560275"></a>

## FUICommandDragDropOp::GetDefaultDecorator

Source/Runtime/Slate/Public/Framework/Commands/UICommandDragDropOp.h, строка 39 · prototype

```
TSharedPtr<SWidget> FUICommandDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554893)

Комментарий исходника

```
FDragDropOperation interface
```

<a id="sym-1560276"></a>

## FUICommandDragDropOp::OnDragged

Source/Runtime/Slate/Public/Framework/Commands/UICommandDragDropOp.h, строка 40 · prototype

```
void FUICommandDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554891)

<a id="sym-1560277"></a>

## FUICommandDragDropOp::OnDrop

Source/Runtime/Slate/Public/Framework/Commands/UICommandDragDropOp.h, строка 41 · prototype

```
void FUICommandDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554892)

<a id="sym-1560278"></a>

## FUICommandInfoDecl::DefaultChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 60 · prototype

```
FUICommandInfoDecl & FUICommandInfoDecl::DefaultChord(const FInputChord & InDefaultChord,const EMultipleKeyBindingIndex InChordIndex=EMultipleKeyBindingIndex::Primary)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554898)

<a id="sym-1560279"></a>

## FUICommandInfoDecl::UserInterfaceType

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 61 · prototype

```
FUICommandInfoDecl & FUICommandInfoDecl::UserInterfaceType(EUserInterfaceActionType InType)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554899)

<a id="sym-1560280"></a>

## FUICommandInfoDecl::Icon

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 62 · prototype

```
FUICommandInfoDecl & FUICommandInfoDecl::Icon(const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554900)

<a id="sym-1560281"></a>

## FUICommandInfoDecl::Description

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 63 · prototype

```
FUICommandInfoDecl & FUICommandInfoDecl::Description(const FText & InDesc)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554901)

<a id="sym-1560282"></a>

## FUICommandInfoDecl::operator TSharedPtr<FUICommandInfo>

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 65 · prototype

```
FUICommandInfoDecl::operator TSharedPtr<FUICommandInfo>() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554902)

<a id="sym-1560283"></a>

## FUICommandInfoDecl::operator TSharedRef<FUICommandInfo>

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 66 · prototype

```
FUICommandInfoDecl::operator TSharedRef<FUICommandInfo>() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554903)

<a id="sym-1560284"></a>

## FUICommandInfoDecl::FUICommandInfoDecl

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 70 · prototype

```
FUICommandInfoDecl::FUICommandInfoDecl(const TSharedRef<class FBindingContext> & InContext,const FName InCommandName,const FText & InLabel,const FText & InDesc,const FName InBundle=NAME_None)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554897)

<a id="sym-1560285"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 78 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnBindingContextChanged,const FBindingContext &)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBindingContextChanged,const FBindingContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560286"></a>

## FBindingContext::FBindingContext

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 95 · function

```
FBindingContext::FBindingContext(const FName InContextName,const FText & InContextDesc,const FName InContextParent,const FName InStyleSetName)
```

AST · строки 95–102

```
96 Инициализирует — : ContextName( InContextName ) , ContextParent( InContextParent ) , ContextDesc( InContextDesc ) , StyleSetName( InStyleSetName )
101 Вызывает check(!InStyleSetName.IsNone())
```

<a id="sym-1560287"></a>

## FBindingContext::FBindingContext

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 104 · prototype

```
FBindingContext::FBindingContext(const FBindingContext &)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560288"></a>

## FBindingContext::FBindingContext

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 105 · prototype

```
FBindingContext::FBindingContext(FBindingContext &&)
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560289"></a>

## FBindingContext::operator =

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 106 · prototype

```
FBindingContext & FBindingContext::operator =(const FBindingContext &)
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1560290"></a>

## FBindingContext::operator =

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 107 · prototype

```
FBindingContext & FBindingContext::operator =(FBindingContext &&)
```

Явное объявление · строки 107–107

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1560291"></a>

## FBindingContext::NewCommand

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 112 · prototype

```
FUICommandInfoDecl FBindingContext::NewCommand(const FName InCommandName,const FText & InCommandLabel,const FText & InCommandDesc)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554894)

Комментарий исходника

```
Creates a new command declaration used to populate commands with data
```

<a id="sym-1560292"></a>

## FBindingContext::GetContextName

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 117 · function

```
FName FBindingContext::GetContextName() const
```

AST · строки 117–117

```
117 Возвращает ContextName
```

<a id="sym-1560293"></a>

## FBindingContext::GetContextParent

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 122 · function

```
FName FBindingContext::GetContextParent() const
```

AST · строки 122–122

```
122 Возвращает ContextParent
```

<a id="sym-1560294"></a>

## FBindingContext::GetStyleSetName

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 127 · function

```
FName FBindingContext::GetStyleSetName() const
```

AST · строки 127–127

```
127 Возвращает StyleSetName
```

<a id="sym-1560295"></a>

## FBindingContext::GetContextDesc

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 132 · function

```
const FText & FBindingContext::GetContextDesc() const
```

Границы Ctags · строки 132–132

```
132 Возвращает ContextDesc
```

<a id="sym-1560296"></a>

## FBindingContext::AddBundle

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 141 · prototype

```
void FBindingContext::AddBundle(const FName Name,const FText & Desc)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554895)

Комментарий исходника

```
Adds a new command bundle to this context that can be referenced by name
from commands within the context.

@param Name A unique identifier for the bundle in this context
@param Desc A localized description of the bundle
```

<a id="sym-1560297"></a>

## FBindingContext::GetBundleLabel

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 149 · prototype

```
const FText & FBindingContext::GetBundleLabel(const FName Name)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554896)

Комментарий исходника

```
Gets a localized label of a command bundle

@param Name The name of the bundle to get a label for
@return The localized label of the bundle
```

<a id="sym-1560298"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 151 · function

```
uint32 GetTypeHash(const FBindingContext & Context)
```

Возвращает результат GetTypeHash с аргументами  Context.ContextName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает GetTypeHash( Context.ContextName )
```

<a id="sym-1560299"></a>

## FBindingContext::operator ==

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 156 · function

```
bool FBindingContext::operator ==(const FBindingContext & Other) const
```

Результат определяет оператор == для левого операнда ContextName и правого операнда Other.ContextName.

AST · строки 156–159

```
158 Возвращает ContextName == Other.ContextName
```

<a id="sym-1560300"></a>

## FUICommandInfo::FUICommandInfo

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 195 · prototype

```
FUICommandInfo::FUICommandInfo(const FName InBindingContext)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554904)

Комментарий исходника

```
Creates and initializes a new instance.

@param InBindingContext The name of the binding context to use.
```

<a id="sym-1560301"></a>

## FUICommandInfo::GetInputText

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 202 · prototype

```
const FText FUICommandInfo::GetInputText() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554905)

Комментарий исходника

```
Returns the friendly, localized string name of the first valid chord in the key bindings list that is required to perform the command

@return	Localized friendly text for the chord
```

<a id="sym-1560302"></a>

## FUICommandInfo::GetActiveChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 207 · function

```
const TSharedRef<const FInputChord> FUICommandInfo::GetActiveChord(const EMultipleKeyBindingIndex InChordIndex) const
```

AST · строки 207–207

```
207 Возвращает ActiveChords[static_cast<uint8>(InChordIndex)]
```

<a id="sym-1560303"></a>

## FUICommandInfo::HasActiveChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 212 · function

```
const bool FUICommandInfo::HasActiveChord(const FInputChord InChord) const
```

AST · строки 212–213

```
212 Возвращает *ActiveChords[static_cast<uint8>(EMultipleKeyBindingIndex::Primary)] == InChord || *ActiveChords[static_cast<uint8>(EMultipleKeyBindingIndex::Secondary)] == InChord
```

<a id="sym-1560304"></a>

## FUICommandInfo::GetFirstValidChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 218 · function

```
const TSharedRef<const FInputChord> FUICommandInfo::GetFirstValidChord() const
```

AST · строки 218–222

```
219 Возвращает ActiveChords[static_cast<uint8>(EMultipleKeyBindingIndex::Primary)]->IsValidChord() ? ActiveChords[static_cast<uint8>(EMultipleKeyBindingIndex::Primary)] : ActiveChords[static_cast<uint8>(EMultipleKeyBindingIndex::Secondary)]
```

<a id="sym-1560305"></a>

## FUICommandInfo::HasDefaultChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 227 · function

```
const bool FUICommandInfo::HasDefaultChord(const FInputChord InChord) const
```

AST · строки 227–230

```
228 Возвращает (DefaultChords[static_cast<uint8>(EMultipleKeyBindingIndex::Primary)] == InChord) || (DefaultChords[static_cast<uint8>(EMultipleKeyBindingIndex::Secondary)] == InChord)
```

<a id="sym-1560306"></a>

## FUICommandInfo::GetDefaultChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 232 · function

```
const FInputChord & FUICommandInfo::GetDefaultChord(const EMultipleKeyBindingIndex InChordIndex) const
```

Границы Ctags · строки 232–232

```
232 Возвращает DefaultChords[static_cast<uint8>(InChordIndex)]
```

<a id="sym-1560307"></a>

## FUICommandInfo::MakeCommandInfo

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 235 · prototype

```
void FUICommandInfo::MakeCommandInfo(const TSharedRef<class FBindingContext> & InContext,TSharedPtr<FUICommandInfo> & OutCommand,const FName InCommandName,const FText & InCommandLabel,const FText & InCommandDesc,const FSlateIcon & InIcon,const EUserInterfaceActionType InUserInterfaceType,const FInputChord & InDefaultChord,const FInputChord & InAlternateDefaultChord=FInputChord (),const FName InBundle=NAME_None)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554906)

Комментарий исходника

```
Utility function to make an FUICommandInfo
```

<a id="sym-1560308"></a>

## FUICommandInfo::UnregisterCommandInfo

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 238 · prototype

```
void FUICommandInfo::UnregisterCommandInfo(const TSharedRef<class FBindingContext> & InContext,const TSharedRef<FUICommandInfo> & InCommand)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554907)

Комментарий исходника

```
Utility function to unregister an FUICommandInfo
```

<a id="sym-1560309"></a>

## FUICommandInfo::GetLabel

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 241 · function

```
const FText & FUICommandInfo::GetLabel() const
```

Границы Ctags · строки 241–241

```
241 Возвращает Label
```

<a id="sym-1560310"></a>

## FUICommandInfo::GetDescription

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 244 · function

```
const FText & FUICommandInfo::GetDescription() const
```

Границы Ctags · строки 244–244

```
244 Возвращает Description
```

<a id="sym-1560311"></a>

## FUICommandInfo::GetIcon

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 247 · function

```
const FSlateIcon & FUICommandInfo::GetIcon() const
```

Границы Ctags · строки 247–247

```
247 Возвращает Icon
```

<a id="sym-1560312"></a>

## FUICommandInfo::GetUserInterfaceType

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 250 · function

```
EUserInterfaceActionType FUICommandInfo::GetUserInterfaceType() const
```

AST · строки 250–250

```
250 Возвращает UserInterfaceType
```

<a id="sym-1560313"></a>

## FUICommandInfo::GetCommandName

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 253 · function

```
FName FUICommandInfo::GetCommandName() const
```

AST · строки 253–253

```
253 Возвращает CommandName
```

<a id="sym-1560314"></a>

## FUICommandInfo::GetBindingContext

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 256 · function

```
FName FUICommandInfo::GetBindingContext() const
```

AST · строки 256–256

```
256 Возвращает BindingContext
```

<a id="sym-1560315"></a>

## FUICommandInfo::GetBundle

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 259 · function

```
FName FUICommandInfo::GetBundle() const
```

AST · строки 259–259

```
259 Возвращает Bundle
```

<a id="sym-1560316"></a>

## FUICommandInfo::GetUseLongDisplayName

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 262 · function

```
bool FUICommandInfo::GetUseLongDisplayName() const
```

AST · строки 262–262

```
262 Возвращает bUseLongDisplayName
```

<a id="sym-1560317"></a>

## FUICommandInfo::SetUseLongDisplayName

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 265 · function

```
void FUICommandInfo::SetUseLongDisplayName(const bool bInUseLongDisplayName)
```

Выполняет присваивание bUseLongDisplayName из bInUseLongDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–265

```
265 Записывает в bUseLongDisplayName значение bInUseLongDisplayName
```

<a id="sym-1560318"></a>

## FUICommandInfo::SetActiveChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 268 · prototype

```
void FUICommandInfo::SetActiveChord(const FInputChord & NewChord,const EMultipleKeyBindingIndex InChordIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554908)

Комментарий исходника

```
Sets the new active chord for this command
```

<a id="sym-1560319"></a>

## FUICommandInfo::RemoveActiveChord

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 271 · prototype

```
void FUICommandInfo::RemoveActiveChord(const EMultipleKeyBindingIndex InChordIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554909)

Комментарий исходника

```
Removes the active chord from this command
```

<a id="sym-1560320"></a>

## FUICommandInfo::MakeTooltip

Source/Runtime/Slate/Public/Framework/Commands/UICommandInfo.h, строка 278 · prototype

```
TSharedRef<class SToolTip> FUICommandInfo::MakeTooltip(const TAttribute<FText> & InText=TAttribute<FText> (),const TAttribute<EVisibility> & InToolTipVisibility=TAttribute<EVisibility> ()) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554910)

Комментарий исходника

```
Makes a tooltip for this command.
@param	InText	Optional dynamic text to be displayed in the tooltip.
@return	The tooltip widget
```

<a id="sym-1560321"></a>

## FUICommandList::~FUICommandList

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 20 · prototype

```
FUICommandList::~FUICommandList()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560322"></a>

## FUICommandList::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 23 · prototype

```
FUICommandList::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanProduceActionForCommand,const TSharedRef<const FUICommandInfo> &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanProduceActionForCommand,const TSharedRef<const FUICommandInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1560323"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 32 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,EUIActionRepeatMode RepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554911)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo	The command info to map
@param ExecuteAction		The delegate to call when the command should be executed
@param RepeatMode		Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560324"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 42 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,EUIActionRepeatMode RepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554912)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo	The command info to map
@param ExecuteAction		The delegate to call when the command should be executed
@param CanExecuteAction	The delegate to call to see if the command can be executed
@param RepeatMode		Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560325"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 53 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FIsActionChecked IsCheckedDelegate,EUIActionRepeatMode RepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554913)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo	The command info to map
@param ExecuteAction		The delegate to call when the command should be executed
@param CanExecuteAction	The delegate to call to see if the command can be executed
@param IsCheckedDelegate	The delegate to call to see if the command should appear checked when visualized in a multibox
@param RepeatMode		Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560326"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 64 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FGetActionCheckState GetActionCheckState,EUIActionRepeatMode RepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554914)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo		The command info to map
@param ExecuteAction			The delegate to call when the command should be executed
@param CanExecuteAction		The delegate to call to see if the command can be executed
@param GetActionCheckState	The delegate to call to see what the check state of the action should be when visualized in a multibox
@param RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560327"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 76 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FIsActionChecked IsCheckedDelegate,FIsActionButtonVisible IsVisibleDelegate,EUIActionRepeatMode RepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554915)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo	The command info to map
@param ExecuteAction		The delegate to call when the command should be executed
@param CanExecuteAction	The delegate to call to see if the command can be executed
@param IsCheckedDelegate	The delegate to call to see if the command should appear checked when visualized in a multibox
@param IsVisibleDelegate	The delegate to call to see if the command should appear or be hidden when visualized in a multibox
@param RepeatMode		Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560328"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 88 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,FExecuteAction ExecuteAction,FCanExecuteAction CanExecuteAction,FGetActionCheckState GetActionCheckState,FIsActionButtonVisible IsVisibleDelegate,EUIActionRepeatMode RepeatMode=EUIActionRepeatMode::RepeatDisabled)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554916)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo		The command info to map
@param ExecuteAction			The delegate to call when the command should be executed
@param CanExecuteAction		The delegate to call to see if the command can be executed
@param GetActionCheckState	The delegate to call to see what the check state of the action should be when visualized in a multibox
@param IsVisibleDelegate		The delegate to call to see if the command should appear or be hidden when visualized in a multibox
@param RepeatMode			Can this action can be repeated if the chord used to call it is held down?
```

<a id="sym-1560329"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 96 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,const FUIAction & InUIAction)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554917)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input

@param InUICommandInfo	The command info to map
@param InUIAction		Action to map to this command
```

<a id="sym-1560330"></a>

## FUICommandList::MapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 106 · prototype

```
void FUICommandList::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,const FUIAction & InUIAction,const FUIActionContext & InUIActionContext)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554918)

Комментарий исходника

```
Maps a command info to a series of delegates that are executed by a multibox or mouse/keyboard input
Additionally, add a container of context objects to also associate with this command

@param InUICommandInfo	The command info to map
@param InUIAction		Action to map to this command
@param InUIActionContext	Action context to map to this command
```

<a id="sym-1560331"></a>

## FUICommandList::Append

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 111 · prototype

```
void FUICommandList::Append(const TSharedRef<FUICommandList> & InCommandsToAppend)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554919)

Комментарий исходника

```
Append commands in InCommandsToAppend to this command list.
```

<a id="sym-1560332"></a>

## FUICommandList::UnmapAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 118 · prototype

```
void FUICommandList::UnmapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554920)

Комментарий исходника

```
Unmaps a command info that was previously mapped

@param InUICommandInfo		The command info to unmap
```

<a id="sym-1560333"></a>

## FUICommandList::IsActionMapped

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 125 · prototype

```
bool FUICommandList::IsActionMapped(const TSharedPtr<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554921)

Комментарий исходника

```
Checks if an action is already mapped

@return True if an action is already mapped or false otherwise
```

<a id="sym-1560334"></a>

## FUICommandList::ExecuteAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 133 · prototype

```
bool FUICommandList::ExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554922)

Комментарий исходника

```
Executes the action associated with the provided command info
Note: It is assumed at this point that CanExecuteAction was already checked

@param InUICommandInfo	The command info execute
```

<a id="sym-1560335"></a>

## FUICommandList::CanExecuteAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 140 · prototype

```
bool FUICommandList::CanExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554923)

Комментарий исходника

```
Calls the CanExecuteAction associated with the provided command info to see if ExecuteAction can be called

@param InUICommandInfo	The command info execute
```

<a id="sym-1560336"></a>

## FUICommandList::TryExecuteAction

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 148 · prototype

```
bool FUICommandList::TryExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554924)

Комментарий исходника

```
Attempts to execute the action associated with the provided command info
Note: This will check if the action can be executed before finally executing the action

@param InUICommandInfo	The command info execute
```

<a id="sym-1560337"></a>

## FUICommandList::GetVisibility

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 155 · prototype

```
EVisibility FUICommandList::GetVisibility(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554925)

Комментарий исходника

```
Calls the IsVisible delegate associated with the provided command info to see if the command should be visible in a toolbar

@param InUICommandInfo	The command info execute
```

<a id="sym-1560338"></a>

## FUICommandList::GetCheckState

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 162 · prototype

```
ECheckBoxState FUICommandList::GetCheckState(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554926)

Комментарий исходника

```
Calls the GetCheckState delegate to see if the visualization of this command in a multibox should appear checked

@param InUICommandInfo	The command info execute
```

<a id="sym-1560339"></a>

## FUICommandList::ProcessCommandBindings

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 170 · prototype

```
bool FUICommandList::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554927)

Комментарий исходника

```
Processes any UI commands which are activated by the specified key event

@param InKeyEvent	The key event to check
@return true if an action was processed
```

<a id="sym-1560340"></a>

## FUICommandList::ProcessCommandBindings

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 178 · prototype

```
bool FUICommandList::ProcessCommandBindings(const FPointerEvent & InMouseEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554928)

Комментарий исходника

```
Processes any UI commands which are activated by the specified mouse event

@param InKeyEvent	The mouse event to check
@return true if an action was processed
```

<a id="sym-1560341"></a>

## FUICommandList::ProcessCommandBindings

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 188 · prototype

```
bool FUICommandList::ProcessCommandBindings(const FKey Key,const FModifierKeysState & ModifierKeysState,const bool bRepeat) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554929)

Комментарий исходника

```
Processes any UI commands which are activated by the specified key, modifier keys state and input event

@param Key				The current key that is pressed
@param ModifierKeysState	Pressed state of keys that are commonly used as modifiers
@param bRepeat			True if input is repeating (held)
@return true if an action was processed
```

<a id="sym-1560342"></a>

## FUICommandList::SetCanProduceActionForCommand

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 191 · function

```
void FUICommandList::SetCanProduceActionForCommand(const FCanProduceActionForCommand & NewCanProduceActionForCommand)
```

Выполняет присваивание CanProduceActionForCommand из NewCanProduceActionForCommand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–191

```
191 Записывает в CanProduceActionForCommand значение NewCanProduceActionForCommand
```

<a id="sym-1560343"></a>

## FUICommandList::GetActionForCommand

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 198 · prototype

```
const FUIAction * FUICommandList::GetActionForCommand(TSharedPtr<const FUICommandInfo> Command) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554931)

Комментарий исходника

```
Attempts to find an action for the specified command in the current UICommandList. This is a wrapper for GetActionForCommandRecursively.

@param Command				The UI command for which you are discovering an action
```

<a id="sym-1560344"></a>

## FUICommandList::GetContextForCommand

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 205 · prototype

```
const FUIActionContext * FUICommandList::GetContextForCommand(TSharedPtr<const FUICommandInfo> Command) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554932)

Комментарий исходника

```
Attempts to find an context for the specified command in the current UICommandList. This is a wrapper for GetContextForCommandRecursively.

@param Command				The UI command for which you are discovering an action
```

<a id="sym-1560345"></a>

## FUICommandList::ConditionalProcessCommandBindings

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 219 · prototype

```
bool FUICommandList::ConditionalProcessCommandBindings(const FKey Key,bool bCtrl,bool bAlt,bool bShift,bool bCmd,bool bRepeat) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554930)

Комментарий исходника

```
Helper function to execute delegate or exec command associated with a command (if valid)

@param Key		The current key that is pressed
@param bCtrl		True if control is pressed
@param bAlt		True if alt is pressed
@param bShift	True if shift is pressed
@param bRepeat	True if command is repeating (held)
@return True if a command was executed, False otherwise
```

<a id="sym-1560346"></a>

## FUICommandList::GetActionForCommandRecursively

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 230 · prototype

```
const FUIAction * FUICommandList::GetActionForCommandRecursively(const TSharedRef<const FUICommandInfo> & Command,bool bIncludeChildren,bool bIncludeParents,TSet<TSharedRef<const FUICommandList>> & InOutVisitedLists) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554933)

Комментарий исходника

```
Attempts to find an action for the specified command in the current UICommandList. If it is not found, the action for the
specified command is discovered in the children recursively then the parents recursively.

@param Command				The UI command for which you are discovering an action
@param bIncludeChildren		If true, children of this command list will be searched in the event that the action is not found
@param bIncludeParents		If true, parents of this command list will be searched in the event that the action is not found
@param OutVisitedLists		The set of visited lists during recursion. This is used to prevent cycles.
```

<a id="sym-1560347"></a>

## FUICommandList::GetContextForCommandRecursively

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 241 · prototype

```
const FUIActionContext * FUICommandList::GetContextForCommandRecursively(const TSharedRef<const FUICommandInfo> & Command,bool bIncludeChildren,bool bIncludeParents,TSet<TSharedRef<const FUICommandList>> & InOutVisitedLists) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554934)

Комментарий исходника

```
Attempts to find an context for the specified command in the current UICommandList. If it is not found, the context for the
specified command is discovered in the children recursively then the parents recursively.

@param Command				The UI command for which you are discovering an action
@param bIncludeChildren		If true, children of this command list will be searched in the event that the action is not found
@param bIncludeParents		If true, parents of this command list will be searched in the event that the action is not found
@param OutVisitedLists		The set of visited lists during recursion. This is used to prevent cycles.
```

<a id="sym-1560348"></a>

## FUICommandList::GatherContextsForList

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 244 · prototype

```
void FUICommandList::GatherContextsForList(TSet<FName> & OutAllContexts) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554935)

Комментарий исходника

```
Returns all contexts associated with this list. This is a wrapper for GatherContextsForListRecursively
```

<a id="sym-1560349"></a>

## FUICommandList::GatherContextsForListRecursively

Source/Runtime/Slate/Public/Framework/Commands/UICommandList.h, строка 247 · prototype

```
void FUICommandList::GatherContextsForListRecursively(TSet<FName> & OutAllContexts,TSet<TSharedRef<const FUICommandList>> & InOutVisitedLists) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554936)

Комментарий исходника

```
Returns all contexts associated with this list.
```

<a id="sym-1560350"></a>

## FDelayedDrag::FDelayedDrag

Source/Runtime/Slate/Public/Framework/DelayedDrag.h, строка 15 · function

```
FDelayedDrag::FDelayedDrag(FVector2D InInitialPosition,FKey InEffectiveKey)
```

AST · строки 15–19

```
16 Инициализирует — : InitialPosition(InInitialPosition), bHasInitiatedDrag(false), DistanceDragged(0), EffectiveKey(InEffectiveKey)
18 Записывает в TriggerDistance значение FSlateApplication::Get().GetDragTriggerDistance()
```

<a id="sym-1560351"></a>

## FDelayedDrag::GetInitialPosition

Source/Runtime/Slate/Public/Framework/DelayedDrag.h, строка 22 · function

```
const FVector2D & FDelayedDrag::GetInitialPosition() const
```

Границы Ctags · строки 22–22

```
22 Возвращает InitialPosition
```

<a id="sym-1560352"></a>

## FDelayedDrag::IsDragging

Source/Runtime/Slate/Public/Framework/DelayedDrag.h, строка 25 · function

```
bool FDelayedDrag::IsDragging() const
```

AST · строки 25–25

```
25 Возвращает bHasInitiatedDrag
```

<a id="sym-1560353"></a>

## FDelayedDrag::ForceDragStart

Source/Runtime/Slate/Public/Framework/DelayedDrag.h, строка 28 · function

```
void FDelayedDrag::ForceDragStart()
```

Выполняет присваивание bHasInitiatedDrag из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bHasInitiatedDrag значение true
```

<a id="sym-1560354"></a>

## FDelayedDrag::AttemptDragStart

Source/Runtime/Slate/Public/Framework/DelayedDrag.h, строка 31 · function

```
bool FDelayedDrag::AttemptDragStart(const FPointerEvent & MouseEvent)
```

AST · строки 31–43

```
33 Если (!bHasInitiatedDrag && MouseEvent.IsMouseButtonDown(EffectiveKey))
35   Обновляет DistanceDragged операцией += с MouseEvent.GetCursorDelta().Size()
36   Если (!bHasInitiatedDrag && DistanceDragged > TriggerDistance)
38     Вызывает ForceDragStart()
39     Возвращает true
42 Возвращает false
```

<a id="sym-1560355"></a>

## FDelayedDrag::SetTriggerScaleFactor

Source/Runtime/Slate/Public/Framework/DelayedDrag.h, строка 46 · function

```
void FDelayedDrag::SetTriggerScaleFactor(float InTriggerScaleFactor)
```

AST · строки 46–49

```
48 Записывает в TriggerDistance значение FMath::Max(FSlateApplication::Get().GetDragTriggerDistance() * InTriggerScaleFactor, 1.f)
```

<a id="sym-1560356"></a>

## FLayoutExtender::ExtendLayout

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 38 · prototype

```
void FLayoutExtender::ExtendLayout(FTabId PredicateTabId,ELayoutExtensionPosition Position,FTabManager::FTab TabToAdd)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554972)

Комментарий исходника

```
Extend the layout by defining a tab before or after the specified predicate tab ID

@param PredicateTabId		The existing tab to place the extended tab before/after
@param Position				Whether to place the new tab before or after this tab
@param TabToAdd				The new tab definition
```

<a id="sym-1560357"></a>

## FLayoutExtender::ExtendArea

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 47 · prototype

```
void FLayoutExtender::ExtendArea(FName ExtensionId,const FAreaExtension & AreaExtension)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554973)

Комментарий исходника

```
Extend the area identified by the specified extension ID

@param ExtensionId			The ID of the area to extend (FTabManager::FArea::ExtensionId)
@param AreaExtensions		A callback to call with the default layout for the desired area
```

<a id="sym-1560358"></a>

## FLayoutExtender::ExtendStack

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 58 · prototype

```
void FLayoutExtender::ExtendStack(FName ExtensionId,ELayoutExtensionPosition Position,FTabManager::FTab TabToAdd,bool bShouldBeForegrounded=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554974)

Комментарий исходника

```
Extend the tab stack identified by the specified extension ID

@param ExtensionId			The ID of the area to extend (FTabManager::FStack::ExtensionId)
@param AreaExtensions		A callback to call with the default layout for the desired area
@param Position				Whether to place the new tab at the start or end of this stack. Above and below are not used for this case.
@param TabToAdd				The new tab definition
@param bShouldBeForegrounded	Whether the tab should be foregrounded, first foreground tab found when applying extension will be used. So competing foregrounded tabs are not handled.
```

<a id="sym-1560359"></a>

## FLayoutExtender::FindTabExtensions

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 69 · function

```
void FLayoutExtender::FindTabExtensions(FTabId TabId,ELayoutExtensionPosition Position,TArray<FTabManager::FTab,AllocatorType> & OutValues) const
```

AST · строки 69–83

```
71 Вызывает OutValues.Reset()
73 Объявляет — TArray<FExtendedTab, TInlineAllocator<2>> Extensions;
74 Вызывает TabExtensions.MultiFind(TabId, Extensions, true)
76 Перебор — for (FExtendedTab& Extension : Extensions)
78   Если (Extension.Position == Position)
80     Вызывает OutValues.Add(Extension.TabToAdd)
```

<a id="sym-1560360"></a>

## FLayoutExtender::FindStackExtensions

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 93 · function

```
void FLayoutExtender::FindStackExtensions(FName ExtensionID,ELayoutExtensionPosition Position,TArray<FTabManager::FTab,AllocatorType> & OutValues) const
```

AST · строки 93–107

```
95 Вызывает OutValues.Reset()
97 Объявляет — TArray<FExtendedTab, TInlineAllocator<2>> Extensions;
98 Вызывает StackExtensions.MultiFind(ExtensionID, Extensions, true)
100 Перебор — for (FExtendedTab& Extension : Extensions)
102   Если (Extension.Position == Position)
104     Вызывает OutValues.Add(Extension.TabToAdd)
```

<a id="sym-1560361"></a>

## FLayoutExtender::FindFirstForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 109 · function

```
FTabId FLayoutExtender::FindFirstForegroundTab(FName ExtensionID) const
```

AST · строки 109–123

```
111 Объявляет — TArray<FExtendedTab, TInlineAllocator<2>> Extensions;
112 Вызывает StackExtensions.MultiFind(ExtensionID, Extensions, true)
114 Перебор — for (FExtendedTab& Extension : Extensions)
116   Если (Extension.bShouldBeForegrounded)
118     Возвращает Extension.TabToAdd.TabId
122 Возвращает FTabId()
```

<a id="sym-1560362"></a>

## FLayoutExtender::ExtendAreaRecursive

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 128 · prototype

```
void FLayoutExtender::ExtendAreaRecursive(const TSharedRef<FTabManager::FArea> & Area) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554975)

Комментарий исходника

```
Recursively extend the specified area
```

<a id="sym-1560363"></a>

## FLayoutExtender::FExtendedTab::FExtendedTab

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 135 · function

```
FLayoutExtender::FExtendedTab::FExtendedTab(ELayoutExtensionPosition InPosition,const FTabManager::FTab & InTabToAdd,bool bInShouldBeForegrounded=false)
```

AST · строки 135–137

```
136 Инициализирует — : Position(InPosition), TabToAdd(InTabToAdd), bShouldBeForegrounded(bInShouldBeForegrounded)
137 Пустое тело функции.
```

<a id="sym-1560364"></a>

## FLayoutExtender::FExtendedArea::FExtendedArea

Source/Runtime/Slate/Public/Framework/Docking/LayoutExtender.h, строка 150 · function

```
FLayoutExtender::FExtendedArea::FExtendedArea(const FAreaExtension & InExtensionCallback)
```

AST · строки 150–152

```
151 Инициализирует — : ExtensionCallback(InExtensionCallback)
152 Пустое тело функции.
```

<a id="sym-1560365"></a>

## FLayoutSaveRestore::GetAdditionalLayoutConfigIni

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 11 · prototype

```
const FString & FLayoutSaveRestore::GetAdditionalLayoutConfigIni()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554983)

Комментарий исходника

```
Gets the ini section label for the additional layout configs
```

<a id="sym-1560366"></a>

## FLayoutSaveRestore::SaveToConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 19 · prototype

```
void FLayoutSaveRestore::SaveToConfig(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InLayoutToSave)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554990)

Комментарий исходника

```
Write the layout out into a named config file.

@param InConfigFileName file to be saved to.
@param InLayoutToSave the layout to save.
```

<a id="sym-1560367"></a>

## FLayoutSaveRestore::LoadFromConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 35 · prototype

```
TSharedRef<FTabManager::FLayout> FLayoutSaveRestore::LoadFromConfig(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InDefaultLayout,const EOutputCanBeNullptr InPrimaryAreaOutputCanBeNullptr=EOutputCanBeNullptr::Never)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554991)

Комментарий исходника

```
Given a named DefaultLayout, return any saved version of it from the given ini file, otherwise return the default, also default to open tabs based on bool.

@param InConfigFileName File to be used to load an existing layout.
@param InDefaultLayout The layout to be used if the file does not exist.
@param InPrimaryAreaOutputCanBeNullptr Analog to the EOutputCanBeNullptr argument of FTabManager::RestoreFrom(), but only applied to the PrimaryArea. It
specifies if the primary area can still be nullptr even if no valid tabs (or opened tabs) are found. By default, set to EOutputCanBeNullptr::Never.
@param InOutRemovedOlderLayoutVersions If this TArray is not added, default behavior. If it is added as an argument, older versions of this layout field
will be also cleaned from the layout ini file and their names returned in OutRemovedOlderLayoutVersions. To be precise, it will remove fields with a
name that contains the same characters, other than the final number(s) and dot(s). E.g., for "UnrealEd_Layout_v1.4", any layout field starting by
"UnrealEd_Layout_v" with some numbers and/or dots after the final "v".

@return Loaded layout or the default.
```

<a id="sym-1560368"></a>

## FLayoutSaveRestore::LoadFromConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 37 · prototype

```
TSharedRef<FTabManager::FLayout> FLayoutSaveRestore::LoadFromConfig(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InDefaultLayout,const EOutputCanBeNullptr InPrimaryAreaOutputCanBeNullptr,TArray<FString> & OutRemovedOlderLayoutVersions)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554992)

<a id="sym-1560369"></a>

## FLayoutSaveRestore::SaveSectionToConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 49 · prototype

```
void FLayoutSaveRestore::SaveSectionToConfig(const FString & InConfigFileName,const FString & InSectionName,const FString & InSectionValue)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554995)

Комментарий исходника

```
Write the desired value into the desired section of a named config file.
This function should only be used to save localization names (e.g., LayoutName, LayoutDescription).
For saving the FTabManager::FLayout, check SaveToConfig.

@param InConfigFileName file to be saved to.
@param InSectionName the section name where to save the value.
@param InSectionValue the value to save.
```

<a id="sym-1560370"></a>

## FLayoutSaveRestore::SaveSectionToConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 52 · prototype

```
void FLayoutSaveRestore::SaveSectionToConfig(const FString & InConfigFileName,const FString & InSectionName,const FText & InSectionValue)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554994)

<a id="sym-1560371"></a>

## FLayoutSaveRestore::LoadSectionFromConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 65 · prototype

```
FText FLayoutSaveRestore::LoadSectionFromConfig(const FString & InConfigFileName,const FString & InSectionName,const bool bIsOptional=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554996)

Комментарий исходника

```
Read the desired FText value from the desired section of a named config file.
This function should only be used to load localization names (e.g., LayoutName, LayoutDescription).
For loading the FTabManager::FLayout, check SaveToConfig.

@param InConfigFileName file to be used to load an existing layout.
@param InSectionName the name of the section to be read.
@param bIsOptional if false, an error may be output if the section doesn't exist.

@return Loaded FText associated for that section.
```

<a id="sym-1560372"></a>

## FLayoutSaveRestore::MigrateConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 73 · prototype

```
void FLayoutSaveRestore::MigrateConfig(const FString & OldConfigFileName,const FString & NewConfigFileName)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554998)

Комментарий исходника

```
Migrates the layout configuration from one config file to another.

@param OldConfigFileName The name of the old configuration file.
@param NewConfigFileName The name of the new configuration file.
```

<a id="sym-1560373"></a>

## FLayoutSaveRestore::DuplicateConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 80 · prototype

```
bool FLayoutSaveRestore::DuplicateConfig(const FString & SourceConfigFileName,const FString & TargetConfigFileName)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554997)

Комментарий исходника

```
Duplicate the layout config from one file to another.
@param SourceConfigFileName The name of the source configuration file.
@param TargetConfigFileName The name of the target configuration file.
```

<a id="sym-1560374"></a>

## FLayoutSaveRestore::IsValidConfig

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 88 · prototype

```
bool FLayoutSaveRestore::IsValidConfig(const FString & InConfigFileName,bool bAllowFallback=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554999)

Комментарий исходника

```
It checks whether a file is a valid layout config file.
@param InConfigFileName file to be read.
@param bAllowFallback Whether a config should be considered valid if EditorLayoutsSectionName is missing but DefaultEditorLayoutsSectionName is found
@return Whether the file is a valid layout config file.
```

<a id="sym-1560375"></a>

## FLayoutSaveRestore::LoadFromConfigPrivate

Source/Runtime/Slate/Public/Framework/Docking/LayoutService.h, строка 99 · prototype

```
TSharedRef<FTabManager::FLayout> FLayoutSaveRestore::LoadFromConfigPrivate(const FString & InConfigFileName,const TSharedRef<FTabManager::FLayout> & InDefaultLayout,const EOutputCanBeNullptr InPrimaryAreaOutputCanBeNullptr,const bool bInRemoveOlderLayoutVersions,TArray<FString> & OutRemovedOlderLayoutVersions)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554993)

Комментарий исходника

```
Auxiliary function for both public versions of LoadFromConfig

@param bInRemoveOlderLayoutVersions If true, it will be equivalent to use the public LoadFromConfig() with
"TArray<FString>& OutRemovedOlderLayoutVersions". If false, it won't search nor remove old versions (i.e.,
public LoadFromConfig() without the final TArray argument).
```

<a id="sym-1560376"></a>

## SDockingNode::FOverlayManagement::FOverlayManagement

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 49 · function

```
SDockingNode::FOverlayManagement::FOverlayManagement()
```

AST · строки 49–52

```
50 Инициализирует — : bShowingCross(false)
51 Пустое тело функции.
```

<a id="sym-1560377"></a>

## SDockingNode::GetNodeType

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 62 · prototype

```
Type SDockingNode::GetNodeType() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560378"></a>

## SDockingNode::SetParentNode

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 70 · function

```
void SDockingNode::SetParentNode(TSharedRef<SDockingSplitter> InParent)
```

Выполняет присваивание ParentNodePtr из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в ParentNodePtr значение InParent
```

<a id="sym-1560379"></a>

## SDockingNode::GetDockArea

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 89 · prototype

```
TSharedPtr<SDockingArea> SDockingNode::GetDockArea()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555119)

Комментарий исходника

```
Gets the dock area that this resides in
```

<a id="sym-1560380"></a>

## SDockingNode::GetDockArea

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 90 · prototype

```
TSharedPtr<const SDockingArea> SDockingNode::GetDockArea() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555120)

<a id="sym-1560381"></a>

## SDockingNode::GetAllChildTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 93 · function

```
TArray<TSharedRef<SDockTab>> SDockingNode::GetAllChildTabs() const
```

AST · строки 93–93

```
93 Возвращает TArray< TSharedRef<SDockTab> >()
```

<a id="sym-1560382"></a>

## SDockingNode::GetNumTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 96 · function

```
int32 SDockingNode::GetNumTabs() const
```

AST · строки 96–96

```
96 Возвращает 0
```

<a id="sym-1560383"></a>

## SDockingNode::OnUserAttemptingDock

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 106 · prototype

```
FReply SDockingNode::OnUserAttemptingDock(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555121)

Комментарий исходника

```
Attempt to dock the TabWidget from the DragDropEvent next to this node.

@param Direction       Where relative to this direction to dock the node: e.g. to the right
@param DragDropEvent   DragAndDrop event that potentially carries

@return An FReply::Handled() if we successfully docked the content; FReply::Unhandled() otherwise.
```

<a id="sym-1560384"></a>

## SDockingNode::GetSizeRule

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 109 · function

```
SSplitter::ESizeRule SDockingNode::GetSizeRule() const
```

AST · строки 109–109

```
109 Возвращает SSplitter::FractionOfParent
```

<a id="sym-1560385"></a>

## SDockingNode::GetNodeMinSize

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 112 · function

```
float SDockingNode::GetNodeMinSize() const
```

AST · строки 112–112

```
112 Возвращает 0.f
```

<a id="sym-1560386"></a>

## SDockingNode::GetSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 115 · prototype

```
float SDockingNode::GetSizeCoefficient() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555122)

Комментарий исходника

```
@return the numerator for the fraction of available space that this dock node should occupy.
```

<a id="sym-1560387"></a>

## SDockingNode::SetSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 118 · prototype

```
void SDockingNode::SetSizeCoefficient(float InSizeCoefficient)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555123)

Комментарий исходника

```
Set the coefficient size
```

<a id="sym-1560388"></a>

## SDockingNode::GatherPersistentLayout

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 129 · prototype

```
TSharedPtr<FTabManager::FLayoutNode> SDockingNode::GatherPersistentLayout() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560389"></a>

## SDockingNode::CleanUpNodes

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 137 · function

```
SDockingNode::ECleanupRetVal SDockingNode::CleanUpNodes()
```

AST · строки 137–137

```
137 Возвращает NoTabsUnderNode
```

<a id="sym-1560390"></a>

## SDockingNode::SDockingNode

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 141 · prototype

```
SDockingNode::SDockingNode()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555125)

<a id="sym-1560391"></a>

## SDockingNode::OnLiveTabAdded

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 144 · prototype

```
void SDockingNode::OnLiveTabAdded()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555124)

Комментарий исходника

```
A live tab was added to this node or one of its descendants
```

<a id="sym-1560392"></a>

## SDockingNode::OnResized

Source/Runtime/Slate/Public/Framework/Docking/SDockingNode.h, строка 146 · function

```
void SDockingNode::OnResized()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1560393"></a>

## FDockingStackOptionalContent::FDockingStackOptionalContent

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 27 · function

```
FDockingStackOptionalContent::FDockingStackOptionalContent()
```

AST · строки 27–31

```
28 Инициализирует — : ContentLeft(SNullWidget::NullWidget) , ContentRight(SNullWidget::NullWidget) , TitleBarContentRight(SNullWidget::NullWidget)
31 Пустое тело функции.
```

<a id="sym-1560394"></a>

## SDockingTabStack::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 52 · function

```
SDockingTabStack::SLATE_BEGIN_ARGS(SDockingTabStack)
```

AST · строки 52–53

```
53 Инициализирует — : _IsDocumentArea(false)
53 Пустое тело функции.
```

<a id="sym-1560395"></a>

## SDockingTabStack::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 54 · function

```
SDockingTabStack::SLATE_ARGUMENT(bool,IsDocumentArea)
```

Границы Ctags · строки 54–60

```
59 Возвращает SDockingNode::DockTabStack
```

<a id="sym-1560396"></a>

## SDockingTabStack::GetNodeMinSize

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 62 · function

```
float SDockingTabStack::GetNodeMinSize() const
```

AST · строки 62–62

```
62 Возвращает NodeMinSize
```

<a id="sym-1560397"></a>

## SDockingTabStack::SetNodeMinSize

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 63 · function

```
void SDockingTabStack::SetNodeMinSize(float InMinSize)
```

Выполняет присваивание NodeMinSize из InMinSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в NodeMinSize значение InMinSize
```

<a id="sym-1560398"></a>

## SDockingTabStack::OnLastTabRemoved

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 65 · prototype

```
void SDockingTabStack::OnLastTabRemoved()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555179)

<a id="sym-1560399"></a>

## SDockingTabStack::OnTabClosed

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 67 · prototype

```
void SDockingTabStack::OnTabClosed(const TSharedRef<SDockTab> & ClosedTab,SDockingNode::ELayoutModification RemovalMethod)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555180)

<a id="sym-1560400"></a>

## SDockingTabStack::OnTabRemoved

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 69 · prototype

```
void SDockingTabStack::OnTabRemoved(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555181)

<a id="sym-1560401"></a>

## SDockingTabStack::Construct

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 71 · prototype

```
void SDockingTabStack::Construct(const FArguments & InArgs,const TSharedRef<FTabManager::FStack> & PersistentNode)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555178)

<a id="sym-1560402"></a>

## SDockingTabStack::OpenTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 75 · prototype

```
void SDockingTabStack::OpenTab(const TSharedRef<SDockTab> & InTab,int32 InsertAtLocation=INDEX_NONE,bool bKeepInactive=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555182)

<a id="sym-1560403"></a>

## SDockingTabStack::AddTabWidget

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 77 · prototype

```
void SDockingTabStack::AddTabWidget(const TSharedRef<SDockTab> & InTab,int32 AtLocation=INDEX_NONE,bool bKeepInactive=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555184)

<a id="sym-1560404"></a>

## SDockingTabStack::AddSidebarTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 79 · prototype

```
void SDockingTabStack::AddSidebarTab(const TSharedRef<SDockTab> & InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555185)

<a id="sym-1560405"></a>

## SDockingTabStack::GetTabSidebarSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 81 · prototype

```
float SDockingTabStack::GetTabSidebarSizeCoefficient(const TSharedRef<SDockTab> & InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555186)

<a id="sym-1560406"></a>

## SDockingTabStack::SetTabSidebarSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 82 · prototype

```
void SDockingTabStack::SetTabSidebarSizeCoefficient(const TSharedRef<SDockTab> & InTab,float InSizeCoefficient)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555187)

<a id="sym-1560407"></a>

## SDockingTabStack::IsTabPinnedInSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 84 · prototype

```
bool SDockingTabStack::IsTabPinnedInSidebar(const TSharedRef<SDockTab> & InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555188)

<a id="sym-1560408"></a>

## SDockingTabStack::SetTabPinnedInSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 85 · prototype

```
void SDockingTabStack::SetTabPinnedInSidebar(const TSharedRef<SDockTab> & InTab,bool bPinnedInSidebar)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555189)

<a id="sym-1560409"></a>

## SDockingTabStack::IsTabLocked

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 87 · prototype

```
bool SDockingTabStack::IsTabLocked(const TSharedRef<const SDockTab> & InTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555190)

<a id="sym-1560410"></a>

## SDockingTabStack::SetTabLocked

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 88 · prototype

```
void SDockingTabStack::SetTabLocked(const TSharedRef<const SDockTab> & InTab,TOptional<bool> bInLocked)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555191)

<a id="sym-1560411"></a>

## SDockingTabStack::CanMoveTabToSideBar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 91 · prototype

```
bool SDockingTabStack::CanMoveTabToSideBar(TSharedRef<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555247)

Комментарий исходника

```
@return true if the specified tab can be moved to a sidebar
```

<a id="sym-1560412"></a>

## SDockingTabStack::MoveTabToSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 94 · prototype

```
void SDockingTabStack::MoveTabToSidebar(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555234)

Комментарий исходника

```
Moves a specific tab from this stack into a sidebar
```

<a id="sym-1560413"></a>

## SDockingTabStack::RestoreTabFromSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 97 · prototype

```
void SDockingTabStack::RestoreTabFromSidebar(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555235)

Комментарий исходника

```
Restores a specific tab from this stack to its original position
```

<a id="sym-1560414"></a>

## SDockingTabStack::GetTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 100 · prototype

```
const TSlotlessChildren<SDockTab> & SDockingTabStack::GetTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555192)

Комментарий исходника

```
@return All child tabs in this node
```

<a id="sym-1560415"></a>

## SDockingTabStack::HasTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 102 · prototype

```
bool SDockingTabStack::HasTab(const struct FTabMatcher & TabMatcher) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555194)

<a id="sym-1560416"></a>

## SDockingTabStack::GetTabStackGeometry

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 105 · prototype

```
FGeometry SDockingTabStack::GetTabStackGeometry() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555195)

Комментарий исходника

```
@return the last known geometry of this TabStack
```

<a id="sym-1560417"></a>

## SDockingTabStack::RemoveClosedTabsWithName

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 107 · prototype

```
void SDockingTabStack::RemoveClosedTabsWithName(FName InName)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555196)

<a id="sym-1560418"></a>

## SDockingTabStack::IsShowingLiveTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 109 · prototype

```
bool SDockingTabStack::IsShowingLiveTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555197)

<a id="sym-1560419"></a>

## SDockingTabStack::BringToFront

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 111 · prototype

```
void SDockingTabStack::BringToFront(const TSharedRef<SDockTab> & TabToBringToFront)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555198)

<a id="sym-1560420"></a>

## SDockingTabStack::SetNodeContent

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 114 · prototype

```
void SDockingTabStack::SetNodeContent(const TSharedRef<SWidget> & InContent,const FDockingStackOptionalContent & OptionalContent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555199)

Комментарий исходника

```
Set the content that the DockNode is presenting.
```

<a id="sym-1560421"></a>

## SDockingTabStack::OnUserAttemptingDock

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 116 · prototype

```
FReply SDockingTabStack::OnUserAttemptingDock(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555207)

<a id="sym-1560422"></a>

## SDockingTabStack::GetAllChildTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 119 · prototype

```
TArray<TSharedRef<SDockTab>> SDockingTabStack::GetAllChildTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555208)

Комментарий исходника

```
Recursively searches through all children looking for child tabs
```

<a id="sym-1560423"></a>

## SDockingTabStack::GetNumTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 122 · prototype

```
int32 SDockingTabStack::GetNumTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555193)

Комментарий исходника

```
Gets the number of tabs in all children recursively
```

<a id="sym-1560424"></a>

## SDockingTabStack::GetSizeRule

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 124 · prototype

```
SSplitter::ESizeRule SDockingTabStack::GetSizeRule() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555250)

<a id="sym-1560425"></a>

## SDockingTabStack::CanHideTabWell

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 131 · prototype

```
bool SDockingTabStack::CanHideTabWell() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555237)

Комментарий исходника

```
Returns a bool indicating whether or not a tab is in a state where it can be hidden. A tab typically shouldn't
be hidden in certain conditions like if there is more than one tab in the well, or if it's in a floating window.

@return returns true if the tab can be hidden, else it returns false
```

<a id="sym-1560426"></a>

## SDockingTabStack::SetTabWellHidden

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 139 · prototype

```
void SDockingTabStack::SetTabWellHidden(bool bShouldHideTabWell)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555252)

Комментарий исходника

```
Sets the tab well to hidden/not hidden. 

@param bShouldHideTabWell the bool that defines whether or not the tab well should be hidden
```

<a id="sym-1560427"></a>

## SDockingTabStack::IsTabWellHidden

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 140 · prototype

```
bool SDockingTabStack::IsTabWellHidden() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555253)

<a id="sym-1560428"></a>

## SDockingTabStack::GatherPersistentLayout

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 142 · prototype

```
TSharedPtr<FTabManager::FLayoutNode> SDockingTabStack::GatherPersistentLayout() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555220)

<a id="sym-1560429"></a>

## SDockingTabStack::GetSelectedTabFromWell

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 144 · prototype

```
TSharedPtr<SDockTab> SDockingTabStack::GetSelectedTabFromWell()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555249)

<a id="sym-1560430"></a>

## SDockingTabStack::ClearReservedSpace

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 157 · prototype

```
void SDockingTabStack::ClearReservedSpace()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555221)

Комментарий исходника

```
Remove all the space that might have been reserved for
various window chrome elements (app icons, minimize, close, etc.)
```

<a id="sym-1560431"></a>

## SDockingTabStack::ReserveSpaceForWindowChrome

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 162 · prototype

```
void SDockingTabStack::ReserveSpaceForWindowChrome(EChromeElement Element,bool bIncludePaddingForMenuBar,bool bOnlyMinorTabs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555222)

Комментарий исходника

```
Add some extra padding so that the corresponding window chrome element
does not overlap our tabs.
```

<a id="sym-1560432"></a>

## SDockingTabStack::OnDragOver

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 165 · prototype

```
FReply SDockingTabStack::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555200)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1560433"></a>

## SDockingTabStack::OnDragLeave

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 166 · prototype

```
void SDockingTabStack::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555201)

<a id="sym-1560434"></a>

## SDockingTabStack::OnDrop

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 167 · prototype

```
FReply SDockingTabStack::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555202)

<a id="sym-1560435"></a>

## SDockingTabStack::OnFocusChanging

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 168 · prototype

```
void SDockingTabStack::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555203)

<a id="sym-1560436"></a>

## SDockingTabStack::OnMouseButtonDown

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 169 · prototype

```
FReply SDockingTabStack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555204)

<a id="sym-1560437"></a>

## SDockingTabStack::OnKeyDown

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 170 · prototype

```
FReply SDockingTabStack::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555205)

<a id="sym-1560438"></a>

## SDockingTabStack::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 171 · function

```
bool SDockingTabStack::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-1560439"></a>

## SDockingTabStack::ShowContextMenu

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 175 · prototype

```
void SDockingTabStack::ShowContextMenu(const TSharedRef<SDockTab> & InContextTab,const FWidgetPath & InWidgetPath)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555206)

Комментарий исходника

```
Create and show context menu for a specific tab
```

<a id="sym-1560440"></a>

## SDockingTabStack::GetWindowZoneOverride

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 179 · function

```
EWindowZone::Type SDockingTabStack::GetWindowZoneOverride() const
```

AST · строки 179–183

```
182 Возвращает EWindowZone::TitleBar
```

<a id="sym-1560441"></a>

## SDockingTabStack::CloseForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 185 · prototype

```
void SDockingTabStack::CloseForegroundTab()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555209)

<a id="sym-1560442"></a>

## SDockingTabStack::CloseTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 187 · prototype

```
void SDockingTabStack::CloseTab(TSharedPtr<SDockTab> InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555210)

<a id="sym-1560443"></a>

## SDockingTabStack::CloseTabsInDirectionFromForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 202 · prototype

```
void SDockingTabStack::CloseTabsInDirectionFromForegroundTab(ETabsToClose TabsToClose,ECloseTabsDirection Direction)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555211)

<a id="sym-1560444"></a>

## SDockingTabStack::CloseTabsInDirectionFromTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 204 · prototype

```
void SDockingTabStack::CloseTabsInDirectionFromTab(TSharedPtr<SDockTab> InTab,ETabsToClose InTabsToClose,ECloseTabsDirection InDirection)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555212)

<a id="sym-1560445"></a>

## SDockingTabStack::CloseAllButForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 211 · prototype

```
void SDockingTabStack::CloseAllButForegroundTab(ETabsToClose TabsToClose)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555213)

Комментарий исходника

```
Close all the background tabs.

@param  TabsToClose   Close just document tabs or both document and tool tabs.
```

<a id="sym-1560446"></a>

## SDockingTabStack::CloseAllButTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 213 · prototype

```
void SDockingTabStack::CloseAllButTab(TSharedPtr<SDockTab> InTab,ETabsToClose InTabsToClose)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555214)

<a id="sym-1560447"></a>

## SDockingTabStack::TabWellRightClicked

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 215 · prototype

```
FReply SDockingTabStack::TabWellRightClicked(const FGeometry & TabWellGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555215)

<a id="sym-1560448"></a>

## SDockingTabStack::CleanUpNodes

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 217 · prototype

```
SDockingNode::ECleanupRetVal SDockingTabStack::CleanUpNodes()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555216)

<a id="sym-1560449"></a>

## SDockingTabStack::OpenPersistentTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 219 · prototype

```
int32 SDockingTabStack::OpenPersistentTab(const FTabId & TabId,int32 OpenLocationAmongActiveTabs=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555258)

<a id="sym-1560450"></a>

## SDockingTabStack::ClosePersistentTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 221 · prototype

```
int32 SDockingTabStack::ClosePersistentTab(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555259)

<a id="sym-1560451"></a>

## SDockingTabStack::RemovePersistentTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 223 · prototype

```
void SDockingTabStack::RemovePersistentTab(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555260)

<a id="sym-1560452"></a>

## SDockingTabStack::SetParentNode

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 226 · prototype

```
void SDockingTabStack::SetParentNode(TSharedRef<class SDockingSplitter> InParent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555224)

Комментарий исходника

```
Overridden from SDockingNode
```

<a id="sym-1560453"></a>

## SDockingTabStack::IsContentEnabled

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 229 · prototype

```
bool SDockingTabStack::IsContentEnabled() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555225)

Комментарий исходника

```
@return false if the content is disabled (non-interactable)
```

<a id="sym-1560454"></a>

## SDockingTabStack::CreateNewTabStackBySplitting

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 247 · prototype

```
TSharedRef<SDockingTabStack> SDockingTabStack::CreateNewTabStackBySplitting(const SDockingNode::RelativeDirection Direction)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555223)

Комментарий исходника

```
Creates a SDockingTabStack by adding a new split to this stack's parent splitter and attaching the new SDockingTabStack.

@param	Direction	The relative direction to split the parent splitter

@return	The newly created empty SDockingTabStack, ready for a tab to be added to it
```

<a id="sym-1560455"></a>

## SDockingTabStack::GetContentAreaBrush

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 250 · prototype

```
const FSlateBrush * SDockingTabStack::GetContentAreaBrush() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555226)

Комментарий исходника

```
What should the content area look like for the current tab?
```

<a id="sym-1560456"></a>

## SDockingTabStack::GetContentPadding

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 253 · prototype

```
FMargin SDockingTabStack::GetContentPadding() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555227)

Комментарий исходника

```
How much padding to show around the content currently being presented
```

<a id="sym-1560457"></a>

## SDockingTabStack::GetTabWellBrush

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 256 · prototype

```
const FSlateBrush * SDockingTabStack::GetTabWellBrush() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555229)

Комментарий исходника

```
Depending on the tabs we put into the tab well, we want a different background brush.
```

<a id="sym-1560458"></a>

## SDockingTabStack::GetTabWellVisibility

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 259 · prototype

```
EVisibility SDockingTabStack::GetTabWellVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555228)

Комментарий исходника

```
Show the tab well?
```

<a id="sym-1560459"></a>

## SDockingTabStack::GetUnhideButtonVisibility

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 262 · prototype

```
EVisibility SDockingTabStack::GetUnhideButtonVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555230)

Комментарий исходника

```
Show the stuff needed to unhide the tab well?
```

<a id="sym-1560460"></a>

## SDockingTabStack::ToggleTabWellVisibility

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 265 · prototype

```
void SDockingTabStack::ToggleTabWellVisibility()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555231)

Комментарий исходника

```
Show/Hide the tab well; do it smoothly with an animation
```

<a id="sym-1560461"></a>

## SDockingTabStack::MoveForegroundTabToSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 268 · prototype

```
void SDockingTabStack::MoveForegroundTabToSidebar()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555232)

Комментарий исходника

```
Moves the foreground tab to a sidebar
```

<a id="sym-1560462"></a>

## SDockingTabStack::MoveTabToSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 271 · prototype

```
void SDockingTabStack::MoveTabToSidebar(TSharedPtr<SDockTab> InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555233)

Комментарий исходника

```
Moves the foreground tab to a sidebar
```

<a id="sym-1560463"></a>

## SDockingTabStack::UnhideTabWell

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 274 · prototype

```
FReply SDockingTabStack::UnhideTabWell()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555236)

Комментарий исходника

```
Unhides the tab well, revealing all tab headers
```

<a id="sym-1560464"></a>

## SDockingTabStack::CanCloseForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 277 · prototype

```
bool SDockingTabStack::CanCloseForegroundTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555238)

Комментарий исходника

```
Only allow closing the tab well when the tab allows it.
```

<a id="sym-1560465"></a>

## SDockingTabStack::CanCloseTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 279 · prototype

```
bool SDockingTabStack::CanCloseTab(TSharedPtr<SDockTab> InTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555239)

<a id="sym-1560466"></a>

## SDockingTabStack::GetIncrementFromCloseTabsDirection

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 281 · prototype

```
int32 SDockingTabStack::GetIncrementFromCloseTabsDirection(ECloseTabsDirection)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555240)

<a id="sym-1560467"></a>

## SDockingTabStack::CanCloseTabsInDirectionOfForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 284 · prototype

```
bool SDockingTabStack::CanCloseTabsInDirectionOfForegroundTab(ECloseTabsDirection Direction) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555241)

Комментарий исходника

```
Only allow closing tabs to the right when there is more than one tab open, the tab is of type Document or Major, and the tab is not furthest to the right.
```

<a id="sym-1560468"></a>

## SDockingTabStack::CanCloseTabsInDirectionOfTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 286 · prototype

```
bool SDockingTabStack::CanCloseTabsInDirectionOfTab(TSharedPtr<SDockTab> InTab,ECloseTabsDirection InDirection) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555242)

<a id="sym-1560469"></a>

## SDockingTabStack::CanCloseAllButForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 289 · prototype

```
bool SDockingTabStack::CanCloseAllButForegroundTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555243)

Комментарий исходника

```
Only allow closing all other tabs when there are more then one tab open and the tab is of type Document or Major.
```

<a id="sym-1560470"></a>

## SDockingTabStack::CanCloseAllButTab

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 291 · prototype

```
bool SDockingTabStack::CanCloseAllButTab(TSharedPtr<SDockTab> InTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555244)

<a id="sym-1560471"></a>

## SDockingTabStack::CanMoveForegroundTabToSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 294 · prototype

```
bool SDockingTabStack::CanMoveForegroundTabToSidebar() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555245)

Комментарий исходника

```
@return true if the foreground tab can be moved to a sidebar
```

<a id="sym-1560472"></a>

## SDockingTabStack::CanMoveTabToSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 297 · prototype

```
bool SDockingTabStack::CanMoveTabToSidebar(TSharedPtr<SDockTab> InTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555246)

Комментарий исходника

```
@return true if the tab can be moved to a sidebar
```

<a id="sym-1560473"></a>

## SDockingTabStack::IsTabAllowedInSidebar

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 300 · prototype

```
bool SDockingTabStack::IsTabAllowedInSidebar(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555248)

Комментарий исходника

```
@return true if the specified tab can be moved to a sidebar
```

<a id="sym-1560474"></a>

## SDockingTabStack::MakeContextMenu

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 316 · prototype

```
TSharedRef<SWidget> SDockingTabStack::MakeContextMenu(const TSharedPtr<SDockTab> & InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555217)

<a id="sym-1560475"></a>

## SDockingTabStack::ShowCross

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 319 · prototype

```
void SDockingTabStack::ShowCross()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555218)

Комментарий исходника

```
Show the docking cross
```

<a id="sym-1560476"></a>

## SDockingTabStack::HideCross

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 322 · prototype

```
void SDockingTabStack::HideCross()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555219)

Комментарий исходника

```
Hide the docking cross
```

<a id="sym-1560477"></a>

## SDockingTabStack::GetTabWellScale

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 331 · prototype

```
FVector2D SDockingTabStack::GetTabWellScale() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555254)

Комментарий исходника

```
Grabs the scaling factor for the tab well size from the tab well animation.
```

<a id="sym-1560478"></a>

## SDockingTabStack::GetUnhideTabWellButtonScale

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 334 · prototype

```
FVector2D SDockingTabStack::GetUnhideTabWellButtonScale() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555255)

Комментарий исходника

```
Get the scale for the button that unhides the tab well
```

<a id="sym-1560479"></a>

## SDockingTabStack::GetUnhideTabWellButtonOpacity

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 336 · prototype

```
FSlateColor SDockingTabStack::GetUnhideTabWellButtonOpacity() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555256)

Комментарий исходника

```
Get the opacity for the button that unhides the tab well
```

<a id="sym-1560480"></a>

## SDockingTabStack::GetTabStackBorderImage

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 339 · prototype

```
const FSlateBrush * SDockingTabStack::GetTabStackBorderImage() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555257)

Комментарий исходника

```
Gets the background behind the tab stack
```

<a id="sym-1560481"></a>

## SDockingTabStack::GetMaximizeSpacerVisibility

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 344 · prototype

```
EVisibility SDockingTabStack::GetMaximizeSpacerVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555261)

Комментарий исходника

```
Visibility of TitleBar spacer based on maximize/restore status of the window.
* This gives us a little more space to grab the title bar when the window is not maximized
```

<a id="sym-1560482"></a>

## SDockingTabStack::BindTabCommands

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 347 · prototype

```
void SDockingTabStack::BindTabCommands()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555263)

Комментарий исходника

```
Bind tab commands into the ActionList
```

<a id="sym-1560483"></a>

## SDockingTabStack::ExecuteCloseMajorTabCommand

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 350 · prototype

```
void SDockingTabStack::ExecuteCloseMajorTabCommand()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555264)

Комментарий исходника

```
Attempts to close the foreground tab when the CloseMajorTab command is executed
```

<a id="sym-1560484"></a>

## SDockingTabStack::CanExecuteCloseMajorTabCommand

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 353 · prototype

```
bool SDockingTabStack::CanExecuteCloseMajorTabCommand()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555265)

Комментарий исходника

```
Attempts to find the foreground tab that can be closed by the CloseMajorTab command
```

<a id="sym-1560485"></a>

## SDockingTabStack::ExecuteCloseMinorTabCommand

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 356 · prototype

```
void SDockingTabStack::ExecuteCloseMinorTabCommand()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555266)

Комментарий исходника

```
Attempts to close the active tab when the CloseMinorTab command is executed
```

<a id="sym-1560486"></a>

## SDockingTabStack::CanExecuteCloseMinorTabCommand

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 359 · prototype

```
bool SDockingTabStack::CanExecuteCloseMinorTabCommand()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555267)

Комментарий исходника

```
Attempts to find the active tab that can be closed by the CloseMinorTab command
```

<a id="sym-1560487"></a>

## SDockingTabStack::ExecuteCloseFocusedTabCommand

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 362 · prototype

```
void SDockingTabStack::ExecuteCloseFocusedTabCommand()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555268)

Комментарий исходника

```
Attempts to close the focused tab when the CloseFocusedTab command is executed
```

<a id="sym-1560488"></a>

## SDockingTabStack::CanExecuteCloseFocusedTabCommand

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 365 · prototype

```
bool SDockingTabStack::CanExecuteCloseFocusedTabCommand()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555269)

Комментарий исходника

```
Attempts to find the active tab that can be closed by the CloseFocusedTab command
```

<a id="sym-1560489"></a>

## SDockingTabStack::OnResized

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 368 · prototype

```
void SDockingTabStack::OnResized()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555270)

Комментарий исходника

```
Called when this stack is resized.
```

<a id="sym-1560490"></a>

## SDockingTabStack::ShowPersistentTabs

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 371 · prototype

```
FString SDockingTabStack::ShowPersistentTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555262)

<a id="sym-1560491"></a>

## FTabMatcher::FTabMatcher

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 384 · function

```
FTabMatcher::FTabMatcher(const FTabId & InTabId,ETabState::Type InTabState=static_cast<ETabState::Type> (ETabState::ClosedTab|ETabState::OpenedTab|ETabState::SidebarTab),const bool InTreatIndexNoneAsWildcard=true)
```

AST · строки 384–389

```
385 Инициализирует — : TabIdToMatch( InTabId ) , RequiredTabState( InTabState ) , TreatIndexNoneAsWildcard( InTreatIndexNoneAsWildcard )
388 Пустое тело функции.
```

<a id="sym-1560492"></a>

## FTabMatcher::operator ()

Source/Runtime/Slate/Public/Framework/Docking/SDockingTabStack.h, строка 391 · function

```
bool FTabMatcher::operator ()(const FTabManager::FTab & Candidate) const
```

AST · строки 391–398

```
393 Возвращает ((Candidate.TabState & RequiredTabState) != 0) && (Candidate.TabId.TabType == TabIdToMatch.TabType) && // INDEX_NONE is treated as a wildcard ((TreatIndexNoneAsWildcard && TabIdToMatch.InstanceId == INDEX_NONE) || TabIdToMatch.InstanceId == Candidate.TabId.InstanceId)
397 Операция — ;
```

<a id="sym-1560493"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 28 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDrawerTargetSizeChanged,TSharedRef<STabDrawer>,float)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDrawerTargetSizeChanged,TSharedRef<STabDrawer>,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1560494"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 29 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDrawerFocusLost,TSharedRef<STabDrawer>)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDrawerFocusLost,TSharedRef<STabDrawer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560495"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDrawerClosed,TSharedRef<STabDrawer>)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDrawerClosed,TSharedRef<STabDrawer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560496"></a>

## STabDrawer::SLATE_DECLARE_WIDGET

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 37 · function

```
STabDrawer::SLATE_DECLARE_WIDGET(STabDrawer,SCompoundWidget)
```

Границы Ctags · строки 37–43

```
41 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
42 Записывает в _ShadowOffset значение FVector2D(8.0f, 8.0f)
```

<a id="sym-1560497"></a>

## STabDrawer::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 44 · prototype

```
STabDrawer::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1560498"></a>

## STabDrawer::Construct

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 62 · prototype

```
void STabDrawer::Construct(const FArguments & InArgs,TSharedRef<SDockTab> InTab,TWeakPtr<SWidget> InTabButton,ETabDrawerOpenDirection InOpenDirection)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555410)

<a id="sym-1560499"></a>

## STabDrawer::SetCurrentSize

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 65 · prototype

```
void STabDrawer::SetCurrentSize(float InSize)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555409)

Комментарий исходника

```
Sets the current size of the drawer, ignoring any open/close animation
```

<a id="sym-1560500"></a>

## STabDrawer::Open

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 72 · prototype

```
void STabDrawer::Open(bool bAnimateOpen=true)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555411)

Комментарий исходника

```
Opens the drawer

@param bAnimateOpen Whether to play an animation when opening the drawer, defaults to true
```

<a id="sym-1560501"></a>

## STabDrawer::Close

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 75 · prototype

```
void STabDrawer::Close()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555412)

Комментарий исходника

```
Begins an animation which closes the drawer
```

<a id="sym-1560502"></a>

## STabDrawer::IsOpen

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 78 · prototype

```
bool STabDrawer::IsOpen() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555413)

Комментарий исходника

```
@return true if the drawer is open
```

<a id="sym-1560503"></a>

## STabDrawer::IsClosing

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 81 · prototype

```
bool STabDrawer::IsClosing() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555414)

Комментарий исходника

```
@return true if the drawer is currently playing the close animation
```

<a id="sym-1560504"></a>

## STabDrawer::GetTab

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 84 · prototype

```
const TSharedRef<SDockTab> STabDrawer::GetTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555415)

Комментарий исходника

```
@return the tab whose contents is being shown in the drawer
```

<a id="sym-1560505"></a>

## STabDrawer::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 87 · prototype

```
bool STabDrawer::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555416)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1560506"></a>

## STabDrawer::ComputeDesiredSize

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 88 · prototype

```
FVector2D STabDrawer::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555417)

<a id="sym-1560507"></a>

## STabDrawer::OnArrangeChildren

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 89 · prototype

```
void STabDrawer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555418)

<a id="sym-1560508"></a>

## STabDrawer::OnMouseButtonDown

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 90 · prototype

```
FReply STabDrawer::OnMouseButtonDown(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555419)

<a id="sym-1560509"></a>

## STabDrawer::OnMouseButtonUp

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 91 · prototype

```
FReply STabDrawer::OnMouseButtonUp(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555420)

<a id="sym-1560510"></a>

## STabDrawer::OnMouseMove

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 92 · prototype

```
FReply STabDrawer::OnMouseMove(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555421)

<a id="sym-1560511"></a>

## STabDrawer::OnMouseLeave

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 93 · prototype

```
void STabDrawer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555422)

<a id="sym-1560512"></a>

## STabDrawer::OnCursorQuery

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 94 · prototype

```
FCursorReply STabDrawer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555423)

<a id="sym-1560513"></a>

## STabDrawer::OnPaint

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 95 · prototype

```
int32 STabDrawer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555424)

<a id="sym-1560514"></a>

## STabDrawer::GetRenderTransformedGeometry

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 98 · prototype

```
FGeometry STabDrawer::GetRenderTransformedGeometry(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555425)

<a id="sym-1560515"></a>

## STabDrawer::GetResizeHandleGeometry

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 99 · prototype

```
FGeometry STabDrawer::GetResizeHandleGeometry(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555426)

<a id="sym-1560516"></a>

## STabDrawer::UpdateAnimation

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 100 · prototype

```
EActiveTimerReturnType STabDrawer::UpdateAnimation(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555427)

<a id="sym-1560517"></a>

## STabDrawer::OnGlobalFocusChanging

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 101 · prototype

```
void STabDrawer::OnGlobalFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555429)

<a id="sym-1560518"></a>

## STabDrawer::OnActiveTabChanged

Source/Runtime/Slate/Public/Framework/Docking/STabDrawer.h, строка 102 · prototype

```
void STabDrawer::OnActiveTabChanged(TSharedPtr<SDockTab> NewlyActivated,TSharedPtr<SDockTab> PreviouslyActive)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555430)

<a id="sym-1560519"></a>

## FTabCommands::FTabCommands

Source/Runtime/Slate/Public/Framework/Docking/TabCommands.h, строка 13 · function

```
FTabCommands::FTabCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FTabCommands>(TEXT("TabCommands"), NSLOCTEXT("TabCommands", "DockingTabCommands", "Docking Tab Commands"), NAME_None, FCoreStyle::Get().GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-1560520"></a>

## FTabCommands::~FTabCommands

Source/Runtime/Slate/Public/Framework/Docking/TabCommands.h, строка 18 · prototype

```
FTabCommands::~FTabCommands()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560521"></a>

## FTabCommands::RegisterCommands

Source/Runtime/Slate/Public/Framework/Docking/TabCommands.h, строка 20 · prototype

```
void FTabCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555557)

<a id="sym-1560522"></a>

## UE::Editor::HomeScreen::IsHomeScreenEnabled

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 29 · function

```
bool UE::Editor::HomeScreen::IsHomeScreenEnabled()
```

AST · строки 29–41

```
31 Объявляет — static bool bIsHomeScreenEnabled = false;
32 Вызывает UE_CALL_ONCE([&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("HomeScreen.EnableHomeScreen"))) { (void)ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline.")); bIsHomeScreenEnabled = CVar->GetBool(); } })
40 Возвращает bIsHomeScreenEnabled
```

<a id="sym-1560523"></a>

## UE::Editor::HomeScreen::IsHomeScreenEnabled::__anon641b23e10102

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 33 · function

```
UE::Editor::HomeScreen::IsHomeScreenEnabled::__anon641b23e10102()
```

Лямбда AST · строки 33–39

```
32 Захват лямбды — [&]
34 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("HomeScreen.EnableHomeScreen")))
36   Операция — (void)ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline."))
37   Записывает в bIsHomeScreenEnabled значение CVar->GetBool()
```

<a id="sym-1560524"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActiveTabChanged,TSharedPtr<SDockTab>,TSharedPtr<SDockTab>)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveTabChanged,TSharedPtr<SDockTab>,TSharedPtr<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1560525"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 70 · prototype

```
ENUM_CLASS_FLAGS(ETabIdFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1560526"></a>

## FTabId::FTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 74 · function

```
FTabId::FTabId()
```

AST · строки 74–78

```
75 Инициализирует — : TabType(NAME_None) , InstanceId(INDEX_NONE) , Flags(ETabIdFlags::SaveLayout)
78 Пустое тело функции.
```

<a id="sym-1560527"></a>

## FTabId::FTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 80 · function

```
FTabId::FTabId(const FName InTabType,const int32 InInstanceId)
```

AST · строки 80–84

```
81 Инициализирует — : TabType(InTabType) , InstanceId(InInstanceId) , Flags(ETabIdFlags::SaveLayout)
84 Пустое тело функции.
```

<a id="sym-1560528"></a>

## FTabId::FTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 86 · function

```
FTabId::FTabId(const FName InTabType)
```

AST · строки 86–90

```
87 Инициализирует — : TabType(InTabType) , InstanceId(INDEX_NONE) , Flags(ETabIdFlags::SaveLayout)
90 Пустое тело функции.
```

<a id="sym-1560529"></a>

## FTabId::FTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 92 · function

```
FTabId::FTabId(const FName InTabType,const ETabIdFlags InFlags)
```

AST · строки 92–96

```
93 Инициализирует — : TabType(InTabType) , InstanceId(INDEX_NONE) , Flags(InFlags)
96 Пустое тело функции.
```

<a id="sym-1560530"></a>

## FTabId::IsTabPersistable

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 99 · function

```
bool FTabId::IsTabPersistable() const
```

Результат определяет оператор == для левого операнда InstanceId и правого операнда INDEX_NONE.

AST · строки 99–102

```
101 Возвращает InstanceId == INDEX_NONE
```

<a id="sym-1560531"></a>

## FTabId::operator ==

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 104 · function

```
bool FTabId::operator ==(const FTabId & Other) const
```

AST · строки 104–107

```
106 Возвращает TabType == Other.TabType && (InstanceId == INDEX_NONE || Other.InstanceId == INDEX_NONE || InstanceId == Other.InstanceId)
```

<a id="sym-1560532"></a>

## FTabId::ShouldSaveLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 109 · function

```
bool FTabId::ShouldSaveLayout() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETabIdFlags::SaveLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает EnumHasAnyFlags(Flags, ETabIdFlags::SaveLayout)
```

<a id="sym-1560533"></a>

## FTabId::ToString

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 111 · function

```
FString FTabId::ToString() const
```

Возвращает результат TabType.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–123

```
122 Возвращает TabType.ToString()
```

<a id="sym-1560534"></a>

## FTabId::ToText

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 125 · function

```
FText FTabId::ToText() const
```

AST · строки 125–134

```
127 Объявляет — FFormatNamedArguments Args;
128 Вызывает Args.Add( TEXT("TabType"), FText::FromName( TabType ) )
129 Вызывает Args.Add( TEXT("InstanceIdNumber"), FText::AsNumber( InstanceId ) )
131 Возвращает (InstanceId == INDEX_NONE) ? FText::FromName( TabType ) : FText::Format( NSLOCTEXT("TabManager", "TabIdFormat", "{TabType} : {InstanceIdNumber}"), Args )
```

<a id="sym-1560535"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 136 · function

```
uint32 GetTypeHash(const FTabId & In)
```

AST · строки 136–139

```
138 Возвращает GetTypeHash(In.TabType) ^ In.InstanceId
```

<a id="sym-1560536"></a>

## FSpawnTabArgs::FSpawnTabArgs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 152 · function

```
FSpawnTabArgs::FSpawnTabArgs(const TSharedPtr<SWindow> & InOwnerWindow,const FTabId & InTabBeingSpawenedId)
```

AST · строки 152–156

```
153 Инициализирует — : TabIdBeingSpawned(InTabBeingSpawenedId) , OwnerWindow(InOwnerWindow)
155 Пустое тело функции.
```

<a id="sym-1560537"></a>

## FSpawnTabArgs::GetOwnerWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 158 · function

```
const TSharedPtr<SWindow> & FSpawnTabArgs::GetOwnerWindow() const
```

Границы Ctags · строки 158–161

```
160 Возвращает OwnerWindow
```

<a id="sym-1560538"></a>

## FSpawnTabArgs::GetTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 163 · function

```
const FTabId & FSpawnTabArgs::GetTabId() const
```

Границы Ctags · строки 163–166

```
165 Возвращает TabIdBeingSpawned
```

<a id="sym-1560539"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 177 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SDockTab>,FOnSpawnTab,const FSpawnTabArgs &)
```

Явное объявление · строки 177–177

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SDockTab>,FOnSpawnTab,const FSpawnTabArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1560540"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 178 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FCanSpawnTab,const FSpawnTabArgs &)
```

Явное объявление · строки 178–178

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanSpawnTab,const FSpawnTabArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1560541"></a>

## FMinorTabConfig::FMinorTabConfig

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 194 · function

```
FMinorTabConfig::FMinorTabConfig()
```

AST · строки 194–196

```
195 Пустое тело функции.
```

<a id="sym-1560542"></a>

## FMinorTabConfig::FMinorTabConfig

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 198 · function

```
FMinorTabConfig::FMinorTabConfig(const FName & InTabID)
```

AST · строки 198–201

```
199 Инициализирует — : TabId(InTabID)
200 Пустое тело функции.
```

<a id="sym-1560543"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 239 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReadOnlyModeChanged,bool)
```

Явное объявление · строки 239–239

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadOnlyModeChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560544"></a>

## FTabSpawnerEntry::FTabSpawnerEntry

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 243 · function

```
FTabSpawnerEntry::FTabSpawnerEntry(const FName & InTabType,const FOnSpawnTab & InSpawnTabMethod,const FCanSpawnTab & InCanSpawnTab)
```

AST · строки 243–268

```
244 Инициализирует — : FWorkspaceItem(InTabType, FText(), FSlateIcon(), false) , TabType(InTabType) , OnSpawnTab(InSpawnTabMethod) , CanSpawnTab(InCanSpawnTab) , OnFindTabToReuse() , MenuType(ETabSpawnerMenuType::Enabled) , bAutoGenerateMenuEntry(true) , bCanSidebarTab(true) , bHiddenTabName(false) , SpawnedTabPtr() , ReadOnlyBehavior(ETabReadOnlyBehavior::Disabled)
257 Если (InTabType == FName("HomeScreen"))
259   Записывает в bHiddenTabName значение true
260   Записывает в bIsLocked значение true
264 Если (InTabType == FName("LevelEditor"))
266   Записывает в bIsLocked значение true
```

<a id="sym-1560545"></a>

## FTabSpawnerEntry::SetReadOnlyBehavior

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 270 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetReadOnlyBehavior(const ETabReadOnlyBehavior & InReadOnlyBehavior)
```

Границы Ctags · строки 270–274

```
272 Записывает в ReadOnlyBehavior значение InReadOnlyBehavior
273 Возвращает *this
```

<a id="sym-1560546"></a>

## FTabSpawnerEntry::SetIcon

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 276 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetIcon(const FSlateIcon & InIcon)
```

Границы Ctags · строки 276–280

```
278 Записывает в Icon значение InIcon
279 Возвращает *this
```

<a id="sym-1560547"></a>

## FTabSpawnerEntry::SetDisplayNameAttribute

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 282 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetDisplayNameAttribute(const TAttribute<FText> & InLegibleName)
```

Границы Ctags · строки 282–286

```
284 Записывает в DisplayNameAttribute значение InLegibleName
285 Возвращает *this
```

<a id="sym-1560548"></a>

## FTabSpawnerEntry::SetTooltipTextAttribute

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 288 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetTooltipTextAttribute(const TAttribute<FText> & InTooltipText)
```

Границы Ctags · строки 288–292

```
290 Записывает в TooltipTextAttribute значение InTooltipText
291 Возвращает *this
```

<a id="sym-1560549"></a>

## FTabSpawnerEntry::SetDisplayName

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 294 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetDisplayName(const FText & InLegibleName)
```

Границы Ctags · строки 294–298

```
296 Записывает в DisplayNameAttribute значение InLegibleName
297 Возвращает *this
```

<a id="sym-1560550"></a>

## FTabSpawnerEntry::SetTooltipText

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 300 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetTooltipText(const FText & InTooltipText)
```

Границы Ctags · строки 300–304

```
302 Записывает в TooltipTextAttribute значение InTooltipText
303 Возвращает *this
```

<a id="sym-1560551"></a>

## FTabSpawnerEntry::SetGroup

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 306 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetGroup(const TSharedRef<FWorkspaceItem> & InGroup)
```

Границы Ctags · строки 306–310

```
308 Вызывает InGroup->AddItem(SharedThis(this))
309 Возвращает *this
```

<a id="sym-1560552"></a>

## FTabSpawnerEntry::SetReuseTabMethod

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 312 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetReuseTabMethod(const FOnFindTabToReuse & InReuseTabMethod)
```

Границы Ctags · строки 312–316

```
314 Записывает в OnFindTabToReuse значение InReuseTabMethod
315 Возвращает *this
```

<a id="sym-1560553"></a>

## FTabSpawnerEntry::SetMenuType

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 318 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetMenuType(const TAttribute<ETabSpawnerMenuType::Type> & InMenuType)
```

Границы Ctags · строки 318–322

```
320 Записывает в MenuType значение InMenuType
321 Возвращает *this
```

<a id="sym-1560554"></a>

## FTabSpawnerEntry::SetAutoGenerateMenuEntry

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 324 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetAutoGenerateMenuEntry(bool bInAutoGenerateMenuEntry)
```

Границы Ctags · строки 324–328

```
326 Записывает в bAutoGenerateMenuEntry значение bInAutoGenerateMenuEntry
327 Возвращает *this
```

<a id="sym-1560555"></a>

## FTabSpawnerEntry::SetCanSidebarTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 330 · function

```
FTabSpawnerEntry & FTabSpawnerEntry::SetCanSidebarTab(bool bInCanSidebarTab)
```

Границы Ctags · строки 330–334

```
332 Записывает в bCanSidebarTab значение bInCanSidebarTab
333 Возвращает *this
```

<a id="sym-1560556"></a>

## FTabSpawnerEntry::CanSidebarTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 336 · function

```
bool FTabSpawnerEntry::CanSidebarTab() const
```

AST · строки 336–339

```
338 Возвращает bCanSidebarTab
```

<a id="sym-1560557"></a>

## FTabSpawnerEntry::IsTabLocked

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 341 · function

```
TOptional<bool> FTabSpawnerEntry::IsTabLocked() const
```

AST · строки 341–344

```
343 Возвращает bIsLocked
```

<a id="sym-1560558"></a>

## FTabSpawnerEntry::IsTabNameHidden

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 346 · function

```
bool FTabSpawnerEntry::IsTabNameHidden() const
```

AST · строки 346–349

```
348 Возвращает bHiddenTabName
```

<a id="sym-1560559"></a>

## FTabSpawnerEntry::AsSpawnerEntry

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 351 · function

```
TSharedPtr<FTabSpawnerEntry> FTabSpawnerEntry::AsSpawnerEntry()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает SharedThis(this)
```

<a id="sym-1560560"></a>

## FTabSpawnerEntry::GetTabType

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 356 · function

```
const FName FTabSpawnerEntry::GetTabType() const
```

AST · строки 356–359

```
358 Возвращает TabType
```

<a id="sym-1560561"></a>

## FTabSpawnerEntry::IsHidden

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 361 · function

```
const bool FTabSpawnerEntry::IsHidden() const
```

AST · строки 361–364

```
363 Возвращает MenuType.Get() == ETabSpawnerMenuType::Hidden
```

<a id="sym-1560562"></a>

## FTabSpawnerEntry::IsSoleTabInstanceSpawned

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 388 · function

```
FORCENOINLINE bool FTabSpawnerEntry::IsSoleTabInstanceSpawned() const
```

Возвращает результат SpawnedTabPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–392

```
391 Возвращает SpawnedTabPtr.IsValid()
```

<a id="sym-1560563"></a>

## FTabManager::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 448 · prototype

```
FTabManager::DECLARE_DELEGATE_OneParam(FOnPersistLayout,const TSharedRef<FLayout> &)
```

Явное объявление · строки 448–448

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPersistLayout,const TSharedRef<FLayout> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560564"></a>

## FTabManager::FLayoutNode::~FLayoutNode

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 456 · prototype

```
FTabManager::FLayoutNode::~FLayoutNode()
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560565"></a>

## FTabManager::FLayoutNode::AsStack

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 458 · prototype

```
TSharedPtr<FStack> FTabManager::FLayoutNode::AsStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1560566"></a>

## FTabManager::FLayoutNode::AsSplitter

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 460 · prototype

```
TSharedPtr<FSplitter> FTabManager::FLayoutNode::AsSplitter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1560567"></a>

## FTabManager::FLayoutNode::AsArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 462 · prototype

```
TSharedPtr<FArea> FTabManager::FLayoutNode::AsArea()
```

Реализация для этой записи пока не установлена.

<a id="sym-1560568"></a>

## FTabManager::FLayoutNode::GetSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 464 · function

```
float FTabManager::FLayoutNode::GetSizeCoefficient() const
```

AST · строки 464–464

```
464 Возвращает SizeCoefficient
```

<a id="sym-1560569"></a>

## FTabManager::FLayoutNode::GetMinSize

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 466 · function

```
float FTabManager::FLayoutNode::GetMinSize() const
```

AST · строки 466–466

```
466 Возвращает MinSize
```

<a id="sym-1560570"></a>

## FTabManager::FLayoutNode::FLayoutNode

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 469 · function

```
FTabManager::FLayoutNode::FLayoutNode()
```

AST · строки 469–473

```
470 Инициализирует — : SizeCoefficient(1.0f) , MinSize(0.f)
472 Пустое тело функции.
```

<a id="sym-1560571"></a>

## FTabManager::FTab::FTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 481 · function

```
FTabManager::FTab::FTab(const FTabId & InTabId,ETabState::Type InTabState)
```

AST · строки 481–490

```
482 Инициализирует — : TabId(InTabId) , TabState(InTabState) , SidebarLocation(ESidebarLocation::None) , SidebarSizeCoefficient(0.0f) , bPinnedInSidebar(false) , bIsLockedInPlace(TOptional<bool>())
489 Вызывает checkf(InTabState != ETabState::SidebarTab, TEXT("Cannot add sidebar tab without specifying sidebar location."))
```

<a id="sym-1560572"></a>

## FTabManager::FTab::FTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 492 · function

```
FTabManager::FTab::FTab(const FTabId & InTabId,ETabState::Type InTabState,ESidebarLocation InSidebarLocation,float InSidebarSizeCoefficient,bool bInPinnedInSidebar)
```

AST · строки 492–501

```
493 Инициализирует — : TabId(InTabId) , TabState(InTabState) , SidebarLocation(InSidebarLocation) , SidebarSizeCoefficient(InSidebarSizeCoefficient) , bPinnedInSidebar(bInPinnedInSidebar) , bIsLockedInPlace(TOptional<bool>())
500 Вызывает checkf(InTabState != ETabState::SidebarTab || InSidebarLocation != ESidebarLocation::None, TEXT("Cannot add sidebar tab without specifying sidebar location."))
```

<a id="sym-1560573"></a>

## FTabManager::FTab::operator ==

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 503 · function

```
bool FTabManager::FTab::operator ==(const FTab & Other) const
```

AST · строки 503–506

```
505 Возвращает this->TabId == Other.TabId && this->TabState == Other.TabState && this->SidebarLocation == Other.SidebarLocation
```

<a id="sym-1560574"></a>

## FTabManager::FStack::AddTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 523 · function

```
TSharedRef<FStack> FTabManager::FStack::AddTab(const FName TabType,ETabState::Type InTabState)
```

AST · строки 523–528

```
525 Вызывает check(InTabState != ETabState::SidebarTab)
526 Вызывает Tabs.Add(FTab( FTabId(TabType), InTabState))
527 Возвращает SharedThis(this)
```

<a id="sym-1560575"></a>

## FTabManager::FStack::AddTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 530 · function

```
TSharedRef<FStack> FTabManager::FStack::AddTab(const FTabId TabId,ETabState::Type InTabState)
```

AST · строки 530–537

```
532 Вызывает check(InTabState != ETabState::SidebarTab)
534 Вызывает Tabs.Add(FTab(TabId, InTabState))
536 Возвращает SharedThis(this)
```

<a id="sym-1560576"></a>

## FTabManager::FStack::AddTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 539 · function

```
TSharedRef<FStack> FTabManager::FStack::AddTab(const FName TabType,ETabState::Type InTabState,ESidebarLocation InSidebarLocation,float SidebarSizeCoefficient,bool bPinnedInSidebar=false)
```

AST · строки 539–544

```
541 Вызывает check(InTabState != ETabState::SidebarTab || InSidebarLocation != ESidebarLocation::None)
542 Вызывает Tabs.Add(FTab(FTabId(TabType), InTabState, InSidebarLocation, SidebarSizeCoefficient, bPinnedInSidebar))
543 Возвращает SharedThis(this)
```

<a id="sym-1560577"></a>

## FTabManager::FStack::AddTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 546 · function

```
TSharedRef<FStack> FTabManager::FStack::AddTab(const FTabId TabId,ETabState::Type InTabState,ESidebarLocation InSidebarLocation,float SidebarSizeCoefficient,bool bPinnedInSidebar=false)
```

AST · строки 546–553

```
548 Вызывает check(InTabState != ETabState::SidebarTab || InSidebarLocation != ESidebarLocation::None)
550 Вызывает Tabs.Add(FTab(TabId, InTabState, InSidebarLocation, SidebarSizeCoefficient, bPinnedInSidebar))
552 Возвращает SharedThis(this)
```

<a id="sym-1560578"></a>

## FTabManager::FStack::AddTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 555 · function

```
TSharedRef<FStack> FTabManager::FStack::AddTab(const FTab & Tab)
```

AST · строки 555–559

```
557 Вызывает Tabs.Add(Tab)
558 Возвращает SharedThis(this)
```

<a id="sym-1560579"></a>

## FTabManager::FStack::SetSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 561 · function

```
TSharedRef<FStack> FTabManager::FStack::SetSizeCoefficient(const float InSizeCoefficient)
```

AST · строки 561–565

```
563 Записывает в SizeCoefficient значение InSizeCoefficient
564 Возвращает SharedThis(this)
```

<a id="sym-1560580"></a>

## FTabManager::FStack::SetMinSize

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 567 · function

```
TSharedRef<FStack> FTabManager::FStack::SetMinSize(const float InMinSize)
```

AST · строки 567–571

```
569 Записывает в MinSize значение InMinSize
570 Возвращает SharedThis(this)
```

<a id="sym-1560581"></a>

## FTabManager::FStack::SetHideTabWell

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 573 · function

```
TSharedRef<FStack> FTabManager::FStack::SetHideTabWell(const bool InHideTabWell)
```

AST · строки 573–577

```
575 Записывает в bHideTabWell значение InHideTabWell
576 Возвращает SharedThis(this)
```

<a id="sym-1560582"></a>

## FTabManager::FStack::SetForegroundTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 579 · function

```
TSharedRef<FStack> FTabManager::FStack::SetForegroundTab(const FTabId & TabId)
```

AST · строки 579–583

```
581 Записывает в ForegroundTabId значение TabId
582 Возвращает SharedThis(this)
```

<a id="sym-1560583"></a>

## FTabManager::FStack::AsStack

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 585 · function

```
TSharedPtr<FStack> FTabManager::FStack::AsStack()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает SharedThis(this)
```

<a id="sym-1560584"></a>

## FTabManager::FStack::~FStack

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 590 · prototype

```
FTabManager::FStack::~FStack()
```

Явное объявление · строки 590–590

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560585"></a>

## FTabManager::FStack::SetExtensionId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 592 · function

```
TSharedRef<FStack> FTabManager::FStack::SetExtensionId(FName InExtensionId)
```

AST · строки 592–596

```
594 Записывает в ExtensionId значение InExtensionId
595 Возвращает SharedThis(this)
```

<a id="sym-1560586"></a>

## FTabManager::FStack::GetExtensionId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 598 · function

```
FName FTabManager::FStack::GetExtensionId() const
```

AST · строки 598–601

```
600 Возвращает ExtensionId
```

<a id="sym-1560587"></a>

## FTabManager::FStack::GetTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 603 · function

```
TConstArrayView<FTab> FTabManager::FStack::GetTabs() const
```

AST · строки 603–606

```
605 Возвращает Tabs
```

<a id="sym-1560588"></a>

## FTabManager::FStack::FStack

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 610 · function

```
FTabManager::FStack::FStack()
```

AST · строки 610–615

```
611 Инициализирует — : Tabs() , bHideTabWell(false) , ForegroundTabId(NAME_None)
614 Пустое тело функции.
```

<a id="sym-1560589"></a>

## FTabManager::FSplitter::Split

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 631 · function

```
TSharedRef<FSplitter> FTabManager::FSplitter::Split(TSharedRef<FLayoutNode> InNode)
```

AST · строки 631–635

```
633 Вызывает ChildNodes.Add(InNode)
634 Возвращает SharedThis(this)
```

<a id="sym-1560590"></a>

## FTabManager::FSplitter::InsertBefore

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 637 · function

```
TSharedRef<FSplitter> FTabManager::FSplitter::InsertBefore(TSharedRef<FLayoutNode> NodeToInsertBefore,TSharedRef<FLayoutNode> NodeToInsert)
```

AST · строки 637–643

```
639 Объявляет — int32 InsertAtIndex = ChildNodes.Find(NodeToInsertBefore);
640 Вызывает check(InsertAtIndex != INDEX_NONE)
641 Вызывает ChildNodes.Insert(NodeToInsert, InsertAtIndex)
642 Возвращает SharedThis(this)
```

<a id="sym-1560591"></a>

## FTabManager::FSplitter::InsertAfter

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 645 · function

```
TSharedRef<FSplitter> FTabManager::FSplitter::InsertAfter(TSharedRef<FLayoutNode> NodeToInsertAfter,TSharedRef<FLayoutNode> NodeToInsert)
```

AST · строки 645–651

```
647 Объявляет — int32 InsertAtIndex = ChildNodes.Find(NodeToInsertAfter);
648 Вызывает check(InsertAtIndex != INDEX_NONE)
649 Вызывает ChildNodes.Insert(NodeToInsert, InsertAtIndex + 1)
650 Возвращает SharedThis(this)
```

<a id="sym-1560592"></a>

## FTabManager::FSplitter::SetSizeCoefficient

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 654 · function

```
TSharedRef<FSplitter> FTabManager::FSplitter::SetSizeCoefficient(const float InSizeCoefficient)
```

AST · строки 654–658

```
656 Записывает в SizeCoefficient значение InSizeCoefficient
657 Возвращает SharedThis(this)
```

<a id="sym-1560593"></a>

## FTabManager::FSplitter::SetOrientation

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 660 · function

```
TSharedRef<FSplitter> FTabManager::FSplitter::SetOrientation(const EOrientation InOrientation)
```

AST · строки 660–664

```
662 Записывает в Orientation значение InOrientation
663 Возвращает SharedThis(this)
```

<a id="sym-1560594"></a>

## FTabManager::FSplitter::AsSplitter

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 666 · function

```
TSharedPtr<FSplitter> FTabManager::FSplitter::AsSplitter()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает SharedThis(this)
```

<a id="sym-1560595"></a>

## FTabManager::FSplitter::GetOrientation

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 671 · function

```
EOrientation FTabManager::FSplitter::GetOrientation() const
```

AST · строки 671–671

```
671 Возвращает Orientation
```

<a id="sym-1560596"></a>

## FTabManager::FSplitter::~FSplitter

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 673 · prototype

```
FTabManager::FSplitter::~FSplitter()
```

Явное объявление · строки 673–673

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560597"></a>

## FTabManager::FSplitter::GetChildNodes

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 675 · function

```
TConstArrayView<TSharedRef<FLayoutNode>> FTabManager::FSplitter::GetChildNodes() const
```

AST · строки 675–678

```
677 Возвращает ChildNodes
```

<a id="sym-1560598"></a>

## FTabManager::FSplitter::FSplitter

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 681 · function

```
FTabManager::FSplitter::FSplitter()
```

AST · строки 681–684

```
682 Инициализирует — : Orientation(Orient_Horizontal)
683 Пустое тело функции.
```

<a id="sym-1560599"></a>

## FTabManager::FArea::Split

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 740 · function

```
TSharedRef<FArea> FTabManager::FArea::Split(TSharedRef<FLayoutNode> InNode)
```

AST · строки 740–744

```
742 Вызывает ChildNodes.Add(InNode)
743 Возвращает SharedThis(this)
```

<a id="sym-1560600"></a>

## FTabManager::FArea::SplitAt

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 746 · function

```
TSharedRef<FArea> FTabManager::FArea::SplitAt(int32 Index,TSharedRef<FLayoutNode> InNode)
```

AST · строки 746–751

```
748 Вызывает check(Index >= 0)
749 Вызывает ChildNodes.Insert(InNode, FMath::Min(Index, ChildNodes.Num()))
750 Возвращает SharedThis(this)
```

<a id="sym-1560601"></a>

## FTabManager::FArea::SetOrientation

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 753 · function

```
TSharedRef<FArea> FTabManager::FArea::SetOrientation(const EOrientation InOrientation)
```

AST · строки 753–757

```
755 Записывает в Orientation значение InOrientation
756 Возвращает SharedThis(this)
```

<a id="sym-1560602"></a>

## FTabManager::FArea::SetWindowSize

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 759 · function

```
TSharedRef<FArea> FTabManager::FArea::SetWindowSize(FVector2D InSize)
```

AST · строки 759–763

```
761 Записывает в UnscaledWindowSize значение InSize
762 Возвращает SharedThis(this)
```

<a id="sym-1560603"></a>

## FTabManager::FArea::SetWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 765 · function

```
TSharedRef<FArea> FTabManager::FArea::SetWindow(FVector2D InPosition,bool IsMaximized)
```

AST · строки 765–771

```
767 Записывает в WindowPlacement значение EWindowPlacementInternal::Placement_Specified
768 Записывает в UnscaledWindowPosition значение InPosition
769 Записывает в bIsMaximized значение IsMaximized
770 Возвращает SharedThis(this)
```

<a id="sym-1560604"></a>

## FTabManager::FArea::SetExtensionId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 773 · function

```
TSharedRef<FArea> FTabManager::FArea::SetExtensionId(FName InExtensionId)
```

AST · строки 773–777

```
775 Записывает в ExtensionId значение InExtensionId
776 Возвращает SharedThis(this)
```

<a id="sym-1560605"></a>

## FTabManager::FArea::GetExtensionId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 779 · function

```
FName FTabManager::FArea::GetExtensionId() const
```

AST · строки 779–782

```
781 Возвращает ExtensionId
```

<a id="sym-1560606"></a>

## FTabManager::FArea::AsArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 784 · function

```
TSharedPtr<FArea> FTabManager::FArea::AsArea()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает SharedThis(this)
```

<a id="sym-1560607"></a>

## FTabManager::FArea::~FArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 789 · prototype

```
FTabManager::FArea::~FArea()
```

Явное объявление · строки 789–789

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560608"></a>

## FTabManager::FArea::SetPanelDrawerActiveTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 792 · function

```
FTabManager::FArea::SetPanelDrawerActiveTab(FPanelDrawerTab && InPanelDrawerTab)
```

AST · строки 792–796

```
794 Записывает в ActivePanelDrawerTab значение InPanelDrawerTab
795 Возвращает SharedThis(this)
```

<a id="sym-1560609"></a>

## FTabManager::FArea::AddPanelDrawerInactiveTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 799 · function

```
FTabManager::FArea::AddPanelDrawerInactiveTab(FPanelDrawerTab && InPanelDrawerTab)
```

AST · строки 799–803

```
801 Вызывает InactivePanelDrawerTabs.Add(InPanelDrawerTab)
802 Возвращает SharedThis(this)
```

<a id="sym-1560610"></a>

## FTabManager::FArea::GetPanelDrawerInactiveTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 806 · function

```
UE_EXPERIMENTAL (5.7,"The panel drawer is still in development and might be removed. The api, implementation details and its form may change in near releases.")const TArray<FPanelDrawerTab> & FTabManager::FArea::GetPanelDrawerInactiveTabs() const
```

Границы Ctags · строки 806–809

```
808 Возвращает InactivePanelDrawerTabs
```

<a id="sym-1560611"></a>

## FTabManager::FArea::DefinesPositionallySpecifiedFloatingWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 814 · function

```
bool FTabManager::FArea::DefinesPositionallySpecifiedFloatingWindow() const
```

Результат определяет оператор == для левого операнда WindowPlacement и правого операнда EWindowPlacementInternal::Placement_Specified.

AST · строки 814–817

```
816 Возвращает WindowPlacement == EWindowPlacementInternal::Placement_Specified
```

<a id="sym-1560612"></a>

## FTabManager::FArea::FArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 820 · function

```
FTabManager::FArea::FArea(const float InWidth,const float InHeight)
```

AST · строки 820–826

```
821 Инициализирует — : WindowPlacement(EWindowPlacementInternal::Placement_Automatic) , UnscaledWindowPosition(FVector2D(0.0, 0.0)) , UnscaledWindowSize(InWidth, InHeight) , bIsMaximized( false )
825 Пустое тело функции.
```

<a id="sym-1560613"></a>

## FTabManager::FLayout::AddArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 846 · function

```
TSharedRef<FLayout> FTabManager::FLayout::AddArea(const TSharedRef<FArea> & InArea)
```

AST · строки 846–850

```
848 Вызывает Areas.Add( InArea )
849 Возвращает SharedThis(this)
```

<a id="sym-1560614"></a>

## FTabManager::FLayout::GetPrimaryArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 852 · function

```
const TWeakPtr<FArea> & FTabManager::FLayout::GetPrimaryArea() const
```

Границы Ctags · строки 852–855

```
854 Возвращает PrimaryArea
```

<a id="sym-1560615"></a>

## FTabManager::FLayout::GetAreas

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 857 · function

```
TConstArrayView<TSharedRef<FArea>> FTabManager::FLayout::GetAreas() const
```

AST · строки 857–860

```
859 Возвращает Areas
```

<a id="sym-1560616"></a>

## FTabManager::FLayout::NewFromString

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 863 · prototype

```
TSharedPtr<FTabManager::FLayout> FTabManager::FLayout::NewFromString(const FString & LayoutAsText)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555572)

<a id="sym-1560617"></a>

## FTabManager::FLayout::NewFromJson

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 864 · prototype

```
TSharedPtr<FTabManager::FLayout> FTabManager::FLayout::NewFromJson(const TSharedPtr<FJsonObject> & LayoutAsJson)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555573)

<a id="sym-1560618"></a>

## FTabManager::FLayout::GetLayoutName

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 865 · prototype

```
FName FTabManager::FLayout::GetLayoutName() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555574)

<a id="sym-1560619"></a>

## FTabManager::FLayout::ToJson

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 866 · prototype

```
TSharedRef<FJsonObject> FTabManager::FLayout::ToJson() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555575)

<a id="sym-1560620"></a>

## FTabManager::FLayout::ToString

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 867 · prototype

```
FString FTabManager::FLayout::ToString() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555576)

<a id="sym-1560621"></a>

## FTabManager::FLayout::ProcessExtensions

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 869 · prototype

```
void FTabManager::FLayout::ProcessExtensions(const FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555578)

<a id="sym-1560622"></a>

## FTabManager::FLayout::PersistToString_Helper

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 872 · prototype

```
TSharedRef<class FJsonObject> FTabManager::FLayout::PersistToString_Helper(const TSharedRef<FLayoutNode> & NodeToPersist)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555577)

<a id="sym-1560623"></a>

## FTabManager::FLayout::NewFromString_Helper

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 873 · prototype

```
TSharedRef<FLayoutNode> FTabManager::FLayout::NewFromString_Helper(TSharedPtr<FJsonObject> JsonObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560624"></a>

## FTabManager::FLayout::FLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 875 · function

```
FTabManager::FLayout::FLayout(const FName & InLayoutName)
```

AST · строки 875–877

```
876 Инициализирует — : LayoutName(InLayoutName)
877 Пустое тело функции.
```

<a id="sym-1560625"></a>

## FTabManager::FPrivateApi::FPrivateApi

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 890 · function

```
FTabManager::FPrivateApi::FPrivateApi(FTabManager & InTabManager)
```

AST · строки 890–893

```
891 Инициализирует — : TabManager( InTabManager )
892 Пустое тело функции.
```

<a id="sym-1560626"></a>

## FTabManager::FPrivateApi::GetParentWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 895 · prototype

```
TSharedPtr<SWindow> FTabManager::FPrivateApi::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555582)

<a id="sym-1560627"></a>

## FTabManager::FPrivateApi::OnDockAreaCreated

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 896 · prototype

```
void FTabManager::FPrivateApi::OnDockAreaCreated(const TSharedRef<SDockingArea> & NewlyCreatedDockArea)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555583)

<a id="sym-1560628"></a>

## FTabManager::FPrivateApi::OnTabRelocated

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 898 · prototype

```
void FTabManager::FPrivateApi::OnTabRelocated(const TSharedRef<SDockTab> & RelocatedTab,const TSharedPtr<SWindow> & NewOwnerWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555584)

Комментарий исходника

```
Notify the tab manager that a tab has been relocated. If the tab now lives in a new window, the NewOwnerWindow should be a valid pointer.
```

<a id="sym-1560629"></a>

## FTabManager::FPrivateApi::OnTabOpening

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 899 · prototype

```
void FTabManager::FPrivateApi::OnTabOpening(const TSharedRef<SDockTab> & TabBeingOpened)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555585)

<a id="sym-1560630"></a>

## FTabManager::FPrivateApi::OnTabClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 900 · prototype

```
void FTabManager::FPrivateApi::OnTabClosing(const TSharedRef<SDockTab> & TabBeingClosed)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555586)

<a id="sym-1560631"></a>

## FTabManager::FPrivateApi::OnDockAreaClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 901 · prototype

```
void FTabManager::FPrivateApi::OnDockAreaClosing(const TSharedRef<SDockingArea> & DockAreaThatIsClosing)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555587)

<a id="sym-1560632"></a>

## FTabManager::FPrivateApi::OnTabManagerClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 902 · prototype

```
void FTabManager::FPrivateApi::OnTabManagerClosing()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555588)

<a id="sym-1560633"></a>

## FTabManager::FPrivateApi::CanTabLeaveTabWell

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 903 · prototype

```
bool FTabManager::FPrivateApi::CanTabLeaveTabWell(const TSharedRef<const SDockTab> & TabToTest) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555589)

<a id="sym-1560634"></a>

## FTabManager::FPrivateApi::GetLiveDockAreas

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 904 · prototype

```
const TArray<TWeakPtr<SDockingArea>> & FTabManager::FPrivateApi::GetLiveDockAreas() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555590)

<a id="sym-1560635"></a>

## FTabManager::FPrivateApi::OnTabForegrounded

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 908 · prototype

```
void FTabManager::FPrivateApi::OnTabForegrounded(const TSharedPtr<SDockTab> & NewForegroundTab,const TSharedPtr<SDockTab> & BackgroundedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555591)

Комментарий исходника

```
Notify the tab manager that the NewForegroundTab was brought to front and the BackgroundedTab was send to the background as a result.
```

<a id="sym-1560636"></a>

## FTabManager::FPrivateApi::ShowWindows

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 910 · prototype

```
void FTabManager::FPrivateApi::ShowWindows()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555593)

<a id="sym-1560637"></a>

## FTabManager::FPrivateApi::HideWindows

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 911 · prototype

```
void FTabManager::FPrivateApi::HideWindows()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555594)

<a id="sym-1560638"></a>

## FTabManager::FPrivateApi::SetCanDoDeferredLayoutSave

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 913 · prototype

```
void FTabManager::FPrivateApi::SetCanDoDeferredLayoutSave(bool bInCanDoDeferredLayoutSave)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555595)

<a id="sym-1560639"></a>

## FTabManager::FPrivateApi::GetDockingAreaForPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 914 · prototype

```
TSharedPtr<SDockingArea> FTabManager::FPrivateApi::GetDockingAreaForPanelDrawer(const TSharedPtr<SWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555596)

<a id="sym-1560640"></a>

## FTabManager::GetPrivateApi

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 921 · prototype

```
FTabManager::FPrivateApi & FTabManager::GetPrivateApi()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555597)

<a id="sym-1560641"></a>

## FTabManager::FSearchPreference::Search

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 927 · prototype

```
TSharedPtr<SDockTab> FTabManager::FSearchPreference::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

Явное объявление · строки 927–927

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560642"></a>

## FTabManager::FSearchPreference::~FSearchPreference

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 928 · prototype

```
FTabManager::FSearchPreference::~FSearchPreference()
```

Явное объявление · строки 928–928

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560643"></a>

## FTabManager::FRequireClosedTab::Search

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 934 · prototype

```
TSharedPtr<SDockTab> FTabManager::FRequireClosedTab::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555566)

<a id="sym-1560644"></a>

## FTabManager::FLiveTabSearch::FLiveTabSearch

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 940 · prototype

```
FTabManager::FLiveTabSearch::FLiveTabSearch(FName InSearchForTabId=NAME_None)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555564)

<a id="sym-1560645"></a>

## FTabManager::FLiveTabSearch::Search

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 942 · prototype

```
TSharedPtr<SDockTab> FTabManager::FLiveTabSearch::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555565)

<a id="sym-1560646"></a>

## FTabManager::FLastMajorOrNomadTab::FLastMajorOrNomadTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 951 · prototype

```
FTabManager::FLastMajorOrNomadTab::FLastMajorOrNomadTab(FName InFallbackTabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555567)

<a id="sym-1560647"></a>

## FTabManager::FLastMajorOrNomadTab::Search

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 953 · prototype

```
TSharedPtr<SDockTab> FTabManager::FLastMajorOrNomadTab::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555568)

<a id="sym-1560648"></a>

## FTabManager::NewLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 959 · function

```
TSharedRef<FLayout> FTabManager::NewLayout(const FName LayoutName)
```

AST · строки 959–962

```
961 Возвращает MakeShareable( new FLayout(LayoutName) )
```

<a id="sym-1560649"></a>

## FTabManager::NewPrimaryArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 964 · function

```
TSharedRef<FArea> FTabManager::NewPrimaryArea()
```

AST · строки 964–969

```
966 Объявляет — TSharedRef<FArea>Area = MakeShareable( new FArea(0,0) );
967 Записывает в Area->WindowPlacement значение FArea::EWindowPlacementInternal::Placement_NoWindow
968 Возвращает Area
```

<a id="sym-1560650"></a>

## FTabManager::NewArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 971 · function

```
TSharedRef<FArea> FTabManager::NewArea(const float Width,const float Height)
```

AST · строки 971–974

```
973 Возвращает MakeShareable( new FArea( Width, Height ) )
```

<a id="sym-1560651"></a>

## FTabManager::NewArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 976 · function

```
TSharedRef<FArea> FTabManager::NewArea(const FVector2D & WindowSize)
```

AST · строки 976–979

```
978 Возвращает MakeShareable( new FArea( UE_REAL_TO_FLOAT(WindowSize.X), UE_REAL_TO_FLOAT(WindowSize.Y) ) )
```

<a id="sym-1560652"></a>

## FTabManager::NewStack

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 981 · function

```
TSharedRef<FStack> FTabManager::NewStack()
```

AST · строки 981–984

```
983 Возвращает MakeShareable( new FStack() )
```

<a id="sym-1560653"></a>

## FTabManager::NewSplitter

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 986 · function

```
TSharedRef<FSplitter> FTabManager::NewSplitter()
```

AST · строки 986–989

```
988 Возвращает MakeShareable( new FSplitter() )
```

<a id="sym-1560654"></a>

## FTabManager::RegisterDefaultTabWindowSize

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 991 · function

```
void FTabManager::RegisterDefaultTabWindowSize(const FTabId & TabName,const FVector2D DefaultSize)
```

Передаёт управление DefaultTabWindowSizeMap.Add с аргументами TabName, DefaultSize. Сам вызов записан как отдельная инструкция.

AST · строки 991–994

```
993 Вызывает DefaultTabWindowSizeMap.Add(TabName, DefaultSize)
```

<a id="sym-1560655"></a>

## FTabManager::UnregisterDefaultTabWindowSize

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 996 · function

```
void FTabManager::UnregisterDefaultTabWindowSize(const FTabId & TabName)
```

Передаёт управление DefaultTabWindowSizeMap.Remove с аргументами TabName. Сам вызов записан как отдельная инструкция.

AST · строки 996–999

```
998 Вызывает DefaultTabWindowSizeMap.Remove(TabName)
```

<a id="sym-1560656"></a>

## FTabManager::SetOnPersistLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1001 · prototype

```
void FTabManager::SetOnPersistLayout(const FOnPersistLayout & InHandler)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555613)

<a id="sym-1560657"></a>

## FTabManager::CloseAllAreas

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1004 · prototype

```
void FTabManager::CloseAllAreas()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555614)

Комментарий исходника

```
Close all live areas and wipe all the persisted areas.
```

<a id="sym-1560658"></a>

## FTabManager::PersistLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1007 · prototype

```
TSharedRef<FTabManager::FLayout> FTabManager::PersistLayout() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555615)

Комментарий исходника

```
Gather the persistent layout
```

<a id="sym-1560659"></a>

## FTabManager::SavePersistentLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1010 · prototype

```
void FTabManager::SavePersistentLayout()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555616)

Комментарий исходника

```
Gather the persistent layout and execute the custom delegate for saving it to persistent storage (e.g. into config files)
```

<a id="sym-1560660"></a>

## FTabManager::RequestSavePersistentLayout

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1013 · prototype

```
void FTabManager::RequestSavePersistentLayout()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555617)

Комментарий исходника

```
Request a deferred save of the layout.
```

<a id="sym-1560661"></a>

## FTabManager::ClearPendingLayoutSave

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1016 · prototype

```
void FTabManager::ClearPendingLayoutSave()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555619)

Комментарий исходника

```
Clears the request for a deferred save of the layout
```

<a id="sym-1560662"></a>

## FTabManager::RegisterTabSpawner

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1026 · prototype

```
FTabSpawnerEntry & FTabManager::RegisterTabSpawner(const FName TabId,const FOnSpawnTab & OnSpawnTab,const FCanSpawnTab & CanSpawnTab=FCanSpawnTab ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555620)

Комментарий исходника

```
Register a new tab spawner with the tab manager.  The spawner will be called when anyone calls
InvokeTab().
@param TabId The TabId to register the spawner for.
@param OnSpawnTab The callback that will be used to spawn the tab.
@param CanSpawnTab The callback that will be used to ask if spawning the tab is allowed
@return The registration entry for the spawner.
```

<a id="sym-1560663"></a>

## FTabManager::UnregisterTabSpawner

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1033 · prototype

```
bool FTabManager::UnregisterTabSpawner(const FName TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555621)

Комментарий исходника

```
Unregisters the tab spawner matching the provided TabId.
@param TabId The TabId to remove the spawner for.
@return true if a spawner was found for this TabId, otherwise false.
```

<a id="sym-1560664"></a>

## FTabManager::UnregisterAllTabSpawners

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1038 · prototype

```
void FTabManager::UnregisterAllTabSpawners()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555622)

Комментарий исходника

```
Unregisters all tab spawners.
```

<a id="sym-1560665"></a>

## FTabManager::RestoreFrom

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1040 · prototype

```
TSharedPtr<SWidget> FTabManager::RestoreFrom(const TSharedRef<FLayout> & Layout,const TSharedPtr<SWindow> & ParentWindow,const bool bEmbedTitleAreaContent=false,const EOutputCanBeNullptr RestoreAreaOutputCanBeNullptr=EOutputCanBeNullptr::Never)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555623)

<a id="sym-1560666"></a>

## FTabManager::RestorePanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1044 · prototype

```
FTabManager::RestorePanelDrawer(const TSharedRef<SWidget> & InContent,const TSharedRef<SWindow> & ParentWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560667"></a>

## FTabManager::PopulateLocalTabSpawnerMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1046 · prototype

```
void FTabManager::PopulateLocalTabSpawnerMenu(FMenuBuilder & PopulateMe)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555635)

<a id="sym-1560668"></a>

## FTabManager::PopulateTabSpawnerMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1048 · prototype

```
void FTabManager::PopulateTabSpawnerMenu(FMenuBuilder & PopulateMe,TSharedRef<FWorkspaceItem> MenuStructure)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555636)

<a id="sym-1560669"></a>

## FTabManager::PopulateTabSpawnerMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1050 · prototype

```
void FTabManager::PopulateTabSpawnerMenu(FMenuBuilder & PopulateMe,TSharedRef<FWorkspaceItem> MenuStructure,bool bIncludeOrphanedMenus)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555638)

<a id="sym-1560670"></a>

## FTabManager::PopulateTabSpawnerMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1052 · prototype

```
void FTabManager::PopulateTabSpawnerMenu(FMenuBuilder & PopulateMe,const FName & TabType)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555639)

<a id="sym-1560671"></a>

## FTabManager::DrawAttention

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1054 · prototype

```
void FTabManager::DrawAttention(const TSharedRef<SDockTab> & TabToHighlight)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555640)

<a id="sym-1560672"></a>

## FTabManager::InsertNewDocumentTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1066 · prototype

```
void FTabManager::InsertNewDocumentTab(FName PlaceholderId,FName NewTabId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555641)

Комментарий исходника

```
Insert a new UnmanagedTab document tab next to an existing tab (closed or open) that has the PlaceholdId. Give the New tab NewTabId
```

<a id="sym-1560673"></a>

## FTabManager::InsertNewDocumentTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1069 · prototype

```
void FTabManager::InsertNewDocumentTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555642)

Комментарий исходника

```
Insert a new UnmanagedTab document tab next to an existing tab (closed or open) that has the PlaceholdId.
```

<a id="sym-1560674"></a>

## FTabManager::InsertNewDocumentTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1072 · prototype

```
void FTabManager::InsertNewDocumentTab(FName PlaceholderId,ESearchPreference::Type SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555643)

Комментарий исходника

```
Insert a new UnmanagedTab document tab next to an existing tab (closed or open) that has the PlaceholdId.
```

<a id="sym-1560675"></a>

## FTabManager::RestoreDocumentTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1078 · prototype

```
void FTabManager::RestoreDocumentTab(FName PlaceholderId,ESearchPreference::Type SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555644)

Комментарий исходника

```
Much like InsertNewDocumentTab, but the UnmanagedTab is not seen by the user as newly-created.
e.g. Opening an restores multiple previously opened documents; these are not seen as new tabs.
```

<a id="sym-1560676"></a>

## FTabManager::TryInvokeTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1087 · prototype

```
TSharedPtr<SDockTab> FTabManager::TryInvokeTab(const FTabId & TabId,bool bInvokeAsInactive=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555645)

Комментарий исходника

```
Try to open tab if it is closed at the last known location.  If it already exists, it will draw attention to the tab.

@param TabId The tab identifier.
@param bInvokeAsInactive	Leave the tab inactive instead of drawing attention to it
@return The existing or newly spawned tab instance if successful.
```

<a id="sym-1560677"></a>

## FTabManager::TryToggleSidebarTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1095 · prototype

```
TSharedPtr<SDockTab> FTabManager::TryToggleSidebarTab(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555646)

Комментарий исходника

```
Try to toggle a sidebar tab. 

@param TabId The tab identifier.
@return The toggled tab if toggling was sucessful.
```

<a id="sym-1560678"></a>

## FTabManager::TryDismissSidebarTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1103 · prototype

```
TSharedPtr<SDockTab> FTabManager::TryDismissSidebarTab(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555647)

Комментарий исходника

```
Try to dissmiss a sidebar tab.

@param TabId The tab identifier.
@return The toggled tab if dissmissing was successful
```

<a id="sym-1560679"></a>

## FTabManager::FindExistingLiveTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1111 · prototype

```
TSharedPtr<SDockTab> FTabManager::FindExistingLiveTab(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555675)

Комментарий исходника

```
Finds the first instance of an existing tab with the given tab id.

@param TabId The tab identifier.
@return The existing tab instance if found, otherwise null.
```

<a id="sym-1560680"></a>

## FTabManager::TryOpenTabInPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1119 · prototype

```
FTabManager::TryOpenTabInPanelDrawer(const FTabId & TabId,const TSharedPtr<SWindow> & ParentWindow,bool bForceInDrawerPanel=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560681"></a>

## FTabManager::TryToggleTabInPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1128 · prototype

```
FTabManager::TryToggleTabInPanelDrawer(const FTabId & TabId,const TSharedPtr<SWindow> & ParentWindow,bool bForceInDrawerPanel=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560682"></a>

## FTabManager::~FTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1130 · prototype

```
FTabManager::~FTabManager()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555684)

<a id="sym-1560683"></a>

## FTabManager::SetAllowWindowMenuBar

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1133 · prototype

```
void FTabManager::SetAllowWindowMenuBar(bool bInAllowWindowMenuBar)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555598)

Комментарий исходника

```
Sets whether or not this tab manager supports a custom menu bar for the active major tab that will be shown on top of the major tab area in the window this tab manager resides in.
```

<a id="sym-1560684"></a>

## FTabManager::AllowsWindowMenuBar

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1136 · function

```
bool FTabManager::AllowsWindowMenuBar() const
```

AST · строки 1136–1136

```
1136 Возвращает bAllowPerWindowMenu
```

<a id="sym-1560685"></a>

## FTabManager::SetMenuMultiBox

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1143 · prototype

```
void FTabManager::SetMenuMultiBox(const TSharedPtr<FMultiBox> NewMenuMutliBox,const TSharedPtr<SWidget> MenuWidget)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555599)

Комментарий исходника

```
Set the multi-box to use for generating a global menu bar.  The implementation is platform and setting specific
On Mac the menu bar appears globally at the top of the desktop in all cases regardless of whether or not SetAllowWindowMenuBar is called.  On other desktop platforms the menu appears at the top of the window this tab manager is a part of only if SetAllowWindowMenuBar(true) is called.
@param NewMenuMutliBox The multi-box to generate the global menu bar from.
```

<a id="sym-1560686"></a>

## FTabManager::UpdateMainMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1149 · prototype

```
void FTabManager::UpdateMainMenu(TSharedPtr<SDockTab> ForTab,const bool bForce)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555600)

Комментарий исходника

```
Update the native, global menu bar if it is being used.
@param bForce Used to force an update even if the parent window doesn't contain the widget with keyboard focus.
```

<a id="sym-1560687"></a>

## FTabManager::SetMainTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1154 · prototype

```
void FTabManager::SetMainTab(const TSharedRef<const SDockTab> & InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555602)

Комментарий исходника

```
Provide a tab that will be the main tab and cannot be closed.
 Prefer using the version that takes in a TabID so you can set the MainTab before it is actually created
```

<a id="sym-1560688"></a>

## FTabManager::SetMainTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1156 · prototype

```
void FTabManager::SetMainTab(const FTabId & InMainTabID)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555601)

<a id="sym-1560689"></a>

## FTabManager::IsReadOnly

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1159 · prototype

```
bool FTabManager::IsReadOnly()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555604)

Комментарий исходника

```
Is this Tab Manager in Read Only mode i.e all interactions with panels are disabled
```

<a id="sym-1560690"></a>

## FTabManager::SetReadOnly

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1161 · prototype

```
void FTabManager::SetReadOnly(bool bInReadOnly)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555603)

<a id="sym-1560691"></a>

## FTabManager::GetOnReadOnlyModeChangedDelegate

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1163 · function

```
FOnReadOnlyModeChanged & FTabManager::GetOnReadOnlyModeChangedDelegate()
```

Границы Ctags · строки 1163–1163

```
1163 Возвращает OnReadOnlyModeChanged
```

<a id="sym-1560692"></a>

## FTabManager::GetOnToggleTemporarilySidebaredTabsDelegate

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1165 · function

```
FOnToggleTemporarilySidebaredTabs & FTabManager::GetOnToggleTemporarilySidebaredTabsDelegate()
```

Границы Ctags · строки 1165–1165

```
1165 Возвращает OnToggleTemporarilySidebaredTabs
```

<a id="sym-1560693"></a>

## FTabManager::SetCanDoDragOperation

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1168 · function

```
void FTabManager::SetCanDoDragOperation(bool CanDoDragOperation)
```

Выполняет присваивание bCanDoDragOperation из CanDoDragOperation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1168–1168

```
1168 Записывает в bCanDoDragOperation значение CanDoDragOperation
```

<a id="sym-1560694"></a>

## FTabManager::GetCanDoDragOperation

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1171 · function

```
bool FTabManager::GetCanDoDragOperation()
```

AST · строки 1171–1171

```
1171 Возвращает bCanDoDragOperation
```

<a id="sym-1560695"></a>

## FTabManager::IsTabCloseable

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1174 · prototype

```
bool FTabManager::IsTabCloseable(const TSharedRef<const SDockTab> & InTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555605)

Комментарий исходника

```
@return if the provided tab can be closed.
```

<a id="sym-1560696"></a>

## FTabManager::IsTabAllowedInSidebar

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1177 · prototype

```
bool FTabManager::IsTabAllowedInSidebar(const FTabId TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555672)

Комментарий исходника

```
@return true if a tab is ever allowed in a sidebar
```

<a id="sym-1560697"></a>

## FTabManager::GetTabReadOnlyBehavior

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1180 · prototype

```
TOptional<ETabReadOnlyBehavior> FTabManager::GetTabReadOnlyBehavior(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555670)

Комментарий исходника

```
@return how the given tab wants to behave in read only mode
```

<a id="sym-1560698"></a>

## FTabManager::ToggleSidebarOpenTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1185 · prototype

```
void FTabManager::ToggleSidebarOpenTabs(const TSet<FTabId> & InExceptions={})
```

[Разбор связанной реализации](symbols-1556.md#sym-1555673)

Комментарий исходника

```
Temporarily moves all open tabs in this tab manager to a sidebar or restores them from a temporary state
```

<a id="sym-1560699"></a>

## FTabManager::GetLocalWorkspaceMenuRoot

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1188 · prototype

```
const TSharedRef<FWorkspaceItem> FTabManager::GetLocalWorkspaceMenuRoot() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555606)

Комментарий исходника

```
@return The local workspace menu root
```

<a id="sym-1560700"></a>

## FTabManager::AddLocalWorkspaceMenuCategory

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1191 · prototype

```
TSharedRef<FWorkspaceItem> FTabManager::AddLocalWorkspaceMenuCategory(const FText & CategoryTitle)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555607)

Комментарий исходника

```
Adds a category to the local workspace menu by name
```

<a id="sym-1560701"></a>

## FTabManager::AddLocalWorkspaceMenuItem

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1194 · prototype

```
void FTabManager::AddLocalWorkspaceMenuItem(const TSharedRef<FWorkspaceItem> & CategoryItem)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555608)

Комментарий исходника

```
Adds an existing workspace item to the local workspace menu
```

<a id="sym-1560702"></a>

## FTabManager::ClearLocalWorkspaceMenuCategories

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1197 · prototype

```
void FTabManager::ClearLocalWorkspaceMenuCategories()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555609)

Комментарий исходника

```
Clears all categories in the local workspace menu
```

<a id="sym-1560703"></a>

## FTabManager::HasTabSpawner

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1200 · prototype

```
bool FTabManager::HasTabSpawner(FName TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555666)

Комментарий исходника

```
@return true if the tab has a factory registered for it that allows it to be spawned.
```

<a id="sym-1560704"></a>

## FTabManager::GetOwnerTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1203 · function

```
TSharedPtr<SDockTab> FTabManager::GetOwnerTab()
```

Возвращает результат OwnerTabPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1203

```
1203 Возвращает OwnerTabPtr.Pin()
```

<a id="sym-1560705"></a>

## FTabManager::GetTabPermissionList

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1206 · prototype

```
TSharedRef<FNamePermissionList> & FTabManager::GetTabPermissionList()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555667)

Комментарий исходника

```
Returns filter for additional control over available tabs
```

<a id="sym-1560706"></a>

## FTabManager::GetUIActionForTabSpawnerMenuEntry

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1208 · prototype

```
FUIAction FTabManager::GetUIActionForTabSpawnerMenuEntry(TSharedPtr<FTabSpawnerEntry> InTabMenuEntry)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555654)

<a id="sym-1560707"></a>

## FTabManager::CollectSpawners

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1211 · prototype

```
TArray<TWeakPtr<FTabSpawnerEntry>> FTabManager::CollectSpawners()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555637)

Комментарий исходника

```
Return an array of all tab spawners that should have menu items in the main menu.
```

<a id="sym-1560708"></a>

## FTabManager::FindTabSpawnerFor

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1214 · prototype

```
TSharedPtr<FTabSpawnerEntry> FTabManager::FindTabSpawnerFor(FName TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555710)

Комментарий исходника

```
Find a tab spawner by name.
```

<a id="sym-1560709"></a>

## FTabManager::FindTabSpawnerFor

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1217 · prototype

```
const TSharedPtr<const FTabSpawnerEntry> FTabManager::FindTabSpawnerFor(FName TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555711)

Комментарий исходника

```
Find a tab spawner by name.
```

<a id="sym-1560710"></a>

## FTabManager::HasSidebaredTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1220 · prototype

```
bool FTabManager::HasSidebaredTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555712)

Комментарий исходника

```
Return whether there are any temporarily sidebarred tabs *
```

<a id="sym-1560711"></a>

## FTabManager::HasPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1223 · prototype

```
UE_EXPERIMENTAL (5.7,"The panel drawer is still in development and might be removed. The api, implementation details and its form may change in near releases.")bool FTabManager::HasPanelDrawer(const TSharedPtr<SWindow> & ParentWindow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1560712"></a>

## FTabManager::IsPanelDrawerOpen

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1226 · prototype

```
UE_EXPERIMENTAL (5.7,"The panel drawer is still in development and might be removed. The api, implementation details and its form may change in near releases.")bool FTabManager::IsPanelDrawerOpen(const TSharedPtr<SWindow> & ParentWindow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1560713"></a>

## FTabManager::ClosePanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1229 · prototype

```
UE_EXPERIMENTAL (5.7,"The panel drawer is still in development and might be removed. The api, implementation details and its form may change in near releases.")void FTabManager::ClosePanelDrawer(const TSharedPtr<SWindow> & ParentWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560714"></a>

## FTabManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1232 · prototype

```
FTabManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPanelDrawerStateChanged,const FTabManager &)
```

Явное объявление · строки 1232–1232

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPanelDrawerStateChanged,const FTabManager &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560715"></a>

## FTabManager::RegisterOnPanelDrawerStateChanges

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1236 · prototype

```
FTabManager::RegisterOnPanelDrawerStateChanges(FOnPanelDrawerStateChanged::FDelegate && InDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560716"></a>

## FTabManager::UnregisterOnPanelDrawerStateChanges

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1240 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.7,"The panel drawer is still in devel1opment and might be removed. The api, implementation details and its form may change in near releases.")void FTabManager::UnregisterOnPanelDrawerStateChanges(FDelegateHandle InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560717"></a>

## FTabManager::InvokeTabForMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1243 · prototype

```
void FTabManager::InvokeTabForMenu(FName TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555656)

<a id="sym-1560718"></a>

## FTabManager::InsertDocumentTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1247 · prototype

```
void FTabManager::InsertDocumentTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab,bool bPlaySpawnAnim)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555657)

<a id="sym-1560719"></a>

## FTabManager::InsertDocumentTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1248 · prototype

```
void FTabManager::InsertDocumentTab(FName PlaceholderId,FName NewTabId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab,bool bPlaySpawnAnim)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555658)

<a id="sym-1560720"></a>

## FTabManager::OpenUnmanagedTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1250 · prototype

```
void FTabManager::OpenUnmanagedTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555659)

<a id="sym-1560721"></a>

## FTabManager::PopulateTabSpawnerMenu_Helper

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1252 · prototype

```
void FTabManager::PopulateTabSpawnerMenu_Helper(FMenuBuilder & PopulateMe,struct FPopulateTabSpawnerMenu_Args Args)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555633)

<a id="sym-1560722"></a>

## FTabManager::MakeSpawnerMenuEntry

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1254 · prototype

```
void FTabManager::MakeSpawnerMenuEntry(FMenuBuilder & PopulateMe,const TSharedPtr<FTabSpawnerEntry> & InSpawnerNode)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555634)

<a id="sym-1560723"></a>

## FTabManager::InvokeTab_Internal

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1256 · prototype

```
TSharedPtr<SDockTab> FTabManager::InvokeTab_Internal(const FTabId & TabId,bool bInvokeAsInactive=false,bool bForceOpenWindowIfNeeded=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555651)

<a id="sym-1560724"></a>

## FTabManager::FindLastTabInWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1259 · prototype

```
TSharedPtr<SDockTab> FTabManager::FindLastTabInWindow(TSharedPtr<SWindow> Window) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555685)

Комментарий исходника

```
Finds the last major or nomad tab in a particular window.
```

<a id="sym-1560725"></a>

## FTabManager::FindPotentiallyClosedTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1261 · prototype

```
TSharedPtr<SDockingTabStack> FTabManager::FindPotentiallyClosedTab(const FTabId & ClosedTabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555652)

<a id="sym-1560726"></a>

## FTabManager::New

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1265 · function

```
TSharedRef<FTabManager> FTabManager::New(const TSharedPtr<SDockTab> & InOwnerTab,const TSharedRef<FTabSpawner> & InNomadTabSpawner)
```

AST · строки 1265–1268

```
1267 Возвращает MakeShareable( new FTabManager(InOwnerTab, InNomadTabSpawner) )
```

<a id="sym-1560727"></a>

## FTabManager::FTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1270 · prototype

```
FTabManager::FTabManager(const TSharedPtr<SDockTab> & InOwnerTab,const TSharedRef<FTabManager::FTabSpawner> & InNomadTabSpawner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1560728"></a>

## FTabManager::RestoreArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1272 · prototype

```
TSharedPtr<SDockingArea> FTabManager::RestoreArea(const TSharedRef<FArea> & AreaToRestore,const TSharedPtr<SWindow> & InParentWindow,const bool bEmbedTitleAreaContent=false,const EOutputCanBeNullptr OutputCanBeNullptr=EOutputCanBeNullptr::Never,bool bForceOpenWindowIfNeeded=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555661)

<a id="sym-1560729"></a>

## FTabManager::RestoreArea_Helper

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1276 · prototype

```
TSharedPtr<class SDockingNode> FTabManager::RestoreArea_Helper(const TSharedRef<FLayoutNode> & LayoutNode,const TSharedPtr<SWindow> & ParentWindow,const bool bEmbedTitleAreaContent,FSidebarTabLists & OutSidebarTabs,const EOutputCanBeNullptr OutputCanBeNullptr=EOutputCanBeNullptr::Never,bool bForceOpenWindowIfNeeded=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555662)

<a id="sym-1560730"></a>

## FTabManager::CanRestoreSplitterContent

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1291 · prototype

```
bool FTabManager::CanRestoreSplitterContent(TArray<TSharedRef<class SDockingNode>> & DockingNodes,const TSharedRef<FSplitter> & SplitterNode,const TSharedPtr<SWindow> & ParentWindow,FSidebarTabLists & OutSidebarTabs,const EOutputCanBeNullptr OutputCanBeNullptr)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555663)

Комментарий исходника

```
Use CanRestoreSplitterContent + RestoreSplitterContent when the output of its internal RestoreArea_Helper can be a nullptr.
Usage example:
	TArray<TSharedRef<SDockingNode>> DockingNodes;
	if (CanRestoreSplitterContent(DockingNodes, SplitterNode, ParentWindow, OutputCanBeNullptr))
	{
		// Create SplitterWidget only if it will be filled with at least 1 DockingNodes
		TSharedRef<SDockingSplitter> SplitterWidget = SNew(SDockingSplitter, SplitterNode);
		// Restore content
		RestoreSplitterContent(DockingNodes, SplitterWidget);
	}
```

<a id="sym-1560731"></a>

## FTabManager::RestoreSplitterContent

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1292 · prototype

```
void FTabManager::RestoreSplitterContent(const TArray<TSharedRef<class SDockingNode>> & DockingNodes,const TSharedRef<class SDockingSplitter> & SplitterWidget)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555664)

<a id="sym-1560732"></a>

## FTabManager::RestoreSplitterContent

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1297 · prototype

```
void FTabManager::RestoreSplitterContent(const TSharedRef<FSplitter> & SplitterNode,const TSharedRef<class SDockingSplitter> & SplitterWidget,const TSharedPtr<SWindow> & ParentWindow,FSidebarTabLists & OutSidebarTabs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555665)

Комментарий исходника

```
Use this standalone RestoreSplitterContent when the output of its internal RestoreArea_Helper cannot be a nullptr.
```

<a id="sym-1560733"></a>

## FTabManager::IsValidTabForSpawning

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1299 · prototype

```
bool FTabManager::IsValidTabForSpawning(const FTab & SomeTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555668)

<a id="sym-1560734"></a>

## FTabManager::IsAllowedTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1300 · prototype

```
bool FTabManager::IsAllowedTab(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555669)

<a id="sym-1560735"></a>

## FTabManager::IsAllowedTabType

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1301 · prototype

```
bool FTabManager::IsAllowedTabType(const FName TabType) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555671)

<a id="sym-1560736"></a>

## FTabManager::SpawnTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1303 · prototype

```
TSharedPtr<SDockTab> FTabManager::SpawnTab(const FTabId & TabId,const TSharedPtr<SWindow> & ParentWindow,const bool bCanOutputBeNullptr=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555674)

<a id="sym-1560737"></a>

## FTabManager::FindTabInLiveAreas

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1305 · prototype

```
TSharedPtr<class SDockingTabStack> FTabManager::FindTabInLiveAreas(const FTabMatcher & TabMatcher) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555686)

<a id="sym-1560738"></a>

## FTabManager::FindTabInLiveArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1306 · prototype

```
TSharedPtr<class SDockingTabStack> FTabManager::FindTabInLiveArea(const FTabMatcher & TabMatcher,const TSharedRef<SDockingArea> & InArea)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555687)

<a id="sym-1560739"></a>

## FTabManager::HasAnyMatchingTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1308 · prototype

```
bool FTabManager::HasAnyMatchingTabs(const TSharedRef<FTabManager::FLayoutNode> & SomeNode,const TFunctionRef<bool (const FTab &)> & Matcher)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2975](symbols-1556.md#sym-1555689) · [строка 3066](symbols-1556.md#sym-1555697) · [строка 3076](symbols-1556.md#sym-1555699)

<a id="sym-1560740"></a>

## FTabManager::HasValidOpenTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1315 · prototype

```
bool FTabManager::HasValidOpenTabs(const TSharedRef<FTabManager::FLayoutNode> & SomeNode) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555697)

Комментарий исходника

```
It searches for valid and open tabs on SomeNode.
@return It returns true if there is at least a valid open tab in the input SomeNode.
```

<a id="sym-1560741"></a>

## FTabManager::GetAreaFromInitialLayoutWithTabType

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1322 · prototype

```
TSharedPtr<FArea> FTabManager::GetAreaFromInitialLayoutWithTabType(const FTabId & InTabIdToMatch) const
```

Комментарий исходника

```
Gets a TSharedPtr<FArea> with the given FTabId if present, else it return nullptr

@param InTabIdToMatch the const &FTabId for which to find the FArea
```

<a id="sym-1560742"></a>

## FTabManager::HasValidTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1325 · prototype

```
bool FTabManager::HasValidTabs(const TSharedRef<FTabManager::FLayoutNode> & SomeNode) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555699)

<a id="sym-1560743"></a>

## FTabManager::SetTabsTo

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1333 · prototype

```
void FTabManager::SetTabsTo(const TSharedRef<FTabManager::FLayoutNode> & SomeNode,const ETabState::Type NewTabState,const ETabState::Type OriginalTabState) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555701)

Комментарий исходника

```
It sets the desired (or all) tabs in the FTabManager::FLayoutNode to the desired value.
@param SomeNode The area whose tabs will be modified.
@param NewTabState The new TabState value.
@param OriginalTabState Only the tabs with this value will be modified. Use ETabState::AnyTab to modify them all.
```

<a id="sym-1560744"></a>

## FTabManager::OnTabForegrounded

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1338 · prototype

```
void FTabManager::OnTabForegrounded(const TSharedPtr<SDockTab> & NewForegroundTab,const TSharedPtr<SDockTab> & BackgroundedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555702)

Комментарий исходника

```
Notify the tab manager that the NewForegroundTab was brought to front and the BackgroundedTab was send to the background as a result.
```

<a id="sym-1560745"></a>

## FTabManager::OnTabRelocated

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1339 · prototype

```
void FTabManager::OnTabRelocated(const TSharedRef<SDockTab> & RelocatedTab,const TSharedPtr<SWindow> & NewOwnerWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555703)

<a id="sym-1560746"></a>

## FTabManager::OnTabOpening

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1340 · prototype

```
void FTabManager::OnTabOpening(const TSharedRef<SDockTab> & TabBeingOpened)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555704)

<a id="sym-1560747"></a>

## FTabManager::OnTabClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1341 · prototype

```
void FTabManager::OnTabClosing(const TSharedRef<SDockTab> & TabBeingClosed)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555705)

<a id="sym-1560748"></a>

## FTabManager::OnTabManagerClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1343 · prototype

```
void FTabManager::OnTabManagerClosing()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555706)

Комментарий исходника

```
Invoked when a tab manager is closing down.
```

<a id="sym-1560749"></a>

## FTabManager::CanCloseManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1345 · prototype

```
bool FTabManager::CanCloseManager(const TSet<TSharedRef<SDockTab>> & TabsToIgnore=TSet<TSharedRef<SDockTab>> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555707)

Комментарий исходника

```
Check these all tabs to see if it is OK to close them. Ignore the TabsToIgnore
```

<a id="sym-1560750"></a>

## FTabManager::GetAllStacks

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1347 · prototype

```
void FTabManager::GetAllStacks(const TSharedRef<SDockingArea> & InDockArea,TArray<TSharedRef<SDockingTabStack>> & OutTabStacks)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555708)

<a id="sym-1560751"></a>

## FTabManager::FindTabUnderNode

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1350 · prototype

```
TSharedPtr<FTabManager::FStack> FTabManager::FindTabUnderNode(const FTabMatcher & Matcher,const TSharedRef<FTabManager::FLayoutNode> & NodeToSearchUnder)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555709)

Комментарий исходника

```
@return the stack that is under NodeToSearchUnder and contains TabIdToFind; Invalid pointer if not found.
```

<a id="sym-1560752"></a>

## FTabManager::FindTabInCollapsedAreas

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1351 · prototype

```
int32 FTabManager::FindTabInCollapsedAreas(const FTabMatcher & Matcher)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555713)

<a id="sym-1560753"></a>

## FTabManager::RemoveTabFromCollapsedAreas

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1352 · prototype

```
void FTabManager::RemoveTabFromCollapsedAreas(const FTabMatcher & Matcher)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555714)

<a id="sym-1560754"></a>

## FTabManager::UpdateStats

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1355 · prototype

```
void FTabManager::UpdateStats()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555715)

Комментарий исходника

```
Called when tab(s) have been added or windows created
```

<a id="sym-1560755"></a>

## FTabManager::FinishRestore

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1358 · function

```
void FTabManager::FinishRestore()
```

Границы Ctags · строки 1358–1358

```
1358 Пустое тело функции.
```

<a id="sym-1560756"></a>

## FTabManager::GetDockingAreaForWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1364 · prototype

```
TSharedPtr<SDockingArea> FTabManager::GetDockingAreaForWindow(const TSharedRef<SWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555716)

Комментарий исходника

```
Search the docking area to see if we have one that is part of the window.
```

<a id="sym-1560757"></a>

## FTabManager::GetDockingAreaForPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1369 · prototype

```
TSharedPtr<SDockingArea> FTabManager::GetDockingAreaForPanelDrawer(const TSharedPtr<SWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555717)

Комментарий исходника

```
Search the docking area to see if we have one that is part of the window. With some customized Logic for the panel drawer.
```

<a id="sym-1560758"></a>

## FTabManager::GetRecordableStats

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1373 · prototype

```
void FTabManager::GetRecordableStats(int32 & OutTabCount,TArray<TSharedPtr<SWindow>> & OutUniqueParentWindows) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555718)

Комментарий исходника

```
Checks all dock areas and adds up the number of open tabs and unique parent windows in the manager
```

<a id="sym-1560759"></a>

## FTabManager::FixLayoutLoadingPrimaryArea

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1376 · prototype

```
void FTabManager::FixLayoutLoadingPrimaryArea(const TSharedRef<FArea> & InPrimaryArea)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555719)

Комментарий исходника

```
If the HomeScreen tab is enabled this will force the primary area to contain the HomeScreen and the LevelEditor next to each other otherwise it will just force the LevelEditor to be the first tab
```

<a id="sym-1560760"></a>

## FTabManager::AttemptToOpenTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1378 · prototype

```
TSharedPtr<SDockingTabStack> FTabManager::AttemptToOpenTab(const FTabId & ClosedTabId,bool bForceOpenWindowIfNeeded=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555653)

<a id="sym-1560761"></a>

## FTabManager::HasAnyTabWithTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1386 · prototype

```
bool FTabManager::HasAnyTabWithTabId(const TSharedRef<FTabManager::FLayoutNode> & SomeNode,const FName & InTabTypeToMatch) const
```

Комментарий исходника

```
Returns true if the given FLayoutNode contains a tab with the given FTabId.TabType

@param InTabTypeToMatch the given FTabId.TabType to look to see if this tab manager manages it
@param SomeNode the TSharedRef<FLayoutNode> in which to look for the tab with FTabId.TabType == InTabTypeToMatch
```

<a id="sym-1560762"></a>

## FTabManager::GetAreaForTabId

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1393 · prototype

```
TSharedRef<FArea> FTabManager::GetAreaForTabId(const FTabId & TabId)
```

Комментарий исходника

```
Given FTabId returns the proper TSharedRef<FArea> to load it

@param TabId the FTabId for which to find the FArea
```

<a id="sym-1560763"></a>

## FTabManager::GetTabLabelBasedOnSpawner

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1396 · prototype

```
FText FTabManager::GetTabLabelBasedOnSpawner(const TSharedPtr<FTabSpawnerEntry> & InSpawnerEntry) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555693)

Комментарий исходника

```
Based on if the tab can have a hidden display name it will return the correct Label to use for the tab
```

<a id="sym-1560764"></a>

## FTabManager::InvokeTab_CanInvokeTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1399 · prototype

```
bool FTabManager::InvokeTab_CanInvokeTab(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555648)

Комментарий исходника

```
Does the shared logic between InvokeTab_Internal and InvokeTabInPanelDrawer
```

<a id="sym-1560765"></a>

## FTabManager::InvokeTab_FindOrReuseExistingTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1400 · prototype

```
TSharedPtr<SDockTab> FTabManager::InvokeTab_FindOrReuseExistingTab(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555649)

<a id="sym-1560766"></a>

## FTabManager::InvokeTab_DrawAttentionToTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1401 · prototype

```
void FTabManager::InvokeTab_DrawAttentionToTab(const TSharedPtr<SDockTab> & InvokedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555650)

<a id="sym-1560767"></a>

## FTabManager::InvokeTabInPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1403 · prototype

```
TSharedPtr<SDockTab> FTabManager::InvokeTabInPanelDrawer(const FTabId & TabId,bool bToggleIfActiveInDrawer,const TSharedPtr<SWindow> & ParentWindow,bool bForceInDrawerPanel)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555678)

<a id="sym-1560768"></a>

## FTabManager::CanInvokeInPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1406 · prototype

```
bool FTabManager::CanInvokeInPanelDrawer(const FTabId & TabId,const TSharedPtr<SDockingArea> & DockingArea,TSharedPtr<SDockTab> & OutTab,bool bForceInDrawerPanel)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555679)

Комментарий исходника

```
Check if the tab can be invoked in a PanelDrawer, also return the tab since we need it to do some test
```

<a id="sym-1560769"></a>

## FTabManager::SetTabInPanelDrawer

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1409 · prototype

```
void FTabManager::SetTabInPanelDrawer(const TSharedPtr<SDockTab> & InTab,const TSharedPtr<SDockingArea> & TargetDockingArea,const TSharedPtr<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555680)

Комментарий исходника

```
Find the right area to host the tab and setup its PanelDrawer to host the tab
```

<a id="sym-1560770"></a>

## FTabManager::OnPanelDrawerStateChanged

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1412 · prototype

```
void FTabManager::OnPanelDrawerStateChanged() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555681)

Комментарий исходника

```
Broadcasted when a PanelDrawer is opened or closed
```

<a id="sym-1560771"></a>

## FTabManager::RemoveFromHiddenPanelDrawerTabs

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1415 · prototype

```
bool FTabManager::RemoveFromHiddenPanelDrawerTabs(TSharedPtr<SDockTab> ExistingTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555682)

Комментарий исходника

```
Remove the tab from keep alive list of the PanelDrawers. Return true if found in the PanelDrawer keep alive
```

<a id="sym-1560772"></a>

## FTabManager::HandleClosingAreaPanelDrawerData

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1418 · prototype

```
void FTabManager::HandleClosingAreaPanelDrawerData(const TSharedPtr<SDockingArea> & ClosingDockingArea)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555683)

Комментарий исходника

```
Transfer the KeepAlive tab to TabManager and clean the PanelDrawer data
```

<a id="sym-1560773"></a>

## FTabManager::HasTabSpawnerFor

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1424 · prototype

```
bool FTabManager::HasTabSpawnerFor(FName TabId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1560774"></a>

## FTabManager::GetDefaultTabWindowSize

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1471 · prototype

```
FVector2D FTabManager::GetDefaultTabWindowSize(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555688)

Комментарий исходника

```
Returns the default window size for the TabId, or the fallback window size if it wasn't registered
```

<a id="sym-1560775"></a>

## FGlobalTabmanager::Get

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1530 · prototype

```
const TSharedRef<FGlobalTabmanager> & FGlobalTabmanager::Get()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555722)

<a id="sym-1560776"></a>

## FGlobalTabmanager::OnActiveTabChanged_Subscribe

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1533 · prototype

```
FDelegateHandle FGlobalTabmanager::OnActiveTabChanged_Subscribe(const FOnActiveTabChanged::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555727)

Комментарий исходника

```
Subscribe to notifications about the active tab changing
```

<a id="sym-1560777"></a>

## FGlobalTabmanager::OnActiveTabChanged_Unsubscribe

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1536 · prototype

```
void FGlobalTabmanager::OnActiveTabChanged_Unsubscribe(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555728)

Комментарий исходника

```
Unsubscribe to notifications about the active tab changing
```

<a id="sym-1560778"></a>

## FGlobalTabmanager::OnTabForegrounded_Subscribe

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1539 · prototype

```
FDelegateHandle FGlobalTabmanager::OnTabForegrounded_Subscribe(const FOnActiveTabChanged::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555729)

Комментарий исходника

```
Subscribe to notifications about a foreground tab changing
```

<a id="sym-1560779"></a>

## FGlobalTabmanager::OnTabForegrounded_Unsubscribe

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1542 · prototype

```
void FGlobalTabmanager::OnTabForegrounded_Unsubscribe(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555730)

Комментарий исходника

```
Unsubscribe to notifications about a foreground tab changing
```

<a id="sym-1560780"></a>

## FGlobalTabmanager::GetActiveTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1545 · prototype

```
TSharedPtr<SDockTab> FGlobalTabmanager::GetActiveTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555731)

Комментарий исходника

```
@return the currently active tab; NULL pointer if there is no active tab
```

<a id="sym-1560781"></a>

## FGlobalTabmanager::CanSetAsActiveTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1548 · prototype

```
bool FGlobalTabmanager::CanSetAsActiveTab(const TSharedPtr<SDockTab> & Tab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555732)

Комментарий исходника

```
Can the manager activate this Tab as the new active tab?
```

<a id="sym-1560782"></a>

## FGlobalTabmanager::SetActiveTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1551 · prototype

```
void FGlobalTabmanager::SetActiveTab(const TSharedPtr<SDockTab> & NewActiveTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555733)

Комментарий исходника

```
Activate the NewActiveTab. If NewActiveTab is NULL, the active tab is cleared.
```

<a id="sym-1560783"></a>

## FGlobalTabmanager::RegisterNomadTabSpawner

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1561 · prototype

```
FTabSpawnerEntry & FGlobalTabmanager::RegisterNomadTabSpawner(const FName TabId,const FOnSpawnTab & OnSpawnTab,const FCanSpawnTab & CanSpawnTab=FCanSpawnTab ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555734)

Комментарий исходника

```
Register a new nomad tab spawner with the tab manager. The spawner will be called when anyone calls InvokeTab().
A nomad tab is a tab that can be placed with major tabs or minor tabs in any tab well.
@param TabId The TabId to register the spawner for.
@param OnSpawnTab The callback that will be used to spawn the tab.
@param CanSpawnTab The callback that will be used to ask if spawning the tab is allowed.
@return The registration entry for the spawner.
```

<a id="sym-1560784"></a>

## FGlobalTabmanager::UnregisterNomadTabSpawner

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1563 · prototype

```
void FGlobalTabmanager::UnregisterNomadTabSpawner(const FName TabId)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555735)

<a id="sym-1560785"></a>

## FGlobalTabmanager::SetApplicationTitle

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1565 · prototype

```
void FGlobalTabmanager::SetApplicationTitle(const FText & AppTitle)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555736)

<a id="sym-1560786"></a>

## FGlobalTabmanager::GetApplicationTitle

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1567 · prototype

```
const FText & FGlobalTabmanager::GetApplicationTitle() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555737)

<a id="sym-1560787"></a>

## FGlobalTabmanager::New

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1569 · function

```
TSharedRef<FGlobalTabmanager> FGlobalTabmanager::New()
```

AST · строки 1569–1572

```
1571 Возвращает MakeShareable( new FGlobalTabmanager() )
```

<a id="sym-1560788"></a>

## FGlobalTabmanager::CanCloseManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1574 · prototype

```
bool FGlobalTabmanager::CanCloseManager(const TSet<TSharedRef<SDockTab>> & TabsToIgnore=TSet<TSharedRef<SDockTab>> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555738)

<a id="sym-1560789"></a>

## FGlobalTabmanager::GetMajorTabForTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1577 · prototype

```
TSharedPtr<SDockTab> FGlobalTabmanager::GetMajorTabForTabManager(const TSharedRef<FTabManager> & ChildManager)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555739)

Комментарий исходника

```
Gets the major tab for the manager
```

<a id="sym-1560790"></a>

## FGlobalTabmanager::GetTabManagerForMajorTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1583 · prototype

```
TSharedPtr<FTabManager> FGlobalTabmanager::GetTabManagerForMajorTab(const TSharedPtr<SDockTab> DockTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555740)

Комментарий исходника

```
Gets the tab manager that a major tab owns. The returned tab manager is the tab manager that manages the minor tabs for a major tab.
Note: this is not the same as DockTab->GetTabManager(). That function returns the tab manager the major tab is in
```

<a id="sym-1560791"></a>

## FGlobalTabmanager::GetSubTabManagerForWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1588 · prototype

```
TSharedPtr<FTabManager> FGlobalTabmanager::GetSubTabManagerForWindow(const TSharedRef<SWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555741)

Комментарий исходника

```
Get the tab manager that manage the minor tabs for a window if there is one
```

<a id="sym-1560792"></a>

## FGlobalTabmanager::DrawAttentionToTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1591 · prototype

```
void FGlobalTabmanager::DrawAttentionToTabManager(const TSharedRef<FTabManager> & ChildManager)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555742)

Комментарий исходника

```
Draw the user's attention to a child tab manager
```

<a id="sym-1560793"></a>

## FGlobalTabmanager::NewTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1593 · prototype

```
TSharedRef<FTabManager> FGlobalTabmanager::NewTabManager(const TSharedRef<SDockTab> & InOwnerTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555743)

<a id="sym-1560794"></a>

## FGlobalTabmanager::UpdateMainMenu

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1600 · prototype

```
void FGlobalTabmanager::UpdateMainMenu(const TSharedRef<SDockTab> & ForTab,bool const bForce)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555745)

Комментарий исходника

```
Update the native, global menu bar if it is being used for a specific tab managed by the global tab manager.
@param ForTab The tab to update the main menu.
@param bForce Used to force an update even if the parent window doesn't contain the widget with keyboard focus.
```

<a id="sym-1560795"></a>

## FGlobalTabmanager::SaveAllVisualState

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1603 · prototype

```
void FGlobalTabmanager::SaveAllVisualState()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555746)

Комментарий исходника

```
Persist and serialize the layout of every TabManager and the custom visual state of every Tab.
```

<a id="sym-1560796"></a>

## FGlobalTabmanager::SetRootWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1606 · prototype

```
void FGlobalTabmanager::SetRootWindow(const TSharedRef<SWindow> InRootWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555747)

Комментарий исходника

```
Provide a window under which all other windows in this application should nest.
```

<a id="sym-1560797"></a>

## FGlobalTabmanager::GetRootWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1609 · prototype

```
TSharedPtr<SWindow> FGlobalTabmanager::GetRootWindow() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555748)

Комментарий исходника

```
The window under which all other windows in our app nest; might be null
```

<a id="sym-1560798"></a>

## FGlobalTabmanager::AddLegacyTabType

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1612 · prototype

```
void FGlobalTabmanager::AddLegacyTabType(FName InLegacyTabType,FName InNewTabType)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555749)

Комментарий исходника

```
Adds a legacy tab type to the tab type redirection map so tabs loaded with this type will be automatically converted to the new type
```

<a id="sym-1560799"></a>

## FGlobalTabmanager::IsLegacyTabType

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1615 · prototype

```
bool FGlobalTabmanager::IsLegacyTabType(FName InTabType) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555750)

Комментарий исходника

```
Returns true if the specified tab type is registered as a legacy tab
```

<a id="sym-1560800"></a>

## FGlobalTabmanager::GetTabTypeForPotentiallyLegacyTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1618 · prototype

```
FName FGlobalTabmanager::GetTabTypeForPotentiallyLegacyTab(FName InTabType) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555751)

Комментарий исходника

```
If the specified TabType is deprecated, returns the new replacement tab type. Otherwise, returns InTabType
```

<a id="sym-1560801"></a>

## FGlobalTabmanager::GetMaximumTabCount

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1621 · function

```
int32 FGlobalTabmanager::GetMaximumTabCount() const
```

AST · строки 1621–1621

```
1621 Возвращает AllTabsMaxCount
```

<a id="sym-1560802"></a>

## FGlobalTabmanager::GetMaximumWindowCount

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1624 · function

```
int32 FGlobalTabmanager::GetMaximumWindowCount() const
```

AST · строки 1624–1624

```
1624 Возвращает AllAreasWindowMaxCount
```

<a id="sym-1560803"></a>

## FGlobalTabmanager::SetCanSavePersistentLayouts

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1627 · prototype

```
void FGlobalTabmanager::SetCanSavePersistentLayouts(bool bInCanSavePersistentLayouts)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555760)

Комментарий исходника

```
Sets whether or not any layouts ( across all tab managers ) can be saved at this time.
```

<a id="sym-1560804"></a>

## FGlobalTabmanager::CanSavePersistentLayouts

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1630 · prototype

```
bool FGlobalTabmanager::CanSavePersistentLayouts() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555761)

Комментарий исходника

```
Returns true if any layouts ( across all tab managers ) can be saved at this time.
```

<a id="sym-1560805"></a>

## FGlobalTabmanager::SetProxyTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1632 · prototype

```
void FGlobalTabmanager::SetProxyTabManager(TSharedPtr<FProxyTabmanager> InProxyTabManager)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555762)

<a id="sym-1560806"></a>

## FGlobalTabmanager::GetShouldUseMiddleEllipsisForDockTabLabel

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1635 · prototype

```
bool FGlobalTabmanager::GetShouldUseMiddleEllipsisForDockTabLabel() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555723)

Комментарий исходника

```
Get if the DockTab label should use the MiddleEllipsis overflow policy
```

<a id="sym-1560807"></a>

## FGlobalTabmanager::SetShouldUseMiddleEllipsisForDockTabLabel

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1638 · prototype

```
void FGlobalTabmanager::SetShouldUseMiddleEllipsisForDockTabLabel(const bool bInShouldUseMiddleEllipsis)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555724)

Комментарий исходника

```
Set whether the DockTab label should use the MiddleEllipsis overflow policy
```

<a id="sym-1560808"></a>

## FGlobalTabmanager::DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1640 · prototype

```
FGlobalTabmanager::DECLARE_DELEGATE(FOnOverrideDockableAreaRestore)
```

Явное объявление · строки 1640–1640

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOverrideDockableAreaRestore). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1560809"></a>

## FGlobalTabmanager::GetDockableWindows

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1648 · prototype

```
TArray<TSharedPtr<SWindow>> FGlobalTabmanager::GetDockableWindows() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555725)

Комментарий исходника

```
Get all dockable windows managed by this tab manager
@return Array of all windows that contain dock areas
```

<a id="sym-1560810"></a>

## FGlobalTabmanager::GetDockableWindowMajorTabsInfo

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1667 · prototype

```
FWindowMajorTabsInfo FGlobalTabmanager::GetDockableWindowMajorTabsInfo(const TSharedRef<SWindow> & InWindow) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555726)

Комментарий исходника

```
Get all major (top-level) tabs info for a specific window
@param InWindow The window to query info from
@return Window tabs info struct
```

<a id="sym-1560811"></a>

## FGlobalTabmanager::OnTabForegrounded

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1670 · prototype

```
void FGlobalTabmanager::OnTabForegrounded(const TSharedPtr<SDockTab> & NewForegroundTab,const TSharedPtr<SDockTab> & BackgroundedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555752)

<a id="sym-1560812"></a>

## FGlobalTabmanager::OnTabRelocated

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1671 · prototype

```
void FGlobalTabmanager::OnTabRelocated(const TSharedRef<SDockTab> & RelocatedTab,const TSharedPtr<SWindow> & NewOwnerWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555754)

<a id="sym-1560813"></a>

## FGlobalTabmanager::OnTabClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1672 · prototype

```
void FGlobalTabmanager::OnTabClosing(const TSharedRef<SDockTab> & TabBeingClosed)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555755)

<a id="sym-1560814"></a>

## FGlobalTabmanager::UpdateStats

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1673 · prototype

```
void FGlobalTabmanager::UpdateStats()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555757)

<a id="sym-1560815"></a>

## FGlobalTabmanager::OpenUnmanagedTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1675 · prototype

```
void FGlobalTabmanager::OpenUnmanagedTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555758)

<a id="sym-1560816"></a>

## FGlobalTabmanager::FinishRestore

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1677 · prototype

```
void FGlobalTabmanager::FinishRestore()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555759)

<a id="sym-1560817"></a>

## FGlobalTabmanager::OnTabManagerClosing

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1680 · prototype

```
void FGlobalTabmanager::OnTabManagerClosing()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555756)

<a id="sym-1560818"></a>

## FGlobalTabmanager::SetInitialLayoutSP

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1688 · prototype

```
void FGlobalTabmanager::SetInitialLayoutSP(TSharedPtr<FTabManager::FLayout> InLayout)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555694)

Комментарий исходника

```
Sets the initial layout shared pointer, which can be used later to get the current layout for tabs which were not
spawned on initialization

@param InLayout the FLayout which was loaded at layout load time
```

<a id="sym-1560819"></a>

## FGlobalTabmanager::GetInitialLayoutSP

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1694 · prototype

```
TSharedPtr<FTabManager::FLayout> FGlobalTabmanager::GetInitialLayoutSP()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555695)

Комментарий исходника

```
Gets the initial layout shared pointer, which can be used later to get the current layout for tabs which were not
spawned on initialization
```

<a id="sym-1560820"></a>

## FGlobalTabmanager::RelocatePanelDrawerNomadTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1699 · prototype

```
void FGlobalTabmanager::RelocatePanelDrawerNomadTab(FTabAndManagerForDrawer ForegroundTabAndSubManager,FTabAndManagerForDrawer BackgroundedTabAndSubManager)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555753)

<a id="sym-1560821"></a>

## FGlobalTabmanager::FSubTabManager::FSubTabManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1707 · function

```
FGlobalTabmanager::FSubTabManager::FSubTabManager(const TSharedRef<SDockTab> & InMajorTab,const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1707–1711

```
1708 Инициализирует — : MajorTab( InMajorTab ) , TabManager( InTabManager )
1710 Пустое тело функции.
```

<a id="sym-1560822"></a>

## FGlobalTabmanager::FindByTab::FindByTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1719 · function

```
FGlobalTabmanager::FindByTab::FindByTab(const TSharedRef<SDockTab> & InTabToFind)
```

AST · строки 1719–1722

```
1720 Инициализирует — : TabToFind(InTabToFind)
1721 Пустое тело функции.
```

<a id="sym-1560823"></a>

## FGlobalTabmanager::FindByTab::operator ()

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1724 · function

```
bool FGlobalTabmanager::FindByTab::operator ()(const FGlobalTabmanager::FSubTabManager & TabManagerPair) const
```

AST · строки 1724–1727

```
1726 Возвращает TabManagerPair.TabManager.IsValid() && TabManagerPair.MajorTab.IsValid() && TabManagerPair.MajorTab.Pin() == TabToFind
```

<a id="sym-1560824"></a>

## FGlobalTabmanager::FindByManager::FindByManager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1734 · function

```
FGlobalTabmanager::FindByManager::FindByManager(const TSharedRef<FTabManager> & InManagerToFind)
```

AST · строки 1734–1737

```
1735 Инициализирует — : ManagerToFind(InManagerToFind)
1736 Пустое тело функции.
```

<a id="sym-1560825"></a>

## FGlobalTabmanager::FindByManager::operator ()

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1739 · function

```
bool FGlobalTabmanager::FindByManager::operator ()(const FGlobalTabmanager::FSubTabManager & TabManagerPair) const
```

AST · строки 1739–1742

```
1741 Возвращает TabManagerPair.TabManager.IsValid() && TabManagerPair.MajorTab.IsValid() && TabManagerPair.TabManager.Pin() == ManagerToFind
```

<a id="sym-1560826"></a>

## FGlobalTabmanager::FGlobalTabmanager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1747 · function

```
FGlobalTabmanager::FGlobalTabmanager()
```

AST · строки 1747–1753

```
1748 Инициализирует — : FTabManager( TSharedPtr<SDockTab>(), MakeShareable( new FTabSpawner() ) ) , AllTabsMaxCount(0) , AllAreasWindowMaxCount(0) , bCanSavePersistentLayouts(true)
1752 Пустое тело функции.
```

<a id="sym-1560827"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1793 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FIsTabSupportedEvent,FTabId,bool &)
```

Явное объявление · строки 1793–1793

```
Объявляет многоадресный делегат. Аргументы объявления — (FIsTabSupportedEvent,FTabId,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1560828"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1794 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTabEvent,TSharedPtr<SDockTab>)
```

Явное объявление · строки 1794–1794

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTabEvent,TSharedPtr<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560829"></a>

## FProxyTabmanager::FProxyTabmanager

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1801 · function

```
FProxyTabmanager::FProxyTabmanager(TSharedRef<SWindow> InParentWindow)
```

AST · строки 1801–1806

```
1802 Инициализирует — : FTabManager(TSharedPtr<SDockTab>(), MakeShareable(new FTabSpawner())) , ParentWindow(InParentWindow)
1805 Записывает в bCanDoDragOperation значение false
```

<a id="sym-1560830"></a>

## FProxyTabmanager::OpenUnmanagedTab

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1808 · prototype

```
void FProxyTabmanager::OpenUnmanagedTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555764)

<a id="sym-1560831"></a>

## FProxyTabmanager::DrawAttention

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1809 · prototype

```
void FProxyTabmanager::DrawAttention(const TSharedRef<SDockTab> & TabToHighlight)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555765)

<a id="sym-1560832"></a>

## FProxyTabmanager::IsTabSupported

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1811 · prototype

```
bool FProxyTabmanager::IsTabSupported(const FTabId TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555763)

<a id="sym-1560833"></a>

## FProxyTabmanager::SetParentWindow

Source/Runtime/Slate/Public/Framework/Docking/TabManager.h, строка 1812 · prototype

```
void FProxyTabmanager::SetParentWindow(TSharedRef<SWindow> InParentWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555766)

<a id="sym-1560834"></a>

## FWorkspaceItem::FWorkspaceItemSort::operator ()

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 17 · function

```
bool FWorkspaceItem::FWorkspaceItemSort::operator ()(const TSharedRef<FWorkspaceItem> A,const TSharedRef<FWorkspaceItem> B) const
```

AST · строки 17–31

```
19 Если ( A->GetChildItems().Num() > 0 )
21   Если ( B->GetChildItems().Num() == 0 )
23     Возвращает true
26 Иначе
26   Если ( B->GetChildItems().Num() > 0 )
28     Возвращает false
30 Возвращает ( A->GetDisplayName().CompareTo( B->GetDisplayName() ) == -1 )
```

<a id="sym-1560835"></a>

## FWorkspaceItem::NewGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 35 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::NewGroup(const FText & DisplayName,const FSlateIcon & Icon=FSlateIcon (),const bool bSortChildren=false)
```

AST · строки 35–38

```
37 Возвращает MakeShared<FWorkspaceItem>(NAME_None, DisplayName, Icon, bSortChildren)
```

<a id="sym-1560836"></a>

## FWorkspaceItem::NewGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 40 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::NewGroup(const FName & Name,const FText & DisplayName,const FSlateIcon & Icon=FSlateIcon (),const bool bSortChildren=false)
```

AST · строки 40–43

```
42 Возвращает MakeShared<FWorkspaceItem>(Name, DisplayName, Icon, bSortChildren)
```

<a id="sym-1560837"></a>

## FWorkspaceItem::NewGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 45 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::NewGroup(const FText & DisplayName,const FText & TooltipText,const FSlateIcon & Icon=FSlateIcon (),const bool bSortChildren=false)
```

AST · строки 45–48

```
47 Возвращает MakeShared<FWorkspaceItem>(NAME_None, DisplayName, TooltipText, Icon, bSortChildren)
```

<a id="sym-1560838"></a>

## FWorkspaceItem::NewGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 50 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::NewGroup(const FName & Name,const FText & DisplayName,const FText & TooltipText,const FSlateIcon & Icon=FSlateIcon (),const bool bSortChildren=false)
```

AST · строки 50–53

```
52 Возвращает MakeShared<FWorkspaceItem>(Name, DisplayName, TooltipText, Icon, bSortChildren)
```

<a id="sym-1560839"></a>

## FWorkspaceItem::AddGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 55 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::AddGroup(const FText & InDisplayName,const FSlateIcon & InIcon=FSlateIcon (),const bool InSortChildren=false)
```

AST · строки 55–60

```
57 Объявляет — TSharedRef<FWorkspaceItem> NewItem = FWorkspaceItem::NewGroup(NAME_None, InDisplayName, InIcon, InSortChildren);
58 Вызывает AddItem( NewItem )
59 Возвращает NewItem
```

<a id="sym-1560840"></a>

## FWorkspaceItem::AddGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 62 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::AddGroup(const FName & InName,const FText & InDisplayName,const FSlateIcon & InIcon=FSlateIcon (),const bool InSortChildren=false)
```

AST · строки 62–67

```
64 Объявляет — TSharedRef<FWorkspaceItem> NewItem = FWorkspaceItem::NewGroup(InName, InDisplayName, InIcon, InSortChildren);
65 Вызывает AddItem( NewItem )
66 Возвращает NewItem
```

<a id="sym-1560841"></a>

## FWorkspaceItem::AddGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 69 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::AddGroup(const FText & InDisplayName,const FText & InTooltipText,const FSlateIcon & InIcon=FSlateIcon (),const bool InSortChildren=false)
```

AST · строки 69–74

```
71 Объявляет — TSharedRef<FWorkspaceItem> NewItem = FWorkspaceItem::NewGroup(NAME_None, InDisplayName, InTooltipText, InIcon, InSortChildren);
72 Вызывает AddItem( NewItem )
73 Возвращает NewItem
```

<a id="sym-1560842"></a>

## FWorkspaceItem::AddGroup

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 76 · function

```
TSharedRef<FWorkspaceItem> FWorkspaceItem::AddGroup(const FName & InName,const FText & InDisplayName,const FText & InTooltipText,const FSlateIcon & InIcon=FSlateIcon (),const bool InSortChildren=false)
```

AST · строки 76–81

```
78 Объявляет — TSharedRef<FWorkspaceItem> NewItem = FWorkspaceItem::NewGroup(InName, InDisplayName,InTooltipText, InIcon, InSortChildren);
79 Вызывает AddItem( NewItem )
80 Возвращает NewItem
```

<a id="sym-1560843"></a>

## FWorkspaceItem::GetFName

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 83 · function

```
const FName FWorkspaceItem::GetFName() const
```

Возвращает результат NameAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает NameAttribute.Get()
```

<a id="sym-1560844"></a>

## FWorkspaceItem::GetDisplayName

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 88 · function

```
const FText & FWorkspaceItem::GetDisplayName() const
```

Возвращает результат DisplayNameAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–91

```
90 Возвращает DisplayNameAttribute.Get()
```

<a id="sym-1560845"></a>

## FWorkspaceItem::GetTooltipText

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 93 · function

```
const FText & FWorkspaceItem::GetTooltipText() const
```

Возвращает результат TooltipTextAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–96

```
95 Возвращает TooltipTextAttribute.Get()
```

<a id="sym-1560846"></a>

## FWorkspaceItem::GetIcon

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 98 · function

```
const FSlateIcon & FWorkspaceItem::GetIcon() const
```

Границы Ctags · строки 98–101

```
100 Возвращает Icon
```

<a id="sym-1560847"></a>

## FWorkspaceItem::GetChildItems

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 103 · function

```
const TArray<TSharedRef<FWorkspaceItem>> & FWorkspaceItem::GetChildItems() const
```

Границы Ctags · строки 103–106

```
105 Возвращает ChildItems
```

<a id="sym-1560848"></a>

## FWorkspaceItem::AddItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 108 · function

```
void FWorkspaceItem::AddItem(const TSharedRef<FWorkspaceItem> & ItemToAdd)
```

AST · строки 108–124

```
110 Записывает в ItemToAdd->ParentItem значение SharedThis(this)
111 Вызывает ChildItems.Add( ItemToAdd )
114 Если ( bSortChildren )
116   Вызывает SortChildren()
120 Если ( ChildItems.Num() == 1 && ParentItem.IsValid() && ParentItem.Pin()->bSortChildren )
122   Вызывает ParentItem.Pin()->SortChildren()
```

<a id="sym-1560849"></a>

## FWorkspaceItem::RemoveItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 126 · function

```
void FWorkspaceItem::RemoveItem(const TSharedRef<FWorkspaceItem> & ItemToRemove)
```

Передаёт управление ChildItems.Remove с аргументами ItemToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает ChildItems.Remove(ItemToRemove)
```

<a id="sym-1560850"></a>

## FWorkspaceItem::ClearItems

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 131 · function

```
void FWorkspaceItem::ClearItems()
```

Передаёт управление ChildItems.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает ChildItems.Reset()
```

<a id="sym-1560851"></a>

## FWorkspaceItem::SortChildren

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 136 · function

```
void FWorkspaceItem::SortChildren()
```

AST · строки 136–139

```
138 Вызывает ChildItems.Sort( FWorkspaceItemSort() )
```

<a id="sym-1560852"></a>

## FWorkspaceItem::AsSpawnerEntry

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 141 · function

```
TSharedPtr<FTabSpawnerEntry> FWorkspaceItem::AsSpawnerEntry()
```

AST · строки 141–144

```
143 Возвращает TSharedPtr<FTabSpawnerEntry>()
```

<a id="sym-1560853"></a>

## FWorkspaceItem::GetParent

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 147 · function

```
TSharedPtr<FWorkspaceItem> FWorkspaceItem::GetParent() const
```

Возвращает результат ParentItem.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает ParentItem.Pin()
```

<a id="sym-1560854"></a>

## FWorkspaceItem::HasChildrenIn

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 152 · function

```
bool FWorkspaceItem::HasChildrenIn(const TArray<TWeakPtr<FTabSpawnerEntry>> & AllowedSpawners)
```

AST · строки 152–170

```
156 Объявляет — const TSharedPtr<FTabSpawnerEntry> ThisAsSpawnerEntry = this->AsSpawnerEntry();
157 Объявляет — bool bIsGroupPopulated = ThisAsSpawnerEntry.IsValid() && AllowedSpawners.Contains(ThisAsSpawnerEntry.ToSharedRef());
160 Цикл — for ( int32 ChildIndex=0; !bIsGroupPopulated && ChildIndex < ChildItems.Num(); ++ChildIndex )
162   Объявляет — const TSharedRef<FWorkspaceItem>& ChildItem = ChildItems[ChildIndex];
163   Если ( ChildItem->HasChildrenIn(AllowedSpawners) )
165     Записывает в bIsGroupPopulated значение true
169 Возвращает bIsGroupPopulated
```

<a id="sym-1560855"></a>

## FWorkspaceItem::~FWorkspaceItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 173 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FWorkspaceItem::~FWorkspaceItem()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560856"></a>

## FWorkspaceItem::FWorkspaceItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 177 · function

```
FWorkspaceItem::FWorkspaceItem(const FText & InDisplayName,const FSlateIcon & InIcon,const bool bInSortChildren)
```

AST · строки 177–183

```
178 Инициализирует — : Icon(InIcon) , NameAttribute(NAME_None) , DisplayNameAttribute(InDisplayName) , bSortChildren(bInSortChildren)
182 Пустое тело функции.
```

<a id="sym-1560857"></a>

## FWorkspaceItem::FWorkspaceItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 185 · function

```
FWorkspaceItem::FWorkspaceItem(const FName & InName,const FText & InDisplayName,const FSlateIcon & InIcon,const bool bInSortChildren)
```

AST · строки 185–191

```
186 Инициализирует — : Icon(InIcon) , NameAttribute(InName) , DisplayNameAttribute(InDisplayName) , bSortChildren(bInSortChildren)
190 Пустое тело функции.
```

<a id="sym-1560858"></a>

## FWorkspaceItem::FWorkspaceItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 193 · function

```
FWorkspaceItem::FWorkspaceItem(const FText & InDisplayName,const FText & InTooltipText,const FSlateIcon & InIcon,const bool bInSortChildren)
```

AST · строки 193–200

```
194 Инициализирует — : Icon(InIcon) , NameAttribute(NAME_None) , DisplayNameAttribute(InDisplayName) , TooltipTextAttribute(InTooltipText) , bSortChildren(bInSortChildren)
199 Пустое тело функции.
```

<a id="sym-1560859"></a>

## FWorkspaceItem::FWorkspaceItem

Source/Runtime/Slate/Public/Framework/Docking/WorkspaceItem.h, строка 202 · function

```
FWorkspaceItem::FWorkspaceItem(const FName & InName,const FText & InDisplayName,const FText & InTooltipText,const FSlateIcon & InIcon,const bool bInSortChildren)
```

AST · строки 202–209

```
203 Инициализирует — : Icon(InIcon) , NameAttribute(InName) , DisplayNameAttribute(InDisplayName) , TooltipTextAttribute(InTooltipText) , bSortChildren(bInSortChildren)
208 Пустое тело функции.
```

<a id="sym-1560860"></a>

## IScrollableWidget::~IScrollableWidget

Source/Runtime/Slate/Public/Framework/Layout/IScrollableWidget.h, строка 13 · prototype

```
IScrollableWidget::~IScrollableWidget()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560861"></a>

## IScrollableWidget::GetScrollDistance

Source/Runtime/Slate/Public/Framework/Layout/IScrollableWidget.h, строка 16 · prototype

```
FVector2D IScrollableWidget::GetScrollDistance()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560862"></a>

## IScrollableWidget::GetScrollDistanceRemaining

Source/Runtime/Slate/Public/Framework/Layout/IScrollableWidget.h, строка 19 · prototype

```
FVector2D IScrollableWidget::GetScrollDistanceRemaining()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560863"></a>

## IScrollableWidget::GetScrollWidget

Source/Runtime/Slate/Public/Framework/Layout/IScrollableWidget.h, строка 22 · prototype

```
TSharedRef<class SWidget> IScrollableWidget::GetScrollWidget()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560864"></a>

## FInertialScrollManager::FInertialScrollManager

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 23 · prototype

```
FInertialScrollManager::FInertialScrollManager(double SampleTimeout=0.1f)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555785)

Комментарий исходника

```
Constructor
@param ScrollDecceleration	The acceleration against the velocity causing it to decay.
@param SampleTimeout		Samples older than this amount of time will be discarded.
```

<a id="sym-1560865"></a>

## FInertialScrollManager::AddScrollSample

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 26 · prototype

```
void FInertialScrollManager::AddScrollSample(float Delta,double CurrentTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555786)

Комментарий исходника

```
Adds a scroll velocity sample to help calculate a smooth velocity
```

<a id="sym-1560866"></a>

## FInertialScrollManager::UpdateScrollVelocity

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 29 · prototype

```
void FInertialScrollManager::UpdateScrollVelocity(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555787)

Комментарий исходника

```
Updates the current scroll velocity. Call every frame.
```

<a id="sym-1560867"></a>

## FInertialScrollManager::ClearScrollVelocity

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 35 · prototype

```
void FInertialScrollManager::ClearScrollVelocity(bool bInShouldStopScrollNow=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555788)

Комментарий исходника

```
Stop the accumulation of inertial scroll. 
@param bInShouldStopScrollNow true implies the scroll will stop instantly, else the list will scroll until any accumulated scroll offset is cleared.
```

<a id="sym-1560868"></a>

## FInertialScrollManager::GetScrollVelocity

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 38 · function

```
float FInertialScrollManager::GetScrollVelocity() const
```

AST · строки 38–38

```
38 Возвращает ScrollVelocity
```

<a id="sym-1560869"></a>

## FInertialScrollManager::GetShouldStopScrollNow

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 41 · function

```
bool FInertialScrollManager::GetShouldStopScrollNow() const
```

AST · строки 41–41

```
41 Возвращает bShouldStopScrollNow
```

<a id="sym-1560870"></a>

## FInertialScrollManager::ResetShouldStopScrollNow

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 44 · function

```
void FInertialScrollManager::ResetShouldStopScrollNow()
```

Выполняет присваивание bShouldStopScrollNow из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bShouldStopScrollNow значение false
```

<a id="sym-1560871"></a>

## FInertialScrollManager::FScrollSample::FScrollSample

Source/Runtime/Slate/Public/Framework/Layout/InertialScrollManager.h, строка 52 · function

```
FInertialScrollManager::FScrollSample::FScrollSample(float InDelta,double InTime)
```

AST · строки 52–55

```
53 Инициализирует — : Time(InTime) , Delta(InDelta)
55 Пустое тело функции.
```

<a id="sym-1560872"></a>

## FOverscroll::FOverscroll

Source/Runtime/Slate/Public/Framework/Layout/Overscroll.h, строка 31 · prototype

```
FOverscroll::FOverscroll()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555789)

<a id="sym-1560873"></a>

## FOverscroll::ScrollBy

Source/Runtime/Slate/Public/Framework/Layout/Overscroll.h, строка 34 · prototype

```
float FOverscroll::ScrollBy(const FGeometry & AllottedGeometry,float LocalDeltaScroll)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555790)

Комментарий исходника

```
@return The Amount actually scrolled
```

<a id="sym-1560874"></a>

## FOverscroll::GetOverscroll

Source/Runtime/Slate/Public/Framework/Layout/Overscroll.h, строка 37 · prototype

```
float FOverscroll::GetOverscroll(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555791)

Комментарий исходника

```
How far the user scrolled above/below the beginning/end of the list.
```

<a id="sym-1560875"></a>

## FOverscroll::UpdateOverscroll

Source/Runtime/Slate/Public/Framework/Layout/Overscroll.h, строка 40 · prototype

```
void FOverscroll::UpdateOverscroll(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555792)

Комментарий исходника

```
Ticks the overscroll manager so it can animate.
```

<a id="sym-1560876"></a>

## FOverscroll::ShouldApplyOverscroll

Source/Runtime/Slate/Public/Framework/Layout/Overscroll.h, строка 51 · prototype

```
bool FOverscroll::ShouldApplyOverscroll(const bool bIsAtStartOfList,const bool bIsAtEndOfList,const float ScrollDelta) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555793)

Комментарий исходника

```
Should ScrollDelta be applied to overscroll or to regular item scrolling.

@param bIsAtStartOfList  Are we at the very beginning of the list (i.e. showing the first item at the top of the view)?
@param bIsAtEndOfList    Are we showing the last item on the screen completely?
@param ScrollDelta       How much the user is trying to scroll in Slate Units.

@return true if the user's scrolling should be applied toward overscroll.
```

<a id="sym-1560877"></a>

## FOverscroll::ResetOverscroll

Source/Runtime/Slate/Public/Framework/Layout/Overscroll.h, строка 54 · prototype

```
void FOverscroll::ResetOverscroll()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555794)

Комментарий исходника

```
Resets the overscroll amout.
```

<a id="sym-1560878"></a>

## IScrollableZoomable::ScrollBy

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 26 · prototype

```
bool IScrollableZoomable::ScrollBy(const FVector2D & Offset)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560879"></a>

## IScrollableZoomable::ZoomBy

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 34 · prototype

```
bool IScrollableZoomable::ZoomBy(const float Amount)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560880"></a>

## FScrollyZoomy::FScrollyZoomy

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 54 · prototype

```
FScrollyZoomy::FScrollyZoomy(const bool InUseInertialScrolling=true)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555795)

Комментарий исходника

```
Create and initialize a new instance.

@param InUseInertialScrolling Whether inertial scrolling should be used (default = true).
```

<a id="sym-1560881"></a>

## FScrollyZoomy::Tick

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 62 · prototype

```
void FScrollyZoomy::Tick(const float DeltaTime,IScrollableZoomable & ScrollableZoomable)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555796)

Комментарий исходника

```
Should be called every frame to update simulation state.

@param DeltaTime Time that's passed.
@param ScrollableZoomable Interface to the widget to scroll/zoom.
```

<a id="sym-1560882"></a>

## FScrollyZoomy::OnMouseButtonDown

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 70 · prototype

```
FReply FScrollyZoomy::OnMouseButtonDown(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555797)

Комментарий исходника

```
Should be called when a mouse button is pressed.

@param MouseEvent The mouse event passed to a widget's OnMouseButtonDown function.
@return If FReply::Handled is returned, that should be passed as the result of the calling function.
```

<a id="sym-1560883"></a>

## FScrollyZoomy::OnMouseButtonUp

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 80 · prototype

```
FReply FScrollyZoomy::OnMouseButtonUp(const TSharedRef<SWidget> MyWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555798)

Комментарий исходника

```
Should be called when a mouse button is released.

@param MyWidget Pointer to the widget that owns this object.
@param MyGeometry Geometry of the widget we're scrolling.
@param MouseEvent The mouse event passed to a widget's OnMouseButtonUp function.
@return If FReply::Handled is returned, that should be passed as the result of the calling function.
```

<a id="sym-1560884"></a>

## FScrollyZoomy::OnMouseMove

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 91 · prototype

```
FReply FScrollyZoomy::OnMouseMove(const TSharedRef<SWidget> MyWidget,IScrollableZoomable & ScrollableZoomable,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555799)

Комментарий исходника

```
Should be called when a mouse move event occurs.

@param MyWidget Pointer to the widget that owns this object.
@param ScrollableZoomable Interface to the widget to scroll/zoom.
@param MyGeometry Geometry of the widget we're scrolling.
@param MouseEvent The mouse event passed to a widget's OnMouseMove function.
@return If FReply::Handled is returned, that should be passed as the result of the calling function.
```

<a id="sym-1560885"></a>

## FScrollyZoomy::OnMouseLeave

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 99 · prototype

```
void FScrollyZoomy::OnMouseLeave(const TSharedRef<SWidget> MyWidget,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555800)

Комментарий исходника

```
Should be called from your widget's OnMouseLeave override.

@param MyWidget Pointer to the widget that owns this object.
@param MouseEvent The mouse leave event that was passed to the widget's OnMouseLeave function.
```

<a id="sym-1560886"></a>

## FScrollyZoomy::OnMouseWheel

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 108 · prototype

```
FReply FScrollyZoomy::OnMouseWheel(const FPointerEvent & MouseEvent,IScrollableZoomable & ScrollableZoomable)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555801)

Комментарий исходника

```
Should be called by your widget when the mouse wheel is used

@param MouseEvent	The event passed to your widget's OnMouseWheel function.
@param ScrollableZoomable	Interface to the widget to scroll/zoom.
@return If FReply::Handled is returned, that should be passed as the result of the calling function.
```

<a id="sym-1560887"></a>

## FScrollyZoomy::OnCursorQuery

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 115 · prototype

```
FCursorReply FScrollyZoomy::OnCursorQuery() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555802)

Комментарий исходника

```
Call this from your widget's OnCursorQuery function.

@return The cursor reply to pass back.
```

<a id="sym-1560888"></a>

## FScrollyZoomy::IsRightClickScrolling

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 122 · prototype

```
bool FScrollyZoomy::IsRightClickScrolling() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555803)

Комментарий исходника

```
Whether the user is actively scrolling.

@return true if the user is scrolling, false otherwise.
```

<a id="sym-1560889"></a>

## FScrollyZoomy::NeedsSoftwareCursor

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 132 · prototype

```
bool FScrollyZoomy::NeedsSoftwareCursor() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555804)

Комментарий исходника

```
Whether a software cursor should be rendered.

This method should be called from your widget's OnPaint function.

@return true if a software cursor should be rendered, false otherwise.
@see GetSoftwareCursorPosition
```

<a id="sym-1560890"></a>

## FScrollyZoomy::GetSoftwareCursorPosition

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 142 · prototype

```
UE::Slate::FDeprecateVector2DResult FScrollyZoomy::GetSoftwareCursorPosition() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555805)

Комментарий исходника

```
Get the position of the software cursor (when NeedsSoftwareCursor is true).

This method should be called from your widget's OnPaint function.

@return Cursor position.
@see NeedsSoftwareCursor
```

<a id="sym-1560891"></a>

## FScrollyZoomy::PaintSoftwareCursorIfNeeded

Source/Runtime/Slate/Public/Framework/Layout/ScrollyZoomy.h, строка 153 · prototype

```
int32 FScrollyZoomy::PaintSoftwareCursorIfNeeded(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555806)

Комментарий исходника

```
Call this from your widget's OnPaint to paint a software cursor, if needed 

@param AllottedGeometry Widget geometry passed into OnPaint.
@param MyCullingRect Widget clipping rect passed into OnPaint.
@param OutDrawElements The draw element list.
@param LayerId Layer identifier.
@return New layer Identifier.
```

<a id="sym-1560892"></a>

## FScrollHelper::FScrollHelper

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 18 · function

```
FScrollHelper::FScrollHelper()
```

AST · строки 18–21

```
19 Инициализирует — : Position( 0.0f, 0.0f )
20 Пустое тело функции.
```

<a id="sym-1560893"></a>

## FScrollHelper::GetPosition

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 29 · function

```
const FVector2D & FScrollHelper::GetPosition() const
```

Границы Ctags · строки 29–32

```
31 Возвращает Position
```

<a id="sym-1560894"></a>

## FScrollHelper::SetPosition

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 38 · function

```
void FScrollHelper::SetPosition(const FVector2D & InNewPosition)
```

Выполняет присваивание Position из InNewPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в Position значение InNewPosition
```

<a id="sym-1560895"></a>

## FScrollHelper::ToScrollerSpace

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 51 · function

```
FVector2D FScrollHelper::ToScrollerSpace(const FVector2D & InVec) const
```

AST · строки 51–54

```
53 Возвращает InVec + Position
```

<a id="sym-1560896"></a>

## FScrollHelper::FromScrollerSpace

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 64 · function

```
FVector2D FScrollHelper::FromScrollerSpace(const FVector2D & InVec) const
```

AST · строки 64–67

```
66 Возвращает ( InVec - Position )
```

<a id="sym-1560897"></a>

## FScrollHelper::SizeToScrollerSpace

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 77 · function

```
FVector2D FScrollHelper::SizeToScrollerSpace(const FVector2D & InVec) const
```

AST · строки 77–80

```
79 Возвращает InVec
```

<a id="sym-1560898"></a>

## FScrollHelper::SizeFromScrollerSpace

Source/Runtime/Slate/Public/Framework/Layout/SlateScrollHelper.h, строка 90 · function

```
FVector2D FScrollHelper::SizeFromScrollerSpace(const FVector2D & InVec) const
```

AST · строки 90–93

```
92 Возвращает InVec
```

<a id="sym-1560899"></a>

## FMarqueeRect::FMarqueeRect

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 19 · function

```
FMarqueeRect::FMarqueeRect(UE::Slate::FDeprecateVector2DParameter InStartPoint=FVector2f::ZeroVector)
```

AST · строки 19–23

```
20 Инициализирует — : StartPoint( InStartPoint ) , EndPoint( InStartPoint )
22 Пустое тело функции.
```

<a id="sym-1560900"></a>

## FMarqueeRect::UpdateEndPoint

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 30 · function

```
void FMarqueeRect::UpdateEndPoint(const UE::Slate::FDeprecateVector2DParameter & NewEndPoint)
```

Выполняет присваивание EndPoint из NewEndPoint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в EndPoint значение NewEndPoint
```

<a id="sym-1560901"></a>

## FMarqueeRect::IsValid

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 36 · function

```
bool FMarqueeRect::IsValid() const
```

AST · строки 36–39

```
38 Возвращает ! (EndPoint - StartPoint).IsNearlyZero()
```

<a id="sym-1560902"></a>

## FMarqueeRect::GetUpperLeft

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 42 · function

```
UE::Slate::FDeprecateVector2DResult FMarqueeRect::GetUpperLeft() const
```

AST · строки 42–45

```
44 Возвращает FVector2f( FMath::Min(StartPoint.X, EndPoint.X), FMath::Min( StartPoint.Y, EndPoint.Y ) )
```

<a id="sym-1560903"></a>

## FMarqueeRect::GetLowerRight

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 48 · function

```
UE::Slate::FDeprecateVector2DResult FMarqueeRect::GetLowerRight() const
```

AST · строки 48–51

```
50 Возвращает FVector2f( FMath::Max(StartPoint.X, EndPoint.X), FMath::Max( StartPoint.Y, EndPoint.Y ) )
```

<a id="sym-1560904"></a>

## FMarqueeRect::GetSize

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 54 · function

```
UE::Slate::FDeprecateVector2DResult FMarqueeRect::GetSize() const
```

AST · строки 54–58

```
56 Объявляет — FVector2f SignedSize = EndPoint - StartPoint;
57 Возвращает FVector2f( FMath::Abs(SignedSize.X), FMath::Abs(SignedSize.Y) )
```

<a id="sym-1560905"></a>

## FMarqueeRect::ToSlateRect

Source/Runtime/Slate/Public/Framework/MarqueeRect.h, строка 61 · function

```
FSlateRect FMarqueeRect::ToSlateRect() const
```

AST · строки 61–64

```
63 Возвращает FSlateRect( FVector2f(FMath::Min(StartPoint.X, EndPoint.X), FMath::Min(StartPoint.Y, EndPoint.Y)), FVector2f(FMath::Max(StartPoint.X, EndPoint.X), FMath::Max( StartPoint.Y, EndPoint.Y )) )
```

<a id="sym-1560906"></a>

## FDriverIdMetaData::SLATE_METADATA_TYPE

Source/Runtime/Slate/Public/Framework/MetaData/DriverIdMetaData.h, строка 10 · function

```
FDriverIdMetaData::SLATE_METADATA_TYPE(FDriverIdMetaData,ISlateMetaData)
```

Границы Ctags · строки 10–14

```
14 Пустое тело функции.
```

<a id="sym-1560907"></a>

## FDriverMetaData::Id

Source/Runtime/Slate/Public/Framework/MetaData/DriverMetaData.h, строка 20 · prototype

```
TSharedRef<ISlateMetaData> FDriverMetaData::Id(FName Tag)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555807)

Комментарий исходника

```
@return the automation driver specific metadata type for specifying an Id for a widget
```

<a id="sym-1560908"></a>

## FMultiBlock::FMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 90 · function

```
FMultiBlock::FMultiBlock(const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,FName InExtensionHook=NAME_None,EMultiBlockType InType=EMultiBlockType::None,bool bInIsPartOfHeading=false)
```

AST · строки 90–99

```
91 Инициализирует — : Action( InCommand ) , ActionList( InCommandList ) , ExtensionHook( InExtensionHook ) , Type( InType ) , TutorialHighlightName( NAME_None ) , bSearchable(true) , bIsPartOfHeading(bInIsPartOfHeading)
98 Пустое тело функции.
```

<a id="sym-1560909"></a>

## FMultiBlock::FMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 106 · function

```
FMultiBlock::FMultiBlock(const FUIAction & InAction,FName InExtensionHook=NAME_None,EMultiBlockType InType=EMultiBlockType::None,bool bInIsPartOfHeading=false,TSharedPtr<const FUICommandList> InCommandList=nullptr)
```

AST · строки 106–115

```
107 Инициализирует — : DirectActions( InAction ) , ActionList( InCommandList ) , ExtensionHook( InExtensionHook ) , Type( InType ) , TutorialHighlightName( NAME_None ) , bSearchable(true) , bIsPartOfHeading(bInIsPartOfHeading)
114 Пустое тело функции.
```

<a id="sym-1560910"></a>

## FMultiBlock::FMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 122 · function

```
FMultiBlock::FMultiBlock(const FMultiBlockParams & InMultiBlockParams)
```

AST · строки 122–132

```
123 Инициализирует — : DirectActions(InMultiBlockParams.DirectActions) , Action(InMultiBlockParams.Action) , ActionList(InMultiBlockParams.ActionList) , ExtensionHook(InMultiBlockParams.ExtensionHook) , Type(InMultiBlockParams.Type) , TutorialHighlightName(NAME_None) , bSearchable(true) , bIsPartOfHeading(InMultiBlockParams.bIsPartOfHeading)
131 Пустое тело функции.
```

<a id="sym-1560911"></a>

## FMultiBlock::~FMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 134 · prototype

```
FMultiBlock::~FMultiBlock()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1560912"></a>

## FMultiBlock::GetActionList

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 141 · function

```
TSharedPtr<const FUICommandList> FMultiBlock::GetActionList() const
```

AST · строки 141–141

```
141 Возвращает ActionList
```

<a id="sym-1560913"></a>

## FMultiBlock::GetAction

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 148 · function

```
TSharedPtr<const FUICommandInfo> FMultiBlock::GetAction() const
```

AST · строки 148–148

```
148 Возвращает Action
```

<a id="sym-1560914"></a>

## FMultiBlock::GetDirectActions

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 155 · function

```
const FUIAction & FMultiBlock::GetDirectActions() const
```

Границы Ctags · строки 155–155

```
155 Возвращает DirectActions
```

<a id="sym-1560915"></a>

## FMultiBlock::CreateMenuEntry

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 158 · function

```
void FMultiBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1560916"></a>

## FMultiBlock::IsGroupStartBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 161 · function

```
bool FMultiBlock::IsGroupStartBlock() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-1560917"></a>

## FMultiBlock::IsGroupEndBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 162 · function

```
bool FMultiBlock::IsGroupEndBlock() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–162

```
162 Возвращает false
```

<a id="sym-1560918"></a>

## FMultiBlock::HasIcon

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 163 · function

```
bool FMultiBlock::HasIcon() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-1560919"></a>

## FMultiBlock::SetTutorialHighlightName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 166 · function

```
void FMultiBlock::SetTutorialHighlightName(FName InTutorialName)
```

Выполняет присваивание TutorialHighlightName из InTutorialName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в TutorialHighlightName значение InTutorialName
```

<a id="sym-1560920"></a>

## FMultiBlock::GetTutorialHighlightName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 172 · function

```
FName FMultiBlock::GetTutorialHighlightName() const
```

AST · строки 172–175

```
174 Возвращает TutorialHighlightName
```

<a id="sym-1560921"></a>

## FMultiBlock::SetStyleNameOverride

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 178 · function

```
void FMultiBlock::SetStyleNameOverride(FName InStyleNameOverride)
```

Выполняет присваивание StyleNameOverride из InStyleNameOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в StyleNameOverride значение InStyleNameOverride
```

<a id="sym-1560922"></a>

## FMultiBlock::GetStyleNameOverride

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 184 · function

```
FName FMultiBlock::GetStyleNameOverride() const
```

AST · строки 184–187

```
186 Возвращает StyleNameOverride
```

<a id="sym-1560923"></a>

## FMultiBlock::MakeWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 197 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FMultiBlock::MakeWidget(TSharedRef<class SMultiBoxWidget> InOwnerMultiBoxWidget,EMultiBlockLocation::Type InLocation,bool bSectionContainsIcons,TSharedPtr<SWidget> OptionsBlockWidget) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555828)

Комментарий исходника

```
Creates a MultiBlock widget for this MultiBlock

@param	InOwnerMultiBoxWidget	The widget that will own the new MultiBlock widget
@param	InLocation				The location information for the MultiBlock widget

@return  MultiBlock widget object
```

<a id="sym-1560924"></a>

## FMultiBlock::GetType

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 204 · function

```
const EMultiBlockType FMultiBlock::GetType() const
```

AST · строки 204–207

```
206 Возвращает Type
```

<a id="sym-1560925"></a>

## FMultiBlock::IsSeparator

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 214 · function

```
bool FMultiBlock::IsSeparator() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EMultiBlockType::Separator.

AST · строки 214–217

```
216 Возвращает Type == EMultiBlockType::Separator
```

<a id="sym-1560926"></a>

## FMultiBlock::IsPartOfHeading

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 224 · function

```
bool FMultiBlock::IsPartOfHeading() const
```

AST · строки 224–227

```
226 Возвращает (Type == EMultiBlockType::Heading) || bIsPartOfHeading
```

<a id="sym-1560927"></a>

## FMultiBlock::SetSearchable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 234 · prototype

```
void FMultiBlock::SetSearchable(bool bSearchable)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555829)

Комментарий исходника

```
Sets the searchable state of this block

@param	bSearchable		The searchable state to set
```

<a id="sym-1560928"></a>

## FMultiBlock::GetSearchable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 241 · prototype

```
bool FMultiBlock::GetSearchable() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555830)

Комментарий исходника

```
Gets the searchable state of this block

@return	Whether this block is searchable
```

<a id="sym-1560929"></a>

## FMultiBlock::GetExtensionHook

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 244 · function

```
FName FMultiBlock::GetExtensionHook() const
```

AST · строки 244–244

```
244 Возвращает ExtensionHook
```

<a id="sym-1560930"></a>

## FMultiBlock::GetVisibilityOverride

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 247 · prototype

```
TAttribute<EVisibility> FMultiBlock::GetVisibilityOverride() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555831)

Комментарий исходника

```
Get the visibility override for this block.
```

<a id="sym-1560931"></a>

## FMultiBlock::SetVisibilityOverride

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 250 · prototype

```
void FMultiBlock::SetVisibilityOverride(TAttribute<EVisibility> InVisibilityOverride)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555832)

Комментарий исходника

```
Set the visibility override for this block.
```

<a id="sym-1560932"></a>

## FMultiBlock::GetResizeParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 253 · prototype

```
const TAttribute<FMenuEntryResizeParams> & FMultiBlock::GetResizeParams() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555833)

Комментарий исходника

```
Get the resize parameters which determine how this block behaves during toolbar resizing.
```

<a id="sym-1560933"></a>

## FMultiBlock::SetResizeParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 256 · prototype

```
void FMultiBlock::SetResizeParams(const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555834)

Комментарий исходника

```
Set the resize parameters which determine how this block behaves during toolbar resizing.
```

<a id="sym-1560934"></a>

## FMultiBlock::ConstructWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 264 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FMultiBlock::ConstructWidget() const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560935"></a>

## FMultiBlock::GetAlignmentOverrides

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 275 · function

```
bool FMultiBlock::GetAlignmentOverrides(EHorizontalAlignment & OutHorizontalAlignment,EVerticalAlignment & OutVerticalAlignment,bool & bOutAutoWidth) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 275–275

```
275 Возвращает false
```

<a id="sym-1560936"></a>

## FMultiBlock::GetAlignmentOverrides

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 283 · function

```
bool FMultiBlock::GetAlignmentOverrides(FMenuEntryStyleParams & OutAlignmentParameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 283–283

```
283 Возвращает false
```

<a id="sym-1560937"></a>

## FMultiBox::~FMultiBox

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 333 · prototype

```
FMultiBox::~FMultiBox()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555836)

<a id="sym-1560938"></a>

## FMultiBox::Create

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 338 · prototype

```
TSharedRef<FMultiBox> FMultiBox::Create(const EMultiBoxType InType,FMultiBoxCustomization InCustomization,const bool bInShouldCloseWindowAfterMenuSelection)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555837)

Комментарий исходника

```
Creates a new multibox instance
```

<a id="sym-1560939"></a>

## FMultiBox::GetType

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 345 · function

```
const EMultiBoxType FMultiBox::GetType() const
```

AST · строки 345–348

```
347 Возвращает Type
```

<a id="sym-1560940"></a>

## FMultiBox::ShouldCloseWindowAfterMenuSelection

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 355 · function

```
bool FMultiBox::ShouldCloseWindowAfterMenuSelection() const
```

AST · строки 355–358

```
357 Возвращает bShouldCloseWindowAfterMenuSelection
```

<a id="sym-1560941"></a>

## FMultiBox::GetLastSelectedCommandIndex

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 363 · prototype

```
int32 FMultiBox::GetLastSelectedCommandIndex() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555844)

Комментарий исходника

```
returns the index of the item which was last selected in this box
```

<a id="sym-1560942"></a>

## FMultiBox::SetLastSelectedCommandIndex

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 370 · prototype

```
void FMultiBox::SetLastSelectedCommandIndex(int32 LastSelectedCommandIndex)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555845)

Комментарий исходника

```
sets the index of the item which was last selected in this box

@param LastSelectedCommandIndex the index of the last command that was selected for this box
```

<a id="sym-1560943"></a>

## FMultiBox::AddMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 375 · prototype

```
void FMultiBox::AddMultiBlock(TSharedRef<const FMultiBlock> InBlock)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555838)

Комментарий исходника

```
Adds a MultiBlock to this MultiBox, to the end of the list
```

<a id="sym-1560944"></a>

## FMultiBox::AddMultiBlockToFront

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 380 · prototype

```
void FMultiBox::AddMultiBlockToFront(TSharedRef<const FMultiBlock> InBlock)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555839)

Комментарий исходника

```
Adds a MultiBlock to this MultiBox, to the front of the list
```

<a id="sym-1560945"></a>

## FMultiBox::RemoveCustomMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 385 · prototype

```
void FMultiBox::RemoveCustomMultiBlock(TSharedRef<const FMultiBlock> InBlock)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555840)

Комментарий исходника

```
Removes a MultiBlock from the list for user customization
```

<a id="sym-1560946"></a>

## FMultiBox::InsertCustomMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 390 · prototype

```
void FMultiBox::InsertCustomMultiBlock(TSharedRef<const FMultiBlock> InBlock,int32 Index)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555841)

Комментарий исходника

```
Inserts a MultiBlock to the list for user customization
```

<a id="sym-1560947"></a>

## FMultiBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 392 · prototype

```
FMultiBox::DECLARE_DELEGATE_TwoParams(FOnMakeMultiBoxBuilderOverride,const TSharedRef<FMultiBox> &,const TSharedRef<SMultiBoxWidget> &)
```

Явное объявление · строки 392–392

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMakeMultiBoxBuilderOverride,const TSharedRef<FMultiBox> &,const TSharedRef<SMultiBoxWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1560948"></a>

## FMultiBox::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 394 · prototype

```
FMultiBox::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedRef<SWidget>,FOnModifyBlockWidgetAfterMake,const TSharedRef<SMultiBoxWidget> &,const FMultiBlock &,const TSharedRef<SWidget> &)
```

Явное объявление · строки 394–394

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnModifyBlockWidgetAfterMake,const TSharedRef<SMultiBoxWidget> &,const FMultiBlock &,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1560949"></a>

## FMultiBox::MakeWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 406 · prototype

```
TSharedRef<class SMultiBoxWidget> FMultiBox::MakeWidget(bool bSearchable,FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride=nullptr,TAttribute<float> InMaxHeight=TAttribute<float> ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555842)

Комментарий исходника

```
Creates a MultiBox widget for this MultiBox

@return  MultiBox widget object
```

<a id="sym-1560950"></a>

## FMultiBox::GetBlocks

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 414 · function

```
const TArray<TSharedRef<const FMultiBlock>> & FMultiBox::GetBlocks() const
```

Границы Ctags · строки 414–417

```
416 Возвращает Blocks
```

<a id="sym-1560951"></a>

## FMultiBox::GetStyleSet

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 420 · function

```
const ISlateStyle * FMultiBox::GetStyleSet() const
```

AST · строки 420–420

```
420 Возвращает StyleSet
```

<a id="sym-1560952"></a>

## FMultiBox::GetStyleName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 423 · function

```
const FName & FMultiBox::GetStyleName() const
```

Границы Ctags · строки 423–423

```
423 Возвращает StyleName
```

<a id="sym-1560953"></a>

## FMultiBox::SetStyle

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 426 · function

```
void FMultiBox::SetStyle(const ISlateStyle * InStyleSet,const FName & InStyleName)
```

AST · строки 426–430

```
428 Записывает в StyleSet значение InStyleSet
429 Записывает в StyleName значение InStyleName
```

<a id="sym-1560954"></a>

## FMultiBox::GetCustomizationName

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 433 · prototype

```
FName FMultiBox::GetCustomizationName() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555846)

Комментарий исходника

```
@return The customization name for this box
```

<a id="sym-1560955"></a>

## FMultiBox::MakeMultiBlockFromCommand

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 441 · prototype

```
TSharedPtr<FMultiBlock> FMultiBox::MakeMultiBlockFromCommand(TSharedPtr<const FUICommandInfo> Command,bool bCommandMustBeBound) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555847)

Комментарий исходника

```
Creates a block from the provided command that is compatible with this box 

@param Command	The UI command to create the block from
@return The created multi block.  If null, this command could not be placed in this block
```

<a id="sym-1560956"></a>

## FMultiBox::FindBlockFromNameAndType

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 449 · prototype

```
TSharedPtr<const FMultiBlock> FMultiBox::FindBlockFromNameAndType(const FName InName,const EMultiBlockType InType) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555848)

Комментарий исходника

```
Finds an existing block by name and type

@param InName The name to search for
@param InType The type to match during the search
```

<a id="sym-1560957"></a>

## FMultiBox::IsInEditMode

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 452 · prototype

```
bool FMultiBox::IsInEditMode() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555851)

Комментарий исходника

```
@return Is being editing
```

<a id="sym-1560958"></a>

## FMultiBox::GetToolMenu

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 455 · prototype

```
UToolMenuBase * FMultiBox::GetToolMenu() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555850)

Комментарий исходника

```
@return The tool menu associated with this multi box
```

<a id="sym-1560959"></a>

## FMultiBox::GetSectionEditBounds

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 461 · prototype

```
int32 FMultiBox::GetSectionEditBounds(const int32 Index,int32 & OutSectionEndIndex) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555849)

Комментарий исходника

```
Only callable during edit mode
@return Index of section heading or separator
```

<a id="sym-1560960"></a>

## FMultiBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 463 · prototype

```
FMultiBox::DECLARE_DELEGATE_OneParam(FEditSelectionChangedDelegate,TSharedRef<const FMultiBlock>)
```

Явное объявление · строки 463–463

```
Объявляет одноадресный делегат. Аргументы объявления — (FEditSelectionChangedDelegate,TSharedRef<const FMultiBlock>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1560961"></a>

## FMultiBox::OnEditSelectionChanged

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 466 · function

```
const FEditSelectionChangedDelegate & FMultiBox::OnEditSelectionChanged() const
```

Границы Ctags · строки 466–466

```
466 Возвращает EditSelectionChanged
```

<a id="sym-1560962"></a>

## FMultiBox::OnEditSelectionChanged

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 469 · function

```
FEditSelectionChangedDelegate & FMultiBox::OnEditSelectionChanged()
```

Границы Ctags · строки 469–469

```
469 Возвращает EditSelectionChanged
```

<a id="sym-1560963"></a>

## FMultiBox::GetLastCommandList

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 484 · function

```
const TSharedPtr<const FUICommandList> FMultiBox::GetLastCommandList() const
```

AST · строки 484–484

```
484 Возвращает CommandLists.Num() > 0 ? CommandLists.Last() : nullptr
```

<a id="sym-1560964"></a>

## FMultiBox::FMultiBox

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 494 · prototype

```
FMultiBox::FMultiBox(const EMultiBoxType InType,FMultiBoxCustomization InCustomization,const bool bInShouldCloseWindowAfterMenuSelection)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555835)

Комментарий исходника

```
Constructor

@param	InType	Type of MultiBox
@param	bInShouldCloseWindowAfterMenuSelection	Sets whether or not the window that contains this multibox should be destroyed after the user clicks on a menu item in this box
```

<a id="sym-1560965"></a>

## FMultiBox::IsCustomizable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 499 · prototype

```
bool FMultiBox::IsCustomizable() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555843)

Комментарий исходника

```
@return true if this box can be customized by a user
```

<a id="sym-1560966"></a>

## IMultiBlockBaseWidget::AsWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 544 · prototype

```
TSharedRef<SWidget> IMultiBlockBaseWidget::AsWidget()
```

Явное объявление · строки 544–544

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560967"></a>

## IMultiBlockBaseWidget::AsWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 552 · prototype

```
TSharedRef<const SWidget> IMultiBlockBaseWidget::AsWidget() const
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560968"></a>

## IMultiBlockBaseWidget::SetOwnerMultiBoxWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 559 · prototype

```
void IMultiBlockBaseWidget::SetOwnerMultiBoxWidget(TSharedRef<SMultiBoxWidget> InOwnerMultiBoxWidget)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560969"></a>

## IMultiBlockBaseWidget::SetMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 566 · prototype

```
void IMultiBlockBaseWidget::SetMultiBlock(TSharedRef<const FMultiBlock> InMultiBlock)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560970"></a>

## IMultiBlockBaseWidget::SetOptionsBlockWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 573 · prototype

```
void IMultiBlockBaseWidget::SetOptionsBlockWidget(TSharedPtr<SWidget> InOptionsBlockWidget)
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560971"></a>

## IMultiBlockBaseWidget::BuildMultiBlockWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 581 · prototype

```
void IMultiBlockBaseWidget::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560972"></a>

## IMultiBlockBaseWidget::SetMultiBlockLocation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 589 · prototype

```
void IMultiBlockBaseWidget::SetMultiBlockLocation(EMultiBlockLocation::Type InLocation,bool bSectionContainsIcons)
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560973"></a>

## IMultiBlockBaseWidget::GetMultiBlockLocation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 595 · prototype

```
EMultiBlockLocation::Type IMultiBlockBaseWidget::GetMultiBlockLocation()
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560974"></a>

## IMultiBlockBaseWidget::GetMultiBlockLocation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 600 · prototype

```
EMultiBlockLocation::Type IMultiBlockBaseWidget::GetMultiBlockLocation() const
```

Явное объявление · строки 600–600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560975"></a>

## IMultiBlockBaseWidget::IsInEditMode

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 605 · prototype

```
bool IMultiBlockBaseWidget::IsInEditMode() const
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1560976"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 612 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 612–612

```
612 Возвращает true
```

<a id="sym-1560977"></a>

## SMultiBlockBaseWidget::GetBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 624 · function

```
TSharedPtr<const FMultiBlock> SMultiBlockBaseWidget::GetBlock() const
```

AST · строки 624–624

```
624 Возвращает MultiBlock
```

<a id="sym-1560978"></a>

## SMultiBlockBaseWidget::AsWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 627 · prototype

```
TSharedRef<SWidget> SMultiBlockBaseWidget::AsWidget()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555816)

Комментарий исходника

```
IMultiBlockBaseWidget interface
```

<a id="sym-1560979"></a>

## SMultiBlockBaseWidget::AsWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 628 · prototype

```
TSharedRef<const SWidget> SMultiBlockBaseWidget::AsWidget() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555817)

<a id="sym-1560980"></a>

## SMultiBlockBaseWidget::SetOwnerMultiBoxWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 629 · prototype

```
void SMultiBlockBaseWidget::SetOwnerMultiBoxWidget(TSharedRef<SMultiBoxWidget> InOwnerMultiBoxWidget)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555818)

<a id="sym-1560981"></a>

## SMultiBlockBaseWidget::SetMultiBlock

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 630 · prototype

```
void SMultiBlockBaseWidget::SetMultiBlock(TSharedRef<const FMultiBlock> InMultiBlock)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555819)

<a id="sym-1560982"></a>

## SMultiBlockBaseWidget::SetOptionsBlockWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 631 · prototype

```
void SMultiBlockBaseWidget::SetOptionsBlockWidget(TSharedPtr<SWidget> InOptionsBlock)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555820)

<a id="sym-1560983"></a>

## SMultiBlockBaseWidget::SetMultiBlockLocation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 632 · prototype

```
void SMultiBlockBaseWidget::SetMultiBlockLocation(EMultiBlockLocation::Type InLocation,bool bInSectionContainsIcons)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555821)

<a id="sym-1560984"></a>

## SMultiBlockBaseWidget::GetMultiBlockLocation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 634 · prototype

```
EMultiBlockLocation::Type SMultiBlockBaseWidget::GetMultiBlockLocation()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555822)

<a id="sym-1560985"></a>

## SMultiBlockBaseWidget::GetMultiBlockLocation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 635 · prototype

```
EMultiBlockLocation::Type SMultiBlockBaseWidget::GetMultiBlockLocation() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555823)

<a id="sym-1560986"></a>

## SMultiBlockBaseWidget::IsInEditMode

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 636 · prototype

```
bool SMultiBlockBaseWidget::IsInEditMode() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555827)

<a id="sym-1560987"></a>

## SMultiBlockBaseWidget::OnDragEnter

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 639 · prototype

```
void SMultiBlockBaseWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555824)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1560988"></a>

## SMultiBlockBaseWidget::OnDragOver

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 640 · prototype

```
FReply SMultiBlockBaseWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555825)

<a id="sym-1560989"></a>

## SMultiBlockBaseWidget::OnDrop

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 641 · prototype

```
FReply SMultiBlockBaseWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555826)

<a id="sym-1560990"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 663 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 663–663

```
663 Возвращает true
```

<a id="sym-1560991"></a>

## SMultiBoxWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 675 · function

```
SMultiBoxWidget::SLATE_BEGIN_ARGS(SMultiBoxWidget)
```

AST · строки 675–677

```
676 Инициализирует — : _ContentScale( FVector2D::UnitVector )
677 Пустое тело функции.
```

<a id="sym-1560992"></a>

## SMultiBoxWidget::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 680 · prototype

```
SMultiBoxWidget::SLATE_ATTRIBUTE(FVector2D,ContentScale)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Content scaling factor
```

<a id="sym-1560993"></a>

## SMultiBoxWidget::SetMultiBox

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 696 · function

```
void SMultiBoxWidget::SetMultiBox(const TSharedRef<FMultiBox> & InMultiBox)
```

Выполняет присваивание MultiBox из InMultiBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 696–699

```
698 Записывает в MultiBox значение InMultiBox
```

<a id="sym-1560994"></a>

## SMultiBoxWidget::SetContent

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 706 · function

```
void SMultiBoxWidget::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 706–712

```
708 Операция — ChildSlot [ InContent ]
```

<a id="sym-1560995"></a>

## SMultiBoxWidget::GetMultiBox

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 717 · function

```
TSharedRef<const FMultiBox> SMultiBoxWidget::GetMultiBox() const
```

Возвращает результат MultiBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает MultiBox.ToSharedRef()
```

<a id="sym-1560996"></a>

## SMultiBoxWidget::SetSearchable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 727 · prototype

```
void SMultiBoxWidget::SetSearchable(bool bSearchable)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555860)

Комментарий исходника

```
Sets the searchable state of this multibox

@param	bSearchable		The searchable state to set
```

<a id="sym-1560997"></a>

## SMultiBoxWidget::GetSearchable

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 733 · prototype

```
bool SMultiBoxWidget::GetSearchable() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555861)

Комментарий исходника

```
Gets the searchable state of this multibox

@return	Whether this block is searchable
```

<a id="sym-1560998"></a>

## SMultiBoxWidget::GetLinkedBoxManager

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 738 · function

```
TSharedRef<FLinkedBoxManager> SMultiBoxWidget::GetLinkedBoxManager()
```

Возвращает результат LinkedBoxManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–738

```
738 Возвращает LinkedBoxManager.ToSharedRef()
```

<a id="sym-1560999"></a>

## SMultiBoxWidget::SetMaxHeight

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 743 · function

```
void SMultiBoxWidget::SetMaxHeight(TAttribute<float> InMaxHeight)
```

AST · строки 743–743

```
743 Записывает в MaxHeight значение MoveTemp(InMaxHeight)
```

<a id="sym-1561000"></a>

## SMultiBoxWidget::BuildMultiBoxWidget

Source/Runtime/Slate/Public/Framework/MultiBox/MultiBox.h, строка 748 · prototype

```
void SMultiBoxWidget::BuildMultiBoxWidget()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555866)

Комментарий исходника

```
Builds this MultiBox widget up from the MultiBox associated with it
```

