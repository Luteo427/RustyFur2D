# Записи 1172001–1173000

[По модулям](README.md) · [Предыдущий том](symbols-1172.md) · [Следующий том](symbols-1174.md)

<a id="sym-1172001"></a>

## FAndroidApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 94 · prototype

```
void FAndroidApplication::InitializeWindow(const TSharedRef<FGenericWindow> & InWindow,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169975)

<a id="sym-1172002"></a>

## FAndroidApplication::OnWindowSizeChanged

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 96 · prototype

```
void FAndroidApplication::OnWindowSizeChanged()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169976)

<a id="sym-1172003"></a>

## FAndroidApplication::Tick

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 98 · prototype

```
void FAndroidApplication::Tick(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169967)

<a id="sym-1172004"></a>

## FAndroidApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 100 · prototype

```
bool FAndroidApplication::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169968)

<a id="sym-1172005"></a>

## FAndroidApplication::GetNativeWindowResolution

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 102 · prototype

```
bool FAndroidApplication::GetNativeWindowResolution(int32_t & OutWidth,int32_t & OutHeight) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169969)

<a id="sym-1172006"></a>

## FAndroidApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 104 · prototype

```
TSharedPtr<FGenericWindow> FAndroidApplication::GetWindowUnderCursor()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169970)

<a id="sym-1172007"></a>

## FAndroidApplication::SetCurrentlyTouchedWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 107 · prototype

```
void FAndroidApplication::SetCurrentlyTouchedWindow(TSharedPtr<FGenericWindow> InWindow)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169971)

Комментарий исходника

```
Game thread only; the touch loop brackets each OnTouch* call with set / clear.
```

<a id="sym-1172008"></a>

## FAndroidApplication::GetPrimaryWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 110 · prototype

```
TSharedPtr<FAndroidWindow> FAndroidApplication::GetPrimaryWindow() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169972)

Комментарий исходника

```
Returns the primary (first-created) Android window, or nullptr if none has been added yet.
```

<a id="sym-1172009"></a>

## FAndroidApplication::FAndroidApplication

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 117 · prototype

```
FAndroidApplication::FAndroidApplication()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169958)

<a id="sym-1172010"></a>

## FAndroidApplication::FAndroidApplication

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 118 · prototype

```
FAndroidApplication::FAndroidApplication(TSharedPtr<class FAndroidInputInterface> InInputInterface)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169959)

<a id="sym-1172011"></a>

## FAndroidApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 123 · prototype

```
void FAndroidApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169977)

<a id="sym-1172012"></a>

## FAndroidApplication::HandleDeviceOrientation

Source/Runtime/ApplicationCore/Public/Android/AndroidApplication.h, строка 138 · prototype

```
void FAndroidApplication::HandleDeviceOrientation()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169964)

<a id="sym-1172013"></a>

## FAndroidCursor::FAndroidCursor

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 12 · prototype

```
FAndroidCursor::FAndroidCursor()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169978)

<a id="sym-1172014"></a>

## FAndroidCursor::~FAndroidCursor

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 14 · prototype

```
FAndroidCursor::~FAndroidCursor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172015"></a>

## FAndroidCursor::GetPosition

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 16 · function

```
FVector2D FAndroidCursor::GetPosition() const
```

AST · строки 16–19

```
18 Возвращает CurrentPosition
```

<a id="sym-1172016"></a>

## FAndroidCursor::SetPosition

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 21 · prototype

```
void FAndroidCursor::SetPosition(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169979)

<a id="sym-1172017"></a>

## FAndroidCursor::SetType

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 23 · prototype

```
void FAndroidCursor::SetType(const EMouseCursor::Type InNewCursor)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169980)

<a id="sym-1172018"></a>

## FAndroidCursor::GetType

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 25 · function

```
EMouseCursor::Type FAndroidCursor::GetType() const
```

AST · строки 25–28

```
27 Возвращает CurrentType
```

<a id="sym-1172019"></a>

## FAndroidCursor::GetSize

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 30 · prototype

```
void FAndroidCursor::GetSize(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169981)

<a id="sym-1172020"></a>

## FAndroidCursor::Show

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 32 · prototype

```
void FAndroidCursor::Show(bool bInShow)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169982)

<a id="sym-1172021"></a>

## FAndroidCursor::Lock

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 34 · prototype

```
void FAndroidCursor::Lock(const RECT * const Bounds)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169983)

<a id="sym-1172022"></a>

## FAndroidCursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 36 · function

```
void FAndroidCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1172023"></a>

## FAndroidCursor::UpdateCursorClipping

Source/Runtime/ApplicationCore/Public/Android/AndroidCursor.h, строка 39 · prototype

```
bool FAndroidCursor::UpdateCursorClipping(FVector2D & CursorPosition)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169984)

<a id="sym-1172024"></a>

## GameControllerMapping::FAndroidGameControllerMapper::~FAndroidGameControllerMapper

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 83 · function

```
GameControllerMapping::FAndroidGameControllerMapper::~FAndroidGameControllerMapper()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1172025"></a>

## GameControllerMapping::FAndroidGameControllerMapper::GetInstance

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 85 · prototype

```
TWeakPtr<FAndroidGameControllerMapper> GameControllerMapping::FAndroidGameControllerMapper::GetInstance()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169985)

<a id="sym-1172026"></a>

## GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 87 · prototype

```
const DeviceConfig_WPtr GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig(int32 VendorId,int32 ProductId,const FName DeviceName)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169988)

<a id="sym-1172027"></a>

## GameControllerMapping::FAndroidGameControllerMapper::RegisterDeviceConfig

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 89 · prototype

```
void GameControllerMapping::FAndroidGameControllerMapper::RegisterDeviceConfig(int32 VendorId,int32 ProductId,DeviceConfig_SRef & DeviceCfg)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169990)

<a id="sym-1172028"></a>

## GameControllerMapping::FAndroidGameControllerMapper::FAndroidGameControllerMapper

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 92 · function

```
GameControllerMapping::FAndroidGameControllerMapper::FAndroidGameControllerMapper()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1172029"></a>

## GameControllerMapping::FAndroidGameControllerMapper::Init

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 94 · prototype

```
bool GameControllerMapping::FAndroidGameControllerMapper::Init()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169986)

<a id="sym-1172030"></a>

## GameControllerMapping::FAndroidGameControllerMapper::InitByDataFile

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 96 · prototype

```
bool GameControllerMapping::FAndroidGameControllerMapper::InitByDataFile()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169987)

<a id="sym-1172031"></a>

## GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 98 · prototype

```
const DeviceConfig_SPtr GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig(const FName DeviceName)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169989)

<a id="sym-1172032"></a>

## GameControllerMapping::FAndroidGameControllerMapper::AppendKeyCodeKeyNameMapping

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 100 · prototype

```
void GameControllerMapping::FAndroidGameControllerMapper::AppendKeyCodeKeyNameMapping(KeyCodeToKeyNameMap_SRef & TargetContainer,int32 KeyCode,int32 KeyNameIndex)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169991)

<a id="sym-1172033"></a>

## GameControllerMapping::FAndroidGameControllerMapper::PackDeviceKey

Source/Runtime/ApplicationCore/Public/Android/AndroidGameControllerMapper.h, строка 102 · function

```
uint64 GameControllerMapping::FAndroidGameControllerMapper::PackDeviceKey(int32 VendorId,int32 ProductId) const
```

AST · строки 102–105

```
104 Возвращает ((uint64)VendorId) << 32 | (uint32)ProductId
```

<a id="sym-1172034"></a>

## FAndroidInputDeviceInfo::FAndroidInputDeviceInfo

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 112 · function

```
FAndroidInputDeviceInfo::FAndroidInputDeviceInfo()
```

Передаёт управление Descriptor.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Descriptor.Empty()
```

<a id="sym-1172035"></a>

## FAndroidGamepadDeviceMapping::FAndroidGamepadDeviceMapping

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 180 · function

```
FAndroidGamepadDeviceMapping::FAndroidGamepadDeviceMapping(const int32 InVendorId,const int32 InProductId,const FName InDeviceName)
```

Передаёт управление Init с аргументами InVendorId, InProductId, InDeviceName. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Init(InVendorId, InProductId, InDeviceName)
```

<a id="sym-1172036"></a>

## FAndroidGamepadDeviceMapping::Init

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 185 · prototype

```
void FAndroidGamepadDeviceMapping::Init(const int32 InVendorId,const int32 InProductId,const FName InDeviceName)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169994)

<a id="sym-1172037"></a>

## FAndroidGamepadDeviceMapping::ResetRuntimeData

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 187 · function

```
void FAndroidGamepadDeviceMapping::ResetRuntimeData()
```

AST · строки 187–192

```
189 Вызывает FMemory::Memset(OldControllerData, 0)
190 Вызывает FMemory::Memset(NewControllerData, 0)
191 Вызывает FMemory::Memset(ControllerVibeState, 0)
```

<a id="sym-1172038"></a>

## FDeferredAndroidMessage::FDeferredAndroidMessage

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 209 · function

```
FDeferredAndroidMessage::FDeferredAndroidMessage()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1172039"></a>

## FAndroidInputInterface::Create

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 234 · prototype

```
TSharedRef<FAndroidInputInterface> FAndroidInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,const TSharedPtr<ICursor> & InCursor)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169995)

<a id="sym-1172040"></a>

## FAndroidInputInterface::~FAndroidInputInterface

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 239 · prototype

```
FAndroidInputInterface::~FAndroidInputInterface()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169996)

<a id="sym-1172041"></a>

## FAndroidInputInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 241 · prototype

```
void FAndroidInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170003)

<a id="sym-1172042"></a>

## FAndroidInputInterface::Tick

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 244 · prototype

```
void FAndroidInputInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170007)

Комментарий исходника

```
Tick the interface (i.e check for new controllers)
```

<a id="sym-1172043"></a>

## FAndroidInputInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 249 · prototype

```
void FAndroidInputInterface::SendControllerEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170021)

Комментарий исходника

```
Poll for controller state and send events if needed
```

<a id="sym-1172044"></a>

## FAndroidInputInterface::QueueTouchInput

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 251 · prototype

```
void FAndroidInputInterface::QueueTouchInput(const TArray<TouchInput> & InTouchEvents)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170022)

<a id="sym-1172045"></a>

## FAndroidInputInterface::RegisterSurfaceForTouch

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 260 · prototype

```
FInputDeviceId FAndroidInputInterface::RegisterSurfaceForTouch(const TSharedRef<FAndroidWindow> & Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170023)

Комментарий исходника

```
Register an Android Surface so that touches associated with it can be processed properly by QueueTouchInput.
This is necessary when allocating any Surfaces other than the primary activity one that the engine owns, because Android reports touch device
ID based on the physical hardware, but tracks finger indices uniquely per Surface.  Unreal expects finger indices to be unique per device.

Caller is responsible for mapping the returned device to an FPlatformUserId, and for forwarding touch events to QueueTouchInput.
```

<a id="sym-1172046"></a>

## FAndroidInputInterface::UnregisterSurface

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 263 · prototype

```
void FAndroidInputInterface::UnregisterSurface(FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170024)

Комментарий исходника

```
Release a virtual touchscreen previously returned by RegisterSurfaceForTouch.
```

<a id="sym-1172047"></a>

## FAndroidInputInterface::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 265 · prototype

```
void FAndroidInputInterface::ResetGamepadAssignments()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169998)

<a id="sym-1172048"></a>

## FAndroidInputInterface::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 266 · prototype

```
void FAndroidInputInterface::ResetGamepadAssignmentToController(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169999)

<a id="sym-1172049"></a>

## FAndroidInputInterface::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 267 · prototype

```
bool FAndroidInputInterface::IsControllerAssignedToGamepad(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1170.md#sym-1170000)

<a id="sym-1172050"></a>

## FAndroidInputInterface::GetMappedInputDeviceId

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 268 · prototype

```
const FInputDeviceId FAndroidInputInterface::GetMappedInputDeviceId(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170001)

<a id="sym-1172051"></a>

## FAndroidInputInterface::GetGamepadControllerName

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 269 · prototype

```
const FName FAndroidInputInterface::GetGamepadControllerName(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170002)

<a id="sym-1172052"></a>

## FAndroidInputInterface::HandleInputDeviceStateEvent

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 271 · prototype

```
void FAndroidInputInterface::HandleInputDeviceStateEvent(int32 DeviceId,InputDeviceStateEvent StateEvent,InputDeviceType DeviceType)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170033)

<a id="sym-1172053"></a>

## FAndroidInputInterface::JoystickAxisEvent

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 273 · prototype

```
void FAndroidInputInterface::JoystickAxisEvent(int32 deviceId,int32 axisId,float axisValue)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170034)

<a id="sym-1172054"></a>

## FAndroidInputInterface::JoystickButtonEvent

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 274 · prototype

```
void FAndroidInputInterface::JoystickButtonEvent(int32 deviceId,int32 buttonId,bool buttonDown)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170036)

<a id="sym-1172055"></a>

## FAndroidInputInterface::GetAlternateKeyEventForMouse

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 276 · prototype

```
int32 FAndroidInputInterface::GetAlternateKeyEventForMouse(int32 deviceId,int32 buttonId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170037)

<a id="sym-1172056"></a>

## FAndroidInputInterface::MouseMoveEvent

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 277 · prototype

```
void FAndroidInputInterface::MouseMoveEvent(int32 deviceId,float absoluteX,float absoluteY,float deltaX,float deltaY)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170038)

<a id="sym-1172057"></a>

## FAndroidInputInterface::MouseWheelEvent

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 278 · prototype

```
void FAndroidInputInterface::MouseWheelEvent(int32 deviceId,float wheelDelta)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170039)

<a id="sym-1172058"></a>

## FAndroidInputInterface::MouseButtonEvent

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 279 · prototype

```
void FAndroidInputInterface::MouseButtonEvent(int32 deviceId,int32 buttonId,bool buttonDown)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170040)

<a id="sym-1172059"></a>

## FAndroidInputInterface::DeferMessage

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 281 · prototype

```
void FAndroidInputInterface::DeferMessage(const FDeferredAndroidMessage & DeferredMessage)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170041)

<a id="sym-1172060"></a>

## FAndroidInputInterface::QueueMotionData

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 283 · prototype

```
void FAndroidInputInterface::QueueMotionData(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170042)

<a id="sym-1172061"></a>

## FAndroidInputInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 288 · prototype

```
void FAndroidInputInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170010)

Комментарий исходника

```
Force Feedback implementation
```

<a id="sym-1172062"></a>

## FAndroidInputInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 289 · prototype

```
void FAndroidInputInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170011)

<a id="sym-1172063"></a>

## FAndroidInputInterface::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 290 · prototype

```
void FAndroidInputInterface::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170012)

<a id="sym-1172064"></a>

## FAndroidInputInterface::SetLightColor

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 291 · prototype

```
void FAndroidInputInterface::SetLightColor(int32 ControllerId,FColor Color)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170008)

<a id="sym-1172065"></a>

## FAndroidInputInterface::ResetLightColor

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 292 · prototype

```
void FAndroidInputInterface::ResetLightColor(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170009)

<a id="sym-1172066"></a>

## FAndroidInputInterface::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 294 · function

```
void FAndroidInputInterface::SetGamepadsAllowed(bool bAllowed)
```

Выполняет присваивание bAllowControllers из bAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–294

```
294 Записывает в bAllowControllers значение bAllowed
```

<a id="sym-1172067"></a>

## FAndroidInputInterface::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 295 · function

```
void FAndroidInputInterface::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

Выполняет присваивание bControllersBlockDeviceFeedback из bBlock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в bControllersBlockDeviceFeedback значение bBlock
```

<a id="sym-1172068"></a>

## FAndroidInputInterface::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 297 · prototype

```
bool FAndroidInputInterface::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170014)

<a id="sym-1172069"></a>

## FAndroidInputInterface::AddExternalInputDevice

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 300 · prototype

```
void FAndroidInputInterface::AddExternalInputDevice(TSharedPtr<class IInputDevice> InputDevice)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170004)

<a id="sym-1172070"></a>

## FAndroidInputInterface::GetCursor

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 302 · function

```
const TSharedPtr<ICursor> FAndroidInputInterface::GetCursor() const
```

AST · строки 302–302

```
302 Возвращает Cursor
```

<a id="sym-1172071"></a>

## FAndroidInputInterface::FAndroidInputInterface

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 306 · prototype

```
FAndroidInputInterface::FAndroidInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,const TSharedPtr<ICursor> & InCursor)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169997)

<a id="sym-1172072"></a>

## FAndroidInputInterface::GetInputDeviceByDeviceId

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 308 · prototype

```
bool FAndroidInputInterface::GetInputDeviceByDeviceId(int32 DeviceId,FAndroidInputDeviceInfo ** OutDeviceInfo,FAndroidGamepadDeviceMapping ** OutDeviceData=nullptr)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170027)

<a id="sym-1172073"></a>

## FAndroidInputInterface::GetInputDeviceByControllerId

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 309 · prototype

```
bool FAndroidInputInterface::GetInputDeviceByControllerId(int32 ControllerId,FAndroidInputDeviceInfo ** OutDeviceInfo,FAndroidGamepadDeviceMapping ** OutDeviceData=nullptr)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170028)

<a id="sym-1172074"></a>

## FAndroidInputInterface::MapControllerToPlayer

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 311 · prototype

```
void FAndroidInputInterface::MapControllerToPlayer(const FString & ControllerDesciptor,EInputDeviceConnectionState State)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170005)

<a id="sym-1172075"></a>

## FAndroidInputInterface::AddPendingInputDevice

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 312 · prototype

```
void FAndroidInputInterface::AddPendingInputDevice(int32 DeviceId,InputDeviceType DeviceType)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170029)

<a id="sym-1172076"></a>

## FAndroidInputInterface::RemoveInputDevice

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 313 · prototype

```
void FAndroidInputInterface::RemoveInputDevice(int32 DeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170030)

<a id="sym-1172077"></a>

## FAndroidInputInterface::DumpInputDevices

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 314 · prototype

```
void FAndroidInputInterface::DumpInputDevices()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170032)

<a id="sym-1172078"></a>

## FAndroidInputInterface::GetControllerClass

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 318 · prototype

```
ControllerClassType FAndroidInputInterface::GetControllerClass(int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170026)

<a id="sym-1172079"></a>

## FAndroidInputInterface::FindControllerId

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 323 · prototype

```
int32 FAndroidInputInterface::FindControllerId(int32 DeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170025)

Комментарий исходника

```
Find controller ID(index) corresponding to validated deviceId (returns -1 if not found)
```

<a id="sym-1172080"></a>

## FAndroidInputInterface::UpdateVibeMotors

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 326 · prototype

```
void FAndroidInputInterface::UpdateVibeMotors()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170018)

Комментарий исходника

```
Push Vibration changes to the main device
```

<a id="sym-1172081"></a>

## FAndroidInputInterface::UpdateControllerVibeMotors

Source/Runtime/ApplicationCore/Public/Android/AndroidInputInterface.h, строка 329 · prototype

```
void FAndroidInputInterface::UpdateControllerVibeMotors(int32 DeviceId,ControllerClassType ControllerClass,FAndroidControllerVibeState & State)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170019)

Комментарий исходника

```
Push Vibration changes to the controller
```

<a id="sym-1172082"></a>

## FAndroidJavaMediaFrameData::FAndroidJavaMediaFrameData

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 15 · prototype

```
FAndroidJavaMediaFrameData::FAndroidJavaMediaFrameData()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170046)

<a id="sym-1172083"></a>

## FAndroidJavaMediaFrameData::~FAndroidJavaMediaFrameData

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 16 · prototype

```
FAndroidJavaMediaFrameData::~FAndroidJavaMediaFrameData()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170047)

<a id="sym-1172084"></a>

## FAndroidJavaMediaFrameData::FAndroidJavaMediaFrameData

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 18 · prototype

```
FAndroidJavaMediaFrameData::FAndroidJavaMediaFrameData(const FAndroidJavaMediaFrameData & Other)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172085"></a>

## FAndroidJavaMediaFrameData::operator =

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 19 · prototype

```
FAndroidJavaMediaFrameData & FAndroidJavaMediaFrameData::operator =(const FAndroidJavaMediaFrameData & Other)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1172086"></a>

## FAndroidJavaMediaFrameData::operator =

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 21 · prototype

```
FAndroidJavaMediaFrameData & FAndroidJavaMediaFrameData::operator =(FAndroidJavaMediaFrameData & Other)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170048)

<a id="sym-1172087"></a>

## FAndroidJavaMediaFrameData::operator bool

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 23 · function

```
FAndroidJavaMediaFrameData::operator bool() const
```

Границы Ctags · строки 23–26

```
25 Возвращает (FrameDataGlobalRef != nullptr)
```

<a id="sym-1172088"></a>

## FAndroidJavaMediaFrameData::IsReadyToClean

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 28 · function

```
bool FAndroidJavaMediaFrameData::IsReadyToClean()
```

AST · строки 28–35

```
30 Если (Fence.IsValid())
32   Возвращает (Fence->Poll())
34 Возвращает true
```

<a id="sym-1172089"></a>

## FAndroidJavaMediaFrameData::Set

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 37 · prototype

```
bool FAndroidJavaMediaFrameData::Set(jobject InFrameData)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170049)

<a id="sym-1172090"></a>

## FAndroidJavaMediaFrameData::CleanUp

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 38 · prototype

```
void FAndroidJavaMediaFrameData::CleanUp()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170051)

<a id="sym-1172091"></a>

## FAndroidJavaMediaFrameData::Extract

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 40 · prototype

```
jobject FAndroidJavaMediaFrameData::Extract()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170050)

<a id="sym-1172092"></a>

## FAndroidJavaMediaFrameData::ExtractToTextureVulkan

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 41 · prototype

```
bool FAndroidJavaMediaFrameData::ExtractToTextureVulkan(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,IMediaTextureSample * TextureSample)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170052)

<a id="sym-1172093"></a>

## FAndroidJavaMediaFrameData::ExtractToTextureOES

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaFrameData.h, строка 42 · prototype

```
bool FAndroidJavaMediaFrameData::ExtractToTextureOES(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,IMediaTextureSample * TextureSample)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170053)

<a id="sym-1172094"></a>

## FJavaAndroidMediaDataSource::FJavaAndroidMediaDataSource

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 14 · prototype

```
FJavaAndroidMediaDataSource::FJavaAndroidMediaDataSource(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170058)

<a id="sym-1172095"></a>

## FJavaAndroidMediaDataSource::~FJavaAndroidMediaDataSource

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 17 · prototype

```
FJavaAndroidMediaDataSource::~FJavaAndroidMediaDataSource()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170059)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1172096"></a>

## FJavaAndroidMediaDataSource::GetSize

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 20 · prototype

```
int64 FJavaAndroidMediaDataSource::GetSize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170060)

<a id="sym-1172097"></a>

## FJavaAndroidMediaDataSource::GetCurrentPosition

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 21 · prototype

```
int64 FJavaAndroidMediaDataSource::GetCurrentPosition()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170061)

<a id="sym-1172098"></a>

## FJavaAndroidMediaDataSource::ReadAt

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 22 · prototype

```
int32 FJavaAndroidMediaDataSource::ReadAt(int64 Position,uint8 * Buffer,int32 Count)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170062)

<a id="sym-1172099"></a>

## UE::Jni::FMediaPlayer14::nativeReadAt

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 49 · prototype

```
jint JNICALL UE::Jni::FMediaPlayer14::nativeReadAt(JNIEnv * env,jobject thiz,jlong Identifier,jlong Position,Nio::FByteBuffer * Buffer,jint Offset,jint Count)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170057)

<a id="sym-1172100"></a>

## FJavaAndroidMediaPlayer::FJavaAndroidMediaPlayer

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 102 · prototype

```
FJavaAndroidMediaPlayer::FJavaAndroidMediaPlayer(bool swizzlePixels,bool vulkanRenderer,bool needTrackInfo,bool forceBitmapRenderLegacy=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170063)

<a id="sym-1172101"></a>

## FJavaAndroidMediaPlayer::~FJavaAndroidMediaPlayer

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 103 · prototype

```
FJavaAndroidMediaPlayer::~FJavaAndroidMediaPlayer()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170064)

<a id="sym-1172102"></a>

## FJavaAndroidMediaPlayer::GetDuration

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 104 · prototype

```
int32 FJavaAndroidMediaPlayer::GetDuration()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170065)

<a id="sym-1172103"></a>

## FJavaAndroidMediaPlayer::Reset

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 105 · prototype

```
void FJavaAndroidMediaPlayer::Reset()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170066)

<a id="sym-1172104"></a>

## FJavaAndroidMediaPlayer::Stop

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 106 · prototype

```
void FJavaAndroidMediaPlayer::Stop()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170067)

<a id="sym-1172105"></a>

## FJavaAndroidMediaPlayer::GetCurrentPosition

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 107 · prototype

```
int32 FJavaAndroidMediaPlayer::GetCurrentPosition()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170068)

<a id="sym-1172106"></a>

## FJavaAndroidMediaPlayer::IsLooping

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 108 · prototype

```
bool FJavaAndroidMediaPlayer::IsLooping()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170069)

<a id="sym-1172107"></a>

## FJavaAndroidMediaPlayer::IsPlaying

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 109 · prototype

```
bool FJavaAndroidMediaPlayer::IsPlaying()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170070)

<a id="sym-1172108"></a>

## FJavaAndroidMediaPlayer::IsPrepared

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 110 · prototype

```
bool FJavaAndroidMediaPlayer::IsPrepared()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170071)

<a id="sym-1172109"></a>

## FJavaAndroidMediaPlayer::DidComplete

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 111 · prototype

```
bool FJavaAndroidMediaPlayer::DidComplete()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170072)

<a id="sym-1172110"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 112 · prototype

```
bool FJavaAndroidMediaPlayer::SetDataSource(const FString & Url)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170073)

<a id="sym-1172111"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 113 · prototype

```
bool FJavaAndroidMediaPlayer::SetDataSource(const TSharedRef<FArchive,ESPMode::ThreadSafe> & InArchive)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170074)

<a id="sym-1172112"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 114 · prototype

```
bool FJavaAndroidMediaPlayer::SetDataSource(const FString & MoviePathOnDevice,int64 offset,int64 size)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170075)

<a id="sym-1172113"></a>

## FJavaAndroidMediaPlayer::SetDataSource

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 115 · prototype

```
bool FJavaAndroidMediaPlayer::SetDataSource(jobject AssetMgr,const FString & AssetPath,int64 offset,int64 size)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170076)

<a id="sym-1172114"></a>

## FJavaAndroidMediaPlayer::Prepare

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 116 · prototype

```
bool FJavaAndroidMediaPlayer::Prepare()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170077)

<a id="sym-1172115"></a>

## FJavaAndroidMediaPlayer::PrepareAsync

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 117 · prototype

```
bool FJavaAndroidMediaPlayer::PrepareAsync()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170078)

<a id="sym-1172116"></a>

## FJavaAndroidMediaPlayer::SeekTo

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 118 · prototype

```
void FJavaAndroidMediaPlayer::SeekTo(int32 Milliseconds)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170079)

<a id="sym-1172117"></a>

## FJavaAndroidMediaPlayer::SetLooping

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 119 · prototype

```
void FJavaAndroidMediaPlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170080)

<a id="sym-1172118"></a>

## FJavaAndroidMediaPlayer::Release

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 120 · prototype

```
void FJavaAndroidMediaPlayer::Release()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170081)

<a id="sym-1172119"></a>

## FJavaAndroidMediaPlayer::GetVideoHeight

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 121 · prototype

```
int32 FJavaAndroidMediaPlayer::GetVideoHeight()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170082)

<a id="sym-1172120"></a>

## FJavaAndroidMediaPlayer::GetVideoWidth

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 122 · prototype

```
int32 FJavaAndroidMediaPlayer::GetVideoWidth()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170083)

<a id="sym-1172121"></a>

## FJavaAndroidMediaPlayer::SetVideoEnabled

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 123 · prototype

```
void FJavaAndroidMediaPlayer::SetVideoEnabled(bool enabled=true)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170084)

<a id="sym-1172122"></a>

## FJavaAndroidMediaPlayer::SetAudioEnabled

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 124 · prototype

```
void FJavaAndroidMediaPlayer::SetAudioEnabled(bool enabled=true)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170085)

<a id="sym-1172123"></a>

## FJavaAndroidMediaPlayer::SetAudioVolume

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 125 · prototype

```
void FJavaAndroidMediaPlayer::SetAudioVolume(float Volume)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170086)

<a id="sym-1172124"></a>

## FJavaAndroidMediaPlayer::IsUsingBitmapRendererImageReader

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 126 · prototype

```
bool FJavaAndroidMediaPlayer::IsUsingBitmapRendererImageReader()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170088)

<a id="sym-1172125"></a>

## FJavaAndroidMediaPlayer::GetVideoLastMediaFrameData

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 127 · prototype

```
jobject FJavaAndroidMediaPlayer::GetVideoLastMediaFrameData()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170089)

<a id="sym-1172126"></a>

## FJavaAndroidMediaPlayer::GetVideoLastFrameData

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 128 · prototype

```
bool FJavaAndroidMediaPlayer::GetVideoLastFrameData(void * & outPixels,int64 & outCount)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170090)

<a id="sym-1172127"></a>

## FJavaAndroidMediaPlayer::Start

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 129 · prototype

```
void FJavaAndroidMediaPlayer::Start()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170091)

<a id="sym-1172128"></a>

## FJavaAndroidMediaPlayer::Pause

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 130 · prototype

```
void FJavaAndroidMediaPlayer::Pause()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170092)

<a id="sym-1172129"></a>

## FJavaAndroidMediaPlayer::GetVideoLastFrame

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 131 · prototype

```
bool FJavaAndroidMediaPlayer::GetVideoLastFrame(int32 destTexture)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170096)

<a id="sym-1172130"></a>

## FJavaAndroidMediaPlayer::SelectTrack

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 132 · prototype

```
bool FJavaAndroidMediaPlayer::SelectTrack(int32 index)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170098)

<a id="sym-1172131"></a>

## FJavaAndroidMediaPlayer::GetAudioTracks

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 133 · prototype

```
bool FJavaAndroidMediaPlayer::GetAudioTracks(TArray<FAudioTrack> & AudioTracks)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170099)

<a id="sym-1172132"></a>

## FJavaAndroidMediaPlayer::GetCaptionTracks

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 134 · prototype

```
bool FJavaAndroidMediaPlayer::GetCaptionTracks(TArray<FCaptionTrack> & CaptionTracks)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170100)

<a id="sym-1172133"></a>

## FJavaAndroidMediaPlayer::GetVideoTracks

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 135 · prototype

```
bool FJavaAndroidMediaPlayer::GetVideoTracks(TArray<FVideoTrack> & VideoTracks)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170101)

<a id="sym-1172134"></a>

## FJavaAndroidMediaPlayer::DidResolutionChange

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 136 · prototype

```
bool FJavaAndroidMediaPlayer::DidResolutionChange()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170093)

<a id="sym-1172135"></a>

## FJavaAndroidMediaPlayer::GetExternalTextureId

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 137 · prototype

```
int32 FJavaAndroidMediaPlayer::GetExternalTextureId()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170094)

<a id="sym-1172136"></a>

## FJavaAndroidMediaPlayer::UpdateVideoFrame

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 138 · prototype

```
bool FJavaAndroidMediaPlayer::UpdateVideoFrame(int32 ExternalTextureId,int32 * CurrentPosition,bool * bRegionChanged)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170095)

<a id="sym-1172137"></a>

## FJavaAndroidMediaPlayer::GetClassName

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 141 · prototype

```
FName FJavaAndroidMediaPlayer::GetClassName()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170097)

<a id="sym-1172138"></a>

## FJavaAndroidMediaPlayer::SelectBitmapRenderer

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 238 · prototype

```
void FJavaAndroidMediaPlayer::SelectBitmapRenderer()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170087)

<a id="sym-1172139"></a>

## FJavaAndroidMediaPlayer::GetVideoTexture

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 241 · function

```
FTextureRHIRef FJavaAndroidMediaPlayer::GetVideoTexture()
```

AST · строки 241–244

```
243 Возвращает VideoTexture
```

<a id="sym-1172140"></a>

## FJavaAndroidMediaPlayer::SetVideoTexture

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 246 · function

```
void FJavaAndroidMediaPlayer::SetVideoTexture(FTextureRHIRef Texture)
```

Выполняет присваивание VideoTexture из Texture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в VideoTexture значение Texture
```

<a id="sym-1172141"></a>

## FJavaAndroidMediaPlayer::SetVideoTextureValid

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 251 · function

```
void FJavaAndroidMediaPlayer::SetVideoTextureValid(bool Condition)
```

Выполняет присваивание bVideoTextureValid из Condition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в bVideoTextureValid значение Condition
```

<a id="sym-1172142"></a>

## FJavaAndroidMediaPlayer::IsVideoTextureValid

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 256 · function

```
bool FJavaAndroidMediaPlayer::IsVideoTextureValid()
```

AST · строки 256–259

```
258 Возвращает bVideoTextureValid
```

<a id="sym-1172143"></a>

## FJavaAndroidMediaPlayer::GetUScale

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 261 · function

```
float FJavaAndroidMediaPlayer::GetUScale()
```

AST · строки 261–261

```
261 Возвращает UScale
```

<a id="sym-1172144"></a>

## FJavaAndroidMediaPlayer::GetUOffset

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 262 · function

```
float FJavaAndroidMediaPlayer::GetUOffset()
```

AST · строки 262–262

```
262 Возвращает UOffset
```

<a id="sym-1172145"></a>

## FJavaAndroidMediaPlayer::GetVScale

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 264 · function

```
float FJavaAndroidMediaPlayer::GetVScale()
```

AST · строки 264–264

```
264 Возвращает VScale
```

<a id="sym-1172146"></a>

## FJavaAndroidMediaPlayer::GetVOffset

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 265 · function

```
float FJavaAndroidMediaPlayer::GetVOffset()
```

AST · строки 265–265

```
265 Возвращает VOffset
```

<a id="sym-1172147"></a>

## FJavaAndroidMediaPlayer::GetMediaDataSourcePtr

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 272 · prototype

```
TSharedPtr<FJavaAndroidMediaDataSource,ESPMode::ThreadSafe> FJavaAndroidMediaPlayer::GetMediaDataSourcePtr(int64 Identifier)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170055)

<a id="sym-1172148"></a>

## FJavaAndroidMediaPlayer::AddMediaDataSourcePtr

Source/Runtime/ApplicationCore/Public/Android/AndroidJavaMediaPlayer.h, строка 273 · prototype

```
void FJavaAndroidMediaPlayer::AddMediaDataSourcePtr(int64 Identifier,TSharedPtr<FJavaAndroidMediaDataSource,ESPMode::ThreadSafe> MediaDataSource)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170056)

<a id="sym-1172149"></a>

## FAndroidApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 9 · prototype

```
void FAndroidApplicationMisc::LoadPreInitModules()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170102)

<a id="sym-1172150"></a>

## FAndroidApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 10 · prototype

```
class:FFeedbackContext * FAndroidApplicationMisc::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170103)

<a id="sym-1172151"></a>

## FAndroidApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 11 · prototype

```
class:FOutputDeviceError * FAndroidApplicationMisc::GetErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170104)

<a id="sym-1172152"></a>

## FAndroidApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 12 · prototype

```
class:GenericApplication * FAndroidApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170105)

<a id="sym-1172153"></a>

## FAndroidApplicationMisc::RequestMinimize

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 13 · prototype

```
void FAndroidApplicationMisc::RequestMinimize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170106)

<a id="sym-1172154"></a>

## FAndroidApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 14 · prototype

```
bool FAndroidApplicationMisc::IsScreensaverEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170107)

<a id="sym-1172155"></a>

## FAndroidApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 15 · prototype

```
bool FAndroidApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170108)

<a id="sym-1172156"></a>

## FAndroidApplicationMisc::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 16 · prototype

```
void FAndroidApplicationMisc::SetGamepadsAllowed(bool bAllowed)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170109)

<a id="sym-1172157"></a>

## FAndroidApplicationMisc::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 17 · prototype

```
void FAndroidApplicationMisc::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170110)

<a id="sym-1172158"></a>

## FAndroidApplicationMisc::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 18 · prototype

```
void FAndroidApplicationMisc::ResetGamepadAssignments()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170111)

<a id="sym-1172159"></a>

## FAndroidApplicationMisc::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 19 · prototype

```
void FAndroidApplicationMisc::ResetGamepadAssignmentToController(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170112)

<a id="sym-1172160"></a>

## FAndroidApplicationMisc::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 20 · prototype

```
bool FAndroidApplicationMisc::IsControllerAssignedToGamepad(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170113)

<a id="sym-1172161"></a>

## FAndroidApplicationMisc::GetGamepadControllerName

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 21 · prototype

```
FString FAndroidApplicationMisc::GetGamepadControllerName(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170114)

<a id="sym-1172162"></a>

## FAndroidApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 22 · prototype

```
void FAndroidApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170116)

<a id="sym-1172163"></a>

## FAndroidApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 23 · prototype

```
void FAndroidApplicationMisc::ClipboardPaste(class FString & Dest)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170118)

<a id="sym-1172164"></a>

## FAndroidApplicationMisc::ComputePhysicalScreenDensity

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 24 · prototype

```
EScreenPhysicalAccuracy FAndroidApplicationMisc::ComputePhysicalScreenDensity(int32 & OutScreenDensity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170124)

<a id="sym-1172165"></a>

## FAndroidApplicationMisc::ComputePhysicalScreenDimensions

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 25 · prototype

```
EScreenPhysicalAccuracy FAndroidApplicationMisc::ComputePhysicalScreenDimensions(FVector2f & OutScreenDimensions,float & OutScreenSize)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170125)

<a id="sym-1172166"></a>

## FAndroidApplicationMisc::EnableMotionData

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 26 · prototype

```
void FAndroidApplicationMisc::EnableMotionData(bool bEnable)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170119)

<a id="sym-1172167"></a>

## FAndroidApplicationMisc::GetNativePhysicalScreenDensity

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 28 · prototype

```
EScreenPhysicalAccuracy FAndroidApplicationMisc::GetNativePhysicalScreenDensity(int32 & OutScreenDensity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170126)

<a id="sym-1172168"></a>

## FAndroidApplicationMisc::GetNativePhysicalScreenResolution

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformApplicationMisc.h, строка 29 · prototype

```
void FAndroidApplicationMisc::GetNativePhysicalScreenResolution(FIntVector2 & OutScreenResolution)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170127)

<a id="sym-1172169"></a>

## IAndroidFramePacer::Init

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 17 · prototype

```
void IAndroidFramePacer::Init()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172170"></a>

## IAndroidFramePacer::~IAndroidFramePacer

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 18 · prototype

```
IAndroidFramePacer::~IAndroidFramePacer()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172171"></a>

## IAndroidFramePacer::SwapBuffers

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 19 · function

```
bool IAndroidFramePacer::SwapBuffers(struct FPlatformOpenGLSurfaceContext * SurfaceContext,bool bLockToVsync)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1172172"></a>

## IAndroidFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 20 · prototype

```
bool IAndroidFramePacer::SupportsFramePace(int32 QueryFramePace)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172173"></a>

## FAndroidOpenGLFramePacer::Init

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 25 · prototype

```
void FAndroidOpenGLFramePacer::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172174"></a>

## FAndroidOpenGLFramePacer::~FAndroidOpenGLFramePacer

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 26 · prototype

```
FAndroidOpenGLFramePacer::~FAndroidOpenGLFramePacer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172175"></a>

## FAndroidOpenGLFramePacer::SwapBuffers

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 27 · prototype

```
bool FAndroidOpenGLFramePacer::SwapBuffers(struct FPlatformOpenGLSurfaceContext * SurfaceContext,bool bLockToVsync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172176"></a>

## FAndroidOpenGLFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 28 · prototype

```
bool FAndroidOpenGLFramePacer::SupportsFramePace(int32 QueryFramePace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172177"></a>

## FAndroidOpenGLFramePacer::InitSwappy

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 31 · prototype

```
void FAndroidOpenGLFramePacer::InitSwappy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172178"></a>

## FAndroidOpenGLFramePacer::SupportsFramePaceInternal

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 32 · prototype

```
bool FAndroidOpenGLFramePacer::SupportsFramePaceInternal(int32 QueryFramePace,int32 & OutRefreshRate,int32 & OutSyncInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172179"></a>

## FAndroidVulkanFramePacer::Init

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 53 · prototype

```
void FAndroidVulkanFramePacer::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172180"></a>

## FAndroidVulkanFramePacer::~FAndroidVulkanFramePacer

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 54 · prototype

```
FAndroidVulkanFramePacer::~FAndroidVulkanFramePacer()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172181"></a>

## FAndroidVulkanFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 55 · prototype

```
bool FAndroidVulkanFramePacer::SupportsFramePace(int32 QueryFramePace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172182"></a>

## FAndroidVulkanFramePacer::SupportsFramePaceInternal

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 57 · prototype

```
bool FAndroidVulkanFramePacer::SupportsFramePaceInternal(int32 QueryFramePace,int32 & OutRefreshRate,int32 & OutSyncInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172183"></a>

## FAndroidPlatformRHIFramePacer::IsEnabled

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 64 · prototype

```
bool FAndroidPlatformRHIFramePacer::IsEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170129)

Комментарий исходника

```
FGenericPlatformRHIFramePacer interface
```

<a id="sym-1172184"></a>

## FAndroidPlatformRHIFramePacer::Destroy

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 65 · prototype

```
void FAndroidPlatformRHIFramePacer::Destroy()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170133)

<a id="sym-1172185"></a>

## FAndroidPlatformRHIFramePacer::GetFramePace

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 66 · prototype

```
int32 FAndroidPlatformRHIFramePacer::GetFramePace()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170130)

<a id="sym-1172186"></a>

## FAndroidPlatformRHIFramePacer::SetFramePace

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 67 · prototype

```
int32 FAndroidPlatformRHIFramePacer::SetFramePace(int32 FramePace)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170131)

<a id="sym-1172187"></a>

## FAndroidPlatformRHIFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 68 · function

```
bool FAndroidPlatformRHIFramePacer::SupportsFramePace(int32 QueryFramePace)
```

AST · строки 68–68

```
68 Возвращает (ensure(FramePacer)) ? FramePacer->SupportsFramePace(QueryFramePace) : false
```

<a id="sym-1172188"></a>

## FAndroidPlatformRHIFramePacer::Init

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 71 · prototype

```
void FAndroidPlatformRHIFramePacer::Init(IAndroidFramePacer * InFramePacer)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170128)

Комментарий исходника

```
FAndroidPlatformRHIFramePacer interface
```

<a id="sym-1172189"></a>

## FAndroidPlatformRHIFramePacer::GetLegacySyncInterval

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 72 · prototype

```
int32 FAndroidPlatformRHIFramePacer::GetLegacySyncInterval()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170132)

<a id="sym-1172190"></a>

## FAndroidPlatformRHIFramePacer::SwapBuffers

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformFramePacer.h, строка 73 · function

```
void FAndroidPlatformRHIFramePacer::SwapBuffers(struct FPlatformOpenGLSurfaceContext * SurfaceContext,bool bLockToVsync)
```

AST · строки 73–73

```
73 Если (ensure(FramePacer))
73   Вызывает FramePacer->SwapBuffers(SurfaceContext, bLockToVsync)
```

<a id="sym-1172191"></a>

## FAndroidPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Public/Android/AndroidPlatformSurvey.h, строка 16 · prototype

```
bool FAndroidPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170134)

<a id="sym-1172192"></a>

## FAndroidWindow::~FAndroidWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 24 · prototype

```
FAndroidWindow::~FAndroidWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170139)

<a id="sym-1172193"></a>

## FAndroidWindow::Make

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 31 · prototype

```
TSharedRef<FAndroidWindow> FAndroidWindow::Make()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170140)

Комментарий исходника

```
Create a new FAndroidWindow.

@param OwnerWindow		The SlateWindow for which we are crating a backing AndroidWindow
@param InParent			Parent iOS window; usually NULL.
```

<a id="sym-1172194"></a>

## FAndroidWindow::Destroy

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 33 · prototype

```
void FAndroidWindow::Destroy()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170142)

<a id="sym-1172195"></a>

## FAndroidWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 35 · function

```
void * FAndroidWindow::GetOSWindowHandle() const
```

AST · строки 35–35

```
35 Возвращает (void*) this
```

<a id="sym-1172196"></a>

## FAndroidWindow::Initialize

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 37 · prototype

```
void FAndroidWindow::Initialize(class FAndroidApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FAndroidWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170143)

<a id="sym-1172197"></a>

## FAndroidWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 40 · prototype

```
bool FAndroidWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170144)

Комментарий исходника

```
Returns the rectangle of the screen the window is associated with
```

<a id="sym-1172198"></a>

## FAndroidWindow::SetOSWindowHandle

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 42 · prototype

```
void FAndroidWindow::SetOSWindowHandle(void *)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170145)

<a id="sym-1172199"></a>

## FAndroidWindow::GetScreenRect

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 44 · prototype

```
FPlatformRect FAndroidWindow::GetScreenRect(bool bUseEventThreadWindow=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170166)

<a id="sym-1172200"></a>

## FAndroidWindow::InvalidateCachedScreenRect

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 45 · prototype

```
void FAndroidWindow::InvalidateCachedScreenRect()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170152)

<a id="sym-1172201"></a>

## FAndroidWindow::CalculateSurfaceSize

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 49 · prototype

```
void FAndroidWindow::CalculateSurfaceSize(int32_t & SurfaceWidth,int32_t & SurfaceHeight,bool bUseEventThreadWindow=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170167)

Комментарий исходника

```
When bUseEventThreadWindow == false this uses dimensions cached when the game thread processes android events.
When bUseEventThreadWindow == true this uses dimensions directly from the android event thread, unless called from event thread this requires acquiring GAndroidWindowLock to use.
```

<a id="sym-1172202"></a>

## FAndroidWindow::OnWindowOrientationChanged

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 50 · prototype

```
bool FAndroidWindow::OnWindowOrientationChanged(EDeviceScreenOrientation DeviceScreenOrientation)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170168)

<a id="sym-1172203"></a>

## FAndroidWindow::GetDepthBufferPreference

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 52 · prototype

```
int32 FAndroidWindow::GetDepthBufferPreference()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170151)

<a id="sym-1172204"></a>

## FAndroidWindow::AcquireWindowRef

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 54 · prototype

```
void FAndroidWindow::AcquireWindowRef(ANativeWindow * InWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170153)

<a id="sym-1172205"></a>

## FAndroidWindow::ReleaseWindowRef

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 55 · prototype

```
void FAndroidWindow::ReleaseWindowRef(ANativeWindow * InWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170154)

<a id="sym-1172206"></a>

## FAndroidWindow::GetHardwareWindow_EventThread

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 58 · prototype

```
void * FAndroidWindow::GetHardwareWindow_EventThread()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170156)

Комментарий исходника

```
This returns the current hardware window as set from the event thread.
```

<a id="sym-1172207"></a>

## FAndroidWindow::SetHardwareWindow_EventThread

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 59 · prototype

```
void FAndroidWindow::SetHardwareWindow_EventThread(void * InWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170155)

<a id="sym-1172208"></a>

## FAndroidWindow::WaitForHardwareWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 64 · prototype

```
void * FAndroidWindow::WaitForHardwareWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170161)

Комментарий исходника

```
Waits on the current thread for a hardware window and returns it. 
 May return nullptr if the application is shutting down.
```

<a id="sym-1172209"></a>

## FAndroidWindow::IsPortraitOrientation

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 66 · prototype

```
bool FAndroidWindow::IsPortraitOrientation()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170149)

<a id="sym-1172210"></a>

## FAndroidWindow::GetSafezone

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 67 · prototype

```
FVector4 FAndroidWindow::GetSafezone(bool bPortrait)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170150)

<a id="sym-1172211"></a>

## FAndroidWindow::SetWindowDimensions_EventThread

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 70 · prototype

```
void FAndroidWindow::SetWindowDimensions_EventThread(ANativeWindow * DimensionWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170158)

Комментарий исходника

```
called by the Android event thread to initially set the current window dimensions.
```

<a id="sym-1172212"></a>

## FAndroidWindow::EventManagerUpdateWindowDimensions

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 73 · prototype

```
void FAndroidWindow::EventManagerUpdateWindowDimensions(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170159)

Комментарий исходника

```
Called by the event manager to update the cached window dimensions to match the event it is processing.
```

<a id="sym-1172213"></a>

## FAndroidWindow::GetNativeWindowResolution

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 75 · prototype

```
bool FAndroidWindow::GetNativeWindowResolution(int32_t & OutWidth,int32_t & OutHeight) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170160)

<a id="sym-1172214"></a>

## FAndroidWindow::SetWindowMode

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 77 · function

```
void FAndroidWindow::SetWindowMode(EWindowMode::Type InNewWindowMode)
```

Выполняет присваивание WindowMode из InNewWindowMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в WindowMode значение InNewWindowMode
```

<a id="sym-1172215"></a>

## FAndroidWindow::FNativeAccessor::FNativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 83 · function

```
FAndroidWindow::FNativeAccessor::FNativeAccessor()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1172216"></a>

## FAndroidWindow::FNativeAccessor::FNativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 85 · function

```
FAndroidWindow::FNativeAccessor::FNativeAccessor(FNativeAccessor && obj)
```

AST · строки 85–90

```
87 Записывает в ProtectedObj значение obj.ProtectedObj
88 Записывает в bWriteAccess значение obj.bWriteAccess
89 Записывает в obj.ProtectedObj значение nullptr
```

<a id="sym-1172217"></a>

## FAndroidWindow::FNativeAccessor::FNativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 92 · prototype

```
FAndroidWindow::FNativeAccessor::FNativeAccessor(const FNativeAccessor &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172218"></a>

## FAndroidWindow::FNativeAccessor::FNativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 93 · function

```
FAndroidWindow::FNativeAccessor::FNativeAccessor(bool bWriteAccessIn,FAndroidWindow * ProtectedObjIn)
```

AST · строки 93–103

```
93 Инициализирует — : bWriteAccess(bWriteAccessIn), ProtectedObj(ProtectedObjIn)
95 Если (bWriteAccess)
97   Вызывает ProtectedObj->ANativeHandleMutex.Lock()
99 Иначе
101   Вызывает ProtectedObj->ANativeHandleMutex.LockShared()
```

<a id="sym-1172219"></a>

## FAndroidWindow::FNativeAccessor::~FNativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 105 · function

```
FAndroidWindow::FNativeAccessor::~FNativeAccessor()
```

AST · строки 105–118

```
107 Если (ProtectedObj)
109   Если (bWriteAccess)
111     Вызывает ProtectedObj->ANativeHandleMutex.Unlock()
113   Иначе
115     Вызывает ProtectedObj->ANativeHandleMutex.UnlockShared()
```

<a id="sym-1172220"></a>

## FAndroidWindow::FNativeAccessor::Get

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 120 · function

```
FAndroidWindow * FAndroidWindow::FNativeAccessor::Get()
```

AST · строки 120–120

```
120 Возвращает ProtectedObj
```

<a id="sym-1172221"></a>

## FAndroidWindow::FNativeAccessor::Get

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 121 · function

```
const FAndroidWindow * FAndroidWindow::FNativeAccessor::Get() const
```

AST · строки 121–121

```
121 Возвращает ProtectedObj
```

<a id="sym-1172222"></a>

## FAndroidWindow::FNativeAccessor::operator ->

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 123 · function

```
FAndroidWindow * FAndroidWindow::FNativeAccessor::operator ->()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Get()
```

<a id="sym-1172223"></a>

## FAndroidWindow::FNativeAccessor::operator ->

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 124 · function

```
const FAndroidWindow * FAndroidWindow::FNativeAccessor::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает Get()
```

<a id="sym-1172224"></a>

## FAndroidWindow::FNativeAccessor::SetANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 126 · function

```
void FAndroidWindow::FNativeAccessor::SetANativeWindow(ANativeWindow * ANativeHandle)
```

AST · строки 126–131

```
128 Вызывает check(bWriteAccess)
129 Записывает в ProtectedObj->PreviousANativeHandle значение ProtectedObj->CurrentANativeHandle
130 Записывает в ProtectedObj->CurrentANativeHandle значение ANativeHandle
```

<a id="sym-1172225"></a>

## FAndroidWindow::FNativeAccessor::GetANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 132 · function

```
ANativeWindow * FAndroidWindow::FNativeAccessor::GetANativeWindow() const
```

AST · строки 132–132

```
132 Возвращает ProtectedObj->CurrentANativeHandle
```

<a id="sym-1172226"></a>

## FAndroidWindow::FNativeAccessor::GetPreviousANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 133 · function

```
ANativeWindow * FAndroidWindow::FNativeAccessor::GetPreviousANativeWindow() const
```

AST · строки 133–133

```
133 Возвращает ProtectedObj->PreviousANativeHandle
```

<a id="sym-1172227"></a>

## FAndroidWindow::GetANativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 136 · function

```
FNativeAccessor FAndroidWindow::GetANativeAccessor(bool bWriteAccess)
```

Возвращает результат FNativeAccessor с аргументами bWriteAccess, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает FNativeAccessor(bWriteAccess, this)
```

<a id="sym-1172228"></a>

## FAndroidWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 143 · function

```
EWindowMode::Type FAndroidWindow::GetWindowMode() const
```

AST · строки 143–143

```
143 Возвращает WindowMode
```

<a id="sym-1172229"></a>

## FAndroidWindow::FAndroidWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 154 · prototype

```
FAndroidWindow::FAndroidWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170141)

Комментарий исходника

```
Protect the constructor; only TSharedRefs of this class can be made.
```

<a id="sym-1172230"></a>

## FAndroidWindow::WaitForWindowDimensions

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 161 · prototype

```
bool FAndroidWindow::WaitForWindowDimensions()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170157)

Комментарий исходника

```
Waits for the event thread to report an initial window size.
```

<a id="sym-1172231"></a>

## FAndroidWindowManager::Get

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 176 · function

```
FAndroidWindowManager & FAndroidWindowManager::Get()
```

Границы Ctags · строки 176–180

```
178 Объявляет — static FAndroidWindowManager Single;
179 Возвращает Single
```

<a id="sym-1172232"></a>

## FAndroidWindowManager::GetMainWindowAsNativeAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 182 · function

```
TOptional<FAndroidWindow::FNativeAccessor> FAndroidWindowManager::GetMainWindowAsNativeAccessor(bool bWriteAccess)
```

AST · строки 182–192

```
184 Объявляет — UE::TUniqueLock Lock(WindowManagerLock);
185 Если (Windows.IsEmpty())
187   Возвращает TOptional<FAndroidWindow::FNativeAccessor>()
190 Объявляет — FAndroidWindow::FNativeAccessor Accessor = Windows[0]->GetANativeAccessor(bWriteAccess);
191 Возвращает TOptional<FAndroidWindow::FNativeAccessor>(MoveTemp(Accessor))
```

<a id="sym-1172233"></a>

## FAndroidWindowManager::FindFromANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 195 · function

```
TOptional<FAndroidWindow::FNativeAccessor> FAndroidWindowManager::FindFromANativeWindow(bool bWriteAccess,bool bSearchPrevious,const void * SearchANativeHandle)
```

AST · строки 195–208

```
197 Объявляет — UE::TUniqueLock Lock(WindowManagerLock);
198 Перебор — for (TSharedRef<FAndroidWindow>& Window : Windows)
200   Объявляет — FAndroidWindow::FNativeAccessor Accessor = Window->GetANativeAccessor(bWriteAccess);
201   Если (SearchANativeHandle == ( bSearchPrevious ? Accessor.GetPreviousANativeWindow() : Accessor.GetANativeWindow() ) )
203     Возвращает TOptional<FAndroidWindow::FNativeAccessor>(MoveTemp(Accessor))
207 Возвращает TOptional<FAndroidWindow::FNativeAccessor>()
```

<a id="sym-1172234"></a>

## FAndroidWindowManager::FPendingWindowAccessor::FPendingWindowAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 217 · prototype

```
FAndroidWindowManager::FPendingWindowAccessor::FPendingWindowAccessor(const FPendingWindowAccessor &)
```

Явное объявление · строки 217–217

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172235"></a>

## FAndroidWindowManager::FPendingWindowAccessor::FPendingWindowAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 218 · prototype

```
FAndroidWindowManager::FPendingWindowAccessor::FPendingWindowAccessor(FPendingWindowAccessor &&)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172236"></a>

## FAndroidWindowManager::FPendingWindowAccessor::FPendingWindowAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 220 · function

```
FAndroidWindowManager::FPendingWindowAccessor::FPendingWindowAccessor()
```

Передаёт управление Lock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–220

```
220 Вызывает Lock.Lock()
```

<a id="sym-1172237"></a>

## FAndroidWindowManager::FPendingWindowAccessor::~FPendingWindowAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 221 · function

```
FAndroidWindowManager::FPendingWindowAccessor::~FPendingWindowAccessor()
```

Передаёт управление Lock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–221

```
221 Вызывает Lock.Unlock()
```

<a id="sym-1172238"></a>

## FAndroidWindowManager::FPendingWindowAccessor::SetANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 223 · function

```
void FAndroidWindowManager::FPendingWindowAccessor::SetANativeWindow(ANativeWindow * ANativeHandle)
```

AST · строки 223–227

```
225 Записывает в PreviousPendingANativeWindow значение PendingANativeWindow
226 Записывает в PendingANativeWindow значение ANativeHandle
```

<a id="sym-1172239"></a>

## FAndroidWindowManager::FPendingWindowAccessor::GetPreviousANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 229 · function

```
ANativeWindow * FAndroidWindowManager::FPendingWindowAccessor::GetPreviousANativeWindow() const
```

AST · строки 229–229

```
229 Возвращает PreviousPendingANativeWindow
```

<a id="sym-1172240"></a>

## FAndroidWindowManager::FPendingWindowAccessor::GetANativeWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 230 · function

```
ANativeWindow * FAndroidWindowManager::FPendingWindowAccessor::GetANativeWindow() const
```

AST · строки 230–230

```
230 Возвращает PendingANativeWindow
```

<a id="sym-1172241"></a>

## FAndroidWindowManager::GetPendingWindowAccessor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 233 · function

```
FPendingWindowAccessor FAndroidWindowManager::GetPendingWindowAccessor()
```

Возвращает результат FPendingWindowAccessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FPendingWindowAccessor()
```

<a id="sym-1172242"></a>

## FAndroidWindowManager::AddWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 241 · function

```
int FAndroidWindowManager::AddWindow(TSharedRef<FAndroidWindow> AddMe)
```

AST · строки 241–246

```
243 Объявляет — UE::TUniqueLock Lock(WindowManagerLock);
244 Вызывает Windows.Add(AddMe)
245 Возвращает Windows.Num()
```

<a id="sym-1172243"></a>

## FAndroidWindowManager::RemoveWindow

Source/Runtime/ApplicationCore/Public/Android/AndroidWindow.h, строка 248 · function

```
void FAndroidWindowManager::RemoveWindow(TSharedRef<FAndroidWindow> RemoveMe)
```

AST · строки 248–252

```
250 Объявляет — UE::TUniqueLock Lock(WindowManagerLock);
251 Вызывает Windows.Remove(RemoveMe)
```

<a id="sym-1172244"></a>

## AndroidWindowUtils::SanitizeAndroidScreenSize

Source/Runtime/ApplicationCore/Public/Android/AndroidWindowUtils.h, строка 18 · function

```
FIntVector2 AndroidWindowUtils::SanitizeAndroidScreenSize(const FIntVector2 && MaxScreenDims,const FIntVector2 && RequestedScreenDims)
```

AST · строки 18–29

```
20 Объявляет — FIntVector2 SanitizedDims;
22 Записывает в SanitizedDims.X значение (RequestedScreenDims.X / 8) * 8
23 Записывает в SanitizedDims.Y значение (RequestedScreenDims.Y / 8) * 8
26 Записывает в SanitizedDims.X значение FPlatformMath::Min(SanitizedDims.X, MaxScreenDims.X)
27 Записывает в SanitizedDims.Y значение FPlatformMath::Min(SanitizedDims.Y, MaxScreenDims.Y)
28 Возвращает SanitizedDims
```

<a id="sym-1172245"></a>

## AndroidWindowUtils::ApplyContentScaleFactor

Source/Runtime/ApplicationCore/Public/Android/AndroidWindowUtils.h, строка 31 · function

```
void AndroidWindowUtils::ApplyContentScaleFactor(int32 & InOutScreenWidth,int32 & InOutScreenHeight)
```

AST · строки 31–120

```
34 Объявляет — static IConsoleVariable* CVarScale = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MobileContentScaleFactor"));
35 Объявляет — float RequestedContentScaleFactor = CVarScale->GetFloat();
37 Объявляет — static IConsoleVariable* CVarResX = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResX"));
38 Объявляет — static IConsoleVariable* CVarResY = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResY"));
39 Объявляет — int32 RequestedResX = CVarResX->GetInt();
40 Объявляет — int32 RequestedResY = CVarResY->GetInt();
42 Объявляет — FString CmdLineCSF;
43 Если (FParse::Value(FCommandLine::Get(), TEXT("mcsf="), CmdLineCSF, false))
45   Записывает в RequestedContentScaleFactor значение FCString::Atof(*CmdLineCSF)
48 Объявляет — FString CmdLineMDRes;
49 Если (FParse::Value(FCommandLine::Get(), TEXT("mobileresx="), CmdLineMDRes, false))
51   Записывает в RequestedResX значение FCString::Atoi(*CmdLineMDRes)
53 Если (FParse::Value(FCommandLine::Get(), TEXT("mobileresy="), CmdLineMDRes, false))
55   Записывает в RequestedResY значение FCString::Atoi(*CmdLineMDRes)
59 Если (RequestedContentScaleFactor == 0.0f && RequestedResX <= 0 && RequestedResY <= 0)
61   Вызывает UE_LOGF(LogAndroidWindowUtils, Log, "Setting Width=%d and Height=%d (requested scale = 0 = auto)", InOutScreenWidth, InOutScreenHeight)
63 Иначе
65   Объявляет — int32 Width = InOutScreenWidth;
66   Объявляет — int32 Height = InOutScreenHeight;
68   Если (RequestedResX > 0)
71     Если (InOutScreenHeight > InOutScreenWidth)
73       Записывает в Height значение RequestedResX
74       Записывает в Width значение FMath::TruncToInt32((float)Height * ((float)InOutScreenWidth / (float)InOutScreenHeight) + 0.5f)
76     Иначе
78       Записывает в Width значение RequestedResX
79       Записывает в Height значение FMath::TruncToInt32((float)Width * ((float)InOutScreenHeight / (float)InOutScreenWidth) + 0.5f)
82   Иначе
82     Если (RequestedResY > 0)
85       Если (InOutScreenHeight > InOutScreenWidth)
87         Записывает в Width значение RequestedResY
88         Записывает в Height значение FMath::TruncToInt32((float)Width * ((float)InOutScreenHeight / (float)InOutScreenWidth) + 0.5f)
90       Иначе
92         Записывает в Height значение RequestedResY
93         Записывает в Width значение FMath::TruncToInt32((float)Height * ((float)InOutScreenWidth / (float)InOutScreenHeight) + 0.5f)
96     Иначе
98       Объявляет — const float AspectRatio = (float)InOutScreenWidth / (float)InOutScreenHeight;
101       Если (InOutScreenHeight > InOutScreenWidth)
103         Записывает в Height значение FMath::TruncToInt32(1280.f * RequestedContentScaleFactor)
105       Иначе
107         Записывает в Height значение FMath::TruncToInt32(720.f * RequestedContentScaleFactor)
111       Записывает в Width значение FMath::TruncToInt32((float)Height * AspectRatio + 0.5f)
114   Объявляет — const FIntVector2 Sanitized = SanitizeAndroidScreenSize(FIntVector2(InOutScreenWidth, InOutScreenHeight), FIntVector2(Width, Height));
115   Записывает в InOutScreenWidth значение Sanitized.X
116   Записывает в InOutScreenHeight значение Sanitized.Y
118   Вызывает UE_LOGF(LogAndroidWindowUtils, Log, "Setting Width=%d and Height=%d (requested scale = %f)", InOutScreenWidth, InOutScreenHeight, RequestedContentScaleFactor)
```

<a id="sym-1172246"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAccessibility,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1172247"></a>

## FGenericAccessibleUser::FGenericAccessibleUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 113 · function

```
FGenericAccessibleUser::FGenericAccessibleUser(const FAccessibleUserIndex InUserIndex)
```

AST · строки 113–117

```
114 Инициализирует — : UserIndex(InUserIndex)
115 Пустое тело функции.
```

<a id="sym-1172248"></a>

## FGenericAccessibleUser::~FGenericAccessibleUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 118 · prototype

```
FGenericAccessibleUser::~FGenericAccessibleUser()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172249"></a>

## FGenericAccessibleUser::GetIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 120 · function

```
FAccessibleUserIndex FGenericAccessibleUser::GetIndex() const
```

AST · строки 120–123

```
122 Возвращает UserIndex
```

<a id="sym-1172250"></a>

## FGenericAccessibleUser::GetFocusedAccessibleWidget

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 128 · function

```
TSharedPtr<IAccessibleWidget> FGenericAccessibleUser::GetFocusedAccessibleWidget() const
```

AST · строки 128–131

```
130 Возвращает FocusedAccessibleWidget.IsValid() ? FocusedAccessibleWidget.Pin() : nullptr
```

<a id="sym-1172251"></a>

## FGenericAccessibleUser::SetFocusedAccessibleWidget

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 142 · function

```
bool FGenericAccessibleUser::SetFocusedAccessibleWidget(const TSharedRef<IAccessibleWidget> & InWidget)
```

AST · строки 142–146

```
144 Записывает в FocusedAccessibleWidget значение InWidget
145 Возвращает true
```

<a id="sym-1172252"></a>

## FGenericAccessibleUser::ClearFocusedAccessibleWidget

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 148 · function

```
void FGenericAccessibleUser::ClearFocusedAccessibleWidget()
```

Передаёт управление FocusedAccessibleWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает FocusedAccessibleWidget.Reset()
```

<a id="sym-1172253"></a>

## FGenericAccessibleUser::OnRegistered

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 157 · function

```
void FGenericAccessibleUser::OnRegistered()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1172254"></a>

## FGenericAccessibleUser::OnUnregistered

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 162 · function

```
void FGenericAccessibleUser::OnUnregistered()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1172255"></a>

## FGenericAccessibleUserRegistry::~FGenericAccessibleUserRegistry

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 182 · prototype

```
FGenericAccessibleUserRegistry::~FGenericAccessibleUserRegistry()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172256"></a>

## FGenericAccessibleUserRegistry::RegisterUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 192 · prototype

```
bool FGenericAccessibleUserRegistry::RegisterUser(const TSharedRef<FGenericAccessibleUser> & User)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170333)

Комментарий исходника

```
Registers an accessible user with the accessible registry.
It is up to the caller to ensure that the passed in user has the correct user index.
The passed in user will not be registered if another user with the same user index has already been registered.
This function calls FGenericAccessibleUser::OnRegistered if the passed in user is successfully registered.
Once an accessible user has been successfully registered, it can be retrieved and interacted with by the rest of the application.
@param User An accessible user you want to register with the accessible user registry.
@return True if the passed in user was successfully registered. Else, returns false.
```

<a id="sym-1172257"></a>

## FGenericAccessibleUserRegistry::UnregisterUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 201 · prototype

```
bool FGenericAccessibleUserRegistry::UnregisterUser(const FAccessibleUserIndex UserIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170334)

Комментарий исходника

```
Unregisters an accessible user from the accessible registry.
If the passed in user index is not associated with a registered accessible user, nothing will happen.
This function calls FGenericAccessibleUser::OnUnregistered if the passed in user is successfully unregistered.
Once an accessible user has been unregistered, the rest of the application should have no way of retrieving or interacting with the accessible user.
@param UserIndex The index of the accessible user you want to unregister.
@return True if the accessible user with the associated user index is successfully unregistered. Else, returns false.
```

<a id="sym-1172258"></a>

## FGenericAccessibleUserRegistry::UnregisterAllUsers

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 206 · prototype

```
void FGenericAccessibleUserRegistry::UnregisterAllUsers()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170335)

Комментарий исходника

```
Unregisters all accessible users from the accessible registry.
This function calls FGenericAccessibleUser::OnUnregistered when each registered user is successfully unregistered.
```

<a id="sym-1172259"></a>

## FGenericAccessibleUserRegistry::IsUserRegistered

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 208 · prototype

```
bool FGenericAccessibleUserRegistry::IsUserRegistered(const FAccessibleUserIndex UserIndex) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170336)

Комментарий исходника

```
Returns true if the passed in user index is associated with a registered accessible user. Else, returns false.
```

<a id="sym-1172260"></a>

## FGenericAccessibleUserRegistry::GetUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 210 · prototype

```
TSharedPtr<FGenericAccessibleUser> FGenericAccessibleUserRegistry::GetUser(const FAccessibleUserIndex UserIndex) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170337)

Комментарий исходника

```
Returns the accessible user associated with the passed in user index. If the passed in user index is not associated with any accessible user, nullptr is returned.
```

<a id="sym-1172261"></a>

## FGenericAccessibleUserRegistry::GetNumberofUsers

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 212 · prototype

```
int32 FGenericAccessibleUserRegistry::GetNumberofUsers() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170338)

Комментарий исходника

```
Returns the number of accessible users registered with the accessible user registry.
```

<a id="sym-1172262"></a>

## FGenericAccessibleUserRegistry::GetAllUsers

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 214 · prototype

```
TArray<TSharedRef<FGenericAccessibleUser>> FGenericAccessibleUserRegistry::GetAllUsers() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170339)

Комментарий исходника

```
Returns an array of all accessible users that are currently registered with the accessible registry.
```

<a id="sym-1172263"></a>

## FGenericAccessibleUserRegistry::GetPrimaryUserIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 220 · function

```
FAccessibleUserIndex FGenericAccessibleUserRegistry::GetPrimaryUserIndex()
```

AST · строки 220–225

```
223 Объявляет — static const FAccessibleUserIndex PrimaryUserIndex = 0;
224 Возвращает PrimaryUserIndex
```

<a id="sym-1172264"></a>

## IAccessibleWindow::GetNativeWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 252 · prototype

```
TSharedPtr<FGenericWindow> IAccessibleWindow::GetNativeWindow() const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172265"></a>

## IAccessibleWindow::GetChildAtPosition

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 263 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWindow::GetChildAtPosition(int32 X,int32 Y)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172266"></a>

## IAccessibleWindow::GetUserFocusedWidget

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 271 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWindow::GetUserFocusedWidget(const FAccessibleUserIndex UserIndex) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172267"></a>

## IAccessibleWindow::Close

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 275 · prototype

```
void IAccessibleWindow::Close()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172268"></a>

## IAccessibleWindow::SupportsDisplayState

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 283 · prototype

```
bool IAccessibleWindow::SupportsDisplayState(EWindowDisplayState State) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172269"></a>

## IAccessibleWindow::GetDisplayState

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 289 · prototype

```
EWindowDisplayState IAccessibleWindow::GetDisplayState() const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172270"></a>

## IAccessibleWindow::SetDisplayState

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 295 · prototype

```
void IAccessibleWindow::SetDisplayState(EWindowDisplayState State)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172271"></a>

## IAccessibleWindow::IsModal

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 301 · prototype

```
bool IAccessibleWindow::IsModal() const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172272"></a>

## IAccessibleActivatable::Activate

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 311 · prototype

```
void IAccessibleActivatable::Activate()
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172273"></a>

## IAccessibleActivatable::IsCheckable

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 317 · function

```
bool IAccessibleActivatable::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–317

```
317 Возвращает false
```

<a id="sym-1172274"></a>

## IAccessibleActivatable::GetCheckedState

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 324 · function

```
bool IAccessibleActivatable::GetCheckedState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 324–324

```
324 Возвращает false
```

<a id="sym-1172275"></a>

## IAccessibleProperty::IsReadOnly

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 339 · function

```
bool IAccessibleProperty::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 339–339

```
339 Возвращает true
```

<a id="sym-1172276"></a>

## IAccessibleProperty::IsPassword

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 345 · function

```
bool IAccessibleProperty::IsPassword() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 345–345

```
345 Возвращает false
```

<a id="sym-1172277"></a>

## IAccessibleProperty::GetStepSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 352 · function

```
float IAccessibleProperty::GetStepSize() const
```

AST · строки 352–352

```
352 Возвращает 0.0f
```

<a id="sym-1172278"></a>

## IAccessibleProperty::GetMaximum

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 358 · function

```
float IAccessibleProperty::GetMaximum() const
```

AST · строки 358–358

```
358 Возвращает 0.0f
```

<a id="sym-1172279"></a>

## IAccessibleProperty::GetMinimum

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 364 · function

```
float IAccessibleProperty::GetMinimum() const
```

AST · строки 364–364

```
364 Возвращает 0.0f
```

<a id="sym-1172280"></a>

## IAccessibleProperty::GetValue

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 371 · prototype

```
FString IAccessibleProperty::GetValue() const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172281"></a>

## IAccessibleProperty::GetValueAsVariant

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 377 · function

```
FVariant IAccessibleProperty::GetValueAsVariant() const
```

Возвращает результат FVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает FVariant()
```

<a id="sym-1172282"></a>

## IAccessibleProperty::SetValue

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 385 · function

```
void IAccessibleProperty::SetValue(const FString & Value)
```

AST · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-1172283"></a>

## IAccessibleText::GetText

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 400 · prototype

```
const FString & IAccessibleText::GetText() const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172284"></a>

## IAccessibleTable::GetSelectedItems

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 415 · function

```
TArray<TSharedPtr<IAccessibleWidget>> IAccessibleTable::GetSelectedItems() const
```

AST · строки 415–415

```
415 Возвращает TArray < TSharedPtr<IAccessibleWidget>>()
```

<a id="sym-1172285"></a>

## IAccessibleTable::CanSupportMultiSelection

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 422 · function

```
bool IAccessibleTable::CanSupportMultiSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–422

```
422 Возвращает false
```

<a id="sym-1172286"></a>

## IAccessibleTable::IsSelectionRequired

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 429 · function

```
bool IAccessibleTable::IsSelectionRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 429–429

```
429 Возвращает false
```

<a id="sym-1172287"></a>

## IAccessibleTableRow::Select

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 441 · function

```
void IAccessibleTableRow::Select()
```

AST · строки 441–441

```
441 Пустое тело функции.
```

<a id="sym-1172288"></a>

## IAccessibleTableRow::AddToSelection

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 444 · function

```
void IAccessibleTableRow::AddToSelection()
```

AST · строки 444–444

```
444 Пустое тело функции.
```

<a id="sym-1172289"></a>

## IAccessibleTableRow::RemoveFromSelection

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 447 · function

```
void IAccessibleTableRow::RemoveFromSelection()
```

AST · строки 447–447

```
447 Пустое тело функции.
```

<a id="sym-1172290"></a>

## IAccessibleTableRow::IsSelected

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 454 · function

```
bool IAccessibleTableRow::IsSelected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 454–454

```
454 Возвращает false
```

<a id="sym-1172291"></a>

## IAccessibleTableRow::GetOwningTable

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 462 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleTableRow::GetOwningTable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 462–462

```
462 Возвращает nullptr
```

<a id="sym-1172292"></a>

## IAccessibleWidget::IAccessibleWidget

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 475 · function

```
IAccessibleWidget::IAccessibleWidget()
```

AST · строки 475–475

```
475 Пустое тело функции.
```

<a id="sym-1172293"></a>

## IAccessibleWidget::~IAccessibleWidget

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 476 · prototype

```
IAccessibleWidget::~IAccessibleWidget()
```

Явное объявление · строки 476–476

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172294"></a>

## IAccessibleWidget::GetId

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 486 · prototype

```
AccessibleWidgetId IAccessibleWidget::GetId() const
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172295"></a>

## IAccessibleWidget::IsValid

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 492 · prototype

```
bool IAccessibleWidget::IsValid() const
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172296"></a>

## IAccessibleWidget::GetWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 500 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetWindow() const
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172297"></a>

## IAccessibleWidget::GetBounds

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 506 · prototype

```
FBox2D IAccessibleWidget::GetBounds() const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172298"></a>

## IAccessibleWidget::GetParent

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 513 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetParent()
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172299"></a>

## IAccessibleWidget::SearchForAncestorFrom

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 524 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::SearchForAncestorFrom(const TSharedRef<IAccessibleWidget> & Source,PredicateType Predicate)
```

AST · строки 524–536

```
526 Объявляет — TSharedPtr<IAccessibleWidget> Ancestor = Source->GetParent();
527 Цикл с условием — while (Ancestor)
529   Если (Predicate(Ancestor.ToSharedRef()))
531     Возвращает Ancestor
533   Записывает в Ancestor значение Ancestor->GetNextSibling()
535 Возвращает nullptr
```

<a id="sym-1172300"></a>

## IAccessibleWidget::GetNextSibling

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 542 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetNextSibling()
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172301"></a>

## IAccessibleWidget::SearchForNextSiblingFrom

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 553 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::SearchForNextSiblingFrom(const TSharedRef<IAccessibleWidget> & Source,PredicateType Predicate)
```

AST · строки 553–565

```
555 Объявляет — TSharedPtr<IAccessibleWidget> NextSibling = Source->GetNextSibling();
556 Цикл с условием — while (NextSibling)
558   Если (Predicate(NextSibling.ToSharedRef()))
560     Возвращает NextSibling
562   Записывает в NextSibling значение NextSibling->GetNextSibling()
564 Возвращает nullptr
```

<a id="sym-1172302"></a>

## IAccessibleWidget::GetPreviousSibling

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 571 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetPreviousSibling()
```

Явное объявление · строки 571–571

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172303"></a>

## IAccessibleWidget::SearchForPreviousSiblingFrom

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 582 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::SearchForPreviousSiblingFrom(const TSharedRef<IAccessibleWidget> & Source,PredicateType Predicate)
```

AST · строки 582–594

```
584 Объявляет — TSharedPtr<IAccessibleWidget> PreviousSibling = Source->GetPreviousSibling();
585 Цикл с условием — while(PreviousSibling)
587   Если (Predicate(PreviousSibling.ToSharedRef()))
589     Возвращает PreviousSibling
591   Записывает в PreviousSibling значение PreviousSibling->GetPreviousSibling()
593 Возвращает nullptr
```

<a id="sym-1172304"></a>

## IAccessibleWidget::GetNextWidgetInHierarchy

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 606 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetNextWidgetInHierarchy()
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172305"></a>

## IAccessibleWidget::SearchForNextWidgetInHierarchyFrom

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 617 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::SearchForNextWidgetInHierarchyFrom(const TSharedRef<IAccessibleWidget> & Source,PredicateType Predicate)
```

AST · строки 617–629

```
619 Объявляет — TSharedPtr<IAccessibleWidget> NextWidget = Source->GetNextWidgetInHierarchy();
620 Цикл с условием — while(NextWidget)
622   Если (Predicate(NextWidget.ToSharedRef()))
624     Возвращает NextWidget
626   Записывает в NextWidget значение NextWidget->GetNextWidgetInHierarchy()
628 Возвращает nullptr
```

<a id="sym-1172306"></a>

## IAccessibleWidget::GetPreviousWidgetInHierarchy

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 642 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetPreviousWidgetInHierarchy()
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172307"></a>

## IAccessibleWidget::SearchForPreviousWidgetInHierarchyFrom

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 653 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::SearchForPreviousWidgetInHierarchyFrom(const TSharedRef<IAccessibleWidget> & Source,PredicateType Predicate)
```

AST · строки 653–665

```
655 Объявляет — TSharedPtr<IAccessibleWidget> PreviousWidget = Source->GetPreviousWidgetInHierarchy();
656 Цикл с условием — while(PreviousWidget)
658   Если (Predicate(PreviousWidget.ToSharedRef()))
660     Возвращает PreviousWidget
662   Записывает в PreviousWidget значение PreviousWidget->GetPreviousWidgetInHierarchy()
664 Возвращает nullptr
```

<a id="sym-1172308"></a>

## IAccessibleWidget::GetChildAt

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 672 · prototype

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::GetChildAt(int32 Index)
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172309"></a>

## IAccessibleWidget::GetNumberOfChildren

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 678 · prototype

```
int32 IAccessibleWidget::GetNumberOfChildren()
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172310"></a>

## IAccessibleWidget::SearchForFirstChildFrom

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 689 · function

```
TSharedPtr<IAccessibleWidget> IAccessibleWidget::SearchForFirstChildFrom(const TSharedRef<IAccessibleWidget> & Source,PredicateType Predicate)
```

AST · строки 689–706

```
691 Если (Source->GetNumberOfChildren() == 0)
693   Возвращает nullptr
695 Объявляет — TSharedPtr<IAccessibleWidget> Child = nullptr;
696 Объявляет — int32 NumChildren = Source->GetNumberOfChildren();
697 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
699   Записывает в Child значение Source->GetChildAt(ChildIndex)
700   Если (Child && Predicate(Child.ToSharedRef()))
702     Возвращает Child
705 Возвращает nullptr
```

<a id="sym-1172311"></a>

## IAccessibleWidget::GetWidgetType

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 713 · prototype

```
EAccessibleWidgetType IAccessibleWidget::GetWidgetType() const
```

Явное объявление · строки 713–713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172312"></a>

## IAccessibleWidget::GetClassName

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 720 · prototype

```
FString IAccessibleWidget::GetClassName() const
```

Явное объявление · строки 720–720

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172313"></a>

## IAccessibleWidget::GetWidgetName

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 726 · prototype

```
FString IAccessibleWidget::GetWidgetName() const
```

Явное объявление · строки 726–726

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172314"></a>

## IAccessibleWidget::GetHelpText

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 732 · prototype

```
FString IAccessibleWidget::GetHelpText() const
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172315"></a>

## IAccessibleWidget::ToString

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 734 · function

```
FString IAccessibleWidget::ToString() const
```

AST · строки 734–739

```
736 Объявляет — TStringBuilder<256> Builder;
737 Вызывает Builder.Appendf(TEXT("Label: %s. Role: %s."), *GetWidgetName(), *GetClassName())
738 Возвращает Builder.ToString()
```

<a id="sym-1172316"></a>

## IAccessibleWidget::IsEnabled

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 746 · prototype

```
bool IAccessibleWidget::IsEnabled() const
```

Явное объявление · строки 746–746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172317"></a>

## IAccessibleWidget::IsHidden

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 752 · prototype

```
bool IAccessibleWidget::IsHidden() const
```

Явное объявление · строки 752–752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172318"></a>

## IAccessibleWidget::SupportsFocus

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 758 · prototype

```
bool IAccessibleWidget::SupportsFocus() const
```

Явное объявление · строки 758–758

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172319"></a>

## IAccessibleWidget::SupportsAccessibleFocus

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 764 · prototype

```
bool IAccessibleWidget::SupportsAccessibleFocus() const
```

Явное объявление · строки 764–764

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172320"></a>

## IAccessibleWidget::CanCurrentlyAcceptAccessibleFocus

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 770 · prototype

```
bool IAccessibleWidget::CanCurrentlyAcceptAccessibleFocus() const
```

Явное объявление · строки 770–770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172321"></a>

## IAccessibleWidget::HasUserFocus

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 777 · prototype

```
bool IAccessibleWidget::HasUserFocus(const FAccessibleUserIndex UserIndex) const
```

Явное объявление · строки 777–777

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172322"></a>

## IAccessibleWidget::SetUserFocus

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 784 · prototype

```
bool IAccessibleWidget::SetUserFocus(const FAccessibleUserIndex UserIndex)
```

Явное объявление · строки 784–784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172323"></a>

## IAccessibleWidget::AsWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 791 · function

```
IAccessibleWindow * IAccessibleWidget::AsWindow()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 791–791

```
791 Возвращает nullptr
```

<a id="sym-1172324"></a>

## IAccessibleWidget::AsActivatable

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 797 · function

```
IAccessibleActivatable * IAccessibleWidget::AsActivatable()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 797–797

```
797 Возвращает nullptr
```

<a id="sym-1172325"></a>

## IAccessibleWidget::AsProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 803 · function

```
IAccessibleProperty * IAccessibleWidget::AsProperty()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 803–803

```
803 Возвращает nullptr
```

<a id="sym-1172326"></a>

## IAccessibleWidget::AsText

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 809 · function

```
IAccessibleText * IAccessibleWidget::AsText()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 809–809

```
809 Возвращает nullptr
```

<a id="sym-1172327"></a>

## IAccessibleWidget::AsTable

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 816 · function

```
IAccessibleTable * IAccessibleWidget::AsTable()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 816–816

```
816 Возвращает nullptr
```

<a id="sym-1172328"></a>

## IAccessibleWidget::AsTableRow

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 823 · function

```
IAccessibleTableRow * IAccessibleWidget::AsTableRow()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 823–823

```
823 Возвращает nullptr
```

<a id="sym-1172329"></a>

## FAccessibleEventArgs::FAccessibleEventArgs

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 834 · function

```
FAccessibleEventArgs::FAccessibleEventArgs(TSharedRef<IAccessibleWidget> InWidget,EAccessibleEvent InEvent,FVariant InOldValue=FVariant (),FVariant InNewValue=FVariant (),FAccessibleUserIndex InUserIndex=0)
```

AST · строки 834–840

```
835 Инициализирует — : Widget(InWidget) , Event(InEvent) , OldValue(InOldValue) , NewValue(InNewValue) , UserIndex(InUserIndex)
840 Пустое тело функции.
```

<a id="sym-1172330"></a>

## FGenericAccessibleMessageHandler::DECLARE_DELEGATE_OneParam

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 876 · prototype

```
FGenericAccessibleMessageHandler::DECLARE_DELEGATE_OneParam(FAccessibleEvent,const FAccessibleEventArgs &)
```

Явное объявление · строки 876–876

```
Объявляет одноадресный делегат. Аргументы объявления — (FAccessibleEvent,const FAccessibleEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1172331"></a>

## FGenericAccessibleMessageHandler::FGenericAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 878 · prototype

```
FGenericAccessibleMessageHandler::FGenericAccessibleMessageHandler()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170330)

<a id="sym-1172332"></a>

## FGenericAccessibleMessageHandler::~FGenericAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 879 · function

```
FGenericAccessibleMessageHandler::~FGenericAccessibleMessageHandler()
```

Передаёт управление UnbindAccessibleEventDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 879–882

```
881 Вызывает UnbindAccessibleEventDelegate()
```

<a id="sym-1172333"></a>

## FGenericAccessibleMessageHandler::ApplicationIsAccessible

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 889 · prototype

```
bool FGenericAccessibleMessageHandler::ApplicationIsAccessible() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170331)

Комментарий исходника

```
Subclasses should return true to indicate that they support accessibility.

@return true if the application intends to return valid accessible widgets when queried.
```

<a id="sym-1172334"></a>

## FGenericAccessibleMessageHandler::IsActive

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 897 · function

```
bool FGenericAccessibleMessageHandler::IsActive() const
```

AST · строки 897–897

```
897 Возвращает bIsActive
```

<a id="sym-1172335"></a>

## FGenericAccessibleMessageHandler::SetActive

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 904 · prototype

```
void FGenericAccessibleMessageHandler::SetActive(bool bActive)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170332)

Комментарий исходника

```
Notify the application to start or stop processing accessible messages from the platform layer.

@param bActive Whether to enable to disable the message handler.
```

<a id="sym-1172336"></a>

## FGenericAccessibleMessageHandler::GetAccessibleWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 913 · function

```
TSharedPtr<IAccessibleWidget> FGenericAccessibleMessageHandler::GetAccessibleWindow(const TSharedRef<FGenericWindow> & InWindow) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 913–913

```
913 Возвращает nullptr
```

<a id="sym-1172337"></a>

## FGenericAccessibleMessageHandler::GetAccessibleWindowId

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 922 · function

```
AccessibleWidgetId FGenericAccessibleMessageHandler::GetAccessibleWindowId(const TSharedRef<FGenericWindow> & InWindow) const
```

AST · строки 922–922

```
922 Возвращает IAccessibleWidget::InvalidAccessibleWidgetId
```

<a id="sym-1172338"></a>

## FGenericAccessibleMessageHandler::GetAccessibleWidgetFromId

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 930 · function

```
TSharedPtr<IAccessibleWidget> FGenericAccessibleMessageHandler::GetAccessibleWidgetFromId(AccessibleWidgetId Id) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 930–930

```
930 Возвращает nullptr
```

<a id="sym-1172339"></a>

## FGenericAccessibleMessageHandler::RaiseEvent

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 938 · function

```
void FGenericAccessibleMessageHandler::RaiseEvent(const FAccessibleEventArgs & Args)
```

Передаёт управление AccessibleEventDelegate.ExecuteIfBound с аргументами Args. Сам вызов записан как отдельная инструкция.

AST · строки 938–941

```
940 Вызывает AccessibleEventDelegate.ExecuteIfBound(Args)
```

<a id="sym-1172340"></a>

## FGenericAccessibleMessageHandler::SetAccessibleEventDelegate

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 948 · function

```
void FGenericAccessibleMessageHandler::SetAccessibleEventDelegate(const FAccessibleEvent & Delegate)
```

Выполняет присваивание AccessibleEventDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 948–951

```
950 Записывает в AccessibleEventDelegate значение Delegate
```

<a id="sym-1172341"></a>

## FGenericAccessibleMessageHandler::UnbindAccessibleEventDelegate

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 956 · function

```
void FGenericAccessibleMessageHandler::UnbindAccessibleEventDelegate()
```

Передаёт управление AccessibleEventDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 956–959

```
958 Вызывает AccessibleEventDelegate.Unbind()
```

<a id="sym-1172342"></a>

## FGenericAccessibleMessageHandler::RunInThread

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 969 · function

```
void FGenericAccessibleMessageHandler::RunInThread(const TFunction<void ()> & Function,bool bWaitForCompletion=true,ENamedThreads::Type Thread=ENamedThreads::GameThread)
```

AST · строки 969–969

```
969 Пустое тело функции.
```

<a id="sym-1172343"></a>

## FGenericAccessibleMessageHandler::MakeAccessibleAnnouncement

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 976 · function

```
void FGenericAccessibleMessageHandler::MakeAccessibleAnnouncement(const FString & AnnouncementString)
```

AST · строки 976–976

```
976 Пустое тело функции.
```

<a id="sym-1172344"></a>

## FGenericAccessibleMessageHandler::GetAccessibleUserRegistry

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 981 · function

```
FGenericAccessibleUserRegistry & FGenericAccessibleMessageHandler::GetAccessibleUserRegistry()
```

Границы Ctags · строки 981–984

```
983 Возвращает *AccessibleUserRegistry
```

<a id="sym-1172345"></a>

## FGenericAccessibleMessageHandler::GetAccessibleUserRegistry

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 988 · function

```
const FGenericAccessibleUserRegistry & FGenericAccessibleMessageHandler::GetAccessibleUserRegistry() const
```

Границы Ctags · строки 988–991

```
990 Возвращает *AccessibleUserRegistry
```

<a id="sym-1172346"></a>

## FGenericAccessibleMessageHandler::SetAccessibleUserRegistry

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 997 · function

```
void FGenericAccessibleMessageHandler::SetAccessibleUserRegistry(const TSharedRef<FGenericAccessibleUserRegistry> & InAccessibleUserRegistry)
```

Выполняет присваивание AccessibleUserRegistry из InAccessibleUserRegistry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 997–1001

```
1000 Записывает в AccessibleUserRegistry значение InAccessibleUserRegistry
```

<a id="sym-1172347"></a>

## FGenericAccessibleMessageHandler::OnActivate

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 1004 · function

```
void FGenericAccessibleMessageHandler::OnActivate()
```

AST · строки 1004–1004

```
1004 Пустое тело функции.
```

<a id="sym-1172348"></a>

## FGenericAccessibleMessageHandler::OnDeactivate

Source/Runtime/ApplicationCore/Public/GenericPlatform/Accessibility/GenericAccessibleInterfaces.h, строка 1006 · function

```
void FGenericAccessibleMessageHandler::OnDeactivate()
```

AST · строки 1006–1006

```
1006 Пустое тело функции.
```

<a id="sym-1172349"></a>

## FDynamicReleaseDeadZone::FDynamicReleaseDeadZone

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 14 · function

```
FDynamicReleaseDeadZone::FDynamicReleaseDeadZone()
```

AST · строки 14–22

```
15 Инициализирует — : DeadZone(1.0f) , TriggerThreshold(0) , bHasOverride(false) , bWasSimplePressed(false) , bWasDynamicPressed(false)
21 Вызывает RefreshSettings()
```

<a id="sym-1172350"></a>

## FDynamicReleaseDeadZone::RefreshSettings

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 24 · prototype

```
void FDynamicReleaseDeadZone::RefreshSettings()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170341)

<a id="sym-1172351"></a>

## FDynamicReleaseDeadZone::OverrideDeadZone

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 26 · prototype

```
void FDynamicReleaseDeadZone::OverrideDeadZone(const float InDeadZone)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170342)

<a id="sym-1172352"></a>

## FDynamicReleaseDeadZone::IsDynamicReleaseEnabled

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 28 · prototype

```
bool FDynamicReleaseDeadZone::IsDynamicReleaseEnabled() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170343)

<a id="sym-1172353"></a>

## FDynamicReleaseDeadZone::IsPressed

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 30 · prototype

```
bool FDynamicReleaseDeadZone::IsPressed(const uint8 TriggerAnalog,const uint8 PreviousTriggerAnalog)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170344)

<a id="sym-1172354"></a>

## FDynamicReleaseDeadZone::IsPressed

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 32 · prototype

```
bool FDynamicReleaseDeadZone::IsPressed(const uint8 TriggerAnalog,const uint8 PreviousTriggerAnalog,const bool bIsSimplePressed,const bool bPreviousSimplePressed)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170345)

<a id="sym-1172355"></a>

## FDynamicReleaseDeadZone::IsPressed

Source/Runtime/ApplicationCore/Public/GenericPlatform/GamepadUtils.h, строка 34 · prototype

```
bool FDynamicReleaseDeadZone::IsPressed(const uint8 TriggerAnalog,const bool bIsSimplePressed)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170346)

<a id="sym-1172356"></a>

## EModifierKey::FromBools

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 48 · function

```
EModifierKey::Type EModifierKey::FromBools(const bool bControl,const bool bAlt,const bool bShift,const bool bCommand)
```

AST · строки 48–57

```
50 Объявляет — EModifierKey::Type ModifierMask = EModifierKey::None;
51 Если (bControl)
51   Обновляет ModifierMask операцией |= с EModifierKey::Control
52 Если (bAlt)
52   Обновляет ModifierMask операцией |= с EModifierKey::Alt
53 Если (bShift)
53   Обновляет ModifierMask операцией |= с EModifierKey::Shift
54 Если (bCommand)
54   Обновляет ModifierMask операцией |= с EModifierKey::Command
56 Возвращает ModifierMask
```

<a id="sym-1172357"></a>

## FModifierKeysState::FModifierKeysState

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 89 · function

```
FModifierKeysState::FModifierKeysState(const bool bInIsLeftShiftDown,const bool bInIsRightShiftDown,const bool bInIsLeftControlDown,const bool bInIsRightControlDown,const bool bInIsLeftAltDown,const bool bInIsRightAltDown,const bool bInIsLeftCommandDown,const bool bInIsRightCommandDown,const bool bInAreCapsLocked)
```

AST · строки 89–108

```
98 Инициализирует — : bIsLeftShiftDown( bInIsLeftShiftDown ), bIsRightShiftDown( bInIsRightShiftDown ), bIsLeftControlDown( bInIsLeftControlDown ), bIsRightControlDown( bInIsRightControlDown ), bIsLeftAltDown( bInIsLeftAltDown ), bIsRightAltDown( bInIsRightAltDown ), bIsLeftCommandDown( bInIsLeftCommandDown ), bIsRightCommandDown( bInIsRightCommandDown ), bAreCapsLocked( bInAreCapsLocked )
107 Пустое тело функции.
```

<a id="sym-1172358"></a>

## FModifierKeysState::FModifierKeysState

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 110 · function

```
FModifierKeysState::FModifierKeysState()
```

AST · строки 110–121

```
111 Инициализирует — : bIsLeftShiftDown(false), bIsRightShiftDown(false), bIsLeftControlDown(false), bIsRightControlDown(false), bIsLeftAltDown(false), bIsRightAltDown(false), bIsLeftCommandDown(false), bIsRightCommandDown(false), bAreCapsLocked(false)
120 Пустое тело функции.
```

<a id="sym-1172359"></a>

## FModifierKeysState::IsShiftDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 128 · function

```
bool FModifierKeysState::IsShiftDown() const
```

AST · строки 128–131

```
130 Возвращает bIsLeftShiftDown || bIsRightShiftDown
```

<a id="sym-1172360"></a>

## FModifierKeysState::IsLeftShiftDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 138 · function

```
bool FModifierKeysState::IsLeftShiftDown() const
```

AST · строки 138–141

```
140 Возвращает bIsLeftShiftDown
```

<a id="sym-1172361"></a>

## FModifierKeysState::IsRightShiftDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 148 · function

```
bool FModifierKeysState::IsRightShiftDown() const
```

AST · строки 148–151

```
150 Возвращает bIsRightShiftDown
```

<a id="sym-1172362"></a>

## FModifierKeysState::IsControlDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 158 · function

```
bool FModifierKeysState::IsControlDown() const
```

AST · строки 158–161

```
160 Возвращает bIsLeftControlDown || bIsRightControlDown
```

<a id="sym-1172363"></a>

## FModifierKeysState::IsLeftControlDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 168 · function

```
bool FModifierKeysState::IsLeftControlDown() const
```

AST · строки 168–171

```
170 Возвращает bIsLeftControlDown
```

<a id="sym-1172364"></a>

## FModifierKeysState::IsRightControlDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 178 · function

```
bool FModifierKeysState::IsRightControlDown() const
```

AST · строки 178–181

```
180 Возвращает bIsRightControlDown
```

<a id="sym-1172365"></a>

## FModifierKeysState::IsAltDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 188 · function

```
bool FModifierKeysState::IsAltDown() const
```

AST · строки 188–191

```
190 Возвращает bIsLeftAltDown || bIsRightAltDown
```

<a id="sym-1172366"></a>

## FModifierKeysState::IsLeftAltDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 198 · function

```
bool FModifierKeysState::IsLeftAltDown() const
```

AST · строки 198–201

```
200 Возвращает bIsLeftAltDown
```

<a id="sym-1172367"></a>

## FModifierKeysState::IsRightAltDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 208 · function

```
bool FModifierKeysState::IsRightAltDown() const
```

AST · строки 208–211

```
210 Возвращает bIsRightAltDown
```

<a id="sym-1172368"></a>

## FModifierKeysState::IsCommandDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 218 · function

```
bool FModifierKeysState::IsCommandDown() const
```

AST · строки 218–221

```
220 Возвращает bIsLeftCommandDown || bIsRightCommandDown
```

<a id="sym-1172369"></a>

## FModifierKeysState::IsLeftCommandDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 228 · function

```
bool FModifierKeysState::IsLeftCommandDown() const
```

AST · строки 228–231

```
230 Возвращает bIsLeftCommandDown
```

<a id="sym-1172370"></a>

## FModifierKeysState::IsRightCommandDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 238 · function

```
bool FModifierKeysState::IsRightCommandDown() const
```

AST · строки 238–241

```
240 Возвращает bIsRightCommandDown
```

<a id="sym-1172371"></a>

## FModifierKeysState::AreCapsLocked

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 247 · function

```
bool FModifierKeysState::AreCapsLocked() const
```

AST · строки 247–250

```
249 Возвращает bAreCapsLocked
```

<a id="sym-1172372"></a>

## FModifierKeysState::AreModifersDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 256 · function

```
bool FModifierKeysState::AreModifersDown(EModifierKey::Type ModiferKeys) const
```

AST · строки 256–278

```
258 Объявляет — bool AllModifersDown = true;
260 Если ( (ModiferKeys & EModifierKey::Shift) == EModifierKey::Shift )
262   Обновляет AllModifersDown операцией &= с IsShiftDown()
264 Если ( (ModiferKeys & EModifierKey::Command) == EModifierKey::Command )
266   Обновляет AllModifersDown операцией &= с IsCommandDown()
268 Если ( (ModiferKeys & EModifierKey::Control) == EModifierKey::Control )
270   Обновляет AllModifersDown операцией &= с IsControlDown()
272 Если ( (ModiferKeys & EModifierKey::Alt) == EModifierKey::Alt )
274   Обновляет AllModifersDown операцией &= с IsAltDown()
277 Возвращает AllModifersDown
```

<a id="sym-1172373"></a>

## FModifierKeysState::AnyModifiersDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 283 · function

```
bool FModifierKeysState::AnyModifiersDown() const
```

AST · строки 283–286

```
285 Возвращает IsControlDown() || IsCommandDown() || IsShiftDown() || IsAltDown()
```

<a id="sym-1172374"></a>

## FPlatformRect::FPlatformRect

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 326 · function

```
FPlatformRect::FPlatformRect()
```

AST · строки 326–326

```
326 Инициализирует — : Left(0), Top(0), Right(0), Bottom(0)
326 Пустое тело функции.
```

<a id="sym-1172375"></a>

## FPlatformRect::FPlatformRect

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 327 · function

```
FPlatformRect::FPlatformRect(int32 InLeft,int32 InTop,int32 InRight,int32 InBottom)
```

AST · строки 327–327

```
327 Инициализирует — : Left(InLeft), Top(InTop), Right(InRight), Bottom(InBottom)
327 Пустое тело функции.
```

<a id="sym-1172376"></a>

## FPlatformRect::operator ==

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 329 · function

```
bool FPlatformRect::operator ==(const FPlatformRect & Other) const
```

AST · строки 329–332

```
331 Возвращает Left == Other.Left && Top == Other.Top && Right == Other.Right && Bottom == Other.Bottom
```

<a id="sym-1172377"></a>

## FDisplayMetrics::FDisplayMetrics

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 366 · function

```
FDisplayMetrics::FDisplayMetrics()
```

AST · строки 366–370

```
367 Инициализирует — : TitleSafePaddingSize(0, 0, 0, 0) , ActionSafePaddingSize(0, 0, 0, 0)
369 Пустое тело функции.
```

<a id="sym-1172378"></a>

## FDisplayMetrics::RebuildDisplayMetrics

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 399 · prototype

```
void FDisplayMetrics::RebuildDisplayMetrics(struct FDisplayMetrics & OutDisplayMetrics)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171633)

<a id="sym-1172379"></a>

## FDisplayMetrics::GetMonitorWorkAreaFromPoint

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 402 · prototype

```
FPlatformRect FDisplayMetrics::GetMonitorWorkAreaFromPoint(const FVector2D & Point) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170354)

Комментарий исходника

```
Gets the monitor work area from a position in the global display rect
```

<a id="sym-1172380"></a>

## FDisplayMetrics::GetClosestMonitorFromIDAndIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 405 · prototype

```
int32 FDisplayMetrics::GetClosestMonitorFromIDAndIndex(const FString & MonitorID,int32 MonitorIndex) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170355)

Комментарий исходника

```
Gets the closest monitor from monitor id and index favoring id
```

<a id="sym-1172381"></a>

## FDisplayMetrics::PrintToLog

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 408 · prototype

```
void FDisplayMetrics::PrintToLog() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170360)

Комментарий исходника

```
Logs out display metrics
```

<a id="sym-1172382"></a>

## FDisplayMetrics::GetDebugTitleSafeZoneRatio

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 411 · prototype

```
float FDisplayMetrics::GetDebugTitleSafeZoneRatio()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170356)

Комментарий исходника

```
The title safe zone ratio that will be returned by FDisplayMetrics::GetDisplayMetrics on platforms that don't have a defined safe zone
```

<a id="sym-1172383"></a>

## FDisplayMetrics::TryGetTitleSafeZoneOverwrite

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 414 · prototype

```
bool FDisplayMetrics::TryGetTitleSafeZoneOverwrite(FVector4 & InOutTitleSafePaddingSize)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170357)

Комментарий исходника

```
Fills the InOutTitleSafePaddingSize with CVar overwrites (Sets padding to 0 for values that are not set).
```

<a id="sym-1172384"></a>

## FDisplayMetrics::GetDebugActionSafeZoneRatio

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 417 · prototype

```
float FDisplayMetrics::GetDebugActionSafeZoneRatio()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170358)

Комментарий исходника

```
The action safe zone ratio that will be returned by FDisplayMetrics::GetDisplayMetrics on platforms that don't have a defined safe zone
```

<a id="sym-1172385"></a>

## FDisplayMetrics::ApplyDefaultSafeZones

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 420 · prototype

```
void FDisplayMetrics::ApplyDefaultSafeZones()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170359)

Комментарий исходника

```
Apply the debug/default safe zones
```

<a id="sym-1172386"></a>

## GenericApplication::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 448 · prototype

```
GenericApplication::DECLARE_MULTICAST_DELEGATE_OneParam(FOnConsoleCommandAdded,const FString &)
```

Явное объявление · строки 448–448

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConsoleCommandAdded,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1172387"></a>

## GenericApplication::GenericApplication

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 451 · prototype

```
GenericApplication::GenericApplication(const TSharedPtr<ICursor> & InCursor)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170361)

<a id="sym-1172388"></a>

## GenericApplication::~GenericApplication

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 452 · prototype

```
GenericApplication::~GenericApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170362)

<a id="sym-1172389"></a>

## GenericApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 454 · function

```
void GenericApplication::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 454–454

```
454 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-1172390"></a>

## GenericApplication::GetMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 456 · function

```
TSharedRef<FGenericApplicationMessageHandler> GenericApplication::GetMessageHandler()
```

AST · строки 456–456

```
456 Возвращает MessageHandler
```

<a id="sym-1172391"></a>

## GenericApplication::SetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 459 · prototype

```
void GenericApplication::SetAccessibleMessageHandler(const TSharedRef<FGenericAccessibleMessageHandler> & InAccessibleMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170363)

<a id="sym-1172392"></a>

## GenericApplication::GetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 460 · prototype

```
TSharedRef<FGenericAccessibleMessageHandler> GenericApplication::GetAccessibleMessageHandler() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170364)

<a id="sym-1172393"></a>

## GenericApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 463 · function

```
void GenericApplication::PollGameDeviceState(const float TimeDelta)
```

AST · строки 463–463

```
463 Пустое тело функции.
```

<a id="sym-1172394"></a>

## GenericApplication::PumpMessages

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 465 · function

```
void GenericApplication::PumpMessages(const float TimeDelta)
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-1172395"></a>

## GenericApplication::ProcessDeferredEvents

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 467 · function

```
void GenericApplication::ProcessDeferredEvents(const float TimeDelta)
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-1172396"></a>

## GenericApplication::Tick

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 469 · function

```
void GenericApplication::Tick(const float TimeDelta)
```

AST · строки 469–469

```
469 Пустое тело функции.
```

<a id="sym-1172397"></a>

## GenericApplication::MakeWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 471 · function

```
TSharedRef<FGenericWindow> GenericApplication::MakeWindow()
```

AST · строки 471–471

```
471 Возвращает MakeShareable( new FGenericWindow() )
```

<a id="sym-1172398"></a>

## GenericApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 473 · function

```
void GenericApplication::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

AST · строки 473–473

```
473 Пустое тело функции.
```

<a id="sym-1172399"></a>

## GenericApplication::SetCapture

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 475 · function

```
void GenericApplication::SetCapture(const TSharedPtr<FGenericWindow> & InWindow)
```

AST · строки 475–475

```
475 Пустое тело функции.
```

<a id="sym-1172400"></a>

## GenericApplication::GetCapture

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 477 · function

```
void * GenericApplication::GetCapture(void) const
```

AST · строки 477–477

```
477 Возвращает NULL
```

<a id="sym-1172401"></a>

## GenericApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 479 · function

```
FModifierKeysState GenericApplication::GetModifierKeys() const
```

Возвращает результат FModifierKeysState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает FModifierKeysState()
```

<a id="sym-1172402"></a>

## GenericApplication::IsCursorDirectlyOverSlateWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 482 · function

```
bool GenericApplication::IsCursorDirectlyOverSlateWindow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 482–482

```
482 Возвращает true
```

<a id="sym-1172403"></a>

## GenericApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 485 · function

```
TSharedPtr<FGenericWindow> GenericApplication::GetWindowUnderCursor()
```

AST · строки 485–485

```
485 Возвращает TSharedPtr< FGenericWindow >( nullptr )
```

<a id="sym-1172404"></a>

## GenericApplication::IsMinimized

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 487 · function

```
bool GenericApplication::IsMinimized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 487–487

```
487 Возвращает false
```

<a id="sym-1172405"></a>

## GenericApplication::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 489 · function

```
void GenericApplication::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

Границы Ctags · строки 489–489

```
489 Пустое тело функции.
```

<a id="sym-1172406"></a>

## GenericApplication::IsUsingHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 491 · function

```
bool GenericApplication::IsUsingHighPrecisionMouseMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 491–491

```
491 Возвращает false
```

<a id="sym-1172407"></a>

## GenericApplication::IsUsingTrackpad

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 493 · function

```
bool GenericApplication::IsUsingTrackpad() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 493–493

```
493 Возвращает false
```

<a id="sym-1172408"></a>

## GenericApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 495 · function

```
bool GenericApplication::IsMouseAttached() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 495–495

```
495 Возвращает true
```

<a id="sym-1172409"></a>

## GenericApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 497 · function

```
bool GenericApplication::IsGamepadAttached() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 497–497

```
497 Возвращает false
```

<a id="sym-1172410"></a>

## GenericApplication::RegisterConsoleCommandListener

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 499 · function

```
void GenericApplication::RegisterConsoleCommandListener(const FOnConsoleCommandListener & InListener)
```

AST · строки 499–499

```
499 Пустое тело функции.
```

<a id="sym-1172411"></a>

## GenericApplication::AddPendingConsoleCommand

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 501 · function

```
void GenericApplication::AddPendingConsoleCommand(const FString & InCommand)
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1172412"></a>

## GenericApplication::GetWorkArea

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 503 · function

```
FPlatformRect GenericApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

AST · строки 503–512

```
505 Объявляет — FPlatformRect OutRect;
506 Записывает в OutRect.Left значение 0
507 Записывает в OutRect.Top значение 0
508 Записывает в OutRect.Right значение 0
509 Записывает в OutRect.Bottom значение 0
511 Возвращает OutRect
```

<a id="sym-1172413"></a>

## GenericApplication::TryCalculatePopupWindowPosition

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 514 · function

```
bool GenericApplication::TryCalculatePopupWindowPosition(const FPlatformRect & InAnchor,const FVector2D & InSize,const FVector2D & ProposedPlacement,const EPopUpOrientation::Type Orientation,FVector2D * const CalculatedPopUpPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 514–514

```
514 Возвращает false
```

<a id="sym-1172414"></a>

## GenericApplication::DECLARE_EVENT_OneParam

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 516 · prototype

```
GenericApplication::DECLARE_EVENT_OneParam(GenericApplication,FOnDisplayMetricsChanged,const FDisplayMetrics &)
```

Явное объявление · строки 516–516

```
Объявляет событие. Аргументы объявления — (GenericApplication,FOnDisplayMetricsChanged,const FDisplayMetrics &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1172415"></a>

## GenericApplication::OnDisplayMetricsChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 519 · function

```
FOnDisplayMetricsChanged & GenericApplication::OnDisplayMetricsChanged()
```

Границы Ctags · строки 519–519

```
519 Возвращает OnDisplayMetricsChangedEvent
```

<a id="sym-1172416"></a>

## GenericApplication::GetInitialDisplayMetrics

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 521 · function

```
void GenericApplication::GetInitialDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

Передаёт управление FDisplayMetrics::RebuildDisplayMetrics с аргументами OutDisplayMetrics. Сам вызов записан как отдельная инструкция.

AST · строки 521–521

```
521 Вызывает FDisplayMetrics::RebuildDisplayMetrics(OutDisplayMetrics)
```

<a id="sym-1172417"></a>

## GenericApplication::DECLARE_EVENT_OneParam

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 525 · prototype

```
GenericApplication::DECLARE_EVENT_OneParam(FSlateApplication,FVirtualKeyboardShownEvent,FPlatformRect)
```

Явное объявление · строки 525–525

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FVirtualKeyboardShownEvent,FPlatformRect). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1172418"></a>

## GenericApplication::OnVirtualKeyboardShown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 526 · function

```
FVirtualKeyboardShownEvent & GenericApplication::OnVirtualKeyboardShown()
```

Границы Ctags · строки 526–526

```
526 Возвращает VirtualKeyboardShownEvent
```

<a id="sym-1172419"></a>

## GenericApplication::DECLARE_EVENT

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 528 · prototype

```
GenericApplication::DECLARE_EVENT(FSlateApplication,FVirtualKeyboardHiddenEvent)
```

Явное объявление · строки 528–528

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FVirtualKeyboardHiddenEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1172420"></a>

## GenericApplication::OnVirtualKeyboardHidden

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 529 · function

```
FVirtualKeyboardHiddenEvent & GenericApplication::OnVirtualKeyboardHidden()
```

Границы Ctags · строки 529–529

```
529 Возвращает VirtualKeyboardHiddenEvent
```

<a id="sym-1172421"></a>

## GenericApplication::DECLARE_EVENT

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 531 · prototype

```
GenericApplication::DECLARE_EVENT(FSlateApplication,FOnClipboardContentChanged)
```

Явное объявление · строки 531–531

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnClipboardContentChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1172422"></a>

## GenericApplication::OnClipboardContentChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 532 · function

```
FOnClipboardContentChanged & GenericApplication::OnClipboardContentChanged()
```

Границы Ctags · строки 532–532

```
532 Возвращает OnClipboardContentChangedEvent
```

<a id="sym-1172423"></a>

## GenericApplication::GetWindowTitleAlignment

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 535 · function

```
EWindowTitleAlignment::Type GenericApplication::GetWindowTitleAlignment() const
```

AST · строки 535–538

```
537 Возвращает EWindowTitleAlignment::Left
```

<a id="sym-1172424"></a>

## GenericApplication::GetWindowTransparencySupport

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 540 · function

```
EWindowTransparency GenericApplication::GetWindowTransparencySupport() const
```

AST · строки 540–543

```
542 Возвращает EWindowTransparency::None
```

<a id="sym-1172425"></a>

## GenericApplication::DestroyApplication

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 545 · function

```
void GenericApplication::DestroyApplication()
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1172426"></a>

## GenericApplication::GetInputInterface

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 547 · function

```
IInputInterface * GenericApplication::GetInputInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 547–547

```
547 Возвращает nullptr
```

<a id="sym-1172427"></a>

## GenericApplication::GetTextInputMethodSystem

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 550 · function

```
ITextInputMethodSystem * GenericApplication::GetTextInputMethodSystem()
```

AST · строки 550–550

```
550 Возвращает NULL
```

<a id="sym-1172428"></a>

## GenericApplication::SendAnalytics

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 553 · function

```
void GenericApplication::SendAnalytics(IAnalyticsProvider * Provider)
```

AST · строки 553–553

```
553 Пустое тело функции.
```

<a id="sym-1172429"></a>

## GenericApplication::SupportsSystemHelp

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 555 · function

```
bool GenericApplication::SupportsSystemHelp() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 555–555

```
555 Возвращает false
```

<a id="sym-1172430"></a>

## GenericApplication::RequiresPerWindowTooltips

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 560 · function

```
bool GenericApplication::RequiresPerWindowTooltips() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 560–560

```
560 Возвращает false
```

<a id="sym-1172431"></a>

## GenericApplication::ShowSystemHelp

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 562 · function

```
void GenericApplication::ShowSystemHelp()
```

AST · строки 562–562

```
562 Пустое тело функции.
```

<a id="sym-1172432"></a>

## GenericApplication::ApplicationLicenseValid

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 564 · function

```
bool GenericApplication::ApplicationLicenseValid(FPlatformUserId PlatformUser=PLATFORMUSERID_NONE)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 564–564

```
564 Возвращает true
```

<a id="sym-1172433"></a>

## GenericApplication::IsAllowedToRender

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 566 · function

```
bool GenericApplication::IsAllowedToRender() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 566–566

```
566 Возвращает true
```

<a id="sym-1172434"></a>

## GenericApplication::FinishedInputThisFrame

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 568 · function

```
void GenericApplication::FinishedInputThisFrame()
```

AST · строки 568–568

```
568 Пустое тело функции.
```

<a id="sym-1172435"></a>

## GenericApplication::BroadcastDisplayMetricsChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplication.h, строка 583 · function

```
void GenericApplication::BroadcastDisplayMetricsChanged(const FDisplayMetrics & InMetrics)
```

Передаёт управление OnDisplayMetricsChangedEvent.Broadcast с аргументами  InMetrics . Сам вызов записан как отдельная инструкция.

AST · строки 583–583

```
583 Вызывает OnDisplayMetricsChangedEvent.Broadcast( InMetrics )
```

<a id="sym-1172436"></a>

## EWindowZone::IsBorder

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 115 · function

```
bool EWindowZone::IsBorder(Type Zone)
```

AST · строки 115–118

```
117 Возвращает Zone >= TopLeftBorder && Zone <= BottomRightBorder
```

<a id="sym-1172437"></a>

## FWindowSizeLimits::SetMinWidth

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 176 · function

```
FWindowSizeLimits & FWindowSizeLimits::SetMinWidth(TOptional<float> InValue)
```

Границы Ctags · строки 176–176

```
176 Записывает в MinWidth значение InValue
176 Возвращает *this
```

<a id="sym-1172438"></a>

## FWindowSizeLimits::GetMinWidth

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 177 · function

```
const TOptional<float> & FWindowSizeLimits::GetMinWidth() const
```

Границы Ctags · строки 177–177

```
177 Возвращает MinWidth
```

<a id="sym-1172439"></a>

## FWindowSizeLimits::SetMinHeight

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 179 · function

```
FWindowSizeLimits & FWindowSizeLimits::SetMinHeight(TOptional<float> InValue)
```

Границы Ctags · строки 179–179

```
179 Записывает в MinHeight значение InValue
179 Возвращает *this
```

<a id="sym-1172440"></a>

## FWindowSizeLimits::GetMinHeight

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 180 · function

```
const TOptional<float> & FWindowSizeLimits::GetMinHeight() const
```

Границы Ctags · строки 180–180

```
180 Возвращает MinHeight
```

<a id="sym-1172441"></a>

## FWindowSizeLimits::SetMaxWidth

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 182 · function

```
FWindowSizeLimits & FWindowSizeLimits::SetMaxWidth(TOptional<float> InValue)
```

Границы Ctags · строки 182–182

```
182 Записывает в MaxWidth значение InValue
182 Возвращает *this
```

<a id="sym-1172442"></a>

## FWindowSizeLimits::GetMaxWidth

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 183 · function

```
const TOptional<float> & FWindowSizeLimits::GetMaxWidth() const
```

Границы Ctags · строки 183–183

```
183 Возвращает MaxWidth
```

<a id="sym-1172443"></a>

## FWindowSizeLimits::SetMaxHeight

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 185 · function

```
FWindowSizeLimits & FWindowSizeLimits::SetMaxHeight(TOptional<float> InValue)
```

Границы Ctags · строки 185–185

```
185 Записывает в MaxHeight значение InValue
185 Возвращает *this
```

<a id="sym-1172444"></a>

## FWindowSizeLimits::GetMaxHeight

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 186 · function

```
const TOptional<float> & FWindowSizeLimits::GetMaxHeight() const
```

Границы Ctags · строки 186–186

```
186 Возвращает MaxHeight
```

<a id="sym-1172445"></a>

## FInputDeviceScope::FInputDeviceScope

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 223 · prototype

```
FInputDeviceScope::FInputDeviceScope(IInputDevice * InInputDevice,FName InInputDeviceName,int32 InHardwareDeviceHandle=-1,FString InHardwareDeviceIdentifier=FString ())
```

[Разбор связанной реализации](symbols-1171.md#sym-1170349)

Комментарий исходника

```
Constructor, this should only be allocated directly on the stack
```

<a id="sym-1172446"></a>

## FInputDeviceScope::~FInputDeviceScope

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 224 · prototype

```
FInputDeviceScope::~FInputDeviceScope()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170350)

<a id="sym-1172447"></a>

## FInputDeviceScope::FInputDeviceScope

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 228 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope::FInputDeviceScope()
```

Явное объявление · строки 228–228

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172448"></a>

## FInputDeviceScope::FInputDeviceScope

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 229 · prototype

```
FInputDeviceScope::FInputDeviceScope(const FInputDeviceScope &)
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172449"></a>

## FInputDeviceScope::operator =

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 230 · prototype

```
FInputDeviceScope & FInputDeviceScope::operator =(const FInputDeviceScope &)
```

Явное объявление · строки 230–230

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1172450"></a>

## FInputDeviceScope::FInputDeviceScope

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 231 · prototype

```
FInputDeviceScope::FInputDeviceScope(FInputDeviceScope &&)
```

Явное объявление · строки 231–231

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1172451"></a>

## FInputDeviceScope::operator =

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 232 · prototype

```
FInputDeviceScope & FInputDeviceScope::operator =(FInputDeviceScope &&)
```

Явное объявление · строки 232–232

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1172452"></a>

## FInputDeviceScope::GetCurrent

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 236 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FInputDeviceScope * FInputDeviceScope::GetCurrent()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170351)

Комментарий исходника

```
Returns the currently active InputDeviceScope. This is only valid to call on the game thread and may return null
```

<a id="sym-1172453"></a>

## FGenericApplicationMessageHandler::~FGenericApplicationMessageHandler

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 244 · prototype

```
FGenericApplicationMessageHandler::~FGenericApplicationMessageHandler()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172454"></a>

## FGenericApplicationMessageHandler::ShouldProcessUserInputMessages

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 246 · function

```
bool FGenericApplicationMessageHandler::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–249

```
248 Возвращает false
```

<a id="sym-1172455"></a>

## FGenericApplicationMessageHandler::OnKeyChar

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 251 · function

```
bool FGenericApplicationMessageHandler::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–254

```
253 Возвращает false
```

<a id="sym-1172456"></a>

## FGenericApplicationMessageHandler::OnKeyDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 256 · function

```
bool FGenericApplicationMessageHandler::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–259

```
258 Возвращает false
```

<a id="sym-1172457"></a>

## FGenericApplicationMessageHandler::OnKeyUp

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 261 · function

```
bool FGenericApplicationMessageHandler::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 261–264

```
263 Возвращает false
```

<a id="sym-1172458"></a>

## FGenericApplicationMessageHandler::OnInputLanguageChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 266 · function

```
void FGenericApplicationMessageHandler::OnInputLanguageChanged()
```

AST · строки 266–268

```
267 Пустое тело функции.
```

<a id="sym-1172459"></a>

## FGenericApplicationMessageHandler::OnMouseDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 270 · function

```
bool FGenericApplicationMessageHandler::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–273

```
272 Возвращает false
```

<a id="sym-1172460"></a>

## FGenericApplicationMessageHandler::OnMouseDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 275 · function

```
bool FGenericApplicationMessageHandler::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 275–278

```
277 Возвращает false
```

<a id="sym-1172461"></a>

## FGenericApplicationMessageHandler::OnMouseUp

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 280 · function

```
bool FGenericApplicationMessageHandler::OnMouseUp(const EMouseButtons::Type Button)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 280–283

```
282 Возвращает false
```

<a id="sym-1172462"></a>

## FGenericApplicationMessageHandler::OnMouseUp

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 285 · function

```
bool FGenericApplicationMessageHandler::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–288

```
287 Возвращает false
```

<a id="sym-1172463"></a>

## FGenericApplicationMessageHandler::OnMouseDoubleClick

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 290 · function

```
bool FGenericApplicationMessageHandler::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 290–293

```
292 Возвращает false
```

<a id="sym-1172464"></a>

## FGenericApplicationMessageHandler::OnMouseDoubleClick

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 295 · function

```
bool FGenericApplicationMessageHandler::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–298

```
297 Возвращает false
```

<a id="sym-1172465"></a>

## FGenericApplicationMessageHandler::OnMouseWheel

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 300 · function

```
bool FGenericApplicationMessageHandler::OnMouseWheel(const float Delta)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 300–303

```
302 Возвращает false
```

<a id="sym-1172466"></a>

## FGenericApplicationMessageHandler::OnMouseWheel

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 305 · function

```
bool FGenericApplicationMessageHandler::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 305–308

```
307 Возвращает false
```

<a id="sym-1172467"></a>

## FGenericApplicationMessageHandler::OnMouseMove

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 310 · function

```
bool FGenericApplicationMessageHandler::OnMouseMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 310–313

```
312 Возвращает false
```

<a id="sym-1172468"></a>

## FGenericApplicationMessageHandler::OnRawMouseMove

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 315 · function

```
bool FGenericApplicationMessageHandler::OnRawMouseMove(const int32 X,const int32 Y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–318

```
317 Возвращает false
```

<a id="sym-1172469"></a>

## FGenericApplicationMessageHandler::OnCursorSet

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 320 · function

```
bool FGenericApplicationMessageHandler::OnCursorSet()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 320–323

```
322 Возвращает false
```

<a id="sym-1172470"></a>

## FGenericApplicationMessageHandler::ShouldUsePlatformUserId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 330 · function

```
bool FGenericApplicationMessageHandler::ShouldUsePlatformUserId() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 330–333

```
332 Возвращает true
```

<a id="sym-1172471"></a>

## FGenericApplicationMessageHandler::OnControllerAnalog

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 335 · function

```
bool FGenericApplicationMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 335–338

```
337 Возвращает false
```

<a id="sym-1172472"></a>

## FGenericApplicationMessageHandler::OnControllerButtonPressed

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 340 · function

```
bool FGenericApplicationMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 340–343

```
342 Возвращает false
```

<a id="sym-1172473"></a>

## FGenericApplicationMessageHandler::OnControllerButtonReleased

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 345 · function

```
bool FGenericApplicationMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 345–348

```
347 Возвращает false
```

<a id="sym-1172474"></a>

## FGenericApplicationMessageHandler::OnBeginGesture

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 350 · function

```
void FGenericApplicationMessageHandler::OnBeginGesture()
```

AST · строки 350–352

```
351 Пустое тело функции.
```

<a id="sym-1172475"></a>

## FGenericApplicationMessageHandler::OnTouchGesture

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 354 · function

```
bool FGenericApplicationMessageHandler::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 354–357

```
356 Возвращает false
```

<a id="sym-1172476"></a>

## FGenericApplicationMessageHandler::OnEndGesture

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 359 · function

```
void FGenericApplicationMessageHandler::OnEndGesture()
```

AST · строки 359–361

```
360 Пустое тело функции.
```

<a id="sym-1172477"></a>

## FGenericApplicationMessageHandler::OnNativeGestureBegin

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 363 · function

```
bool FGenericApplicationMessageHandler::OnNativeGestureBegin(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 363–366

```
365 Возвращает false
```

<a id="sym-1172478"></a>

## FGenericApplicationMessageHandler::OnNativeGestureUpdate

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 368 · function

```
bool FGenericApplicationMessageHandler::OnNativeGestureUpdate(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 368–371

```
370 Возвращает false
```

<a id="sym-1172479"></a>

## FGenericApplicationMessageHandler::OnNativeGestureEnd

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 373 · function

```
bool FGenericApplicationMessageHandler::OnNativeGestureEnd(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 373–376

```
375 Возвращает false
```

<a id="sym-1172480"></a>

## FGenericApplicationMessageHandler::OnTouchStarted

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 378 · function

```
bool FGenericApplicationMessageHandler::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

AST · строки 378–385

```
380 Если (!ShouldUsePlatformUserId())
382   Возвращает OnTouchStarted(Window, Location, Force, TouchIndex, PlatformUserId.GetInternalId())
384 Возвращает false
```

<a id="sym-1172481"></a>

## FGenericApplicationMessageHandler::OnTouchMoved

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 387 · function

```
bool FGenericApplicationMessageHandler::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 387–394

```
389 Если (!ShouldUsePlatformUserId())
391   Возвращает OnTouchMoved(Location, Force, TouchIndex, PlatformUserId.GetInternalId())
393 Возвращает false
```

<a id="sym-1172482"></a>

## FGenericApplicationMessageHandler::OnTouchEnded

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 396 · function

```
bool FGenericApplicationMessageHandler::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 396–403

```
398 Если (!ShouldUsePlatformUserId())
400   Возвращает OnTouchEnded(Location, TouchIndex, PlatformUserId.GetInternalId())
402 Возвращает false
```

<a id="sym-1172483"></a>

## FGenericApplicationMessageHandler::OnTouchForceChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 405 · function

```
bool FGenericApplicationMessageHandler::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 405–412

```
407 Если (!ShouldUsePlatformUserId())
409   Возвращает OnTouchForceChanged(Location, Force, TouchIndex, PlatformUserId.GetInternalId())
411 Возвращает false
```

<a id="sym-1172484"></a>

## FGenericApplicationMessageHandler::OnTouchFirstMove

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 414 · function

```
bool FGenericApplicationMessageHandler::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

AST · строки 414–421

```
416 Если (!ShouldUsePlatformUserId())
418   Возвращает OnTouchFirstMove(Location, Force, TouchIndex, PlatformUserId.GetInternalId())
420 Возвращает false
```

<a id="sym-1172485"></a>

## FGenericApplicationMessageHandler::ShouldSimulateGesture

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 423 · function

```
void FGenericApplicationMessageHandler::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

AST · строки 423–426

```
424 Пустое тело функции.
```

<a id="sym-1172486"></a>

## FGenericApplicationMessageHandler::OnMotionDetected

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 428 · function

```
bool FGenericApplicationMessageHandler::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

AST · строки 428–435

```
430 Если (!ShouldUsePlatformUserId())
432   Возвращает OnMotionDetected(Tilt, RotationRate, Gravity, Acceleration, PlatformUserId.GetInternalId())
434 Возвращает false
```

<a id="sym-1172487"></a>

## FGenericApplicationMessageHandler::OnSizeChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 437 · function

```
bool FGenericApplicationMessageHandler::OnSizeChanged(const TSharedRef<FGenericWindow> & Window,const int32 Width,const int32 Height,bool bWasMinimized=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 437–440

```
439 Возвращает false
```

<a id="sym-1172488"></a>

## FGenericApplicationMessageHandler::OnOSPaint

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 442 · function

```
void FGenericApplicationMessageHandler::OnOSPaint(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 442–445

```
443 Пустое тело функции.
```

<a id="sym-1172489"></a>

## FGenericApplicationMessageHandler::GetSizeLimitsForWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 447 · function

```
FWindowSizeLimits FGenericApplicationMessageHandler::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

Возвращает результат FWindowSizeLimits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает FWindowSizeLimits()
```

<a id="sym-1172490"></a>

## FGenericApplicationMessageHandler::OnResizingWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 452 · function

```
void FGenericApplicationMessageHandler::OnResizingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 452–455

```
453 Пустое тело функции.
```

<a id="sym-1172491"></a>

## FGenericApplicationMessageHandler::BeginReshapingWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 457 · function

```
bool FGenericApplicationMessageHandler::BeginReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 457–460

```
459 Возвращает true
```

<a id="sym-1172492"></a>

## FGenericApplicationMessageHandler::FinishedReshapingWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 462 · function

```
void FGenericApplicationMessageHandler::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 462–465

```
463 Пустое тело функции.
```

<a id="sym-1172493"></a>

## FGenericApplicationMessageHandler::DismissAllMenus

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 467 · function

```
void FGenericApplicationMessageHandler::DismissAllMenus()
```

AST · строки 467–470

```
468 Пустое тело функции.
```

<a id="sym-1172494"></a>

## FGenericApplicationMessageHandler::HandleDPIScaleChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 472 · function

```
void FGenericApplicationMessageHandler::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 472–475

```
473 Пустое тело функции.
```

<a id="sym-1172495"></a>

## FGenericApplicationMessageHandler::SignalSystemDPIChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 477 · function

```
void FGenericApplicationMessageHandler::SignalSystemDPIChanged(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 477–480

```
478 Пустое тело функции.
```

<a id="sym-1172496"></a>

## FGenericApplicationMessageHandler::OnRegularWindowMovedOrResized

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 482 · function

```
void FGenericApplicationMessageHandler::OnRegularWindowMovedOrResized(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 482–485

```
483 Пустое тело функции.
```

<a id="sym-1172497"></a>

## FGenericApplicationMessageHandler::OnMovedWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 487 · function

```
void FGenericApplicationMessageHandler::OnMovedWindow(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

AST · строки 487–490

```
488 Пустое тело функции.
```

<a id="sym-1172498"></a>

## FGenericApplicationMessageHandler::OnWindowActivationChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 492 · function

```
bool FGenericApplicationMessageHandler::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & Window,const EWindowActivation ActivationType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 492–495

```
494 Возвращает false
```

<a id="sym-1172499"></a>

## FGenericApplicationMessageHandler::OnApplicationActivationChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 497 · function

```
bool FGenericApplicationMessageHandler::OnApplicationActivationChanged(const bool IsActive)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 497–500

```
499 Возвращает false
```

<a id="sym-1172500"></a>

## FGenericApplicationMessageHandler::OnConvertibleLaptopModeChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 502 · function

```
bool FGenericApplicationMessageHandler::OnConvertibleLaptopModeChanged()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 502–505

```
504 Возвращает false
```

<a id="sym-1172501"></a>

## FGenericApplicationMessageHandler::GetWindowZoneForPoint

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 507 · function

```
EWindowZone::Type FGenericApplicationMessageHandler::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

AST · строки 507–510

```
509 Возвращает EWindowZone::NotInWindow
```

<a id="sym-1172502"></a>

## FGenericApplicationMessageHandler::OnWindowClose

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 512 · function

```
void FGenericApplicationMessageHandler::OnWindowClose(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 512–515

```
513 Пустое тело функции.
```

<a id="sym-1172503"></a>

## FGenericApplicationMessageHandler::OnDragEnterText

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 517 · function

```
EDropEffect::Type FGenericApplicationMessageHandler::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

AST · строки 517–520

```
519 Возвращает EDropEffect::None
```

<a id="sym-1172504"></a>

## FGenericApplicationMessageHandler::OnDragEnterFiles

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 522 · function

```
EDropEffect::Type FGenericApplicationMessageHandler::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

AST · строки 522–525

```
524 Возвращает EDropEffect::None
```

<a id="sym-1172505"></a>

## FGenericApplicationMessageHandler::OnDragEnterExternal

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 527 · function

```
EDropEffect::Type FGenericApplicationMessageHandler::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

AST · строки 527–530

```
529 Возвращает EDropEffect::None
```

<a id="sym-1172506"></a>

## FGenericApplicationMessageHandler::OnDragOver

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 532 · function

```
EDropEffect::Type FGenericApplicationMessageHandler::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 532–535

```
534 Возвращает EDropEffect::None
```

<a id="sym-1172507"></a>

## FGenericApplicationMessageHandler::OnDragLeave

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 537 · function

```
void FGenericApplicationMessageHandler::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 537–540

```
538 Пустое тело функции.
```

<a id="sym-1172508"></a>

## FGenericApplicationMessageHandler::OnDragDrop

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 542 · function

```
EDropEffect::Type FGenericApplicationMessageHandler::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 542–545

```
544 Возвращает EDropEffect::None
```

<a id="sym-1172509"></a>

## FGenericApplicationMessageHandler::OnWindowAction

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 547 · function

```
bool FGenericApplicationMessageHandler::OnWindowAction(const TSharedRef<FGenericWindow> & Window,const EWindowAction::Type InActionType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 547–550

```
549 Возвращает true
```

<a id="sym-1172510"></a>

## FGenericApplicationMessageHandler::SetCursorPos

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 552 · function

```
void FGenericApplicationMessageHandler::SetCursorPos(const FVector2D & MouseCoordinate)
```

AST · строки 552–555

```
553 Пустое тело функции.
```

<a id="sym-1172511"></a>

## FGenericApplicationMessageHandler::OnTouchStarted

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 557 · function

```
bool FGenericApplicationMessageHandler::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 557–568

```
559 Если (ShouldUsePlatformUserId())
562   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
563   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
564   Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
565   Возвращает OnTouchStarted(Window, Location, Force, TouchIndex, UserId, DeviceId)
567 Возвращает false
```

<a id="sym-1172512"></a>

## FGenericApplicationMessageHandler::OnTouchMoved

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 569 · function

```
bool FGenericApplicationMessageHandler::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 569–580

```
571 Если (ShouldUsePlatformUserId())
574   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
575   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
576   Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
577   Возвращает OnTouchMoved(Location, Force, TouchIndex, UserId, DeviceId)
579 Возвращает false
```

<a id="sym-1172513"></a>

## FGenericApplicationMessageHandler::OnTouchEnded

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 581 · function

```
bool FGenericApplicationMessageHandler::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

AST · строки 581–592

```
583 Если (ShouldUsePlatformUserId())
586   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
587   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
588   Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
589   Возвращает OnTouchEnded(Location, TouchIndex, UserId, DeviceId)
591 Возвращает false
```

<a id="sym-1172514"></a>

## FGenericApplicationMessageHandler::OnTouchForceChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 593 · function

```
bool FGenericApplicationMessageHandler::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 593–604

```
595 Если (ShouldUsePlatformUserId())
598   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
599   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
600   Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
601   Возвращает OnTouchForceChanged(Location, Force, TouchIndex, UserId, DeviceId)
603 Возвращает false
```

<a id="sym-1172515"></a>

## FGenericApplicationMessageHandler::OnTouchFirstMove

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 605 · function

```
bool FGenericApplicationMessageHandler::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 605–616

```
607 Если (ShouldUsePlatformUserId())
610   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
611   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
612   Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
613   Возвращает OnTouchFirstMove(Location, Force, TouchIndex, UserId, DeviceId)
615 Возвращает false
```

<a id="sym-1172516"></a>

## FGenericApplicationMessageHandler::OnMotionDetected

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericApplicationMessageHandler.h, строка 617 · function

```
bool FGenericApplicationMessageHandler::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

AST · строки 617–628

```
619 Если (ShouldUsePlatformUserId())
622   Объявляет — FPlatformUserId UserId = FGenericPlatformMisc::GetPlatformUserForUserIndex(ControllerId);
623   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
624   Вызывает IPlatformInputDeviceMapper::Get().RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
625   Возвращает OnMotionDetected(Tilt, RotationRate, Gravity, Acceleration, UserId, DeviceId)
627 Возвращает false
```

<a id="sym-1172517"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericConfigRules.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConfigRules,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1172518"></a>

## FGenericConfigRules::ParseConfigRules

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericConfigRules.h, строка 13 · prototype

```
TMap<FString,FString> FGenericConfigRules::ParseConfigRules(TConstArrayView<uint8> ConfigRulesData,TMap<FString,FString> && PredefinedVariables)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170373)

Комментарий исходника

```
Parses a rule file based on PredefinedVariables and returns the Variable Map.
```

<a id="sym-1172519"></a>

## TInputDeviceMap::TInputDeviceMap

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 23 · prototype

```
TInputDeviceMap::TInputDeviceMap()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172520"></a>

## TInputDeviceMap::~TInputDeviceMap

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 24 · prototype

```
TInputDeviceMap::~TInputDeviceMap()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172521"></a>

## TInputDeviceMap::GetOrCreateDeviceId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 32 · function

```
FInputDeviceId TInputDeviceMap::GetOrCreateDeviceId(const TDeviceKeyType & DeviceKey)
```

AST · строки 32–54

```
34 Объявляет — FInputDeviceId OutDeviceId = INPUTDEVICEID_NONE;
37 Если (FInputDeviceId* ExistingDeviceId = MappedDeviceIds.Find(DeviceKey))
39   Записывает в OutDeviceId значение *ExistingDeviceId
43 Иначе
45   Записывает в OutDeviceId значение IPlatformInputDeviceMapper::Get().AllocateNewInputDeviceId()
49   Вызывает MappedDeviceIds.Add(DeviceKey, OutDeviceId)
50   Вызывает MappedIdToKey.Add(OutDeviceId, DeviceKey)
53 Возвращает OutDeviceId
```

<a id="sym-1172522"></a>

## TInputDeviceMap::MapDefaultInputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 60 · function

```
FInputDeviceId TInputDeviceMap::MapDefaultInputDevice(const TDeviceKeyType & DeviceKey)
```

AST · строки 60–68

```
62 Объявляет — FInputDeviceId OutDeviceId = IPlatformInputDeviceMapper::Get().GetDefaultInputDevice();
64 Вызывает MappedDeviceIds.Add(DeviceKey, OutDeviceId)
65 Вызывает MappedIdToKey.Add(OutDeviceId, DeviceKey)
67 Возвращает OutDeviceId
```

<a id="sym-1172523"></a>

## TInputDeviceMap::FindDeviceId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 75 · function

```
FInputDeviceId TInputDeviceMap::FindDeviceId(const TDeviceKeyType & DeviceKey) const
```

AST · строки 75–86

```
77 Объявляет — FInputDeviceId OutDeviceId = INPUTDEVICEID_NONE;
80 Если (const FInputDeviceId* ExistingDeviceId = MappedDeviceIds.Find(DeviceKey))
82   Записывает в OutDeviceId значение *ExistingDeviceId
85 Возвращает OutDeviceId
```

<a id="sym-1172524"></a>

## TInputDeviceMap::FindDeviceIdChecked

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 91 · function

```
FInputDeviceId TInputDeviceMap::FindDeviceIdChecked(const TDeviceKeyType & DeviceKey) const
```

Возвращает результат MappedDeviceIds.FindChecked с аргументами DeviceKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает MappedDeviceIds.FindChecked(DeviceKey)
```

<a id="sym-1172525"></a>

## TInputDeviceMap::GetDeviceKeyChecked

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 99 · function

```
const TDeviceKeyType & TInputDeviceMap::GetDeviceKeyChecked(const FInputDeviceId DeviceId) const
```

Возвращает результат MappedIdToKey.FindChecked с аргументами DeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–102

```
101 Возвращает MappedIdToKey.FindChecked(DeviceId)
```

<a id="sym-1172526"></a>

## TInputDeviceMap::FindDeviceKey

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericInputDeviceMap.h, строка 107 · function

```
const TDeviceKeyType * TInputDeviceMap::FindDeviceKey(const FInputDeviceId DeviceId) const
```

Возвращает результат MappedIdToKey.Find с аргументами DeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает MappedIdToKey.Find(DeviceId)
```

<a id="sym-1172527"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 66 · prototype

```
ENUM_CLASS_FLAGS(EPlatformUserSelectorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1172528"></a>

## FGenericPlatformApplicationMisc::PreInit

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 71 · prototype

```
void FGenericPlatformApplicationMisc::PreInit()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170383)

<a id="sym-1172529"></a>

## FGenericPlatformApplicationMisc::Init

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 73 · prototype

```
void FGenericPlatformApplicationMisc::Init()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170384)

<a id="sym-1172530"></a>

## FGenericPlatformApplicationMisc::PostInit

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 75 · prototype

```
void FGenericPlatformApplicationMisc::PostInit()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170385)

<a id="sym-1172531"></a>

## FGenericPlatformApplicationMisc::TearDown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 77 · prototype

```
void FGenericPlatformApplicationMisc::TearDown()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170386)

<a id="sym-1172532"></a>

## FGenericPlatformApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 82 · function

```
void FGenericPlatformApplicationMisc::LoadPreInitModules()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1172533"></a>

## FGenericPlatformApplicationMisc::LoadStartupModules

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 89 · function

```
void FGenericPlatformApplicationMisc::LoadStartupModules()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1172534"></a>

## FGenericPlatformApplicationMisc::CreateConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 96 · prototype

```
FOutputDeviceConsole * FGenericPlatformApplicationMisc::CreateConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170387)

Комментарий исходника

```
Creates a console output device for this platform. Should only be called once.
```

<a id="sym-1172535"></a>

## FGenericPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 101 · prototype

```
FOutputDeviceError * FGenericPlatformApplicationMisc::GetErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170388)

Комментарий исходника

```
Gets a pointer to the platform error output device singleton.
```

<a id="sym-1172536"></a>

## FGenericPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 106 · prototype

```
FFeedbackContext * FGenericPlatformApplicationMisc::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170389)

Комментарий исходника

```
Gets a pointer to the default platform feedback context implementation.
```

<a id="sym-1172537"></a>

## FGenericPlatformApplicationMisc::CreatePlatformInputDeviceManager

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 111 · prototype

```
IPlatformInputDeviceMapper * FGenericPlatformApplicationMisc::CreatePlatformInputDeviceManager()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170390)

Комментарий исходника

```
Gets a pointer to the default platform input device manager.
```

<a id="sym-1172538"></a>

## FGenericPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 116 · prototype

```
class:GenericApplication * FGenericPlatformApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170391)

Комментарий исходника

```
Creates an application instance.
```

<a id="sym-1172539"></a>

## FGenericPlatformApplicationMisc::RequestMinimize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 119 · prototype

```
void FGenericPlatformApplicationMisc::RequestMinimize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170392)

Комментарий исходника

```
Request application to minimize (goto background). *
```

<a id="sym-1172540"></a>

## FGenericPlatformApplicationMisc::IsThisApplicationForeground

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 122 · prototype

```
bool FGenericPlatformApplicationMisc::IsThisApplicationForeground()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170393)

Комментарий исходника

```
Returns true if the specified application has a visible window, and that window is active/has focus/is selected
```

<a id="sym-1172541"></a>

## FGenericPlatformApplicationMisc::RequiresVirtualKeyboard

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 127 · prototype

```
bool FGenericPlatformApplicationMisc::RequiresVirtualKeyboard()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170394)

Комментарий исходника

```
Returns whether the platform wants to use a touch screen for a virtual keyboard.
```

<a id="sym-1172542"></a>

## FGenericPlatformApplicationMisc::PumpMessages

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 133 · function

```
void FGenericPlatformApplicationMisc::PumpMessages(bool bFromMainLoop)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-1172543"></a>

## FGenericPlatformApplicationMisc::PreventScreenSaver

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 141 · function

```
void FGenericPlatformApplicationMisc::PreventScreenSaver()
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1172544"></a>

## FGenericPlatformApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 157 · function

```
bool FGenericPlatformApplicationMisc::IsScreensaverEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–160

```
159 Возвращает false
```

<a id="sym-1172545"></a>

## FGenericPlatformApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 168 · function

```
bool FGenericPlatformApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-1172546"></a>

## FGenericPlatformApplicationMisc::GetScreenPixelColor

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 180 · prototype

```
struct:FLinearColor FGenericPlatformApplicationMisc::GetScreenPixelColor(const FVector2D & InScreenPos,float InGamma=1.0f)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170395)

Комментарий исходника

```
Sample the displayed pixel color from anywhere on the screen using the OS

@param	InScreenPos		The screen coords to sample for current pixel color
@param	InGamma			Optional gamma correction to apply to the screen color
@return					The color of the pixel displayed at the chosen location
```

<a id="sym-1172547"></a>

## FGenericPlatformApplicationMisc::GetWindowTitleMatchingText

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 191 · function

```
bool FGenericPlatformApplicationMisc::GetWindowTitleMatchingText(const TCHAR * TitleStartsWith,FString & OutTitle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–194

```
193 Возвращает false
```

<a id="sym-1172548"></a>

## FGenericPlatformApplicationMisc::SetHighDPIMode

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 199 · function

```
void FGenericPlatformApplicationMisc::SetHighDPIMode()
```

AST · строки 199–202

```
200 Пустое тело функции.
```

<a id="sym-1172549"></a>

## FGenericPlatformApplicationMisc::GetDPIScaleFactorAtPoint

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 208 · function

```
float FGenericPlatformApplicationMisc::GetDPIScaleFactorAtPoint(float X,float Y)
```

AST · строки 208–211

```
210 Возвращает 1.0f
```

<a id="sym-1172550"></a>

## FGenericPlatformApplicationMisc::IsHighDPIAwarenessEnabled

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 216 · prototype

```
bool FGenericPlatformApplicationMisc::IsHighDPIAwarenessEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170396)

<a id="sym-1172551"></a>

## FGenericPlatformApplicationMisc::AnchorWindowWindowPositionTopLeft

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 222 · function

```
bool FGenericPlatformApplicationMisc::AnchorWindowWindowPositionTopLeft()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–225

```
224 Возвращает false
```

<a id="sym-1172552"></a>

## FGenericPlatformApplicationMisc::RequiresParentedNotifications

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 231 · function

```
bool FGenericPlatformApplicationMisc::RequiresParentedNotifications()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 231–234

```
233 Возвращает false
```

<a id="sym-1172553"></a>

## FGenericPlatformApplicationMisc::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 239 · function

```
void FGenericPlatformApplicationMisc::SetGamepadsAllowed(bool bAllowed)
```

AST · строки 239–240

```
240 Пустое тело функции.
```

<a id="sym-1172554"></a>

## FGenericPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 245 · function

```
void FGenericPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback(bool bAllowed)
```

AST · строки 245–246

```
246 Пустое тело функции.
```

<a id="sym-1172555"></a>

## FGenericPlatformApplicationMisc::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 251 · function

```
void FGenericPlatformApplicationMisc::ResetGamepadAssignments()
```

AST · строки 251–252

```
252 Пустое тело функции.
```

<a id="sym-1172556"></a>

## FGenericPlatformApplicationMisc::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 257 · function

```
void FGenericPlatformApplicationMisc::ResetGamepadAssignmentToController(int32 ControllerId)
```

AST · строки 257–258

```
258 Пустое тело функции.
```

<a id="sym-1172557"></a>

## FGenericPlatformApplicationMisc::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 263 · function

```
bool FGenericPlatformApplicationMisc::IsControllerAssignedToGamepad(int32 ControllerId)
```

AST · строки 263–266

```
265 Возвращает (ControllerId == 0)
```

<a id="sym-1172558"></a>

## FGenericPlatformApplicationMisc::GetGamepadControllerName

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 271 · function

```
FString FGenericPlatformApplicationMisc::GetGamepadControllerName(int32 ControllerId)
```

AST · строки 271–278

```
273 Если (IsControllerAssignedToGamepad(ControllerId))
275   Возвращает FString("Generic")
277 Возвращает FString("None")
```

<a id="sym-1172559"></a>

## FGenericPlatformApplicationMisc::GetGamepadButtonGlyph

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 283 · function

```
class:UTexture2D * FGenericPlatformApplicationMisc::GetGamepadButtonGlyph(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 283–286

```
285 Возвращает nullptr
```

<a id="sym-1172560"></a>

## FGenericPlatformApplicationMisc::EnableMotionData

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 292 · function

```
void FGenericPlatformApplicationMisc::EnableMotionData(bool bEnable)
```

AST · строки 292–293

```
293 Пустое тело функции.
```

<a id="sym-1172561"></a>

## FGenericPlatformApplicationMisc::IsMotionDataEnabled

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 298 · function

```
bool FGenericPlatformApplicationMisc::IsMotionDataEnabled()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–301

```
300 Возвращает true
```

<a id="sym-1172562"></a>

## FGenericPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 304 · prototype

```
void FGenericPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170397)

Комментарий исходника

```
Copies text to the operating system clipboard.
```

<a id="sym-1172563"></a>

## FGenericPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 307 · prototype

```
void FGenericPlatformApplicationMisc::ClipboardPaste(class FString & Dest)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170398)

Комментарий исходника

```
Pastes in text from the operating system clipboard.
```

<a id="sym-1172564"></a>

## FGenericPlatformApplicationMisc::GetPhysicalScreenDensity

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 312 · prototype

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::GetPhysicalScreenDensity(int32 & OutScreenDensity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170402)

Комментарий исходника

```
Gets the physical size of the screen if possible.  Some platforms lie, some platforms don't know.
```

<a id="sym-1172565"></a>

## FGenericPlatformApplicationMisc::GetPhysicalScreenDimensions

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 314 · prototype

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::GetPhysicalScreenDimensions(FVector2f & OutScreenDimensions)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170403)

<a id="sym-1172566"></a>

## FGenericPlatformApplicationMisc::GetPhysicalScreenSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 316 · prototype

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::GetPhysicalScreenSize(float & OutScreenSize)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170404)

<a id="sym-1172567"></a>

## FGenericPlatformApplicationMisc::ComputePhysicalScreenDensity

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 321 · prototype

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::ComputePhysicalScreenDensity(int32 & OutScreenDensity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170400)

Комментарий исходника

```
Gets the physical size of the screen if possible.  Some platforms lie, some platforms don't know.
```

<a id="sym-1172568"></a>

## FGenericPlatformApplicationMisc::ComputePhysicalScreenDimensions

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 323 · prototype

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::ComputePhysicalScreenDimensions(FVector2f & OutScreenDimensions,float & OutScreenSize)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170401)

<a id="sym-1172569"></a>

## FGenericPlatformApplicationMisc::ComputePhysicalScreenData

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 325 · prototype

```
void FGenericPlatformApplicationMisc::ComputePhysicalScreenData()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170399)

<a id="sym-1172570"></a>

## FGenericPlatformApplicationMisc::ConvertInchesToPixels

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 332 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::ConvertInchesToPixels(T Inches,T2 & OutPixels)
```

AST · строки 332–347

```
334 Объявляет — int32 ScreenDensity = 0;
335 Объявляет — const EScreenPhysicalAccuracy Accuracy = GetPhysicalScreenDensity(ScreenDensity);
337 Если (ScreenDensity != 0)
339   Записывает в OutPixels значение static_cast<T2>(Inches * ScreenDensity)
341 Иначе
343   Записывает в OutPixels значение 0
346 Возвращает Accuracy
```

<a id="sym-1172571"></a>

## FGenericPlatformApplicationMisc::ConvertPixelsToInches

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 354 · function

```
EScreenPhysicalAccuracy FGenericPlatformApplicationMisc::ConvertPixelsToInches(T Pixels,T2 & OutInches)
```

AST · строки 354–369

```
356 Объявляет — int32 ScreenDensity = 0;
357 Объявляет — const EScreenPhysicalAccuracy Accuracy = GetPhysicalScreenDensity(ScreenDensity);
359 Если (ScreenDensity != 0)
361   Записывает в OutInches значение static_cast<T2>(Pixels / ScreenDensity)
363 Иначе
365   Записывает в OutInches значение 0
368 Возвращает Accuracy
```

<a id="sym-1172572"></a>

## FGenericPlatformApplicationMisc::ShowInputDeviceSelector

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 379 · function

```
bool FGenericPlatformApplicationMisc::ShowInputDeviceSelector(FPlatformUserId InitiatingUserId,FShowInputDeviceSelectorComplete OnShowInputDeviceSelectorComplete)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 379–383

```
382 Возвращает false
```

<a id="sym-1172573"></a>

## FGenericPlatformApplicationMisc::ShowPlatformUserSelector

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 394 · function

```
bool FGenericPlatformApplicationMisc::ShowPlatformUserSelector(FInputDeviceId InitiatingInputDeviceId,EPlatformUserSelectorFlags Flags,FPlatformUserSelectionComplete OnUserSelectionComplete)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 394–398

```
397 Возвращает false
```

<a id="sym-1172574"></a>

## FGenericPlatformApplicationMisc::AreNativeGesturesEnabled

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformApplicationMisc.h, строка 401 · prototype

```
bool FGenericPlatformApplicationMisc::AreNativeGesturesEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170382)

Комментарий исходника

```
Returns true when native platform gesture recognizers should be used instead of software gesture detection.
```

<a id="sym-1172575"></a>

## FGenericPlatformRHIFramePacer::GetFramePace

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformFramePacer.h, строка 23 · function

```
int32 FGenericPlatformRHIFramePacer::GetFramePace()
```

Возвращает результат GetFramePaceFromSyncInterval без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает GetFramePaceFromSyncInterval()
```

<a id="sym-1172576"></a>

## FGenericPlatformRHIFramePacer::SetFramePace

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformFramePacer.h, строка 34 · function

```
int32 FGenericPlatformRHIFramePacer::SetFramePace(int32 FramePace)
```

Возвращает результат SetFramePaceToSyncInterval с аргументами FramePace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает SetFramePaceToSyncInterval(FramePace)
```

<a id="sym-1172577"></a>

## FGenericPlatformRHIFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformFramePacer.h, строка 42 · prototype

```
bool FGenericPlatformRHIFramePacer::SupportsFramePace(int32 QueryFramePace)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170406)

Комментарий исходника

```
Returns whether the hardware is able to frame pace at the specified frame rate
```

<a id="sym-1172578"></a>

## FGenericPlatformRHIFramePacer::GetFramePaceFromSyncInterval

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformFramePacer.h, строка 48 · prototype

```
int32 FGenericPlatformRHIFramePacer::GetFramePaceFromSyncInterval()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170405)

Комментарий исходника

```
The generic implementation returns a result based on rhi.SyncInterval and FPlatformMisc::GetMaxRefreshRate().
```

<a id="sym-1172579"></a>

## FGenericPlatformRHIFramePacer::SetFramePaceToSyncInterval

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformFramePacer.h, строка 55 · prototype

```
int32 FGenericPlatformRHIFramePacer::SetFramePaceToSyncInterval(int32 FramePace)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170407)

Комментарий исходника

```
The generic implementation sets rhi.SyncInterval based on FPlatformMisc::GetMaxRefreshRate().

@return the pace we will run at.
```

<a id="sym-1172580"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInputDeviceMapper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1172581"></a>

## IPlatformInputDeviceMapper::Get

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 32 · prototype

```
IPlatformInputDeviceMapper & IPlatformInputDeviceMapper::Get()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170412)

Комментарий исходника

```
Get the platform input device mapper
```

<a id="sym-1172582"></a>

## IPlatformInputDeviceMapper::IPlatformInputDeviceMapper

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 34 · prototype

```
IPlatformInputDeviceMapper::IPlatformInputDeviceMapper()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170413)

<a id="sym-1172583"></a>

## IPlatformInputDeviceMapper::~IPlatformInputDeviceMapper

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 37 · prototype

```
IPlatformInputDeviceMapper::~IPlatformInputDeviceMapper()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170414)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1172584"></a>

## IPlatformInputDeviceMapper::GetAllInputDevicesForUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 46 · prototype

```
int32 IPlatformInputDeviceMapper::GetAllInputDevicesForUser(const FPlatformUserId UserId,TArray<FInputDeviceId> & OutInputDevices) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170415)

Комментарий исходника

```
Populates the OutInputDevices array with any InputDeviceID's that are mapped to the given platform user

@param UserId				The Platform User to gather the input devices of.
@param OutInputDevices		Array of input device ID's that will be populated with the mapped devices.
@return						The number of mapped devices, INDEX_NONE if the user was not found.
```

<a id="sym-1172585"></a>

## IPlatformInputDeviceMapper::GetAllInputDevices

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 54 · prototype

```
int32 IPlatformInputDeviceMapper::GetAllInputDevices(TArray<FInputDeviceId> & OutInputDevices) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170416)

Комментарий исходника

```
Get all mapped input devices on this platform regardless of their connection state.

@param OutInputDevices	Array of input devices to populate
@return					The number of connected input devices
```

<a id="sym-1172586"></a>

## IPlatformInputDeviceMapper::GetAllConnectedInputDevices

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 62 · prototype

```
int32 IPlatformInputDeviceMapper::GetAllConnectedInputDevices(TArray<FInputDeviceId> & OutInputDevices) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170417)

Комментарий исходника

```
Gather all currently connected input devices

@param OutInputDevices	Array of input devices to populate
@return					The number of connected input devices
```

<a id="sym-1172587"></a>

## IPlatformInputDeviceMapper::GetAllConnectedInputDevicesForUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 71 · prototype

```
int32 IPlatformInputDeviceMapper::GetAllConnectedInputDevicesForUser(const FPlatformUserId UserId,TArray<FInputDeviceId> & OutInputDevices) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170418)

Комментарий исходника

```
Gather all currently connected input devices for specific user

@param UserId				The Platform User to gather the input devices of.
@param OutInputDevices		Array of input device ID's that will be populated with the mapped devices.
@return						The number of mapped devices, INDEX_NONE if the user was not found.
```

<a id="sym-1172588"></a>

## IPlatformInputDeviceMapper::GetAllActiveUsers

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 79 · prototype

```
int32 IPlatformInputDeviceMapper::GetAllActiveUsers(TArray<FPlatformUserId> & OutUsers) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170419)

Комментарий исходника

```
Get all currently active platform ids, anyone who has a mapped input device

@param OutUsers		Array that will be populated with the platform users.
@return				The number of active platform users
```

<a id="sym-1172589"></a>

## IPlatformInputDeviceMapper::GetFirstPlatformUserWithNoInputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 88 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::GetFirstPlatformUserWithNoInputDevice() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170420)

Комментарий исходника

```
Finds the first FPlatformUserId which was already allocated with no input devices.

Returns PLATFORMUSERID_NONE if every current platform user has a valid input device mapped to it.

Will not return the Unpaired platform user.
```

<a id="sym-1172590"></a>

## IPlatformInputDeviceMapper::GetUserForUnpairedInputDevices

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 94 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::GetUserForUnpairedInputDevices() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172591"></a>

## IPlatformInputDeviceMapper::IsUnpairedUserId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 97 · prototype

```
bool IPlatformInputDeviceMapper::IsUnpairedUserId(const FPlatformUserId PlatformId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170421)

Комментарий исходника

```
Returns true if the given Platform User Id is the user for unpaired input devices on this platform.
```

<a id="sym-1172592"></a>

## IPlatformInputDeviceMapper::IsInputDeviceMappedToUnpairedUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 100 · prototype

```
bool IPlatformInputDeviceMapper::IsInputDeviceMappedToUnpairedUser(const FInputDeviceId InputDevice) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170422)

Комментарий исходника

```
Returns true if the given input device is mapped to the unpaired platform user id.
```

<a id="sym-1172593"></a>

## IPlatformInputDeviceMapper::GetPrimaryPlatformUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 108 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::GetPrimaryPlatformUser() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172594"></a>

## IPlatformInputDeviceMapper::GetDefaultInputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 111 · prototype

```
FInputDeviceId IPlatformInputDeviceMapper::GetDefaultInputDevice() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172595"></a>

## IPlatformInputDeviceMapper::GetPlatformUserForNewlyConnectedDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 122 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::GetPlatformUserForNewlyConnectedDevice(const int32 InUserId=-1)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170423)

Комментарий исходника

```
Returns the platform user id that a newly connected device should be mapped to.

If "ShouldCreateUniqueUserForEachDevice" is true, then a new platform user id will be allocated for this device.
Otherwise, this will return the primary platform user.

@param InUserId		An optional user index which can be passed in. If this is not -1, and IsUsingControllerIdAsUserId is true,
					then the platform user id for that user will be returned.
```

<a id="sym-1172596"></a>

## IPlatformInputDeviceMapper::GetUserForInputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 125 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::GetUserForInputDevice(FInputDeviceId DeviceId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170424)

Комментарий исходника

```
Returns the platform user attached to this input device, or PLATFORMUSERID_NONE if invalid
```

<a id="sym-1172597"></a>

## IPlatformInputDeviceMapper::GetPrimaryInputDeviceForUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 128 · prototype

```
FInputDeviceId IPlatformInputDeviceMapper::GetPrimaryInputDeviceForUser(FPlatformUserId UserId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170425)

Комментарий исходника

```
Returns the primary input device used by a specific player, or INPUTDEVICEID_NONE if invalid
```

<a id="sym-1172598"></a>

## IPlatformInputDeviceMapper::Internal_SetInputDeviceConnectionState

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 139 · prototype

```
bool IPlatformInputDeviceMapper::Internal_SetInputDeviceConnectionState(FInputDeviceId DeviceId,EInputDeviceConnectionState NewState)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170426)

Комментарий исходника

```
Set the connection state of a given Input Device to something new. This will
broadcast the OnInputDeviceConnectionChange delegate.
This should be called by the platform's implementation.

@param DeviceId		The device id that has had a connection change
@param NewState		The new connection state of the given device
@return				True if the connection state was set successfully
```

<a id="sym-1172599"></a>

## IPlatformInputDeviceMapper::GetInputDeviceConnectionState

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 147 · prototype

```
EInputDeviceConnectionState IPlatformInputDeviceMapper::GetInputDeviceConnectionState(const FInputDeviceId DeviceId) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170427)

Комментарий исходника

```
Gets the connection state of the given input device.

@param DeviceId		The device to get the connection state of
@return				The connection state of the given device. EInputDeviceConnectionState::Unknown if the device is not mapped
```

<a id="sym-1172600"></a>

## IPlatformInputDeviceMapper::Internal_MapInputDeviceToUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 158 · prototype

```
bool IPlatformInputDeviceMapper::Internal_MapInputDeviceToUser(FInputDeviceId DeviceId,FPlatformUserId UserId,EInputDeviceConnectionState ConnectionState)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170428)

Комментарий исходника

```
Maps the given Input Device to the given userID. This will broadcast the OnInputDeviceConnectionChange delegate.
This should be called by the platform's implementation.

@param DeviceId			The device id to map
@param UserId			The Platform User that owns the given device
@param ConnectionState	The connection state of the device
@return					True if the input device was successfully mapped
```

<a id="sym-1172601"></a>

## IPlatformInputDeviceMapper::Internal_ChangeInputDeviceUserMapping

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 171 · prototype

```
bool IPlatformInputDeviceMapper::Internal_ChangeInputDeviceUserMapping(FInputDeviceId DeviceId,FPlatformUserId NewUserId,FPlatformUserId OldUserId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170429)

Комментарий исходника

```
Change the user mapping of the given input device from an old user to a new one.
This will broadcast the OnInputDevicePairingChange delegate.
Use this when you know that an input device is already mapped, but it has changed platform users
This should be called by the platform's implementation.

@param DeviceId		The input device to change the owner on
@param NewUserId		The new platform user that this input device should be mapped to
@param OldUserId		The old platform user that this input device is currently mapped to
@return				True if the device was successfully remapped
```

<a id="sym-1172602"></a>

## IPlatformInputDeviceMapper::GetMaxPlatformUserCount

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 178 · prototype

```
int32 IPlatformInputDeviceMapper::GetMaxPlatformUserCount() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170431)

Комментарий исходника

```
Returns the max allowed number of platform users this platform can have.

By default, this will return the value specified in the input settings ini file
```

<a id="sym-1172603"></a>

## IPlatformInputDeviceMapper::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 194 · prototype

```
IPlatformInputDeviceMapper::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnInputDeviceHardwareInfoAvailable,EInputDeviceConnectionState,FPlatformUserId,FInputDeviceId)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputDeviceHardwareInfoAvailable,EInputDeviceConnectionState,FPlatformUserId,FInputDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1172604"></a>

## IPlatformInputDeviceMapper::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 203 · prototype

```
IPlatformInputDeviceMapper::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnUserInputDeviceConnectionChange,EInputDeviceConnectionState,FPlatformUserId,FInputDeviceId)
```

Явное объявление · строки 203–203

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserInputDeviceConnectionChange,EInputDeviceConnectionState,FPlatformUserId,FInputDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1172605"></a>

## IPlatformInputDeviceMapper::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 212 · prototype

```
IPlatformInputDeviceMapper::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnUserInputDevicePairingChange,FInputDeviceId,FPlatformUserId,FPlatformUserId)
```

Явное объявление · строки 212–212

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserInputDevicePairingChange,FInputDeviceId,FPlatformUserId,FPlatformUserId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1172606"></a>

## IPlatformInputDeviceMapper::GetOnInputDeviceHardwareInfoAvailable

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 214 · function

```
FOnInputDeviceHardwareInfoAvailable & IPlatformInputDeviceMapper::GetOnInputDeviceHardwareInfoAvailable() const
```

Границы Ctags · строки 214–214

```
214 Возвращает OnInputDeviceHardwareInfoAvailable
```

<a id="sym-1172607"></a>

## IPlatformInputDeviceMapper::GetOnInputDeviceConnectionChange

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 215 · function

```
FOnUserInputDeviceConnectionChange & IPlatformInputDeviceMapper::GetOnInputDeviceConnectionChange() const
```

Границы Ctags · строки 215–215

```
215 Возвращает OnInputDeviceConnectionChange
```

<a id="sym-1172608"></a>

## IPlatformInputDeviceMapper::GetOnInputDevicePairingChange

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 216 · function

```
FOnUserInputDevicePairingChange & IPlatformInputDeviceMapper::GetOnInputDevicePairingChange() const
```

Границы Ctags · строки 216–216

```
216 Возвращает OnInputDevicePairingChange
```

<a id="sym-1172609"></a>

## IPlatformInputDeviceMapper::HandleInputDevicePolicyChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 223 · prototype

```
void IPlatformInputDeviceMapper::HandleInputDevicePolicyChanged(const EInputDeviceMappingPolicy NewPolicy)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170430)

Комментарий исходника

```
Remaps the currently connected input devices based on the new given policy. This property can only be changed
at editor time and should not be used at runtime.
```

<a id="sym-1172610"></a>

## IPlatformInputDeviceMapper::RemapUserAndDeviceToControllerId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 239 · prototype

```
bool IPlatformInputDeviceMapper::RemapUserAndDeviceToControllerId(FPlatformUserId UserId,int32 & OutControllerId,FInputDeviceId OptionalDeviceId=INPUTDEVICEID_NONE)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172611"></a>

## IPlatformInputDeviceMapper::GetUserIndexForPlatformUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 248 · prototype

```
int32 IPlatformInputDeviceMapper::GetUserIndexForPlatformUser(FPlatformUserId UserId)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172612"></a>

## IPlatformInputDeviceMapper::RemapControllerIdToPlatformUserAndDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 263 · prototype

```
bool IPlatformInputDeviceMapper::RemapControllerIdToPlatformUserAndDevice(int32 ControllerId,FPlatformUserId & InOutUserId,FInputDeviceId & OutInputDeviceId)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172613"></a>

## IPlatformInputDeviceMapper::GetPlatformUserForUserIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 272 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::GetPlatformUserForUserIndex(int32 LocalUserIndex)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172614"></a>

## IPlatformInputDeviceMapper::AllocateNewUserId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 275 · prototype

```
FPlatformUserId IPlatformInputDeviceMapper::AllocateNewUserId()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172615"></a>

## IPlatformInputDeviceMapper::AllocateNewInputDeviceId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 278 · prototype

```
FInputDeviceId IPlatformInputDeviceMapper::AllocateNewInputDeviceId()
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172616"></a>

## IPlatformInputDeviceMapper::GetCurrentDeviceMappingPolicy

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 280 · prototype

```
const EInputDeviceMappingPolicy IPlatformInputDeviceMapper::GetCurrentDeviceMappingPolicy() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170435)

<a id="sym-1172617"></a>

## IPlatformInputDeviceMapper::BindCoreDelegates

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 287 · prototype

```
void IPlatformInputDeviceMapper::BindCoreDelegates()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170432)

Комментарий исходника

```
Binds to any core delegates that the platform may broadcast. By default it is only the OnUserLoginChangedEvent delegate. 
Called during the constructor of this device mapper.
```

<a id="sym-1172618"></a>

## IPlatformInputDeviceMapper::UnbindCoreDelegates

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 293 · prototype

```
void IPlatformInputDeviceMapper::UnbindCoreDelegates()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170433)

Комментарий исходника

```
Unbind from any delegates that have been hooked into.
Called during the destructor of this device mapper.
```

<a id="sym-1172619"></a>

## IPlatformInputDeviceMapper::OnUserLoginChangedEvent

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 296 · prototype

```
void IPlatformInputDeviceMapper::OnUserLoginChangedEvent(bool bLoggedIn,int32 UserId,int32 UserIndex)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172620"></a>

## IPlatformInputDeviceMapper::IsUsingControllerIdAsUserId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 302 · prototype

```
bool IPlatformInputDeviceMapper::IsUsingControllerIdAsUserId() const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172621"></a>

## IPlatformInputDeviceMapper::ShouldCreateUniqueUserForEachDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 309 · prototype

```
bool IPlatformInputDeviceMapper::ShouldCreateUniqueUserForEachDevice() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170434)

Комментарий исходника

```
If true, then when we remap the platform's raw int32 ControllerId to its FInputDeviceId
and owning FPlatformUserId we should create a new platform user id if this controller id is
not already mapped.
```

<a id="sym-1172622"></a>

## IPlatformInputDeviceMapper::ShouldBroadcastLegacyDelegates

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 317 · prototype

```
bool IPlatformInputDeviceMapper::ShouldBroadcastLegacyDelegates() const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172623"></a>

## FGenericPlatformInputDeviceMapper::FGenericPlatformInputDeviceMapper

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 352 · prototype

```
FGenericPlatformInputDeviceMapper::FGenericPlatformInputDeviceMapper(const bool InbUsingControllerIdAsUserId,const bool InbShouldBroadcastLegacyDelegates)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170436)

<a id="sym-1172624"></a>

## FGenericPlatformInputDeviceMapper::GetUserForUnpairedInputDevices

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 355 · prototype

```
FPlatformUserId FGenericPlatformInputDeviceMapper::GetUserForUnpairedInputDevices() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170437)

Комментарий исходника

```
This is unsupported by default and will return PLATFORMUSERID_NONE on the generic platform
```

<a id="sym-1172625"></a>

## FGenericPlatformInputDeviceMapper::GetPrimaryPlatformUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 356 · prototype

```
FPlatformUserId FGenericPlatformInputDeviceMapper::GetPrimaryPlatformUser() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170438)

<a id="sym-1172626"></a>

## FGenericPlatformInputDeviceMapper::GetDefaultInputDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 357 · prototype

```
FInputDeviceId FGenericPlatformInputDeviceMapper::GetDefaultInputDevice() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170439)

<a id="sym-1172627"></a>

## FGenericPlatformInputDeviceMapper::RemapControllerIdToPlatformUserAndDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 359 · prototype

```
bool FGenericPlatformInputDeviceMapper::RemapControllerIdToPlatformUserAndDevice(int32 ControllerId,FPlatformUserId & InOutUserId,FInputDeviceId & OutInputDeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170440)

<a id="sym-1172628"></a>

## FGenericPlatformInputDeviceMapper::GetPlatformUserForUserIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 360 · prototype

```
FPlatformUserId FGenericPlatformInputDeviceMapper::GetPlatformUserForUserIndex(int32 LocalUserIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170441)

<a id="sym-1172629"></a>

## FGenericPlatformInputDeviceMapper::RemapUserAndDeviceToControllerId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 361 · prototype

```
bool FGenericPlatformInputDeviceMapper::RemapUserAndDeviceToControllerId(FPlatformUserId UserId,int32 & OutControllerId,FInputDeviceId OptionalDeviceId=INPUTDEVICEID_NONE)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170442)

<a id="sym-1172630"></a>

## FGenericPlatformInputDeviceMapper::GetUserIndexForPlatformUser

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 362 · prototype

```
int32 FGenericPlatformInputDeviceMapper::GetUserIndexForPlatformUser(FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170443)

<a id="sym-1172631"></a>

## FGenericPlatformInputDeviceMapper::IsUsingControllerIdAsUserId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 363 · prototype

```
bool FGenericPlatformInputDeviceMapper::IsUsingControllerIdAsUserId() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170444)

<a id="sym-1172632"></a>

## FGenericPlatformInputDeviceMapper::ShouldBroadcastLegacyDelegates

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 364 · prototype

```
bool FGenericPlatformInputDeviceMapper::ShouldBroadcastLegacyDelegates() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170445)

<a id="sym-1172633"></a>

## FGenericPlatformInputDeviceMapper::AllocateNewUserId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 367 · prototype

```
FPlatformUserId FGenericPlatformInputDeviceMapper::AllocateNewUserId()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170447)

Комментарий исходника

```
Allocates a new user id when a user becomes active, will return none if no more can be created
```

<a id="sym-1172634"></a>

## FGenericPlatformInputDeviceMapper::AllocateNewInputDeviceId

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 370 · prototype

```
FInputDeviceId FGenericPlatformInputDeviceMapper::AllocateNewInputDeviceId()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170448)

Комментарий исходника

```
Returns the next available input device id
```

<a id="sym-1172635"></a>

## FGenericPlatformInputDeviceMapper::OnUserLoginChangedEvent

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformInputDeviceMapper.h, строка 378 · prototype

```
void FGenericPlatformInputDeviceMapper::OnUserLoginChangedEvent(bool bLoggedIn,int32 RawPlatformUserId,int32 UserIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170446)

Комментарий исходника

```
Callback for when FCoreDelegates::OnUserLoginChangedEvent is broadcasted.
If the user has logged out, then remap any input devices that the user had to the "Unpaired" user on this platform (if bUnpairInputDevicesWhenLoggingOut is true)
```

<a id="sym-1172636"></a>

## FGenericPlatformSoftwareCursor::FGenericPlatformSoftwareCursor

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 17 · prototype

```
FGenericPlatformSoftwareCursor::FGenericPlatformSoftwareCursor()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170449)

<a id="sym-1172637"></a>

## FGenericPlatformSoftwareCursor::~FGenericPlatformSoftwareCursor

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 19 · prototype

```
FGenericPlatformSoftwareCursor::~FGenericPlatformSoftwareCursor()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172638"></a>

## FGenericPlatformSoftwareCursor::GetPosition

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 21 · function

```
FVector2D FGenericPlatformSoftwareCursor::GetPosition() const
```

AST · строки 21–24

```
23 Возвращает CurrentPosition
```

<a id="sym-1172639"></a>

## FGenericPlatformSoftwareCursor::SetPosition

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 26 · prototype

```
void FGenericPlatformSoftwareCursor::SetPosition(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170450)

<a id="sym-1172640"></a>

## FGenericPlatformSoftwareCursor::SetType

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 28 · prototype

```
void FGenericPlatformSoftwareCursor::SetType(const EMouseCursor::Type InNewCursor)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170451)

<a id="sym-1172641"></a>

## FGenericPlatformSoftwareCursor::GetType

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 30 · function

```
EMouseCursor::Type FGenericPlatformSoftwareCursor::GetType() const
```

AST · строки 30–33

```
32 Возвращает CurrentType
```

<a id="sym-1172642"></a>

## FGenericPlatformSoftwareCursor::GetSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 35 · prototype

```
void FGenericPlatformSoftwareCursor::GetSize(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170452)

<a id="sym-1172643"></a>

## FGenericPlatformSoftwareCursor::Show

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 37 · prototype

```
void FGenericPlatformSoftwareCursor::Show(bool bInShow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170453)

<a id="sym-1172644"></a>

## FGenericPlatformSoftwareCursor::Lock

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 39 · prototype

```
void FGenericPlatformSoftwareCursor::Lock(const RECT * const Bounds)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170454)

<a id="sym-1172645"></a>

## FGenericPlatformSoftwareCursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 41 · function

```
void FGenericPlatformSoftwareCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1172646"></a>

## FGenericPlatformSoftwareCursor::UpdateCursorClipping

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSoftwareCursor.h, строка 44 · prototype

```
bool FGenericPlatformSoftwareCursor::UpdateCursorClipping(FVector2D & CursorPosition)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170455)

<a id="sym-1172647"></a>

## FGenericPlatformSplash::Show

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 104 · function

```
void FGenericPlatformSplash::Show()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1172648"></a>

## FGenericPlatformSplash::Hide

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 107 · function

```
void FGenericPlatformSplash::Hide()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1172649"></a>

## FGenericPlatformSplash::SetCustomSplashImage

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 114 · prototype

```
void FGenericPlatformSplash::SetCustomSplashImage(const TCHAR * SplashFilename)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170457)

Комментарий исходника

```
Sets a custom splash image to display

@param SplashFilename Full path to the splash image to display
```

<a id="sym-1172650"></a>

## FGenericPlatformSplash::SetProgress

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 122 · function

```
void FGenericPlatformSplash::SetProgress(int ProgressPercent)
```

AST · строки 122–125

```
123 Пустое тело функции.
```

<a id="sym-1172651"></a>

## FGenericPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 134 · prototype

```
void FGenericPlatformSplash::SetSplashText(const SplashTextType::Type InType,const TCHAR * InText)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170458)

Комментарий исходника

```
Sets the text displayed on the splash screen (for startup/loading progress)

@param	InType		Type of text to change
@param	InText		Text to display
```

<a id="sym-1172652"></a>

## FGenericPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 135 · function

```
void FGenericPlatformSplash::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-1172653"></a>

## FGenericPlatformSplash::SetSplashImage

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 140 · function

```
void FGenericPlatformSplash::SetSplashImage(const SplashImageType::Type InType,const TCHAR * InFilename)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1172654"></a>

## FGenericPlatformSplash::RegisterUserSplashText

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 143 · function

```
void FGenericPlatformSplash::RegisterUserSplashText(const SplashTextType::Type InType,const FPlatformRect & InRect,ESplashTextSizeType InSize,ESplashTextBrightnessType InBrightness,ESplashTextFlags Flags=ESplashTextFlags::None)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1172655"></a>

## FGenericPlatformSplash::RegisterUserSplashImage

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 146 · function

```
void FGenericPlatformSplash::RegisterUserSplashImage(const SplashImageType::Type InType,const FIntPoint & InPos,const TCHAR * InFilename)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1172656"></a>

## FGenericPlatformSplash::IsShown

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 151 · function

```
bool FGenericPlatformSplash::IsShown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–154

```
153 Возвращает true
```

<a id="sym-1172657"></a>

## FGenericPlatformSplash::GetSplashPath

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 167 · prototype

```
bool FGenericPlatformSplash::GetSplashPath(const TCHAR * SplashFilename,FString & OutPath,bool & OutIsCustom,bool bAllowCustom=true)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170459)

Комментарий исходника

```
Finds a usable splash pathname for the given filename

@param SplashFilename Name of the desired splash name("Splash")
@param IconFilename Name of the desired icon name("Splash")
@param OutPath String containing the path to the file, if this function returns true
@param OutIconPath String containing the path to the icon, if this function returns true

@return true if a splash screen was found
```

<a id="sym-1172658"></a>

## FGenericPlatformSplash::GetSplashPath

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSplash.h, строка 168 · prototype

```
bool FGenericPlatformSplash::GetSplashPath(const TCHAR * SplashFilename,const TCHAR * IconFilename,FString & OutPath,FString & OutIconPath,bool & OutIsCustom)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170460)

<a id="sym-1172659"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSynthBenchmark,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1172660"></a>

## FTimeSample::FTimeSample

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 16 · function

```
FTimeSample::FTimeSample(float InTotalTime,float InNormalizedTime)
```

AST · строки 16–20

```
17 Инициализирует — : TotalTime(InTotalTime) , NormalizedTime(InNormalizedTime)
19 Пустое тело функции.
```

<a id="sym-1172661"></a>

## FSynthBenchmarkStat::FSynthBenchmarkStat

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 31 · function

```
FSynthBenchmarkStat::FSynthBenchmarkStat()
```

AST · строки 31–39

```
32 Инициализирует — : Desc(0) , MeasuredTotalTime(-1) , MeasuredNormalizedTime(-1) , IndexNormalizedTime(-1) , ValueType(0) , Confidence(0) , Weight(1.f)
39 Пустое тело функции.
```

<a id="sym-1172662"></a>

## FSynthBenchmarkStat::FSynthBenchmarkStat

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 42 · function

```
FSynthBenchmarkStat::FSynthBenchmarkStat(const TCHAR * InDesc,float InIndexNormalizedTime,const TCHAR * InValueType,float InWeight)
```

AST · строки 42–53

```
43 Инициализирует — : Desc(InDesc) , MeasuredTotalTime(-1) , MeasuredNormalizedTime(-1) , IndexNormalizedTime(InIndexNormalizedTime) , ValueType(InValueType) , Confidence(0) , Weight(InWeight)
50 Пустое тело функции.
```

<a id="sym-1172663"></a>

## FSynthBenchmarkStat::ComputePerfIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 56 · function

```
float FSynthBenchmarkStat::ComputePerfIndex() const
```

AST · строки 56–59

```
58 Возвращает 100.0f * IndexNormalizedTime / MeasuredNormalizedTime
```

<a id="sym-1172664"></a>

## FSynthBenchmarkStat::SetMeasuredTime

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 63 · function

```
void FSynthBenchmarkStat::SetMeasuredTime(const FTimeSample & TimeSample,float InConfidence=90)
```

AST · строки 63–69

```
66 Записывает в MeasuredTotalTime значение TimeSample.TotalTime
67 Записывает в MeasuredNormalizedTime значение TimeSample.NormalizedTime
68 Записывает в Confidence значение InConfidence
```

<a id="sym-1172665"></a>

## FSynthBenchmarkStat::GetDesc

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 72 · function

```
const TCHAR * FSynthBenchmarkStat::GetDesc() const
```

AST · строки 72–75

```
74 Возвращает Desc
```

<a id="sym-1172666"></a>

## FSynthBenchmarkStat::GetValueType

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 78 · function

```
const TCHAR * FSynthBenchmarkStat::GetValueType() const
```

AST · строки 78–81

```
80 Возвращает ValueType
```

<a id="sym-1172667"></a>

## FSynthBenchmarkStat::GetNormalizedTime

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 83 · function

```
float FSynthBenchmarkStat::GetNormalizedTime() const
```

AST · строки 83–86

```
85 Возвращает MeasuredNormalizedTime
```

<a id="sym-1172668"></a>

## FSynthBenchmarkStat::GetMeasuredTotalTime

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 88 · function

```
float FSynthBenchmarkStat::GetMeasuredTotalTime() const
```

AST · строки 88–91

```
90 Возвращает MeasuredTotalTime
```

<a id="sym-1172669"></a>

## FSynthBenchmarkStat::GetConfidence

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 94 · function

```
float FSynthBenchmarkStat::GetConfidence() const
```

AST · строки 94–97

```
96 Возвращает Confidence
```

<a id="sym-1172670"></a>

## FSynthBenchmarkStat::GetWeight

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 99 · function

```
float FSynthBenchmarkStat::GetWeight() const
```

AST · строки 99–102

```
101 Возвращает Weight
```

<a id="sym-1172671"></a>

## FSynthBenchmarkResults::ComputeCPUPerfIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 129 · prototype

```
float FSynthBenchmarkResults::ComputeCPUPerfIndex(TArray<float> * OutIndividualResults=nullptr) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170462)

Комментарий исходника

```
100: avg good CPU, <100:slower, >100:faster
```

<a id="sym-1172672"></a>

## FSynthBenchmarkResults::ComputeGPUPerfIndex

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 132 · prototype

```
float FSynthBenchmarkResults::ComputeGPUPerfIndex(TArray<float> * OutIndividualResults=nullptr) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170463)

Комментарий исходника

```
100: avg good GPU, <100:slower, >100:faster
```

<a id="sym-1172673"></a>

## FSynthBenchmarkResults::ComputeTotalGPUTime

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 135 · function

```
float FSynthBenchmarkResults::ComputeTotalGPUTime() const
```

AST · строки 135–144

```
137 Объявляет — float Ret = 0.0f;
138 Цикл — for(uint32 i = 0; i < sizeof(GPUStats) / sizeof(GPUStats[0]); ++i)
140   Обновляет Ret операцией += с GPUStats[i].GetMeasuredTotalTime()
143 Возвращает Ret
```

<a id="sym-1172674"></a>

## FGenericPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericPlatformSurvey.h, строка 237 · function

```
bool FGenericPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–240

```
239 Возвращает false
```

<a id="sym-1172675"></a>

## EWindowMode::ConvertIntToWindowMode

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 29 · function

```
Type EWindowMode::ConvertIntToWindowMode(int32 InWindowMode)
```

AST · строки 29–46

```
31 Объявляет — Type WindowMode = Windowed;
32 Выбор ветви — switch (InWindowMode)
34   Ветка 0
35     Записывает в WindowMode значение Fullscreen
36     Выходит из ближайшего цикла или switch — break;
37   Ветка 1
38     Записывает в WindowMode значение WindowedFullscreen
39     Выходит из ближайшего цикла или switch — break;
40   Ветка 2
41   Ветка default
42     Записывает в WindowMode значение Windowed
43     Выходит из ближайшего цикла или switch — break;
45 Возвращает WindowMode
```

<a id="sym-1172676"></a>

## LexToString

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 49 · function

```
const TCHAR * LexToString(EWindowMode::Type WindowMode)
```

AST · строки 49–59

```
51 Выбор ветви — switch (WindowMode)
53   Ветка EWindowMode::Fullscreen
53     Возвращает TEXT("Fullscreen")
54   Ветка EWindowMode::WindowedFullscreen
54     Возвращает TEXT("WindowedFullscreen")
55   Ветка EWindowMode::Windowed
55     Возвращает TEXT("Windowed")
56   Ветка EWindowMode::NumWindowModes
57   Ветка default
57     Возвращает TEXT("Unknown")
```

<a id="sym-1172677"></a>

## FWindowDrawAttentionParameters::FWindowDrawAttentionParameters

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 81 · prototype

```
FWindowDrawAttentionParameters::FWindowDrawAttentionParameters()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172678"></a>

## FWindowDrawAttentionParameters::FWindowDrawAttentionParameters

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 83 · function

```
FWindowDrawAttentionParameters::FWindowDrawAttentionParameters(EWindowDrawAttentionRequestType InRequestType)
```

AST · строки 83–88

```
86 Инициализирует — : RequestType(InRequestType)
87 Пустое тело функции.
```

<a id="sym-1172679"></a>

## FGenericWindow::FGenericWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 97 · prototype

```
FGenericWindow::FGenericWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170465)

<a id="sym-1172680"></a>

## FGenericWindow::~FGenericWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 99 · prototype

```
FGenericWindow::~FGenericWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170466)

<a id="sym-1172681"></a>

## FGenericWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 102 · prototype

```
void FGenericWindow::ReshapeWindow(int32 X,int32 Y,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170467)

Комментарий исходника

```
Native windows should implement ReshapeWindow by changing the platform-specific window to be located at (X,Y) and be the dimensions Width x Height.
```

<a id="sym-1172682"></a>

## FGenericWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 105 · prototype

```
bool FGenericWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170468)

Комментарий исходника

```
Returns the rectangle of the screen the window is associated with
```

<a id="sym-1172683"></a>

## FGenericWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 108 · prototype

```
void FGenericWindow::MoveWindowTo(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170469)

Комментарий исходника

```
Native windows should implement MoveWindowTo by relocating the platform-specific window to (X,Y).
```

<a id="sym-1172684"></a>

## FGenericWindow::BringToFront

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 111 · prototype

```
void FGenericWindow::BringToFront(bool bForce=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170470)

Комментарий исходника

```
Native windows should implement BringToFront by making this window the top-most window (i.e. focused).
```

<a id="sym-1172685"></a>

## FGenericWindow::HACK_ForceToFront

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 114 · prototype

```
void FGenericWindow::HACK_ForceToFront()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170471)

Комментарий исходника

```
@hack Force a window to front even if a different application is in front.
```

<a id="sym-1172686"></a>

## FGenericWindow::Destroy

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 117 · prototype

```
void FGenericWindow::Destroy()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170472)

Комментарий исходника

```
Native windows should implement this function by asking the OS to destroy OS-specific resource associated with the window (e.g. Win32 window handle)
```

<a id="sym-1172687"></a>

## FGenericWindow::Minimize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 120 · prototype

```
void FGenericWindow::Minimize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170473)

Комментарий исходника

```
Native window should implement this function by performing the equivalent of the Win32 minimize-to-taskbar operation
```

<a id="sym-1172688"></a>

## FGenericWindow::Maximize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 123 · prototype

```
void FGenericWindow::Maximize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170474)

Комментарий исходника

```
Native window should implement this function by performing the equivalent of the Win32 maximize operation
```

<a id="sym-1172689"></a>

## FGenericWindow::Restore

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 126 · prototype

```
void FGenericWindow::Restore()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170475)

Комментарий исходника

```
Native window should implement this function by performing the equivalent of the Win32 restore operation
```

<a id="sym-1172690"></a>

## FGenericWindow::Show

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 129 · prototype

```
void FGenericWindow::Show()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170476)

Комментарий исходника

```
Native window should make itself visible
```

<a id="sym-1172691"></a>

## FGenericWindow::Hide

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 132 · prototype

```
void FGenericWindow::Hide()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170477)

Комментарий исходника

```
Native window should hide itself
```

<a id="sym-1172692"></a>

## FGenericWindow::SetWindowMode

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 135 · prototype

```
void FGenericWindow::SetWindowMode(EWindowMode::Type InNewWindowMode)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170478)

Комментарий исходника

```
Toggle native window between fullscreen and normal mode
```

<a id="sym-1172693"></a>

## FGenericWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 138 · prototype

```
EWindowMode::Type FGenericWindow::GetWindowMode() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170479)

Комментарий исходника

```
@return true if the native window is currently in fullscreen mode, false otherwise
```

<a id="sym-1172694"></a>

## FGenericWindow::IsMaximized

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 141 · prototype

```
bool FGenericWindow::IsMaximized() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170480)

Комментарий исходника

```
@return true if the native window is maximized, false otherwise
```

<a id="sym-1172695"></a>

## FGenericWindow::IsMinimized

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 144 · prototype

```
bool FGenericWindow::IsMinimized() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170481)

Комментарий исходника

```
@return true if the native window is minimized, false otherwise
```

<a id="sym-1172696"></a>

## FGenericWindow::IsVisible

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 147 · prototype

```
bool FGenericWindow::IsVisible() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170482)

Комментарий исходника

```
@return true if the native window is visible, false otherwise
```

<a id="sym-1172697"></a>

## FGenericWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 155 · prototype

```
bool FGenericWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170483)

Комментарий исходника

```
Populates the size and location of the window when it is restored.
If the function fails, false is returned and X,Y,Width,Height will be undefined.

@return true when the size and location and successfully retrieved; false otherwise.
```

<a id="sym-1172698"></a>

## FGenericWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 161 · prototype

```
void FGenericWindow::SetWindowFocus()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170484)

Комментарий исходника

```
Native windows should implement SetWindowFocus to let the OS know that a window has taken focus.  
Slate handles focus on a per widget basis internally but the OS still needs to know what window has focus for proper message routing
```

<a id="sym-1172699"></a>

## FGenericWindow::SetOpacity

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 168 · prototype

```
void FGenericWindow::SetOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170485)

Комментарий исходника

```
Sets the opacity of this window

@param	InOpacity	The new window opacity represented as a floating point scalar
```

<a id="sym-1172700"></a>

## FGenericWindow::Enable

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 175 · prototype

```
void FGenericWindow::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170486)

Комментарий исходника

```
Enables or disables the window.  If disabled the window receives no input

@param bEnable	true to enable the window, false to disable it.
```

<a id="sym-1172701"></a>

## FGenericWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 178 · prototype

```
bool FGenericWindow::IsPointInWindow(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170487)

Комментарий исходника

```
@return true if native window exists underneath the coordinates
```

<a id="sym-1172702"></a>

## FGenericWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 181 · prototype

```
int32 FGenericWindow::GetWindowBorderSize() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170488)

Комментарий исходника

```
Gets OS specific window border size. This is necessary because Win32 does not give control over this size.
```

<a id="sym-1172703"></a>

## FGenericWindow::GetWindowTitleBarSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 184 · prototype

```
int32 FGenericWindow::GetWindowTitleBarSize() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170489)

Комментарий исходника

```
Gets OS specific window title bar size
```

<a id="sym-1172704"></a>

## FGenericWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 187 · prototype

```
void * FGenericWindow::GetOSWindowHandle() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170490)

Комментарий исходника

```
Gets the OS Window handle in the form of a void pointer for other API's
```

<a id="sym-1172705"></a>

## FGenericWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 190 · prototype

```
bool FGenericWindow::IsForegroundWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170491)

Комментарий исходника

```
@return true if the window is in the foreground
```

<a id="sym-1172706"></a>

## FGenericWindow::SupportsDynamicCursorLock

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 193 · prototype

```
bool FGenericWindow::SupportsDynamicCursorLock() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170492)

Комментарий исходника

```
@return true if the window supports dynamic cursor locking
```

<a id="sym-1172707"></a>

## FGenericWindow::IsFullscreenSupported

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 196 · prototype

```
bool FGenericWindow::IsFullscreenSupported() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170493)

Комментарий исходника

```
@return true if the window supports fullscreen
```

<a id="sym-1172708"></a>

## FGenericWindow::SetText

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 203 · prototype

```
void FGenericWindow::SetText(const TCHAR * const Text)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170494)

Комментарий исходника

```
Sets the window text - usually the title but can also be text content for things like controls

@param Text	The window's title or content text
```

<a id="sym-1172709"></a>

## FGenericWindow::GetDefinition

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 206 · prototype

```
const FGenericWindowDefinition & FGenericWindow::GetDefinition() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170495)

Комментарий исходника

```
@return	The definition describing properties of the window
```

<a id="sym-1172710"></a>

## FGenericWindow::IsDefinitionValid

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 209 · prototype

```
bool FGenericWindow::IsDefinitionValid() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170496)

Комментарий исходника

```
@return	Returns true if the window definition is valid
```

<a id="sym-1172711"></a>

## FGenericWindow::AdjustCachedSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 212 · prototype

```
void FGenericWindow::AdjustCachedSize(FVector2D & Size) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170497)

Комментарий исходника

```
@return	Gives the native window a chance to adjust our stored window size before we cache it off
```

<a id="sym-1172712"></a>

## FGenericWindow::GetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 218 · prototype

```
float FGenericWindow::GetDPIScaleFactor() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170498)

Комментарий исходника

```
@return ratio of pixels to SlateUnits in this window.
E.g. DPIScale of 2.0 means there is a 2x2 pixel square for every 1x1 SlateUnit.
```

<a id="sym-1172713"></a>

## FGenericWindow::SetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 221 · prototype

```
void FGenericWindow::SetDPIScaleFactor(const float Factor)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170499)

Комментарий исходника

```
sets a new DPI scale factor
```

<a id="sym-1172714"></a>

## FGenericWindow::IsManualManageDPIChanges

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 224 · prototype

```
bool FGenericWindow::IsManualManageDPIChanges() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170500)

Комментарий исходника

```
determines whether or not this window does its own DPI management
```

<a id="sym-1172715"></a>

## FGenericWindow::SetManualManageDPIChanges

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 227 · prototype

```
void FGenericWindow::SetManualManageDPIChanges(const bool bAutoHandle)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170501)

Комментарий исходника

```
call with a true argument if this window need to do its custom size management in response to DPI variations
```

<a id="sym-1172716"></a>

## FGenericWindow::DrawAttention

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 237 · prototype

```
void FGenericWindow::DrawAttention(const FWindowDrawAttentionParameters & Parameters)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170502)

Комментарий исходника

```
Attempts to draw the user's attention to this window in whatever way is
appropriate for the platform if this window is not the current active
window.

@param Parameters The parameters for drawing attention. Depending on
       the platform, not all parameters may be supported.
```

<a id="sym-1172717"></a>

## FGenericWindow::SetNativeWindowButtonsVisibility

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 240 · prototype

```
void FGenericWindow::SetNativeWindowButtonsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170503)

Комментарий исходника

```
Shows or hides native window buttons on platforms that use them
```

<a id="sym-1172718"></a>

## FGenericWindow::IsRenderingOffScreen

Source/Runtime/ApplicationCore/Public/GenericPlatform/GenericWindow.h, строка 243 · prototype

```
bool FGenericWindow::IsRenderingOffScreen() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170504)

Комментарий исходника

```
Returns true if this window will not be used for presenting rendered frames to a display.
```

<a id="sym-1172719"></a>

## StaticEnum

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 71 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172720"></a>

## ICursor::~ICursor

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 77 · prototype

```
ICursor::~ICursor()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172721"></a>

## ICursor::CreateCursorFromFile

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 80 · function

```
void * ICursor::CreateCursorFromFile(const FString & InPathToCursorWithoutExtension,FVector2D HotSpot)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-1172722"></a>

## ICursor::IsCreateCursorFromRGBABufferSupported

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 83 · function

```
bool ICursor::IsCreateCursorFromRGBABufferSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1172723"></a>

## ICursor::CreateCursorFromRGBABuffer

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 86 · function

```
void * ICursor::CreateCursorFromRGBABuffer(const FColor * Pixels,int32 Width,int32 Height,FVector2D InHotSpot)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 86–86

```
86 Возвращает nullptr
```

<a id="sym-1172724"></a>

## ICursor::GetPosition

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 89 · prototype

```
FVector2D ICursor::GetPosition() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172725"></a>

## ICursor::SetPosition

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 92 · prototype

```
void ICursor::SetPosition(const int32 X,const int32 Y)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172726"></a>

## ICursor::SetType

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 95 · prototype

```
void ICursor::SetType(const EMouseCursor::Type InNewCursor)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172727"></a>

## ICursor::GetType

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 98 · prototype

```
EMouseCursor::Type ICursor::GetType() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172728"></a>

## ICursor::GetSize

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 101 · prototype

```
void ICursor::GetSize(int32 & Width,int32 & Height) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172729"></a>

## ICursor::Show

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 108 · prototype

```
void ICursor::Show(bool bShow)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172730"></a>

## ICursor::Tick

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 113 · function

```
void ICursor::Tick()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1172731"></a>

## ICursor::Lock

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 120 · prototype

```
void ICursor::Lock(const RECT * const Bounds)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172732"></a>

## ICursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/GenericPlatform/ICursor.h, строка 125 · prototype

```
void ICursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172733"></a>

## IForceFeedbackSystem::~IForceFeedbackSystem

Source/Runtime/ApplicationCore/Public/GenericPlatform/IForceFeedbackSystem.h, строка 28 · prototype

```
IForceFeedbackSystem::~IForceFeedbackSystem()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172734"></a>

## FForceFeedbackValues::FForceFeedbackValues

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 33 · function

```
FForceFeedbackValues::FForceFeedbackValues()
```

AST · строки 33–38

```
34 Инициализирует — : LeftLarge(0.f) , LeftSmall(0.f) , RightLarge(0.f) , RightSmall(0.f)
38 Пустое тело функции.
```

<a id="sym-1172735"></a>

## FHapticFeedbackBuffer::FHapticFeedbackBuffer

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 53 · function

```
FHapticFeedbackBuffer::FHapticFeedbackBuffer()
```

AST · строки 53–62

```
54 Инициализирует — : CurrentPtr(0) , BufferLength(0) , SamplesSent(0) , bFinishedPlaying(false) , SamplingRate(0) , bUseStereo(false) , CurrentSampleIndex{}
61 Пустое тело функции.
```

<a id="sym-1172736"></a>

## FHapticFeedbackBuffer::NeedsUpdate

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 64 · function

```
bool FHapticFeedbackBuffer::NeedsUpdate() const
```

Возвращает результат применения оператора ! к bFinishedPlaying.

AST · строки 64–67

```
66 Возвращает !bFinishedPlaying
```

<a id="sym-1172737"></a>

## FHapticFeedbackValues::FHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 77 · function

```
FHapticFeedbackValues::FHapticFeedbackValues()
```

AST · строки 77–82

```
78 Инициализирует — : Frequency(0.f) , Amplitude(0.f) , HapticBuffer(NULL)
81 Пустое тело функции.
```

<a id="sym-1172738"></a>

## FHapticFeedbackValues::FHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 84 · function

```
FHapticFeedbackValues::FHapticFeedbackValues(const float InFrequency,const float InAmplitude)
```

AST · строки 84–90

```
87 Записывает в Frequency значение (InFrequency < 0.f) ? 0.f : ((InFrequency > 1.f) ? 1.f : InFrequency)
88 Записывает в Amplitude значение (InAmplitude < 0.f) ? 0.f : ((InAmplitude > 1.f) ? 1.f : InAmplitude)
89 Записывает в HapticBuffer значение NULL
```

<a id="sym-1172739"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 105 · prototype

```
ENUM_CLASS_FLAGS(EInputDeviceTriggerMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1172740"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 122 · prototype

```
ENUM_CLASS_FLAGS(EInputDeviceAnalogStickMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1172741"></a>

## FInputDeviceProperty::FInputDeviceProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 130 · function

```
FInputDeviceProperty::FInputDeviceProperty(FName InName)
```

AST · строки 130–132

```
131 Инициализирует — : Name(InName)
132 Пустое тело функции.
```

<a id="sym-1172742"></a>

## FInputDeviceGyroAutoCalibrationProperty::FInputDeviceGyroAutoCalibrationProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 140 · function

```
FInputDeviceGyroAutoCalibrationProperty::FInputDeviceGyroAutoCalibrationProperty()
```

AST · строки 140–142

```
141 Инициализирует — : FInputDeviceProperty(PropertyName())
142 Пустое тело функции.
```

<a id="sym-1172743"></a>

## FInputDeviceGyroAutoCalibrationProperty::FInputDeviceGyroAutoCalibrationProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 144 · function

```
FInputDeviceGyroAutoCalibrationProperty::FInputDeviceGyroAutoCalibrationProperty(bool bInEnable)
```

AST · строки 144–147

```
145 Инициализирует — : FInputDeviceProperty(PropertyName()) , bEnable(bInEnable)
147 Пустое тело функции.
```

<a id="sym-1172744"></a>

## FInputDeviceGyroAutoCalibrationProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 149 · function

```
FName FInputDeviceGyroAutoCalibrationProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceGyroAutoCalibration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает FName("InputDeviceGyroAutoCalibration")
```

<a id="sym-1172745"></a>

## FInputDeviceLightColorProperty::FInputDeviceLightColorProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 158 · function

```
FInputDeviceLightColorProperty::FInputDeviceLightColorProperty()
```

AST · строки 158–160

```
159 Инициализирует — : FInputDeviceProperty(PropertyName())
160 Пустое тело функции.
```

<a id="sym-1172746"></a>

## FInputDeviceLightColorProperty::FInputDeviceLightColorProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 162 · function

```
FInputDeviceLightColorProperty::FInputDeviceLightColorProperty(bool bInEnable,FColor InColor)
```

AST · строки 162–166

```
163 Инициализирует — : FInputDeviceProperty(PropertyName()) , bEnable(bInEnable) , Color(InColor)
166 Пустое тело функции.
```

<a id="sym-1172747"></a>

## FInputDeviceLightColorProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 168 · function

```
FName FInputDeviceLightColorProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceLightColor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает FName("InputDeviceLightColor")
```

<a id="sym-1172748"></a>

## FInputDeviceTriggerProperty::FInputDeviceTriggerProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 180 · function

```
FInputDeviceTriggerProperty::FInputDeviceTriggerProperty(FName InName)
```

AST · строки 180–182

```
181 Инициализирует — : FInputDeviceProperty(InName)
182 Пустое тело функции.
```

<a id="sym-1172749"></a>

## FInputDeviceTriggerResetProperty::FInputDeviceTriggerResetProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 191 · function

```
FInputDeviceTriggerResetProperty::FInputDeviceTriggerResetProperty()
```

AST · строки 191–195

```
192 Инициализирует — : FInputDeviceTriggerProperty(PropertyName())
194 Записывает в AffectedTriggers значение EInputDeviceTriggerMask::All
```

<a id="sym-1172750"></a>

## FInputDeviceTriggerResetProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 197 · function

```
FName FInputDeviceTriggerResetProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceTriggerResetProperty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает FName("InputDeviceTriggerResetProperty")
```

<a id="sym-1172751"></a>

## FInputDeviceTriggerFeedbackProperty::FInputDeviceTriggerFeedbackProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 203 · function

```
FInputDeviceTriggerFeedbackProperty::FInputDeviceTriggerFeedbackProperty()
```

AST · строки 203–205

```
204 Инициализирует — : FInputDeviceTriggerProperty(PropertyName())
205 Пустое тело функции.
```

<a id="sym-1172752"></a>

## FInputDeviceTriggerFeedbackProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 207 · function

```
FName FInputDeviceTriggerFeedbackProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceTriggerFeedback". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает FName("InputDeviceTriggerFeedback")
```

<a id="sym-1172753"></a>

## FInputDeviceTriggerResistanceProperty::FInputDeviceTriggerResistanceProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 217 · function

```
FInputDeviceTriggerResistanceProperty::FInputDeviceTriggerResistanceProperty()
```

AST · строки 217–219

```
218 Инициализирует — : FInputDeviceTriggerProperty(PropertyName())
219 Пустое тело функции.
```

<a id="sym-1172754"></a>

## FInputDeviceTriggerResistanceProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 221 · function

```
FName FInputDeviceTriggerResistanceProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceTriggerResistance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает FName("InputDeviceTriggerResistance")
```

<a id="sym-1172755"></a>

## FInputDeviceTriggerVibrationProperty::FInputDeviceTriggerVibrationProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 239 · function

```
FInputDeviceTriggerVibrationProperty::FInputDeviceTriggerVibrationProperty()
```

AST · строки 239–241

```
240 Инициализирует — : FInputDeviceTriggerProperty(PropertyName())
241 Пустое тело функции.
```

<a id="sym-1172756"></a>

## FInputDeviceTriggerVibrationProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 243 · function

```
FName FInputDeviceTriggerVibrationProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceTriggerVibration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает FName("InputDeviceTriggerVibration")
```

<a id="sym-1172757"></a>

## FInputDeviceAnalogStickProperty::FInputDeviceAnalogStickProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 255 · function

```
FInputDeviceAnalogStickProperty::FInputDeviceAnalogStickProperty(FName InName)
```

AST · строки 255–257

```
256 Инициализирует — : FInputDeviceProperty(InName)
257 Пустое тело функции.
```

<a id="sym-1172758"></a>

## FInputDeviceAnalogStickProperty::FInputDeviceAnalogStickProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 259 · function

```
FInputDeviceAnalogStickProperty::FInputDeviceAnalogStickProperty(FName InName,EInputDeviceAnalogStickMask InAffectedStick)
```

AST · строки 259–262

```
260 Инициализирует — : FInputDeviceProperty(InName) , AffectedStick(InAffectedStick)
262 Пустое тело функции.
```

<a id="sym-1172759"></a>

## FInputDeviceAnalogStickDeadZoneProperty::FInputDeviceAnalogStickDeadZoneProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 276 · function

```
FInputDeviceAnalogStickDeadZoneProperty::FInputDeviceAnalogStickDeadZoneProperty()
```

AST · строки 276–278

```
277 Инициализирует — : FInputDeviceAnalogStickProperty(PropertyName())
278 Пустое тело функции.
```

<a id="sym-1172760"></a>

## FInputDeviceAnalogStickDeadZoneProperty::FInputDeviceAnalogStickDeadZoneProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 280 · function

```
FInputDeviceAnalogStickDeadZoneProperty::FInputDeviceAnalogStickDeadZoneProperty(EInputDeviceAnalogStickMask InAffectedStick,float InDeadZone)
```

AST · строки 280–283

```
281 Инициализирует — : FInputDeviceAnalogStickProperty(PropertyName(), InAffectedStick) , DeadZone(InDeadZone)
283 Пустое тело функции.
```

<a id="sym-1172761"></a>

## FInputDeviceAnalogStickDeadZoneProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 285 · function

```
FName FInputDeviceAnalogStickDeadZoneProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceAnalogStickDeadZone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает FName("InputDeviceAnalogStickDeadZone")
```

<a id="sym-1172762"></a>

## FInputDeviceTriggerDynamicReleaseDeadZoneProperty::FInputDeviceTriggerDynamicReleaseDeadZoneProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 298 · function

```
FInputDeviceTriggerDynamicReleaseDeadZoneProperty::FInputDeviceTriggerDynamicReleaseDeadZoneProperty()
```

AST · строки 298–300

```
299 Инициализирует — : FInputDeviceTriggerProperty(PropertyName())
300 Пустое тело функции.
```

<a id="sym-1172763"></a>

## FInputDeviceTriggerDynamicReleaseDeadZoneProperty::FInputDeviceTriggerDynamicReleaseDeadZoneProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 302 · function

```
FInputDeviceTriggerDynamicReleaseDeadZoneProperty::FInputDeviceTriggerDynamicReleaseDeadZoneProperty(EInputDeviceTriggerMask InAffectedTriggers,float InDeadZone)
```

AST · строки 302–307

```
303 Инициализирует — : FInputDeviceTriggerProperty(PropertyName()) , DeadZone(InDeadZone)
306 Записывает в AffectedTriggers значение InAffectedTriggers
```

<a id="sym-1172764"></a>

## FInputDeviceTriggerDynamicReleaseDeadZoneProperty::PropertyName

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 309 · function

```
FName FInputDeviceTriggerDynamicReleaseDeadZoneProperty::PropertyName()
```

Возвращает результат FName с аргументами "InputDeviceTriggerDynamicReleaseDeadZone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает FName("InputDeviceTriggerDynamicReleaseDeadZone")
```

<a id="sym-1172765"></a>

## IInputInterface::~IInputInterface

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 322 · prototype

```
IInputInterface::~IInputInterface()
```

Явное объявление · строки 322–322

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172766"></a>

## IInputInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 332 · prototype

```
void IInputInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172767"></a>

## IInputInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 341 · prototype

```
void IInputInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172768"></a>

## IInputInterface::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 351 · function

```
void IInputInterface::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-1172769"></a>

## IInputInterface::SetDeviceProperty

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 360 · function

```
void IInputInterface::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

Границы Ctags · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-1172770"></a>

## IInputInterface::SetLightColor

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 365 · prototype

```
void IInputInterface::SetLightColor(int32 ControllerId,FColor Color)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172771"></a>

## IInputInterface::ResetLightColor

Source/Runtime/ApplicationCore/Public/GenericPlatform/IInputInterface.h, строка 370 · prototype

```
void IInputInterface::ResetLightColor(int32 ControllerId)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172772"></a>

## ITextInputMethodContext::~ITextInputMethodContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 24 · prototype

```
ITextInputMethodContext::~ITextInputMethodContext()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172773"></a>

## ITextInputMethodContext::IsComposing

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 32 · prototype

```
bool ITextInputMethodContext::IsComposing()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172774"></a>

## ITextInputMethodContext::IsReadOnly

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 39 · prototype

```
bool ITextInputMethodContext::IsReadOnly()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172775"></a>

## ITextInputMethodContext::GetTextLength

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 46 · prototype

```
uint32 ITextInputMethodContext::GetTextLength()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172776"></a>

## ITextInputMethodContext::GetSelectionRange

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 55 · prototype

```
void ITextInputMethodContext::GetSelectionRange(uint32 & OutBeginIndex,uint32 & OutLength,ECaretPosition & OutCaretPosition)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172777"></a>

## ITextInputMethodContext::SetSelectionRange

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 64 · prototype

```
void ITextInputMethodContext::SetSelectionRange(const uint32 InBeginIndex,const uint32 InLength,const ECaretPosition InCaretPosition)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172778"></a>

## ITextInputMethodContext::GetTextInRange

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 73 · prototype

```
void ITextInputMethodContext::GetTextInRange(const uint32 InBeginIndex,const uint32 InLength,FString & OutString)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172779"></a>

## ITextInputMethodContext::SetTextInRange

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 82 · prototype

```
void ITextInputMethodContext::SetTextInRange(const uint32 InBeginIndex,const uint32 InLength,const FString & InString)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172780"></a>

## ITextInputMethodContext::GetCharacterIndexFromPoint

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 91 · prototype

```
int32 ITextInputMethodContext::GetCharacterIndexFromPoint(const FVector2D & InPoint)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172781"></a>

## ITextInputMethodContext::GetTextBounds

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 103 · prototype

```
bool ITextInputMethodContext::GetTextBounds(const uint32 InBeginIndex,const uint32 InLength,FVector2D & OutPosition,FVector2D & OutSize)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172782"></a>

## ITextInputMethodContext::GetScreenBounds

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 111 · prototype

```
void ITextInputMethodContext::GetScreenBounds(FVector2D & OutPosition,FVector2D & OutSize)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172783"></a>

## ITextInputMethodContext::GetWindow

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 118 · prototype

```
TSharedPtr<FGenericWindow> ITextInputMethodContext::GetWindow()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172784"></a>

## ITextInputMethodContext::BeginComposition

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 123 · prototype

```
void ITextInputMethodContext::BeginComposition()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172785"></a>

## ITextInputMethodContext::UpdateCompositionRange

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 133 · prototype

```
void ITextInputMethodContext::UpdateCompositionRange(const int32 InBeginIndex,const uint32 InLength)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172786"></a>

## ITextInputMethodContext::EndComposition

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 138 · prototype

```
void ITextInputMethodContext::EndComposition()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172787"></a>

## ITextInputMethodChangeNotifier::~ITextInputMethodChangeNotifier

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 157 · prototype

```
ITextInputMethodChangeNotifier::~ITextInputMethodChangeNotifier()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172788"></a>

## ITextInputMethodChangeNotifier::NotifyLayoutChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 159 · prototype

```
void ITextInputMethodChangeNotifier::NotifyLayoutChanged(const ELayoutChangeType ChangeType)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172789"></a>

## ITextInputMethodChangeNotifier::NotifySelectionChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 160 · prototype

```
void ITextInputMethodChangeNotifier::NotifySelectionChanged()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172790"></a>

## ITextInputMethodChangeNotifier::NotifyTextChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 161 · prototype

```
void ITextInputMethodChangeNotifier::NotifyTextChanged(const uint32 BeginIndex,const uint32 OldLength,const uint32 NewLength)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172791"></a>

## ITextInputMethodChangeNotifier::CancelComposition

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 162 · prototype

```
void ITextInputMethodChangeNotifier::CancelComposition()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172792"></a>

## ITextInputMethodSystem::~ITextInputMethodSystem

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 171 · prototype

```
ITextInputMethodSystem::~ITextInputMethodSystem()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1172793"></a>

## ITextInputMethodSystem::ApplyDefaults

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 176 · prototype

```
void ITextInputMethodSystem::ApplyDefaults(const TSharedRef<FGenericWindow> & InWindow)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172794"></a>

## ITextInputMethodSystem::RegisterContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 187 · prototype

```
TSharedPtr<ITextInputMethodChangeNotifier> ITextInputMethodSystem::RegisterContext(const TSharedRef<ITextInputMethodContext> & Context)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172795"></a>

## ITextInputMethodSystem::UnregisterContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 195 · prototype

```
void ITextInputMethodSystem::UnregisterContext(const TSharedRef<ITextInputMethodContext> & Context)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172796"></a>

## ITextInputMethodSystem::ActivateContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 202 · prototype

```
void ITextInputMethodSystem::ActivateContext(const TSharedRef<ITextInputMethodContext> & Context)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172797"></a>

## ITextInputMethodSystem::DeactivateContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 209 · prototype

```
void ITextInputMethodSystem::DeactivateContext(const TSharedRef<ITextInputMethodContext> & Context)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172798"></a>

## ITextInputMethodSystem::IsActiveContext

Source/Runtime/ApplicationCore/Public/GenericPlatform/ITextInputMethodSystem.h, строка 218 · prototype

```
bool ITextInputMethodSystem::IsActiveContext(const TSharedRef<ITextInputMethodContext> & Context) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1172799"></a>

## StaticEnum

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceMappingPolicy.h, строка 94 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172800"></a>

## FInputDeviceDescriptor::ToString

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 44 · prototype

```
UE_API FString FInputDeviceDescriptor::ToString() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170509)

Комментарий исходника

```
Returns a human-readable string representation of this descriptor, suitable for logging.
```

<a id="sym-1172801"></a>

## FInputDeviceDescriptor::operator ==

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 46 · function

```
bool FInputDeviceDescriptor::operator ==(const FInputDeviceDescriptor & Other) const
```

AST · строки 46–51

```
48 Возвращает HardwareDeviceHandle == Other.HardwareDeviceHandle && InputDeviceName == Other.InputDeviceName && HardwareDeviceIdentifier == Other.HardwareDeviceIdentifier
```

<a id="sym-1172802"></a>

## FInputDeviceDescriptor::operator !=

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 53 · function

```
bool FInputDeviceDescriptor::operator !=(const FInputDeviceDescriptor & Other) const
```

AST · строки 53–56

```
55 Возвращает !(*this == Other)
```

<a id="sym-1172803"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnInputDeviceDescriptorChanged,const FInputDeviceDescriptor &)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputDeviceDescriptorChanged,const FInputDeviceDescriptor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1172804"></a>

## FInputDeviceRegistry::Get

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 80 · prototype

```
UE_API FInputDeviceRegistry & FInputDeviceRegistry::Get()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170506)

Комментарий исходника

```
Returns the process-wide singleton instance.
```

<a id="sym-1172805"></a>

## FInputDeviceRegistry::RegisterDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 90 · prototype

```
UE_API bool FInputDeviceRegistry::RegisterDevice(const FInputDeviceDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170507)

Комментарий исходника

```
Register or update the descriptor for a device.
Called by FInputDeviceScope's constructor and may be called directly at device-connect
time once all call sites have migrated away from FInputDeviceScope.
@return True if the descriptor was registered successfully, false if the descriptor's
        HardwareDeviceHandle is not valid (INPUTDEVICEID_NONE).
```

<a id="sym-1172806"></a>

## FInputDeviceRegistry::RemoveDevice

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 100 · prototype

```
UE_API void FInputDeviceRegistry::RemoveDevice(const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170508)

Комментарий исходника

```
Explicitly remove the descriptor for a device from the registry.
The registry is intentionally persistent across connect/disconnect cycles so that
hardware metadata remains queryable for disconnected devices. Only call this when
the device ID itself is being permanently retired (e.g., device ID recycled by the
mapper, or engine shutdown cleanup). No-op if the device was never registered.
Safe to call from any thread.
```

<a id="sym-1172807"></a>

## FInputDeviceRegistry::FindDescriptor

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 110 · prototype

```
UE_API TOptional<FInputDeviceDescriptor> FInputDeviceRegistry::FindDescriptor(const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170510)

Комментарий исходника

```
Look up the descriptor for a device by its FInputDeviceId.
Returns an empty optional if the device has not been registered yet.

If a simulated descriptor has been set for this device (see SetSimulatedDescriptor),
that takes priority over the real descriptor.
Safe to call from any thread.
```

<a id="sym-1172808"></a>

## FInputDeviceRegistry::SetSimulatedDescriptor

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 124 · prototype

```
UE_API void FInputDeviceRegistry::SetSimulatedDescriptor(const FInputDeviceId DeviceId,const FInputDeviceDescriptor & SimulatedDescriptor)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170511)

Комментарий исходника

```
Override the descriptor returned by FindDescriptor for a specific device ID with a
simulated one. Intended for tooling and non-shipping testing (e.g. input preview,
device simulation) that needs to pretend a particular device is connected without
affecting the real runtime registry.

The simulated descriptor is stored separately from the real registry and is never
written to by the platform layer. Call ClearSimulatedDescriptor to remove it.

Not available in Shipping builds.
```

<a id="sym-1172809"></a>

## FInputDeviceRegistry::ClearSimulatedDescriptor

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 132 · prototype

```
UE_API void FInputDeviceRegistry::ClearSimulatedDescriptor(const FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170512)

Комментарий исходника

```
Remove the simulated descriptor for a device, restoring FindDescriptor to return
the real registered descriptor (if any).

Not available in Shipping builds.
```

<a id="sym-1172810"></a>

## FInputDeviceRegistry::ClearAllSimulatedDescriptors

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 139 · prototype

```
UE_API void FInputDeviceRegistry::ClearAllSimulatedDescriptors()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170513)

Комментарий исходника

```
Remove all simulated descriptors at once (e.g. on PIE end or tool teardown).

Not available in Shipping builds.
```

<a id="sym-1172811"></a>

## FInputDeviceRegistry::LogRegistryContents

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 147 · prototype

```
UE_API void FInputDeviceRegistry::LogRegistryContents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170515)

Комментарий исходника

```
Log the current contents of the registry to LogInputDeviceRegistry.
In non-shipping builds this also includes any simulated descriptors.
Safe to call from any thread.
```

<a id="sym-1172812"></a>

## FInputDeviceRegistry::OnInputDeviceDescriptorChanged

Source/Runtime/ApplicationCore/Public/GenericPlatform/InputDeviceRegistry.h, строка 154 · prototype

```
UE_API FOnInputDeviceDescriptorChanged & FInputDeviceRegistry::OnInputDeviceDescriptorChanged()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170514)

Комментарий исходника

```
Returns the singleton's "descriptor changed" multicast delegate. See FOnInputDeviceDescriptorChanged
above for broadcast semantics — fires only when a registration ACTUALLY changes the stored
descriptor (first registration counts as a change).
```

<a id="sym-1172813"></a>

## LexFromString

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 54 · prototype

```
void LexFromString(EAudioFeature & OutFeature,const TCHAR * String)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170543)

<a id="sym-1172814"></a>

## LexToString

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 55 · prototype

```
FString LexToString(EAudioFeature Feature)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170544)

<a id="sym-1172815"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 58 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FPushNotificationFilter,NSDictionary *)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPushNotificationFilter,NSDictionary *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1172816"></a>

## FIOSCoreDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 64 · prototype

```
FIOSCoreDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FOnOpenURL,UIApplication *,NSURL *,NSString *,id)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpenURL,UIApplication *,NSURL *,NSString *,id). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1172817"></a>

## FIOSCoreDelegates::AddPushNotificationFilter

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 68 · prototype

```
FDelegateHandle FIOSCoreDelegates::AddPushNotificationFilter(const FPushNotificationFilter & FilterDel)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170545)

Комментарий исходника

```
Add a filter to decide whether each push notification should be processed
```

<a id="sym-1172818"></a>

## FIOSCoreDelegates::RemovePushNotificationFilter

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 71 · prototype

```
void FIOSCoreDelegates::RemovePushNotificationFilter(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170546)

Комментарий исходника

```
Remove a previously processed push notification filter
```

<a id="sym-1172819"></a>

## FIOSCoreDelegates::PassesPushNotificationFilters

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 74 · prototype

```
bool FIOSCoreDelegates::PassesPushNotificationFilters(NSDictionary * Payload)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170548)

Комментарий исходника

```
INTERNAL - check if a push notification payload passes all registered filters
```

<a id="sym-1172820"></a>

## FIOSCoreDelegates::DECLARE_MULTICAST_DELEGATE

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 77 · prototype

```
FIOSCoreDelegates::DECLARE_MULTICAST_DELEGATE(FOnWillResignActive)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWillResignActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1172821"></a>

## FIOSCoreDelegates::DECLARE_MULTICAST_DELEGATE

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 81 · prototype

```
FIOSCoreDelegates::DECLARE_MULTICAST_DELEGATE(FOnDidBecomeActive)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDidBecomeActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1172822"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 94 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIOSAudioSession,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1172823"></a>

## FAppEntry::PlatformInit

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 100 · prototype

```
void FAppEntry::PlatformInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172824"></a>

## FAppEntry::PreInit

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 101 · prototype

```
void FAppEntry::PreInit(IOSAppDelegate * AppDelegate,UIApplication * Application)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172825"></a>

## FAppEntry::Init

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 102 · prototype

```
void FAppEntry::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172826"></a>

## FAppEntry::Tick

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 103 · prototype

```
void FAppEntry::Tick()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172827"></a>

## FAppEntry::SuspendTick

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 104 · prototype

```
void FAppEntry::SuspendTick()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172828"></a>

## FAppEntry::ResumeAudioContext

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 105 · prototype

```
void FAppEntry::ResumeAudioContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172829"></a>

## FAppEntry::ResetAudioContextResumeTime

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 106 · prototype

```
void FAppEntry::ResetAudioContextResumeTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172830"></a>

## FAppEntry::Shutdown

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 107 · prototype

```
void FAppEntry::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172831"></a>

## FAppEntry::Suspend

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 108 · prototype

```
void FAppEntry::Suspend(bool bIsInterrupt=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172832"></a>

## FAppEntry::Resume

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 109 · prototype

```
void FAppEntry::Resume(bool bIsInterrupt=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172833"></a>

## FAppEntry::RestartAudio

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 110 · prototype

```
void FAppEntry::RestartAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172834"></a>

## FAppEntry::IncrementAudioSuspendCounters

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 111 · prototype

```
void FAppEntry::IncrementAudioSuspendCounters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172835"></a>

## FAppEntry::DecrementAudioSuspendCounters

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 112 · prototype

```
void FAppEntry::DecrementAudioSuspendCounters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172836"></a>

## FAppEntry::IsStartupMoviePlaying

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 114 · prototype

```
bool FAppEntry::IsStartupMoviePlaying()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172837"></a>

## interruptionListener

Source/Runtime/ApplicationCore/Public/IOS/IOSAppDelegate.h, строка 328 · prototype

```
void interruptionListener(void * ClientData,UInt32 Interruption)
```

Реализация для этой записи пока не установлена.

<a id="sym-1172838"></a>

## FIOSApplication::CreateIOSApplication

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 27 · prototype

```
FIOSApplication * FIOSApplication::CreateIOSApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170628)

<a id="sym-1172839"></a>

## FIOSApplication::~FIOSApplication

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 32 · prototype

```
FIOSApplication::~FIOSApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170630)

<a id="sym-1172840"></a>

## FIOSApplication::HandlePhysicalKeyboardConnectionChanged

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 34 · prototype

```
void FIOSApplication::HandlePhysicalKeyboardConnectionChanged()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170631)

<a id="sym-1172841"></a>

## FIOSApplication::HandlePhysicalMouseConnectionChanged

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 36 · prototype

```
void FIOSApplication::HandlePhysicalMouseConnectionChanged()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170632)

<a id="sym-1172842"></a>

## FIOSApplication::HandleMouseMovement

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 38 · prototype

```
void FIOSApplication::HandleMouseMovement(FIntVector2 MovementDelta)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170633)

<a id="sym-1172843"></a>

## FIOSApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 40 · prototype

```
FModifierKeysState FIOSApplication::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170634)

<a id="sym-1172844"></a>

## FIOSApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 42 · prototype

```
bool FIOSApplication::IsMouseAttached() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170635)

<a id="sym-1172845"></a>

## FIOSApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 44 · prototype

```
void FIOSApplication::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170637)

<a id="sym-1172846"></a>

## FIOSApplication::SetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 46 · prototype

```
void FIOSApplication::SetAccessibleMessageHandler(const TSharedRef<FGenericAccessibleMessageHandler> & InAccessibleMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170638)

<a id="sym-1172847"></a>

## FIOSApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 49 · prototype

```
void FIOSApplication::PollGameDeviceState(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170640)

<a id="sym-1172848"></a>

## FIOSApplication::GetWorkArea

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 51 · prototype

```
FPlatformRect FIOSApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170641)

<a id="sym-1172849"></a>

## FIOSApplication::MakeWindow

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 53 · prototype

```
TSharedRef<FGenericWindow> FIOSApplication::MakeWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170644)

<a id="sym-1172850"></a>

## FIOSApplication::AddExternalInputDevice

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 55 · prototype

```
void FIOSApplication::AddExternalInputDevice(TSharedPtr<class IInputDevice> InputDevice)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170639)

<a id="sym-1172851"></a>

## FIOSApplication::OrientationChanged

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 59 · prototype

```
void FIOSApplication::OrientationChanged(UIInterfaceOrientation NewOrientation)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170645)

<a id="sym-1172852"></a>

## FIOSApplication::UpdateSafeZoneAfterRotation

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 60 · prototype

```
void FIOSApplication::UpdateSafeZoneAfterRotation()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170646)

<a id="sym-1172853"></a>

## FIOSApplication::GetInputInterface

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 65 · function

```
IInputInterface * FIOSApplication::GetInputInterface()
```

AST · строки 65–65

```
65 Возвращает (IInputInterface*)InputInterface.Get()
```

<a id="sym-1172854"></a>

## FIOSApplication::GetIOSInputInterface

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 66 · function

```
FIOSInputInterface * FIOSApplication::GetIOSInputInterface()
```

Возвращает результат InputInterface.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает InputInterface.Get()
```

<a id="sym-1172855"></a>

## FIOSApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 68 · prototype

```
bool FIOSApplication::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170647)

<a id="sym-1172856"></a>

## FIOSApplication::FindWindowByAppDelegateView

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 70 · prototype

```
TSharedRef<FIOSWindow> FIOSApplication::FindWindowByAppDelegateView()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170648)

<a id="sym-1172857"></a>

## FIOSApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 73 · prototype

```
void FIOSApplication::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170636)

<a id="sym-1172858"></a>

## FIOSApplication::FIOSApplication

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 76 · prototype

```
FIOSApplication::FIOSApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170629)

<a id="sym-1172859"></a>

## FIOSApplication::OnAccessibleEventRaised

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 78 · prototype

```
void FIOSApplication::OnAccessibleEventRaised(const FAccessibleEventArgs & Args)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170650)

<a id="sym-1172860"></a>

## FIOSApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 81 · prototype

```
void FIOSApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170649)

<a id="sym-1172861"></a>

## FIOSApplication::CacheDisplayMetrics

Source/Runtime/ApplicationCore/Public/IOS/IOSApplication.h, строка 106 · prototype

```
void FIOSApplication::CacheDisplayMetrics(UIInterfaceOrientation Orientation)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170643)

<a id="sym-1172862"></a>

## FIOSConfigRules::InitRules

Source/Runtime/ApplicationCore/Public/IOS/IOSConfigRules.h, строка 38 · prototype

```
void FIOSConfigRules::InitRules()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170657)

<a id="sym-1172863"></a>

## FIOSConfigRules::Init

Source/Runtime/ApplicationCore/Public/IOS/IOSConfigRules.h, строка 46 · prototype

```
bool FIOSConfigRules::Init(TMap<FString,FString> && PredefinedVariables)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170656)

Комментарий исходника

```
Initialize the config rules,
PredefinedVariables contains a set of K/V pairs that are used while
processing the rules. They are included in the map returned by GetConfigRulesMap.
returns true if a config rule file was processed.
```

<a id="sym-1172864"></a>

## FIOSConfigRules::GetConfigRulesMap

Source/Runtime/ApplicationCore/Public/IOS/IOSConfigRules.h, строка 47 · function

```
const TMap<FString,FString> & FIOSConfigRules::GetConfigRulesMap()
```

Границы Ctags · строки 47–47

```
47 Возвращает ConfigRuleVariablesMap
```

<a id="sym-1172865"></a>

## FIOSCursor::FIOSCursor

Source/Runtime/ApplicationCore/Public/IOS/IOSCursor.h, строка 13 · prototype

```
FIOSCursor::FIOSCursor()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170659)

<a id="sym-1172866"></a>

## FIOSCursor::~FIOSCursor

Source/Runtime/ApplicationCore/Public/IOS/IOSCursor.h, строка 15 · prototype

```
FIOSCursor::~FIOSCursor()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170660)

<a id="sym-1172867"></a>

## FIOSDebugOutputDevice::FIOSDebugOutputDevice

Source/Runtime/ApplicationCore/Public/IOS/IOSDebugOutputDevice.h, строка 14 · prototype

```
FIOSDebugOutputDevice::FIOSDebugOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170661)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1172868"></a>

## FIOSDebugOutputDevice::Serialize

Source/Runtime/ApplicationCore/Public/IOS/IOSDebugOutputDevice.h, строка 22 · prototype

```
void FIOSDebugOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170662)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1172869"></a>

## FIOSInputInterface::Create

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 114 · prototype

```
TSharedRef<FIOSInputInterface> FIOSInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170664)

<a id="sym-1172870"></a>

## FIOSInputInterface::MapKeyboardModifierKeys

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 115 · prototype

```
void FIOSInputInterface::MapKeyboardModifierKeys()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170665)

<a id="sym-1172871"></a>

## FIOSInputInterface::Get

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 116 · prototype

```
TSharedPtr<FIOSInputInterface> FIOSInputInterface::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1172872"></a>

## FIOSInputInterface::~FIOSInputInterface

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 120 · function

```
FIOSInputInterface::~FIOSInputInterface()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1172873"></a>

## FIOSInputInterface::SendControllerEvents

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 125 · prototype

```
void FIOSInputInterface::SendControllerEvents()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170671)

Комментарий исходника

```
Poll for controller state and send events if needed
```

<a id="sym-1172874"></a>

## FIOSInputInterface::SetMessageHandler

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 127 · prototype

```
void FIOSInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170676)

<a id="sym-1172875"></a>

## FIOSInputInterface::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 132 · prototype

```
void FIOSInputInterface::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170689)

Комментарий исходника

```
IInputInterface implementation
```

<a id="sym-1172876"></a>

## FIOSInputInterface::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 133 · prototype

```
void FIOSInputInterface::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170690)

<a id="sym-1172877"></a>

## FIOSInputInterface::QueueTouchInput

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 135 · prototype

```
void FIOSInputInterface::QueueTouchInput(const TArray<TouchInput> & InTouchEvents)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170677)

<a id="sym-1172878"></a>

## FIOSInputInterface::QueueGestureInput

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 136 · prototype

```
void FIOSInputInterface::QueueGestureInput(const TArray<GestureInput> & InGestureInputs)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170678)

<a id="sym-1172879"></a>

## FIOSInputInterface::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 138 · function

```
void FIOSInputInterface::SetGamepadsAllowed(bool bAllowed)
```

Выполняет присваивание bAllowControllers из bAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bAllowControllers значение bAllowed
```

<a id="sym-1172880"></a>

## FIOSInputInterface::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 139 · function

```
void FIOSInputInterface::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

Выполняет присваивание bControllersBlockDeviceFeedback из bBlock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в bControllersBlockDeviceFeedback значение bBlock
```

<a id="sym-1172881"></a>

## FIOSInputInterface::EnableMotionData

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 141 · prototype

```
void FIOSInputInterface::EnableMotionData(bool bEnable)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170679)

<a id="sym-1172882"></a>

## FIOSInputInterface::IsMotionDataEnabled

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 142 · prototype

```
bool FIOSInputInterface::IsMotionDataEnabled() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170680)

<a id="sym-1172883"></a>

## FIOSInputInterface::SetKeyboardInhibited

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 145 · function

```
void FIOSInputInterface::SetKeyboardInhibited(bool bInhibited)
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-1172884"></a>

## FIOSInputInterface::IsKeyboardInhibited

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 149 · function

```
bool FIOSInputInterface::IsKeyboardInhibited()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–152

```
151 Возвращает false
```

<a id="sym-1172885"></a>

## FIOSInputInterface::GetKeyboardController

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 154 · prototype

```
TWeakPtr<FAppleKeyboardController> FIOSInputInterface::GetKeyboardController()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170681)

<a id="sym-1172886"></a>

## FIOSInputInterface::GetMouseController

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 156 · prototype

```
TWeakPtr<FAppleMouseController> FIOSInputInterface::GetMouseController()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170682)

<a id="sym-1172887"></a>

## FIOSInputInterface::SetKeyboardControllerInhibited

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 158 · prototype

```
void FIOSInputInterface::SetKeyboardControllerInhibited(bool bInhibited)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170683)

<a id="sym-1172888"></a>

## FIOSInputInterface::IsKeyboardControllerInhibited

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 160 · prototype

```
bool FIOSInputInterface::IsKeyboardControllerInhibited() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170684)

<a id="sym-1172889"></a>

## FIOSInputInterface::IsAnyPhysicalKeyboardConnected

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 162 · prototype

```
bool FIOSInputInterface::IsAnyPhysicalKeyboardConnected() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170685)

<a id="sym-1172890"></a>

## FIOSInputInterface::GetGamepadGlyphRawData

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 164 · prototype

```
NSData * FIOSInputInterface::GetGamepadGlyphRawData(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170691)

<a id="sym-1172891"></a>

## FIOSInputInterface::Exec_Runtime

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 169 · prototype

```
bool FIOSInputInterface::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170688)

Комментарий исходника

```
~ Begin Exec Interface
```

<a id="sym-1172892"></a>

## FIOSInputInterface::FIOSInputInterface

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 174 · prototype

```
FIOSInputInterface::FIOSInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170666)

<a id="sym-1172893"></a>

## FIOSInputInterface::GetMovementData

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 184 · prototype

```
void FIOSInputInterface::GetMovementData(FVector & Attitude,FVector & RotationRate,FVector & Gravity,FVector & Acceleration)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170686)

Комментарий исходника

```
Get the current Movement data from the device

@param Attitude The current Roll/Pitch/Yaw of the device
@param RotationRate The current rate of change of the attitude
@param Gravity A vector that describes the direction of gravity for the device
@param Acceleration returns the current acceleration of the device
```

<a id="sym-1172894"></a>

## FIOSInputInterface::CalibrateMotion

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 189 · prototype

```
void FIOSInputInterface::CalibrateMotion(uint32 PlayerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170687)

Комментарий исходника

```
Calibrate the devices motion
```

<a id="sym-1172895"></a>

## FIOSInputInterface::ProcessTouchesAndKeys

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 192 · prototype

```
void FIOSInputInterface::ProcessTouchesAndKeys(uint32 ControllerId,const TArray<TouchInput> & InTouchInputStack)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170669)

<a id="sym-1172896"></a>

## FIOSInputInterface::ProcessGestures

Source/Runtime/ApplicationCore/Public/IOS/IOSInputInterface.h, строка 194 · prototype

```
void FIOSInputInterface::ProcessGestures(uint32 ControllerId,const TArray<GestureInput> & InGestureInputStack)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170670)

<a id="sym-1172897"></a>

## IOS::TranslateUSBHIDToUnrealKeycode

Source/Runtime/ApplicationCore/Public/IOS/IOSInputUtils.h, строка 15 · prototype

```
EUnrealKeyCode IOS::TranslateUSBHIDToUnrealKeycode(UIKeyboardHIDUsage HIDKeycode)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170692)

Комментарий исходника

```
Translate UI Kit USB Hid keycodes into Unreal Keycodes
```

<a id="sym-1172898"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 8 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(class UTexture2D *,FGetGamePadGlyphDelegate,const FGamepadKeyNames::Type &,uint32)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (class UTexture2D *,FGetGamePadGlyphDelegate,const FGamepadKeyNames::Type &,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1172899"></a>

## FIOSPlatformApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 12 · prototype

```
void FIOSPlatformApplicationMisc::LoadPreInitModules()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170694)

<a id="sym-1172900"></a>

## FIOSPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 14 · prototype

```
class:FFeedbackContext * FIOSPlatformApplicationMisc::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170695)

<a id="sym-1172901"></a>

## FIOSPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 15 · prototype

```
class:FOutputDeviceError * FIOSPlatformApplicationMisc::GetErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170696)

<a id="sym-1172902"></a>

## FIOSPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 16 · prototype

```
class:GenericApplication * FIOSPlatformApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170697)

<a id="sym-1172903"></a>

## FIOSPlatformApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 17 · prototype

```
bool FIOSPlatformApplicationMisc::IsScreensaverEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170698)

<a id="sym-1172904"></a>

## FIOSPlatformApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 18 · prototype

```
bool FIOSPlatformApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170699)

<a id="sym-1172905"></a>

## FIOSPlatformApplicationMisc::SetGamepadsAllowed

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 20 · prototype

```
void FIOSPlatformApplicationMisc::SetGamepadsAllowed(bool bAllowed)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170700)

<a id="sym-1172906"></a>

## FIOSPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 21 · prototype

```
void FIOSPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170701)

<a id="sym-1172907"></a>

## FIOSPlatformApplicationMisc::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 22 · prototype

```
void FIOSPlatformApplicationMisc::ResetGamepadAssignments()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170702)

<a id="sym-1172908"></a>

## FIOSPlatformApplicationMisc::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 23 · prototype

```
void FIOSPlatformApplicationMisc::ResetGamepadAssignmentToController(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170703)

<a id="sym-1172909"></a>

## FIOSPlatformApplicationMisc::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 24 · prototype

```
bool FIOSPlatformApplicationMisc::IsControllerAssignedToGamepad(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170704)

<a id="sym-1172910"></a>

## FIOSPlatformApplicationMisc::GetGamepadButtonGlyph

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 25 · prototype

```
class:UTexture2D * FIOSPlatformApplicationMisc::GetGamepadButtonGlyph(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170705)

<a id="sym-1172911"></a>

## FIOSPlatformApplicationMisc::EnableMotionData

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 27 · prototype

```
void FIOSPlatformApplicationMisc::EnableMotionData(bool bEnable)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170706)

<a id="sym-1172912"></a>

## FIOSPlatformApplicationMisc::IsMotionDataEnabled

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 28 · prototype

```
bool FIOSPlatformApplicationMisc::IsMotionDataEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170707)

<a id="sym-1172913"></a>

## FIOSPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 30 · prototype

```
void FIOSPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170708)

<a id="sym-1172914"></a>

## FIOSPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 31 · prototype

```
void FIOSPlatformApplicationMisc::ClipboardPaste(class FString & Dest)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170709)

<a id="sym-1172915"></a>

## FIOSPlatformApplicationMisc::ComputePhysicalScreenDensity

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 33 · prototype

```
EScreenPhysicalAccuracy FIOSPlatformApplicationMisc::ComputePhysicalScreenDensity(int32 & ScreenDensity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170710)

<a id="sym-1172916"></a>

## FIOSPlatformApplicationMisc::ComputePhysicalScreenDimensions

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 34 · prototype

```
EScreenPhysicalAccuracy FIOSPlatformApplicationMisc::ComputePhysicalScreenDimensions(FVector2f & OutScreenDimensions,float & OutScreenSize)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170711)

<a id="sym-1172917"></a>

## FIOSPlatformApplicationMisc::RequiresVirtualKeyboard

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformApplicationMisc.h, строка 36 · prototype

```
bool FIOSPlatformApplicationMisc::RequiresVirtualKeyboard()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170712)

<a id="sym-1172918"></a>

## FIOSPlatformRHIFramePacer::IsEnabled

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 23 · prototype

```
bool FIOSPlatformRHIFramePacer::IsEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170713)

Комментарий исходника

```
FGenericPlatformRHIFramePacer interface
```

<a id="sym-1172919"></a>

## FIOSPlatformRHIFramePacer::Destroy

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 24 · prototype

```
void FIOSPlatformRHIFramePacer::Destroy()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170723)

<a id="sym-1172920"></a>

## FIOSPlatformRHIFramePacer::SetFramePace

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 25 · prototype

```
int32 FIOSPlatformRHIFramePacer::SetFramePace(int32 FramePace)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170716)

<a id="sym-1172921"></a>

## FIOSPlatformRHIFramePacer::GetFramePace

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 26 · prototype

```
int32 FIOSPlatformRHIFramePacer::GetFramePace()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170717)

<a id="sym-1172922"></a>

## FIOSPlatformRHIFramePacer::SupportsFramePace

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 27 · prototype

```
bool FIOSPlatformRHIFramePacer::SupportsFramePace(int32 QueryFramePace)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170715)

<a id="sym-1172923"></a>

## FIOSPlatformRHIFramePacer::InitWithEvent

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 30 · prototype

```
void FIOSPlatformRHIFramePacer::InitWithEvent(class FEvent * TriggeredEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170718)

Комментарий исходника

```
FIOSPlatformRHIFramePacer interface
```

<a id="sym-1172924"></a>

## FIOSPlatformRHIFramePacer::AddHandler

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 31 · prototype

```
void FIOSPlatformRHIFramePacer::AddHandler(FIOSFramePacerHandler Handler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170719)

<a id="sym-1172925"></a>

## FIOSPlatformRHIFramePacer::RemoveHandler

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 32 · prototype

```
void FIOSPlatformRHIFramePacer::RemoveHandler(FIOSFramePacerHandler Handler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170720)

<a id="sym-1172926"></a>

## FIOSPlatformRHIFramePacer::GetMaxRefreshRate

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 33 · prototype

```
uint32 FIOSPlatformRHIFramePacer::GetMaxRefreshRate()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170714)

<a id="sym-1172927"></a>

## FIOSPlatformRHIFramePacer::Suspend

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 48 · prototype

```
void FIOSPlatformRHIFramePacer::Suspend()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170721)

Комментарий исходника

```
Suspend the frame pacer so we can enter the background state
```

<a id="sym-1172928"></a>

## FIOSPlatformRHIFramePacer::Resume

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformFramePacer.h, строка 51 · prototype

```
void FIOSPlatformRHIFramePacer::Resume()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170722)

Комментарий исходника

```
Resume the frame pacer so we can enter the foreground state
```

<a id="sym-1172929"></a>

## FIOSPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Public/IOS/IOSPlatformSurvey.h, строка 16 · prototype

```
bool FIOSPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170724)

<a id="sym-1172930"></a>

## FKeyboardConfig::FKeyboardConfig

Source/Runtime/ApplicationCore/Public/IOS/IOSView.h, строка 29 · function

```
FKeyboardConfig::FKeyboardConfig()
```

AST · строки 29–33

```
29 Инициализирует — : KeyboardType(UIKeyboardTypeDefault), AutocorrectionType(UITextAutocorrectionTypeNo), AutocapitalizationType(UITextAutocapitalizationTypeNone), bSecureTextEntry(NO)
33 Пустое тело функции.
```

<a id="sym-1172931"></a>

## FIOSWindow::~FIOSWindow

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 16 · prototype

```
FIOSWindow::~FIOSWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170749)

<a id="sym-1172932"></a>

## FIOSWindow::Make

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 23 · prototype

```
TSharedRef<FIOSWindow> FIOSWindow::Make()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170750)

Комментарий исходника

```
Create a new FIOSWindow.

@param OwnerWindow		The SlateWindow for which we are crating a backing IOSWindow
@param InParent			Parent iOS window; usually NULL.
```

<a id="sym-1172933"></a>

## FIOSWindow::GetScreenRect

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 26 · prototype

```
FPlatformRect FIOSWindow::GetScreenRect()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170755)

Комментарий исходника

```
Returns a rect describing the main screen
```

<a id="sym-1172934"></a>

## FIOSWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 29 · function

```
void * FIOSWindow::GetOSWindowHandle() const
```

AST · строки 29–29

```
29 Возвращает Window
```

<a id="sym-1172935"></a>

## FIOSWindow::Initialize

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 31 · prototype

```
void FIOSWindow::Initialize(class FIOSApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FIOSWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170752)

<a id="sym-1172936"></a>

## FIOSWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 34 · prototype

```
bool FIOSWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170756)

Комментарий исходника

```
Returns the rectangle of the screen the window is associated with
```

<a id="sym-1172937"></a>

## FIOSWindow::OnScaleFactorChanged

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 37 · prototype

```
void FIOSWindow::OnScaleFactorChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170753)

Комментарий исходника

```
Callbacks for Cvar changes "r.MobileContentScaleFactor" and "r.Mobile.DesiredResX/Y" respectively
```

<a id="sym-1172938"></a>

## FIOSWindow::OnConsoleResolutionChanged

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 38 · prototype

```
void FIOSWindow::OnConsoleResolutionChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170754)

<a id="sym-1172939"></a>

## FIOSWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 42 · function

```
EWindowMode::Type FIOSWindow::GetWindowMode() const
```

AST · строки 42–42

```
42 Возвращает EWindowMode::Fullscreen
```

<a id="sym-1172940"></a>

## FIOSWindow::FIOSWindow

Source/Runtime/ApplicationCore/Public/IOS/IOSWindow.h, строка 48 · prototype

```
FIOSWindow::FIOSWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170751)

Комментарий исходника

```
Protect the constructor; only TSharedRefs of this class can be made.
```

<a id="sym-1172941"></a>

## FLinuxApplication::CreateLinuxApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 39 · prototype

```
FLinuxApplication * FLinuxApplication::CreateLinuxApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170761)

<a id="sym-1172942"></a>

## FLinuxApplication::~FLinuxApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 47 · prototype

```
FLinuxApplication::~FLinuxApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170763)

<a id="sym-1172943"></a>

## FLinuxApplication::DestroyApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 49 · prototype

```
void FLinuxApplication::DestroyApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170764)

<a id="sym-1172944"></a>

## FLinuxApplication::Exec

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 52 · prototype

```
bool FLinuxApplication::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170804)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-1172945"></a>

## FLinuxApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 55 · prototype

```
void FLinuxApplication::SetMessageHandler(const TSharedRef<class FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170767)

<a id="sym-1172946"></a>

## FLinuxApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 57 · prototype

```
void FLinuxApplication::PollGameDeviceState(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170784)

<a id="sym-1172947"></a>

## FLinuxApplication::PumpMessages

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 59 · prototype

```
void FLinuxApplication::PumpMessages(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170770)

<a id="sym-1172948"></a>

## FLinuxApplication::ProcessDeferredEvents

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 61 · prototype

```
void FLinuxApplication::ProcessDeferredEvents(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170783)

<a id="sym-1172949"></a>

## FLinuxApplication::MakeWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 63 · prototype

```
TSharedRef<FGenericWindow> FLinuxApplication::MakeWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170765)

<a id="sym-1172950"></a>

## FLinuxApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 65 · prototype

```
void FLinuxApplication::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170766)

<a id="sym-1172951"></a>

## FLinuxApplication::SetCapture

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 67 · prototype

```
void FLinuxApplication::SetCapture(const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170788)

<a id="sym-1172952"></a>

## FLinuxApplication::GetCapture

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 69 · prototype

```
void * FLinuxApplication::GetCapture(void) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170789)

<a id="sym-1172953"></a>

## FLinuxApplication::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 71 · prototype

```
void FLinuxApplication::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170792)

<a id="sym-1172954"></a>

## FLinuxApplication::IsUsingHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 73 · function

```
bool FLinuxApplication::IsUsingHighPrecisionMouseMode() const
```

AST · строки 73–73

```
73 Возвращает bUsingHighPrecisionMouseInput
```

<a id="sym-1172955"></a>

## FLinuxApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 75 · prototype

```
bool FLinuxApplication::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170790)

<a id="sym-1172956"></a>

## FLinuxApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 77 · prototype

```
FModifierKeysState FLinuxApplication::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170787)

<a id="sym-1172957"></a>

## FLinuxApplication::GetWorkArea

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 79 · prototype

```
FPlatformRect FLinuxApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170794)

<a id="sym-1172958"></a>

## FLinuxApplication::GetWindowTransparencySupport

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 81 · function

```
EWindowTransparency FLinuxApplication::GetWindowTransparencySupport() const
```

AST · строки 81–84

```
83 Возвращает EWindowTransparency::PerWindow
```

<a id="sym-1172959"></a>

## FLinuxApplication::AddPendingEvent

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 86 · prototype

```
void FLinuxApplication::AddPendingEvent(SDL_Event event)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170774)

<a id="sym-1172960"></a>

## FLinuxApplication::RemoveEventWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 88 · prototype

```
void FLinuxApplication::RemoveEventWindow(SDL_HWindow Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170786)

<a id="sym-1172961"></a>

## FLinuxApplication::RemoveRevertFocusWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 90 · prototype

```
void FLinuxApplication::RemoveRevertFocusWindow(SDL_HWindow HWnd)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170798)

<a id="sym-1172962"></a>

## FLinuxApplication::RaiseNotificationWindows

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 92 · prototype

```
void FLinuxApplication::RaiseNotificationWindows(const TSharedPtr<FLinuxWindow> & ParentWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170797)

<a id="sym-1172963"></a>

## FLinuxApplication::RemoveNotificationWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 94 · prototype

```
void FLinuxApplication::RemoveNotificationWindow(SDL_HWindow HWnd)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170796)

<a id="sym-1172964"></a>

## FLinuxApplication::CheckIfApplicatioNeedsDeactivation

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 96 · prototype

```
void FLinuxApplication::CheckIfApplicatioNeedsDeactivation()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170779)

<a id="sym-1172965"></a>

## FLinuxApplication::WindowHitTest

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 98 · prototype

```
EWindowZone::Type FLinuxApplication::WindowHitTest(const TSharedPtr<FLinuxWindow> & window,int x,int y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170782)

<a id="sym-1172966"></a>

## FLinuxApplication::FindWindowBySDLWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 100 · prototype

```
TSharedPtr<FLinuxWindow> FLinuxApplication::FindWindowBySDLWindow(SDL_Window * win)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170769)

<a id="sym-1172967"></a>

## FLinuxApplication::IsCursorDirectlyOverSlateWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 102 · prototype

```
bool FLinuxApplication::IsCursorDirectlyOverSlateWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170771)

<a id="sym-1172968"></a>

## FLinuxApplication::RequiresPerWindowTooltips

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 104 · prototype

```
bool FLinuxApplication::RequiresPerWindowTooltips() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170772)

<a id="sym-1172969"></a>

## FLinuxApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 106 · prototype

```
TSharedPtr<FGenericWindow> FLinuxApplication::GetWindowUnderCursor()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170773)

<a id="sym-1172970"></a>

## FLinuxApplication::IsForeground

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 109 · function

```
bool FLinuxApplication::IsForeground()
```

AST · строки 109–113

```
112 Возвращает (Windows.Num() > 0) ? bActivateApp : true
```

<a id="sym-1172971"></a>

## FLinuxApplication::SaveWindowPropertiesForEventLoop

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 123 · prototype

```
void FLinuxApplication::SaveWindowPropertiesForEventLoop(void)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170807)

Комментарий исходника

```
Windows can move during an event loop (like in
FLinuxPlatformMisc::PumpMessages(), but SDL queues many events
up before any windows move. This can lead to the screen-space
position of the mouse cursor being calculated incorrectly with
the old event data and new window location data. Use this to
save the window locations for use during the loop.
```

<a id="sym-1172972"></a>

## FLinuxApplication::ClearWindowPropertiesAfterEventLoop

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 126 · prototype

```
void FLinuxApplication::ClearWindowPropertiesAfterEventLoop(void)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170808)

Комментарий исходника

```
Clear out data saved in SaveWindowLocationsForEventLoop().
```

<a id="sym-1172973"></a>

## FLinuxApplication::GetWindowPropertiesInEventLoop

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 139 · prototype

```
void FLinuxApplication::GetWindowPropertiesInEventLoop(SDL_HWindow NativeWindow,FWindowProperties & Properties)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170809)

Комментарий исходника

```
Get a window position inside the event loop. Fall back on
SDL_GetWindowPosition if not present in the saved window
locations.

@param NativeWindow The native SDL_HWindow to look up. This is
				 a drop-in replacement for
				 SDL_GetWindowPosition, so it uses the
				 native window type.
@param WindowProperties link to properties structure
```

<a id="sym-1172974"></a>

## FLinuxApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 141 · prototype

```
bool FLinuxApplication::IsMouseAttached() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170810)

<a id="sym-1172975"></a>

## FLinuxApplication::GetCurrentActiveWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 148 · function

```
TSharedPtr<FLinuxWindow> FLinuxApplication::GetCurrentActiveWindow()
```

AST · строки 148–151

```
150 Возвращает CurrentlyActiveWindow
```

<a id="sym-1172976"></a>

## FLinuxApplication::GetCurrentFocusWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 158 · function

```
TSharedPtr<FLinuxWindow> FLinuxApplication::GetCurrentFocusWindow()
```

AST · строки 158–161

```
160 Возвращает CurrentFocusWindow
```

<a id="sym-1172977"></a>

## FLinuxApplication::FLinuxApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 165 · prototype

```
FLinuxApplication::FLinuxApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170762)

<a id="sym-1172978"></a>

## FLinuxApplication::FindEventWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 175 · prototype

```
TSharedPtr<FLinuxWindow> FLinuxApplication::FindEventWindow(SDL_Event * Event,bool & bOutWindowlessEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170785)

Комментарий исходника

```
Finds a window associated with the event (if there is such an association).

@param Event event in question
@param bOutWindowlessEvent whether or not the event needs to have a window at all

@return pointer to the window, if any
```

<a id="sym-1172979"></a>

## FLinuxApplication::UpdateMouseCaptureWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 177 · prototype

```
void FLinuxApplication::UpdateMouseCaptureWindow(SDL_HWindow TargetWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170791)

<a id="sym-1172980"></a>

## FLinuxApplication::ProcessDeferredMessage

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 179 · prototype

```
void FLinuxApplication::ProcessDeferredMessage(SDL_Event Event)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170778)

<a id="sym-1172981"></a>

## FLinuxApplication::GeneratesKeyCharMessage

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 188 · prototype

```
bool FLinuxApplication::GeneratesKeyCharMessage(const SDL_KeyboardEvent & KeyDownEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170775)

Комментарий исходника

```
Determines whether this particular SDL_KEYDOWN event should also be routed to OnKeyChar()

@param KeyDownEvent event in question

@return true if character needs to be passed to OnKeyChar
```

<a id="sym-1172982"></a>

## FLinuxApplication::ActivateApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 191 · prototype

```
void FLinuxApplication::ActivateApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170799)

Комментарий исходника

```
Activate this Slate application
```

<a id="sym-1172983"></a>

## FLinuxApplication::DeactivateApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 194 · prototype

```
void FLinuxApplication::DeactivateApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170800)

Комментарий исходника

```
Deactivate this Slate application
```

<a id="sym-1172984"></a>

## FLinuxApplication::ActivateWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 200 · prototype

```
void FLinuxApplication::ActivateWindow(const TSharedPtr<FLinuxWindow> & Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170801)

Комментарий исходника

```
Acivate the specified Window. That includes the deactivation of the previous window
if one was active.
```

<a id="sym-1172985"></a>

## FLinuxApplication::ActivateRootWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 202 · prototype

```
void FLinuxApplication::ActivateRootWindow(const TSharedPtr<FLinuxWindow> & Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170802)

<a id="sym-1172986"></a>

## FLinuxApplication::GetRootWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 204 · prototype

```
TSharedPtr<FLinuxWindow> FLinuxApplication::GetRootWindow(const TSharedPtr<FLinuxWindow> & Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170803)

<a id="sym-1172987"></a>

## FLinuxApplication::HandleCursorCommand

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 207 · prototype

```
bool FLinuxApplication::HandleCursorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170805)

Комментарий исходника

```
Handles "Cursor" exec commands"
```

<a id="sym-1172988"></a>

## FLinuxApplication::HandleWindowCommand

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 210 · prototype

```
bool FLinuxApplication::HandleWindowCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170806)

Комментарий исходника

```
Handles "Window" exec commands"
```

<a id="sym-1172989"></a>

## FLinuxApplication::RefreshDisplayCache

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 214 · prototype

```
void FLinuxApplication::RefreshDisplayCache()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170793)

<a id="sym-1172990"></a>

## FLinuxApplication::GetTouchEventLocation

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 217 · prototype

```
FVector2D FLinuxApplication::GetTouchEventLocation(SDL_HWindow NativeWindow,SDL_Event TouchEvent)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170781)

Комментарий исходника

```
Gets the location from a given touch event.
```

<a id="sym-1172991"></a>

## FLinuxApplication::GetFirstFreeTouchId

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 220 · prototype

```
int FLinuxApplication::GetFirstFreeTouchId()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170780)

Комментарий исходника

```
Searches for a free touch index.
```

<a id="sym-1172992"></a>

## FLinuxApplication::GetInputInterface

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 223 · function

```
IInputInterface * FLinuxApplication::GetInputInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 223–226

```
225 Возвращает this
```

<a id="sym-1172993"></a>

## FLinuxApplication::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 228 · prototype

```
void FLinuxApplication::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170811)

Комментарий исходника

```
IInputInterface overrides
```

<a id="sym-1172994"></a>

## FLinuxApplication::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 229 · prototype

```
void FLinuxApplication::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170812)

<a id="sym-1172995"></a>

## FLinuxApplication::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 230 · prototype

```
void FLinuxApplication::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170813)

<a id="sym-1172996"></a>

## FLinuxApplication::SetLightColor

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 231 · function

```
void FLinuxApplication::SetLightColor(int32 ControllerId,FColor Color)
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1172997"></a>

## FLinuxApplication::ResetLightColor

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 232 · function

```
void FLinuxApplication::ResetLightColor(int32 ControllerId)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1172998"></a>

## FLinuxApplication::AddGameController

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 235 · prototype

```
void FLinuxApplication::AddGameController(SDL_JoystickID Id)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170815)

<a id="sym-1172999"></a>

## FLinuxApplication::RemoveGameController

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 236 · prototype

```
void FLinuxApplication::RemoveGameController(SDL_JoystickID Id)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170816)

<a id="sym-1173000"></a>

## FLinuxApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 238 · prototype

```
void FLinuxApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170817)

